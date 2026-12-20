# Записи 1925001–1926000

[По модулям](README.md) · [Предыдущий том](symbols-1925.md) · [Следующий том](symbols-1927.md)

<a id="sym-1925001"></a>

## llvm::StructType::isLiteral

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 246 · function

```
bool llvm::StructType::isLiteral() const
```

AST · строки 246–246

```
246 Возвращает (getSubclassData() & SCDB_IsLiteral) != 0
```

<a id="sym-1925002"></a>

## llvm::StructType::isOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 250 · function

```
bool llvm::StructType::isOpaque() const
```

AST · строки 250–250

```
250 Возвращает (getSubclassData() & SCDB_HasBody) == 0
```

<a id="sym-1925003"></a>

## llvm::StructType::isSized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 253 · prototype

```
bool llvm::StructType::isSized(SmallPtrSetImpl<const Type * > * Visited=nullptr) const
```

Комментарий исходника

```
isSized - Return true if this is a sized type.
```

<a id="sym-1925004"></a>

## llvm::StructType::hasName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 256 · function

```
bool llvm::StructType::hasName() const
```

Результат определяет оператор != для левого операнда SymbolTableEntry и правого операнда nullptr.

AST · строки 256–256

```
256 Возвращает SymbolTableEntry != nullptr
```

<a id="sym-1925005"></a>

## llvm::StructType::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 261 · prototype

```
StringRef llvm::StructType::getName() const
```

Комментарий исходника

```
getName - Return the name for this struct type if it has an identity.
This may return an empty string for an unnamed struct type.  Do not call
this on an literal type.
```

<a id="sym-1925006"></a>

## llvm::StructType::setName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 266 · prototype

```
void llvm::StructType::setName(StringRef Name)
```

Комментарий исходника

```
setName - Change the name of this type to the specified name, or to a name
with a suffix if there is a collision.  Do not call this on an literal
type.
```

<a id="sym-1925007"></a>

## llvm::StructType::setBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 269 · prototype

```
void llvm::StructType::setBody(ArrayRef<Type * > Elements,bool isPacked=false)
```

Комментарий исходника

```
setBody - Specify a body for an opaque identified type.
```

<a id="sym-1925008"></a>

## llvm::StructType::setBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 270 · prototype

```
void llvm::StructType::setBody(Type * elt1,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925009"></a>

## llvm::StructType::isValidElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 274 · prototype

```
bool llvm::StructType::isValidElementType(Type * ElemTy)
```

Комментарий исходника

```
isValidElementType - Return true if the specified type is valid as a
element type.
```

<a id="sym-1925010"></a>

## llvm::StructType::element_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 279 · function

```
element_iterator llvm::StructType::element_begin() const
```

AST · строки 279–279

```
279 Возвращает ContainedTys
```

<a id="sym-1925011"></a>

## llvm::StructType::element_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 280 · function

```
element_iterator llvm::StructType::element_end() const
```

AST · строки 280–280

```
280 Возвращает &ContainedTys[NumContainedTys]
```

<a id="sym-1925012"></a>

## llvm::StructType::elements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 281 · function

```
ArrayRef<Type * > const llvm::StructType::elements() const
```

AST · строки 281–283

```
282 Возвращает makeArrayRef(element_begin(), element_end())
```

<a id="sym-1925013"></a>

## llvm::StructType::isLayoutIdentical

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 287 · prototype

```
bool llvm::StructType::isLayoutIdentical(StructType * Other) const
```

Комментарий исходника

```
isLayoutIdentical - Return true if this is layout identical to the
specified struct.
```

<a id="sym-1925014"></a>

## llvm::StructType::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 290 · function

```
unsigned llvm::StructType::getNumElements() const
```

AST · строки 290–290

```
290 Возвращает NumContainedTys
```

<a id="sym-1925015"></a>

## llvm::StructType::getElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 291 · function

```
Type * llvm::StructType::getElementType(unsigned N) const
```

AST · строки 291–294

```
292 Вызывает assert(N < NumContainedTys && "Element number out of range!")
293 Возвращает ContainedTys[N]
```

<a id="sym-1925016"></a>

## llvm::StructType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 297 · function

```
bool llvm::StructType::classof(const Type * T)
```

AST · строки 297–299

```
298 Возвращает T->getTypeID() == StructTyID
```

<a id="sym-1925017"></a>

## llvm::SequentialType::SequentialType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 312 · prototype

```
llvm::SequentialType::SequentialType(const SequentialType &)
```

Явное объявление · строки 312–312

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925018"></a>

## llvm::SequentialType::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 313 · prototype

```
const SequentialType & llvm::SequentialType::operator =(const SequentialType &)
```

Явное объявление · строки 313–313

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925019"></a>

## llvm::SequentialType::SequentialType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 316 · function

```
llvm::SequentialType::SequentialType(TypeID TID,Type * ElType)
```

AST · строки 316–320

```
317 Инициализирует — : CompositeType(ElType->getContext(), TID), ContainedType(ElType)
318 Записывает в ContainedTys значение &ContainedType
319 Записывает в NumContainedTys значение 1
```

<a id="sym-1925020"></a>

## llvm::SequentialType::getElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 323 · function

```
Type * llvm::SequentialType::getElementType() const
```

Возвращает результат индексирования ContainedTys значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ContainedTys.

AST · строки 323–323

```
323 Возвращает ContainedTys[0]
```

<a id="sym-1925021"></a>

## llvm::SequentialType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 326 · function

```
bool llvm::SequentialType::classof(const Type * T)
```

AST · строки 326–330

```
327 Возвращает T->getTypeID() == ArrayTyID || T->getTypeID() == PointerTyID || T->getTypeID() == VectorTyID
```

<a id="sym-1925022"></a>

## llvm::ArrayType::ArrayType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 339 · prototype

```
llvm::ArrayType::ArrayType(const ArrayType &)
```

Явное объявление · строки 339–339

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925023"></a>

## llvm::ArrayType::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 340 · prototype

```
const ArrayType & llvm::ArrayType::operator =(const ArrayType &)
```

Явное объявление · строки 340–340

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925024"></a>

## llvm::ArrayType::ArrayType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 341 · prototype

```
llvm::ArrayType::ArrayType(Type * ElType,uint64_t NumEl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925025"></a>

## llvm::ArrayType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 346 · prototype

```
ArrayType * llvm::ArrayType::get(Type * ElementType,uint64_t NumElements)
```

Комментарий исходника

```
ArrayType::get - This static method is the primary way to construct an
ArrayType
```

<a id="sym-1925026"></a>

## llvm::ArrayType::isValidElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 350 · prototype

```
bool llvm::ArrayType::isValidElementType(Type * ElemTy)
```

Комментарий исходника

```
isValidElementType - Return true if the specified type is valid as a
element type.
```

<a id="sym-1925027"></a>

## llvm::ArrayType::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 352 · function

```
uint64_t llvm::ArrayType::getNumElements() const
```

AST · строки 352–352

```
352 Возвращает NumElements
```

<a id="sym-1925028"></a>

## llvm::ArrayType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 355 · function

```
bool llvm::ArrayType::classof(const Type * T)
```

AST · строки 355–357

```
356 Возвращает T->getTypeID() == ArrayTyID
```

<a id="sym-1925029"></a>

## llvm::VectorType::VectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 365 · prototype

```
llvm::VectorType::VectorType(const VectorType &)
```

Явное объявление · строки 365–365

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925030"></a>

## llvm::VectorType::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 366 · prototype

```
const VectorType & llvm::VectorType::operator =(const VectorType &)
```

Явное объявление · строки 366–366

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925031"></a>

## llvm::VectorType::VectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 367 · prototype

```
llvm::VectorType::VectorType(Type * ElType,unsigned NumEl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925032"></a>

## llvm::VectorType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 372 · prototype

```
VectorType * llvm::VectorType::get(Type * ElementType,unsigned NumElements)
```

Комментарий исходника

```
VectorType::get - This static method is the primary way to construct an
VectorType.
```

<a id="sym-1925033"></a>

## llvm::VectorType::getInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 378 · function

```
VectorType * llvm::VectorType::getInteger(VectorType * VTy)
```

AST · строки 378–383

```
379 Объявляет — unsigned EltBits = VTy->getElementType()->getPrimitiveSizeInBits();
380 Вызывает assert(EltBits && "Element size must be of a non-zero size")
381 Объявляет — Type *EltTy = IntegerType::get(VTy->getContext(), EltBits);
382 Возвращает VectorType::get(EltTy, VTy->getNumElements())
```

<a id="sym-1925034"></a>

## llvm::VectorType::getExtendedElementVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 389 · function

```
VectorType * llvm::VectorType::getExtendedElementVectorType(VectorType * VTy)
```

AST · строки 389–393

```
390 Объявляет — unsigned EltBits = VTy->getElementType()->getPrimitiveSizeInBits();
391 Объявляет — Type *EltTy = IntegerType::get(VTy->getContext(), EltBits * 2);
392 Возвращает VectorType::get(EltTy, VTy->getNumElements())
```

<a id="sym-1925035"></a>

## llvm::VectorType::getTruncatedElementVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 399 · function

```
VectorType * llvm::VectorType::getTruncatedElementVectorType(VectorType * VTy)
```

AST · строки 399–405

```
400 Объявляет — unsigned EltBits = VTy->getElementType()->getPrimitiveSizeInBits();
401 Вызывает assert((EltBits & 1) == 0 && "Cannot truncate vector element with odd bit-width")
403 Объявляет — Type *EltTy = IntegerType::get(VTy->getContext(), EltBits / 2);
404 Возвращает VectorType::get(EltTy, VTy->getNumElements())
```

<a id="sym-1925036"></a>

## llvm::VectorType::getHalfElementsVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 411 · function

```
VectorType * llvm::VectorType::getHalfElementsVectorType(VectorType * VTy)
```

AST · строки 411–416

```
412 Объявляет — unsigned NumElts = VTy->getNumElements();
413 Вызывает assert ((NumElts & 1) == 0 && "Cannot halve vector with odd number of elements.")
415 Возвращает VectorType::get(VTy->getElementType(), NumElts/2)
```

<a id="sym-1925037"></a>

## llvm::VectorType::getDoubleElementsVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 422 · function

```
VectorType * llvm::VectorType::getDoubleElementsVectorType(VectorType * VTy)
```

AST · строки 422–425

```
423 Объявляет — unsigned NumElts = VTy->getNumElements();
424 Возвращает VectorType::get(VTy->getElementType(), NumElts*2)
```

<a id="sym-1925038"></a>

## llvm::VectorType::isValidElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 429 · prototype

```
bool llvm::VectorType::isValidElementType(Type * ElemTy)
```

Комментарий исходника

```
isValidElementType - Return true if the specified type is valid as a
element type.
```

<a id="sym-1925039"></a>

## llvm::VectorType::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 432 · function

```
unsigned llvm::VectorType::getNumElements() const
```

AST · строки 432–432

```
432 Возвращает NumElements
```

<a id="sym-1925040"></a>

## llvm::VectorType::getBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 436 · function

```
unsigned llvm::VectorType::getBitWidth() const
```

AST · строки 436–438

```
437 Возвращает NumElements * getElementType()->getPrimitiveSizeInBits()
```

<a id="sym-1925041"></a>

## llvm::VectorType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 441 · function

```
bool llvm::VectorType::classof(const Type * T)
```

AST · строки 441–443

```
442 Возвращает T->getTypeID() == VectorTyID
```

<a id="sym-1925042"></a>

## llvm::PointerType::PointerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 451 · prototype

```
llvm::PointerType::PointerType(const PointerType &)
```

Явное объявление · строки 451–451

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925043"></a>

## llvm::PointerType::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 452 · prototype

```
const PointerType & llvm::PointerType::operator =(const PointerType &)
```

Явное объявление · строки 452–452

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925044"></a>

## llvm::PointerType::PointerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 453 · prototype

```
llvm::PointerType::PointerType(Type * ElType,unsigned AddrSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925045"></a>

## llvm::PointerType::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 457 · prototype

```
PointerType * llvm::PointerType::get(Type * ElementType,unsigned AddressSpace)
```

Комментарий исходника

```
PointerType::get - This constructs a pointer to an object of the specified
type in a numbered address space.
```

<a id="sym-1925046"></a>

## llvm::PointerType::getUnqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 461 · function

```
PointerType * llvm::PointerType::getUnqual(Type * ElementType)
```

Возвращает результат PointerType::get с аргументами ElementType, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–463

```
462 Возвращает PointerType::get(ElementType, 0)
```

<a id="sym-1925047"></a>

## llvm::PointerType::isValidElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 467 · prototype

```
bool llvm::PointerType::isValidElementType(Type * ElemTy)
```

Комментарий исходника

```
isValidElementType - Return true if the specified type is valid as a
element type.
```

<a id="sym-1925048"></a>

## llvm::PointerType::isLoadableOrStorableType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 470 · prototype

```
bool llvm::PointerType::isLoadableOrStorableType(Type * ElemTy)
```

Комментарий исходника

```
Return true if we can load or store from a pointer to this type.
```

<a id="sym-1925049"></a>

## llvm::PointerType::getAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 473 · function

```
unsigned llvm::PointerType::getAddressSpace() const
```

Возвращает результат getSubclassData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает getSubclassData()
```

<a id="sym-1925050"></a>

## llvm::PointerType::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DerivedTypes.h, строка 476 · function

```
bool llvm::PointerType::classof(const Type * T)
```

AST · строки 476–478

```
477 Возвращает T->getTypeID() == PointerTyID
```

<a id="sym-1925051"></a>

## llvm::getNextAvailablePluginDiagnosticKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 73 · prototype

```
int llvm::getNextAvailablePluginDiagnosticKind()
```

Комментарий исходника

```
\brief Get the next available kind ID for a plugin diagnostic.
Each time this function is called, it returns a different number.
Therefore, a plugin that wants to "identify" its own classes
with a dynamic identifier, just have to use this method to get a new ID
and assign it to each of its classes.
The returned ID will be greater than or equal to DK_FirstPluginKind.
Thus, the plugin identifiers will not conflict with the
DiagnosticKind values.
```

<a id="sym-1925052"></a>

## llvm::DiagnosticInfo::DiagnosticInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 88 · function

```
llvm::DiagnosticInfo::DiagnosticInfo(int Kind,DiagnosticSeverity Severity)
```

AST · строки 88–89

```
89 Инициализирует — : Kind(Kind), Severity(Severity)
89 Пустое тело функции.
```

<a id="sym-1925053"></a>

## llvm::DiagnosticInfo::~DiagnosticInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 91 · function

```
llvm::DiagnosticInfo::~DiagnosticInfo()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1925054"></a>

## llvm::DiagnosticInfo::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 93 · function

```
int llvm::DiagnosticInfo::getKind() const
```

AST · строки 93–93

```
93 Возвращает Kind
```

<a id="sym-1925055"></a>

## llvm::DiagnosticInfo::getSeverity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 94 · function

```
DiagnosticSeverity llvm::DiagnosticInfo::getSeverity() const
```

AST · строки 94–94

```
94 Возвращает Severity
```

<a id="sym-1925056"></a>

## llvm::DiagnosticInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 102 · prototype

```
void llvm::DiagnosticInfo::print(DiagnosticPrinter & DP) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925057"></a>

## llvm::DiagnosticInfoInlineAsm::DiagnosticInfoInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 122 · function

```
llvm::DiagnosticInfoInlineAsm::DiagnosticInfoInlineAsm(const Twine & MsgStr,DiagnosticSeverity Severity=DS_Error)
```

AST · строки 122–125

```
124 Инициализирует — : DiagnosticInfo(DK_InlineAsm, Severity), LocCookie(0), MsgStr(MsgStr), Instr(nullptr)
125 Пустое тело функции.
```

<a id="sym-1925058"></a>

## llvm::DiagnosticInfoInlineAsm::DiagnosticInfoInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 131 · function

```
llvm::DiagnosticInfoInlineAsm::DiagnosticInfoInlineAsm(unsigned LocCookie,const Twine & MsgStr,DiagnosticSeverity Severity=DS_Error)
```

AST · строки 131–134

```
133 Инициализирует — : DiagnosticInfo(DK_InlineAsm, Severity), LocCookie(LocCookie), MsgStr(MsgStr), Instr(nullptr)
134 Пустое тело функции.
```

<a id="sym-1925059"></a>

## llvm::DiagnosticInfoInlineAsm::DiagnosticInfoInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 141 · prototype

```
llvm::DiagnosticInfoInlineAsm::DiagnosticInfoInlineAsm(const Instruction & I,const Twine & MsgStr,DiagnosticSeverity Severity=DS_Error)
```

Комментарий исходника

```
\p Instr gives the original instruction that triggered the diagnostic.
\p MsgStr gives the message.
This class does not copy \p MsgStr, therefore the reference must be valid
for the whole life time of the Diagnostic.
Same for \p I.
```

<a id="sym-1925060"></a>

## llvm::DiagnosticInfoInlineAsm::getLocCookie

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 144 · function

```
unsigned llvm::DiagnosticInfoInlineAsm::getLocCookie() const
```

AST · строки 144–144

```
144 Возвращает LocCookie
```

<a id="sym-1925061"></a>

## llvm::DiagnosticInfoInlineAsm::getMsgStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 145 · function

```
const Twine & llvm::DiagnosticInfoInlineAsm::getMsgStr() const
```

Границы Ctags · строки 145–145

```
145 Возвращает MsgStr
```

<a id="sym-1925062"></a>

## llvm::DiagnosticInfoInlineAsm::getInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 146 · function

```
const Instruction * llvm::DiagnosticInfoInlineAsm::getInstruction() const
```

AST · строки 146–146

```
146 Возвращает Instr
```

<a id="sym-1925063"></a>

## llvm::DiagnosticInfoInlineAsm::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 149 · prototype

```
void llvm::DiagnosticInfoInlineAsm::print(DiagnosticPrinter & DP) const
```

Комментарий исходника

```
\see DiagnosticInfo::print.
```

<a id="sym-1925064"></a>

## llvm::DiagnosticInfoInlineAsm::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 151 · function

```
bool llvm::DiagnosticInfoInlineAsm::classof(const DiagnosticInfo * DI)
```

AST · строки 151–153

```
152 Возвращает DI->getKind() == DK_InlineAsm
```

<a id="sym-1925065"></a>

## llvm::DiagnosticInfoStackSize::DiagnosticInfoStackSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 168 · function

```
llvm::DiagnosticInfoStackSize::DiagnosticInfoStackSize(const Function & Fn,unsigned StackSize,DiagnosticSeverity Severity=DS_Warning)
```

AST · строки 168–170

```
170 Инициализирует — : DiagnosticInfo(DK_StackSize, Severity), Fn(Fn), StackSize(StackSize)
170 Пустое тело функции.
```

<a id="sym-1925066"></a>

## llvm::DiagnosticInfoStackSize::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 172 · function

```
const Function & llvm::DiagnosticInfoStackSize::getFunction() const
```

Границы Ctags · строки 172–172

```
172 Возвращает Fn
```

<a id="sym-1925067"></a>

## llvm::DiagnosticInfoStackSize::getStackSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 173 · function

```
unsigned llvm::DiagnosticInfoStackSize::getStackSize() const
```

AST · строки 173–173

```
173 Возвращает StackSize
```

<a id="sym-1925068"></a>

## llvm::DiagnosticInfoStackSize::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 176 · prototype

```
void llvm::DiagnosticInfoStackSize::print(DiagnosticPrinter & DP) const
```

Комментарий исходника

```
\see DiagnosticInfo::print.
```

<a id="sym-1925069"></a>

## llvm::DiagnosticInfoStackSize::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 178 · function

```
bool llvm::DiagnosticInfoStackSize::classof(const DiagnosticInfo * DI)
```

AST · строки 178–180

```
179 Возвращает DI->getKind() == DK_StackSize
```

<a id="sym-1925070"></a>

## llvm::DiagnosticInfoDebugMetadataVersion::DiagnosticInfoDebugMetadataVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 195 · function

```
llvm::DiagnosticInfoDebugMetadataVersion::DiagnosticInfoDebugMetadataVersion(const Module & M,unsigned MetadataVersion,DiagnosticSeverity Severity=DS_Warning)
```

AST · строки 195–198

```
197 Инициализирует — : DiagnosticInfo(DK_DebugMetadataVersion, Severity), M(M), MetadataVersion(MetadataVersion)
198 Пустое тело функции.
```

<a id="sym-1925071"></a>

## llvm::DiagnosticInfoDebugMetadataVersion::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 200 · function

```
const Module & llvm::DiagnosticInfoDebugMetadataVersion::getModule() const
```

Границы Ctags · строки 200–200

```
200 Возвращает M
```

<a id="sym-1925072"></a>

## llvm::DiagnosticInfoDebugMetadataVersion::getMetadataVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 201 · function

```
unsigned llvm::DiagnosticInfoDebugMetadataVersion::getMetadataVersion() const
```

AST · строки 201–201

```
201 Возвращает MetadataVersion
```

<a id="sym-1925073"></a>

## llvm::DiagnosticInfoDebugMetadataVersion::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 204 · prototype

```
void llvm::DiagnosticInfoDebugMetadataVersion::print(DiagnosticPrinter & DP) const
```

Комментарий исходника

```
\see DiagnosticInfo::print.
```

<a id="sym-1925074"></a>

## llvm::DiagnosticInfoDebugMetadataVersion::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 206 · function

```
bool llvm::DiagnosticInfoDebugMetadataVersion::classof(const DiagnosticInfo * DI)
```

AST · строки 206–208

```
207 Возвращает DI->getKind() == DK_DebugMetadataVersion
```

<a id="sym-1925075"></a>

## llvm::DiagnosticInfoSampleProfile::DiagnosticInfoSampleProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 214 · function

```
llvm::DiagnosticInfoSampleProfile::DiagnosticInfoSampleProfile(const char * FileName,unsigned LineNum,const Twine & Msg,DiagnosticSeverity Severity=DS_Error)
```

AST · строки 214–218

```
217 Инициализирует — : DiagnosticInfo(DK_SampleProfile, Severity), FileName(FileName), LineNum(LineNum), Msg(Msg)
218 Пустое тело функции.
```

<a id="sym-1925076"></a>

## llvm::DiagnosticInfoSampleProfile::DiagnosticInfoSampleProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 219 · function

```
llvm::DiagnosticInfoSampleProfile::DiagnosticInfoSampleProfile(const char * FileName,const Twine & Msg,DiagnosticSeverity Severity=DS_Error)
```

AST · строки 219–222

```
221 Инициализирует — : DiagnosticInfo(DK_SampleProfile, Severity), FileName(FileName), LineNum(0), Msg(Msg)
222 Пустое тело функции.
```

<a id="sym-1925077"></a>

## llvm::DiagnosticInfoSampleProfile::DiagnosticInfoSampleProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 223 · function

```
llvm::DiagnosticInfoSampleProfile::DiagnosticInfoSampleProfile(const Twine & Msg,DiagnosticSeverity Severity=DS_Error)
```

AST · строки 223–226

```
225 Инициализирует — : DiagnosticInfo(DK_SampleProfile, Severity), FileName(nullptr), LineNum(0), Msg(Msg)
226 Пустое тело функции.
```

<a id="sym-1925078"></a>

## llvm::DiagnosticInfoSampleProfile::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 229 · prototype

```
void llvm::DiagnosticInfoSampleProfile::print(DiagnosticPrinter & DP) const
```

Комментарий исходника

```
\see DiagnosticInfo::print.
```

<a id="sym-1925079"></a>

## llvm::DiagnosticInfoSampleProfile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 231 · function

```
bool llvm::DiagnosticInfoSampleProfile::classof(const DiagnosticInfo * DI)
```

AST · строки 231–233

```
232 Возвращает DI->getKind() == DK_SampleProfile
```

<a id="sym-1925080"></a>

## llvm::DiagnosticInfoSampleProfile::getFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 235 · function

```
const char * llvm::DiagnosticInfoSampleProfile::getFileName() const
```

AST · строки 235–235

```
235 Возвращает FileName
```

<a id="sym-1925081"></a>

## llvm::DiagnosticInfoSampleProfile::getLineNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 236 · function

```
unsigned llvm::DiagnosticInfoSampleProfile::getLineNum() const
```

AST · строки 236–236

```
236 Возвращает LineNum
```

<a id="sym-1925082"></a>

## llvm::DiagnosticInfoSampleProfile::getMsg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 237 · function

```
const Twine & llvm::DiagnosticInfoSampleProfile::getMsg() const
```

Границы Ctags · строки 237–237

```
237 Возвращает Msg
```

<a id="sym-1925083"></a>

## llvm::DiagnosticInfoOptimizationBase::DiagnosticInfoOptimizationBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 261 · function

```
llvm::DiagnosticInfoOptimizationBase::DiagnosticInfoOptimizationBase(enum DiagnosticKind Kind,enum DiagnosticSeverity Severity,const char * PassName,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

AST · строки 261–266

```
265 Инициализирует — : DiagnosticInfo(Kind, Severity), PassName(PassName), Fn(Fn), DLoc(DLoc), Msg(Msg)
266 Пустое тело функции.
```

<a id="sym-1925084"></a>

## llvm::DiagnosticInfoOptimizationBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 269 · prototype

```
void llvm::DiagnosticInfoOptimizationBase::print(DiagnosticPrinter & DP) const
```

Комментарий исходника

```
\see DiagnosticInfo::print.
```

<a id="sym-1925085"></a>

## llvm::DiagnosticInfoOptimizationBase::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 271 · function

```
bool llvm::DiagnosticInfoOptimizationBase::classof(const DiagnosticInfo * DI)
```

AST · строки 271–273

```
272 Возвращает DI->getKind() == DK_OptimizationRemark
```

<a id="sym-1925086"></a>

## llvm::DiagnosticInfoOptimizationBase::isEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 280 · prototype

```
bool llvm::DiagnosticInfoOptimizationBase::isEnabled() const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925087"></a>

## llvm::DiagnosticInfoOptimizationBase::isLocationAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 283 · prototype

```
bool llvm::DiagnosticInfoOptimizationBase::isLocationAvailable() const
```

Комментарий исходника

```
Return true if location information is available for this diagnostic.
```

<a id="sym-1925088"></a>

## llvm::DiagnosticInfoOptimizationBase::getLocationStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 288 · prototype

```
const std::string llvm::DiagnosticInfoOptimizationBase::getLocationStr() const
```

Комментарий исходника

```
Return a string with the location information for this diagnostic
in the format "file:line:col". If location information is not available,
it returns "<unknown>:0:0".
```

<a id="sym-1925089"></a>

## llvm::DiagnosticInfoOptimizationBase::getLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 292 · prototype

```
void llvm::DiagnosticInfoOptimizationBase::getLocation(StringRef * Filename,unsigned * Line,unsigned * Column) const
```

Комментарий исходника

```
Return location information for this diagnostic in three parts:
the source file name, line number and column.
```

<a id="sym-1925090"></a>

## llvm::DiagnosticInfoOptimizationBase::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 294 · function

```
StringRef llvm::DiagnosticInfoOptimizationBase::getPassName() const
```

AST · строки 294–294

```
294 Возвращает PassName
```

<a id="sym-1925091"></a>

## llvm::DiagnosticInfoOptimizationBase::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 295 · function

```
const Function & llvm::DiagnosticInfoOptimizationBase::getFunction() const
```

Границы Ctags · строки 295–295

```
295 Возвращает Fn
```

<a id="sym-1925092"></a>

## llvm::DiagnosticInfoOptimizationBase::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 296 · function

```
const DebugLoc & llvm::DiagnosticInfoOptimizationBase::getDebugLoc() const
```

Границы Ctags · строки 296–296

```
296 Возвращает DLoc
```

<a id="sym-1925093"></a>

## llvm::DiagnosticInfoOptimizationBase::getMsg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 297 · function

```
const Twine & llvm::DiagnosticInfoOptimizationBase::getMsg() const
```

Границы Ctags · строки 297–297

```
297 Возвращает Msg
```

<a id="sym-1925094"></a>

## llvm::DiagnosticInfoOptimizationRemark::DiagnosticInfoOptimizationRemark

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 326 · function

```
llvm::DiagnosticInfoOptimizationRemark::DiagnosticInfoOptimizationRemark(const char * PassName,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

AST · строки 326–329

```
328 Инициализирует — : DiagnosticInfoOptimizationBase(DK_OptimizationRemark, DS_Remark, PassName, Fn, DLoc, Msg)
329 Пустое тело функции.
```

<a id="sym-1925095"></a>

## llvm::DiagnosticInfoOptimizationRemark::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 331 · function

```
bool llvm::DiagnosticInfoOptimizationRemark::classof(const DiagnosticInfo * DI)
```

AST · строки 331–333

```
332 Возвращает DI->getKind() == DK_OptimizationRemark
```

<a id="sym-1925096"></a>

## llvm::DiagnosticInfoOptimizationRemark::isEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 336 · prototype

```
bool llvm::DiagnosticInfoOptimizationRemark::isEnabled() const
```

Комментарий исходника

```
\see DiagnosticInfoOptimizationBase::isEnabled.
```

<a id="sym-1925097"></a>

## llvm::DiagnosticInfoOptimizationRemarkMissed::DiagnosticInfoOptimizationRemarkMissed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 351 · function

```
llvm::DiagnosticInfoOptimizationRemarkMissed::DiagnosticInfoOptimizationRemarkMissed(const char * PassName,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

AST · строки 351–355

```
354 Инициализирует — : DiagnosticInfoOptimizationBase(DK_OptimizationRemarkMissed, DS_Remark, PassName, Fn, DLoc, Msg)
355 Пустое тело функции.
```

<a id="sym-1925098"></a>

## llvm::DiagnosticInfoOptimizationRemarkMissed::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 357 · function

```
bool llvm::DiagnosticInfoOptimizationRemarkMissed::classof(const DiagnosticInfo * DI)
```

AST · строки 357–359

```
358 Возвращает DI->getKind() == DK_OptimizationRemarkMissed
```

<a id="sym-1925099"></a>

## llvm::DiagnosticInfoOptimizationRemarkMissed::isEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 362 · prototype

```
bool llvm::DiagnosticInfoOptimizationRemarkMissed::isEnabled() const
```

Комментарий исходника

```
\see DiagnosticInfoOptimizationBase::isEnabled.
```

<a id="sym-1925100"></a>

## llvm::DiagnosticInfoOptimizationRemarkAnalysis::DiagnosticInfoOptimizationRemarkAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 377 · function

```
llvm::DiagnosticInfoOptimizationRemarkAnalysis::DiagnosticInfoOptimizationRemarkAnalysis(const char * PassName,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

AST · строки 377–382

```
381 Инициализирует — : DiagnosticInfoOptimizationBase(DK_OptimizationRemarkAnalysis, DS_Remark, PassName, Fn, DLoc, Msg)
382 Пустое тело функции.
```

<a id="sym-1925101"></a>

## llvm::DiagnosticInfoOptimizationRemarkAnalysis::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 384 · function

```
bool llvm::DiagnosticInfoOptimizationRemarkAnalysis::classof(const DiagnosticInfo * DI)
```

AST · строки 384–386

```
385 Возвращает DI->getKind() == DK_OptimizationRemarkAnalysis
```

<a id="sym-1925102"></a>

## llvm::DiagnosticInfoOptimizationRemarkAnalysis::isEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 389 · prototype

```
bool llvm::DiagnosticInfoOptimizationRemarkAnalysis::isEnabled() const
```

Комментарий исходника

```
\see DiagnosticInfoOptimizationBase::isEnabled.
```

<a id="sym-1925103"></a>

## llvm::DiagnosticInfoMIRParser::DiagnosticInfoMIRParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 397 · function

```
llvm::DiagnosticInfoMIRParser::DiagnosticInfoMIRParser(DiagnosticSeverity Severity,const SMDiagnostic & Diagnostic)
```

AST · строки 397–399

```
399 Инициализирует — : DiagnosticInfo(DK_MIRParser, Severity), Diagnostic(Diagnostic)
399 Пустое тело функции.
```

<a id="sym-1925104"></a>

## llvm::DiagnosticInfoMIRParser::getDiagnostic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 401 · function

```
const SMDiagnostic & llvm::DiagnosticInfoMIRParser::getDiagnostic() const
```

Границы Ctags · строки 401–401

```
401 Возвращает Diagnostic
```

<a id="sym-1925105"></a>

## llvm::DiagnosticInfoMIRParser::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 403 · prototype

```
void llvm::DiagnosticInfoMIRParser::print(DiagnosticPrinter & DP) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925106"></a>

## llvm::DiagnosticInfoMIRParser::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 405 · function

```
bool llvm::DiagnosticInfoMIRParser::classof(const DiagnosticInfo * DI)
```

AST · строки 405–407

```
406 Возвращает DI->getKind() == DK_MIRParser
```

<a id="sym-1925107"></a>

## llvm::DEFINE_SIMPLE_CONVERSION_FUNCTIONS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 411 · prototype

```
llvm::DEFINE_SIMPLE_CONVERSION_FUNCTIONS(DiagnosticInfo,LLVMDiagnosticInfoRef)
```

[Одноимённые определения макроса](macros.md#macro-448)

Комментарий исходника

```
Create wrappers for C Binding types (see CBindingWrapping.h).
```

<a id="sym-1925108"></a>

## llvm::emitOptimizationRemarkMissed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 428 · prototype

```
void llvm::emitOptimizationRemarkMissed(LLVMContext & Ctx,const char * PassName,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

Комментарий исходника

```
Emit an optimization-missed message. \p PassName is the name of the
pass emitting the message. If -Rpass-missed= is given and \p PassName
matches the regular expression in -Rpass, then the remark will be
emitted. \p Fn is the function triggering the remark, \p DLoc is the
debug location where the diagnostic is generated. \p Msg is the
message string to use.
```

<a id="sym-1925109"></a>

## llvm::emitOptimizationRemarkAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 438 · prototype

```
void llvm::emitOptimizationRemarkAnalysis(LLVMContext & Ctx,const char * PassName,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

Комментарий исходника

```
Emit an optimization analysis remark message. \p PassName is the name of
the pass emitting the message. If -Rpass-analysis= is given and \p
PassName matches the regular expression in -Rpass, then the remark will be
emitted. \p Fn is the function triggering the remark, \p DLoc is the debug
location where the diagnostic is generated. \p Msg is the message string
to use.
```

<a id="sym-1925110"></a>

## llvm::DiagnosticInfoOptimizationFailure::DiagnosticInfoOptimizationFailure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 452 · function

```
llvm::DiagnosticInfoOptimizationFailure::DiagnosticInfoOptimizationFailure(const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

AST · строки 452–455

```
454 Инициализирует — : DiagnosticInfoOptimizationBase(DK_OptimizationFailure, DS_Warning, nullptr, Fn, DLoc, Msg)
455 Пустое тело функции.
```

<a id="sym-1925111"></a>

## llvm::DiagnosticInfoOptimizationFailure::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 457 · function

```
bool llvm::DiagnosticInfoOptimizationFailure::classof(const DiagnosticInfo * DI)
```

AST · строки 457–459

```
458 Возвращает DI->getKind() == DK_OptimizationFailure
```

<a id="sym-1925112"></a>

## llvm::DiagnosticInfoOptimizationFailure::isEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 462 · prototype

```
bool llvm::DiagnosticInfoOptimizationFailure::isEnabled() const
```

Комментарий исходника

```
\see DiagnosticInfoOptimizationBase::isEnabled.
```

<a id="sym-1925113"></a>

## llvm::emitLoopVectorizeWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 468 · prototype

```
void llvm::emitLoopVectorizeWarning(LLVMContext & Ctx,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

Комментарий исходника

```
Emit a warning when loop vectorization is specified but fails. \p Fn is the
function triggering the warning, \p DLoc is the debug location where the
diagnostic is generated. \p Msg is the message string to use.
```

<a id="sym-1925114"></a>

## llvm::emitLoopInterleaveWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 474 · prototype

```
void llvm::emitLoopInterleaveWarning(LLVMContext & Ctx,const Function & Fn,const DebugLoc & DLoc,const Twine & Msg)
```

Комментарий исходника

```
Emit a warning when loop interleaving is specified but fails. \p Fn is the
function triggering the warning, \p DLoc is the debug location where the
diagnostic is generated. \p Msg is the message string to use.
```

<a id="sym-1925115"></a>

## llvm::DiagnosticInfoDxil::DiagnosticInfoDxil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 500 · function

```
llvm::DiagnosticInfoDxil::DiagnosticInfoDxil(const Function * F,const Twine & MsgStr,DiagnosticSeverity Severity)
```

AST · строки 500–502

```
500 Инициализирует — : DiagnosticInfo(DK_DXIL, Severity), Func(F), MsgStr(MsgStr)
502 Пустое тело функции.
```

<a id="sym-1925116"></a>

## llvm::DiagnosticInfoDxil::DiagnosticInfoDxil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 503 · prototype

```
llvm::DiagnosticInfoDxil::DiagnosticInfoDxil(const Function * F,const DILocation * Loc,const Twine & MsgStr,DiagnosticSeverity Severity=DS_Error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925117"></a>

## llvm::DiagnosticInfoDxil::DiagnosticInfoDxil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 505 · prototype

```
llvm::DiagnosticInfoDxil::DiagnosticInfoDxil(const Function * F,const DIGlobalVariable * DGV,const Twine & MsgStr,DiagnosticSeverity Severity=DS_Error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925118"></a>

## llvm::DiagnosticInfoDxil::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 508 · function

```
const Function * llvm::DiagnosticInfoDxil::getFunction() const
```

AST · строки 508–508

```
508 Возвращает Func
```

<a id="sym-1925119"></a>

## llvm::DiagnosticInfoDxil::getMsgStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 509 · function

```
const Twine & llvm::DiagnosticInfoDxil::getMsgStr() const
```

Границы Ctags · строки 509–509

```
509 Возвращает MsgStr
```

<a id="sym-1925120"></a>

## llvm::DiagnosticInfoDxil::hasLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 510 · function

```
bool llvm::DiagnosticInfoDxil::hasLocation() const
```

AST · строки 510–510

```
510 Возвращает HasLocation
```

<a id="sym-1925121"></a>

## llvm::DiagnosticInfoDxil::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 511 · function

```
unsigned llvm::DiagnosticInfoDxil::getLine() const
```

AST · строки 511–511

```
511 Возвращает Line
```

<a id="sym-1925122"></a>

## llvm::DiagnosticInfoDxil::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 512 · function

```
unsigned llvm::DiagnosticInfoDxil::getColumn() const
```

AST · строки 512–512

```
512 Возвращает Column
```

<a id="sym-1925123"></a>

## llvm::DiagnosticInfoDxil::getFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 513 · function

```
StringRef llvm::DiagnosticInfoDxil::getFileName() const
```

AST · строки 513–513

```
513 Возвращает FileName
```

<a id="sym-1925124"></a>

## llvm::DiagnosticInfoDxil::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 516 · prototype

```
void llvm::DiagnosticInfoDxil::print(DiagnosticPrinter & DP) const
```

Комментарий исходника

```
\see DiagnosticInfo::print.
```

<a id="sym-1925125"></a>

## llvm::DiagnosticInfoDxil::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticInfo.h, строка 518 · function

```
bool llvm::DiagnosticInfoDxil::classof(const DiagnosticInfo * DI)
```

AST · строки 518–520

```
519 Возвращает DI->getKind() == DK_DXIL
```

<a id="sym-1925126"></a>

## llvm::DiagnosticPrinter::~DiagnosticPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 33 · function

```
llvm::DiagnosticPrinter::~DiagnosticPrinter()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1925127"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 36 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(char C)
```

Явное объявление · строки 36–36

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925128"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 37 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(unsigned char C)
```

Явное объявление · строки 37–37

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925129"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 38 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(signed char C)
```

Явное объявление · строки 38–38

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925130"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 39 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(StringRef Str)
```

Явное объявление · строки 39–39

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925131"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 40 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(const char * Str)
```

Явное объявление · строки 40–40

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925132"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 41 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(const std::string & Str)
```

Явное объявление · строки 41–41

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925133"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 42 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(unsigned long N)
```

Явное объявление · строки 42–42

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925134"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 43 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(long N)
```

Явное объявление · строки 43–43

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925135"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 44 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(unsigned long long N)
```

Явное объявление · строки 44–44

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925136"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 45 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(long long N)
```

Явное объявление · строки 45–45

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925137"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 46 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(const void * P)
```

Явное объявление · строки 46–46

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925138"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 47 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(unsigned int N)
```

Явное объявление · строки 47–47

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925139"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 48 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(int N)
```

Явное объявление · строки 48–48

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925140"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 49 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(double N)
```

Явное объявление · строки 49–49

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925141"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 50 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(const Twine & Str)
```

Явное объявление · строки 50–50

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925142"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 53 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(const Value & V)
```

Явное объявление · строки 53–53

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925143"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 54 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(const Module & M)
```

Явное объявление · строки 54–54

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925144"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 57 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(const SMDiagnostic & Diag)
```

Явное объявление · строки 57–57

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925145"></a>

## llvm::DiagnosticPrinter::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 59 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinter::operator <<(std::ios_base & (* iomanip)(std::ios_base &))
```

Явное объявление · строки 59–59

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1925146"></a>

## llvm::DiagnosticPrinterRawOStream::DiagnosticPrinterRawOStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 68 · function

```
llvm::DiagnosticPrinterRawOStream::DiagnosticPrinterRawOStream(raw_ostream & Stream)
```

AST · строки 68–68

```
68 Инициализирует — : Stream(Stream)
68 Пустое тело функции.
```

<a id="sym-1925147"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 71 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(char C)
```

Комментарий исходника

```
Simple types.
```

<a id="sym-1925148"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 72 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(unsigned char C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925149"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 73 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(signed char C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925150"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 74 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(StringRef Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925151"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 75 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(const char * Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925152"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 76 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(const std::string & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925153"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 77 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(unsigned long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925154"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 78 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925155"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 79 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(unsigned long long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925156"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 80 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(long long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925157"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 81 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(const void * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925158"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 82 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(unsigned int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925159"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 83 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925160"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 84 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(double N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925161"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 85 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(const Twine & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925162"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 88 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(const Value & V)
```

Комментарий исходника

```
IR related types.
```

<a id="sym-1925163"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 89 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(const Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925164"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 92 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(const SMDiagnostic & Diag)
```

Комментарий исходника

```
Other types.
```

<a id="sym-1925165"></a>

## llvm::DiagnosticPrinterRawOStream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/DiagnosticPrinter.h, строка 93 · prototype

```
DiagnosticPrinter & llvm::DiagnosticPrinterRawOStream::operator <<(std::ios_base & (* iomanip)(std::ios_base &))
```

Реализация для этой записи пока не установлена.

<a id="sym-1925166"></a>

## llvm::Calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 42 · prototype

```
void llvm::Calculate(DominatorTreeBase<GraphTraits<BasicBlock * >::NodeType> & DT,Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925167"></a>

## llvm::BasicBlockEdge::BasicBlockEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 54 · function

```
llvm::BasicBlockEdge::BasicBlockEdge(const BasicBlock * Start_,const BasicBlock * End_)
```

AST · строки 54–55

```
54 Инициализирует — : Start(Start_), End(End_)
55 Пустое тело функции.
```

<a id="sym-1925168"></a>

## llvm::BasicBlockEdge::getStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 56 · function

```
const BasicBlock * llvm::BasicBlockEdge::getStart() const
```

AST · строки 56–58

```
57 Возвращает Start
```

<a id="sym-1925169"></a>

## llvm::BasicBlockEdge::getEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 59 · function

```
const BasicBlock * llvm::BasicBlockEdge::getEnd() const
```

AST · строки 59–61

```
60 Возвращает End
```

<a id="sym-1925170"></a>

## llvm::BasicBlockEdge::isSingleEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 62 · prototype

```
bool llvm::BasicBlockEdge::isSingleEdge() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925171"></a>

## llvm::DominatorTree::DominatorTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 71 · function

```
llvm::DominatorTree::DominatorTree()
```

AST · строки 71–71

```
71 Инициализирует — : DominatorTreeBase<BasicBlock>(false)
71 Пустое тело функции.
```

<a id="sym-1925172"></a>

## llvm::DominatorTree::DominatorTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 73 · function

```
llvm::DominatorTree::DominatorTree(DominatorTree && Arg)
```

AST · строки 73–74

```
74 Инициализирует — : Base(std::move(static_cast<Base &>(Arg)))
74 Пустое тело функции.
```

<a id="sym-1925173"></a>

## llvm::DominatorTree::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 75 · function

```
DominatorTree & llvm::DominatorTree::operator =(DominatorTree && RHS)
```

Границы Ctags · строки 75–78

```
76 Вызывает Base::operator=(std::move(static_cast<Base &>(RHS)))
77 Возвращает *this
```

<a id="sym-1925174"></a>

## llvm::DominatorTree::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 82 · function

```
bool llvm::DominatorTree::compare(const DominatorTree & Other) const
```

AST · строки 82–93

```
83 Объявляет — const DomTreeNode *R = getRootNode();
84 Объявляет — const DomTreeNode *OtherR = Other.getRootNode();
86 Если (!R || !OtherR || R->getBlock() != OtherR->getBlock())
87   Возвращает true
89 Если (Base::compare(Other))
90   Возвращает true
92 Возвращает false
```

<a id="sym-1925175"></a>

## llvm::DominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 102 · prototype

```
bool llvm::DominatorTree::dominates(const Instruction * Def,const Use & U) const
```

Комментарий исходника

```
\brief Return true if Def dominates a use in User.

This performs the special checks necessary if Def and User are in the same
basic block. Note that Def doesn't dominate a use in Def itself!
```

<a id="sym-1925176"></a>

## llvm::DominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 103 · prototype

```
bool llvm::DominatorTree::dominates(const Instruction * Def,const Instruction * User) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925177"></a>

## llvm::DominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 104 · prototype

```
bool llvm::DominatorTree::dominates(const Instruction * Def,const BasicBlock * BB) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925178"></a>

## llvm::DominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 105 · prototype

```
bool llvm::DominatorTree::dominates(const BasicBlockEdge & BBE,const Use & U) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925179"></a>

## llvm::DominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 106 · prototype

```
bool llvm::DominatorTree::dominates(const BasicBlockEdge & BBE,const BasicBlock * BB) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925180"></a>

## llvm::DominatorTree::isReachableFromEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 112 · prototype

```
bool llvm::DominatorTree::isReachableFromEntry(const Use & U) const
```

Комментарий исходника

```
\brief Provide an overload for a Use.
```

<a id="sym-1925181"></a>

## llvm::DominatorTree::verifyDomTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 118 · prototype

```
void llvm::DominatorTree::verifyDomTree() const
```

Комментарий исходника

```
\brief Verify the correctness of the domtree by re-computing it.

This should only be used for debugging as it aborts the program if the
verification fails.
```

<a id="sym-1925182"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 129 · function

```
NodeType * llvm::GraphTraits::getEntryNode(NodeType * N)
```

AST · строки 129–131

```
130 Возвращает N
```

<a id="sym-1925183"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 132 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает N->begin()
```

<a id="sym-1925184"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 135 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает N->end()
```

<a id="sym-1925185"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 141 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(DomTreeNode * N)
```

AST · строки 141–143

```
142 Возвращает df_begin(getEntryNode(N))
```

<a id="sym-1925186"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 145 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(DomTreeNode * N)
```

AST · строки 145–147

```
146 Возвращает df_end(getEntryNode(N))
```

<a id="sym-1925187"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 152 · function

```
NodeType * llvm::GraphTraits::getEntryNode(DominatorTree * DT)
```

Возвращает результат DT->getRootNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–154

```
153 Возвращает DT->getRootNode()
```

<a id="sym-1925188"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 156 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(DominatorTree * N)
```

AST · строки 156–158

```
157 Возвращает df_begin(getEntryNode(N))
```

<a id="sym-1925189"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 160 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(DominatorTree * N)
```

AST · строки 160–162

```
161 Возвращает df_end(getEntryNode(N))
```

<a id="sym-1925190"></a>

## llvm::DominatorTreeAnalysis::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 172 · function

```
void * llvm::DominatorTreeAnalysis::ID()
```

AST · строки 172–172

```
172 Возвращает (void *)&PassID
```

<a id="sym-1925191"></a>

## llvm::DominatorTreeAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 175 · prototype

```
DominatorTree llvm::DominatorTreeAnalysis::run(Function & F)
```

Комментарий исходника

```
\brief Run the analysis pass over a function and produce a dominator tree.
```

<a id="sym-1925192"></a>

## llvm::DominatorTreeAnalysis::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 178 · function

```
StringRef llvm::DominatorTreeAnalysis::name()
```

AST · строки 178–178

```
178 Возвращает "DominatorTreeAnalysis"
```

<a id="sym-1925193"></a>

## llvm::DominatorTreePrinterPass::DominatorTreePrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 189 · prototype

```
llvm::DominatorTreePrinterPass::DominatorTreePrinterPass(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925194"></a>

## llvm::DominatorTreePrinterPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 190 · prototype

```
PreservedAnalyses llvm::DominatorTreePrinterPass::run(Function & F,AnalysisManager<Function> * AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925195"></a>

## llvm::DominatorTreePrinterPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 192 · function

```
StringRef llvm::DominatorTreePrinterPass::name()
```

AST · строки 192–192

```
192 Возвращает "DominatorTreePrinterPass"
```

<a id="sym-1925196"></a>

## llvm::DominatorTreeVerifierPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 197 · prototype

```
PreservedAnalyses llvm::DominatorTreeVerifierPass::run(Function & F,AnalysisManager<Function> * AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925197"></a>

## llvm::DominatorTreeVerifierPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 199 · function

```
StringRef llvm::DominatorTreeVerifierPass::name()
```

AST · строки 199–199

```
199 Возвращает "DominatorTreeVerifierPass"
```

<a id="sym-1925198"></a>

## llvm::DominatorTreeWrapperPass::DominatorTreeWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 209 · function

```
llvm::DominatorTreeWrapperPass::DominatorTreeWrapperPass()
```

AST · строки 209–211

```
209 Инициализирует — : FunctionPass(ID)
210 Вызывает initializeDominatorTreeWrapperPassPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1925199"></a>

## llvm::DominatorTreeWrapperPass::getDomTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 213 · function

```
DominatorTree & llvm::DominatorTreeWrapperPass::getDomTree()
```

Границы Ctags · строки 213–213

```
213 Возвращает DT
```

<a id="sym-1925200"></a>

## llvm::DominatorTreeWrapperPass::getDomTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 214 · function

```
const DominatorTree & llvm::DominatorTreeWrapperPass::getDomTree() const
```

Границы Ctags · строки 214–214

```
214 Возвращает DT
```

<a id="sym-1925201"></a>

## llvm::DominatorTreeWrapperPass::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 216 · prototype

```
bool llvm::DominatorTreeWrapperPass::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925202"></a>

## llvm::DominatorTreeWrapperPass::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 218 · prototype

```
void llvm::DominatorTreeWrapperPass::verifyAnalysis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925203"></a>

## llvm::DominatorTreeWrapperPass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 220 · function

```
void llvm::DominatorTreeWrapperPass::getAnalysisUsage(AnalysisUsage & AU) const
```

Передаёт управление AU.setPreservesAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–222

```
221 Вызывает AU.setPreservesAll()
```

<a id="sym-1925204"></a>

## llvm::DominatorTreeWrapperPass::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 224 · function

```
void llvm::DominatorTreeWrapperPass::releaseMemory()
```

Передаёт управление DT.releaseMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает DT.releaseMemory()
```

<a id="sym-1925205"></a>

## llvm::DominatorTreeWrapperPass::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Dominators.h, строка 226 · prototype

```
void llvm::DominatorTreeWrapperPass::print(raw_ostream & OS,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925206"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 39 · function

```
Argument * llvm::ilist_traits::createSentinel() const
```

AST · строки 39–41

```
40 Возвращает static_cast<Argument*>(&Sentinel)
```

<a id="sym-1925207"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 42 · function

```
void llvm::ilist_traits::destroySentinel(Argument *)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1925208"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 44 · function

```
Argument * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает createSentinel()
```

<a id="sym-1925209"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 45 · function

```
Argument * llvm::ilist_traits::ensureHead(Argument *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает createSentinel()
```

<a id="sym-1925210"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 46 · function

```
void llvm::ilist_traits::noteHead(Argument *,Argument *)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1925211"></a>

## llvm::ilist_traits::getSymTab

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 48 · prototype

```
ValueSymbolTable * llvm::ilist_traits::getSymTab(Function * ItemParent)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1926.md#sym-1925344) · [вариант 2](symbols-1926.md#sym-1925345)

<a id="sym-1925212"></a>

## llvm::Function::setGlobalObjectBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 88 · function

```
void llvm::Function::setGlobalObjectBit(unsigned Mask,bool Value)
```

AST · строки 88–91

```
89 Вызывает setGlobalObjectSubClassData((~Mask & getGlobalObjectSubClassData()) | (Value ? Mask : 0u))
```

<a id="sym-1925213"></a>

## llvm::Function::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 95 · prototype

```
void llvm::Function::setParent(Module * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925214"></a>

## llvm::Function::hasLazyArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 101 · function

```
bool llvm::Function::hasLazyArguments() const
```

AST · строки 101–103

```
102 Возвращает getSubclassDataFromValue() & (1<<0)
```

<a id="sym-1925215"></a>

## llvm::Function::CheckLazyArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 104 · function

```
void llvm::Function::CheckLazyArguments() const
```

AST · строки 104–107

```
105 Если (hasLazyArguments())
106   Вызывает BuildLazyArguments()
```

<a id="sym-1925216"></a>

## llvm::Function::BuildLazyArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 108 · prototype

```
void llvm::Function::BuildLazyArguments() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 106](symbols-1926.md#sym-1925215)

<a id="sym-1925217"></a>

## llvm::Function::Function

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 110 · prototype

```
llvm::Function::Function(const Function &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925218"></a>

## llvm::Function::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 111 · prototype

```
void llvm::Function::operator =(const Function &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925219"></a>

## llvm::Function::Function

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 117 · prototype

```
llvm::Function::Function(FunctionType * Ty,LinkageTypes Linkage,const Twine & N="",Module * M=nullptr)
```

Комментарий исходника

```
Function ctor - If the (optional) Module argument is specified, the
function is automatically inserted into the end of the function list for
the module.
```

<a id="sym-1925220"></a>

## llvm::Function::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 121 · function

```
Function * llvm::Function::Create(FunctionType * Ty,LinkageTypes Linkage,const Twine & N="",Module * M=nullptr)
```

AST · строки 121–124

```
123 Возвращает new(1) Function(Ty, Linkage, N, M)
```

<a id="sym-1925221"></a>

## llvm::Function::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 129 · prototype

```
llvm::Function::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
\brief Provide fast operand accessors
```

<a id="sym-1925222"></a>

## llvm::Function::hasPersonalityFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 132 · function

```
bool llvm::Function::hasPersonalityFn() const
```

AST · строки 132–132

```
132 Возвращает getNumOperands() != 0
```

<a id="sym-1925223"></a>

## llvm::Function::getPersonalityFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 133 · function

```
Constant * llvm::Function::getPersonalityFn() const
```

AST · строки 133–136

```
134 Вызывает assert(hasPersonalityFn())
135 Возвращает cast<Constant>(Op<0>())
```

<a id="sym-1925224"></a>

## llvm::Function::setPersonalityFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 137 · prototype

```
void llvm::Function::setPersonalityFn(Constant * C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925225"></a>

## llvm::Function::getReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 139 · prototype

```
Type * llvm::Function::getReturnType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925226"></a>

## llvm::Function::getFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 140 · prototype

```
FunctionType * llvm::Function::getFunctionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925227"></a>

## llvm::Function::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 144 · prototype

```
LLVMContext & llvm::Function::getContext() const
```

Комментарий исходника

```
getContext - Return a reference to the LLVMContext associated with this
function.
```

<a id="sym-1925228"></a>

## llvm::Function::isVarArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 148 · prototype

```
bool llvm::Function::isVarArg() const
```

Комментарий исходника

```
isVarArg - Return true if this function takes a variable number of
arguments.
```

<a id="sym-1925229"></a>

## llvm::Function::isMaterializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 150 · prototype

```
bool llvm::Function::isMaterializable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925230"></a>

## llvm::Function::setIsMaterializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 151 · prototype

```
void llvm::Function::setIsMaterializable(bool V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925231"></a>

## llvm::Function::getIntrinsicID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 159 · function

```
Intrinsic::ID llvm::Function::getIntrinsicID() const
```

AST · строки 159–159

```
159 Возвращает IntID
```

<a id="sym-1925232"></a>

## llvm::Function::isIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 160 · function

```
bool llvm::Function::isIntrinsic() const
```

AST · строки 160–163

```
161 Вызывает assert(getName().startswith("llvm.") == HasLLVMReservedName && "Mismatch between cached intrinsic check and immediate")
162 Возвращает HasLLVMReservedName
```

<a id="sym-1925233"></a>

## llvm::Function::recalculateIntrinsicID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 170 · prototype

```
void llvm::Function::recalculateIntrinsicID()
```

Комментарий исходника

```
\brief Recalculate the ID for this function if it is an Intrinsic defined
in llvm/Intrinsics.h.  Sets the intrinsic ID to Intrinsic::not_intrinsic
if the name of this function does not match an intrinsic in that header.
Note, this method does not need to be called directly, as it is called
from Value::setName() whenever the name of this function changes.
```

<a id="sym-1925234"></a>

## llvm::Function::getCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 175 · function

```
CallingConv::ID llvm::Function::getCallingConv() const
```

AST · строки 175–177

```
176 Возвращает static_cast<CallingConv::ID>(getSubclassDataFromValue() >> 3)
```

<a id="sym-1925235"></a>

## llvm::Function::setCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 178 · function

```
void llvm::Function::setCallingConv(CallingConv::ID CC)
```

AST · строки 178–181

```
179 Вызывает setValueSubclassData((getSubclassDataFromValue() & 7) | (static_cast<unsigned>(CC) << 3))
```

<a id="sym-1925236"></a>

## llvm::Function::getAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 184 · function

```
AttributeSet llvm::Function::getAttributes() const
```

AST · строки 184–184

```
184 Возвращает AttributeSets
```

<a id="sym-1925237"></a>

## llvm::Function::setAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 187 · function

```
void llvm::Function::setAttributes(AttributeSet attrs)
```

Выполняет присваивание AttributeSets из attrs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–187

```
187 Записывает в AttributeSets значение attrs
```

<a id="sym-1925238"></a>

## llvm::Function::addFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 190 · function

```
void llvm::Function::addFnAttr(Attribute::AttrKind N)
```

AST · строки 190–193

```
191 Вызывает setAttributes(AttributeSets.addAttribute(getContext(), AttributeSet::FunctionIndex, N))
```

<a id="sym-1925239"></a>

## llvm::Function::removeFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 196 · function

```
void llvm::Function::removeFnAttr(Attribute::AttrKind N)
```

AST · строки 196–199

```
197 Вызывает setAttributes(AttributeSets.removeAttribute( getContext(), AttributeSet::FunctionIndex, N))
```

<a id="sym-1925240"></a>

## llvm::Function::addFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 202 · function

```
void llvm::Function::addFnAttr(StringRef Kind)
```

AST · строки 202–206

```
203 Вызывает setAttributes( AttributeSets.addAttribute(getContext(), AttributeSet::FunctionIndex, Kind))
```

<a id="sym-1925241"></a>

## llvm::Function::addFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 207 · function

```
void llvm::Function::addFnAttr(StringRef Kind,StringRef Value)
```

AST · строки 207–211

```
208 Вызывает setAttributes( AttributeSets.addAttribute(getContext(), AttributeSet::FunctionIndex, Kind, Value))
```

<a id="sym-1925242"></a>

## llvm::Function::setEntryCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 214 · prototype

```
void llvm::Function::setEntryCount(uint64_t Count)
```

Комментарий исходника

```
Set the entry count for this function.
```

<a id="sym-1925243"></a>

## llvm::Function::getEntryCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 217 · prototype

```
Optional<uint64_t> llvm::Function::getEntryCount() const
```

Комментарий исходника

```
Get the entry count for this function.
```

<a id="sym-1925244"></a>

## llvm::Function::hasFnAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 220 · function

```
bool llvm::Function::hasFnAttribute(Attribute::AttrKind Kind) const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Kind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Kind)
```

<a id="sym-1925245"></a>

## llvm::Function::hasFnAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 223 · function

```
bool llvm::Function::hasFnAttribute(StringRef Kind) const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Kind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Kind)
```

<a id="sym-1925246"></a>

## llvm::Function::getFnAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 228 · function

```
Attribute llvm::Function::getFnAttribute(Attribute::AttrKind Kind) const
```

Возвращает результат AttributeSets.getAttribute с аргументами AttributeSet::FunctionIndex, Kind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает AttributeSets.getAttribute(AttributeSet::FunctionIndex, Kind)
```

<a id="sym-1925247"></a>

## llvm::Function::getFnAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 231 · function

```
Attribute llvm::Function::getFnAttribute(StringRef Kind) const
```

Возвращает результат AttributeSets.getAttribute с аргументами AttributeSet::FunctionIndex, Kind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–233

```
232 Возвращает AttributeSets.getAttribute(AttributeSet::FunctionIndex, Kind)
```

<a id="sym-1925248"></a>

## llvm::Function::getFnStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 236 · function

```
unsigned llvm::Function::getFnStackAlignment() const
```

Возвращает результат AttributeSets.getStackAlignment с аргументами AttributeSet::FunctionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–238

```
237 Возвращает AttributeSets.getStackAlignment(AttributeSet::FunctionIndex)
```

<a id="sym-1925249"></a>

## llvm::Function::hasGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 242 · prototype

```
bool llvm::Function::hasGC() const
```

Комментарий исходника

```
hasGC/getGC/setGC/clearGC - The name of the garbage collection algorithm
to use during code generation.
```

<a id="sym-1925250"></a>

## llvm::Function::getGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 243 · prototype

```
const char * llvm::Function::getGC() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925251"></a>

## llvm::Function::setGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 244 · prototype

```
void llvm::Function::setGC(const char * Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925252"></a>

## llvm::Function::clearGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 245 · prototype

```
void llvm::Function::clearGC()
```

Реализация для этой записи пока не установлена.

<a id="sym-1925253"></a>

## llvm::Function::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 248 · prototype

```
void llvm::Function::addAttribute(unsigned i,Attribute::AttrKind attr)
```

Комментарий исходника

```
@brief adds the attribute to the list of attributes.
```

<a id="sym-1925254"></a>

## llvm::Function::addAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 251 · prototype

```
void llvm::Function::addAttributes(unsigned i,AttributeSet attrs)
```

Комментарий исходника

```
@brief adds the attributes to the list of attributes.
```

<a id="sym-1925255"></a>

## llvm::Function::removeAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 254 · prototype

```
void llvm::Function::removeAttributes(unsigned i,AttributeSet attr)
```

Комментарий исходника

```
@brief removes the attributes from the list of attributes.
```

<a id="sym-1925256"></a>

## llvm::Function::addDereferenceableAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 257 · prototype

```
void llvm::Function::addDereferenceableAttr(unsigned i,uint64_t Bytes)
```

Комментарий исходника

```
@brief adds the dereferenceable attribute to the list of attributes.
```

<a id="sym-1925257"></a>

## llvm::Function::addDereferenceableOrNullAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 261 · prototype

```
void llvm::Function::addDereferenceableOrNullAttr(unsigned i,uint64_t Bytes)
```

Комментарий исходника

```
@brief adds the dereferenceable_or_null attribute to the list of
attributes.
```

<a id="sym-1925258"></a>

## llvm::Function::getParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 264 · function

```
unsigned llvm::Function::getParamAlignment(unsigned i) const
```

Возвращает результат AttributeSets.getParamAlignment с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–266

```
265 Возвращает AttributeSets.getParamAlignment(i)
```

<a id="sym-1925259"></a>

## llvm::Function::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 270 · function

```
uint64_t llvm::Function::getDereferenceableBytes(unsigned i) const
```

Возвращает результат AttributeSets.getDereferenceableBytes с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–272

```
271 Возвращает AttributeSets.getDereferenceableBytes(i)
```

<a id="sym-1925260"></a>

## llvm::Function::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 276 · function

```
uint64_t llvm::Function::getDereferenceableOrNullBytes(unsigned i) const
```

Возвращает результат AttributeSets.getDereferenceableOrNullBytes с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–278

```
277 Возвращает AttributeSets.getDereferenceableOrNullBytes(i)
```

<a id="sym-1925261"></a>

## llvm::Function::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 281 · function

```
bool llvm::Function::doesNotAccessMemory() const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ReadNone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
282 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::ReadNone)
```

<a id="sym-1925262"></a>

## llvm::Function::setDoesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 285 · function

```
void llvm::Function::setDoesNotAccessMemory()
```

Передаёт управление addFnAttr с аргументами Attribute::ReadNone. Сам вызов записан как отдельная инструкция.

AST · строки 285–287

```
286 Вызывает addFnAttr(Attribute::ReadNone)
```

<a id="sym-1925263"></a>

## llvm::Function::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 290 · function

```
bool llvm::Function::onlyReadsMemory() const
```

AST · строки 290–294

```
291 Возвращает doesNotAccessMemory() || AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::ReadOnly)
```

<a id="sym-1925264"></a>

## llvm::Function::setOnlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 295 · function

```
void llvm::Function::setOnlyReadsMemory()
```

Передаёт управление addFnAttr с аргументами Attribute::ReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 295–297

```
296 Вызывает addFnAttr(Attribute::ReadOnly)
```

<a id="sym-1925265"></a>

## llvm::Function::onlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 301 · function

```
bool llvm::Function::onlyAccessesArgMemory() const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ArgMemOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
302 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::ArgMemOnly)
```

<a id="sym-1925266"></a>

## llvm::Function::setOnlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 305 · function

```
void llvm::Function::setOnlyAccessesArgMemory()
```

Передаёт управление addFnAttr с аргументами Attribute::ArgMemOnly. Сам вызов записан как отдельная инструкция.

AST · строки 305–307

```
306 Вызывает addFnAttr(Attribute::ArgMemOnly)
```

<a id="sym-1925267"></a>

## llvm::Function::doesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 310 · function

```
bool llvm::Function::doesNotReturn() const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoReturn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
311 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::NoReturn)
```

<a id="sym-1925268"></a>

## llvm::Function::setDoesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 314 · function

```
void llvm::Function::setDoesNotReturn()
```

Передаёт управление addFnAttr с аргументами Attribute::NoReturn. Сам вызов записан как отдельная инструкция.

AST · строки 314–316

```
315 Вызывает addFnAttr(Attribute::NoReturn)
```

<a id="sym-1925269"></a>

## llvm::Function::doesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 319 · function

```
bool llvm::Function::doesNotThrow() const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoUnwind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
320 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::NoUnwind)
```

<a id="sym-1925270"></a>

## llvm::Function::setDoesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 323 · function

```
void llvm::Function::setDoesNotThrow()
```

Передаёт управление addFnAttr с аргументами Attribute::NoUnwind. Сам вызов записан как отдельная инструкция.

AST · строки 323–325

```
324 Вызывает addFnAttr(Attribute::NoUnwind)
```

<a id="sym-1925271"></a>

## llvm::Function::cannotDuplicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 328 · function

```
bool llvm::Function::cannotDuplicate() const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoDuplicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
329 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::NoDuplicate)
```

<a id="sym-1925272"></a>

## llvm::Function::setCannotDuplicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 332 · function

```
void llvm::Function::setCannotDuplicate()
```

Передаёт управление addFnAttr с аргументами Attribute::NoDuplicate. Сам вызов записан как отдельная инструкция.

AST · строки 332–334

```
333 Вызывает addFnAttr(Attribute::NoDuplicate)
```

<a id="sym-1925273"></a>

## llvm::Function::isConvergent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 337 · function

```
bool llvm::Function::isConvergent() const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Attribute::Convergent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
338 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::Convergent)
```

<a id="sym-1925274"></a>

## llvm::Function::setConvergent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 341 · function

```
void llvm::Function::setConvergent()
```

Передаёт управление addFnAttr с аргументами Attribute::Convergent. Сам вызов записан как отдельная инструкция.

AST · строки 341–343

```
342 Вызывает addFnAttr(Attribute::Convergent)
```

<a id="sym-1925275"></a>

## llvm::Function::hasUWTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 348 · function

```
bool llvm::Function::hasUWTable() const
```

Возвращает результат AttributeSets.hasAttribute с аргументами AttributeSet::FunctionIndex, Attribute::UWTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
349 Возвращает AttributeSets.hasAttribute(AttributeSet::FunctionIndex, Attribute::UWTable)
```

<a id="sym-1925276"></a>

## llvm::Function::setHasUWTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 352 · function

```
void llvm::Function::setHasUWTable()
```

Передаёт управление addFnAttr с аргументами Attribute::UWTable. Сам вызов записан как отдельная инструкция.

AST · строки 352–354

```
353 Вызывает addFnAttr(Attribute::UWTable)
```

<a id="sym-1925277"></a>

## llvm::Function::needsUnwindTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 357 · function

```
bool llvm::Function::needsUnwindTableEntry() const
```

AST · строки 357–359

```
358 Возвращает hasUWTable() || !doesNotThrow()
```

<a id="sym-1925278"></a>

## llvm::Function::hasStructRetAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 363 · function

```
bool llvm::Function::hasStructRetAttr() const
```

AST · строки 363–366

```
364 Возвращает AttributeSets.hasAttribute(1, Attribute::StructRet) || AttributeSets.hasAttribute(2, Attribute::StructRet)
```

<a id="sym-1925279"></a>

## llvm::Function::doesNotAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 370 · function

```
bool llvm::Function::doesNotAlias(unsigned n) const
```

Возвращает результат AttributeSets.hasAttribute с аргументами n, Attribute::NoAlias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–372

```
371 Возвращает AttributeSets.hasAttribute(n, Attribute::NoAlias)
```

<a id="sym-1925280"></a>

## llvm::Function::setDoesNotAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 373 · function

```
void llvm::Function::setDoesNotAlias(unsigned n)
```

Передаёт управление addAttribute с аргументами n, Attribute::NoAlias. Сам вызов записан как отдельная инструкция.

AST · строки 373–375

```
374 Вызывает addAttribute(n, Attribute::NoAlias)
```

<a id="sym-1925281"></a>

## llvm::Function::doesNotCapture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 379 · function

```
bool llvm::Function::doesNotCapture(unsigned n) const
```

Возвращает результат AttributeSets.hasAttribute с аргументами n, Attribute::NoCapture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–381

```
380 Возвращает AttributeSets.hasAttribute(n, Attribute::NoCapture)
```

<a id="sym-1925282"></a>

## llvm::Function::setDoesNotCapture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 382 · function

```
void llvm::Function::setDoesNotCapture(unsigned n)
```

Передаёт управление addAttribute с аргументами n, Attribute::NoCapture. Сам вызов записан как отдельная инструкция.

AST · строки 382–384

```
383 Вызывает addAttribute(n, Attribute::NoCapture)
```

<a id="sym-1925283"></a>

## llvm::Function::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 386 · function

```
bool llvm::Function::doesNotAccessMemory(unsigned n) const
```

Возвращает результат AttributeSets.hasAttribute с аргументами n, Attribute::ReadNone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–388

```
387 Возвращает AttributeSets.hasAttribute(n, Attribute::ReadNone)
```

<a id="sym-1925284"></a>

## llvm::Function::setDoesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 389 · function

```
void llvm::Function::setDoesNotAccessMemory(unsigned n)
```

Передаёт управление addAttribute с аргументами n, Attribute::ReadNone. Сам вызов записан как отдельная инструкция.

AST · строки 389–391

```
390 Вызывает addAttribute(n, Attribute::ReadNone)
```

<a id="sym-1925285"></a>

## llvm::Function::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 393 · function

```
bool llvm::Function::onlyReadsMemory(unsigned n) const
```

AST · строки 393–396

```
394 Возвращает doesNotAccessMemory(n) || AttributeSets.hasAttribute(n, Attribute::ReadOnly)
```

<a id="sym-1925286"></a>

## llvm::Function::setOnlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 397 · function

```
void llvm::Function::setOnlyReadsMemory(unsigned n)
```

Передаёт управление addAttribute с аргументами n, Attribute::ReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 397–399

```
398 Вызывает addAttribute(n, Attribute::ReadOnly)
```

<a id="sym-1925287"></a>

## llvm::Function::copyAttributesFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 403 · prototype

```
void llvm::Function::copyAttributesFrom(const GlobalValue * Src)
```

Комментарий исходника

```
copyAttributesFrom - copy all additional attributes (those not needed to
create a Function) from the Function Src to this one.
```

<a id="sym-1925288"></a>

## llvm::Function::deleteBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 408 · function

```
void llvm::Function::deleteBody()
```

AST · строки 408–411

```
409 Вызывает dropAllReferences()
410 Вызывает setLinkage(ExternalLinkage)
```

<a id="sym-1925289"></a>

## llvm::Function::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 416 · prototype

```
void llvm::Function::removeFromParent()
```

Комментарий исходника

```
removeFromParent - This method unlinks 'this' from the containing module,
but does not delete it.
```

<a id="sym-1925290"></a>

## llvm::Function::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 421 · prototype

```
void llvm::Function::eraseFromParent()
```

Комментарий исходника

```
eraseFromParent - This method unlinks 'this' from the containing module
and deletes it.
```

<a id="sym-1925291"></a>

## llvm::Function::getArgumentList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 427 · function

```
const ArgumentListType & llvm::Function::getArgumentList() const
```

Границы Ctags · строки 427–430

```
428 Вызывает CheckLazyArguments()
429 Возвращает ArgumentList
```

<a id="sym-1925292"></a>

## llvm::Function::getArgumentList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 431 · function

```
ArgumentListType & llvm::Function::getArgumentList()
```

Границы Ctags · строки 431–434

```
432 Вызывает CheckLazyArguments()
433 Возвращает ArgumentList
```

<a id="sym-1925293"></a>

## llvm::Function::getSublistAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 435 · function

```
iplist<Argument> Function::* llvm::Function::getSublistAccess(Argument *)
```

Применяет унарный оператор & к Function::ArgumentList и возвращает результат.

Границы Ctags · строки 435–437

```
436 Возвращает &Function::ArgumentList
```

<a id="sym-1925294"></a>

## llvm::Function::getBasicBlockList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 439 · function

```
const BasicBlockListType & llvm::Function::getBasicBlockList() const
```

Границы Ctags · строки 439–439

```
439 Возвращает BasicBlocks
```

<a id="sym-1925295"></a>

## llvm::Function::getBasicBlockList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 440 · function

```
BasicBlockListType & llvm::Function::getBasicBlockList()
```

Границы Ctags · строки 440–440

```
440 Возвращает BasicBlocks
```

<a id="sym-1925296"></a>

## llvm::Function::getSublistAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 441 · function

```
iplist<BasicBlock> Function::* llvm::Function::getSublistAccess(BasicBlock *)
```

Применяет унарный оператор & к Function::BasicBlocks и возвращает результат.

Границы Ctags · строки 441–443

```
442 Возвращает &Function::BasicBlocks
```

<a id="sym-1925297"></a>

## llvm::Function::getEntryBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 445 · function

```
const BasicBlock & llvm::Function::getEntryBlock() const
```

Возвращает результат front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 445–445

```
445 Возвращает front()
```

<a id="sym-1925298"></a>

## llvm::Function::getEntryBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 446 · function

```
BasicBlock & llvm::Function::getEntryBlock()
```

Возвращает результат front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 446–446

```
446 Возвращает front()
```

<a id="sym-1925299"></a>

## llvm::Function::getValueSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 453 · function

```
ValueSymbolTable & llvm::Function::getValueSymbolTable()
```

Границы Ctags · строки 453–453

```
453 Возвращает *SymTab
```

<a id="sym-1925300"></a>

## llvm::Function::getValueSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 454 · function

```
const ValueSymbolTable & llvm::Function::getValueSymbolTable() const
```

Границы Ctags · строки 454–454

```
454 Возвращает *SymTab
```

<a id="sym-1925301"></a>

## llvm::Function::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 460 · function

```
iterator llvm::Function::begin()
```

Возвращает результат BasicBlocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–460

```
460 Возвращает BasicBlocks.begin()
```

<a id="sym-1925302"></a>

## llvm::Function::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 461 · function

```
const_iterator llvm::Function::begin() const
```

Возвращает результат BasicBlocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает BasicBlocks.begin()
```

<a id="sym-1925303"></a>

## llvm::Function::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 462 · function

```
iterator llvm::Function::end()
```

Возвращает результат BasicBlocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает BasicBlocks.end()
```

<a id="sym-1925304"></a>

## llvm::Function::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 463 · function

```
const_iterator llvm::Function::end() const
```

Возвращает результат BasicBlocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает BasicBlocks.end()
```

<a id="sym-1925305"></a>

## llvm::Function::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 465 · function

```
size_t llvm::Function::size() const
```

Возвращает результат BasicBlocks.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает BasicBlocks.size()
```

<a id="sym-1925306"></a>

## llvm::Function::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 466 · function

```
bool llvm::Function::empty() const
```

Возвращает результат BasicBlocks.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает BasicBlocks.empty()
```

<a id="sym-1925307"></a>

## llvm::Function::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 467 · function

```
const BasicBlock & llvm::Function::front() const
```

Возвращает результат BasicBlocks.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 467–467

```
467 Возвращает BasicBlocks.front()
```

<a id="sym-1925308"></a>

## llvm::Function::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 468 · function

```
BasicBlock & llvm::Function::front()
```

Возвращает результат BasicBlocks.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 468–468

```
468 Возвращает BasicBlocks.front()
```

<a id="sym-1925309"></a>

## llvm::Function::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 469 · function

```
const BasicBlock & llvm::Function::back() const
```

Возвращает результат BasicBlocks.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 469–469

```
469 Возвращает BasicBlocks.back()
```

<a id="sym-1925310"></a>

## llvm::Function::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 470 · function

```
BasicBlock & llvm::Function::back()
```

Возвращает результат BasicBlocks.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 470–470

```
470 Возвращает BasicBlocks.back()
```

<a id="sym-1925311"></a>

## llvm::Function::arg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 475 · function

```
arg_iterator llvm::Function::arg_begin()
```

AST · строки 475–478

```
476 Вызывает CheckLazyArguments()
477 Возвращает ArgumentList.begin()
```

<a id="sym-1925312"></a>

## llvm::Function::arg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 479 · function

```
const_arg_iterator llvm::Function::arg_begin() const
```

AST · строки 479–482

```
480 Вызывает CheckLazyArguments()
481 Возвращает ArgumentList.begin()
```

<a id="sym-1925313"></a>

## llvm::Function::arg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 483 · function

```
arg_iterator llvm::Function::arg_end()
```

AST · строки 483–486

```
484 Вызывает CheckLazyArguments()
485 Возвращает ArgumentList.end()
```

<a id="sym-1925314"></a>

## llvm::Function::arg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 487 · function

```
const_arg_iterator llvm::Function::arg_end() const
```

AST · строки 487–490

```
488 Вызывает CheckLazyArguments()
489 Возвращает ArgumentList.end()
```

<a id="sym-1925315"></a>

## llvm::Function::args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 492 · function

```
iterator_range<arg_iterator> llvm::Function::args()
```

AST · строки 492–494

```
493 Возвращает iterator_range<arg_iterator>(arg_begin(), arg_end())
```

<a id="sym-1925316"></a>

## llvm::Function::args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 496 · function

```
iterator_range<const_arg_iterator> llvm::Function::args() const
```

AST · строки 496–498

```
497 Возвращает iterator_range<const_arg_iterator>(arg_begin(), arg_end())
```

<a id="sym-1925317"></a>

## llvm::Function::arg_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 502 · prototype

```
size_t llvm::Function::arg_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925318"></a>

## llvm::Function::arg_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 503 · prototype

```
bool llvm::Function::arg_empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925319"></a>

## llvm::Function::hasPrefixData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 505 · function

```
bool llvm::Function::hasPrefixData() const
```

AST · строки 505–507

```
506 Возвращает getSubclassDataFromValue() & (1<<1)
```

<a id="sym-1925320"></a>

## llvm::Function::getPrefixData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 509 · prototype

```
Constant * llvm::Function::getPrefixData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925321"></a>

## llvm::Function::setPrefixData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 510 · prototype

```
void llvm::Function::setPrefixData(Constant * PrefixData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925322"></a>

## llvm::Function::hasPrologueData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 512 · function

```
bool llvm::Function::hasPrologueData() const
```

AST · строки 512–514

```
513 Возвращает getSubclassDataFromValue() & (1<<2)
```

<a id="sym-1925323"></a>

## llvm::Function::getPrologueData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 516 · prototype

```
Constant * llvm::Function::getPrologueData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925324"></a>

## llvm::Function::setPrologueData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 517 · prototype

```
void llvm::Function::setPrologueData(Constant * PrologueData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925325"></a>

## llvm::Function::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 521 · prototype

```
void llvm::Function::print(raw_ostream & OS,AssemblyAnnotationWriter * AAW=nullptr) const
```

Комментарий исходника

```
Print the function to an output stream with an optional
AssemblyAnnotationWriter.
```

<a id="sym-1925326"></a>

## llvm::Function::viewCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 529 · prototype

```
LLVM_DUMP_METHOD void llvm::Function::viewCFG() const
```

Комментарий исходника

```
viewCFG - This function is meant for use from the debugger.  You can just
say 'call F->viewCFG()' and a ghostview window should pop up from the
program, displaying the CFG of the current function with the code for each
basic block inside.  This depends on there being a 'dot' and 'gv' program
in your path.
```

<a id="sym-1925327"></a>

## llvm::Function::viewCFGOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 537 · prototype

```
LLVM_DUMP_METHOD void llvm::Function::viewCFGOnly() const
```

Комментарий исходника

```
viewCFGOnly - This function is meant for use from the debugger.  It works
just like viewCFG, but it does not include the contents of basic blocks
into the nodes, just the label.  If you are only interested in the CFG
this can make the graph smaller.

HLSL Change - Add LLVM_DUMP_METHOD
```

<a id="sym-1925328"></a>

## llvm::Function::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 540 · function

```
bool llvm::Function::classof(const Value * V)
```

AST · строки 540–542

```
541 Возвращает V->getValueID() == Value::FunctionVal
```

<a id="sym-1925329"></a>

## llvm::Function::dropAllReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 556 · prototype

```
void llvm::Function::dropAllReferences()
```

Комментарий исходника

```
dropAllReferences() - This method causes all the subinstructions to "let
go" of all references that they are maintaining.  This allows one to
'delete' a whole module at a time, even though there may be circular
references... first all references are dropped, and all use counts go to
zero.  Then everything is deleted for real.  Note that no operations are
valid on an object that has "dropped all references", except operator
delete.

Since no other object in the module can have references into the body of a
function, dropping all references deletes the entire body of the function,
including any contained basic blocks.
```

<a id="sym-1925330"></a>

## llvm::Function::hasAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 562 · prototype

```
bool llvm::Function::hasAddressTaken(const User ** =nullptr) const
```

Комментарий исходника

```
hasAddressTaken - returns true if there are any uses of this function
other than direct calls or invokes to it, or blockaddress expressions.
Optionally passes back an offending user for diagnostic purposes.
```

<a id="sym-1925331"></a>

## llvm::Function::isDefTriviallyDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 568 · prototype

```
bool llvm::Function::isDefTriviallyDead() const
```

Комментарий исходника

```
isDefTriviallyDead - Return true if it is trivially safe to remove
this function definition from the module (because it isn't externally
visible, does not have its address taken, and has no callers).  To make
this more accurate, call removeDeadConstantUsers first.
```

<a id="sym-1925332"></a>

## llvm::Function::callsFunctionThatReturnsTwice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 572 · prototype

```
bool llvm::Function::callsFunctionThatReturnsTwice() const
```

Комментарий исходника

```
callsFunctionThatReturnsTwice - Return true if the function has a call to
setjmp or other function that gcc recognizes as "returning twice".
```

<a id="sym-1925333"></a>

## llvm::Function::hasMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 575 · function

```
bool llvm::Function::hasMetadata() const
```

Возвращает результат hasMetadataHashEntry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–575

```
575 Возвращает hasMetadataHashEntry()
```

<a id="sym-1925334"></a>

## llvm::Function::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 581 · prototype

```
MDNode * llvm::Function::getMetadata(unsigned KindID) const
```

Комментарий исходника

```
\brief Get the current metadata attachment, if any.

Returns \c nullptr if such an attachment is missing.
@{
```

<a id="sym-1925335"></a>

## llvm::Function::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 582 · prototype

```
MDNode * llvm::Function::getMetadata(StringRef Kind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925336"></a>

## llvm::Function::setMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 590 · prototype

```
void llvm::Function::setMetadata(unsigned KindID,MDNode * MD)
```

Комментарий исходника

```
\brief Set a particular kind of metadata attachment.

Sets the given attachment to \c MD, erasing it if \c MD is \c nullptr or
replacing it if it already exists.
@{
```

<a id="sym-1925337"></a>

## llvm::Function::setMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 591 · prototype

```
void llvm::Function::setMetadata(StringRef Kind,MDNode * MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925338"></a>

## llvm::Function::getAllMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 596 · prototype

```
void llvm::Function::getAllMetadata(SmallVectorImpl<std::pair<unsigned,MDNode * >> & MDs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925339"></a>

## llvm::Function::dropUnknownMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 601 · prototype

```
void llvm::Function::dropUnknownMetadata(ArrayRef<unsigned> KnownIDs)
```

Комментарий исходника

```
\brief Drop metadata not in the given list.

Drop all metadata from \c this not included in \c KnownIDs.
```

<a id="sym-1925340"></a>

## llvm::Function::setValueSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 606 · function

```
void llvm::Function::setValueSubclassData(unsigned short D)
```

Передаёт управление Value::setValueSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 606–608

```
607 Вызывает Value::setValueSubclassData(D)
```

<a id="sym-1925341"></a>

## llvm::Function::hasMetadataHashEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 610 · function

```
bool llvm::Function::hasMetadataHashEntry() const
```

AST · строки 610–612

```
611 Возвращает getGlobalObjectSubClassData() & HasMetadataHashEntryBit
```

<a id="sym-1925342"></a>

## llvm::Function::setHasMetadataHashEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 613 · function

```
void llvm::Function::setHasMetadataHashEntry(bool HasEntry)
```

Передаёт управление setGlobalObjectBit с аргументами HasMetadataHashEntryBit, HasEntry. Сам вызов записан как отдельная инструкция.

AST · строки 613–615

```
614 Вызывает setGlobalObjectBit(HasMetadataHashEntryBit, HasEntry)
```

<a id="sym-1925343"></a>

## llvm::Function::clearMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 617 · prototype

```
void llvm::Function::clearMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-1925344"></a>

## llvm::ilist_traits::getSymTab

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 621 · function

```
ValueSymbolTable * llvm::ilist_traits::getSymTab(Function * F)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef LLVM_IR_FUNCTION_H
```

AST · строки 621–623

```
622 Возвращает F ? &F->getValueSymbolTable() : nullptr
```

<a id="sym-1925345"></a>

## llvm::ilist_traits::getSymTab

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Function.h, строка 626 · function

```
ValueSymbolTable * llvm::ilist_traits::getSymTab(Function * F)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef LLVM_IR_FUNCTION_H
```

AST · строки 626–628

```
627 Возвращает F ? &F->getValueSymbolTable() : nullptr
```

<a id="sym-1925346"></a>

## llvm::GVMaterializer::GVMaterializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 34 · function

```
llvm::GVMaterializer::GVMaterializer()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1925347"></a>

## llvm::GVMaterializer::~GVMaterializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 37 · prototype

```
llvm::GVMaterializer::~GVMaterializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1925348"></a>

## llvm::GVMaterializer::isDematerializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 41 · prototype

```
bool llvm::GVMaterializer::isDematerializable(const GlobalValue * GV) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925349"></a>

## llvm::GVMaterializer::materialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 45 · prototype

```
std::error_code llvm::GVMaterializer::materialize(GlobalValue * GV)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925350"></a>

## llvm::GVMaterializer::dematerialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 52 · function

```
void llvm::GVMaterializer::dematerialize(GlobalValue *)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1925351"></a>

## llvm::GVMaterializer::materializeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 56 · prototype

```
std::error_code llvm::GVMaterializer::materializeModule(Module * M)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925352"></a>

## llvm::GVMaterializer::materializeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 58 · prototype

```
std::error_code llvm::GVMaterializer::materializeMetadata()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925353"></a>

## llvm::GVMaterializer::materializeSelectNamedMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 59 · prototype

```
std::error_code llvm::GVMaterializer::materializeSelectNamedMetadata(llvm::ArrayRef<llvm::StringRef>)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925354"></a>

## llvm::GVMaterializer::setStripDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 60 · prototype

```
void llvm::GVMaterializer::setStripDebugInfo()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925355"></a>

## llvm::GVMaterializer::getIdentifiedStructTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GVMaterializer.h, строка 62 · prototype

```
std::vector<StructType * > llvm::GVMaterializer::getIdentifiedStructTypes() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925356"></a>

## llvm::generic_gep_type_iterator::generic_gep_type_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 30 · function

```
llvm::generic_gep_type_iterator::generic_gep_type_iterator()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1925357"></a>

## llvm::generic_gep_type_iterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 38 · function

```
generic_gep_type_iterator llvm::generic_gep_type_iterator::begin(Type * Ty,ItTy It)
```

AST · строки 38–43

```
39 Объявляет — generic_gep_type_iterator I;
40 Вызывает I.CurTy.setPointer(Ty)
41 Записывает в I.OpIt значение It
42 Возвращает I
```

<a id="sym-1925358"></a>

## llvm::generic_gep_type_iterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 44 · function

```
generic_gep_type_iterator llvm::generic_gep_type_iterator::begin(Type * Ty,unsigned AddrSpace,ItTy It)
```

AST · строки 44–52

```
46 Объявляет — generic_gep_type_iterator I;
47 Вызывает I.CurTy.setPointer(Ty)
48 Вызывает I.CurTy.setInt(true)
49 Записывает в I.AddrSpace значение AddrSpace
50 Записывает в I.OpIt значение It
51 Возвращает I
```

<a id="sym-1925359"></a>

## llvm::generic_gep_type_iterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 53 · function

```
generic_gep_type_iterator llvm::generic_gep_type_iterator::end(ItTy It)
```

AST · строки 53–57

```
54 Объявляет — generic_gep_type_iterator I;
55 Записывает в I.OpIt значение It
56 Возвращает I
```

<a id="sym-1925360"></a>

## llvm::generic_gep_type_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 59 · function

```
bool llvm::generic_gep_type_iterator::operator ==(const generic_gep_type_iterator & x) const
```

Результат определяет оператор == для левого операнда OpIt и правого операнда x.OpIt.

AST · строки 59–61

```
60 Возвращает OpIt == x.OpIt
```

<a id="sym-1925361"></a>

## llvm::generic_gep_type_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 62 · function

```
bool llvm::generic_gep_type_iterator::operator !=(const generic_gep_type_iterator & x) const
```

AST · строки 62–64

```
63 Возвращает !operator==(x)
```

<a id="sym-1925362"></a>

## llvm::generic_gep_type_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 66 · function

```
Type * llvm::generic_gep_type_iterator::operator *() const
```

AST · строки 66–70

```
67 Если (CurTy.getInt())
68   Возвращает CurTy.getPointer()->getPointerTo(AddrSpace)
69 Возвращает CurTy.getPointer()
```

<a id="sym-1925363"></a>

## llvm::generic_gep_type_iterator::getIndexedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 72 · function

```
Type * llvm::generic_gep_type_iterator::getIndexedType() const
```

AST · строки 72–77

```
73 Если (CurTy.getInt())
74   Возвращает CurTy.getPointer()
75 Объявляет — CompositeType *CT = cast<CompositeType>(CurTy.getPointer());
76 Возвращает CT->getTypeAtIndex(getOperand())
```

<a id="sym-1925364"></a>

## llvm::generic_gep_type_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 81 · function

```
Type * llvm::generic_gep_type_iterator::operator ->() const
```

AST с фрагментами · строки 81–81

```
81 Возвращает operator*()
```

<a id="sym-1925365"></a>

## llvm::generic_gep_type_iterator::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 83 · function

```
Value * llvm::generic_gep_type_iterator::getOperand() const
```

AST · строки 83–83

```
83 Возвращает *OpIt
```

<a id="sym-1925366"></a>

## llvm::generic_gep_type_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 85 · function

```
generic_gep_type_iterator & llvm::generic_gep_type_iterator::operator ++()
```

Границы Ctags · строки 85–96

```
86 Если (CurTy.getInt())
87   Вызывает CurTy.setInt(false)
88 Иначе
88   Если (CompositeType *CT = dyn_cast<CompositeType>(CurTy.getPointer()))
90     Вызывает CurTy.setPointer(CT->getTypeAtIndex(getOperand()))
91   Иначе
92     Вызывает CurTy.setPointer(nullptr)
94 Операция — ++OpIt
95 Возвращает *this
```

<a id="sym-1925367"></a>

## llvm::generic_gep_type_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 98 · function

```
generic_gep_type_iterator llvm::generic_gep_type_iterator::operator ++(int)
```

AST · строки 98–100

```
99 Объявляет — generic_gep_type_iterator tmp = *this;
99 Операция — ++*this
99 Возвращает tmp
```

<a id="sym-1925368"></a>

## llvm::gep_type_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 105 · function

```
gep_type_iterator llvm::gep_type_begin(const User * GEP)
```

AST · строки 105–112

```
106 Объявляет — auto *GEPOp = cast<GEPOperator>(GEP);
107 Возвращает gep_type_iterator::begin( GEPOp->getSourceElementType(), cast<PointerType>(GEPOp->getPointerOperandType()->getScalarType()) ->getAddressSpace(), GEP->op_begin() + 1)
```

<a id="sym-1925369"></a>

## llvm::gep_type_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 113 · function

```
gep_type_iterator llvm::gep_type_end(const User * GEP)
```

AST · строки 113–115

```
114 Возвращает gep_type_iterator::end(GEP->op_end())
```

<a id="sym-1925370"></a>

## llvm::gep_type_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 116 · function

```
gep_type_iterator llvm::gep_type_begin(const User & GEP)
```

AST · строки 116–123

```
117 Объявляет — auto &GEPOp = cast<GEPOperator>(GEP);
118 Возвращает gep_type_iterator::begin( GEPOp.getSourceElementType(), cast<PointerType>(GEPOp.getPointerOperandType()->getScalarType()) ->getAddressSpace(), GEP.op_begin() + 1)
```

<a id="sym-1925371"></a>

## llvm::gep_type_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 124 · function

```
gep_type_iterator llvm::gep_type_end(const User & GEP)
```

AST · строки 124–126

```
125 Возвращает gep_type_iterator::end(GEP.op_end())
```

<a id="sym-1925372"></a>

## llvm::gep_type_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 130 · function

```
generic_gep_type_iterator<const T * > llvm::gep_type_begin(Type * Op0,ArrayRef<T> A)
```

AST · строки 130–132

```
131 Возвращает generic_gep_type_iterator<const T *>::begin(Op0, A.begin())
```

<a id="sym-1925373"></a>

## llvm::gep_type_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GetElementPtrTypeIterator.h, строка 136 · function

```
generic_gep_type_iterator<const T * > llvm::gep_type_end(Type *,ArrayRef<T> A)
```

AST · строки 136–138

```
137 Возвращает generic_gep_type_iterator<const T *>::end(A.end())
```

<a id="sym-1925374"></a>

## llvm::GlobalAlias::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 31 · prototype

```
void llvm::GlobalAlias::operator =(const GlobalAlias &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925375"></a>

## llvm::GlobalAlias::GlobalAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 32 · prototype

```
llvm::GlobalAlias::GlobalAlias(const GlobalAlias &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925376"></a>

## llvm::GlobalAlias::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 34 · prototype

```
void llvm::GlobalAlias::setParent(Module * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925377"></a>

## llvm::GlobalAlias::GlobalAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 36 · prototype

```
llvm::GlobalAlias::GlobalAlias(PointerType * Ty,LinkageTypes Linkage,const Twine & Name,Constant * Aliasee,Module * Parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925378"></a>

## llvm::GlobalAlias::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 41 · function

```
void * llvm::GlobalAlias::operator new(size_t s)
```

AST · строки 41–43

```
42 Возвращает User::operator new(s, 1)
```

<a id="sym-1925379"></a>

## llvm::GlobalAlias::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 47 · prototype

```
GlobalAlias * llvm::GlobalAlias::create(PointerType * Ty,LinkageTypes Linkage,const Twine & Name,Constant * Aliasee,Module * Parent)
```

Комментарий исходника

```
If a parent module is specified, the alias is automatically inserted into
the end of the specified module's alias list.
```

<a id="sym-1925380"></a>

## llvm::GlobalAlias::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 52 · prototype

```
GlobalAlias * llvm::GlobalAlias::create(PointerType * Ty,LinkageTypes Linkage,const Twine & Name,Module * Parent)
```

Комментарий исходника

```
Without the Aliasee.
```

<a id="sym-1925381"></a>

## llvm::GlobalAlias::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 56 · prototype

```
GlobalAlias * llvm::GlobalAlias::create(PointerType * Ty,LinkageTypes Linkage,const Twine & Name,GlobalValue * Aliasee)
```

Комментарий исходника

```
The module is taken from the Aliasee.
```

<a id="sym-1925382"></a>

## llvm::GlobalAlias::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 60 · prototype

```
GlobalAlias * llvm::GlobalAlias::create(LinkageTypes Linkage,const Twine & Name,GlobalValue * Aliasee)
```

Комментарий исходника

```
Type, Parent and AddressSpace taken from the Aliasee.
```

<a id="sym-1925383"></a>

## llvm::GlobalAlias::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 64 · prototype

```
GlobalAlias * llvm::GlobalAlias::create(const Twine & Name,GlobalValue * Aliasee)
```

Комментарий исходника

```
Linkage, Type, Parent and AddressSpace taken from the Aliasee.
```

<a id="sym-1925384"></a>

## llvm::GlobalAlias::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 67 · prototype

```
llvm::GlobalAlias::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Constant)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1925385"></a>

## llvm::GlobalAlias::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 72 · prototype

```
void llvm::GlobalAlias::removeFromParent()
```

Комментарий исходника

```
removeFromParent - This method unlinks 'this' from the containing module,
but does not delete it.
```

<a id="sym-1925386"></a>

## llvm::GlobalAlias::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 77 · prototype

```
void llvm::GlobalAlias::eraseFromParent()
```

Комментарий исходника

```
eraseFromParent - This method unlinks 'this' from the containing module
and deletes it.
```

<a id="sym-1925387"></a>

## llvm::GlobalAlias::setAliasee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 80 · prototype

```
void llvm::GlobalAlias::setAliasee(Constant * Aliasee)
```

Комментарий исходника

```
These methods retrive and set alias target.
```

<a id="sym-1925388"></a>

## llvm::GlobalAlias::getAliasee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 81 · function

```
const Constant * llvm::GlobalAlias::getAliasee() const
```

AST · строки 81–83

```
82 Возвращает const_cast<GlobalAlias *>(this)->getAliasee()
```

<a id="sym-1925389"></a>

## llvm::GlobalAlias::getAliasee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 84 · function

```
Constant * llvm::GlobalAlias::getAliasee()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает getOperand(0)
```

<a id="sym-1925390"></a>

## llvm::GlobalAlias::getBaseObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 88 · function

```
const GlobalObject * llvm::GlobalAlias::getBaseObject() const
```

AST · строки 88–90

```
89 Возвращает const_cast<GlobalAlias *>(this)->getBaseObject()
```

<a id="sym-1925391"></a>

## llvm::GlobalAlias::getBaseObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 91 · function

```
GlobalObject * llvm::GlobalAlias::getBaseObject()
```

AST · строки 91–93

```
92 Возвращает dyn_cast<GlobalObject>(getAliasee()->stripInBoundsOffsets())
```

<a id="sym-1925392"></a>

## llvm::GlobalAlias::getBaseObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 95 · function

```
const GlobalObject * llvm::GlobalAlias::getBaseObject(const DataLayout & DL,APInt & Offset) const
```

AST · строки 95–97

```
96 Возвращает const_cast<GlobalAlias *>(this)->getBaseObject(DL, Offset)
```

<a id="sym-1925393"></a>

## llvm::GlobalAlias::getBaseObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 98 · function

```
GlobalObject * llvm::GlobalAlias::getBaseObject(const DataLayout & DL,APInt & Offset)
```

AST · строки 98–101

```
99 Возвращает dyn_cast<GlobalObject>( getAliasee()->stripAndAccumulateInBoundsConstantOffsets(DL, Offset))
```

<a id="sym-1925394"></a>

## llvm::GlobalAlias::isValidLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 103 · function

```
bool llvm::GlobalAlias::isValidLinkage(LinkageTypes L)
```

AST · строки 103–106

```
104 Возвращает isExternalLinkage(L) || isLocalLinkage(L) || isWeakLinkage(L) || isLinkOnceLinkage(L)
```

<a id="sym-1925395"></a>

## llvm::GlobalAlias::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalAlias.h, строка 109 · function

```
bool llvm::GlobalAlias::classof(const Value * V)
```

AST · строки 109–111

```
110 Возвращает V->getValueID() == Value::GlobalAliasVal
```

<a id="sym-1925396"></a>

## llvm::GlobalObject::GlobalObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 27 · prototype

```
llvm::GlobalObject::GlobalObject(const GlobalObject &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925397"></a>

## llvm::GlobalObject::GlobalObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 30 · function

```
llvm::GlobalObject::GlobalObject(PointerType * Ty,ValueTy VTy,Use * Ops,unsigned NumOps,LinkageTypes Linkage,const Twine & Name)
```

AST · строки 30–34

```
32 Инициализирует — : GlobalValue(Ty, VTy, Ops, NumOps, Linkage, Name), ObjComdat(nullptr)
33 Вызывает setGlobalValueSubClassData(0)
```

<a id="sym-1925398"></a>

## llvm::GlobalObject::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 46 · function

```
unsigned llvm::GlobalObject::getAlignment() const
```

AST · строки 46–50

```
47 Объявляет — unsigned Data = getGlobalValueSubClassData();
48 Объявляет — unsigned AlignmentData = Data & AlignmentMask;
49 Возвращает (1u << AlignmentData) >> 1
```

<a id="sym-1925399"></a>

## llvm::GlobalObject::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 51 · prototype

```
void llvm::GlobalObject::setAlignment(unsigned Align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925400"></a>

## llvm::GlobalObject::getGlobalObjectSubClassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 53 · prototype

```
unsigned llvm::GlobalObject::getGlobalObjectSubClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925401"></a>

## llvm::GlobalObject::setGlobalObjectSubClassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 54 · prototype

```
void llvm::GlobalObject::setGlobalObjectSubClassData(unsigned Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925402"></a>

## llvm::GlobalObject::hasSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 56 · function

```
bool llvm::GlobalObject::hasSection() const
```

AST · строки 56–56

```
56 Возвращает !StringRef(getSection()).empty()
```

<a id="sym-1925403"></a>

## llvm::GlobalObject::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 57 · function

```
const char * llvm::GlobalObject::getSection() const
```

Возвращает результат Section.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Section.c_str()
```

<a id="sym-1925404"></a>

## llvm::GlobalObject::setSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 58 · prototype

```
void llvm::GlobalObject::setSection(StringRef S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925405"></a>

## llvm::GlobalObject::hasComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 60 · function

```
bool llvm::GlobalObject::hasComdat() const
```

AST · строки 60–60

```
60 Возвращает getComdat() != nullptr
```

<a id="sym-1925406"></a>

## llvm::GlobalObject::getComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 61 · function

```
const Comdat * llvm::GlobalObject::getComdat() const
```

AST · строки 61–61

```
61 Возвращает ObjComdat
```

<a id="sym-1925407"></a>

## llvm::GlobalObject::getComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 62 · function

```
Comdat * llvm::GlobalObject::getComdat()
```

AST · строки 62–62

```
62 Возвращает ObjComdat
```

<a id="sym-1925408"></a>

## llvm::GlobalObject::setComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 63 · function

```
void llvm::GlobalObject::setComdat(Comdat * C)
```

Выполняет присваивание ObjComdat из C. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в ObjComdat значение C
```

<a id="sym-1925409"></a>

## llvm::GlobalObject::copyAttributesFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 65 · prototype

```
void llvm::GlobalObject::copyAttributesFrom(const GlobalValue * Src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925410"></a>

## llvm::GlobalObject::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalObject.h, строка 68 · function

```
bool llvm::GlobalObject::classof(const Value * V)
```

AST · строки 68–71

```
69 Возвращает V->getValueID() == Value::FunctionVal || V->getValueID() == Value::GlobalVariableVal
```

<a id="sym-1925411"></a>

## llvm::GlobalValue::GlobalValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 36 · prototype

```
llvm::GlobalValue::GlobalValue(const GlobalValue &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925412"></a>

## llvm::GlobalValue::GlobalValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 68 · function

```
llvm::GlobalValue::GlobalValue(PointerType * Ty,ValueTy VTy,Use * Ops,unsigned NumOps,LinkageTypes Linkage,const Twine & Name)
```

AST · строки 68–75

```
70 Инициализирует — : Constant(Ty, VTy, Ops, NumOps), Linkage(Linkage), Visibility(DefaultVisibility), UnnamedAddr(0), DllStorageClass(DefaultStorageClass), ThreadLocal(NotThreadLocal), HasLLVMReservedName(false), IntID((Intrinsic::ID)0U), Parent(nullptr)
74 Вызывает setName(Name)
```

<a id="sym-1925413"></a>

## llvm::GlobalValue::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 95 · prototype

```
void llvm::GlobalValue::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1925414"></a>

## llvm::GlobalValue::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 96 · prototype

```
Value * llvm::GlobalValue::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925415"></a>

## llvm::GlobalValue::getGlobalValueSubClassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 107 · function

```
unsigned llvm::GlobalValue::getGlobalValueSubClassData() const
```

AST · строки 107–109

```
108 Возвращает SubClassData
```

<a id="sym-1925416"></a>

## llvm::GlobalValue::setGlobalValueSubClassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 110 · function

```
void llvm::GlobalValue::setGlobalValueSubClassData(unsigned V)
```

AST · строки 110–113

```
111 Вызывает assert(V < (1 << GlobalValueSubClassDataBits) && "It will not fit")
112 Записывает в SubClassData значение V
```

<a id="sym-1925417"></a>

## llvm::GlobalValue::~GlobalValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 125 · function

```
llvm::GlobalValue::~GlobalValue()
```

Передаёт управление removeDeadConstantUsers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–127

```
126 Вызывает removeDeadConstantUsers()
```

<a id="sym-1925418"></a>

## llvm::GlobalValue::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 129 · prototype

```
unsigned llvm::GlobalValue::getAlignment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925419"></a>

## llvm::GlobalValue::hasUnnamedAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 131 · function

```
bool llvm::GlobalValue::hasUnnamedAddr() const
```

AST · строки 131–131

```
131 Возвращает UnnamedAddr
```

<a id="sym-1925420"></a>

## llvm::GlobalValue::setUnnamedAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 132 · function

```
void llvm::GlobalValue::setUnnamedAddr(bool Val)
```

Выполняет присваивание UnnamedAddr из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в UnnamedAddr значение Val
```

<a id="sym-1925421"></a>

## llvm::GlobalValue::hasComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 134 · function

```
bool llvm::GlobalValue::hasComdat() const
```

AST · строки 134–134

```
134 Возвращает getComdat() != nullptr
```

<a id="sym-1925422"></a>

## llvm::GlobalValue::getComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 135 · prototype

```
Comdat * llvm::GlobalValue::getComdat()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 134](symbols-1926.md#sym-1925421)

<a id="sym-1925423"></a>

## llvm::GlobalValue::getComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 136 · function

```
const Comdat * llvm::GlobalValue::getComdat() const
```

AST · строки 136–138

```
137 Возвращает const_cast<GlobalValue *>(this)->getComdat()
```

<a id="sym-1925424"></a>

## llvm::GlobalValue::getVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 140 · function

```
VisibilityTypes llvm::GlobalValue::getVisibility() const
```

Возвращает результат VisibilityTypes с аргументами Visibility. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает VisibilityTypes(Visibility)
```

<a id="sym-1925425"></a>

## llvm::GlobalValue::hasDefaultVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 141 · function

```
bool llvm::GlobalValue::hasDefaultVisibility() const
```

Результат определяет оператор == для левого операнда Visibility и правого операнда DefaultVisibility.

AST · строки 141–141

```
141 Возвращает Visibility == DefaultVisibility
```

<a id="sym-1925426"></a>

## llvm::GlobalValue::hasHiddenVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 142 · function

```
bool llvm::GlobalValue::hasHiddenVisibility() const
```

Результат определяет оператор == для левого операнда Visibility и правого операнда HiddenVisibility.

AST · строки 142–142

```
142 Возвращает Visibility == HiddenVisibility
```

<a id="sym-1925427"></a>

## llvm::GlobalValue::hasProtectedVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 143 · function

```
bool llvm::GlobalValue::hasProtectedVisibility() const
```

Результат определяет оператор == для левого операнда Visibility и правого операнда ProtectedVisibility.

AST · строки 143–145

```
144 Возвращает Visibility == ProtectedVisibility
```

<a id="sym-1925428"></a>

## llvm::GlobalValue::setVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 146 · function

```
void llvm::GlobalValue::setVisibility(VisibilityTypes V)
```

AST · строки 146–150

```
147 Вызывает assert((!hasLocalLinkage() || V == DefaultVisibility) && "local linkage requires default visibility")
149 Записывает в Visibility значение V
```

<a id="sym-1925429"></a>

## llvm::GlobalValue::isThreadLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 153 · function

```
bool llvm::GlobalValue::isThreadLocal() const
```

AST · строки 153–153

```
153 Возвращает getThreadLocalMode() != NotThreadLocal
```

<a id="sym-1925430"></a>

## llvm::GlobalValue::setThreadLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 154 · function

```
void llvm::GlobalValue::setThreadLocal(bool Val)
```

Передаёт управление setThreadLocalMode с аргументами Val ? GeneralDynamicTLSModel : NotThreadLocal. Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает setThreadLocalMode(Val ? GeneralDynamicTLSModel : NotThreadLocal)
```

<a id="sym-1925431"></a>

## llvm::GlobalValue::setThreadLocalMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 157 · function

```
void llvm::GlobalValue::setThreadLocalMode(ThreadLocalMode Val)
```

AST · строки 157–160

```
158 Вызывает assert(Val == NotThreadLocal || getValueID() != Value::FunctionVal)
159 Записывает в ThreadLocal значение Val
```

<a id="sym-1925432"></a>

## llvm::GlobalValue::getThreadLocalMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 161 · function

```
ThreadLocalMode llvm::GlobalValue::getThreadLocalMode() const
```

AST · строки 161–163

```
162 Возвращает static_cast<ThreadLocalMode>(ThreadLocal)
```

<a id="sym-1925433"></a>

## llvm::GlobalValue::getDLLStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 165 · function

```
DLLStorageClassTypes llvm::GlobalValue::getDLLStorageClass() const
```

Возвращает результат DLLStorageClassTypes с аргументами DllStorageClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–167

```
166 Возвращает DLLStorageClassTypes(DllStorageClass)
```

<a id="sym-1925434"></a>

## llvm::GlobalValue::hasDLLImportStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 168 · function

```
bool llvm::GlobalValue::hasDLLImportStorageClass() const
```

Результат определяет оператор == для левого операнда DllStorageClass и правого операнда DLLImportStorageClass.

AST · строки 168–170

```
169 Возвращает DllStorageClass == DLLImportStorageClass
```

<a id="sym-1925435"></a>

## llvm::GlobalValue::hasDLLExportStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 171 · function

```
bool llvm::GlobalValue::hasDLLExportStorageClass() const
```

Результат определяет оператор == для левого операнда DllStorageClass и правого операнда DLLExportStorageClass.

AST · строки 171–173

```
172 Возвращает DllStorageClass == DLLExportStorageClass
```

<a id="sym-1925436"></a>

## llvm::GlobalValue::setDLLStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 174 · function

```
void llvm::GlobalValue::setDLLStorageClass(DLLStorageClassTypes C)
```

Выполняет присваивание DllStorageClass из C. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в DllStorageClass значение C
```

<a id="sym-1925437"></a>

## llvm::GlobalValue::hasSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 176 · function

```
bool llvm::GlobalValue::hasSection() const
```

AST · строки 176–176

```
176 Возвращает !StringRef(getSection()).empty()
```

<a id="sym-1925438"></a>

## llvm::GlobalValue::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 183 · prototype

```
const char * llvm::GlobalValue::getSection() const
```

Комментарий исходника

```
It is unfortunate that we have to use "char *" in here since this is
always non NULL, but:
* The C API expects a null terminated string, so we cannot use StringRef.
* The C API expects us to own it, so we cannot use a std:string.
* For GlobalAliases we can fail to find the section and we have to
return "", so we cannot use a "const std::string &".
```

<a id="sym-1925439"></a>

## llvm::GlobalValue::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 186 · function

```
PointerType * llvm::GlobalValue::getType() const
```

AST · строки 186–186

```
186 Возвращает cast<PointerType>(User::getType())
```

<a id="sym-1925440"></a>

## llvm::GlobalValue::getValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 188 · function

```
Type * llvm::GlobalValue::getValueType() const
```

AST · строки 188–188

```
188 Возвращает getType()->getElementType()
```

<a id="sym-1925441"></a>

## llvm::GlobalValue::getLinkOnceLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 190 · function

```
LinkageTypes llvm::GlobalValue::getLinkOnceLinkage(bool ODR)
```

Выбирает возвращаемое выражение по условию ODR. При истинном условии вычисляется LinkOnceODRLinkage, при ложном — LinkOnceAnyLinkage.

AST · строки 190–192

```
191 Возвращает ODR ? LinkOnceODRLinkage : LinkOnceAnyLinkage
```

<a id="sym-1925442"></a>

## llvm::GlobalValue::getWeakLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 193 · function

```
LinkageTypes llvm::GlobalValue::getWeakLinkage(bool ODR)
```

Выбирает возвращаемое выражение по условию ODR. При истинном условии вычисляется WeakODRLinkage, при ложном — WeakAnyLinkage.

AST · строки 193–195

```
194 Возвращает ODR ? WeakODRLinkage : WeakAnyLinkage
```

<a id="sym-1925443"></a>

## llvm::GlobalValue::isExternalLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 197 · function

```
bool llvm::GlobalValue::isExternalLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда ExternalLinkage.

AST · строки 197–199

```
198 Возвращает Linkage == ExternalLinkage
```

<a id="sym-1925444"></a>

## llvm::GlobalValue::isAvailableExternallyLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 200 · function

```
bool llvm::GlobalValue::isAvailableExternallyLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда AvailableExternallyLinkage.

AST · строки 200–202

```
201 Возвращает Linkage == AvailableExternallyLinkage
```

<a id="sym-1925445"></a>

## llvm::GlobalValue::isLinkOnceODRLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 203 · function

```
bool llvm::GlobalValue::isLinkOnceODRLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда LinkOnceODRLinkage.

AST · строки 203–205

```
204 Возвращает Linkage == LinkOnceODRLinkage
```

<a id="sym-1925446"></a>

## llvm::GlobalValue::isLinkOnceLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 206 · function

```
bool llvm::GlobalValue::isLinkOnceLinkage(LinkageTypes Linkage)
```

AST · строки 206–208

```
207 Возвращает Linkage == LinkOnceAnyLinkage || Linkage == LinkOnceODRLinkage
```

<a id="sym-1925447"></a>

## llvm::GlobalValue::isWeakAnyLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 209 · function

```
bool llvm::GlobalValue::isWeakAnyLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда WeakAnyLinkage.

AST · строки 209–211

```
210 Возвращает Linkage == WeakAnyLinkage
```

<a id="sym-1925448"></a>

## llvm::GlobalValue::isWeakODRLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 212 · function

```
bool llvm::GlobalValue::isWeakODRLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда WeakODRLinkage.

AST · строки 212–214

```
213 Возвращает Linkage == WeakODRLinkage
```

<a id="sym-1925449"></a>

## llvm::GlobalValue::isWeakLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 215 · function

```
bool llvm::GlobalValue::isWeakLinkage(LinkageTypes Linkage)
```

AST · строки 215–217

```
216 Возвращает isWeakAnyLinkage(Linkage) || isWeakODRLinkage(Linkage)
```

<a id="sym-1925450"></a>

## llvm::GlobalValue::isAppendingLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 218 · function

```
bool llvm::GlobalValue::isAppendingLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда AppendingLinkage.

AST · строки 218–220

```
219 Возвращает Linkage == AppendingLinkage
```

<a id="sym-1925451"></a>

## llvm::GlobalValue::isInternalLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 221 · function

```
bool llvm::GlobalValue::isInternalLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда InternalLinkage.

AST · строки 221–223

```
222 Возвращает Linkage == InternalLinkage
```

<a id="sym-1925452"></a>

## llvm::GlobalValue::isPrivateLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 224 · function

```
bool llvm::GlobalValue::isPrivateLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда PrivateLinkage.

AST · строки 224–226

```
225 Возвращает Linkage == PrivateLinkage
```

<a id="sym-1925453"></a>

## llvm::GlobalValue::isLocalLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 227 · function

```
bool llvm::GlobalValue::isLocalLinkage(LinkageTypes Linkage)
```

AST · строки 227–229

```
228 Возвращает isInternalLinkage(Linkage) || isPrivateLinkage(Linkage)
```

<a id="sym-1925454"></a>

## llvm::GlobalValue::isExternalWeakLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 230 · function

```
bool llvm::GlobalValue::isExternalWeakLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда ExternalWeakLinkage.

AST · строки 230–232

```
231 Возвращает Linkage == ExternalWeakLinkage
```

<a id="sym-1925455"></a>

## llvm::GlobalValue::isCommonLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 233 · function

```
bool llvm::GlobalValue::isCommonLinkage(LinkageTypes Linkage)
```

Результат определяет оператор == для левого операнда Linkage и правого операнда CommonLinkage.

AST · строки 233–235

```
234 Возвращает Linkage == CommonLinkage
```

<a id="sym-1925456"></a>

## llvm::GlobalValue::isDiscardableIfUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 239 · function

```
bool llvm::GlobalValue::isDiscardableIfUnused(LinkageTypes Linkage)
```

AST · строки 239–241

```
240 Возвращает isLinkOnceLinkage(Linkage) || isLocalLinkage(Linkage)
```

<a id="sym-1925457"></a>

## llvm::GlobalValue::mayBeOverridden

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 246 · function

```
bool llvm::GlobalValue::mayBeOverridden(LinkageTypes Linkage)
```

AST · строки 246–249

```
247 Возвращает Linkage == WeakAnyLinkage || Linkage == LinkOnceAnyLinkage || Linkage == CommonLinkage || Linkage == ExternalWeakLinkage
```

<a id="sym-1925458"></a>

## llvm::GlobalValue::isWeakForLinker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 255 · function

```
bool llvm::GlobalValue::isWeakForLinker(LinkageTypes Linkage)
```

AST · строки 255–259

```
256 Возвращает Linkage == WeakAnyLinkage || Linkage == WeakODRLinkage || Linkage == LinkOnceAnyLinkage || Linkage == LinkOnceODRLinkage || Linkage == CommonLinkage || Linkage == ExternalWeakLinkage
```

<a id="sym-1925459"></a>

## llvm::GlobalValue::hasExternalLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 261 · function

```
bool llvm::GlobalValue::hasExternalLinkage() const
```

Возвращает результат isExternalLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает isExternalLinkage(Linkage)
```

<a id="sym-1925460"></a>

## llvm::GlobalValue::hasAvailableExternallyLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 262 · function

```
bool llvm::GlobalValue::hasAvailableExternallyLinkage() const
```

Возвращает результат isAvailableExternallyLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–264

```
263 Возвращает isAvailableExternallyLinkage(Linkage)
```

<a id="sym-1925461"></a>

## llvm::GlobalValue::hasLinkOnceLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 265 · function

```
bool llvm::GlobalValue::hasLinkOnceLinkage() const
```

Возвращает результат isLinkOnceLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–267

```
266 Возвращает isLinkOnceLinkage(Linkage)
```

<a id="sym-1925462"></a>

## llvm::GlobalValue::hasLinkOnceODRLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 268 · function

```
bool llvm::GlobalValue::hasLinkOnceODRLinkage() const
```

Возвращает результат isLinkOnceODRLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает isLinkOnceODRLinkage(Linkage)
```

<a id="sym-1925463"></a>

## llvm::GlobalValue::hasWeakLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 269 · function

```
bool llvm::GlobalValue::hasWeakLinkage() const
```

Возвращает результат isWeakLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–271

```
270 Возвращает isWeakLinkage(Linkage)
```

<a id="sym-1925464"></a>

## llvm::GlobalValue::hasWeakAnyLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 272 · function

```
bool llvm::GlobalValue::hasWeakAnyLinkage() const
```

Возвращает результат isWeakAnyLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–274

```
273 Возвращает isWeakAnyLinkage(Linkage)
```

<a id="sym-1925465"></a>

## llvm::GlobalValue::hasWeakODRLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 275 · function

```
bool llvm::GlobalValue::hasWeakODRLinkage() const
```

Возвращает результат isWeakODRLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–277

```
276 Возвращает isWeakODRLinkage(Linkage)
```

<a id="sym-1925466"></a>

## llvm::GlobalValue::hasAppendingLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 278 · function

```
bool llvm::GlobalValue::hasAppendingLinkage() const
```

Возвращает результат isAppendingLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает isAppendingLinkage(Linkage)
```

<a id="sym-1925467"></a>

## llvm::GlobalValue::hasInternalLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 279 · function

```
bool llvm::GlobalValue::hasInternalLinkage() const
```

Возвращает результат isInternalLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает isInternalLinkage(Linkage)
```

<a id="sym-1925468"></a>

## llvm::GlobalValue::hasPrivateLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 280 · function

```
bool llvm::GlobalValue::hasPrivateLinkage() const
```

Возвращает результат isPrivateLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает isPrivateLinkage(Linkage)
```

<a id="sym-1925469"></a>

## llvm::GlobalValue::hasLocalLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 281 · function

```
bool llvm::GlobalValue::hasLocalLinkage() const
```

Возвращает результат isLocalLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает isLocalLinkage(Linkage)
```

<a id="sym-1925470"></a>

## llvm::GlobalValue::hasExternalWeakLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 282 · function

```
bool llvm::GlobalValue::hasExternalWeakLinkage() const
```

Возвращает результат isExternalWeakLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает isExternalWeakLinkage(Linkage)
```

<a id="sym-1925471"></a>

## llvm::GlobalValue::hasCommonLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 283 · function

```
bool llvm::GlobalValue::hasCommonLinkage() const
```

Возвращает результат isCommonLinkage с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает isCommonLinkage(Linkage)
```

<a id="sym-1925472"></a>

## llvm::GlobalValue::setLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 285 · function

```
void llvm::GlobalValue::setLinkage(LinkageTypes LT)
```

AST · строки 285–289

```
286 Если (isLocalLinkage(LT))
287   Записывает в Visibility значение DefaultVisibility
288 Записывает в Linkage значение LT
```

<a id="sym-1925473"></a>

## llvm::GlobalValue::getLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 290 · function

```
LinkageTypes llvm::GlobalValue::getLinkage() const
```

AST · строки 290–290

```
290 Возвращает Linkage
```

<a id="sym-1925474"></a>

## llvm::GlobalValue::isDiscardableIfUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 292 · function

```
bool llvm::GlobalValue::isDiscardableIfUnused() const
```

Возвращает результат isDiscardableIfUnused с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–294

```
293 Возвращает isDiscardableIfUnused(Linkage)
```

<a id="sym-1925475"></a>

## llvm::GlobalValue::mayBeOverridden

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 296 · function

```
bool llvm::GlobalValue::mayBeOverridden() const
```

Возвращает результат mayBeOverridden с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает mayBeOverridden(Linkage)
```

<a id="sym-1925476"></a>

## llvm::GlobalValue::isWeakForLinker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 298 · function

```
bool llvm::GlobalValue::isWeakForLinker() const
```

Возвращает результат isWeakForLinker с аргументами Linkage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает isWeakForLinker(Linkage)
```

<a id="sym-1925477"></a>

## llvm::GlobalValue::copyAttributesFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 302 · prototype

```
void llvm::GlobalValue::copyAttributesFrom(const GlobalValue * Src)
```

Комментарий исходника

```
Copy all additional attributes (those not needed to create a GlobalValue)
from the GlobalValue Src to this one.
```

<a id="sym-1925478"></a>

## llvm::GlobalValue::getRealLinkageName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 307 · function

```
StringRef llvm::GlobalValue::getRealLinkageName(StringRef Name)
```

AST · строки 307–311

```
308 Если (!Name.empty() && Name[0] == '\1')
309   Возвращает Name.substr(1)
310 Возвращает Name
```

<a id="sym-1925479"></a>

## llvm::GlobalValue::isMaterializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 322 · prototype

```
bool llvm::GlobalValue::isMaterializable() const
```

Комментарий исходника

```
If this function's Module is being lazily streamed in functions from disk
or some other source, this method can be used to check to see if the
function has been read in yet or not.
```

<a id="sym-1925480"></a>

## llvm::GlobalValue::isDematerializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 327 · prototype

```
bool llvm::GlobalValue::isDematerializable() const
```

Комментарий исходника

```
Returns true if this function was loaded from a GVMaterializer that's
still attached to its Module and that knows how to dematerialize the
function.
```

<a id="sym-1925481"></a>

## llvm::GlobalValue::materialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 332 · prototype

```
std::error_code llvm::GlobalValue::materialize()
```

Комментарий исходника

```
Make sure this GlobalValue is fully read. If the module is corrupt, this
returns true and fills in the optional string with information about the
problem.  If successful, this returns false.
```

<a id="sym-1925482"></a>

## llvm::GlobalValue::dematerialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 337 · prototype

```
void llvm::GlobalValue::dematerialize()
```

Комментарий исходника

```
If this GlobalValue is read in, and if the GVMaterializer supports it,
release the memory for the function, and set it up to be materialized
lazily. If !isDematerializable(), this method is a noop.
```

<a id="sym-1925483"></a>

## llvm::GlobalValue::isDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 343 · prototype

```
bool llvm::GlobalValue::isDeclaration() const
```

Комментарий исходника

```
Return true if the primary definition of this global value is outside of
the current translation unit.
```

<a id="sym-1925484"></a>

## llvm::GlobalValue::isDeclarationForLinker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 345 · function

```
bool llvm::GlobalValue::isDeclarationForLinker() const
```

AST · строки 345–350

```
346 Если (hasAvailableExternallyLinkage())
347   Возвращает true
349 Возвращает isDeclaration()
```

<a id="sym-1925485"></a>

## llvm::GlobalValue::isStrongDefinitionForLinker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 354 · function

```
bool llvm::GlobalValue::isStrongDefinitionForLinker() const
```

AST · строки 354–356

```
355 Возвращает !(isDeclarationForLinker() || isWeakForLinker())
```

<a id="sym-1925486"></a>

## llvm::GlobalValue::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 360 · prototype

```
void llvm::GlobalValue::removeFromParent()
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925487"></a>

## llvm::GlobalValue::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 363 · prototype

```
void llvm::GlobalValue::eraseFromParent()
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925488"></a>

## llvm::GlobalValue::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 366 · function

```
Module * llvm::GlobalValue::getParent()
```

AST · строки 366–366

```
366 Возвращает Parent
```

<a id="sym-1925489"></a>

## llvm::GlobalValue::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 367 · function

```
const Module * llvm::GlobalValue::getParent() const
```

AST · строки 367–367

```
367 Возвращает Parent
```

<a id="sym-1925490"></a>

## llvm::GlobalValue::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalValue.h, строка 370 · function

```
bool llvm::GlobalValue::classof(const Value * V)
```

AST · строки 370–374

```
371 Возвращает V->getValueID() == Value::FunctionVal || V->getValueID() == Value::GlobalVariableVal || V->getValueID() == Value::GlobalAliasVal
```

<a id="sym-1925491"></a>

## llvm::GlobalVariable::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 37 · prototype

```
void * llvm::GlobalVariable::operator new(size_t,unsigned)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925492"></a>

## llvm::GlobalVariable::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 38 · prototype

```
void llvm::GlobalVariable::operator =(const GlobalVariable &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925493"></a>

## llvm::GlobalVariable::GlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 39 · prototype

```
llvm::GlobalVariable::GlobalVariable(const GlobalVariable &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925494"></a>

## llvm::GlobalVariable::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 41 · prototype

```
void llvm::GlobalVariable::setParent(Module * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925495"></a>

## llvm::GlobalVariable::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 50 · function

```
void * llvm::GlobalVariable::operator new(size_t s)
```

AST · строки 50–52

```
51 Возвращает User::operator new(s, 1)
```

<a id="sym-1925496"></a>

## llvm::GlobalVariable::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 55 · function

```
void llvm::GlobalVariable::operator delete(void * Ptr)
```

AST · строки 55–57

```
56 Вызывает User::operator delete(Ptr, 1)
```

<a id="sym-1925497"></a>

## llvm::GlobalVariable::GlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 62 · prototype

```
llvm::GlobalVariable::GlobalVariable(Type * Ty,bool isConstant,LinkageTypes Linkage,Constant * Initializer=nullptr,const Twine & Name="",ThreadLocalMode=NotThreadLocal,unsigned AddressSpace=0,bool isExternallyInitialized=false)
```

Комментарий исходника

```
GlobalVariable ctor - If a parent module is specified, the global is
automatically inserted into the end of the specified modules global list.
```

<a id="sym-1925498"></a>

## llvm::GlobalVariable::GlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 68 · prototype

```
llvm::GlobalVariable::GlobalVariable(Module & M,Type * Ty,bool isConstant,LinkageTypes Linkage,Constant * Initializer,const Twine & Name="",GlobalVariable * InsertBefore=nullptr,ThreadLocalMode=NotThreadLocal,unsigned AddressSpace=0,bool isExternallyInitialized=false)
```

Комментарий исходника

```
GlobalVariable ctor - This creates a global and inserts it before the
specified other global.
```

<a id="sym-1925499"></a>

## llvm::GlobalVariable::~GlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 74 · function

```
llvm::GlobalVariable::~GlobalVariable()
```

Передаёт управление setGlobalVariableNumOperands с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает setGlobalVariableNumOperands(1)
```

<a id="sym-1925500"></a>

## llvm::GlobalVariable::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 80 · prototype

```
llvm::GlobalVariable::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1925501"></a>

## llvm::GlobalVariable::hasInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 84 · function

```
bool llvm::GlobalVariable::hasInitializer() const
```

AST · строки 84–84

```
84 Возвращает !isDeclaration()
```

<a id="sym-1925502"></a>

## llvm::GlobalVariable::hasDefinitiveInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 102 · function

```
bool llvm::GlobalVariable::hasDefinitiveInitializer() const
```

AST · строки 102–110

```
103 Возвращает hasInitializer() && // The initializer of a global variable with weak linkage may change at // link time. !mayBeOverridden() && // The initializer of a global variable with the externally_initialized // marker may change at runtime before C++ initializers are evaluated. !isExternallyInitialized()
```

<a id="sym-1925503"></a>

## llvm::GlobalVariable::hasUniqueInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 114 · function

```
bool llvm::GlobalVariable::hasUniqueInitializer() const
```

AST · строки 114–127

```
115 Возвращает hasInitializer() && // It's not safe to modify initializers of global variables with weak // linkage, because the linker might choose to discard the initializer and // use the initializer from another instance of the global variable // instead. It is wrong to modify the initializer of a global variable // with *_odr linkage because then different instances of the global may // have different initializers, breaking the One Definition Rule. !isWeakForLinker() && // It is not safe to modify initializers of global variables with the // external_initializer marker since the value may be changed at runtime // before C++ initializers are evaluated. !isExternallyInitialized()
```

<a id="sym-1925504"></a>

## llvm::GlobalVariable::getInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 133 · function

```
const Constant * llvm::GlobalVariable::getInitializer() const
```

AST · строки 133–136

```
134 Вызывает assert(hasInitializer() && "GV doesn't have initializer!")
135 Возвращает static_cast<Constant*>(Op<0>().get())
```

<a id="sym-1925505"></a>

## llvm::GlobalVariable::getInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 137 · function

```
Constant * llvm::GlobalVariable::getInitializer()
```

AST · строки 137–140

```
138 Вызывает assert(hasInitializer() && "GV doesn't have initializer!")
139 Возвращает static_cast<Constant*>(Op<0>().get())
```

<a id="sym-1925506"></a>

## llvm::GlobalVariable::setInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 144 · prototype

```
void llvm::GlobalVariable::setInitializer(Constant * InitVal)
```

Комментарий исходника

```
setInitializer - Sets the initializer for this global variable, removing
any existing initializer if InitVal==NULL.  If this GV has type T*, the
initializer must have type T.
```

<a id="sym-1925507"></a>

## llvm::GlobalVariable::isConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 150 · function

```
bool llvm::GlobalVariable::isConstant() const
```

AST · строки 150–150

```
150 Возвращает isConstantGlobal
```

<a id="sym-1925508"></a>

## llvm::GlobalVariable::setConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 151 · function

```
void llvm::GlobalVariable::setConstant(bool Val)
```

Выполняет присваивание isConstantGlobal из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в isConstantGlobal значение Val
```

<a id="sym-1925509"></a>

## llvm::GlobalVariable::isExternallyInitialized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 153 · function

```
bool llvm::GlobalVariable::isExternallyInitialized() const
```

AST · строки 153–155

```
154 Возвращает isExternallyInitializedConstant
```

<a id="sym-1925510"></a>

## llvm::GlobalVariable::setExternallyInitialized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 156 · function

```
void llvm::GlobalVariable::setExternallyInitialized(bool Val)
```

Выполняет присваивание isExternallyInitializedConstant из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–158

```
157 Записывает в isExternallyInitializedConstant значение Val
```

<a id="sym-1925511"></a>

## llvm::GlobalVariable::copyAttributesFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 162 · prototype

```
void llvm::GlobalVariable::copyAttributesFrom(const GlobalValue * Src)
```

Комментарий исходника

```
copyAttributesFrom - copy all additional attributes (those not needed to
create a GlobalVariable) from the GlobalVariable Src to this one.
```

<a id="sym-1925512"></a>

## llvm::GlobalVariable::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 167 · prototype

```
void llvm::GlobalVariable::removeFromParent()
```

Комментарий исходника

```
removeFromParent - This method unlinks 'this' from the containing module,
but does not delete it.
```

<a id="sym-1925513"></a>

## llvm::GlobalVariable::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 172 · prototype

```
void llvm::GlobalVariable::eraseFromParent()
```

Комментарий исходника

```
eraseFromParent - This method unlinks 'this' from the containing module
and deletes it.
```

<a id="sym-1925514"></a>

## llvm::GlobalVariable::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/GlobalVariable.h, строка 175 · function

```
bool llvm::GlobalVariable::classof(const Value * V)
```

AST · строки 175–177

```
176 Возвращает V->getValueID() == Value::GlobalVariableVal
```

<a id="sym-1925515"></a>

## llvm::IRBuilderDefaultInserter::InsertHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 43 · function

```
void llvm::IRBuilderDefaultInserter::InsertHelper(Instruction * I,const Twine & Name,BasicBlock * BB,BasicBlock::iterator InsertPt) const
```

AST · строки 43–48

```
45 Если (BB)
45   Вызывает BB->getInstList().insert(InsertPt, I)
46 Если (preserveNames)
47   Вызывает I->setName(Name)
```

<a id="sym-1925516"></a>

## llvm::IRBuilderBase::IRBuilderBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 63 · function

```
llvm::IRBuilderBase::IRBuilderBase(LLVMContext & context,MDNode * FPMathTag=nullptr)
```

AST · строки 63–66

```
64 Инициализирует — : Context(context), DefaultFPMathTag(FPMathTag), FMF()
65 Вызывает ClearInsertionPoint()
```

<a id="sym-1925517"></a>

## llvm::IRBuilderBase::ClearInsertionPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 74 · function

```
void llvm::IRBuilderBase::ClearInsertionPoint()
```

AST · строки 74–77

```
75 Записывает в BB значение nullptr
76 Записывает в InsertPt значение nullptr
```

<a id="sym-1925518"></a>

## llvm::IRBuilderBase::GetInsertBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 79 · function

```
BasicBlock * llvm::IRBuilderBase::GetInsertBlock() const
```

AST · строки 79–79

```
79 Возвращает BB
```

<a id="sym-1925519"></a>

## llvm::IRBuilderBase::GetInsertPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 80 · function

```
BasicBlock::iterator llvm::IRBuilderBase::GetInsertPoint() const
```

AST · строки 80–80

```
80 Возвращает InsertPt
```

<a id="sym-1925520"></a>

## llvm::IRBuilderBase::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 81 · function

```
LLVMContext & llvm::IRBuilderBase::getContext() const
```

Границы Ctags · строки 81–81

```
81 Возвращает Context
```

<a id="sym-1925521"></a>

## llvm::IRBuilderBase::SetInsertPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 85 · function

```
void llvm::IRBuilderBase::SetInsertPoint(BasicBlock * TheBB)
```

AST · строки 85–88

```
86 Записывает в BB значение TheBB
87 Записывает в InsertPt значение BB->end()
```

<a id="sym-1925522"></a>

## llvm::IRBuilderBase::SetInsertPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 92 · function

```
void llvm::IRBuilderBase::SetInsertPoint(Instruction * I)
```

AST · строки 92–97

```
93 Записывает в BB значение I->getParent()
94 Записывает в InsertPt значение I
95 Вызывает assert(I != BB->end() && "Can't read debug loc from end()")
96 Вызывает SetCurrentDebugLocation(I->getDebugLoc())
```

<a id="sym-1925523"></a>

## llvm::IRBuilderBase::SetInsertPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 101 · function

```
void llvm::IRBuilderBase::SetInsertPoint(BasicBlock * TheBB,BasicBlock::iterator IP)
```

AST · строки 101–106

```
102 Записывает в BB значение TheBB
103 Записывает в InsertPt значение IP
104 Если (IP != TheBB->end())
105   Вызывает SetCurrentDebugLocation(IP->getDebugLoc())
```

<a id="sym-1925524"></a>

## llvm::IRBuilderBase::SetCurrentDebugLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 109 · function

```
void llvm::IRBuilderBase::SetCurrentDebugLocation(DebugLoc L)
```

AST · строки 109–115

```
109 Записывает в CurDbgLocation значение std::move(L)
112 Если (CurDbgLocation && CurDbgLocation.getLine() == 0)
113   Записывает в CurDbgLocation значение nullptr
```

<a id="sym-1925525"></a>

## llvm::IRBuilderBase::getCurrentDebugLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 118 · function

```
const DebugLoc & llvm::IRBuilderBase::getCurrentDebugLocation() const
```

Границы Ctags · строки 118–118

```
118 Возвращает CurDbgLocation
```

<a id="sym-1925526"></a>

## llvm::IRBuilderBase::SetInstDebugLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 122 · function

```
void llvm::IRBuilderBase::SetInstDebugLocation(Instruction * I) const
```

AST · строки 122–125

```
123 Если (CurDbgLocation)
124   Вызывает I->setDebugLoc(CurDbgLocation)
```

<a id="sym-1925527"></a>

## llvm::IRBuilderBase::getCurrentFunctionReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 129 · prototype

```
Type * llvm::IRBuilderBase::getCurrentFunctionReturnType() const
```

Комментарий исходника

```
\brief Get the return type of the current function that we're emitting
into.
```

<a id="sym-1925528"></a>

## llvm::IRBuilderBase::InsertPoint::InsertPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 138 · function

```
llvm::IRBuilderBase::InsertPoint::InsertPoint()
```

AST · строки 138–138

```
138 Инициализирует — : Block(nullptr)
138 Пустое тело функции.
```

<a id="sym-1925529"></a>

## llvm::IRBuilderBase::InsertPoint::InsertPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 141 · function

```
llvm::IRBuilderBase::InsertPoint::InsertPoint(BasicBlock * InsertBlock,BasicBlock::iterator InsertPoint)
```

AST · строки 141–142

```
142 Инициализирует — : Block(InsertBlock), Point(InsertPoint)
142 Пустое тело функции.
```

<a id="sym-1925530"></a>

## llvm::IRBuilderBase::InsertPoint::isSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 145 · function

```
bool llvm::IRBuilderBase::InsertPoint::isSet() const
```

AST · строки 145–145

```
145 Возвращает (Block != nullptr)
```

<a id="sym-1925531"></a>

## llvm::IRBuilderBase::InsertPoint::getBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 147 · function

```
llvm::BasicBlock * llvm::IRBuilderBase::InsertPoint::getBlock() const
```

AST · строки 147–147

```
147 Возвращает Block
```

<a id="sym-1925532"></a>

## llvm::IRBuilderBase::InsertPoint::getPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 148 · function

```
llvm::BasicBlock::iterator llvm::IRBuilderBase::InsertPoint::getPoint() const
```

AST · строки 148–148

```
148 Возвращает Point
```

<a id="sym-1925533"></a>

## llvm::IRBuilderBase::saveIP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 152 · function

```
InsertPoint llvm::IRBuilderBase::saveIP() const
```

AST · строки 152–154

```
153 Возвращает InsertPoint(GetInsertBlock(), GetInsertPoint())
```

<a id="sym-1925534"></a>

## llvm::IRBuilderBase::saveAndClearIP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 157 · function

```
InsertPoint llvm::IRBuilderBase::saveAndClearIP()
```

AST · строки 157–161

```
158 Объявляет — InsertPoint IP(GetInsertBlock(), GetInsertPoint());
159 Вызывает ClearInsertionPoint()
160 Возвращает IP
```

<a id="sym-1925535"></a>

## llvm::IRBuilderBase::restoreIP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 164 · function

```
void llvm::IRBuilderBase::restoreIP(InsertPoint IP)
```

AST · строки 164–169

```
165 Если (IP.isSet())
166   Вызывает SetInsertPoint(IP.getBlock(), IP.getPoint())
167 Иначе
168   Вызывает ClearInsertionPoint()
```

<a id="sym-1925536"></a>

## llvm::IRBuilderBase::getDefaultFPMathTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 172 · function

```
MDNode * llvm::IRBuilderBase::getDefaultFPMathTag() const
```

AST · строки 172–172

```
172 Возвращает DefaultFPMathTag
```

<a id="sym-1925537"></a>

## llvm::IRBuilderBase::getFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 175 · function

```
FastMathFlags llvm::IRBuilderBase::getFastMathFlags() const
```

AST · строки 175–175

```
175 Возвращает FMF
```

<a id="sym-1925538"></a>

## llvm::IRBuilderBase::clearFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 178 · function

```
void llvm::IRBuilderBase::clearFastMathFlags()
```

Передаёт управление FMF.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–178

```
178 Вызывает FMF.clear()
```

<a id="sym-1925539"></a>

## llvm::IRBuilderBase::SetDefaultFPMathTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 181 · function

```
void llvm::IRBuilderBase::SetDefaultFPMathTag(MDNode * FPMathTag)
```

Выполняет присваивание DefaultFPMathTag из FPMathTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–181

```
181 Записывает в DefaultFPMathTag значение FPMathTag
```

<a id="sym-1925540"></a>

## llvm::IRBuilderBase::SetFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 184 · function

```
void llvm::IRBuilderBase::SetFastMathFlags(FastMathFlags NewFMF)
```

Выполняет присваивание FMF из NewFMF. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в FMF значение NewFMF
```

<a id="sym-1925541"></a>

## llvm::IRBuilderBase::InsertPointGuard::InsertPointGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 198 · prototype

```
llvm::IRBuilderBase::InsertPointGuard::InsertPointGuard(const InsertPointGuard &)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925542"></a>

## llvm::IRBuilderBase::InsertPointGuard::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 199 · prototype

```
InsertPointGuard & llvm::IRBuilderBase::InsertPointGuard::operator =(const InsertPointGuard &)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925543"></a>

## llvm::IRBuilderBase::InsertPointGuard::InsertPointGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 202 · function

```
llvm::IRBuilderBase::InsertPointGuard::InsertPointGuard(IRBuilderBase & B)
```

AST · строки 202–204

```
203 Инициализирует — : Builder(B), Block(B.GetInsertBlock()), Point(B.GetInsertPoint()), DbgLoc(B.getCurrentDebugLocation())
204 Пустое тело функции.
```

<a id="sym-1925544"></a>

## llvm::IRBuilderBase::InsertPointGuard::~InsertPointGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 206 · function

```
llvm::IRBuilderBase::InsertPointGuard::~InsertPointGuard()
```

AST · строки 206–209

```
207 Вызывает Builder.restoreIP(InsertPoint(Block, Point))
208 Вызывает Builder.SetCurrentDebugLocation(DbgLoc)
```

<a id="sym-1925545"></a>

## llvm::IRBuilderBase::FastMathFlagGuard::FastMathFlagGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 219 · prototype

```
llvm::IRBuilderBase::FastMathFlagGuard::FastMathFlagGuard(const FastMathFlagGuard &)
```

Явное объявление · строки 219–219

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925546"></a>

## llvm::IRBuilderBase::FastMathFlagGuard::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 220 · prototype

```
FastMathFlagGuard & llvm::IRBuilderBase::FastMathFlagGuard::operator =(const FastMathFlagGuard &)
```

Явное объявление · строки 220–220

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925547"></a>

## llvm::IRBuilderBase::FastMathFlagGuard::FastMathFlagGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 224 · function

```
llvm::IRBuilderBase::FastMathFlagGuard::FastMathFlagGuard(IRBuilderBase & B)
```

AST · строки 224–225

```
225 Инициализирует — : Builder(B), FMF(B.FMF), FPMathTag(B.DefaultFPMathTag)
225 Пустое тело функции.
```

<a id="sym-1925548"></a>

## llvm::IRBuilderBase::FastMathFlagGuard::~FastMathFlagGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 227 · function

```
llvm::IRBuilderBase::FastMathFlagGuard::~FastMathFlagGuard()
```

AST · строки 227–230

```
228 Записывает в Builder.FMF значение FMF
229 Записывает в Builder.DefaultFPMathTag значение FPMathTag
```

<a id="sym-1925549"></a>

## llvm::IRBuilderBase::CreateGlobalString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 243 · prototype

```
GlobalVariable * llvm::IRBuilderBase::CreateGlobalString(StringRef Str,const Twine & Name="",unsigned AddressSpace=0)
```

Комментарий исходника

```
\brief Make a new global variable with initializer type i8*

Make a new global variable with an initializer that has array of i8 type
filled in with the null terminated string value specified.  The new global
variable will be marked mergable with any others of the same contents.  If
Name is specified, it is the name of the global variable created.
```

<a id="sym-1925550"></a>

## llvm::IRBuilderBase::getInt1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 247 · function

```
ConstantInt * llvm::IRBuilderBase::getInt1(bool V)
```

AST · строки 247–249

```
248 Возвращает ConstantInt::get(getInt1Ty(), V)
```

<a id="sym-1925551"></a>

## llvm::IRBuilderBase::getTrue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 252 · function

```
ConstantInt * llvm::IRBuilderBase::getTrue()
```

Возвращает результат ConstantInt::getTrue с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает ConstantInt::getTrue(Context)
```

<a id="sym-1925552"></a>

## llvm::IRBuilderBase::getFalse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 257 · function

```
ConstantInt * llvm::IRBuilderBase::getFalse()
```

Возвращает результат ConstantInt::getFalse с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает ConstantInt::getFalse(Context)
```

<a id="sym-1925553"></a>

## llvm::IRBuilderBase::getInt8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 262 · function

```
ConstantInt * llvm::IRBuilderBase::getInt8(uint8_t C)
```

AST · строки 262–264

```
263 Возвращает ConstantInt::get(getInt8Ty(), C)
```

<a id="sym-1925554"></a>

## llvm::IRBuilderBase::getInt16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 267 · function

```
ConstantInt * llvm::IRBuilderBase::getInt16(uint16_t C)
```

AST · строки 267–269

```
268 Возвращает ConstantInt::get(getInt16Ty(), C)
```

<a id="sym-1925555"></a>

## llvm::IRBuilderBase::getInt32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 272 · function

```
ConstantInt * llvm::IRBuilderBase::getInt32(uint32_t C)
```

AST · строки 272–274

```
273 Возвращает ConstantInt::get(getInt32Ty(), C)
```

<a id="sym-1925556"></a>

## llvm::IRBuilderBase::getInt64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 277 · function

```
ConstantInt * llvm::IRBuilderBase::getInt64(uint64_t C)
```

AST · строки 277–279

```
278 Возвращает ConstantInt::get(getInt64Ty(), C)
```

<a id="sym-1925557"></a>

## llvm::IRBuilderBase::getIntN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 283 · function

```
ConstantInt * llvm::IRBuilderBase::getIntN(unsigned N,uint64_t C)
```

AST · строки 283–285

```
284 Возвращает ConstantInt::get(getIntNTy(N), C)
```

<a id="sym-1925558"></a>

## llvm::IRBuilderBase::getInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 288 · function

```
ConstantInt * llvm::IRBuilderBase::getInt(const APInt & AI)
```

Возвращает результат ConstantInt::get с аргументами Context, AI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–290

```
289 Возвращает ConstantInt::get(Context, AI)
```

<a id="sym-1925559"></a>

## llvm::IRBuilderBase::getInt1Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 297 · function

```
IntegerType * llvm::IRBuilderBase::getInt1Ty()
```

Возвращает результат Type::getInt1Ty с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–299

```
298 Возвращает Type::getInt1Ty(Context)
```

<a id="sym-1925560"></a>

## llvm::IRBuilderBase::getInt8Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 302 · function

```
IntegerType * llvm::IRBuilderBase::getInt8Ty()
```

Возвращает результат Type::getInt8Ty с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–304

```
303 Возвращает Type::getInt8Ty(Context)
```

<a id="sym-1925561"></a>

## llvm::IRBuilderBase::getInt16Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 307 · function

```
IntegerType * llvm::IRBuilderBase::getInt16Ty()
```

Возвращает результат Type::getInt16Ty с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–309

```
308 Возвращает Type::getInt16Ty(Context)
```

<a id="sym-1925562"></a>

## llvm::IRBuilderBase::getInt32Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 312 · function

```
IntegerType * llvm::IRBuilderBase::getInt32Ty()
```

Возвращает результат Type::getInt32Ty с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–314

```
313 Возвращает Type::getInt32Ty(Context)
```

<a id="sym-1925563"></a>

## llvm::IRBuilderBase::getInt64Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 317 · function

```
IntegerType * llvm::IRBuilderBase::getInt64Ty()
```

Возвращает результат Type::getInt64Ty с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–319

```
318 Возвращает Type::getInt64Ty(Context)
```

<a id="sym-1925564"></a>

## llvm::IRBuilderBase::getInt128Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 322 · function

```
IntegerType * llvm::IRBuilderBase::getInt128Ty()
```

Возвращает результат Type::getInt128Ty с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–324

```
323 Возвращает Type::getInt128Ty(Context)
```

<a id="sym-1925565"></a>

## llvm::IRBuilderBase::getIntNTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 327 · function

```
IntegerType * llvm::IRBuilderBase::getIntNTy(unsigned N)
```

Возвращает результат Type::getIntNTy с аргументами Context, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–329

```
328 Возвращает Type::getIntNTy(Context, N)
```

<a id="sym-1925566"></a>

## llvm::IRBuilderBase::getHalfTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 332 · function

```
Type * llvm::IRBuilderBase::getHalfTy()
```

Возвращает результат Type::getHalfTy с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–334

```
333 Возвращает Type::getHalfTy(Context)
```

<a id="sym-1925567"></a>

## llvm::IRBuilderBase::getFloatTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 337 · function

```
Type * llvm::IRBuilderBase::getFloatTy()
```

Возвращает результат Type::getFloatTy с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает Type::getFloatTy(Context)
```

<a id="sym-1925568"></a>

## llvm::IRBuilderBase::getDoubleTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 342 · function

```
Type * llvm::IRBuilderBase::getDoubleTy()
```

Возвращает результат Type::getDoubleTy с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–344

```
343 Возвращает Type::getDoubleTy(Context)
```

<a id="sym-1925569"></a>

## llvm::IRBuilderBase::getVoidTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 347 · function

```
Type * llvm::IRBuilderBase::getVoidTy()
```

Возвращает результат Type::getVoidTy с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–349

```
348 Возвращает Type::getVoidTy(Context)
```

<a id="sym-1925570"></a>

## llvm::IRBuilderBase::getInt8PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 352 · function

```
PointerType * llvm::IRBuilderBase::getInt8PtrTy(unsigned AddrSpace=0)
```

Возвращает результат Type::getInt8PtrTy с аргументами Context, AddrSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–354

```
353 Возвращает Type::getInt8PtrTy(Context, AddrSpace)
```

<a id="sym-1925571"></a>

## llvm::IRBuilderBase::getIntPtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 357 · function

```
IntegerType * llvm::IRBuilderBase::getIntPtrTy(const DataLayout & DL,unsigned AddrSpace=0)
```

Возвращает результат DL.getIntPtrType с аргументами Context, AddrSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–359

```
358 Возвращает DL.getIntPtrType(Context, AddrSpace)
```

<a id="sym-1925572"></a>

## llvm::IRBuilderBase::CreateMemSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 371 · function

```
CallInst * llvm::IRBuilderBase::CreateMemSet(Value * Ptr,Value * Val,uint64_t Size,unsigned Align,bool isVolatile=false,MDNode * TBAATag=nullptr,MDNode * ScopeTag=nullptr,MDNode * NoAliasTag=nullptr)
```

AST · строки 371–377

```
375 Возвращает CreateMemSet(Ptr, Val, getInt64(Size), Align, isVolatile, TBAATag, ScopeTag, NoAliasTag)
```

<a id="sym-1925573"></a>

## llvm::IRBuilderBase::CreateMemSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 379 · prototype

```
CallInst * llvm::IRBuilderBase::CreateMemSet(Value * Ptr,Value * Val,Value * Size,unsigned Align,bool isVolatile=false,MDNode * TBAATag=nullptr,MDNode * ScopeTag=nullptr,MDNode * NoAliasTag=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925574"></a>

## llvm::IRBuilderBase::CreateMemCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 389 · function

```
CallInst * llvm::IRBuilderBase::CreateMemCpy(Value * Dst,Value * Src,uint64_t Size,unsigned Align,bool isVolatile=false,MDNode * TBAATag=nullptr,MDNode * TBAAStructTag=nullptr,MDNode * ScopeTag=nullptr,MDNode * NoAliasTag=nullptr)
```

AST · строки 389–396

```
394 Возвращает CreateMemCpy(Dst, Src, getInt64(Size), Align, isVolatile, TBAATag, TBAAStructTag, ScopeTag, NoAliasTag)
```

<a id="sym-1925575"></a>

## llvm::IRBuilderBase::CreateMemCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 398 · prototype

```
CallInst * llvm::IRBuilderBase::CreateMemCpy(Value * Dst,Value * Src,Value * Size,unsigned Align,bool isVolatile=false,MDNode * TBAATag=nullptr,MDNode * TBAAStructTag=nullptr,MDNode * ScopeTag=nullptr,MDNode * NoAliasTag=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925576"></a>

## llvm::IRBuilderBase::CreateMemMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 410 · function

```
CallInst * llvm::IRBuilderBase::CreateMemMove(Value * Dst,Value * Src,uint64_t Size,unsigned Align,bool isVolatile=false,MDNode * TBAATag=nullptr,MDNode * ScopeTag=nullptr,MDNode * NoAliasTag=nullptr)
```

AST · строки 410–416

```
414 Возвращает CreateMemMove(Dst, Src, getInt64(Size), Align, isVolatile, TBAATag, ScopeTag, NoAliasTag)
```

<a id="sym-1925577"></a>

## llvm::IRBuilderBase::CreateMemMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 418 · prototype

```
CallInst * llvm::IRBuilderBase::CreateMemMove(Value * Dst,Value * Src,Value * Size,unsigned Align,bool isVolatile=false,MDNode * TBAATag=nullptr,MDNode * ScopeTag=nullptr,MDNode * NoAliasTag=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925578"></a>

## llvm::IRBuilderBase::CreateLifetimeStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 426 · prototype

```
CallInst * llvm::IRBuilderBase::CreateLifetimeStart(Value * Ptr,ConstantInt * Size=nullptr)
```

Комментарий исходника

```
\brief Create a lifetime.start intrinsic.

If the pointer isn't i8* it will be converted.
```

<a id="sym-1925579"></a>

## llvm::IRBuilderBase::CreateLifetimeEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 431 · prototype

```
CallInst * llvm::IRBuilderBase::CreateLifetimeEnd(Value * Ptr,ConstantInt * Size=nullptr)
```

Комментарий исходника

```
\brief Create a lifetime.end intrinsic.

If the pointer isn't i8* it will be converted.
```

<a id="sym-1925580"></a>

## llvm::IRBuilderBase::CreateMaskedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 434 · prototype

```
CallInst * llvm::IRBuilderBase::CreateMaskedLoad(Value * Ptr,unsigned Align,Value * Mask,Value * PassThru=0,const Twine & Name="")
```

Комментарий исходника

```
\brief Create a call to Masked Load intrinsic
```

<a id="sym-1925581"></a>

## llvm::IRBuilderBase::CreateMaskedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 438 · prototype

```
CallInst * llvm::IRBuilderBase::CreateMaskedStore(Value * Val,Value * Ptr,unsigned Align,Value * Mask)
```

Комментарий исходника

```
\brief Create a call to Masked Store intrinsic
```

<a id="sym-1925582"></a>

## llvm::IRBuilderBase::CreateAssumption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 443 · prototype

```
CallInst * llvm::IRBuilderBase::CreateAssumption(Value * Cond)
```

Комментарий исходника

```
\brief Create an assume intrinsic call that allows the optimizer to
assume that the provided condition will be true.
```

<a id="sym-1925583"></a>

## llvm::IRBuilderBase::CreateGCStatepointCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 447 · prototype

```
CallInst * llvm::IRBuilderBase::CreateGCStatepointCall(uint64_t ID,uint32_t NumPatchBytes,Value * ActualCallee,ArrayRef<Value * > CallArgs,ArrayRef<Value * > DeoptArgs,ArrayRef<Value * > GCArgs,const Twine & Name="")
```

Комментарий исходника

```
\brief Create a call to the experimental.gc.statepoint intrinsic to
start a new statepoint sequence.
```

<a id="sym-1925584"></a>

## llvm::IRBuilderBase::CreateGCStatepointCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 457 · prototype

```
CallInst * llvm::IRBuilderBase::CreateGCStatepointCall(uint64_t ID,uint32_t NumPatchBytes,Value * ActualCallee,ArrayRef<Use> CallArgs,ArrayRef<Value * > DeoptArgs,ArrayRef<Value * > GCArgs,const Twine & Name="")
```

Комментарий исходника

```
\brief Conveninence function for the common case when CallArgs are filled
in using makeArrayRef(CS.arg_begin(), CS.arg_end()); Use needs to be
.get()'ed to get the Value pointer.
```

<a id="sym-1925585"></a>

## llvm::IRBuilderBase::CreateGCStatepointInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 466 · prototype

```
InvokeInst * llvm::IRBuilderBase::CreateGCStatepointInvoke(uint64_t ID,uint32_t NumPatchBytes,Value * ActualInvokee,BasicBlock * NormalDest,BasicBlock * UnwindDest,ArrayRef<Value * > InvokeArgs,ArrayRef<Value * > DeoptArgs,ArrayRef<Value * > GCArgs,const Twine & Name="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1925586"></a>

## llvm::IRBuilderBase::CreateGCStatepointInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 476 · prototype

```
InvokeInst * llvm::IRBuilderBase::CreateGCStatepointInvoke(uint64_t ID,uint32_t NumPatchBytes,Value * ActualInvokee,BasicBlock * NormalDest,BasicBlock * UnwindDest,ArrayRef<Use> InvokeArgs,ArrayRef<Value * > DeoptArgs,ArrayRef<Value * > GCArgs,const Twine & Name="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1925587"></a>

## llvm::IRBuilderBase::CreateGCResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 484 · prototype

```
CallInst * llvm::IRBuilderBase::CreateGCResult(Instruction * Statepoint,Type * ResultType,const Twine & Name="")
```

Комментарий исходника

```
\brief Create a call to the experimental.gc.result intrinsic to extract
the result from a call wrapped in a statepoint.
```

<a id="sym-1925588"></a>

## llvm::IRBuilderBase::CreateGCRelocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 490 · prototype

```
CallInst * llvm::IRBuilderBase::CreateGCRelocate(Instruction * Statepoint,int BaseOffset,int DerivedOffset,Type * ResultType,const Twine & Name="")
```

Комментарий исходника

```
\brief Create a call to the experimental.gc.relocate intrinsics to
project the relocated value of one pointer from the statepoint.
```

<a id="sym-1925589"></a>

## llvm::IRBuilderBase::CreateMaskedIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 499 · prototype

```
CallInst * llvm::IRBuilderBase::CreateMaskedIntrinsic(Intrinsic::ID Id,ArrayRef<Value * > Ops,Type * DataTy,const Twine & Name="")
```

Комментарий исходника

```
\brief Create a call to a masked intrinsic with given Id.
Masked intrinsic has only one overloaded type - data type.
```

<a id="sym-1925590"></a>

## llvm::IRBuilderBase::getCastedInt8PtrValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 502 · prototype

```
Value * llvm::IRBuilderBase::getCastedInt8PtrValue(Value * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925591"></a>

## llvm::IRBuilder::IRBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 527 · function

```
llvm::IRBuilder::IRBuilder(LLVMContext & C,const T & F,const Inserter & I=Inserter (),MDNode * FPMathTag=nullptr)
```

AST · строки 527–530

```
529 Инициализирует — : IRBuilderBase(C, FPMathTag), Inserter(I), Folder(F)
529 Пустое тело функции.
```

<a id="sym-1925592"></a>

## llvm::IRBuilder::IRBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 532 · function

```
llvm::IRBuilder::IRBuilder(LLVMContext & C,MDNode * FPMathTag=nullptr)
```

AST · строки 532–534

```
533 Инициализирует — : IRBuilderBase(C, FPMathTag), Folder()
533 Пустое тело функции.
```

<a id="sym-1925593"></a>

## llvm::IRBuilder::IRBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 536 · function

```
llvm::IRBuilder::IRBuilder(BasicBlock * TheBB,const T & F,MDNode * FPMathTag=nullptr)
```

AST · строки 536–539

```
537 Инициализирует — : IRBuilderBase(TheBB->getContext(), FPMathTag), Folder(F)
538 Вызывает SetInsertPoint(TheBB)
```

<a id="sym-1925594"></a>

## llvm::IRBuilder::IRBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 541 · function

```
llvm::IRBuilder::IRBuilder(BasicBlock * TheBB,MDNode * FPMathTag=nullptr)
```

AST · строки 541–544

```
542 Инициализирует — : IRBuilderBase(TheBB->getContext(), FPMathTag), Folder()
543 Вызывает SetInsertPoint(TheBB)
```

<a id="sym-1925595"></a>

## llvm::IRBuilder::IRBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 546 · function

```
llvm::IRBuilder::IRBuilder(Instruction * IP,MDNode * FPMathTag=nullptr)
```

AST · строки 546–549

```
547 Инициализирует — : IRBuilderBase(IP->getContext(), FPMathTag), Folder()
548 Вызывает SetInsertPoint(IP)
```

<a id="sym-1925596"></a>

## llvm::IRBuilder::IRBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 551 · function

```
llvm::IRBuilder::IRBuilder(BasicBlock * TheBB,BasicBlock::iterator IP,const T & F,MDNode * FPMathTag=nullptr)
```

AST · строки 551–555

```
553 Инициализирует — : IRBuilderBase(TheBB->getContext(), FPMathTag), Folder(F)
554 Вызывает SetInsertPoint(TheBB, IP)
```

<a id="sym-1925597"></a>

## llvm::IRBuilder::IRBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 557 · function

```
llvm::IRBuilder::IRBuilder(BasicBlock * TheBB,BasicBlock::iterator IP,MDNode * FPMathTag=nullptr)
```

AST · строки 557–561

```
559 Инициализирует — : IRBuilderBase(TheBB->getContext(), FPMathTag), Folder()
560 Вызывает SetInsertPoint(TheBB, IP)
```

<a id="sym-1925598"></a>

## llvm::IRBuilder::getFolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 564 · function

```
const T & llvm::IRBuilder::getFolder()
```

Границы Ctags · строки 564–564

```
564 Возвращает Folder
```

<a id="sym-1925599"></a>

## llvm::IRBuilder::isNamePreserving

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 568 · function

```
bool llvm::IRBuilder::isNamePreserving() const
```

AST · строки 568–568

```
568 Возвращает preserveNames
```

<a id="sym-1925600"></a>

## llvm::IRBuilder::Insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 572 · function

```
InstTy * llvm::IRBuilder::Insert(InstTy * I,const Twine & Name="") const
```

AST · строки 572–576

```
573 Вызывает this->InsertHelper(I, Name, BB, InsertPt)
574 Вызывает this->SetInstDebugLocation(I)
575 Возвращает I
```

<a id="sym-1925601"></a>

## llvm::IRBuilder::Insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 579 · function

```
Constant * llvm::IRBuilder::Insert(Constant * C,const Twine &="") const
```

AST · строки 579–581

```
580 Возвращает C
```

<a id="sym-1925602"></a>

## llvm::IRBuilder::addBranchWeights

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 591 · function

```
InstTy * llvm::IRBuilder::addBranchWeights(InstTy * I,MDNode * Weights)
```

AST · строки 591–595

```
592 Если (Weights)
593   Вызывает I->setMetadata(LLVMContext::MD_prof, Weights)
594 Возвращает I
```

<a id="sym-1925603"></a>

## llvm::IRBuilder::CreateRetVoid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 599 · function

```
ReturnInst * llvm::IRBuilder::CreateRetVoid()
```

AST · строки 599–601

```
600 Возвращает Insert(ReturnInst::Create(Context))
```

<a id="sym-1925604"></a>

## llvm::IRBuilder::CreateRet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 604 · function

```
ReturnInst * llvm::IRBuilder::CreateRet(Value * V)
```

AST · строки 604–606

```
605 Возвращает Insert(ReturnInst::Create(Context, V))
```

<a id="sym-1925605"></a>

## llvm::IRBuilder::CreateAggregateRet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 615 · function

```
ReturnInst * llvm::IRBuilder::CreateAggregateRet(Value * const * retVals,unsigned N)
```

AST · строки 615–620

```
616 Объявляет — Value *V = UndefValue::get(getCurrentFunctionReturnType());
617 Цикл — for (unsigned i = 0; i != N; ++i)
618   Записывает в V значение CreateInsertValue(V, retVals[i], i, "mrv")
619 Возвращает Insert(ReturnInst::Create(Context, V))
```

<a id="sym-1925606"></a>

## llvm::IRBuilder::CreateBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 623 · function

```
BranchInst * llvm::IRBuilder::CreateBr(BasicBlock * Dest)
```

AST · строки 623–625

```
624 Возвращает Insert(BranchInst::Create(Dest))
```

<a id="sym-1925607"></a>

## llvm::IRBuilder::CreateCondBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 629 · function

```
BranchInst * llvm::IRBuilder::CreateCondBr(Value * Cond,BasicBlock * True,BasicBlock * False,MDNode * BranchWeights=nullptr)
```

AST · строки 629–633

```
631 Возвращает Insert(addBranchWeights(BranchInst::Create(True, False, Cond), BranchWeights))
```

<a id="sym-1925608"></a>

## llvm::IRBuilder::CreateSwitch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 638 · function

```
SwitchInst * llvm::IRBuilder::CreateSwitch(Value * V,BasicBlock * Dest,unsigned NumCases=10,MDNode * BranchWeights=nullptr)
```

AST · строки 638–642

```
640 Возвращает Insert(addBranchWeights(SwitchInst::Create(V, Dest, NumCases), BranchWeights))
```

<a id="sym-1925609"></a>

## llvm::IRBuilder::CreateIndirectBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 647 · function

```
IndirectBrInst * llvm::IRBuilder::CreateIndirectBr(Value * Addr,unsigned NumDests=10)
```

AST · строки 647–649

```
648 Возвращает Insert(IndirectBrInst::Create(Addr, NumDests))
```

<a id="sym-1925610"></a>

## llvm::IRBuilder::CreateInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 651 · function

```
InvokeInst * llvm::IRBuilder::CreateInvoke(Value * Callee,BasicBlock * NormalDest,BasicBlock * UnwindDest,const Twine & Name="")
```

AST · строки 651–655

```
653 Возвращает Insert(InvokeInst::Create(Callee, NormalDest, UnwindDest, None), Name)
```

<a id="sym-1925611"></a>

## llvm::IRBuilder::CreateInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 656 · function

```
InvokeInst * llvm::IRBuilder::CreateInvoke(Value * Callee,BasicBlock * NormalDest,BasicBlock * UnwindDest,Value * Arg1,const Twine & Name="")
```

AST · строки 656–661

```
659 Возвращает Insert(InvokeInst::Create(Callee, NormalDest, UnwindDest, Arg1), Name)
```

<a id="sym-1925612"></a>

## llvm::IRBuilder::CreateInvoke3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 662 · function

```
InvokeInst * llvm::IRBuilder::CreateInvoke3(Value * Callee,BasicBlock * NormalDest,BasicBlock * UnwindDest,Value * Arg1,Value * Arg2,Value * Arg3,const Twine & Name="")
```

AST · строки 662–669

```
666 Объявляет — Value *Args[] = { Arg1, Arg2, Arg3 };
667 Возвращает Insert(InvokeInst::Create(Callee, NormalDest, UnwindDest, Args), Name)
```

<a id="sym-1925613"></a>

## llvm::IRBuilder::CreateInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 671 · function

```
InvokeInst * llvm::IRBuilder::CreateInvoke(Value * Callee,BasicBlock * NormalDest,BasicBlock * UnwindDest,ArrayRef<Value * > Args,const Twine & Name="")
```

AST · строки 671–676

```
674 Возвращает Insert(InvokeInst::Create(Callee, NormalDest, UnwindDest, Args), Name)
```

<a id="sym-1925614"></a>

## llvm::IRBuilder::CreateResume

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 678 · function

```
ResumeInst * llvm::IRBuilder::CreateResume(Value * Exn)
```

AST · строки 678–680

```
679 Возвращает Insert(ResumeInst::Create(Exn))
```

<a id="sym-1925615"></a>

## llvm::IRBuilder::CreateUnreachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 682 · function

```
UnreachableInst * llvm::IRBuilder::CreateUnreachable()
```

AST · строки 682–684

```
683 Возвращает Insert(new UnreachableInst(Context))
```

<a id="sym-1925616"></a>

## llvm::IRBuilder::CreateInsertNUWNSWBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 690 · function

```
BinaryOperator * llvm::IRBuilder::CreateInsertNUWNSWBinOp(BinaryOperator::BinaryOps Opc,Value * LHS,Value * RHS,const Twine & Name,bool HasNUW,bool HasNSW)
```

AST · строки 690–698

```
694 Объявляет — BinaryOperator *BO = Insert(BinaryOperator::Create(Opc, LHS, RHS), Name);
695 Если (HasNUW)
695   Вызывает BO->setHasNoUnsignedWrap()
696 Если (HasNSW)
696   Вызывает BO->setHasNoSignedWrap()
697 Возвращает BO
```

<a id="sym-1925617"></a>

## llvm::IRBuilder::AddFPMathAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 700 · function

```
Instruction * llvm::IRBuilder::AddFPMathAttributes(Instruction * I,MDNode * FPMathTag,FastMathFlags FMF) const
```

AST · строки 700–709

```
703 Если (!FPMathTag)
704   Записывает в FPMathTag значение DefaultFPMathTag
705 Если (FPMathTag)
706   Вызывает I->setMetadata(LLVMContext::MD_fpmath, FPMathTag)
707 Вызывает I->setFastMathFlags(FMF)
708 Возвращает I
```

<a id="sym-1925618"></a>

## llvm::IRBuilder::CreateAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 711 · function

```
Value * llvm::IRBuilder::CreateAdd(Value * LHS,Value * RHS,const Twine & Name="",bool HasNUW=false,bool HasNSW=false)
```

AST · строки 711–719

```
713 Если (AllowFolding)
714   Если (Constant *LC = dyn_cast<Constant>(LHS))
715     Если (Constant *RC = dyn_cast<Constant>(RHS))
716       Возвращает Insert(Folder.CreateAdd(LC, RC, HasNUW, HasNSW), Name)
717 Возвращает CreateInsertNUWNSWBinOp(Instruction::Add, LHS, RHS, Name, HasNUW, HasNSW)
```

<a id="sym-1925619"></a>

## llvm::IRBuilder::CreateNSWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 720 · function

```
Value * llvm::IRBuilder::CreateNSWAdd(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateAdd с аргументами LHS, RHS, Name, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–722

```
721 Возвращает CreateAdd(LHS, RHS, Name, false, true)
```

<a id="sym-1925620"></a>

## llvm::IRBuilder::CreateNUWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 723 · function

```
Value * llvm::IRBuilder::CreateNUWAdd(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateAdd с аргументами LHS, RHS, Name, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–725

```
724 Возвращает CreateAdd(LHS, RHS, Name, true, false)
```

<a id="sym-1925621"></a>

## llvm::IRBuilder::CreateFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 726 · function

```
Value * llvm::IRBuilder::CreateFAdd(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 726–734

```
728 Если (AllowFolding)
729   Если (Constant *LC = dyn_cast<Constant>(LHS))
730     Если (Constant *RC = dyn_cast<Constant>(RHS))
731       Возвращает Insert(Folder.CreateFAdd(LC, RC), Name)
732 Возвращает Insert(AddFPMathAttributes(BinaryOperator::CreateFAdd(LHS, RHS), FPMathTag, FMF), Name)
```

<a id="sym-1925622"></a>

## llvm::IRBuilder::CreateSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 735 · function

```
Value * llvm::IRBuilder::CreateSub(Value * LHS,Value * RHS,const Twine & Name="",bool HasNUW=false,bool HasNSW=false)
```

AST · строки 735–743

```
737 Если (AllowFolding)
738   Если (Constant *LC = dyn_cast<Constant>(LHS))
739     Если (Constant *RC = dyn_cast<Constant>(RHS))
740       Возвращает Insert(Folder.CreateSub(LC, RC, HasNUW, HasNSW), Name)
741 Возвращает CreateInsertNUWNSWBinOp(Instruction::Sub, LHS, RHS, Name, HasNUW, HasNSW)
```

<a id="sym-1925623"></a>

## llvm::IRBuilder::CreateNSWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 744 · function

```
Value * llvm::IRBuilder::CreateNSWSub(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateSub с аргументами LHS, RHS, Name, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–746

```
745 Возвращает CreateSub(LHS, RHS, Name, false, true)
```

<a id="sym-1925624"></a>

## llvm::IRBuilder::CreateNUWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 747 · function

```
Value * llvm::IRBuilder::CreateNUWSub(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateSub с аргументами LHS, RHS, Name, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–749

```
748 Возвращает CreateSub(LHS, RHS, Name, true, false)
```

<a id="sym-1925625"></a>

## llvm::IRBuilder::CreateFSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 750 · function

```
Value * llvm::IRBuilder::CreateFSub(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 750–758

```
752 Если (AllowFolding)
753   Если (Constant *LC = dyn_cast<Constant>(LHS))
754     Если (Constant *RC = dyn_cast<Constant>(RHS))
755       Возвращает Insert(Folder.CreateFSub(LC, RC), Name)
756 Возвращает Insert(AddFPMathAttributes(BinaryOperator::CreateFSub(LHS, RHS), FPMathTag, FMF), Name)
```

<a id="sym-1925626"></a>

## llvm::IRBuilder::CreateMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 759 · function

```
Value * llvm::IRBuilder::CreateMul(Value * LHS,Value * RHS,const Twine & Name="",bool HasNUW=false,bool HasNSW=false)
```

AST · строки 759–767

```
761 Если (AllowFolding)
762   Если (Constant *LC = dyn_cast<Constant>(LHS))
763     Если (Constant *RC = dyn_cast<Constant>(RHS))
764       Возвращает Insert(Folder.CreateMul(LC, RC, HasNUW, HasNSW), Name)
765 Возвращает CreateInsertNUWNSWBinOp(Instruction::Mul, LHS, RHS, Name, HasNUW, HasNSW)
```

<a id="sym-1925627"></a>

## llvm::IRBuilder::CreateNSWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 768 · function

```
Value * llvm::IRBuilder::CreateNSWMul(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateMul с аргументами LHS, RHS, Name, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–770

```
769 Возвращает CreateMul(LHS, RHS, Name, false, true)
```

<a id="sym-1925628"></a>

## llvm::IRBuilder::CreateNUWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 771 · function

```
Value * llvm::IRBuilder::CreateNUWMul(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateMul с аргументами LHS, RHS, Name, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–773

```
772 Возвращает CreateMul(LHS, RHS, Name, true, false)
```

<a id="sym-1925629"></a>

## llvm::IRBuilder::CreateFMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 774 · function

```
Value * llvm::IRBuilder::CreateFMul(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 774–782

```
776 Если (AllowFolding)
777   Если (Constant *LC = dyn_cast<Constant>(LHS))
778     Если (Constant *RC = dyn_cast<Constant>(RHS))
779       Возвращает Insert(Folder.CreateFMul(LC, RC), Name)
780 Возвращает Insert(AddFPMathAttributes(BinaryOperator::CreateFMul(LHS, RHS), FPMathTag, FMF), Name)
```

<a id="sym-1925630"></a>

## llvm::IRBuilder::CreateUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 783 · function

```
Value * llvm::IRBuilder::CreateUDiv(Value * LHS,Value * RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 783–792

```
785 Если (AllowFolding)
786   Если (Constant *LC = dyn_cast<Constant>(LHS))
787     Если (Constant *RC = dyn_cast<Constant>(RHS))
788       Возвращает Insert(Folder.CreateUDiv(LC, RC, isExact), Name)
789 Если (!isExact)
790   Возвращает Insert(BinaryOperator::CreateUDiv(LHS, RHS), Name)
791 Возвращает Insert(BinaryOperator::CreateExactUDiv(LHS, RHS), Name)
```

<a id="sym-1925631"></a>

## llvm::IRBuilder::CreateExactUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 793 · function

```
Value * llvm::IRBuilder::CreateExactUDiv(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateUDiv с аргументами LHS, RHS, Name, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–795

```
794 Возвращает CreateUDiv(LHS, RHS, Name, true)
```

<a id="sym-1925632"></a>

## llvm::IRBuilder::CreateSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 796 · function

```
Value * llvm::IRBuilder::CreateSDiv(Value * LHS,Value * RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 796–805

```
798 Если (AllowFolding)
799   Если (Constant *LC = dyn_cast<Constant>(LHS))
800     Если (Constant *RC = dyn_cast<Constant>(RHS))
801       Возвращает Insert(Folder.CreateSDiv(LC, RC, isExact), Name)
802 Если (!isExact)
803   Возвращает Insert(BinaryOperator::CreateSDiv(LHS, RHS), Name)
804 Возвращает Insert(BinaryOperator::CreateExactSDiv(LHS, RHS), Name)
```

<a id="sym-1925633"></a>

## llvm::IRBuilder::CreateExactSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 806 · function

```
Value * llvm::IRBuilder::CreateExactSDiv(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateSDiv с аргументами LHS, RHS, Name, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–808

```
807 Возвращает CreateSDiv(LHS, RHS, Name, true)
```

<a id="sym-1925634"></a>

## llvm::IRBuilder::CreateFDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 809 · function

```
Value * llvm::IRBuilder::CreateFDiv(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 809–817

```
811 Если (AllowFolding)
812   Если (Constant *LC = dyn_cast<Constant>(LHS))
813     Если (Constant *RC = dyn_cast<Constant>(RHS))
814       Возвращает Insert(Folder.CreateFDiv(LC, RC), Name)
815 Возвращает Insert(AddFPMathAttributes(BinaryOperator::CreateFDiv(LHS, RHS), FPMathTag, FMF), Name)
```

<a id="sym-1925635"></a>

## llvm::IRBuilder::CreateURem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 818 · function

```
Value * llvm::IRBuilder::CreateURem(Value * LHS,Value * RHS,const Twine & Name="")
```

AST · строки 818–824

```
819 Если (AllowFolding)
820   Если (Constant *LC = dyn_cast<Constant>(LHS))
821     Если (Constant *RC = dyn_cast<Constant>(RHS))
822       Возвращает Insert(Folder.CreateURem(LC, RC), Name)
823 Возвращает Insert(BinaryOperator::CreateURem(LHS, RHS), Name)
```

<a id="sym-1925636"></a>

## llvm::IRBuilder::CreateSRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 825 · function

```
Value * llvm::IRBuilder::CreateSRem(Value * LHS,Value * RHS,const Twine & Name="")
```

AST · строки 825–831

```
826 Если (AllowFolding)
827   Если (Constant *LC = dyn_cast<Constant>(LHS))
828     Если (Constant *RC = dyn_cast<Constant>(RHS))
829       Возвращает Insert(Folder.CreateSRem(LC, RC), Name)
830 Возвращает Insert(BinaryOperator::CreateSRem(LHS, RHS), Name)
```

<a id="sym-1925637"></a>

## llvm::IRBuilder::CreateFRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 832 · function

```
Value * llvm::IRBuilder::CreateFRem(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 832–840

```
834 Если (AllowFolding)
835   Если (Constant *LC = dyn_cast<Constant>(LHS))
836     Если (Constant *RC = dyn_cast<Constant>(RHS))
837       Возвращает Insert(Folder.CreateFRem(LC, RC), Name)
838 Возвращает Insert(AddFPMathAttributes(BinaryOperator::CreateFRem(LHS, RHS), FPMathTag, FMF), Name)
```

<a id="sym-1925638"></a>

## llvm::IRBuilder::CreateShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 842 · function

```
Value * llvm::IRBuilder::CreateShl(Value * LHS,Value * RHS,const Twine & Name="",bool HasNUW=false,bool HasNSW=false)
```

AST · строки 842–850

```
844 Если (AllowFolding)
845   Если (Constant *LC = dyn_cast<Constant>(LHS))
846     Если (Constant *RC = dyn_cast<Constant>(RHS))
847       Возвращает Insert(Folder.CreateShl(LC, RC, HasNUW, HasNSW), Name)
848 Возвращает CreateInsertNUWNSWBinOp(Instruction::Shl, LHS, RHS, Name, HasNUW, HasNSW)
```

<a id="sym-1925639"></a>

## llvm::IRBuilder::CreateShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 851 · function

```
Value * llvm::IRBuilder::CreateShl(Value * LHS,const APInt & RHS,const Twine & Name="",bool HasNUW=false,bool HasNSW=false)
```

AST · строки 851–855

```
853 Возвращает CreateShl(LHS, ConstantInt::get(LHS->getType(), RHS), Name, HasNUW, HasNSW)
```

<a id="sym-1925640"></a>

## llvm::IRBuilder::CreateShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 856 · function

```
Value * llvm::IRBuilder::CreateShl(Value * LHS,uint64_t RHS,const Twine & Name="",bool HasNUW=false,bool HasNSW=false)
```

AST · строки 856–860

```
858 Возвращает CreateShl(LHS, ConstantInt::get(LHS->getType(), RHS), Name, HasNUW, HasNSW)
```

<a id="sym-1925641"></a>

## llvm::IRBuilder::CreateLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 862 · function

```
Value * llvm::IRBuilder::CreateLShr(Value * LHS,Value * RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 862–871

```
864 Если (AllowFolding)
865   Если (Constant *LC = dyn_cast<Constant>(LHS))
866     Если (Constant *RC = dyn_cast<Constant>(RHS))
867       Возвращает Insert(Folder.CreateLShr(LC, RC, isExact), Name)
868 Если (!isExact)
869   Возвращает Insert(BinaryOperator::CreateLShr(LHS, RHS), Name)
870 Возвращает Insert(BinaryOperator::CreateExactLShr(LHS, RHS), Name)
```

<a id="sym-1925642"></a>

## llvm::IRBuilder::CreateLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 872 · function

```
Value * llvm::IRBuilder::CreateLShr(Value * LHS,const APInt & RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 872–875

```
874 Возвращает CreateLShr(LHS, ConstantInt::get(LHS->getType(), RHS), Name,isExact)
```

<a id="sym-1925643"></a>

## llvm::IRBuilder::CreateLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 876 · function

```
Value * llvm::IRBuilder::CreateLShr(Value * LHS,uint64_t RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 876–879

```
878 Возвращает CreateLShr(LHS, ConstantInt::get(LHS->getType(), RHS), Name,isExact)
```

<a id="sym-1925644"></a>

## llvm::IRBuilder::CreateAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 881 · function

```
Value * llvm::IRBuilder::CreateAShr(Value * LHS,Value * RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 881–890

```
883 Если (AllowFolding)
884   Если (Constant *LC = dyn_cast<Constant>(LHS))
885     Если (Constant *RC = dyn_cast<Constant>(RHS))
886       Возвращает Insert(Folder.CreateAShr(LC, RC, isExact), Name)
887 Если (!isExact)
888   Возвращает Insert(BinaryOperator::CreateAShr(LHS, RHS), Name)
889 Возвращает Insert(BinaryOperator::CreateExactAShr(LHS, RHS), Name)
```

<a id="sym-1925645"></a>

## llvm::IRBuilder::CreateAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 891 · function

```
Value * llvm::IRBuilder::CreateAShr(Value * LHS,const APInt & RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 891–894

```
893 Возвращает CreateAShr(LHS, ConstantInt::get(LHS->getType(), RHS), Name,isExact)
```

<a id="sym-1925646"></a>

## llvm::IRBuilder::CreateAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 895 · function

```
Value * llvm::IRBuilder::CreateAShr(Value * LHS,uint64_t RHS,const Twine & Name="",bool isExact=false)
```

AST · строки 895–898

```
897 Возвращает CreateAShr(LHS, ConstantInt::get(LHS->getType(), RHS), Name,isExact)
```

<a id="sym-1925647"></a>

## llvm::IRBuilder::CreateAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 900 · function

```
Value * llvm::IRBuilder::CreateAnd(Value * LHS,Value * RHS,const Twine & Name="")
```

AST · строки 900–909

```
901 Если (AllowFolding)
902   Если (Constant *RC = dyn_cast<Constant>(RHS))
903     Если (isa<ConstantInt>(RC) && cast<ConstantInt>(RC)->isAllOnesValue())
904       Возвращает LHS
905     Если (Constant *LC = dyn_cast<Constant>(LHS))
906       Возвращает Insert(Folder.CreateAnd(LC, RC), Name)
908 Возвращает Insert(BinaryOperator::CreateAnd(LHS, RHS), Name)
```

<a id="sym-1925648"></a>

## llvm::IRBuilder::CreateAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 910 · function

```
Value * llvm::IRBuilder::CreateAnd(Value * LHS,const APInt & RHS,const Twine & Name="")
```

AST · строки 910–912

```
911 Возвращает CreateAnd(LHS, ConstantInt::get(LHS->getType(), RHS), Name)
```

<a id="sym-1925649"></a>

## llvm::IRBuilder::CreateAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 913 · function

```
Value * llvm::IRBuilder::CreateAnd(Value * LHS,uint64_t RHS,const Twine & Name="")
```

AST · строки 913–915

```
914 Возвращает CreateAnd(LHS, ConstantInt::get(LHS->getType(), RHS), Name)
```

<a id="sym-1925650"></a>

## llvm::IRBuilder::CreateOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 917 · function

```
Value * llvm::IRBuilder::CreateOr(Value * LHS,Value * RHS,const Twine & Name="")
```

AST · строки 917–926

```
918 Если (AllowFolding)
919   Если (Constant *RC = dyn_cast<Constant>(RHS))
920     Если (RC->isNullValue())
921       Возвращает LHS
922     Если (Constant *LC = dyn_cast<Constant>(LHS))
923       Возвращает Insert(Folder.CreateOr(LC, RC), Name)
925 Возвращает Insert(BinaryOperator::CreateOr(LHS, RHS), Name)
```

<a id="sym-1925651"></a>

## llvm::IRBuilder::CreateOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 927 · function

```
Value * llvm::IRBuilder::CreateOr(Value * LHS,const APInt & RHS,const Twine & Name="")
```

AST · строки 927–929

```
928 Возвращает CreateOr(LHS, ConstantInt::get(LHS->getType(), RHS), Name)
```

<a id="sym-1925652"></a>

## llvm::IRBuilder::CreateOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 930 · function

```
Value * llvm::IRBuilder::CreateOr(Value * LHS,uint64_t RHS,const Twine & Name="")
```

AST · строки 930–932

```
931 Возвращает CreateOr(LHS, ConstantInt::get(LHS->getType(), RHS), Name)
```

<a id="sym-1925653"></a>

## llvm::IRBuilder::CreateXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 934 · function

```
Value * llvm::IRBuilder::CreateXor(Value * LHS,Value * RHS,const Twine & Name="")
```

AST · строки 934–940

```
935 Если (AllowFolding)
936   Если (Constant *LC = dyn_cast<Constant>(LHS))
937     Если (Constant *RC = dyn_cast<Constant>(RHS))
938       Возвращает Insert(Folder.CreateXor(LC, RC), Name)
939 Возвращает Insert(BinaryOperator::CreateXor(LHS, RHS), Name)
```

<a id="sym-1925654"></a>

## llvm::IRBuilder::CreateXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 941 · function

```
Value * llvm::IRBuilder::CreateXor(Value * LHS,const APInt & RHS,const Twine & Name="")
```

AST · строки 941–943

```
942 Возвращает CreateXor(LHS, ConstantInt::get(LHS->getType(), RHS), Name)
```

<a id="sym-1925655"></a>

## llvm::IRBuilder::CreateXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 944 · function

```
Value * llvm::IRBuilder::CreateXor(Value * LHS,uint64_t RHS,const Twine & Name="")
```

AST · строки 944–946

```
945 Возвращает CreateXor(LHS, ConstantInt::get(LHS->getType(), RHS), Name)
```

<a id="sym-1925656"></a>

## llvm::IRBuilder::CreateBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 948 · function

```
Value * llvm::IRBuilder::CreateBinOp(Instruction::BinaryOps Opc,Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 948–959

```
951 Если (AllowFolding)
952   Если (Constant *LC = dyn_cast<Constant>(LHS))
953     Если (Constant *RC = dyn_cast<Constant>(RHS))
954       Возвращает Insert(Folder.CreateBinOp(Opc, LC, RC), Name)
955 Объявляет — llvm::Instruction *BinOp = BinaryOperator::Create(Opc, LHS, RHS);
956 Если (isa<FPMathOperator>(BinOp))
957   Записывает в BinOp значение AddFPMathAttributes(BinOp, FPMathTag, FMF)
958 Возвращает Insert(BinOp, Name)
```

<a id="sym-1925657"></a>

## llvm::IRBuilder::CreateNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 961 · function

```
Value * llvm::IRBuilder::CreateNeg(Value * V,const Twine & Name="",bool HasNUW=false,bool HasNSW=false)
```

AST · строки 961–970

```
963 Если (AllowFolding)
964   Если (Constant *VC = dyn_cast<Constant>(V))
965     Возвращает Insert(Folder.CreateNeg(VC, HasNUW, HasNSW), Name)
966 Объявляет — BinaryOperator *BO = Insert(BinaryOperator::CreateNeg(V), Name);
967 Если (HasNUW)
967   Вызывает BO->setHasNoUnsignedWrap()
968 Если (HasNSW)
968   Вызывает BO->setHasNoSignedWrap()
969 Возвращает BO
```

<a id="sym-1925658"></a>

## llvm::IRBuilder::CreateNSWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 971 · function

```
Value * llvm::IRBuilder::CreateNSWNeg(Value * V,const Twine & Name="")
```

Возвращает результат CreateNeg с аргументами V, Name, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–973

```
972 Возвращает CreateNeg(V, Name, false, true)
```

<a id="sym-1925659"></a>

## llvm::IRBuilder::CreateNUWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 974 · function

```
Value * llvm::IRBuilder::CreateNUWNeg(Value * V,const Twine & Name="")
```

Возвращает результат CreateNeg с аргументами V, Name, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–976

```
975 Возвращает CreateNeg(V, Name, true, false)
```

<a id="sym-1925660"></a>

## llvm::IRBuilder::CreateFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 977 · function

```
Value * llvm::IRBuilder::CreateFNeg(Value * V,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 977–984

```
979 Если (AllowFolding)
980   Если (Constant *VC = dyn_cast<Constant>(V))
981     Возвращает Insert(Folder.CreateFNeg(VC), Name)
982 Возвращает Insert(AddFPMathAttributes(BinaryOperator::CreateFNeg(V), FPMathTag, FMF), Name)
```

<a id="sym-1925661"></a>

## llvm::IRBuilder::CreateNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 985 · function

```
Value * llvm::IRBuilder::CreateNot(Value * V,const Twine & Name="")
```

AST · строки 985–990

```
986 Если (AllowFolding)
987   Если (Constant *VC = dyn_cast<Constant>(V))
988     Возвращает Insert(Folder.CreateNot(VC), Name)
989 Возвращает Insert(BinaryOperator::CreateNot(V), Name)
```

<a id="sym-1925662"></a>

## llvm::IRBuilder::CreateAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 996 · function

```
AllocaInst * llvm::IRBuilder::CreateAlloca(Type * Ty,Value * ArraySize=nullptr,const Twine & Name="")
```

AST · строки 996–999

```
998 Возвращает Insert(new AllocaInst(Ty, ArraySize), Name)
```

<a id="sym-1925663"></a>

## llvm::IRBuilder::CreateLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1002 · function

```
LoadInst * llvm::IRBuilder::CreateLoad(Value * Ptr,const char * Name)
```

AST · строки 1002–1004

```
1003 Возвращает Insert(new LoadInst(Ptr), Name)
```

<a id="sym-1925664"></a>

## llvm::IRBuilder::CreateLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1005 · function

```
LoadInst * llvm::IRBuilder::CreateLoad(Value * Ptr,const Twine & Name="")
```

AST · строки 1005–1007

```
1006 Возвращает Insert(new LoadInst(Ptr), Name)
```

<a id="sym-1925665"></a>

## llvm::IRBuilder::CreateLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1008 · function

```
LoadInst * llvm::IRBuilder::CreateLoad(Type * Ty,Value * Ptr,const Twine & Name="")
```

AST · строки 1008–1010

```
1009 Возвращает Insert(new LoadInst(Ty, Ptr), Name)
```

<a id="sym-1925666"></a>

## llvm::IRBuilder::CreateLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1011 · function

```
LoadInst * llvm::IRBuilder::CreateLoad(Value * Ptr,bool isVolatile,const Twine & Name="")
```

AST · строки 1011–1013

```
1012 Возвращает Insert(new LoadInst(Ptr, nullptr, isVolatile), Name)
```

<a id="sym-1925667"></a>

## llvm::IRBuilder::CreateStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1014 · function

```
StoreInst * llvm::IRBuilder::CreateStore(Value * Val,Value * Ptr,bool isVolatile=false)
```

AST · строки 1014–1016

```
1015 Возвращает Insert(new StoreInst(Val, Ptr, isVolatile))
```

<a id="sym-1925668"></a>

## llvm::IRBuilder::CreateAlignedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1020 · function

```
LoadInst * llvm::IRBuilder::CreateAlignedLoad(Value * Ptr,unsigned Align,const char * Name)
```

AST · строки 1020–1024

```
1021 Объявляет — LoadInst *LI = CreateLoad(Ptr, Name);
1022 Вызывает LI->setAlignment(Align)
1023 Возвращает LI
```

<a id="sym-1925669"></a>

## llvm::IRBuilder::CreateAlignedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1025 · function

```
LoadInst * llvm::IRBuilder::CreateAlignedLoad(Value * Ptr,unsigned Align,const Twine & Name="")
```

AST · строки 1025–1030

```
1027 Объявляет — LoadInst *LI = CreateLoad(Ptr, Name);
1028 Вызывает LI->setAlignment(Align)
1029 Возвращает LI
```

<a id="sym-1925670"></a>

## llvm::IRBuilder::CreateAlignedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1031 · function

```
LoadInst * llvm::IRBuilder::CreateAlignedLoad(Value * Ptr,unsigned Align,bool isVolatile,const Twine & Name="")
```

AST · строки 1031–1036

```
1033 Объявляет — LoadInst *LI = CreateLoad(Ptr, isVolatile, Name);
1034 Вызывает LI->setAlignment(Align)
1035 Возвращает LI
```

<a id="sym-1925671"></a>

## llvm::IRBuilder::CreateAlignedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1037 · function

```
StoreInst * llvm::IRBuilder::CreateAlignedStore(Value * Val,Value * Ptr,unsigned Align,bool isVolatile=false)
```

AST · строки 1037–1042

```
1039 Объявляет — StoreInst *SI = CreateStore(Val, Ptr, isVolatile);
1040 Вызывает SI->setAlignment(Align)
1041 Возвращает SI
```

<a id="sym-1925672"></a>

## llvm::IRBuilder::CreateFence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1043 · function

```
FenceInst * llvm::IRBuilder::CreateFence(AtomicOrdering Ordering,SynchronizationScope SynchScope=CrossThread,const Twine & Name="")
```

AST · строки 1043–1047

```
1046 Возвращает Insert(new FenceInst(Context, Ordering, SynchScope), Name)
```

<a id="sym-1925673"></a>

## llvm::IRBuilder::CreateAtomicCmpXchg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1049 · function

```
AtomicCmpXchgInst * llvm::IRBuilder::CreateAtomicCmpXchg(Value * Ptr,Value * Cmp,Value * New,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope=CrossThread)
```

AST · строки 1049–1055

```
1053 Возвращает Insert(new AtomicCmpXchgInst(Ptr, Cmp, New, SuccessOrdering, FailureOrdering, SynchScope))
```

<a id="sym-1925674"></a>

## llvm::IRBuilder::CreateAtomicRMW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1056 · function

```
AtomicRMWInst * llvm::IRBuilder::CreateAtomicRMW(AtomicRMWInst::BinOp Op,Value * Ptr,Value * Val,AtomicOrdering Ordering,SynchronizationScope SynchScope=CrossThread)
```

AST · строки 1056–1060

```
1059 Возвращает Insert(new AtomicRMWInst(Op, Ptr, Val, Ordering, SynchScope))
```

<a id="sym-1925675"></a>

## llvm::IRBuilder::CreateGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1061 · function

```
Value * llvm::IRBuilder::CreateGEP(Value * Ptr,ArrayRef<Value * > IdxList,const Twine & Name="")
```

Возвращает результат CreateGEP с аргументами nullptr, Ptr, IdxList, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1064

```
1063 Возвращает CreateGEP(nullptr, Ptr, IdxList, Name)
```

<a id="sym-1925676"></a>

## llvm::IRBuilder::CreateGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1065 · function

```
Value * llvm::IRBuilder::CreateGEP(Type * Ty,Value * Ptr,ArrayRef<Value * > IdxList,const Twine & Name="")
```

AST · строки 1065–1078

```
1067 Если (AllowFolding)
1068   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1070     Объявляет — size_t i, e;
1071     Цикл — for (i = 0, e = IdxList.size(); i != e; ++i)
1072       Если (!isa<Constant>(IdxList[i]))
1073         Выходит из ближайшего цикла или switch — break;
1074     Если (i == e)
1075       Возвращает Insert(Folder.CreateGetElementPtr(Ty, PC, IdxList), Name)
1077 Возвращает Insert(GetElementPtrInst::Create(Ty, Ptr, IdxList), Name)
```

<a id="sym-1925677"></a>

## llvm::IRBuilder::CreateInBoundsGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1079 · function

```
Value * llvm::IRBuilder::CreateInBoundsGEP(Value * Ptr,ArrayRef<Value * > IdxList,const Twine & Name="")
```

Возвращает результат CreateInBoundsGEP с аргументами nullptr, Ptr, IdxList, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1082

```
1081 Возвращает CreateInBoundsGEP(nullptr, Ptr, IdxList, Name)
```

<a id="sym-1925678"></a>

## llvm::IRBuilder::CreateInBoundsGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1083 · function

```
Value * llvm::IRBuilder::CreateInBoundsGEP(Type * Ty,Value * Ptr,ArrayRef<Value * > IdxList,const Twine & Name="")
```

AST · строки 1083–1097

```
1085 Если (AllowFolding)
1086   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1088     Объявляет — size_t i, e;
1089     Цикл — for (i = 0, e = IdxList.size(); i != e; ++i)
1090       Если (!isa<Constant>(IdxList[i]))
1091         Выходит из ближайшего цикла или switch — break;
1092     Если (i == e)
1093       Возвращает Insert(Folder.CreateInBoundsGetElementPtr(Ty, PC, IdxList), Name)
1096 Возвращает Insert(GetElementPtrInst::CreateInBounds(Ty, Ptr, IdxList), Name)
```

<a id="sym-1925679"></a>

## llvm::IRBuilder::CreateGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1098 · function

```
Value * llvm::IRBuilder::CreateGEP(Value * Ptr,Value * Idx,const Twine & Name="")
```

Возвращает результат CreateGEP с аргументами nullptr, Ptr, Idx, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1100

```
1099 Возвращает CreateGEP(nullptr, Ptr, Idx, Name)
```

<a id="sym-1925680"></a>

## llvm::IRBuilder::CreateGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1101 · function

```
Value * llvm::IRBuilder::CreateGEP(Type * Ty,Value * Ptr,Value * Idx,const Twine & Name="")
```

AST · строки 1101–1107

```
1102 Если (AllowFolding)
1103   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1104     Если (Constant *IC = dyn_cast<Constant>(Idx))
1105       Возвращает Insert(Folder.CreateGetElementPtr(Ty, PC, IC), Name)
1106 Возвращает Insert(GetElementPtrInst::Create(Ty, Ptr, Idx), Name)
```

<a id="sym-1925681"></a>

## llvm::IRBuilder::CreateInBoundsGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1108 · function

```
Value * llvm::IRBuilder::CreateInBoundsGEP(Type * Ty,Value * Ptr,Value * Idx,const Twine & Name="")
```

AST · строки 1108–1115

```
1110 Если (AllowFolding)
1111   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1112     Если (Constant *IC = dyn_cast<Constant>(Idx))
1113       Возвращает Insert(Folder.CreateInBoundsGetElementPtr(Ty, PC, IC), Name)
1114 Возвращает Insert(GetElementPtrInst::CreateInBounds(Ty, Ptr, Idx), Name)
```

<a id="sym-1925682"></a>

## llvm::IRBuilder::CreateConstGEP1_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1116 · function

```
Value * llvm::IRBuilder::CreateConstGEP1_32(Value * Ptr,unsigned Idx0,const Twine & Name="")
```

Возвращает результат CreateConstGEP1_32 с аргументами nullptr, Ptr, Idx0, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1116–1118

```
1117 Возвращает CreateConstGEP1_32(nullptr, Ptr, Idx0, Name)
```

<a id="sym-1925683"></a>

## llvm::IRBuilder::CreateConstGEP1_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1119 · function

```
Value * llvm::IRBuilder::CreateConstGEP1_32(Type * Ty,Value * Ptr,unsigned Idx0,const Twine & Name="")
```

AST · строки 1119–1128

```
1121 Объявляет — Value *Idx = ConstantInt::get(Type::getInt32Ty(Context), Idx0);
1123 Если (AllowFolding)
1124   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1125     Возвращает Insert(Folder.CreateGetElementPtr(Ty, PC, Idx), Name)
1127 Возвращает Insert(GetElementPtrInst::Create(Ty, Ptr, Idx), Name)
```

<a id="sym-1925684"></a>

## llvm::IRBuilder::CreateConstInBoundsGEP1_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1129 · function

```
Value * llvm::IRBuilder::CreateConstInBoundsGEP1_32(Type * Ty,Value * Ptr,unsigned Idx0,const Twine & Name="")
```

AST · строки 1129–1138

```
1131 Объявляет — Value *Idx = ConstantInt::get(Type::getInt32Ty(Context), Idx0);
1133 Если (AllowFolding)
1134   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1135     Возвращает Insert(Folder.CreateInBoundsGetElementPtr(Ty, PC, Idx), Name)
1137 Возвращает Insert(GetElementPtrInst::CreateInBounds(Ty, Ptr, Idx), Name)
```

<a id="sym-1925685"></a>

## llvm::IRBuilder::CreateConstGEP2_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1139 · function

```
Value * llvm::IRBuilder::CreateConstGEP2_32(Type * Ty,Value * Ptr,unsigned Idx0,unsigned Idx1,const Twine & Name="")
```

AST · строки 1139–1151

```
1141 Объявляет — Value *Idxs[] = { ConstantInt::get(Type::getInt32Ty(Context), Idx0), ConstantInt::get(Type::getInt32Ty(Context), Idx1) };
1146 Если (AllowFolding)
1147   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1148     Возвращает Insert(Folder.CreateGetElementPtr(Ty, PC, Idxs), Name)
1150 Возвращает Insert(GetElementPtrInst::Create(Ty, Ptr, Idxs), Name)
```

<a id="sym-1925686"></a>

## llvm::IRBuilder::CreateConstInBoundsGEP2_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1152 · function

```
Value * llvm::IRBuilder::CreateConstInBoundsGEP2_32(Type * Ty,Value * Ptr,unsigned Idx0,unsigned Idx1,const Twine & Name="")
```

AST · строки 1152–1164

```
1154 Объявляет — Value *Idxs[] = { ConstantInt::get(Type::getInt32Ty(Context), Idx0), ConstantInt::get(Type::getInt32Ty(Context), Idx1) };
1159 Если (AllowFolding)
1160   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1161     Возвращает Insert(Folder.CreateInBoundsGetElementPtr(Ty, PC, Idxs), Name)
1163 Возвращает Insert(GetElementPtrInst::CreateInBounds(Ty, Ptr, Idxs), Name)
```

<a id="sym-1925687"></a>

## llvm::IRBuilder::CreateConstGEP1_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1165 · function

```
Value * llvm::IRBuilder::CreateConstGEP1_64(Value * Ptr,uint64_t Idx0,const Twine & Name="")
```

AST · строки 1165–1173

```
1166 Объявляет — Value *Idx = ConstantInt::get(Type::getInt64Ty(Context), Idx0);
1168 Если (AllowFolding)
1169   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1170     Возвращает Insert(Folder.CreateGetElementPtr(nullptr, PC, Idx), Name)
1172 Возвращает Insert(GetElementPtrInst::Create(nullptr, Ptr, Idx), Name)
```

<a id="sym-1925688"></a>

## llvm::IRBuilder::CreateConstInBoundsGEP1_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1174 · function

```
Value * llvm::IRBuilder::CreateConstInBoundsGEP1_64(Value * Ptr,uint64_t Idx0,const Twine & Name="")
```

AST · строки 1174–1183

```
1176 Объявляет — Value *Idx = ConstantInt::get(Type::getInt64Ty(Context), Idx0);
1178 Если (AllowFolding)
1179   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1180     Возвращает Insert(Folder.CreateInBoundsGetElementPtr(nullptr, PC, Idx), Name)
1182 Возвращает Insert(GetElementPtrInst::CreateInBounds(nullptr, Ptr, Idx), Name)
```

<a id="sym-1925689"></a>

## llvm::IRBuilder::CreateConstGEP2_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1184 · function

```
Value * llvm::IRBuilder::CreateConstGEP2_64(Value * Ptr,uint64_t Idx0,uint64_t Idx1,const Twine & Name="")
```

AST · строки 1184–1196

```
1186 Объявляет — Value *Idxs[] = { ConstantInt::get(Type::getInt64Ty(Context), Idx0), ConstantInt::get(Type::getInt64Ty(Context), Idx1) };
1191 Если (AllowFolding)
1192   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1193     Возвращает Insert(Folder.CreateGetElementPtr(nullptr, PC, Idxs), Name)
1195 Возвращает Insert(GetElementPtrInst::Create(nullptr, Ptr, Idxs), Name)
```

<a id="sym-1925690"></a>

## llvm::IRBuilder::CreateConstInBoundsGEP2_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1197 · function

```
Value * llvm::IRBuilder::CreateConstInBoundsGEP2_64(Value * Ptr,uint64_t Idx0,uint64_t Idx1,const Twine & Name="")
```

AST · строки 1197–1210

```
1199 Объявляет — Value *Idxs[] = { ConstantInt::get(Type::getInt64Ty(Context), Idx0), ConstantInt::get(Type::getInt64Ty(Context), Idx1) };
1204 Если (AllowFolding)
1205   Если (Constant *PC = dyn_cast<Constant>(Ptr))
1206     Возвращает Insert(Folder.CreateInBoundsGetElementPtr(nullptr, PC, Idxs), Name)
1209 Возвращает Insert(GetElementPtrInst::CreateInBounds(nullptr, Ptr, Idxs), Name)
```

<a id="sym-1925691"></a>

## llvm::IRBuilder::CreateStructGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1211 · function

```
Value * llvm::IRBuilder::CreateStructGEP(Type * Ty,Value * Ptr,unsigned Idx,const Twine & Name="")
```

Возвращает результат CreateConstInBoundsGEP2_32 с аргументами Ty, Ptr, 0, Idx, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1211–1214

```
1213 Возвращает CreateConstInBoundsGEP2_32(Ty, Ptr, 0, Idx, Name)
```

<a id="sym-1925692"></a>

## llvm::IRBuilder::CreateGlobalStringPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1218 · function

```
Value * llvm::IRBuilder::CreateGlobalStringPtr(StringRef Str,const Twine & Name="",unsigned AddressSpace=0)
```

AST · строки 1218–1224

```
1220 Объявляет — GlobalVariable *gv = CreateGlobalString(Str, Name, AddressSpace);
1221 Объявляет — Value *zero = ConstantInt::get(Type::getInt32Ty(Context), 0);
1222 Объявляет — Value *Args[] = { zero, zero };
1223 Возвращает CreateInBoundsGEP(gv->getValueType(), gv, Args, Name)
```

<a id="sym-1925693"></a>

## llvm::IRBuilder::CreateTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1230 · function

```
Value * llvm::IRBuilder::CreateTrunc(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::Trunc, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1230–1232

```
1231 Возвращает CreateCast(Instruction::Trunc, V, DestTy, Name)
```

<a id="sym-1925694"></a>

## llvm::IRBuilder::CreateZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1233 · function

```
Value * llvm::IRBuilder::CreateZExt(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::ZExt, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1235

```
1234 Возвращает CreateCast(Instruction::ZExt, V, DestTy, Name)
```

<a id="sym-1925695"></a>

## llvm::IRBuilder::CreateSExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1236 · function

```
Value * llvm::IRBuilder::CreateSExt(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::SExt, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1236–1238

```
1237 Возвращает CreateCast(Instruction::SExt, V, DestTy, Name)
```

<a id="sym-1925696"></a>

## llvm::IRBuilder::CreateZExtOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1241 · function

```
Value * llvm::IRBuilder::CreateZExtOrTrunc(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1241–1252

```
1243 Вызывает assert(V->getType()->isIntOrIntVectorTy() && DestTy->isIntOrIntVectorTy() && "Can only zero extend/truncate integers!")
1246 Объявляет — Type *VTy = V->getType();
1247 Если (VTy->getScalarSizeInBits() < DestTy->getScalarSizeInBits())
1248   Возвращает CreateZExt(V, DestTy, Name)
1249 Если (VTy->getScalarSizeInBits() > DestTy->getScalarSizeInBits())
1250   Возвращает CreateTrunc(V, DestTy, Name)
1251 Возвращает V
```

<a id="sym-1925697"></a>

## llvm::IRBuilder::CreateSExtOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1255 · function

```
Value * llvm::IRBuilder::CreateSExtOrTrunc(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1255–1266

```
1257 Вызывает assert(V->getType()->isIntOrIntVectorTy() && DestTy->isIntOrIntVectorTy() && "Can only sign extend/truncate integers!")
1260 Объявляет — Type *VTy = V->getType();
1261 Если (VTy->getScalarSizeInBits() < DestTy->getScalarSizeInBits())
1262   Возвращает CreateSExt(V, DestTy, Name)
1263 Если (VTy->getScalarSizeInBits() > DestTy->getScalarSizeInBits())
1264   Возвращает CreateTrunc(V, DestTy, Name)
1265 Возвращает V
```

<a id="sym-1925698"></a>

## llvm::IRBuilder::CreateFPToUI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1267 · function

```
Value * llvm::IRBuilder::CreateFPToUI(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::FPToUI, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1267–1269

```
1268 Возвращает CreateCast(Instruction::FPToUI, V, DestTy, Name)
```

<a id="sym-1925699"></a>

## llvm::IRBuilder::CreateFPToSI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1270 · function

```
Value * llvm::IRBuilder::CreateFPToSI(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::FPToSI, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1270–1272

```
1271 Возвращает CreateCast(Instruction::FPToSI, V, DestTy, Name)
```

<a id="sym-1925700"></a>

## llvm::IRBuilder::CreateUIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1273 · function

```
Value * llvm::IRBuilder::CreateUIToFP(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::UIToFP, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1275

```
1274 Возвращает CreateCast(Instruction::UIToFP, V, DestTy, Name)
```

<a id="sym-1925701"></a>

## llvm::IRBuilder::CreateSIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1276 · function

```
Value * llvm::IRBuilder::CreateSIToFP(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::SIToFP, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1276–1278

```
1277 Возвращает CreateCast(Instruction::SIToFP, V, DestTy, Name)
```

<a id="sym-1925702"></a>

## llvm::IRBuilder::CreateFPTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1279 · function

```
Value * llvm::IRBuilder::CreateFPTrunc(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::FPTrunc, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1282

```
1281 Возвращает CreateCast(Instruction::FPTrunc, V, DestTy, Name)
```

<a id="sym-1925703"></a>

## llvm::IRBuilder::CreateFPExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1283 · function

```
Value * llvm::IRBuilder::CreateFPExt(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::FPExt, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1283–1285

```
1284 Возвращает CreateCast(Instruction::FPExt, V, DestTy, Name)
```

<a id="sym-1925704"></a>

## llvm::IRBuilder::CreatePtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1286 · function

```
Value * llvm::IRBuilder::CreatePtrToInt(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::PtrToInt, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1286–1289

```
1288 Возвращает CreateCast(Instruction::PtrToInt, V, DestTy, Name)
```

<a id="sym-1925705"></a>

## llvm::IRBuilder::CreateIntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1290 · function

```
Value * llvm::IRBuilder::CreateIntToPtr(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::IntToPtr, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1290–1293

```
1292 Возвращает CreateCast(Instruction::IntToPtr, V, DestTy, Name)
```

<a id="sym-1925706"></a>

## llvm::IRBuilder::CreateBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1294 · function

```
Value * llvm::IRBuilder::CreateBitCast(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::BitCast, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1294–1297

```
1296 Возвращает CreateCast(Instruction::BitCast, V, DestTy, Name)
```

<a id="sym-1925707"></a>

## llvm::IRBuilder::CreateAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1298 · function

```
Value * llvm::IRBuilder::CreateAddrSpaceCast(Value * V,Type * DestTy,const Twine & Name="")
```

Возвращает результат CreateCast с аргументами Instruction::AddrSpaceCast, V, DestTy, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1298–1301

```
1300 Возвращает CreateCast(Instruction::AddrSpaceCast, V, DestTy, Name)
```

<a id="sym-1925708"></a>

## llvm::IRBuilder::CreateZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1302 · function

```
Value * llvm::IRBuilder::CreateZExtOrBitCast(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1302–1310

```
1304 Если (V->getType() == DestTy)
1305   Возвращает V
1306 Если (AllowFolding)
1307   Если (Constant *VC = dyn_cast<Constant>(V))
1308     Возвращает Insert(Folder.CreateZExtOrBitCast(VC, DestTy), Name)
1309 Возвращает Insert(CastInst::CreateZExtOrBitCast(V, DestTy), Name)
```

<a id="sym-1925709"></a>

## llvm::IRBuilder::CreateSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1311 · function

```
Value * llvm::IRBuilder::CreateSExtOrBitCast(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1311–1319

```
1313 Если (V->getType() == DestTy)
1314   Возвращает V
1315 Если (AllowFolding)
1316   Если (Constant *VC = dyn_cast<Constant>(V))
1317     Возвращает Insert(Folder.CreateSExtOrBitCast(VC, DestTy), Name)
1318 Возвращает Insert(CastInst::CreateSExtOrBitCast(V, DestTy), Name)
```

<a id="sym-1925710"></a>

## llvm::IRBuilder::CreateTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1320 · function

```
Value * llvm::IRBuilder::CreateTruncOrBitCast(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1320–1328

```
1322 Если (V->getType() == DestTy)
1323   Возвращает V
1324 Если (AllowFolding)
1325   Если (Constant *VC = dyn_cast<Constant>(V))
1326     Возвращает Insert(Folder.CreateTruncOrBitCast(VC, DestTy), Name)
1327 Возвращает Insert(CastInst::CreateTruncOrBitCast(V, DestTy), Name)
```

<a id="sym-1925711"></a>

## llvm::IRBuilder::CreateCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1329 · function

```
Value * llvm::IRBuilder::CreateCast(Instruction::CastOps Op,Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1329–1337

```
1331 Если (V->getType() == DestTy)
1332   Возвращает V
1333 Если (AllowFolding)
1334   Если (Constant *VC = dyn_cast<Constant>(V))
1335     Возвращает Insert(Folder.CreateCast(Op, VC, DestTy), Name)
1336 Возвращает Insert(CastInst::Create(Op, V, DestTy), Name)
```

<a id="sym-1925712"></a>

## llvm::IRBuilder::CreatePointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1338 · function

```
Value * llvm::IRBuilder::CreatePointerCast(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1338–1346

```
1340 Если (V->getType() == DestTy)
1341   Возвращает V
1342 Если (AllowFolding)
1343   Если (Constant *VC = dyn_cast<Constant>(V))
1344     Возвращает Insert(Folder.CreatePointerCast(VC, DestTy), Name)
1345 Возвращает Insert(CastInst::CreatePointerCast(V, DestTy), Name)
```

<a id="sym-1925713"></a>

## llvm::IRBuilder::CreatePointerBitCastOrAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1348 · function

```
Value * llvm::IRBuilder::CreatePointerBitCastOrAddrSpaceCast(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1348–1361

```
1350 Если (V->getType() == DestTy)
1351   Возвращает V
1353 Если (AllowFolding)
1354   Если (Constant *VC = dyn_cast<Constant>(V))
1355     Возвращает Insert(Folder.CreatePointerBitCastOrAddrSpaceCast(VC, DestTy), Name)
1359 Возвращает Insert(CastInst::CreatePointerBitCastOrAddrSpaceCast(V, DestTy), Name)
```

<a id="sym-1925714"></a>

## llvm::IRBuilder::CreateIntCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1363 · function

```
Value * llvm::IRBuilder::CreateIntCast(Value * V,Type * DestTy,bool isSigned,const Twine & Name="")
```

AST · строки 1363–1371

```
1365 Если (V->getType() == DestTy)
1366   Возвращает V
1367 Если (AllowFolding)
1368   Если (Constant *VC = dyn_cast<Constant>(V))
1369     Возвращает Insert(Folder.CreateIntCast(VC, DestTy, isSigned), Name)
1370 Возвращает Insert(CastInst::CreateIntegerCast(V, DestTy, isSigned), Name)
```

<a id="sym-1925715"></a>

## llvm::IRBuilder::CreateBitOrPointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1373 · function

```
Value * llvm::IRBuilder::CreateBitOrPointerCast(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1373–1383

```
1375 Если (V->getType() == DestTy)
1376   Возвращает V
1377 Если (V->getType()->isPointerTy() && DestTy->isIntegerTy())
1378   Возвращает CreatePtrToInt(V, DestTy, Name)
1379 Если (V->getType()->isIntegerTy() && DestTy->isPointerTy())
1380   Возвращает CreateIntToPtr(V, DestTy, Name)
1382 Возвращает CreateBitCast(V, DestTy, Name)
```

<a id="sym-1925716"></a>

## llvm::IRBuilder::CreateIntCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1388 · prototype

```
Value * llvm::IRBuilder::CreateIntCast(Value *,Type *,const char *)
```

Явное объявление · строки 1388–1388

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925717"></a>

## llvm::IRBuilder::CreateFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1390 · function

```
Value * llvm::IRBuilder::CreateFPCast(Value * V,Type * DestTy,const Twine & Name="")
```

AST · строки 1390–1397

```
1391 Если (V->getType() == DestTy)
1392   Возвращает V
1393 Если (AllowFolding)
1394   Если (Constant *VC = dyn_cast<Constant>(V))
1395     Возвращает Insert(Folder.CreateFPCast(VC, DestTy), Name)
1396 Возвращает Insert(CastInst::CreateFPCast(V, DestTy), Name)
```

<a id="sym-1925718"></a>

## llvm::IRBuilder::CreateICmpEQ

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1403 · function

```
Value * llvm::IRBuilder::CreateICmpEQ(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_EQ, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1405

```
1404 Возвращает CreateICmp(ICmpInst::ICMP_EQ, LHS, RHS, Name)
```

<a id="sym-1925719"></a>

## llvm::IRBuilder::CreateICmpNE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1406 · function

```
Value * llvm::IRBuilder::CreateICmpNE(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_NE, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1406–1408

```
1407 Возвращает CreateICmp(ICmpInst::ICMP_NE, LHS, RHS, Name)
```

<a id="sym-1925720"></a>

## llvm::IRBuilder::CreateICmpUGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1409 · function

```
Value * llvm::IRBuilder::CreateICmpUGT(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_UGT, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1409–1411

```
1410 Возвращает CreateICmp(ICmpInst::ICMP_UGT, LHS, RHS, Name)
```

<a id="sym-1925721"></a>

## llvm::IRBuilder::CreateICmpUGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1412 · function

```
Value * llvm::IRBuilder::CreateICmpUGE(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_UGE, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1412–1414

```
1413 Возвращает CreateICmp(ICmpInst::ICMP_UGE, LHS, RHS, Name)
```

<a id="sym-1925722"></a>

## llvm::IRBuilder::CreateICmpULT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1415 · function

```
Value * llvm::IRBuilder::CreateICmpULT(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_ULT, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1415–1417

```
1416 Возвращает CreateICmp(ICmpInst::ICMP_ULT, LHS, RHS, Name)
```

<a id="sym-1925723"></a>

## llvm::IRBuilder::CreateICmpULE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1418 · function

```
Value * llvm::IRBuilder::CreateICmpULE(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_ULE, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1418–1420

```
1419 Возвращает CreateICmp(ICmpInst::ICMP_ULE, LHS, RHS, Name)
```

<a id="sym-1925724"></a>

## llvm::IRBuilder::CreateICmpSGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1421 · function

```
Value * llvm::IRBuilder::CreateICmpSGT(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_SGT, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1423

```
1422 Возвращает CreateICmp(ICmpInst::ICMP_SGT, LHS, RHS, Name)
```

<a id="sym-1925725"></a>

## llvm::IRBuilder::CreateICmpSGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1424 · function

```
Value * llvm::IRBuilder::CreateICmpSGE(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_SGE, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1424–1426

```
1425 Возвращает CreateICmp(ICmpInst::ICMP_SGE, LHS, RHS, Name)
```

<a id="sym-1925726"></a>

## llvm::IRBuilder::CreateICmpSLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1427 · function

```
Value * llvm::IRBuilder::CreateICmpSLT(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_SLT, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1427–1429

```
1428 Возвращает CreateICmp(ICmpInst::ICMP_SLT, LHS, RHS, Name)
```

<a id="sym-1925727"></a>

## llvm::IRBuilder::CreateICmpSLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1430 · function

```
Value * llvm::IRBuilder::CreateICmpSLE(Value * LHS,Value * RHS,const Twine & Name="")
```

Возвращает результат CreateICmp с аргументами ICmpInst::ICMP_SLE, LHS, RHS, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1430–1432

```
1431 Возвращает CreateICmp(ICmpInst::ICMP_SLE, LHS, RHS, Name)
```

<a id="sym-1925728"></a>

## llvm::IRBuilder::CreateFCmpOEQ

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1434 · function

```
Value * llvm::IRBuilder::CreateFCmpOEQ(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_OEQ, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1434–1437

```
1436 Возвращает CreateFCmp(FCmpInst::FCMP_OEQ, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925729"></a>

## llvm::IRBuilder::CreateFCmpOGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1438 · function

```
Value * llvm::IRBuilder::CreateFCmpOGT(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_OGT, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1438–1441

```
1440 Возвращает CreateFCmp(FCmpInst::FCMP_OGT, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925730"></a>

## llvm::IRBuilder::CreateFCmpOGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1442 · function

```
Value * llvm::IRBuilder::CreateFCmpOGE(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_OGE, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1442–1445

```
1444 Возвращает CreateFCmp(FCmpInst::FCMP_OGE, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925731"></a>

## llvm::IRBuilder::CreateFCmpOLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1446 · function

```
Value * llvm::IRBuilder::CreateFCmpOLT(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_OLT, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1446–1449

```
1448 Возвращает CreateFCmp(FCmpInst::FCMP_OLT, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925732"></a>

## llvm::IRBuilder::CreateFCmpOLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1450 · function

```
Value * llvm::IRBuilder::CreateFCmpOLE(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_OLE, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1450–1453

```
1452 Возвращает CreateFCmp(FCmpInst::FCMP_OLE, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925733"></a>

## llvm::IRBuilder::CreateFCmpONE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1454 · function

```
Value * llvm::IRBuilder::CreateFCmpONE(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_ONE, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1454–1457

```
1456 Возвращает CreateFCmp(FCmpInst::FCMP_ONE, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925734"></a>

## llvm::IRBuilder::CreateFCmpORD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1458 · function

```
Value * llvm::IRBuilder::CreateFCmpORD(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_ORD, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1458–1461

```
1460 Возвращает CreateFCmp(FCmpInst::FCMP_ORD, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925735"></a>

## llvm::IRBuilder::CreateFCmpUNO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1462 · function

```
Value * llvm::IRBuilder::CreateFCmpUNO(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_UNO, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1462–1465

```
1464 Возвращает CreateFCmp(FCmpInst::FCMP_UNO, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925736"></a>

## llvm::IRBuilder::CreateFCmpUEQ

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1466 · function

```
Value * llvm::IRBuilder::CreateFCmpUEQ(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_UEQ, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1466–1469

```
1468 Возвращает CreateFCmp(FCmpInst::FCMP_UEQ, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925737"></a>

## llvm::IRBuilder::CreateFCmpUGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1470 · function

```
Value * llvm::IRBuilder::CreateFCmpUGT(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_UGT, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1470–1473

```
1472 Возвращает CreateFCmp(FCmpInst::FCMP_UGT, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925738"></a>

## llvm::IRBuilder::CreateFCmpUGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1474 · function

```
Value * llvm::IRBuilder::CreateFCmpUGE(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_UGE, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1474–1477

```
1476 Возвращает CreateFCmp(FCmpInst::FCMP_UGE, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925739"></a>

## llvm::IRBuilder::CreateFCmpULT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1478 · function

```
Value * llvm::IRBuilder::CreateFCmpULT(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_ULT, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1478–1481

```
1480 Возвращает CreateFCmp(FCmpInst::FCMP_ULT, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925740"></a>

## llvm::IRBuilder::CreateFCmpULE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1482 · function

```
Value * llvm::IRBuilder::CreateFCmpULE(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_ULE, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1482–1485

```
1484 Возвращает CreateFCmp(FCmpInst::FCMP_ULE, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925741"></a>

## llvm::IRBuilder::CreateFCmpUNE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1486 · function

```
Value * llvm::IRBuilder::CreateFCmpUNE(Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

Возвращает результат CreateFCmp с аргументами FCmpInst::FCMP_UNE, LHS, RHS, Name, FPMathTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1486–1489

```
1488 Возвращает CreateFCmp(FCmpInst::FCMP_UNE, LHS, RHS, Name, FPMathTag)
```

<a id="sym-1925742"></a>

## llvm::IRBuilder::CreateICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1491 · function

```
Value * llvm::IRBuilder::CreateICmp(CmpInst::Predicate P,Value * LHS,Value * RHS,const Twine & Name="")
```

AST · строки 1491–1498

```
1493 Если (AllowFolding)
1494   Если (Constant *LC = dyn_cast<Constant>(LHS))
1495     Если (Constant *RC = dyn_cast<Constant>(RHS))
1496       Возвращает Insert(Folder.CreateICmp(P, LC, RC), Name)
1497 Возвращает Insert(new ICmpInst(P, LHS, RHS), Name)
```

<a id="sym-1925743"></a>

## llvm::IRBuilder::CreateFCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1499 · function

```
Value * llvm::IRBuilder::CreateFCmp(CmpInst::Predicate P,Value * LHS,Value * RHS,const Twine & Name="",MDNode * FPMathTag=nullptr)
```

AST · строки 1499–1507

```
1501 Если (AllowFolding)
1502   Если (Constant *LC = dyn_cast<Constant>(LHS))
1503     Если (Constant *RC = dyn_cast<Constant>(RHS))
1504       Возвращает Insert(Folder.CreateFCmp(P, LC, RC), Name)
1505 Возвращает Insert(AddFPMathAttributes(new FCmpInst(P, LHS, RHS), FPMathTag, FMF), Name)
```

<a id="sym-1925744"></a>

## llvm::IRBuilder::CreatePHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1513 · function

```
PHINode * llvm::IRBuilder::CreatePHI(Type * Ty,unsigned NumReservedValues,const Twine & Name="")
```

AST · строки 1513–1516

```
1515 Возвращает Insert(PHINode::Create(Ty, NumReservedValues), Name)
```

<a id="sym-1925745"></a>

## llvm::IRBuilder::CreateCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1518 · function

```
CallInst * llvm::IRBuilder::CreateCall(Value * Callee,ArrayRef<Value * > Args=None,const Twine & Name="")
```

AST · строки 1518–1521

```
1520 Возвращает Insert(CallInst::Create(Callee, Args), Name)
```

<a id="sym-1925746"></a>

## llvm::IRBuilder::CreateCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1523 · function

```
CallInst * llvm::IRBuilder::CreateCall(llvm::FunctionType * FTy,Value * Callee,ArrayRef<Value * > Args,const Twine & Name="")
```

AST · строки 1523–1526

```
1525 Возвращает Insert(CallInst::Create(FTy, Callee, Args), Name)
```

<a id="sym-1925747"></a>

## llvm::IRBuilder::CreateCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1528 · function

```
CallInst * llvm::IRBuilder::CreateCall(Function * Callee,ArrayRef<Value * > Args,const Twine & Name="")
```

AST · строки 1528–1531

```
1530 Возвращает CreateCall(Callee->getFunctionType(), Callee, Args, Name)
```

<a id="sym-1925748"></a>

## llvm::IRBuilder::CreateSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1533 · function

```
Value * llvm::IRBuilder::CreateSelect(Value * C,Value * True,Value * False,const Twine & Name="")
```

AST · строки 1533–1541

```
1535 Если (AllowFolding)
1536   Если (Constant *CC = dyn_cast<Constant>(C))
1537     Если (Constant *TC = dyn_cast<Constant>(True))
1538       Если (Constant *FC = dyn_cast<Constant>(False))
1539         Возвращает Insert(Folder.CreateSelect(CC, TC, FC), Name)
1540 Возвращает Insert(SelectInst::Create(C, True, False), Name)
```

<a id="sym-1925749"></a>

## llvm::IRBuilder::CreateVAArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1543 · function

```
VAArgInst * llvm::IRBuilder::CreateVAArg(Value * List,Type * Ty,const Twine & Name="")
```

AST · строки 1543–1545

```
1544 Возвращает Insert(new VAArgInst(List, Ty), Name)
```

<a id="sym-1925750"></a>

## llvm::IRBuilder::CreateExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1547 · function

```
Value * llvm::IRBuilder::CreateExtractElement(Value * Vec,Value * Idx,const Twine & Name="")
```

AST · строки 1547–1554

```
1549 Если (AllowFolding)
1550   Если (Constant *VC = dyn_cast<Constant>(Vec))
1551     Если (Constant *IC = dyn_cast<Constant>(Idx))
1552       Возвращает Insert(Folder.CreateExtractElement(VC, IC), Name)
1553 Возвращает Insert(ExtractElementInst::Create(Vec, Idx), Name)
```

<a id="sym-1925751"></a>

## llvm::IRBuilder::CreateExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1556 · function

```
Value * llvm::IRBuilder::CreateExtractElement(Value * Vec,uint64_t Idx,const Twine & Name="")
```

AST · строки 1556–1559

```
1558 Возвращает CreateExtractElement(Vec, getInt64(Idx), Name)
```

<a id="sym-1925752"></a>

## llvm::IRBuilder::CreateInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1561 · function

```
Value * llvm::IRBuilder::CreateInsertElement(Value * Vec,Value * NewElt,Value * Idx,const Twine & Name="")
```

AST · строки 1561–1569

```
1563 Если (AllowFolding)
1564   Если (Constant *VC = dyn_cast<Constant>(Vec))
1565     Если (Constant *NC = dyn_cast<Constant>(NewElt))
1566       Если (Constant *IC = dyn_cast<Constant>(Idx))
1567         Возвращает Insert(Folder.CreateInsertElement(VC, NC, IC), Name)
1568 Возвращает Insert(InsertElementInst::Create(Vec, NewElt, Idx), Name)
```

<a id="sym-1925753"></a>

## llvm::IRBuilder::CreateInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1571 · function

```
Value * llvm::IRBuilder::CreateInsertElement(Value * Vec,Value * NewElt,uint64_t Idx,const Twine & Name="")
```

AST · строки 1571–1574

```
1573 Возвращает CreateInsertElement(Vec, NewElt, getInt64(Idx), Name)
```

<a id="sym-1925754"></a>

## llvm::IRBuilder::CreateShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1576 · function

```
Value * llvm::IRBuilder::CreateShuffleVector(Value * V1,Value * V2,Value * Mask,const Twine & Name="")
```

AST · строки 1576–1584

```
1578 Если (AllowFolding)
1579   Если (Constant *V1C = dyn_cast<Constant>(V1))
1580     Если (Constant *V2C = dyn_cast<Constant>(V2))
1581       Если (Constant *MC = dyn_cast<Constant>(Mask))
1582         Возвращает Insert(Folder.CreateShuffleVector(V1C, V2C, MC), Name)
1583 Возвращает Insert(new ShuffleVectorInst(V1, V2, Mask), Name)
```

<a id="sym-1925755"></a>

## llvm::IRBuilder::CreateShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1586 · function

```
Value * llvm::IRBuilder::CreateShuffleVector(Value * V1,Value * V2,ArrayRef<int> IntMask,const Twine & Name="")
```

AST · строки 1586–1594

```
1588 Объявляет — size_t MaskSize = IntMask.size();
1589 Объявляет — SmallVector<Constant*, 8> MaskVec(MaskSize);
1590 Цикл — for (size_t i = 0; i != MaskSize; ++i)
1591   Записывает в MaskVec[i] значение getInt32(IntMask[i])
1592 Объявляет — Value *Mask = ConstantVector::get(MaskVec);
1593 Возвращает CreateShuffleVector(V1, V2, Mask, Name)
```

<a id="sym-1925756"></a>

## llvm::IRBuilder::CreateExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1596 · function

```
Value * llvm::IRBuilder::CreateExtractValue(Value * Agg,ArrayRef<unsigned> Idxs,const Twine & Name="")
```

AST · строки 1596–1603

```
1599 Если (AllowFolding)
1600   Если (Constant *AggC = dyn_cast<Constant>(Agg))
1601     Возвращает Insert(Folder.CreateExtractValue(AggC, Idxs), Name)
1602 Возвращает Insert(ExtractValueInst::Create(Agg, Idxs), Name)
```

<a id="sym-1925757"></a>

## llvm::IRBuilder::CreateInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1605 · function

```
Value * llvm::IRBuilder::CreateInsertValue(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & Name="")
```

AST · строки 1605–1613

```
1608 Если (AllowFolding)
1609   Если (Constant *AggC = dyn_cast<Constant>(Agg))
1610     Если (Constant *ValC = dyn_cast<Constant>(Val))
1611       Возвращает Insert(Folder.CreateInsertValue(AggC, ValC, Idxs), Name)
1612 Возвращает Insert(InsertValueInst::Create(Agg, Val, Idxs), Name)
```

<a id="sym-1925758"></a>

## llvm::IRBuilder::CreateLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1615 · function

```
LandingPadInst * llvm::IRBuilder::CreateLandingPad(Type * Ty,unsigned NumClauses,const Twine & Name="")
```

AST · строки 1615–1618

```
1617 Возвращает Insert(LandingPadInst::Create(Ty, NumClauses), Name)
```

<a id="sym-1925759"></a>

## llvm::IRBuilder::CreateIsNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1625 · function

```
Value * llvm::IRBuilder::CreateIsNull(Value * Arg,const Twine & Name="")
```

AST · строки 1625–1628

```
1626 Возвращает CreateICmpEQ(Arg, Constant::getNullValue(Arg->getType()), Name)
```

<a id="sym-1925760"></a>

## llvm::IRBuilder::CreateIsNotNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1631 · function

```
Value * llvm::IRBuilder::CreateIsNotNull(Value * Arg,const Twine & Name="")
```

AST · строки 1631–1634

```
1632 Возвращает CreateICmpNE(Arg, Constant::getNullValue(Arg->getType()), Name)
```

<a id="sym-1925761"></a>

## llvm::IRBuilder::CreatePtrDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1642 · function

```
Value * llvm::IRBuilder::CreatePtrDiff(Value * LHS,Value * RHS,const Twine & Name="")
```

AST · строки 1642–1652

```
1643 Вызывает assert(LHS->getType() == RHS->getType() && "Pointer subtraction operand types must match!")
1645 Объявляет — PointerType *ArgType = cast<PointerType>(LHS->getType());
1646 Объявляет — Value *LHS_int = CreatePtrToInt(LHS, Type::getInt64Ty(Context));
1647 Объявляет — Value *RHS_int = CreatePtrToInt(RHS, Type::getInt64Ty(Context));
1648 Объявляет — Value *Difference = CreateSub(LHS_int, RHS_int);
1649 Возвращает CreateExactSDiv(Difference, ConstantExpr::getSizeOf(ArgType->getElementType()), Name)
```

<a id="sym-1925762"></a>

## llvm::IRBuilder::CreateVectorSplat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1656 · function

```
Value * llvm::IRBuilder::CreateVectorSplat(unsigned NumElts,Value * V,const Twine & Name="")
```

AST · строки 1656–1668

```
1657 Вызывает assert(NumElts > 0 && "Cannot splat to an empty vector!")
1660 Объявляет — Type *I32Ty = getInt32Ty();
1661 Объявляет — Value *Undef = UndefValue::get(VectorType::get(V->getType(), NumElts));
1662 Записывает в V значение CreateInsertElement(Undef, V, ConstantInt::get(I32Ty, 0), Name + ".splatinsert")
1666 Объявляет — Value *Zeros = ConstantAggregateZero::get(VectorType::get(I32Ty, NumElts));
1667 Возвращает CreateShuffleVector(V, Undef, Zeros, Name + ".splat")
```

<a id="sym-1925763"></a>

## llvm::IRBuilder::CreateExtractInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1671 · function

```
Value * llvm::IRBuilder::CreateExtractInteger(const DataLayout & DL,Value * From,IntegerType * ExtractedTy,uint64_t Offset,const Twine & Name)
```

AST · строки 1671–1692

```
1674 Объявляет — IntegerType *IntTy = cast<IntegerType>(From->getType());
1675 Вызывает assert(DL.getTypeStoreSize(ExtractedTy) + Offset <= DL.getTypeStoreSize(IntTy) && "Element extends past full value")
1678 Объявляет — uint64_t ShAmt = 8 * Offset;
1679 Объявляет — Value *V = From;
1680 Если (DL.isBigEndian())
1681   Записывает в ShAmt значение 8 * (DL.getTypeStoreSize(IntTy) - DL.getTypeStoreSize(ExtractedTy) - Offset)
1683 Если (ShAmt)
1684   Записывает в V значение CreateLShr(V, ShAmt, Name + ".shift")
1686 Вызывает assert(ExtractedTy->getBitWidth() <= IntTy->getBitWidth() && "Cannot extract to a larger integer!")
1688 Если (ExtractedTy != IntTy)
1689   Записывает в V значение CreateTrunc(V, ExtractedTy, Name + ".trunc")
1691 Возвращает V
```

<a id="sym-1925764"></a>

## llvm::IRBuilder::CreateAlignmentAssumption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRBuilder.h, строка 1700 · function

```
CallInst * llvm::IRBuilder::CreateAlignmentAssumption(const DataLayout & DL,Value * PtrValue,unsigned Alignment,Value * OffsetValue=nullptr)
```

AST · строки 1700–1730

```
1703 Вызывает assert(isa<PointerType>(PtrValue->getType()) && "trying to create an alignment assumption on a non-pointer?")
1706 Объявляет — PointerType *PtrTy = cast<PointerType>(PtrValue->getType());
1707 Объявляет — Type *IntPtrTy = getIntPtrTy(DL, PtrTy->getAddressSpace());
1708 Объявляет — Value *PtrIntValue = CreatePtrToInt(PtrValue, IntPtrTy, "ptrint");
1710 Объявляет — Value *Mask = ConstantInt::get(IntPtrTy, Alignment > 0 ? Alignment - 1 : 0);
1712 Если (OffsetValue)
1713   Объявляет — bool IsOffsetZero = false;
1714   Если (ConstantInt *CI = dyn_cast<ConstantInt>(OffsetValue))
1715     Записывает в IsOffsetZero значение CI->isZero()
1717   Если (!IsOffsetZero)
1718     Если (OffsetValue->getType() != IntPtrTy)
1719       Записывает в OffsetValue значение CreateIntCast(OffsetValue, IntPtrTy, /*isSigned*/ true, "offsetcast")
1721     Записывает в PtrIntValue значение CreateSub(PtrIntValue, OffsetValue, "offsetptr")
1725 Объявляет — Value *Zero = ConstantInt::get(IntPtrTy, 0);
1726 Объявляет — Value *MaskedPtr = CreateAnd(PtrIntValue, Mask, "maskedptr");
1727 Объявляет — Value *InvCond = CreateICmpEQ(MaskedPtr, Zero, "maskcond");
1729 Возвращает CreateAssumption(InvCond)
```

<a id="sym-1925765"></a>

## llvm::createPrintModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 36 · prototype

```
ModulePass * llvm::createPrintModulePass(raw_ostream & OS,const std::string & Banner="",bool ShouldPreserveUseListOrder=false)
```

Комментарий исходника

```
\brief Create and return a pass that writes the module to the specified
\c raw_ostream.
```

<a id="sym-1925766"></a>

## llvm::createPrintFunctionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 42 · prototype

```
FunctionPass * llvm::createPrintFunctionPass(raw_ostream & OS,const std::string & Banner="")
```

Комментарий исходника

```
\brief Create and return a pass that prints functions to the specified
\c raw_ostream as they are processed.
```

<a id="sym-1925767"></a>

## llvm::createPrintBasicBlockPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 47 · prototype

```
BasicBlockPass * llvm::createPrintBasicBlockPass(raw_ostream & OS,const std::string & Banner="")
```

Комментарий исходника

```
\brief Create and return a pass that writes the BB to the specified
\c raw_ostream.
```

<a id="sym-1925768"></a>

## llvm::PrintModulePass::PrintModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 60 · prototype

```
llvm::PrintModulePass::PrintModulePass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1925769"></a>

## llvm::PrintModulePass::PrintModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 61 · prototype

```
llvm::PrintModulePass::PrintModulePass(raw_ostream & OS,const std::string & Banner="",bool ShouldPreserveUseListOrder=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925770"></a>

## llvm::PrintModulePass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 64 · prototype

```
PreservedAnalyses llvm::PrintModulePass::run(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925771"></a>

## llvm::PrintModulePass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 66 · function

```
StringRef llvm::PrintModulePass::name()
```

AST · строки 66–66

```
66 Возвращает "PrintModulePass"
```

<a id="sym-1925772"></a>

## llvm::PrintFunctionPass::PrintFunctionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 78 · prototype

```
llvm::PrintFunctionPass::PrintFunctionPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1925773"></a>

## llvm::PrintFunctionPass::PrintFunctionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 79 · prototype

```
llvm::PrintFunctionPass::PrintFunctionPass(raw_ostream & OS,const std::string & Banner="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1925774"></a>

## llvm::PrintFunctionPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 81 · prototype

```
PreservedAnalyses llvm::PrintFunctionPass::run(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925775"></a>

## llvm::PrintFunctionPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IRPrintingPasses.h, строка 83 · function

```
StringRef llvm::PrintFunctionPass::name()
```

AST · строки 83–83

```
83 Возвращает "PrintFunctionPass"
```

<a id="sym-1925776"></a>

## llvm::InlineAsm::InlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 43 · prototype

```
llvm::InlineAsm::InlineAsm(const InlineAsm &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925777"></a>

## llvm::InlineAsm::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 44 · prototype

```
void llvm::InlineAsm::operator =(const InlineAsm &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1925778"></a>

## llvm::InlineAsm::InlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 51 · prototype

```
llvm::InlineAsm::InlineAsm(PointerType * Ty,const std::string & AsmString,const std::string & Constraints,bool hasSideEffects,bool isAlignStack,AsmDialect asmDialect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925779"></a>

## llvm::InlineAsm::destroyConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 58 · prototype

```
void llvm::InlineAsm::destroyConstant()
```

Комментарий исходника

```
When the ConstantUniqueMap merges two types and makes two InlineAsms
identical, it destroys one of them with this method.
```

<a id="sym-1925780"></a>

## llvm::InlineAsm::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 63 · prototype

```
InlineAsm * llvm::InlineAsm::get(FunctionType * Ty,StringRef AsmString,StringRef Constraints,bool hasSideEffects,bool isAlignStack=false,AsmDialect asmDialect=AD_ATT)
```

Комментарий исходника

```
InlineAsm::get - Return the specified uniqued inline asm string.
```

<a id="sym-1925781"></a>

## llvm::InlineAsm::hasSideEffects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 68 · function

```
bool llvm::InlineAsm::hasSideEffects() const
```

AST · строки 68–68

```
68 Возвращает HasSideEffects
```

<a id="sym-1925782"></a>

## llvm::InlineAsm::isAlignStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 69 · function

```
bool llvm::InlineAsm::isAlignStack() const
```

AST · строки 69–69

```
69 Возвращает IsAlignStack
```

<a id="sym-1925783"></a>

## llvm::InlineAsm::getDialect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 70 · function

```
AsmDialect llvm::InlineAsm::getDialect() const
```

AST · строки 70–70

```
70 Возвращает Dialect
```

<a id="sym-1925784"></a>

## llvm::InlineAsm::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 74 · function

```
PointerType * llvm::InlineAsm::getType() const
```

AST · строки 74–76

```
75 Возвращает reinterpret_cast<PointerType*>(Value::getType())
```

<a id="sym-1925785"></a>

## llvm::InlineAsm::getFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 80 · prototype

```
FunctionType * llvm::InlineAsm::getFunctionType() const
```

Комментарий исходника

```
getFunctionType - InlineAsm's are always pointers to functions.
```

<a id="sym-1925786"></a>

## llvm::InlineAsm::getAsmString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 82 · function

```
const std::string & llvm::InlineAsm::getAsmString() const
```

Границы Ctags · строки 82–82

```
82 Возвращает AsmString
```

<a id="sym-1925787"></a>

## llvm::InlineAsm::getConstraintString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 83 · function

```
const std::string & llvm::InlineAsm::getConstraintString() const
```

Границы Ctags · строки 83–83

```
83 Возвращает Constraints
```

<a id="sym-1925788"></a>

## llvm::InlineAsm::Verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 89 · prototype

```
bool llvm::InlineAsm::Verify(FunctionType * Ty,StringRef Constraints)
```

Комментарий исходника

```
Verify - This static method can be used by the parser to check to see if
the specified constraint string is legal for the type.  This returns true
if legal, false if not.
```

<a id="sym-1925789"></a>

## llvm::InlineAsm::SubConstraintInfo::SubConstraintInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 110 · function

```
llvm::InlineAsm::SubConstraintInfo::SubConstraintInfo()
```

AST · строки 110–110

```
110 Инициализирует — : MatchingInput(-1)
110 Пустое тело функции.
```

<a id="sym-1925790"></a>

## llvm::InlineAsm::ConstraintInfo::hasMatchingInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 134 · function

```
bool llvm::InlineAsm::ConstraintInfo::hasMatchingInput() const
```

Результат определяет оператор != для левого операнда MatchingInput и правого операнда -1.

AST · строки 134–134

```
134 Возвращает MatchingInput != -1
```

<a id="sym-1925791"></a>

## llvm::InlineAsm::ConstraintInfo::ConstraintInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 161 · prototype

```
llvm::InlineAsm::ConstraintInfo::ConstraintInfo()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1925792"></a>

## llvm::InlineAsm::ConstraintInfo::Parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 166 · prototype

```
bool llvm::InlineAsm::ConstraintInfo::Parse(StringRef Str,ConstraintInfoVector & ConstraintsSoFar)
```

Комментарий исходника

```
Parse - Analyze the specified string (e.g. "=*&{eax}") and fill in the
fields in this structure.  If the constraint string is not understood,
return true, otherwise return false.
```

<a id="sym-1925793"></a>

## llvm::InlineAsm::ConstraintInfo::selectAlternative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 170 · prototype

```
void llvm::InlineAsm::ConstraintInfo::selectAlternative(unsigned index)
```

Комментарий исходника

```
selectAlternative - Point this constraint to the alternative constraint
indicated by the index.
```

<a id="sym-1925794"></a>

## llvm::InlineAsm::ParseConstraints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 176 · prototype

```
ConstraintInfoVector llvm::InlineAsm::ParseConstraints(StringRef ConstraintString)
```

Комментарий исходника

```
ParseConstraints - Split up the constraint string into the specific
constraints and their prefixes.  If this returns an empty vector, and if
the constraint string itself isn't empty, there was an error parsing.
```

<a id="sym-1925795"></a>

## llvm::InlineAsm::ParseConstraints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 180 · function

```
ConstraintInfoVector llvm::InlineAsm::ParseConstraints() const
```

Возвращает результат ParseConstraints с аргументами Constraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает ParseConstraints(Constraints)
```

<a id="sym-1925796"></a>

## llvm::InlineAsm::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 185 · function

```
bool llvm::InlineAsm::classof(const Value * V)
```

AST · строки 185–187

```
186 Возвращает V->getValueID() == Value::InlineAsmVal
```

<a id="sym-1925797"></a>

## llvm::InlineAsm::getFlagWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 268 · function

```
unsigned llvm::InlineAsm::getFlagWord(unsigned Kind,unsigned NumOps)
```

AST · строки 268–272

```
269 Вызывает assert(((NumOps << 3) & ~0xffff) == 0 && "Too many inline asm operands!")
270 Вызывает assert(Kind >= Kind_RegUse && Kind <= Kind_Mem && "Invalid Kind")
271 Возвращает Kind | (NumOps << 3)
```

<a id="sym-1925798"></a>

## llvm::InlineAsm::getFlagWordForMatchingOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 277 · function

```
unsigned llvm::InlineAsm::getFlagWordForMatchingOp(unsigned InputFlag,unsigned MatchedOperandNo)
```

AST · строки 277–282

```
279 Вызывает assert(MatchedOperandNo <= 0x7fff && "Too big matched operand")
280 Вызывает assert((InputFlag & ~0xffff) == 0 && "High bits already contain data")
281 Возвращает InputFlag | Flag_MatchingOperand | (MatchedOperandNo << 16)
```

<a id="sym-1925799"></a>

## llvm::InlineAsm::getFlagWordForRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 289 · function

```
unsigned llvm::InlineAsm::getFlagWordForRegClass(unsigned InputFlag,unsigned RC)
```

AST · строки 289–295

```
291 Операция — ++RC
292 Вызывает assert(RC <= 0x7fff && "Too large register class ID")
293 Вызывает assert((InputFlag & ~0xffff) == 0 && "High bits already contain data")
294 Возвращает InputFlag | (RC << 16)
```

<a id="sym-1925800"></a>

## llvm::InlineAsm::getFlagWordForMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 299 · function

```
unsigned llvm::InlineAsm::getFlagWordForMem(unsigned InputFlag,unsigned Constraint)
```

AST · строки 299–304

```
300 Вызывает assert(Constraint <= 0x7fff && "Too large a memory constraint ID")
301 Вызывает assert(Constraint <= Constraints_Max && "Unknown constraint ID")
302 Вызывает assert((InputFlag & ~0xffff) == 0 && "High bits already contain data")
303 Возвращает InputFlag | (Constraint << Constraints_ShiftAmount)
```

<a id="sym-1925801"></a>

## llvm::InlineAsm::convertMemFlagWordToMatchingFlagWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 306 · function

```
unsigned llvm::InlineAsm::convertMemFlagWordToMatchingFlagWord(unsigned InputFlag)
```

AST · строки 306–309

```
307 Вызывает assert(isMemKind(InputFlag))
308 Возвращает InputFlag & ~(0x7fff << Constraints_ShiftAmount)
```

<a id="sym-1925802"></a>

## llvm::InlineAsm::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 311 · function

```
unsigned llvm::InlineAsm::getKind(unsigned Flags)
```

AST · строки 311–313

```
312 Возвращает Flags & 7
```

<a id="sym-1925803"></a>

## llvm::InlineAsm::isRegDefKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 315 · function

```
bool llvm::InlineAsm::isRegDefKind(unsigned Flag)
```

AST · строки 315–315

```
315 Возвращает getKind(Flag) == Kind_RegDef
```

<a id="sym-1925804"></a>

## llvm::InlineAsm::isImmKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 316 · function

```
bool llvm::InlineAsm::isImmKind(unsigned Flag)
```

AST · строки 316–316

```
316 Возвращает getKind(Flag) == Kind_Imm
```

<a id="sym-1925805"></a>

## llvm::InlineAsm::isMemKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 317 · function

```
bool llvm::InlineAsm::isMemKind(unsigned Flag)
```

AST · строки 317–317

```
317 Возвращает getKind(Flag) == Kind_Mem
```

<a id="sym-1925806"></a>

## llvm::InlineAsm::isRegDefEarlyClobberKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 318 · function

```
bool llvm::InlineAsm::isRegDefEarlyClobberKind(unsigned Flag)
```

AST · строки 318–320

```
319 Возвращает getKind(Flag) == Kind_RegDefEarlyClobber
```

<a id="sym-1925807"></a>

## llvm::InlineAsm::isClobberKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 321 · function

```
bool llvm::InlineAsm::isClobberKind(unsigned Flag)
```

AST · строки 321–323

```
322 Возвращает getKind(Flag) == Kind_Clobber
```

<a id="sym-1925808"></a>

## llvm::InlineAsm::getMemoryConstraintID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 325 · function

```
unsigned llvm::InlineAsm::getMemoryConstraintID(unsigned Flag)
```

AST · строки 325–328

```
326 Вызывает assert(isMemKind(Flag))
327 Возвращает (Flag >> Constraints_ShiftAmount) & 0x7fff
```

<a id="sym-1925809"></a>

## llvm::InlineAsm::getNumOperandRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 332 · function

```
unsigned llvm::InlineAsm::getNumOperandRegisters(unsigned Flag)
```

AST · строки 332–334

```
333 Возвращает (Flag & 0xffff) >> 3
```

<a id="sym-1925810"></a>

## llvm::InlineAsm::isUseOperandTiedToDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 338 · function

```
bool llvm::InlineAsm::isUseOperandTiedToDef(unsigned Flag,unsigned & Idx)
```

AST · строки 338–343

```
339 Если ((Flag & Flag_MatchingOperand) == 0)
340   Возвращает false
341 Записывает в Idx значение (Flag & ~Flag_MatchingOperand) >> 16
342 Возвращает true
```

<a id="sym-1925811"></a>

## llvm::InlineAsm::hasRegClassConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InlineAsm.h, строка 347 · function

```
bool llvm::InlineAsm::hasRegClassConstraint(unsigned Flag,unsigned & RC)
```

AST · строки 347–357

```
348 Если (Flag & Flag_MatchingOperand)
349   Возвращает false
350 Объявляет — unsigned High = Flag >> 16;
353 Если (!High)
354   Возвращает false
355 Записывает в RC значение High - 1
356 Возвращает true
```

<a id="sym-1925812"></a>

## llvm::InstIterator::InstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 46 · function

```
llvm::InstIterator::InstIterator()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1925813"></a>

## llvm::InstIterator::InstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 50 · function

```
llvm::InstIterator::InstIterator(const InstIterator<A,B,C,D> & II)
```

AST · строки 50–51

```
51 Инициализирует — : BBs(II.BBs), BB(II.BB), BI(II.BI)
51 Пустое тело функции.
```

<a id="sym-1925814"></a>

## llvm::InstIterator::InstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 54 · function

```
llvm::InstIterator::InstIterator(InstIterator<A,B,C,D> & II)
```

AST · строки 54–55

```
55 Инициализирует — : BBs(II.BBs), BB(II.BB), BI(II.BI)
55 Пустое тело функции.
```

<a id="sym-1925815"></a>

## llvm::InstIterator::InstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 57 · function

```
llvm::InstIterator::InstIterator(M & m)
```

AST · строки 57–63

```
58 Инициализирует — : BBs(&m.getBasicBlockList()), BB(BBs->begin())
59 Если (BB != BBs->end())
60   Записывает в BI значение BB->begin()
61   Вызывает advanceToNextBB()
```

<a id="sym-1925816"></a>

## llvm::InstIterator::InstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 65 · function

```
llvm::InstIterator::InstIterator(M & m,bool)
```

AST · строки 65–67

```
66 Инициализирует — : BBs(&m.getBasicBlockList()), BB(BBs->end())
66 Пустое тело функции.
```

<a id="sym-1925817"></a>

## llvm::InstIterator::getBasicBlockIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 70 · function

```
BBIty & llvm::InstIterator::getBasicBlockIterator()
```

Границы Ctags · строки 70–70

```
70 Возвращает BB
```

<a id="sym-1925818"></a>

## llvm::InstIterator::getInstructionIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 71 · function

```
BIty & llvm::InstIterator::getInstructionIterator()
```

Границы Ctags · строки 71–71

```
71 Возвращает BI
```

<a id="sym-1925819"></a>

## llvm::InstIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 73 · function

```
reference llvm::InstIterator::operator *() const
```

AST · строки 73–73

```
73 Возвращает *BI
```

<a id="sym-1925820"></a>

## llvm::InstIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 74 · function

```
pointer llvm::InstIterator::operator ->() const
```

AST с фрагментами · строки 74–74

```
74 Возвращает &operator*()
```

<a id="sym-1925821"></a>

## llvm::InstIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 76 · function

```
bool llvm::InstIterator::operator ==(const InstIterator & y) const
```

AST · строки 76–78

```
77 Возвращает BB == y.BB && (BB == BBs->end() || BI == y.BI)
```

<a id="sym-1925822"></a>

## llvm::InstIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 79 · function

```
bool llvm::InstIterator::operator !=(const InstIterator & y) const
```

AST · строки 79–81

```
80 Возвращает !operator==(y)
```

<a id="sym-1925823"></a>

## llvm::InstIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 83 · function

```
InstIterator & llvm::InstIterator::operator ++()
```

Границы Ctags · строки 83–87

```
84 Операция — ++BI
85 Вызывает advanceToNextBB()
86 Возвращает *this
```

<a id="sym-1925824"></a>

## llvm::InstIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 88 · function

```
InstIterator llvm::InstIterator::operator ++(int)
```

AST · строки 88–90

```
89 Объявляет — InstIterator tmp = *this;
89 Операция — ++*this
89 Возвращает tmp
```

<a id="sym-1925825"></a>

## llvm::InstIterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 92 · function

```
InstIterator & llvm::InstIterator::operator --()
```

Границы Ctags · строки 92–99

```
93 Цикл с условием — while (BB == BBs->end() || BI == BB->begin())
94   Операция — --BB
95   Записывает в BI значение BB->end()
97 Операция — --BI
98 Возвращает *this
```

<a id="sym-1925826"></a>

## llvm::InstIterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 100 · function

```
InstIterator llvm::InstIterator::operator --(int)
```

AST · строки 100–102

```
101 Объявляет — InstIterator tmp = *this;
101 Операция — --*this
101 Возвращает tmp
```

<a id="sym-1925827"></a>

## llvm::InstIterator::atEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 104 · function

```
bool llvm::InstIterator::atEnd() const
```

AST · строки 104–104

```
104 Возвращает BB == BBs->end()
```

<a id="sym-1925828"></a>

## llvm::InstIterator::advanceToNextBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 107 · function

```
void llvm::InstIterator::advanceToNextBB()
```

AST · строки 107–115

```
110 Цикл с условием — while (BI == BB->end())
111   Операция — ++BB
112   Если (BB == BBs->end())
112     Выходит из ближайшего цикла или switch — break;
113   Записывает в BI значение BB->begin()
```

<a id="sym-1925829"></a>

## llvm::inst_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 127 · function

```
inst_iterator llvm::inst_begin(Function * F)
```

Возвращает результат inst_iterator с аргументами *F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает inst_iterator(*F)
```

<a id="sym-1925830"></a>

## llvm::inst_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 128 · function

```
inst_iterator llvm::inst_end(Function * F)
```

Возвращает результат inst_iterator с аргументами *F, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает inst_iterator(*F, true)
```

<a id="sym-1925831"></a>

## llvm::inst_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 129 · function

```
iterator_range<inst_iterator> llvm::inst_range(Function * F)
```

AST · строки 129–131

```
130 Возвращает iterator_range<inst_iterator>(inst_begin(F), inst_end(F))
```

<a id="sym-1925832"></a>

## llvm::inst_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 132 · function

```
const_inst_iterator llvm::inst_begin(const Function * F)
```

Возвращает результат const_inst_iterator с аргументами *F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает const_inst_iterator(*F)
```

<a id="sym-1925833"></a>

## llvm::inst_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 135 · function

```
const_inst_iterator llvm::inst_end(const Function * F)
```

Возвращает результат const_inst_iterator с аргументами *F, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает const_inst_iterator(*F, true)
```

<a id="sym-1925834"></a>

## llvm::inst_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 138 · function

```
iterator_range<const_inst_iterator> llvm::inst_range(const Function * F)
```

AST · строки 138–140

```
139 Возвращает iterator_range<const_inst_iterator>(inst_begin(F), inst_end(F))
```

<a id="sym-1925835"></a>

## llvm::inst_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 141 · function

```
inst_iterator llvm::inst_begin(Function & F)
```

Возвращает результат inst_iterator с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает inst_iterator(F)
```

<a id="sym-1925836"></a>

## llvm::inst_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 142 · function

```
inst_iterator llvm::inst_end(Function & F)
```

Возвращает результат inst_iterator с аргументами F, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает inst_iterator(F, true)
```

<a id="sym-1925837"></a>

## llvm::inst_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 143 · function

```
iterator_range<inst_iterator> llvm::inst_range(Function & F)
```

AST · строки 143–145

```
144 Возвращает iterator_range<inst_iterator>(inst_begin(F), inst_end(F))
```

<a id="sym-1925838"></a>

## llvm::inst_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 146 · function

```
const_inst_iterator llvm::inst_begin(const Function & F)
```

Возвращает результат const_inst_iterator с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–148

```
147 Возвращает const_inst_iterator(F)
```

<a id="sym-1925839"></a>

## llvm::inst_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 149 · function

```
const_inst_iterator llvm::inst_end(const Function & F)
```

Возвращает результат const_inst_iterator с аргументами F, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает const_inst_iterator(F, true)
```

<a id="sym-1925840"></a>

## llvm::inst_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstIterator.h, строка 152 · function

```
iterator_range<const_inst_iterator> llvm::inst_range(const Function & F)
```

AST · строки 152–154

```
153 Возвращает iterator_range<const_inst_iterator>(inst_begin(F), inst_end(F))
```

<a id="sym-1925841"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 90 · function

```
void llvm::InstVisitor::visit(Iterator Start,Iterator End)
```

AST · строки 90–93

```
91 Цикл с условием — while (Start != End)
92   Вызывает static_cast<SubClass*>(this)->visit(*Start++)
```

<a id="sym-1925842"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 97 · function

```
void llvm::InstVisitor::visit(Module & M)
```

AST · строки 97–100

```
98 Вызывает static_cast<SubClass*>(this)->visitModule(M)
99 Вызывает visit(M.begin(), M.end())
```

<a id="sym-1925843"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 101 · function

```
void llvm::InstVisitor::visit(Function & F)
```

AST · строки 101–104

```
102 Вызывает static_cast<SubClass*>(this)->visitFunction(F)
103 Вызывает visit(F.begin(), F.end())
```

<a id="sym-1925844"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 105 · function

```
void llvm::InstVisitor::visit(BasicBlock & BB)
```

AST · строки 105–108

```
106 Вызывает static_cast<SubClass*>(this)->visitBasicBlock(BB)
107 Вызывает visit(BB.begin(), BB.end())
```

<a id="sym-1925845"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 111 · function

```
void llvm::InstVisitor::visit(Module * M)
```

Передаёт управление visit с аргументами *M. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает visit(*M)
```

<a id="sym-1925846"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 112 · function

```
void llvm::InstVisitor::visit(Function * F)
```

Передаёт управление visit с аргументами *F. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает visit(*F)
```

<a id="sym-1925847"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 113 · function

```
void llvm::InstVisitor::visit(BasicBlock * BB)
```

Передаёт управление visit с аргументами *BB. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает visit(*BB)
```

<a id="sym-1925848"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 114 · function

```
RetTy llvm::InstVisitor::visit(Instruction * I)
```

Возвращает результат visit с аргументами *I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает visit(*I)
```

<a id="sym-1925849"></a>

## llvm::InstVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 118 · function

```
RetTy llvm::InstVisitor::visit(Instruction & I)
```

AST · строки 118–128

```
119 Выбор ветви — switch (I.getOpcode())
120   Ветка default
120     Вызывает llvm_unreachable("Unknown instruction type encountered!")
122   Операция — #define HANDLE_INST(NUM, OPCODE, CLASS) \ case Instruction::OPCODE: return \ static_cast<SubClass*>(this)-> \ visit##OPCODE(static_cast<CLASS&>(I));
126   Операция — #include "llvm/IR/Instruction.def"
```

<a id="sym-1925850"></a>

## llvm::InstVisitor::visitModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 141 · function

```
void llvm::InstVisitor::visitModule(Module & M)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1925851"></a>

## llvm::InstVisitor::visitFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 142 · function

```
void llvm::InstVisitor::visitFunction(Function & F)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1925852"></a>

## llvm::InstVisitor::visitBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 143 · function

```
void llvm::InstVisitor::visitBasicBlock(BasicBlock & BB)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1925853"></a>

## llvm::InstVisitor::visitReturnInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 166 · function

```
RetTy llvm::InstVisitor::visitReturnInst(ReturnInst & I)
```

Передаёт управление DELEGATE с аргументами TerminatorInst. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает DELEGATE(TerminatorInst)
```

<a id="sym-1925854"></a>

## llvm::InstVisitor::visitBranchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 167 · function

```
RetTy llvm::InstVisitor::visitBranchInst(BranchInst & I)
```

Передаёт управление DELEGATE с аргументами TerminatorInst. Сам вызов записан как отдельная инструкция.

AST · строки 167–167

```
167 Вызывает DELEGATE(TerminatorInst)
```

<a id="sym-1925855"></a>

## llvm::InstVisitor::visitSwitchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 168 · function

```
RetTy llvm::InstVisitor::visitSwitchInst(SwitchInst & I)
```

Передаёт управление DELEGATE с аргументами TerminatorInst. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает DELEGATE(TerminatorInst)
```

<a id="sym-1925856"></a>

## llvm::InstVisitor::visitIndirectBrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 169 · function

```
RetTy llvm::InstVisitor::visitIndirectBrInst(IndirectBrInst & I)
```

Передаёт управление DELEGATE с аргументами TerminatorInst. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает DELEGATE(TerminatorInst)
```

<a id="sym-1925857"></a>

## llvm::InstVisitor::visitResumeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 170 · function

```
RetTy llvm::InstVisitor::visitResumeInst(ResumeInst & I)
```

Передаёт управление DELEGATE с аргументами TerminatorInst. Сам вызов записан как отдельная инструкция.

AST · строки 170–170

```
170 Вызывает DELEGATE(TerminatorInst)
```

<a id="sym-1925858"></a>

## llvm::InstVisitor::visitUnreachableInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 171 · function

```
RetTy llvm::InstVisitor::visitUnreachableInst(UnreachableInst & I)
```

Передаёт управление DELEGATE с аргументами TerminatorInst. Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает DELEGATE(TerminatorInst)
```

<a id="sym-1925859"></a>

## llvm::InstVisitor::visitICmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 172 · function

```
RetTy llvm::InstVisitor::visitICmpInst(ICmpInst & I)
```

Передаёт управление DELEGATE с аргументами CmpInst. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает DELEGATE(CmpInst)
```

<a id="sym-1925860"></a>

## llvm::InstVisitor::visitFCmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 173 · function

```
RetTy llvm::InstVisitor::visitFCmpInst(FCmpInst & I)
```

Передаёт управление DELEGATE с аргументами CmpInst. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает DELEGATE(CmpInst)
```

<a id="sym-1925861"></a>

## llvm::InstVisitor::visitAllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 174 · function

```
RetTy llvm::InstVisitor::visitAllocaInst(AllocaInst & I)
```

Передаёт управление DELEGATE с аргументами UnaryInstruction. Сам вызов записан как отдельная инструкция.

AST · строки 174–174

```
174 Вызывает DELEGATE(UnaryInstruction)
```

<a id="sym-1925862"></a>

## llvm::InstVisitor::visitLoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 175 · function

```
RetTy llvm::InstVisitor::visitLoadInst(LoadInst & I)
```

Передаёт управление DELEGATE с аргументами UnaryInstruction. Сам вызов записан как отдельная инструкция.

AST · строки 175–175

```
175 Вызывает DELEGATE(UnaryInstruction)
```

<a id="sym-1925863"></a>

## llvm::InstVisitor::visitStoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 176 · function

```
RetTy llvm::InstVisitor::visitStoreInst(StoreInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 176–176

```
176 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925864"></a>

## llvm::InstVisitor::visitAtomicCmpXchgInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 177 · function

```
RetTy llvm::InstVisitor::visitAtomicCmpXchgInst(AtomicCmpXchgInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925865"></a>

## llvm::InstVisitor::visitAtomicRMWInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 178 · function

```
RetTy llvm::InstVisitor::visitAtomicRMWInst(AtomicRMWInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 178–178

```
178 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925866"></a>

## llvm::InstVisitor::visitFenceInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 179 · function

```
RetTy llvm::InstVisitor::visitFenceInst(FenceInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925867"></a>

## llvm::InstVisitor::visitGetElementPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 180 · function

```
RetTy llvm::InstVisitor::visitGetElementPtrInst(GetElementPtrInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 180–180

```
180 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925868"></a>

## llvm::InstVisitor::visitPHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 181 · function

```
RetTy llvm::InstVisitor::visitPHINode(PHINode & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 181–181

```
181 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925869"></a>

## llvm::InstVisitor::visitTruncInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 182 · function

```
RetTy llvm::InstVisitor::visitTruncInst(TruncInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 182–182

```
182 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925870"></a>

## llvm::InstVisitor::visitZExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 183 · function

```
RetTy llvm::InstVisitor::visitZExtInst(ZExtInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 183–183

```
183 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925871"></a>

## llvm::InstVisitor::visitSExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 184 · function

```
RetTy llvm::InstVisitor::visitSExtInst(SExtInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 184–184

```
184 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925872"></a>

## llvm::InstVisitor::visitFPTruncInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 185 · function

```
RetTy llvm::InstVisitor::visitFPTruncInst(FPTruncInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925873"></a>

## llvm::InstVisitor::visitFPExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 186 · function

```
RetTy llvm::InstVisitor::visitFPExtInst(FPExtInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 186–186

```
186 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925874"></a>

## llvm::InstVisitor::visitFPToUIInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 187 · function

```
RetTy llvm::InstVisitor::visitFPToUIInst(FPToUIInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 187–187

```
187 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925875"></a>

## llvm::InstVisitor::visitFPToSIInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 188 · function

```
RetTy llvm::InstVisitor::visitFPToSIInst(FPToSIInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 188–188

```
188 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925876"></a>

## llvm::InstVisitor::visitUIToFPInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 189 · function

```
RetTy llvm::InstVisitor::visitUIToFPInst(UIToFPInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 189–189

```
189 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925877"></a>

## llvm::InstVisitor::visitSIToFPInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 190 · function

```
RetTy llvm::InstVisitor::visitSIToFPInst(SIToFPInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 190–190

```
190 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925878"></a>

## llvm::InstVisitor::visitPtrToIntInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 191 · function

```
RetTy llvm::InstVisitor::visitPtrToIntInst(PtrToIntInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925879"></a>

## llvm::InstVisitor::visitIntToPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 192 · function

```
RetTy llvm::InstVisitor::visitIntToPtrInst(IntToPtrInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925880"></a>

## llvm::InstVisitor::visitBitCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 193 · function

```
RetTy llvm::InstVisitor::visitBitCastInst(BitCastInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925881"></a>

## llvm::InstVisitor::visitAddrSpaceCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 194 · function

```
RetTy llvm::InstVisitor::visitAddrSpaceCastInst(AddrSpaceCastInst & I)
```

Передаёт управление DELEGATE с аргументами CastInst. Сам вызов записан как отдельная инструкция.

AST · строки 194–194

```
194 Вызывает DELEGATE(CastInst)
```

<a id="sym-1925882"></a>

## llvm::InstVisitor::visitSelectInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 195 · function

```
RetTy llvm::InstVisitor::visitSelectInst(SelectInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 195–195

```
195 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925883"></a>

## llvm::InstVisitor::visitVAArgInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 196 · function

```
RetTy llvm::InstVisitor::visitVAArgInst(VAArgInst & I)
```

Передаёт управление DELEGATE с аргументами UnaryInstruction. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает DELEGATE(UnaryInstruction)
```

<a id="sym-1925884"></a>

## llvm::InstVisitor::visitExtractElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 197 · function

```
RetTy llvm::InstVisitor::visitExtractElementInst(ExtractElementInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925885"></a>

## llvm::InstVisitor::visitInsertElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 198 · function

```
RetTy llvm::InstVisitor::visitInsertElementInst(InsertElementInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925886"></a>

## llvm::InstVisitor::visitShuffleVectorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 199 · function

```
RetTy llvm::InstVisitor::visitShuffleVectorInst(ShuffleVectorInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925887"></a>

## llvm::InstVisitor::visitExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 200 · function

```
RetTy llvm::InstVisitor::visitExtractValueInst(ExtractValueInst & I)
```

Передаёт управление DELEGATE с аргументами UnaryInstruction. Сам вызов записан как отдельная инструкция.

AST · строки 200–200

```
200 Вызывает DELEGATE(UnaryInstruction)
```

<a id="sym-1925888"></a>

## llvm::InstVisitor::visitInsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 201 · function

```
RetTy llvm::InstVisitor::visitInsertValueInst(InsertValueInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925889"></a>

## llvm::InstVisitor::visitLandingPadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 202 · function

```
RetTy llvm::InstVisitor::visitLandingPadInst(LandingPadInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925890"></a>

## llvm::InstVisitor::visitDbgDeclareInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 205 · function

```
RetTy llvm::InstVisitor::visitDbgDeclareInst(DbgDeclareInst & I)
```

Передаёт управление DELEGATE с аргументами DbgInfoIntrinsic. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает DELEGATE(DbgInfoIntrinsic)
```

<a id="sym-1925891"></a>

## llvm::InstVisitor::visitDbgValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 206 · function

```
RetTy llvm::InstVisitor::visitDbgValueInst(DbgValueInst & I)
```

Передаёт управление DELEGATE с аргументами DbgInfoIntrinsic. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает DELEGATE(DbgInfoIntrinsic)
```

<a id="sym-1925892"></a>

## llvm::InstVisitor::visitDbgInfoIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 207 · function

```
RetTy llvm::InstVisitor::visitDbgInfoIntrinsic(DbgInfoIntrinsic & I)
```

Передаёт управление DELEGATE с аргументами IntrinsicInst. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает DELEGATE(IntrinsicInst)
```

<a id="sym-1925893"></a>

## llvm::InstVisitor::visitMemSetInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 208 · function

```
RetTy llvm::InstVisitor::visitMemSetInst(MemSetInst & I)
```

Передаёт управление DELEGATE с аргументами MemIntrinsic. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает DELEGATE(MemIntrinsic)
```

<a id="sym-1925894"></a>

## llvm::InstVisitor::visitMemCpyInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 209 · function

```
RetTy llvm::InstVisitor::visitMemCpyInst(MemCpyInst & I)
```

Передаёт управление DELEGATE с аргументами MemTransferInst. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает DELEGATE(MemTransferInst)
```

<a id="sym-1925895"></a>

## llvm::InstVisitor::visitMemMoveInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 210 · function

```
RetTy llvm::InstVisitor::visitMemMoveInst(MemMoveInst & I)
```

Передаёт управление DELEGATE с аргументами MemTransferInst. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает DELEGATE(MemTransferInst)
```

<a id="sym-1925896"></a>

## llvm::InstVisitor::visitMemTransferInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 211 · function

```
RetTy llvm::InstVisitor::visitMemTransferInst(MemTransferInst & I)
```

Передаёт управление DELEGATE с аргументами MemIntrinsic. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает DELEGATE(MemIntrinsic)
```

<a id="sym-1925897"></a>

## llvm::InstVisitor::visitMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 212 · function

```
RetTy llvm::InstVisitor::visitMemIntrinsic(MemIntrinsic & I)
```

Передаёт управление DELEGATE с аргументами IntrinsicInst. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает DELEGATE(IntrinsicInst)
```

<a id="sym-1925898"></a>

## llvm::InstVisitor::visitVAStartInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 213 · function

```
RetTy llvm::InstVisitor::visitVAStartInst(VAStartInst & I)
```

Передаёт управление DELEGATE с аргументами IntrinsicInst. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает DELEGATE(IntrinsicInst)
```

<a id="sym-1925899"></a>

## llvm::InstVisitor::visitVAEndInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 214 · function

```
RetTy llvm::InstVisitor::visitVAEndInst(VAEndInst & I)
```

Передаёт управление DELEGATE с аргументами IntrinsicInst. Сам вызов записан как отдельная инструкция.

AST · строки 214–214

```
214 Вызывает DELEGATE(IntrinsicInst)
```

<a id="sym-1925900"></a>

## llvm::InstVisitor::visitVACopyInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 215 · function

```
RetTy llvm::InstVisitor::visitVACopyInst(VACopyInst & I)
```

Передаёт управление DELEGATE с аргументами IntrinsicInst. Сам вызов записан как отдельная инструкция.

AST · строки 215–215

```
215 Вызывает DELEGATE(IntrinsicInst)
```

<a id="sym-1925901"></a>

## llvm::InstVisitor::visitIntrinsicInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 216 · function

```
RetTy llvm::InstVisitor::visitIntrinsicInst(IntrinsicInst & I)
```

Передаёт управление DELEGATE с аргументами CallInst. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает DELEGATE(CallInst)
```

<a id="sym-1925902"></a>

## llvm::InstVisitor::visitCallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 220 · function

```
RetTy llvm::InstVisitor::visitCallInst(CallInst & I)
```

AST · строки 220–222

```
221 Возвращает static_cast<SubClass*>(this)->visitCallSite(&I)
```

<a id="sym-1925903"></a>

## llvm::InstVisitor::visitInvokeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 223 · function

```
RetTy llvm::InstVisitor::visitInvokeInst(InvokeInst & I)
```

AST · строки 223–225

```
224 Возвращает static_cast<SubClass*>(this)->visitCallSite(&I)
```

<a id="sym-1925904"></a>

## llvm::InstVisitor::visitCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 231 · function

```
RetTy llvm::InstVisitor::visitCastInst(CastInst & I)
```

Передаёт управление DELEGATE с аргументами UnaryInstruction. Сам вызов записан как отдельная инструкция.

AST · строки 231–231

```
231 Вызывает DELEGATE(UnaryInstruction)
```

<a id="sym-1925905"></a>

## llvm::InstVisitor::visitBinaryOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 232 · function

```
RetTy llvm::InstVisitor::visitBinaryOperator(BinaryOperator & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 232–232

```
232 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925906"></a>

## llvm::InstVisitor::visitCmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 233 · function

```
RetTy llvm::InstVisitor::visitCmpInst(CmpInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925907"></a>

## llvm::InstVisitor::visitTerminatorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 234 · function

```
RetTy llvm::InstVisitor::visitTerminatorInst(TerminatorInst & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925908"></a>

## llvm::InstVisitor::visitUnaryInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 235 · function

```
RetTy llvm::InstVisitor::visitUnaryInstruction(UnaryInstruction & I)
```

Передаёт управление DELEGATE с аргументами Instruction. Сам вызов записан как отдельная инструкция.

AST · строки 235–235

```
235 Вызывает DELEGATE(Instruction)
```

<a id="sym-1925909"></a>

## llvm::InstVisitor::visitCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 240 · function

```
RetTy llvm::InstVisitor::visitCallSite(CallSite CS)
```

AST · строки 240–248

```
241 Вызывает assert(CS)
242 Объявляет — Instruction &I = *CS.getInstruction();
243 Если (CS.isCall())
244   Вызывает DELEGATE(Instruction)
246 Вызывает assert(CS.isInvoke())
247 Вызывает DELEGATE(TerminatorInst)
```

<a id="sym-1925910"></a>

## llvm::InstVisitor::visitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 256 · function

```
void llvm::InstVisitor::visitInstruction(Instruction & I)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1925911"></a>

## llvm::InstVisitor::delegateCallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 260 · function

```
RetTy llvm::InstVisitor::delegateCallInst(CallInst & I)
```

AST · строки 260–276

```
261 Если (const Function *F = I.getCalledFunction())
262   Выбор ветви — switch (F->getIntrinsicID())
263     Ветка default
263       Вызывает DELEGATE(IntrinsicInst)
264     Ветка Intrinsic::dbg_declare
264       Вызывает DELEGATE(DbgDeclareInst)
265     Ветка Intrinsic::dbg_value
265       Вызывает DELEGATE(DbgValueInst)
266     Ветка Intrinsic::memcpy
266       Вызывает DELEGATE(MemCpyInst)
267     Ветка Intrinsic::memmove
267       Вызывает DELEGATE(MemMoveInst)
268     Ветка Intrinsic::memset
268       Вызывает DELEGATE(MemSetInst)
269     Ветка Intrinsic::vastart
269       Вызывает DELEGATE(VAStartInst)
270     Ветка Intrinsic::vaend
270       Вызывает DELEGATE(VAEndInst)
271     Ветка Intrinsic::vacopy
271       Вызывает DELEGATE(VACopyInst)
272     Ветка Intrinsic::not_intrinsic
272       Выходит из ближайшего цикла или switch — break;
275 Вызывает DELEGATE(CallInst)
```

<a id="sym-1925912"></a>

## llvm::InstVisitor::delegateCallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstVisitor.h, строка 280 · function

```
RetTy llvm::InstVisitor::delegateCallInst(Instruction & I)
```

Передаёт управление llvm_unreachable с аргументами "delegateCallInst called for non-CallInst". Сам вызов записан как отдельная инструкция.

AST · строки 280–282

```
281 Вызывает llvm_unreachable("delegateCallInst called for non-CallInst")
```

<a id="sym-1925913"></a>

## llvm::TerminatorInst::TerminatorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 37 · function

```
llvm::TerminatorInst::TerminatorInst(Type * Ty,Instruction::TermOps iType,Use * Ops,unsigned NumOps,Instruction * InsertBefore=nullptr)
```

AST · строки 37–40

```
40 Инициализирует — : Instruction(Ty, iType, Ops, NumOps, InsertBefore)
40 Пустое тело функции.
```

<a id="sym-1925914"></a>

## llvm::TerminatorInst::TerminatorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 42 · function

```
llvm::TerminatorInst::TerminatorInst(Type * Ty,Instruction::TermOps iType,Use * Ops,unsigned NumOps,BasicBlock * InsertAtEnd)
```

AST · строки 42–44

```
44 Инициализирует — : Instruction(Ty, iType, Ops, NumOps, InsertAtEnd)
44 Пустое тело функции.
```

<a id="sym-1925915"></a>

## llvm::TerminatorInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 51 · prototype

```
BasicBlock * llvm::TerminatorInst::getSuccessorV(unsigned idx) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925916"></a>

## llvm::TerminatorInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 52 · prototype

```
unsigned llvm::TerminatorInst::getNumSuccessorsV() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925917"></a>

## llvm::TerminatorInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 53 · prototype

```
void llvm::TerminatorInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1925918"></a>

## llvm::TerminatorInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 57 · function

```
unsigned llvm::TerminatorInst::getNumSuccessors() const
```

Возвращает результат getNumSuccessorsV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает getNumSuccessorsV()
```

<a id="sym-1925919"></a>

## llvm::TerminatorInst::getSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 62 · function

```
BasicBlock * llvm::TerminatorInst::getSuccessor(unsigned idx) const
```

Возвращает результат getSuccessorV с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает getSuccessorV(idx)
```

<a id="sym-1925920"></a>

## llvm::TerminatorInst::setSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 67 · function

```
void llvm::TerminatorInst::setSuccessor(unsigned idx,BasicBlock * B)
```

Передаёт управление setSuccessorV с аргументами idx, B. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает setSuccessorV(idx, B)
```

<a id="sym-1925921"></a>

## llvm::TerminatorInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 72 · function

```
bool llvm::TerminatorInst::classof(const Instruction * I)
```

Возвращает результат I->isTerminator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает I->isTerminator()
```

<a id="sym-1925922"></a>

## llvm::TerminatorInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 75 · function

```
bool llvm::TerminatorInst::classof(const Value * V)
```

AST · строки 75–77

```
76 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1925923"></a>

## llvm::UnaryInstruction::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 86 · prototype

```
void * llvm::UnaryInstruction::operator new(size_t,unsigned)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925924"></a>

## llvm::UnaryInstruction::UnaryInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 89 · function

```
llvm::UnaryInstruction::UnaryInstruction(Type * Ty,unsigned iType,Value * V,Instruction * IB=nullptr)
```

AST · строки 89–93

```
91 Инициализирует — : Instruction(Ty, iType, &Op<0>(), 1, IB)
92 Записывает в Op<0>() значение V
```

<a id="sym-1925925"></a>

## llvm::UnaryInstruction::UnaryInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 94 · function

```
llvm::UnaryInstruction::UnaryInstruction(Type * Ty,unsigned iType,Value * V,BasicBlock * IAE)
```

AST · строки 94–97

```
95 Инициализирует — : Instruction(Ty, iType, &Op<0>(), 1, IAE)
96 Записывает в Op<0>() значение V
```

<a id="sym-1925926"></a>

## llvm::UnaryInstruction::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 100 · function

```
void * llvm::UnaryInstruction::operator new(size_t s)
```

AST · строки 100–102

```
101 Возвращает User::operator new(s, 1)
```

<a id="sym-1925927"></a>

## llvm::UnaryInstruction::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 108 · prototype

```
llvm::UnaryInstruction::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1925928"></a>

## llvm::UnaryInstruction::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 111 · function

```
bool llvm::UnaryInstruction::classof(const Instruction * I)
```

AST · строки 111–117

```
112 Возвращает I->getOpcode() == Instruction::Alloca || I->getOpcode() == Instruction::Load || I->getOpcode() == Instruction::VAArg || I->getOpcode() == Instruction::ExtractValue || (I->getOpcode() >= CastOpsBegin && I->getOpcode() < CastOpsEnd)
```

<a id="sym-1925929"></a>

## llvm::UnaryInstruction::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 118 · function

```
bool llvm::UnaryInstruction::classof(const Value * V)
```

AST · строки 118–120

```
119 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1925930"></a>

## llvm::BinaryOperator::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 135 · prototype

```
void * llvm::BinaryOperator::operator new(size_t,unsigned)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1925931"></a>

## llvm::BinaryOperator::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 137 · prototype

```
void llvm::BinaryOperator::init(BinaryOps iType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925932"></a>

## llvm::BinaryOperator::BinaryOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 138 · prototype

```
llvm::BinaryOperator::BinaryOperator(BinaryOps iType,Value * S1,Value * S2,Type * Ty,const Twine & Name,Instruction * InsertBefore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925933"></a>

## llvm::BinaryOperator::BinaryOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 140 · prototype

```
llvm::BinaryOperator::BinaryOperator(BinaryOps iType,Value * S1,Value * S2,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925934"></a>

## llvm::BinaryOperator::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 145 · prototype

```
BinaryOperator * llvm::BinaryOperator::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1925935"></a>

## llvm::BinaryOperator::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 149 · function

```
void * llvm::BinaryOperator::operator new(size_t s)
```

AST · строки 149–151

```
150 Возвращает User::operator new(s, 2)
```

<a id="sym-1925936"></a>

## llvm::BinaryOperator::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 154 · prototype

```
llvm::BinaryOperator::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1925937"></a>

## llvm::BinaryOperator::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 161 · prototype

```
BinaryOperator * llvm::BinaryOperator::Create(BinaryOps Op,Value * S1,Value * S2,const Twine & Name=Twine (),Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
Construct a binary instruction, given the opcode and the two
operands.  Optionally (if InstBefore is specified) insert the instruction
into a BasicBlock right before the specified instruction.  The specified
Instruction is allowed to be a dereferenced end iterator.
```

<a id="sym-1925938"></a>

## llvm::BinaryOperator::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 169 · prototype

```
BinaryOperator * llvm::BinaryOperator::Create(BinaryOps Op,Value * S1,Value * S2,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
Construct a binary instruction, given the opcode and the two
operands.  Also automatically insert this instruction to the end of the
BasicBlock specified.
```

<a id="sym-1925939"></a>

## llvm::BinaryOperator::CreateNSW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 194 · function

```
BinaryOperator * llvm::BinaryOperator::CreateNSW(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name="")
```

AST · строки 194–199

```
196 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name);
197 Вызывает BO->setHasNoSignedWrap(true)
198 Возвращает BO
```

<a id="sym-1925940"></a>

## llvm::BinaryOperator::CreateNSW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 200 · function

```
BinaryOperator * llvm::BinaryOperator::CreateNSW(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name,BasicBlock * BB)
```

AST · строки 200–205

```
202 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name, BB);
203 Вызывает BO->setHasNoSignedWrap(true)
204 Возвращает BO
```

<a id="sym-1925941"></a>

## llvm::BinaryOperator::CreateNSW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 206 · function

```
BinaryOperator * llvm::BinaryOperator::CreateNSW(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name,Instruction * I)
```

AST · строки 206–211

```
208 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name, I);
209 Вызывает BO->setHasNoSignedWrap(true)
210 Возвращает BO
```

<a id="sym-1925942"></a>

## llvm::BinaryOperator::CreateNUW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 213 · function

```
BinaryOperator * llvm::BinaryOperator::CreateNUW(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name="")
```

AST · строки 213–218

```
215 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name);
216 Вызывает BO->setHasNoUnsignedWrap(true)
217 Возвращает BO
```

<a id="sym-1925943"></a>

## llvm::BinaryOperator::CreateNUW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 219 · function

```
BinaryOperator * llvm::BinaryOperator::CreateNUW(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name,BasicBlock * BB)
```

AST · строки 219–224

```
221 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name, BB);
222 Вызывает BO->setHasNoUnsignedWrap(true)
223 Возвращает BO
```

<a id="sym-1925944"></a>

## llvm::BinaryOperator::CreateNUW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 225 · function

```
BinaryOperator * llvm::BinaryOperator::CreateNUW(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name,Instruction * I)
```

AST · строки 225–230

```
227 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name, I);
228 Вызывает BO->setHasNoUnsignedWrap(true)
229 Возвращает BO
```

<a id="sym-1925945"></a>

## llvm::BinaryOperator::CreateExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 232 · function

```
BinaryOperator * llvm::BinaryOperator::CreateExact(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name="")
```

AST · строки 232–237

```
234 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name);
235 Вызывает BO->setIsExact(true)
236 Возвращает BO
```

<a id="sym-1925946"></a>

## llvm::BinaryOperator::CreateExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 238 · function

```
BinaryOperator * llvm::BinaryOperator::CreateExact(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name,BasicBlock * BB)
```

AST · строки 238–243

```
240 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name, BB);
241 Вызывает BO->setIsExact(true)
242 Возвращает BO
```

<a id="sym-1925947"></a>

## llvm::BinaryOperator::CreateExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 244 · function

```
BinaryOperator * llvm::BinaryOperator::CreateExact(BinaryOps Opc,Value * V1,Value * V2,const Twine & Name,Instruction * I)
```

AST · строки 244–249

```
246 Объявляет — BinaryOperator *BO = Create(Opc, V1, V2, Name, I);
247 Вызывает BO->setIsExact(true)
248 Возвращает BO
```

<a id="sym-1925948"></a>

## llvm::BinaryOperator::DEFINE_HELPERS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 265 · prototype

```
llvm::BinaryOperator::DEFINE_HELPERS(Add,NSW)
```

[Одноимённые определения макроса](macros.md#macro-412)

<a id="sym-1925949"></a>

## llvm::BinaryOperator::CreateNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 288 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateNeg(Value * Op,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925950"></a>

## llvm::BinaryOperator::CreateNSWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 290 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateNSWNeg(Value * Op,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925951"></a>

## llvm::BinaryOperator::CreateNSWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 292 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateNSWNeg(Value * Op,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925952"></a>

## llvm::BinaryOperator::CreateNUWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 294 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateNUWNeg(Value * Op,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925953"></a>

## llvm::BinaryOperator::CreateNUWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 296 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateNUWNeg(Value * Op,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925954"></a>

## llvm::BinaryOperator::CreateFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 298 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateFNeg(Value * Op,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925955"></a>

## llvm::BinaryOperator::CreateFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 300 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateFNeg(Value * Op,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925956"></a>

## llvm::BinaryOperator::CreateNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 302 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateNot(Value * Op,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925957"></a>

## llvm::BinaryOperator::CreateNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 304 · prototype

```
BinaryOperator * llvm::BinaryOperator::CreateNot(Value * Op,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925958"></a>

## llvm::BinaryOperator::isNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 309 · prototype

```
bool llvm::BinaryOperator::isNeg(const Value * V)
```

Комментарий исходника

```
Check if the given Value is a NEG, FNeg, or NOT instruction.
```

<a id="sym-1925959"></a>

## llvm::BinaryOperator::isFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 310 · prototype

```
bool llvm::BinaryOperator::isFNeg(const Value * V,bool IgnoreZeroSign=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925960"></a>

## llvm::BinaryOperator::isNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 311 · prototype

```
bool llvm::BinaryOperator::isNot(const Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925961"></a>

## llvm::BinaryOperator::getNegArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 316 · prototype

```
const Value * llvm::BinaryOperator::getNegArgument(const Value * BinOp)
```

Комментарий исходника

```
Helper functions to extract the unary argument of a NEG, FNEG or NOT
operation implemented via Sub, FSub, or Xor.
```

<a id="sym-1925962"></a>

## llvm::BinaryOperator::getNegArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 317 · prototype

```
Value * llvm::BinaryOperator::getNegArgument(Value * BinOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925963"></a>

## llvm::BinaryOperator::getFNegArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 318 · prototype

```
const Value * llvm::BinaryOperator::getFNegArgument(const Value * BinOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925964"></a>

## llvm::BinaryOperator::getFNegArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 319 · prototype

```
Value * llvm::BinaryOperator::getFNegArgument(Value * BinOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925965"></a>

## llvm::BinaryOperator::getNotArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 320 · prototype

```
const Value * llvm::BinaryOperator::getNotArgument(const Value * BinOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925966"></a>

## llvm::BinaryOperator::getNotArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 321 · prototype

```
Value * llvm::BinaryOperator::getNotArgument(Value * BinOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1925967"></a>

## llvm::BinaryOperator::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 323 · function

```
BinaryOps llvm::BinaryOperator::getOpcode() const
```

AST · строки 323–325

```
324 Возвращает static_cast<BinaryOps>(Instruction::getOpcode())
```

<a id="sym-1925968"></a>

## llvm::BinaryOperator::swapOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 332 · prototype

```
bool llvm::BinaryOperator::swapOperands()
```

Комментарий исходника

```
Exchange the two operands to this instruction.
This instruction is safe to use on any binary instruction and
does not modify the semantics of the instruction.  If the instruction
cannot be reversed (ie, it's a Div), then return true.
```

<a id="sym-1925969"></a>

## llvm::BinaryOperator::setHasNoUnsignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 336 · prototype

```
void llvm::BinaryOperator::setHasNoUnsignedWrap(bool b=true)
```

Комментарий исходника

```
Set or clear the nsw flag on this instruction, which must be an operator
which supports this flag. See LangRef.html for the meaning of this flag.
```

<a id="sym-1925970"></a>

## llvm::BinaryOperator::setHasNoSignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 340 · prototype

```
void llvm::BinaryOperator::setHasNoSignedWrap(bool b=true)
```

Комментарий исходника

```
Set or clear the nsw flag on this instruction, which must be an operator
which supports this flag. See LangRef.html for the meaning of this flag.
```

<a id="sym-1925971"></a>

## llvm::BinaryOperator::setIsExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 344 · prototype

```
void llvm::BinaryOperator::setIsExact(bool b=true)
```

Комментарий исходника

```
Set or clear the exact flag on this instruction, which must be an operator
which supports this flag. See LangRef.html for the meaning of this flag.
```

<a id="sym-1925972"></a>

## llvm::BinaryOperator::hasNoUnsignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 347 · prototype

```
bool llvm::BinaryOperator::hasNoUnsignedWrap() const
```

Комментарий исходника

```
Determine whether the no unsigned wrap flag is set.
```

<a id="sym-1925973"></a>

## llvm::BinaryOperator::hasNoSignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 350 · prototype

```
bool llvm::BinaryOperator::hasNoSignedWrap() const
```

Комментарий исходника

```
Determine whether the no signed wrap flag is set.
```

<a id="sym-1925974"></a>

## llvm::BinaryOperator::isExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 353 · prototype

```
bool llvm::BinaryOperator::isExact() const
```

Комментарий исходника

```
Determine whether the exact flag is set.
```

<a id="sym-1925975"></a>

## llvm::BinaryOperator::copyIRFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 357 · prototype

```
void llvm::BinaryOperator::copyIRFlags(const Value * V)
```

Комментарий исходника

```
Convenience method to copy supported wrapping, exact, and fast-math flags
from V to this instruction.
```

<a id="sym-1925976"></a>

## llvm::BinaryOperator::andIRFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 361 · prototype

```
void llvm::BinaryOperator::andIRFlags(const Value * V)
```

Комментарий исходника

```
Logical 'and' of any supported wrapping, exact, and fast-math flags of
V and this instruction.
```

<a id="sym-1925977"></a>

## llvm::BinaryOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 364 · function

```
bool llvm::BinaryOperator::classof(const Instruction * I)
```

Возвращает результат I->isBinaryOp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–366

```
365 Возвращает I->isBinaryOp()
```

<a id="sym-1925978"></a>

## llvm::BinaryOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 367 · function

```
bool llvm::BinaryOperator::classof(const Value * V)
```

AST · строки 367–369

```
368 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1925979"></a>

## llvm::CastInst::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 390 · prototype

```
void llvm::CastInst::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1925980"></a>

## llvm::CastInst::CastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 393 · function

```
llvm::CastInst::CastInst(Type * Ty,unsigned iType,Value * S,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 393–397

```
395 Инициализирует — : UnaryInstruction(Ty, iType, S, InsertBefore)
396 Вызывает setName(NameStr)
```

<a id="sym-1925981"></a>

## llvm::CastInst::CastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 399 · function

```
llvm::CastInst::CastInst(Type * Ty,unsigned iType,Value * S,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 399–403

```
401 Инициализирует — : UnaryInstruction(Ty, iType, S, InsertAtEnd)
402 Вызывает setName(NameStr)
```

<a id="sym-1925982"></a>

## llvm::CastInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 411 · prototype

```
CastInst * llvm::CastInst::Create(Instruction::CastOps,Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
Provides a way to construct any of the CastInst subclasses using an
opcode instead of the subclass's constructor. The opcode must be in the
CastOps category (Instruction::isCast(opcode) returns true). This
constructor has insert-before-instruction semantics to automatically
insert the new CastInst before InsertBefore (if it is non-null).
@brief Construct any of the CastInst subclasses
```

<a id="sym-1925983"></a>

## llvm::CastInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 424 · prototype

```
CastInst * llvm::CastInst::Create(Instruction::CastOps,Value * S,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
Provides a way to construct any of the CastInst subclasses using an
opcode instead of the subclass's constructor. The opcode must be in the
CastOps category. This constructor has insert-at-end-of-block semantics
to automatically insert the new CastInst at the end of InsertAtEnd (if
its non-null).
@brief Construct any of the CastInst subclasses
```

<a id="sym-1925984"></a>

## llvm::CastInst::CreateZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 433 · prototype

```
CastInst * llvm::CastInst::CreateZExtOrBitCast(Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
@brief Create a ZExt or BitCast cast instruction
```

<a id="sym-1925985"></a>

## llvm::CastInst::CreateZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 441 · prototype

```
CastInst * llvm::CastInst::CreateZExtOrBitCast(Value * S,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
@brief Create a ZExt or BitCast cast instruction
```

<a id="sym-1925986"></a>

## llvm::CastInst::CreateSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 449 · prototype

```
CastInst * llvm::CastInst::CreateSExtOrBitCast(Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
@brief Create a SExt or BitCast cast instruction
```

<a id="sym-1925987"></a>

## llvm::CastInst::CreateSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 457 · prototype

```
CastInst * llvm::CastInst::CreateSExtOrBitCast(Value * S,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
@brief Create a SExt or BitCast cast instruction
```

<a id="sym-1925988"></a>

## llvm::CastInst::CreatePointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 465 · prototype

```
CastInst * llvm::CastInst::CreatePointerCast(Value * S,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
@brief Create a BitCast AddrSpaceCast, or a PtrToInt cast instruction.
```

<a id="sym-1925989"></a>

## llvm::CastInst::CreatePointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 473 · prototype

```
CastInst * llvm::CastInst::CreatePointerCast(Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
@brief Create a BitCast, AddrSpaceCast or a PtrToInt cast instruction.
```

<a id="sym-1925990"></a>

## llvm::CastInst::CreatePointerBitCastOrAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 481 · prototype

```
CastInst * llvm::CastInst::CreatePointerBitCastOrAddrSpaceCast(Value * S,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
@brief Create a BitCast or an AddrSpaceCast cast instruction.
```

<a id="sym-1925991"></a>

## llvm::CastInst::CreatePointerBitCastOrAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 489 · prototype

```
CastInst * llvm::CastInst::CreatePointerBitCastOrAddrSpaceCast(Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=0)
```

Комментарий исходника

```
@brief Create a BitCast or an AddrSpaceCast cast instruction.
```

<a id="sym-1925992"></a>

## llvm::CastInst::CreateBitOrPointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 502 · prototype

```
CastInst * llvm::CastInst::CreateBitOrPointerCast(Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=0)
```

Комментарий исходника

```
@brief Create a BitCast, a PtrToInt, or an IntToPTr cast instruction.

If the value is a pointer type and the destination an integer type,
creates a PtrToInt cast. If the value is an integer type and the
destination a pointer type, creates an IntToPtr cast. Otherwise, creates
a bitcast.
```

<a id="sym-1925993"></a>

## llvm::CastInst::CreateIntegerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 510 · prototype

```
CastInst * llvm::CastInst::CreateIntegerCast(Value * S,Type * Ty,bool isSigned,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
@brief Create a ZExt, BitCast, or Trunc for int -> int casts.
```

<a id="sym-1925994"></a>

## llvm::CastInst::CreateIntegerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 519 · prototype

```
CastInst * llvm::CastInst::CreateIntegerCast(Value * S,Type * Ty,bool isSigned,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
@brief Create a ZExt, BitCast, or Trunc for int -> int casts.
```

<a id="sym-1925995"></a>

## llvm::CastInst::CreateFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 528 · prototype

```
CastInst * llvm::CastInst::CreateFPCast(Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
@brief Create an FPExt, BitCast, or FPTrunc for fp -> fp casts
```

<a id="sym-1925996"></a>

## llvm::CastInst::CreateFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 536 · prototype

```
CastInst * llvm::CastInst::CreateFPCast(Value * S,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
@brief Create an FPExt, BitCast, or FPTrunc for fp -> fp casts
```

<a id="sym-1925997"></a>

## llvm::CastInst::CreateTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 544 · prototype

```
CastInst * llvm::CastInst::CreateTruncOrBitCast(Value * S,Type * Ty,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
@brief Create a Trunc or BitCast cast instruction
```

<a id="sym-1925998"></a>

## llvm::CastInst::CreateTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 552 · prototype

```
CastInst * llvm::CastInst::CreateTruncOrBitCast(Value * S,Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
@brief Create a Trunc or BitCast cast instruction
```

<a id="sym-1925999"></a>

## llvm::CastInst::isCastable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 560 · prototype

```
bool llvm::CastInst::isCastable(Type * SrcTy,Type * DestTy)
```

Комментарий исходника

```
@brief Check whether it is valid to call getCastOpcode for these types.
```

<a id="sym-1926000"></a>

## llvm::CastInst::isBitCastable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 566 · prototype

```
bool llvm::CastInst::isBitCastable(Type * SrcTy,Type * DestTy)
```

Комментарий исходника

```
@brief Check whether a bitcast between these types is valid
```

