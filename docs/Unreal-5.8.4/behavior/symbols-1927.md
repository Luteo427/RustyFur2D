# Записи 1926001–1927000

[По модулям](README.md) · [Предыдущий том](symbols-1926.md) · [Следующий том](symbols-1928.md)

<a id="sym-1926001"></a>

## llvm::CastInst::isBitOrNoopPointerCastable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 576 · prototype

```
bool llvm::CastInst::isBitOrNoopPointerCastable(Type * SrcTy,Type * DestTy,const DataLayout & DL)
```

Комментарий исходника

```
@brief Check whether a bitcast, inttoptr, or ptrtoint cast between these
types is valid and a no-op.

This ensures that any pointer<->integer cast has enough bits in the
integer and any other cast is a bitcast.
```

<a id="sym-1926002"></a>

## llvm::CastInst::getCastOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 584 · prototype

```
Instruction::CastOps llvm::CastInst::getCastOpcode(const Value * Val,bool SrcIsSigned,Type * Ty,bool DstIsSigned)
```

Комментарий исходника

```
Returns the opcode necessary to cast Val into Ty using usual casting
rules.
@brief Infer the opcode for cast operand and type
```

<a id="sym-1926003"></a>

## llvm::CastInst::isIntegerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 596 · prototype

```
bool llvm::CastInst::isIntegerCast() const
```

Комментарий исходника

```
There are several places where we need to know if a cast instruction
only deals with integer source and destination types. To simplify that
logic, this method is provided.
@returns true iff the cast has only integral typed operand and dest type.
@brief Determine if this is an integer-only cast.
```

<a id="sym-1926004"></a>

## llvm::CastInst::isLosslessCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 603 · prototype

```
bool llvm::CastInst::isLosslessCast() const
```

Комментарий исходника

```
A lossless cast is one that does not alter the basic value. It implies
a no-op cast but is more stringent, preventing things like int->float,
long->double, or int->ptr.
@returns true iff the cast is lossless.
@brief Determine if this is a lossless cast.
```

<a id="sym-1926005"></a>

## llvm::CastInst::isNoopCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 614 · prototype

```
bool llvm::CastInst::isNoopCast(Instruction::CastOps Opcode,Type * SrcTy,Type * DstTy,Type * IntPtrTy)
```

Комментарий исходника

```
A no-op cast is one that can be effected without changing any bits.
It implies that the source and destination types are the same size. The
IntPtrTy argument is used to make accurate determinations for casts
involving Integer and Pointer types. They are no-op casts if the integer
is the same size as the pointer. However, pointer size varies with
platform. Generally, the result of DataLayout::getIntPtrType() should be
passed in. If that's not available, use Type::Int64Ty, which will make
the isNoopCast call conservative.
@brief Determine if the described cast is a no-op cast.
```

<a id="sym-1926006"></a>

## llvm::CastInst::isNoopCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 622 · prototype

```
bool llvm::CastInst::isNoopCast(Type * IntPtrTy) const
```

Комментарий исходника

```
@brief Determine if this cast is a no-op cast.
```

<a id="sym-1926007"></a>

## llvm::CastInst::isNoopCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 629 · prototype

```
bool llvm::CastInst::isNoopCast(const DataLayout & DL) const
```

Комментарий исходника

```
@brief Determine if this cast is a no-op cast.

\param DL is the DataLayout to get the Int Ptr type from.
```

<a id="sym-1926008"></a>

## llvm::CastInst::isEliminableCastPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 637 · prototype

```
unsigned llvm::CastInst::isEliminableCastPair(Instruction::CastOps firstOpcode,Instruction::CastOps secondOpcode,Type * SrcTy,Type * MidTy,Type * DstTy,Type * SrcIntPtrTy,Type * MidIntPtrTy,Type * DstIntPtrTy)
```

Комментарий исходника

```
Determine how a pair of casts can be eliminated, if they can be at all.
This is a helper function for both CastInst and ConstantExpr.
@returns 0 if the CastInst pair can't be eliminated, otherwise
returns Instruction::CastOps value for a cast that can replace
the pair, casting SrcTy to DstTy.
@brief Determine if a cast pair is eliminable
```

<a id="sym-1926009"></a>

## llvm::CastInst::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 649 · function

```
Instruction::CastOps llvm::CastInst::getOpcode() const
```

AST · строки 649–651

```
650 Возвращает Instruction::CastOps(Instruction::getOpcode())
```

<a id="sym-1926010"></a>

## llvm::CastInst::getSrcTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 654 · function

```
Type * llvm::CastInst::getSrcTy() const
```

AST · строки 654–654

```
654 Возвращает getOperand(0)->getType()
```

<a id="sym-1926011"></a>

## llvm::CastInst::getDestTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 656 · function

```
Type * llvm::CastInst::getDestTy() const
```

Возвращает результат getType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–656

```
656 Возвращает getType()
```

<a id="sym-1926012"></a>

## llvm::CastInst::castIsValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 662 · prototype

```
bool llvm::CastInst::castIsValid(Instruction::CastOps op,Value * S,Type * DstTy)
```

Комментарий исходника

```
This method can be used to determine if a cast from S to DstTy using
Opcode op is valid or not.
@returns true iff the proposed cast is valid.
@brief Determine if a cast is valid without creating one.
```

<a id="sym-1926013"></a>

## llvm::CastInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 665 · function

```
bool llvm::CastInst::classof(const Instruction * I)
```

Возвращает результат I->isCast без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–667

```
666 Возвращает I->isCast()
```

<a id="sym-1926014"></a>

## llvm::CastInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 668 · function

```
bool llvm::CastInst::classof(const Value * V)
```

AST · строки 668–670

```
669 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926015"></a>

## llvm::CmpInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 681 · prototype

```
void * llvm::CmpInst::operator new(size_t,unsigned)
```

Явное объявление · строки 681–681

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926016"></a>

## llvm::CmpInst::CmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 682 · prototype

```
llvm::CmpInst::CmpInst()
```

Явное объявление · строки 682–682

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926017"></a>

## llvm::CmpInst::CmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 684 · prototype

```
llvm::CmpInst::CmpInst(Type * ty,Instruction::OtherOps op,unsigned short pred,Value * LHS,Value * RHS,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926018"></a>

## llvm::CmpInst::CmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 688 · prototype

```
llvm::CmpInst::CmpInst(Type * ty,Instruction::OtherOps op,unsigned short pred,Value * LHS,Value * RHS,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926019"></a>

## llvm::CmpInst::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 692 · prototype

```
void llvm::CmpInst::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926020"></a>

## llvm::CmpInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 735 · function

```
void * llvm::CmpInst::operator new(size_t s)
```

AST · строки 735–737

```
736 Возвращает User::operator new(s, 2)
```

<a id="sym-1926021"></a>

## llvm::CmpInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 743 · prototype

```
CmpInst * llvm::CmpInst::Create(OtherOps Op,unsigned short predicate,Value * S1,Value * S2,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
Construct a compare instruction, given the opcode, the predicate and
the two operands.  Optionally (if InstBefore is specified) insert the
instruction into a BasicBlock right before the specified instruction.
The specified Instruction is allowed to be a dereferenced end iterator.
@brief Create a CmpInst
```

<a id="sym-1926022"></a>

## llvm::CmpInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 752 · prototype

```
CmpInst * llvm::CmpInst::Create(OtherOps Op,unsigned short predicate,Value * S1,Value * S2,const Twine & Name,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
Construct a compare instruction, given the opcode, the predicate and the
two operands.  Also automatically insert this instruction to the end of
the BasicBlock specified.
@brief Create a CmpInst
```

<a id="sym-1926023"></a>

## llvm::CmpInst::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 756 · function

```
OtherOps llvm::CmpInst::getOpcode() const
```

AST · строки 756–758

```
757 Возвращает static_cast<OtherOps>(Instruction::getOpcode())
```

<a id="sym-1926024"></a>

## llvm::CmpInst::getPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 761 · function

```
Predicate llvm::CmpInst::getPredicate() const
```

AST · строки 761–763

```
762 Возвращает Predicate(getSubclassDataFromInstruction())
```

<a id="sym-1926025"></a>

## llvm::CmpInst::setPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 766 · function

```
void llvm::CmpInst::setPredicate(Predicate P)
```

Передаёт управление setInstructionSubclassData с аргументами P. Сам вызов записан как отдельная инструкция.

AST · строки 766–766

```
766 Вызывает setInstructionSubclassData(P)
```

<a id="sym-1926026"></a>

## llvm::CmpInst::isFPPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 768 · function

```
bool llvm::CmpInst::isFPPredicate(Predicate P)
```

AST · строки 768–770

```
769 Возвращает P >= FIRST_FCMP_PREDICATE && P <= LAST_FCMP_PREDICATE
```

<a id="sym-1926027"></a>

## llvm::CmpInst::isIntPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 772 · function

```
bool llvm::CmpInst::isIntPredicate(Predicate P)
```

AST · строки 772–774

```
773 Возвращает P >= FIRST_ICMP_PREDICATE && P <= LAST_ICMP_PREDICATE
```

<a id="sym-1926028"></a>

## llvm::CmpInst::isFPPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 776 · function

```
bool llvm::CmpInst::isFPPredicate() const
```

AST · строки 776–776

```
776 Возвращает isFPPredicate(getPredicate())
```

<a id="sym-1926029"></a>

## llvm::CmpInst::isIntPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 777 · function

```
bool llvm::CmpInst::isIntPredicate() const
```

AST · строки 777–777

```
777 Возвращает isIntPredicate(getPredicate())
```

<a id="sym-1926030"></a>

## llvm::CmpInst::getInversePredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 784 · function

```
Predicate llvm::CmpInst::getInversePredicate() const
```

AST · строки 784–786

```
785 Возвращает getInversePredicate(getPredicate())
```

<a id="sym-1926031"></a>

## llvm::CmpInst::getInversePredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 792 · prototype

```
Predicate llvm::CmpInst::getInversePredicate(Predicate pred)
```

Комментарий исходника

```
For example, EQ -> NE, UGT -> ULE, SLT -> SGE,
OEQ -> UNE, UGT -> OLE, OLT -> UGE, etc.
@returns the inverse predicate for predicate provided in \p pred.
@brief Return the inverse of a given predicate
```

<a id="sym-1926032"></a>

## llvm::CmpInst::getSwappedPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 800 · function

```
Predicate llvm::CmpInst::getSwappedPredicate() const
```

AST · строки 800–802

```
801 Возвращает getSwappedPredicate(getPredicate())
```

<a id="sym-1926033"></a>

## llvm::CmpInst::getSwappedPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 807 · prototype

```
Predicate llvm::CmpInst::getSwappedPredicate(Predicate pred)
```

Комментарий исходника

```
This is a static version that you can use without an instruction
available.
@brief Return the predicate as if the operands were swapped.
```

<a id="sym-1926034"></a>

## llvm::CmpInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 810 · prototype

```
llvm::CmpInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
@brief Provide more efficient getOperand methods.
```

<a id="sym-1926035"></a>

## llvm::CmpInst::swapOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 815 · prototype

```
void llvm::CmpInst::swapOperands()
```

Комментарий исходника

```
This is just a convenience that dispatches to the subclasses.
@brief Swap the operands and adjust predicate accordingly to retain
the same comparison.
```

<a id="sym-1926036"></a>

## llvm::CmpInst::isCommutative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 819 · prototype

```
bool llvm::CmpInst::isCommutative() const
```

Комментарий исходника

```
This is just a convenience that dispatches to the subclasses.
@brief Determine if this CmpInst is commutative.
```

<a id="sym-1926037"></a>

## llvm::CmpInst::isEquality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 823 · prototype

```
bool llvm::CmpInst::isEquality() const
```

Комментарий исходника

```
This is just a convenience that dispatches to the subclasses.
@brief Determine if this is an equals/not equals predicate.
```

<a id="sym-1926038"></a>

## llvm::CmpInst::isSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 827 · function

```
bool llvm::CmpInst::isSigned() const
```

AST · строки 827–829

```
828 Возвращает isSigned(getPredicate())
```

<a id="sym-1926039"></a>

## llvm::CmpInst::isUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 833 · function

```
bool llvm::CmpInst::isUnsigned() const
```

AST · строки 833–835

```
834 Возвращает isUnsigned(getPredicate())
```

<a id="sym-1926040"></a>

## llvm::CmpInst::isTrueWhenEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 839 · function

```
bool llvm::CmpInst::isTrueWhenEqual() const
```

AST · строки 839–841

```
840 Возвращает isTrueWhenEqual(getPredicate())
```

<a id="sym-1926041"></a>

## llvm::CmpInst::isFalseWhenEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 845 · function

```
bool llvm::CmpInst::isFalseWhenEqual() const
```

AST · строки 845–847

```
846 Возвращает isFalseWhenEqual(getPredicate())
```

<a id="sym-1926042"></a>

## llvm::CmpInst::isUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 851 · prototype

```
bool llvm::CmpInst::isUnsigned(unsigned short predicate)
```

Комментарий исходника

```
@returns true if the predicate is unsigned, false otherwise.
@brief Determine if the predicate is an unsigned operation.
```

<a id="sym-1926043"></a>

## llvm::CmpInst::isSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 855 · prototype

```
bool llvm::CmpInst::isSigned(unsigned short predicate)
```

Комментарий исходника

```
@returns true if the predicate is signed, false otherwise.
@brief Determine if the predicate is an signed operation.
```

<a id="sym-1926044"></a>

## llvm::CmpInst::isOrdered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 858 · prototype

```
bool llvm::CmpInst::isOrdered(unsigned short predicate)
```

Комментарий исходника

```
@brief Determine if the predicate is an ordered operation.
```

<a id="sym-1926045"></a>

## llvm::CmpInst::isUnordered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 861 · prototype

```
bool llvm::CmpInst::isUnordered(unsigned short predicate)
```

Комментарий исходника

```
@brief Determine if the predicate is an unordered operation.
```

<a id="sym-1926046"></a>

## llvm::CmpInst::isTrueWhenEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 864 · prototype

```
bool llvm::CmpInst::isTrueWhenEqual(unsigned short predicate)
```

Комментарий исходника

```
Determine if the predicate is true when comparing a value with itself.
```

<a id="sym-1926047"></a>

## llvm::CmpInst::isFalseWhenEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 867 · prototype

```
bool llvm::CmpInst::isFalseWhenEqual(unsigned short predicate)
```

Комментарий исходника

```
Determine if the predicate is false when comparing a value with itself.
```

<a id="sym-1926048"></a>

## llvm::CmpInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 870 · function

```
bool llvm::CmpInst::classof(const Instruction * I)
```

AST · строки 870–873

```
871 Возвращает I->getOpcode() == Instruction::ICmp || I->getOpcode() == Instruction::FCmp
```

<a id="sym-1926049"></a>

## llvm::CmpInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 874 · function

```
bool llvm::CmpInst::classof(const Value * V)
```

AST · строки 874–876

```
875 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926050"></a>

## llvm::CmpInst::makeCmpResultType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 879 · function

```
Type * llvm::CmpInst::makeCmpResultType(Type * opnd_type)
```

AST · строки 879–885

```
880 Если (VectorType* vt = dyn_cast<VectorType>(opnd_type))
881   Возвращает VectorType::get(Type::getInt1Ty(opnd_type->getContext()), vt->getNumElements())
884 Возвращает Type::getInt1Ty(opnd_type->getContext())
```

<a id="sym-1926051"></a>

## llvm::CmpInst::setValueSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/InstrTypes.h, строка 889 · function

```
void llvm::CmpInst::setValueSubclassData(unsigned short D)
```

Передаёт управление Value::setValueSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 889–891

```
890 Вызывает Value::setValueSubclassData(D)
```

<a id="sym-1926052"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 40 · prototype

```
Instruction * llvm::ilist_traits::createSentinel() const
```

[Разбор связанной реализации](symbols-1927.md#sym-1926149)

Комментарий исходника

```
\brief Return a node that marks the end of a list.

The sentinel is relative to this instance, so we use a non-static
method.
```

<a id="sym-1926053"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 41 · function

```
void llvm::ilist_traits::destroySentinel(Instruction *)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1926054"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 43 · function

```
Instruction * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает createSentinel()
```

<a id="sym-1926055"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 44 · function

```
Instruction * llvm::ilist_traits::ensureHead(Instruction *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает createSentinel()
```

<a id="sym-1926056"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 45 · function

```
void llvm::ilist_traits::noteHead(Instruction *,Instruction *)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1926057"></a>

## llvm::Instruction::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 52 · prototype

```
void llvm::Instruction::operator =(const Instruction &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1926058"></a>

## llvm::Instruction::Instruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 53 · prototype

```
llvm::Instruction::Instruction(const Instruction &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926059"></a>

## llvm::Instruction::user_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 69 · function

```
Instruction * llvm::Instruction::user_back()
```

AST · строки 69–69

```
69 Возвращает cast<Instruction>(*user_begin())
```

<a id="sym-1926060"></a>

## llvm::Instruction::user_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 70 · function

```
const Instruction * llvm::Instruction::user_back() const
```

AST · строки 70–70

```
70 Возвращает cast<Instruction>(*user_begin())
```

<a id="sym-1926061"></a>

## llvm::Instruction::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 72 · function

```
const BasicBlock * llvm::Instruction::getParent() const
```

AST · строки 72–72

```
72 Возвращает Parent
```

<a id="sym-1926062"></a>

## llvm::Instruction::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 73 · function

```
BasicBlock * llvm::Instruction::getParent()
```

AST · строки 73–73

```
73 Возвращает Parent
```

<a id="sym-1926063"></a>

## llvm::Instruction::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 80 · prototype

```
const Module * llvm::Instruction::getModule() const
```

Комментарий исходника

```
\brief Return the module owning the function this instruction belongs to
or nullptr it the function does not have a module.

Note: this is undefined behavior if the instruction does not have a
parent, or the parent basic block does not have a parent function.
```

<a id="sym-1926064"></a>

## llvm::Instruction::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 81 · prototype

```
Module * llvm::Instruction::getModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926065"></a>

## llvm::Instruction::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 86 · prototype

```
void llvm::Instruction::removeFromParent()
```

Комментарий исходника

```
removeFromParent - This method unlinks 'this' from the containing basic
block, but does not delete it.
```

<a id="sym-1926066"></a>

## llvm::Instruction::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 92 · prototype

```
iplist<Instruction>::iterator llvm::Instruction::eraseFromParent()
```

Комментарий исходника

```
eraseFromParent - This method unlinks 'this' from the containing basic
block and deletes it.

\returns an iterator pointing to the element after the erased one
```

<a id="sym-1926067"></a>

## llvm::Instruction::insertBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 96 · prototype

```
void llvm::Instruction::insertBefore(Instruction * InsertPos)
```

Комментарий исходника

```
Insert an unlinked instruction into a basic block immediately before
the specified instruction.
```

<a id="sym-1926068"></a>

## llvm::Instruction::insertAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 100 · prototype

```
void llvm::Instruction::insertAfter(Instruction * InsertPos)
```

Комментарий исходника

```
Insert an unlinked instruction into a basic block immediately after the
specified instruction.
```

<a id="sym-1926069"></a>

## llvm::Instruction::moveBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 105 · prototype

```
void llvm::Instruction::moveBefore(Instruction * MovePos)
```

Комментарий исходника

```
moveBefore - Unlink this instruction from its current basic block and
insert it into the basic block that MovePos lives in, right before
MovePos.
```

<a id="sym-1926070"></a>

## llvm::Instruction::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 112 · function

```
unsigned llvm::Instruction::getOpcode() const
```

AST · строки 112–112

```
112 Возвращает getValueID() - InstructionVal
```

<a id="sym-1926071"></a>

## llvm::Instruction::getOpcodeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 114 · function

```
const char * llvm::Instruction::getOpcodeName() const
```

AST · строки 114–114

```
114 Возвращает getOpcodeName(getOpcode())
```

<a id="sym-1926072"></a>

## llvm::Instruction::isTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 115 · function

```
bool llvm::Instruction::isTerminator() const
```

AST · строки 115–115

```
115 Возвращает isTerminator(getOpcode())
```

<a id="sym-1926073"></a>

## llvm::Instruction::isBinaryOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 116 · function

```
bool llvm::Instruction::isBinaryOp() const
```

AST · строки 116–116

```
116 Возвращает isBinaryOp(getOpcode())
```

<a id="sym-1926074"></a>

## llvm::Instruction::isShift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 117 · function

```
bool llvm::Instruction::isShift()
```

AST · строки 117–117

```
117 Возвращает isShift(getOpcode())
```

<a id="sym-1926075"></a>

## llvm::Instruction::isCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 118 · function

```
bool llvm::Instruction::isCast() const
```

AST · строки 118–118

```
118 Возвращает isCast(getOpcode())
```

<a id="sym-1926076"></a>

## llvm::Instruction::getOpcodeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 120 · prototype

```
const char * llvm::Instruction::getOpcodeName(unsigned OpCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926077"></a>

## llvm::Instruction::isTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 122 · function

```
bool llvm::Instruction::isTerminator(unsigned OpCode)
```

AST · строки 122–124

```
123 Возвращает OpCode >= TermOpsBegin && OpCode < TermOpsEnd
```

<a id="sym-1926078"></a>

## llvm::Instruction::isBinaryOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 126 · function

```
bool llvm::Instruction::isBinaryOp(unsigned Opcode)
```

AST · строки 126–128

```
127 Возвращает Opcode >= BinaryOpsBegin && Opcode < BinaryOpsEnd
```

<a id="sym-1926079"></a>

## llvm::Instruction::isShift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 131 · function

```
bool llvm::Instruction::isShift(unsigned Opcode)
```

AST · строки 131–133

```
132 Возвращает Opcode >= Shl && Opcode <= AShr
```

<a id="sym-1926080"></a>

## llvm::Instruction::isLogicalShift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 137 · function

```
bool llvm::Instruction::isLogicalShift() const
```

AST · строки 137–139

```
138 Возвращает getOpcode() == Shl || getOpcode() == LShr
```

<a id="sym-1926081"></a>

## llvm::Instruction::isArithmeticShift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 142 · function

```
bool llvm::Instruction::isArithmeticShift() const
```

AST · строки 142–144

```
143 Возвращает getOpcode() == AShr
```

<a id="sym-1926082"></a>

## llvm::Instruction::isCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 147 · function

```
bool llvm::Instruction::isCast(unsigned OpCode)
```

AST · строки 147–149

```
148 Возвращает OpCode >= CastOpsBegin && OpCode < CastOpsEnd
```

<a id="sym-1926083"></a>

## llvm::Instruction::hasMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 157 · function

```
bool llvm::Instruction::hasMetadata() const
```

AST · строки 157–157

```
157 Возвращает DbgLoc || hasMetadataHashEntry()
```

<a id="sym-1926084"></a>

## llvm::Instruction::hasMetadataOtherThanDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 161 · function

```
bool llvm::Instruction::hasMetadataOtherThanDebugLoc() const
```

Возвращает результат hasMetadataHashEntry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–163

```
162 Возвращает hasMetadataHashEntry()
```

<a id="sym-1926085"></a>

## llvm::Instruction::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 167 · function

```
MDNode * llvm::Instruction::getMetadata(unsigned KindID) const
```

AST · строки 167–170

```
168 Если (!hasMetadata())
168   Возвращает nullptr
169 Возвращает getMetadataImpl(KindID)
```

<a id="sym-1926086"></a>

## llvm::Instruction::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 174 · function

```
MDNode * llvm::Instruction::getMetadata(StringRef Kind) const
```

AST · строки 174–177

```
175 Если (!hasMetadata())
175   Возвращает nullptr
176 Возвращает getMetadataImpl(Kind)
```

<a id="sym-1926087"></a>

## llvm::Instruction::getAllMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 183 · function

```
void llvm::Instruction::getAllMetadata(SmallVectorImpl<std::pair<unsigned,MDNode * >> & MDs) const
```

AST · строки 183–186

```
184 Если (hasMetadata())
185   Вызывает getAllMetadataImpl(MDs)
```

<a id="sym-1926088"></a>

## llvm::Instruction::getAllMetadataOtherThanDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 190 · function

```
void llvm::Instruction::getAllMetadataOtherThanDebugLoc(SmallVectorImpl<std::pair<unsigned,MDNode * >> & MDs) const
```

AST · строки 190–194

```
192 Если (hasMetadataOtherThanDebugLoc())
193   Вызывает getAllMetadataOtherThanDebugLocImpl(MDs)
```

<a id="sym-1926089"></a>

## llvm::Instruction::getAAMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 199 · prototype

```
void llvm::Instruction::getAAMetadata(AAMDNodes & N,bool Merge=false) const
```

Комментарий исходника

```
getAAMetadata - Fills the AAMDNodes structure with AA metadata from
this instruction. When Merge is true, the existing AA metadata is
merged with that from this instruction providing the most-general result.
```

<a id="sym-1926090"></a>

## llvm::Instruction::setMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 204 · prototype

```
void llvm::Instruction::setMetadata(unsigned KindID,MDNode * Node)
```

Комментарий исходника

```
setMetadata - Set the metadata of the specified kind to the specified
node.  This updates/replaces metadata if already present, or removes it if
Node is null.
```

<a id="sym-1926091"></a>

## llvm::Instruction::setMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 205 · prototype

```
void llvm::Instruction::setMetadata(StringRef Kind,MDNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926092"></a>

## llvm::Instruction::dropUnknownMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 210 · prototype

```
void llvm::Instruction::dropUnknownMetadata(ArrayRef<unsigned> KnownIDs)
```

Комментарий исходника

```
\brief Drop unknown metadata.
Passes are required to drop metadata they don't understand. This is a
convenience method for passes to do so.
```

<a id="sym-1926093"></a>

## llvm::Instruction::dropUnknownMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 211 · function

```
void llvm::Instruction::dropUnknownMetadata()
```

Возвращает результат dropUnknownMetadata с аргументами None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает dropUnknownMetadata(None)
```

<a id="sym-1926094"></a>

## llvm::Instruction::dropUnknownMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 214 · function

```
void llvm::Instruction::dropUnknownMetadata(unsigned ID1)
```

AST · строки 214–216

```
215 Возвращает dropUnknownMetadata(makeArrayRef(ID1))
```

<a id="sym-1926095"></a>

## llvm::Instruction::dropUnknownMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 217 · function

```
void llvm::Instruction::dropUnknownMetadata(unsigned ID1,unsigned ID2)
```

AST · строки 217–220

```
218 Объявляет — unsigned IDs[] = {ID1, ID2};
219 Возвращает dropUnknownMetadata(IDs)
```

<a id="sym-1926096"></a>

## llvm::Instruction::setAAMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 224 · prototype

```
void llvm::Instruction::setAAMetadata(const AAMDNodes & N)
```

Комментарий исходника

```
setAAMetadata - Sets the metadata on this instruction from the
AAMDNodes structure.
```

<a id="sym-1926097"></a>

## llvm::Instruction::setDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 227 · function

```
void llvm::Instruction::setDebugLoc(DebugLoc Loc)
```

AST · строки 227–227

```
227 Записывает в DbgLoc значение std::move(Loc)
```

<a id="sym-1926098"></a>

## llvm::Instruction::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 230 · function

```
const DebugLoc & llvm::Instruction::getDebugLoc() const
```

Границы Ctags · строки 230–230

```
230 Возвращает DbgLoc
```

<a id="sym-1926099"></a>

## llvm::Instruction::setHasUnsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 235 · prototype

```
void llvm::Instruction::setHasUnsafeAlgebra(bool B)
```

Комментарий исходника

```
Set or clear the unsafe-algebra flag on this instruction, which must be an
operator which supports this flag. See LangRef.html for the meaning of
this flag.
```

<a id="sym-1926100"></a>

## llvm::Instruction::setHasNoNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 240 · prototype

```
void llvm::Instruction::setHasNoNaNs(bool B)
```

Комментарий исходника

```
Set or clear the no-nans flag on this instruction, which must be an
operator which supports this flag. See LangRef.html for the meaning of
this flag.
```

<a id="sym-1926101"></a>

## llvm::Instruction::setHasNoInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 245 · prototype

```
void llvm::Instruction::setHasNoInfs(bool B)
```

Комментарий исходника

```
Set or clear the no-infs flag on this instruction, which must be an
operator which supports this flag. See LangRef.html for the meaning of
this flag.
```

<a id="sym-1926102"></a>

## llvm::Instruction::setHasNoSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 250 · prototype

```
void llvm::Instruction::setHasNoSignedZeros(bool B)
```

Комментарий исходника

```
Set or clear the no-signed-zeros flag on this instruction, which must be
an operator which supports this flag. See LangRef.html for the meaning of
this flag.
```

<a id="sym-1926103"></a>

## llvm::Instruction::setHasAllowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 255 · prototype

```
void llvm::Instruction::setHasAllowReciprocal(bool B)
```

Комментарий исходника

```
Set or clear the allow-reciprocal flag on this instruction, which must be
an operator which supports this flag. See LangRef.html for the meaning of
this flag.
```

<a id="sym-1926104"></a>

## llvm::Instruction::setFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 260 · prototype

```
void llvm::Instruction::setFastMathFlags(FastMathFlags FMF)
```

Комментарий исходника

```
Convenience function for setting multiple fast-math flags on this
instruction, which must be an operator which supports these flags. See
LangRef.html for the meaning of these flags.
```

<a id="sym-1926105"></a>

## llvm::Instruction::copyFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 265 · prototype

```
void llvm::Instruction::copyFastMathFlags(FastMathFlags FMF)
```

Комментарий исходника

```
Convenience function for transferring all fast-math flag values to this
instruction, which must be an operator which supports these flags. See
LangRef.html for the meaning of these flags.
```

<a id="sym-1926106"></a>

## llvm::Instruction::hasUnsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 268 · prototype

```
bool llvm::Instruction::hasUnsafeAlgebra() const
```

Комментарий исходника

```
Determine whether the unsafe-algebra flag is set.
```

<a id="sym-1926107"></a>

## llvm::Instruction::hasNoNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 271 · prototype

```
bool llvm::Instruction::hasNoNaNs() const
```

Комментарий исходника

```
Determine whether the no-NaNs flag is set.
```

<a id="sym-1926108"></a>

## llvm::Instruction::hasNoInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 274 · prototype

```
bool llvm::Instruction::hasNoInfs() const
```

Комментарий исходника

```
Determine whether the no-infs flag is set.
```

<a id="sym-1926109"></a>

## llvm::Instruction::hasNoSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 277 · prototype

```
bool llvm::Instruction::hasNoSignedZeros() const
```

Комментарий исходника

```
Determine whether the no-signed-zeros flag is set.
```

<a id="sym-1926110"></a>

## llvm::Instruction::hasAllowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 280 · prototype

```
bool llvm::Instruction::hasAllowReciprocal() const
```

Комментарий исходника

```
Determine whether the allow-reciprocal flag is set.
```

<a id="sym-1926111"></a>

## llvm::Instruction::getFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 285 · prototype

```
FastMathFlags llvm::Instruction::getFastMathFlags() const
```

Комментарий исходника

```
Convenience function for getting all the fast-math flags, which must be an
operator which supports these flags. See LangRef.html for the meaning of
these flags.
```

<a id="sym-1926112"></a>

## llvm::Instruction::copyFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 288 · prototype

```
void llvm::Instruction::copyFastMathFlags(const Instruction * I)
```

Комментарий исходника

```
Copy I's fast-math flags
```

<a id="sym-1926113"></a>

## llvm::Instruction::hasMetadataHashEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 293 · function

```
bool llvm::Instruction::hasMetadataHashEntry() const
```

AST · строки 293–295

```
294 Возвращает (getSubclassDataFromValue() & HasMetadataBit) != 0
```

<a id="sym-1926114"></a>

## llvm::Instruction::getMetadataImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 298 · prototype

```
MDNode * llvm::Instruction::getMetadataImpl(unsigned KindID) const
```

Употребления имени в той же области · [строка 169](symbols-1927.md#sym-1926085) · [строка 176](symbols-1927.md#sym-1926086)

Комментарий исходника

```
These are all implemented in Metadata.cpp.
```

<a id="sym-1926115"></a>

## llvm::Instruction::getMetadataImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 299 · prototype

```
MDNode * llvm::Instruction::getMetadataImpl(StringRef Kind) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 169](symbols-1927.md#sym-1926085) · [строка 176](symbols-1927.md#sym-1926086)

<a id="sym-1926116"></a>

## llvm::Instruction::getAllMetadataImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 301 · prototype

```
void llvm::Instruction::getAllMetadataImpl(SmallVectorImpl<std::pair<unsigned,MDNode * >> &) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-1927.md#sym-1926087)

<a id="sym-1926117"></a>

## llvm::Instruction::getAllMetadataOtherThanDebugLocImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 302 · prototype

```
void llvm::Instruction::getAllMetadataOtherThanDebugLocImpl(SmallVectorImpl<std::pair<unsigned,MDNode * >> &) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-1927.md#sym-1926088)

<a id="sym-1926118"></a>

## llvm::Instruction::clearMetadataHashEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 304 · prototype

```
void llvm::Instruction::clearMetadataHashEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926119"></a>

## llvm::Instruction::isAssociative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 317 · prototype

```
bool llvm::Instruction::isAssociative() const
```

Комментарий исходника

```
isAssociative - Return true if the instruction is associative:

Associative operators satisfy:  x op (y op z) === (x op y) op z

In LLVM, the Add, Mul, And, Or, and Xor operators are associative.
```

<a id="sym-1926120"></a>

## llvm::Instruction::isAssociative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 318 · prototype

```
bool llvm::Instruction::isAssociative(unsigned op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926121"></a>

## llvm::Instruction::isCommutative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 327 · function

```
bool llvm::Instruction::isCommutative() const
```

AST · строки 327–327

```
327 Возвращает isCommutative(getOpcode())
```

<a id="sym-1926122"></a>

## llvm::Instruction::isCommutative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 328 · prototype

```
bool llvm::Instruction::isCommutative(unsigned op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926123"></a>

## llvm::Instruction::isIdempotent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 336 · function

```
bool llvm::Instruction::isIdempotent() const
```

AST · строки 336–336

```
336 Возвращает isIdempotent(getOpcode())
```

<a id="sym-1926124"></a>

## llvm::Instruction::isIdempotent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 337 · prototype

```
bool llvm::Instruction::isIdempotent(unsigned op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926125"></a>

## llvm::Instruction::isNilpotent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 348 · function

```
bool llvm::Instruction::isNilpotent() const
```

AST · строки 348–348

```
348 Возвращает isNilpotent(getOpcode())
```

<a id="sym-1926126"></a>

## llvm::Instruction::isNilpotent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 349 · prototype

```
bool llvm::Instruction::isNilpotent(unsigned op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926127"></a>

## llvm::Instruction::mayWriteToMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 353 · prototype

```
bool llvm::Instruction::mayWriteToMemory() const
```

Комментарий исходника

```
mayWriteToMemory - Return true if this instruction may modify memory.
```

<a id="sym-1926128"></a>

## llvm::Instruction::mayReadFromMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 357 · prototype

```
bool llvm::Instruction::mayReadFromMemory() const
```

Комментарий исходника

```
mayReadFromMemory - Return true if this instruction may read memory.
```

<a id="sym-1926129"></a>

## llvm::Instruction::mayReadOrWriteMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 362 · function

```
bool llvm::Instruction::mayReadOrWriteMemory() const
```

AST · строки 362–364

```
363 Возвращает mayReadFromMemory() || mayWriteToMemory()
```

<a id="sym-1926130"></a>

## llvm::Instruction::isAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 369 · prototype

```
bool llvm::Instruction::isAtomic() const
```

Комментарий исходника

```
isAtomic - Return true if this instruction has an
AtomicOrdering of unordered or higher.
```

<a id="sym-1926131"></a>

## llvm::Instruction::mayThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 373 · prototype

```
bool llvm::Instruction::mayThrow() const
```

Комментарий исходника

```
mayThrow - Return true if this instruction may throw an exception.
```

<a id="sym-1926132"></a>

## llvm::Instruction::mayReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 379 · prototype

```
bool llvm::Instruction::mayReturn() const
```

Комментарий исходника

```
mayReturn - Return true if this is a function that may return.
this is true for all normal instructions. The only exception
is functions that are marked with the 'noreturn' attribute.
```

<a id="sym-1926133"></a>

## llvm::Instruction::mayHaveSideEffects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 387 · function

```
bool llvm::Instruction::mayHaveSideEffects() const
```

AST · строки 387–389

```
388 Возвращает mayWriteToMemory() || mayThrow() || !mayReturn()
```

<a id="sym-1926134"></a>

## llvm::Instruction::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 396 · prototype

```
Instruction * llvm::Instruction::clone() const
```

Комментарий исходника

```
clone() - Create a copy of 'this' instruction that is identical in all
ways except the following:
* The instruction has no parent
* The instruction has no name
```

<a id="sym-1926135"></a>

## llvm::Instruction::isIdenticalTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 401 · prototype

```
bool llvm::Instruction::isIdenticalTo(const Instruction * I) const
```

Комментарий исходника

```
isIdenticalTo - Return true if the specified instruction is exactly
identical to the current one.  This means that all operands match and any
extra information (e.g. load is volatile) agree.
```

<a id="sym-1926136"></a>

## llvm::Instruction::isIdenticalToWhenDefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 406 · prototype

```
bool llvm::Instruction::isIdenticalToWhenDefined(const Instruction * I) const
```

Комментарий исходника

```
isIdenticalToWhenDefined - This is like isIdenticalTo, except that it
ignores the SubclassOptionalData flags, which specify conditions
under which the instruction's result is undefined.
```

<a id="sym-1926137"></a>

## llvm::Instruction::isSameOperationAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 426 · prototype

```
bool llvm::Instruction::isSameOperationAs(const Instruction * I,unsigned flags=0) const
```

Комментарий исходника

```
This function determines if the specified instruction executes the same
operation as the current one. This means that the opcodes, type, operand
types and any other factors affecting the operation must be the same. This
is similar to isIdenticalTo except the operands themselves don't have to
be identical.
@returns true if the specified instruction is the same operation as
the current one.
@brief Determine if one instruction is the same operation as another.
```

<a id="sym-1926138"></a>

## llvm::Instruction::isUsedOutsideOfBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 432 · prototype

```
bool llvm::Instruction::isUsedOutsideOfBlock(const BasicBlock * BB) const
```

Комментарий исходника

```
isUsedOutsideOfBlock - Return true if there are any uses of this
instruction in blocks other than the specified block.  Note that PHI nodes
are considered to evaluate their operands in the corresponding predecessor
block.
```

<a id="sym-1926139"></a>

## llvm::Instruction::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 436 · function

```
bool llvm::Instruction::classof(const Value * V)
```

AST · строки 436–438

```
437 Возвращает V->getValueID() >= Value::InstructionVal
```

<a id="sym-1926140"></a>

## llvm::Instruction::setValueSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 480 · function

```
void llvm::Instruction::setValueSubclassData(unsigned short D)
```

Передаёт управление Value::setValueSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 480–482

```
481 Вызывает Value::setValueSubclassData(D)
```

<a id="sym-1926141"></a>

## llvm::Instruction::getSubclassDataFromValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 483 · function

```
unsigned short llvm::Instruction::getSubclassDataFromValue() const
```

Возвращает результат Value::getSubclassDataFromValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–485

```
484 Возвращает Value::getSubclassDataFromValue()
```

<a id="sym-1926142"></a>

## llvm::Instruction::setHasMetadataHashEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 487 · function

```
void llvm::Instruction::setHasMetadataHashEntry(bool V)
```

AST · строки 487–490

```
488 Вызывает setValueSubclassData((getSubclassDataFromValue() & ~HasMetadataBit) | (V ? HasMetadataBit : 0))
```

<a id="sym-1926143"></a>

## llvm::Instruction::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 493 · prototype

```
void llvm::Instruction::setParent(BasicBlock * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926144"></a>

## llvm::Instruction::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 499 · function

```
void llvm::Instruction::setInstructionSubclassData(unsigned short D)
```

AST · строки 499–502

```
500 Вызывает assert((D & HasMetadataBit) == 0 && "Out of range value put into field")
501 Вызывает setValueSubclassData((getSubclassDataFromValue() & HasMetadataBit) | D)
```

<a id="sym-1926145"></a>

## llvm::Instruction::getSubclassDataFromInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 504 · function

```
unsigned llvm::Instruction::getSubclassDataFromInstruction() const
```

AST · строки 504–506

```
505 Возвращает getSubclassDataFromValue() & ~HasMetadataBit
```

<a id="sym-1926146"></a>

## llvm::Instruction::Instruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 508 · prototype

```
llvm::Instruction::Instruction(Type * Ty,unsigned iType,Use * Ops,unsigned NumOps,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926147"></a>

## llvm::Instruction::Instruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 510 · prototype

```
llvm::Instruction::Instruction(Type * Ty,unsigned iType,Use * Ops,unsigned NumOps,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926148"></a>

## llvm::Instruction::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 515 · prototype

```
Instruction * llvm::Instruction::cloneImpl() const
```

Комментарий исходника

```
Create a copy of this instruction.
```

<a id="sym-1926149"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 518 · function

```
Instruction * llvm::ilist_traits::createSentinel() const
```

AST · строки 518–527

```
526 Возвращает static_cast<Instruction *>(&Sentinel)
```

<a id="sym-1926150"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 534 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(PT P)
```

AST · строки 534–534

```
534 Возвращает P
```

<a id="sym-1926151"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instruction.h, строка 535 · function

```
PT llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 535–537

```
536 Возвращает static_cast<PT>(P)
```

<a id="sym-1926152"></a>

## llvm::isAtLeastAcquire

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 56 · function

```
bool llvm::isAtLeastAcquire(AtomicOrdering Ord)
```

AST · строки 56–60

```
57 Возвращает (Ord == Acquire || Ord == AcquireRelease || Ord == SequentiallyConsistent)
```

<a id="sym-1926153"></a>

## llvm::isAtLeastRelease

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 64 · function

```
bool llvm::isAtLeastRelease(AtomicOrdering Ord)
```

AST · строки 64–68

```
65 Возвращает (Ord == Release || Ord == AcquireRelease || Ord == SequentiallyConsistent)
```

<a id="sym-1926154"></a>

## llvm::AllocaInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 82 · prototype

```
AllocaInst * llvm::AllocaInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926155"></a>

## llvm::AllocaInst::AllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 85 · prototype

```
llvm::AllocaInst::AllocaInst(Type * Ty,Value * ArraySize=nullptr,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926156"></a>

## llvm::AllocaInst::AllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 88 · prototype

```
llvm::AllocaInst::AllocaInst(Type * Ty,Value * ArraySize,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926157"></a>

## llvm::AllocaInst::AllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 91 · prototype

```
llvm::AllocaInst::AllocaInst(Type * Ty,const Twine & Name,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926158"></a>

## llvm::AllocaInst::AllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 92 · prototype

```
llvm::AllocaInst::AllocaInst(Type * Ty,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926159"></a>

## llvm::AllocaInst::AllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 94 · prototype

```
llvm::AllocaInst::AllocaInst(Type * Ty,Value * ArraySize,unsigned Align,const Twine & Name="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926160"></a>

## llvm::AllocaInst::AllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 96 · prototype

```
llvm::AllocaInst::AllocaInst(Type * Ty,Value * ArraySize,unsigned Align,const Twine & Name,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926161"></a>

## llvm::AllocaInst::isArrayAllocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 105 · prototype

```
bool llvm::AllocaInst::isArrayAllocation() const
```

Комментарий исходника

```
isArrayAllocation - Return true if there is an allocation size parameter
to the allocation instruction that is not 1.
```

<a id="sym-1926162"></a>

## llvm::AllocaInst::getArraySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 110 · function

```
const Value * llvm::AllocaInst::getArraySize() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает getOperand(0)
```

<a id="sym-1926163"></a>

## llvm::AllocaInst::getArraySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 111 · function

```
Value * llvm::AllocaInst::getArraySize()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает getOperand(0)
```

<a id="sym-1926164"></a>

## llvm::AllocaInst::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 115 · function

```
PointerType * llvm::AllocaInst::getType() const
```

AST · строки 115–117

```
116 Возвращает cast<PointerType>(Instruction::getType())
```

<a id="sym-1926165"></a>

## llvm::AllocaInst::getAllocatedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 122 · function

```
Type * llvm::AllocaInst::getAllocatedType() const
```

AST · строки 122–122

```
122 Возвращает AllocatedType
```

<a id="sym-1926166"></a>

## llvm::AllocaInst::setAllocatedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 125 · function

```
void llvm::AllocaInst::setAllocatedType(Type * Ty)
```

Выполняет присваивание AllocatedType из Ty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в AllocatedType значение Ty
```

<a id="sym-1926167"></a>

## llvm::AllocaInst::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 130 · function

```
unsigned llvm::AllocaInst::getAlignment() const
```

AST · строки 130–132

```
131 Возвращает (1u << (getSubclassDataFromInstruction() & 31)) >> 1
```

<a id="sym-1926168"></a>

## llvm::AllocaInst::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 133 · prototype

```
void llvm::AllocaInst::setAlignment(unsigned Align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926169"></a>

## llvm::AllocaInst::isStaticAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 138 · prototype

```
bool llvm::AllocaInst::isStaticAlloca() const
```

Комментарий исходника

```
isStaticAlloca - Return true if this alloca is in the entry block of the
function and is a constant size.  If so, the code generator will fold it
into the prolog/epilog code, so it is basically free.
```

<a id="sym-1926170"></a>

## llvm::AllocaInst::isUsedWithInAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 143 · function

```
bool llvm::AllocaInst::isUsedWithInAlloca() const
```

AST · строки 143–145

```
144 Возвращает getSubclassDataFromInstruction() & 32
```

<a id="sym-1926171"></a>

## llvm::AllocaInst::setUsedWithInAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 149 · function

```
void llvm::AllocaInst::setUsedWithInAlloca(bool V)
```

AST · строки 149–152

```
150 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~32) | (V ? 32 : 0))
```

<a id="sym-1926172"></a>

## llvm::AllocaInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 155 · function

```
bool llvm::AllocaInst::classof(const Instruction * I)
```

AST · строки 155–157

```
156 Возвращает (I->getOpcode() == Instruction::Alloca)
```

<a id="sym-1926173"></a>

## llvm::AllocaInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 158 · function

```
bool llvm::AllocaInst::classof(const Value * V)
```

AST · строки 158–160

```
159 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926174"></a>

## llvm::AllocaInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 164 · function

```
void llvm::AllocaInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 164–166

```
165 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926175"></a>

## llvm::LoadInst::AssertOK

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 178 · prototype

```
void llvm::LoadInst::AssertOK()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926176"></a>

## llvm::LoadInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 182 · prototype

```
LoadInst * llvm::LoadInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926177"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 185 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,Instruction * InsertBefore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926178"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 186 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926179"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 187 · prototype

```
llvm::LoadInst::LoadInst(Type * Ty,Value * Ptr,const Twine & NameStr,bool isVolatile=false,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926180"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 189 · function

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,bool isVolatile=false,Instruction * InsertBefore=nullptr)
```

AST · строки 189–192

```
191 Инициализирует — : LoadInst(cast<PointerType>(Ptr->getType())->getElementType(), Ptr, NameStr, isVolatile, InsertBefore)
192 Пустое тело функции.
```

<a id="sym-1926181"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 193 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,bool isVolatile,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926182"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 195 · function

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,bool isVolatile,unsigned Align,Instruction * InsertBefore=nullptr)
```

AST · строки 195–198

```
197 Инициализирует — : LoadInst(cast<PointerType>(Ptr->getType())->getElementType(), Ptr, NameStr, isVolatile, Align, InsertBefore)
198 Пустое тело функции.
```

<a id="sym-1926183"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 199 · prototype

```
llvm::LoadInst::LoadInst(Type * Ty,Value * Ptr,const Twine & NameStr,bool isVolatile,unsigned Align,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926184"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 201 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,bool isVolatile,unsigned Align,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926185"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 203 · function

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,bool isVolatile,unsigned Align,AtomicOrdering Order,SynchronizationScope SynchScope=CrossThread,Instruction * InsertBefore=nullptr)
```

AST · строки 203–207

```
206 Инициализирует — : LoadInst(cast<PointerType>(Ptr->getType())->getElementType(), Ptr, NameStr, isVolatile, Align, Order, SynchScope, InsertBefore)
207 Пустое тело функции.
```

<a id="sym-1926186"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 208 · prototype

```
llvm::LoadInst::LoadInst(Type * Ty,Value * Ptr,const Twine & NameStr,bool isVolatile,unsigned Align,AtomicOrdering Order,SynchronizationScope SynchScope=CrossThread,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926187"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 212 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const Twine & NameStr,bool isVolatile,unsigned Align,AtomicOrdering Order,SynchronizationScope SynchScope,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926188"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 217 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const char * NameStr,Instruction * InsertBefore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926189"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 218 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const char * NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926190"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 219 · prototype

```
llvm::LoadInst::LoadInst(Type * Ty,Value * Ptr,const char * NameStr=nullptr,bool isVolatile=false,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926191"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 221 · function

```
llvm::LoadInst::LoadInst(Value * Ptr,const char * NameStr=nullptr,bool isVolatile=false,Instruction * InsertBefore=nullptr)
```

AST · строки 221–225

```
224 Инициализирует — : LoadInst(cast<PointerType>(Ptr->getType())->getElementType(), Ptr, NameStr, isVolatile, InsertBefore)
225 Пустое тело функции.
```

<a id="sym-1926192"></a>

## llvm::LoadInst::LoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 226 · prototype

```
llvm::LoadInst::LoadInst(Value * Ptr,const char * NameStr,bool isVolatile,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926193"></a>

## llvm::LoadInst::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 232 · function

```
bool llvm::LoadInst::isVolatile() const
```

AST · строки 232–232

```
232 Возвращает getSubclassDataFromInstruction() & 1
```

<a id="sym-1926194"></a>

## llvm::LoadInst::setVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 236 · function

```
void llvm::LoadInst::setVolatile(bool V)
```

AST · строки 236–239

```
237 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~1) | (V ? 1 : 0))
```

<a id="sym-1926195"></a>

## llvm::LoadInst::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 243 · function

```
unsigned llvm::LoadInst::getAlignment() const
```

AST · строки 243–245

```
244 Возвращает (1 << ((getSubclassDataFromInstruction() >> 1) & 31)) >> 1
```

<a id="sym-1926196"></a>

## llvm::LoadInst::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 247 · prototype

```
void llvm::LoadInst::setAlignment(unsigned Align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926197"></a>

## llvm::LoadInst::getOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 250 · function

```
AtomicOrdering llvm::LoadInst::getOrdering() const
```

AST · строки 250–252

```
251 Возвращает AtomicOrdering((getSubclassDataFromInstruction() >> 7) & 7)
```

<a id="sym-1926198"></a>

## llvm::LoadInst::setOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 256 · function

```
void llvm::LoadInst::setOrdering(AtomicOrdering Ordering)
```

AST · строки 256–259

```
257 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~(7 << 7)) | (Ordering << 7))
```

<a id="sym-1926199"></a>

## llvm::LoadInst::getSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 261 · function

```
SynchronizationScope llvm::LoadInst::getSynchScope() const
```

AST · строки 261–263

```
262 Возвращает SynchronizationScope((getSubclassDataFromInstruction() >> 6) & 1)
```

<a id="sym-1926200"></a>

## llvm::LoadInst::setSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 268 · function

```
void llvm::LoadInst::setSynchScope(SynchronizationScope xthread)
```

AST · строки 268–271

```
269 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~(1 << 6)) | (xthread << 6))
```

<a id="sym-1926201"></a>

## llvm::LoadInst::setAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 273 · function

```
void llvm::LoadInst::setAtomic(AtomicOrdering Ordering,SynchronizationScope SynchScope=CrossThread)
```

AST · строки 273–277

```
275 Вызывает setOrdering(Ordering)
276 Вызывает setSynchScope(SynchScope)
```

<a id="sym-1926202"></a>

## llvm::LoadInst::isSimple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 279 · function

```
bool llvm::LoadInst::isSimple() const
```

AST · строки 279–279

```
279 Возвращает !isAtomic() && !isVolatile()
```

<a id="sym-1926203"></a>

## llvm::LoadInst::isUnordered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 280 · function

```
bool llvm::LoadInst::isUnordered() const
```

AST · строки 280–282

```
281 Возвращает getOrdering() <= Unordered && !isVolatile()
```

<a id="sym-1926204"></a>

## llvm::LoadInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 284 · function

```
Value * llvm::LoadInst::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает getOperand(0)
```

<a id="sym-1926205"></a>

## llvm::LoadInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 285 · function

```
const Value * llvm::LoadInst::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает getOperand(0)
```

<a id="sym-1926206"></a>

## llvm::LoadInst::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 286 · function

```
unsigned llvm::LoadInst::getPointerOperandIndex()
```

AST · строки 286–286

```
286 Возвращает 0U
```

<a id="sym-1926207"></a>

## llvm::LoadInst::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 289 · function

```
unsigned llvm::LoadInst::getPointerAddressSpace() const
```

AST · строки 289–291

```
290 Возвращает getPointerOperand()->getType()->getPointerAddressSpace()
```

<a id="sym-1926208"></a>

## llvm::LoadInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 295 · function

```
bool llvm::LoadInst::classof(const Instruction * I)
```

AST · строки 295–297

```
296 Возвращает I->getOpcode() == Instruction::Load
```

<a id="sym-1926209"></a>

## llvm::LoadInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 298 · function

```
bool llvm::LoadInst::classof(const Value * V)
```

AST · строки 298–300

```
299 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926210"></a>

## llvm::LoadInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 304 · function

```
void llvm::LoadInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 304–306

```
305 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926211"></a>

## llvm::StoreInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 317 · prototype

```
void * llvm::StoreInst::operator new(size_t,unsigned)
```

Явное объявление · строки 317–317

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926212"></a>

## llvm::StoreInst::AssertOK

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 318 · prototype

```
void llvm::StoreInst::AssertOK()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926213"></a>

## llvm::StoreInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 322 · prototype

```
StoreInst * llvm::StoreInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926214"></a>

## llvm::StoreInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 326 · function

```
void * llvm::StoreInst::operator new(size_t s)
```

AST · строки 326–328

```
327 Возвращает User::operator new(s, 2)
```

<a id="sym-1926215"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 329 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,Instruction * InsertBefore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926216"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 330 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926217"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 331 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,bool isVolatile=false,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926218"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 333 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,bool isVolatile,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926219"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 334 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,bool isVolatile,unsigned Align,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926220"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 336 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,bool isVolatile,unsigned Align,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926221"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 338 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,bool isVolatile,unsigned Align,AtomicOrdering Order,SynchronizationScope SynchScope=CrossThread,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926222"></a>

## llvm::StoreInst::StoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 342 · prototype

```
llvm::StoreInst::StoreInst(Value * Val,Value * Ptr,bool isVolatile,unsigned Align,AtomicOrdering Order,SynchronizationScope SynchScope,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926223"></a>

## llvm::StoreInst::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 351 · function

```
bool llvm::StoreInst::isVolatile() const
```

AST · строки 351–351

```
351 Возвращает getSubclassDataFromInstruction() & 1
```

<a id="sym-1926224"></a>

## llvm::StoreInst::setVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 355 · function

```
void llvm::StoreInst::setVolatile(bool V)
```

AST · строки 355–358

```
356 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~1) | (V ? 1 : 0))
```

<a id="sym-1926225"></a>

## llvm::StoreInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 361 · prototype

```
llvm::StoreInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926226"></a>

## llvm::StoreInst::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 365 · function

```
unsigned llvm::StoreInst::getAlignment() const
```

AST · строки 365–367

```
366 Возвращает (1 << ((getSubclassDataFromInstruction() >> 1) & 31)) >> 1
```

<a id="sym-1926227"></a>

## llvm::StoreInst::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 369 · prototype

```
void llvm::StoreInst::setAlignment(unsigned Align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926228"></a>

## llvm::StoreInst::getOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 372 · function

```
AtomicOrdering llvm::StoreInst::getOrdering() const
```

AST · строки 372–374

```
373 Возвращает AtomicOrdering((getSubclassDataFromInstruction() >> 7) & 7)
```

<a id="sym-1926229"></a>

## llvm::StoreInst::setOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 378 · function

```
void llvm::StoreInst::setOrdering(AtomicOrdering Ordering)
```

AST · строки 378–381

```
379 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~(7 << 7)) | (Ordering << 7))
```

<a id="sym-1926230"></a>

## llvm::StoreInst::getSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 383 · function

```
SynchronizationScope llvm::StoreInst::getSynchScope() const
```

AST · строки 383–385

```
384 Возвращает SynchronizationScope((getSubclassDataFromInstruction() >> 6) & 1)
```

<a id="sym-1926231"></a>

## llvm::StoreInst::setSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 390 · function

```
void llvm::StoreInst::setSynchScope(SynchronizationScope xthread)
```

AST · строки 390–393

```
391 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~(1 << 6)) | (xthread << 6))
```

<a id="sym-1926232"></a>

## llvm::StoreInst::setAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 395 · function

```
void llvm::StoreInst::setAtomic(AtomicOrdering Ordering,SynchronizationScope SynchScope=CrossThread)
```

AST · строки 395–399

```
397 Вызывает setOrdering(Ordering)
398 Вызывает setSynchScope(SynchScope)
```

<a id="sym-1926233"></a>

## llvm::StoreInst::isSimple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 401 · function

```
bool llvm::StoreInst::isSimple() const
```

AST · строки 401–401

```
401 Возвращает !isAtomic() && !isVolatile()
```

<a id="sym-1926234"></a>

## llvm::StoreInst::isUnordered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 402 · function

```
bool llvm::StoreInst::isUnordered() const
```

AST · строки 402–404

```
403 Возвращает getOrdering() <= Unordered && !isVolatile()
```

<a id="sym-1926235"></a>

## llvm::StoreInst::getValueOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 406 · function

```
Value * llvm::StoreInst::getValueOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает getOperand(0)
```

<a id="sym-1926236"></a>

## llvm::StoreInst::getValueOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 407 · function

```
const Value * llvm::StoreInst::getValueOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–407

```
407 Возвращает getOperand(0)
```

<a id="sym-1926237"></a>

## llvm::StoreInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 409 · function

```
Value * llvm::StoreInst::getPointerOperand()
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–409

```
409 Возвращает getOperand(1)
```

<a id="sym-1926238"></a>

## llvm::StoreInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 410 · function

```
const Value * llvm::StoreInst::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает getOperand(1)
```

<a id="sym-1926239"></a>

## llvm::StoreInst::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 411 · function

```
unsigned llvm::StoreInst::getPointerOperandIndex()
```

AST · строки 411–411

```
411 Возвращает 1U
```

<a id="sym-1926240"></a>

## llvm::StoreInst::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 414 · function

```
unsigned llvm::StoreInst::getPointerAddressSpace() const
```

AST · строки 414–416

```
415 Возвращает getPointerOperand()->getType()->getPointerAddressSpace()
```

<a id="sym-1926241"></a>

## llvm::StoreInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 419 · function

```
bool llvm::StoreInst::classof(const Instruction * I)
```

AST · строки 419–421

```
420 Возвращает I->getOpcode() == Instruction::Store
```

<a id="sym-1926242"></a>

## llvm::StoreInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 422 · function

```
bool llvm::StoreInst::classof(const Value * V)
```

AST · строки 422–424

```
423 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926243"></a>

## llvm::StoreInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 428 · function

```
void llvm::StoreInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 428–430

```
429 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926244"></a>

## llvm::FenceInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 446 · prototype

```
void * llvm::FenceInst::operator new(size_t,unsigned)
```

Явное объявление · строки 446–446

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926245"></a>

## llvm::FenceInst::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 447 · prototype

```
void llvm::FenceInst::Init(AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926246"></a>

## llvm::FenceInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 451 · prototype

```
FenceInst * llvm::FenceInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926247"></a>

## llvm::FenceInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 455 · function

```
void * llvm::FenceInst::operator new(size_t s)
```

AST · строки 455–457

```
456 Возвращает User::operator new(s, 0)
```

<a id="sym-1926248"></a>

## llvm::FenceInst::FenceInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 461 · prototype

```
llvm::FenceInst::FenceInst(LLVMContext & C,AtomicOrdering Ordering,SynchronizationScope SynchScope=CrossThread,Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
Ordering may only be Acquire, Release, AcquireRelease, or
SequentiallyConsistent.
```

<a id="sym-1926249"></a>

## llvm::FenceInst::FenceInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 464 · prototype

```
llvm::FenceInst::FenceInst(LLVMContext & C,AtomicOrdering Ordering,SynchronizationScope SynchScope,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926250"></a>

## llvm::FenceInst::getOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 469 · function

```
AtomicOrdering llvm::FenceInst::getOrdering() const
```

AST · строки 469–471

```
470 Возвращает AtomicOrdering(getSubclassDataFromInstruction() >> 1)
```

<a id="sym-1926251"></a>

## llvm::FenceInst::setOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 475 · function

```
void llvm::FenceInst::setOrdering(AtomicOrdering Ordering)
```

AST · строки 475–478

```
476 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & 1) | (Ordering << 1))
```

<a id="sym-1926252"></a>

## llvm::FenceInst::getSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 480 · function

```
SynchronizationScope llvm::FenceInst::getSynchScope() const
```

AST · строки 480–482

```
481 Возвращает SynchronizationScope(getSubclassDataFromInstruction() & 1)
```

<a id="sym-1926253"></a>

## llvm::FenceInst::setSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 487 · function

```
void llvm::FenceInst::setSynchScope(SynchronizationScope xthread)
```

AST · строки 487–490

```
488 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~1) | xthread)
```

<a id="sym-1926254"></a>

## llvm::FenceInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 493 · function

```
bool llvm::FenceInst::classof(const Instruction * I)
```

AST · строки 493–495

```
494 Возвращает I->getOpcode() == Instruction::Fence
```

<a id="sym-1926255"></a>

## llvm::FenceInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 496 · function

```
bool llvm::FenceInst::classof(const Value * V)
```

AST · строки 496–498

```
497 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926256"></a>

## llvm::FenceInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 502 · function

```
void llvm::FenceInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 502–504

```
503 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926257"></a>

## llvm::AtomicCmpXchgInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 516 · prototype

```
void * llvm::AtomicCmpXchgInst::operator new(size_t,unsigned)
```

Явное объявление · строки 516–516

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926258"></a>

## llvm::AtomicCmpXchgInst::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 517 · prototype

```
void llvm::AtomicCmpXchgInst::Init(Value * Ptr,Value * Cmp,Value * NewVal,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926259"></a>

## llvm::AtomicCmpXchgInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 523 · prototype

```
AtomicCmpXchgInst * llvm::AtomicCmpXchgInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926260"></a>

## llvm::AtomicCmpXchgInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 527 · function

```
void * llvm::AtomicCmpXchgInst::operator new(size_t s)
```

AST · строки 527–529

```
528 Возвращает User::operator new(s, 3)
```

<a id="sym-1926261"></a>

## llvm::AtomicCmpXchgInst::AtomicCmpXchgInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 530 · prototype

```
llvm::AtomicCmpXchgInst::AtomicCmpXchgInst(Value * Ptr,Value * Cmp,Value * NewVal,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926262"></a>

## llvm::AtomicCmpXchgInst::AtomicCmpXchgInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 535 · prototype

```
llvm::AtomicCmpXchgInst::AtomicCmpXchgInst(Value * Ptr,Value * Cmp,Value * NewVal,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926263"></a>

## llvm::AtomicCmpXchgInst::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 544 · function

```
bool llvm::AtomicCmpXchgInst::isVolatile() const
```

AST · строки 544–546

```
545 Возвращает getSubclassDataFromInstruction() & 1
```

<a id="sym-1926264"></a>

## llvm::AtomicCmpXchgInst::setVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 550 · function

```
void llvm::AtomicCmpXchgInst::setVolatile(bool V)
```

AST · строки 550–553

```
551 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~1) | (unsigned)V)
```

<a id="sym-1926265"></a>

## llvm::AtomicCmpXchgInst::isWeak

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 556 · function

```
bool llvm::AtomicCmpXchgInst::isWeak() const
```

AST · строки 556–558

```
557 Возвращает getSubclassDataFromInstruction() & 0x100
```

<a id="sym-1926266"></a>

## llvm::AtomicCmpXchgInst::setWeak

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 560 · function

```
void llvm::AtomicCmpXchgInst::setWeak(bool IsWeak)
```

AST · строки 560–563

```
561 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~0x100) | (IsWeak << 8))
```

<a id="sym-1926267"></a>

## llvm::AtomicCmpXchgInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 566 · prototype

```
llvm::AtomicCmpXchgInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926268"></a>

## llvm::AtomicCmpXchgInst::setSuccessOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 569 · function

```
void llvm::AtomicCmpXchgInst::setSuccessOrdering(AtomicOrdering Ordering)
```

AST · строки 569–574

```
570 Вызывает assert(Ordering != NotAtomic && "CmpXchg instructions can only be atomic.")
572 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~0x1c) | (Ordering << 2))
```

<a id="sym-1926269"></a>

## llvm::AtomicCmpXchgInst::setFailureOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 576 · function

```
void llvm::AtomicCmpXchgInst::setFailureOrdering(AtomicOrdering Ordering)
```

AST · строки 576–581

```
577 Вызывает assert(Ordering != NotAtomic && "CmpXchg instructions can only be atomic.")
579 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~0xe0) | (Ordering << 5))
```

<a id="sym-1926270"></a>

## llvm::AtomicCmpXchgInst::setSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 586 · function

```
void llvm::AtomicCmpXchgInst::setSynchScope(SynchronizationScope SynchScope)
```

AST · строки 586–589

```
587 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~2) | (SynchScope << 1))
```

<a id="sym-1926271"></a>

## llvm::AtomicCmpXchgInst::getSuccessOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 592 · function

```
AtomicOrdering llvm::AtomicCmpXchgInst::getSuccessOrdering() const
```

AST · строки 592–594

```
593 Возвращает AtomicOrdering((getSubclassDataFromInstruction() >> 2) & 7)
```

<a id="sym-1926272"></a>

## llvm::AtomicCmpXchgInst::getFailureOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 597 · function

```
AtomicOrdering llvm::AtomicCmpXchgInst::getFailureOrdering() const
```

AST · строки 597–599

```
598 Возвращает AtomicOrdering((getSubclassDataFromInstruction() >> 5) & 7)
```

<a id="sym-1926273"></a>

## llvm::AtomicCmpXchgInst::getSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 603 · function

```
SynchronizationScope llvm::AtomicCmpXchgInst::getSynchScope() const
```

AST · строки 603–605

```
604 Возвращает SynchronizationScope((getSubclassDataFromInstruction() & 2) >> 1)
```

<a id="sym-1926274"></a>

## llvm::AtomicCmpXchgInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 607 · function

```
Value * llvm::AtomicCmpXchgInst::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–607

```
607 Возвращает getOperand(0)
```

<a id="sym-1926275"></a>

## llvm::AtomicCmpXchgInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 608 · function

```
const Value * llvm::AtomicCmpXchgInst::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–608

```
608 Возвращает getOperand(0)
```

<a id="sym-1926276"></a>

## llvm::AtomicCmpXchgInst::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 609 · function

```
unsigned llvm::AtomicCmpXchgInst::getPointerOperandIndex()
```

AST · строки 609–609

```
609 Возвращает 0U
```

<a id="sym-1926277"></a>

## llvm::AtomicCmpXchgInst::getCompareOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 611 · function

```
Value * llvm::AtomicCmpXchgInst::getCompareOperand()
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–611

```
611 Возвращает getOperand(1)
```

<a id="sym-1926278"></a>

## llvm::AtomicCmpXchgInst::getCompareOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 612 · function

```
const Value * llvm::AtomicCmpXchgInst::getCompareOperand() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–612

```
612 Возвращает getOperand(1)
```

<a id="sym-1926279"></a>

## llvm::AtomicCmpXchgInst::getNewValOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 614 · function

```
Value * llvm::AtomicCmpXchgInst::getNewValOperand()
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–614

```
614 Возвращает getOperand(2)
```

<a id="sym-1926280"></a>

## llvm::AtomicCmpXchgInst::getNewValOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 615 · function

```
const Value * llvm::AtomicCmpXchgInst::getNewValOperand() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–615

```
615 Возвращает getOperand(2)
```

<a id="sym-1926281"></a>

## llvm::AtomicCmpXchgInst::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 618 · function

```
unsigned llvm::AtomicCmpXchgInst::getPointerAddressSpace() const
```

AST · строки 618–620

```
619 Возвращает getPointerOperand()->getType()->getPointerAddressSpace()
```

<a id="sym-1926282"></a>

## llvm::AtomicCmpXchgInst::getStrongestFailureOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 630 · function

```
AtomicOrdering llvm::AtomicCmpXchgInst::getStrongestFailureOrdering(AtomicOrdering SuccessOrdering)
```

AST · строки 630–642

```
631 Выбор ветви — switch (SuccessOrdering)
632   Ветка default
632     Вызывает llvm_unreachable("invalid cmpxchg success ordering")
633   Ветка Release
634   Ветка Monotonic
635     Возвращает Monotonic
636   Ветка AcquireRelease
637   Ветка Acquire
638     Возвращает Acquire
639   Ветка SequentiallyConsistent
640     Возвращает SequentiallyConsistent
```

<a id="sym-1926283"></a>

## llvm::AtomicCmpXchgInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 645 · function

```
bool llvm::AtomicCmpXchgInst::classof(const Instruction * I)
```

AST · строки 645–647

```
646 Возвращает I->getOpcode() == Instruction::AtomicCmpXchg
```

<a id="sym-1926284"></a>

## llvm::AtomicCmpXchgInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 648 · function

```
bool llvm::AtomicCmpXchgInst::classof(const Value * V)
```

AST · строки 648–650

```
649 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926285"></a>

## llvm::AtomicCmpXchgInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 654 · function

```
void llvm::AtomicCmpXchgInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 654–656

```
655 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926286"></a>

## llvm::AtomicRMWInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 675 · prototype

```
void * llvm::AtomicRMWInst::operator new(size_t,unsigned)
```

Явное объявление · строки 675–675

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926287"></a>

## llvm::AtomicRMWInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 679 · prototype

```
AtomicRMWInst * llvm::AtomicRMWInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926288"></a>

## llvm::AtomicRMWInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 716 · function

```
void * llvm::AtomicRMWInst::operator new(size_t s)
```

AST · строки 716–718

```
717 Возвращает User::operator new(s, 2)
```

<a id="sym-1926289"></a>

## llvm::AtomicRMWInst::AtomicRMWInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 719 · prototype

```
llvm::AtomicRMWInst::AtomicRMWInst(BinOp Operation,Value * Ptr,Value * Val,AtomicOrdering Ordering,SynchronizationScope SynchScope,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926290"></a>

## llvm::AtomicRMWInst::AtomicRMWInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 722 · prototype

```
llvm::AtomicRMWInst::AtomicRMWInst(BinOp Operation,Value * Ptr,Value * Val,AtomicOrdering Ordering,SynchronizationScope SynchScope,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926291"></a>

## llvm::AtomicRMWInst::getOperation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 726 · function

```
BinOp llvm::AtomicRMWInst::getOperation() const
```

AST · строки 726–728

```
727 Возвращает static_cast<BinOp>(getSubclassDataFromInstruction() >> 5)
```

<a id="sym-1926292"></a>

## llvm::AtomicRMWInst::setOperation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 730 · function

```
void llvm::AtomicRMWInst::setOperation(BinOp Operation)
```

AST · строки 730–734

```
731 Объявляет — unsigned short SubclassData = getSubclassDataFromInstruction();
732 Вызывает setInstructionSubclassData((SubclassData & 31) | (Operation << 5))
```

<a id="sym-1926293"></a>

## llvm::AtomicRMWInst::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 738 · function

```
bool llvm::AtomicRMWInst::isVolatile() const
```

AST · строки 738–740

```
739 Возвращает getSubclassDataFromInstruction() & 1
```

<a id="sym-1926294"></a>

## llvm::AtomicRMWInst::setVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 744 · function

```
void llvm::AtomicRMWInst::setVolatile(bool V)
```

AST · строки 744–747

```
745 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~1) | (unsigned)V)
```

<a id="sym-1926295"></a>

## llvm::AtomicRMWInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 750 · prototype

```
llvm::AtomicRMWInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926296"></a>

## llvm::AtomicRMWInst::setOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 753 · function

```
void llvm::AtomicRMWInst::setOrdering(AtomicOrdering Ordering)
```

AST · строки 753–758

```
754 Вызывает assert(Ordering != NotAtomic && "atomicrmw instructions can only be atomic.")
756 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~(7 << 2)) | (Ordering << 2))
```

<a id="sym-1926297"></a>

## llvm::AtomicRMWInst::setSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 763 · function

```
void llvm::AtomicRMWInst::setSynchScope(SynchronizationScope SynchScope)
```

AST · строки 763–766

```
764 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~2) | (SynchScope << 1))
```

<a id="sym-1926298"></a>

## llvm::AtomicRMWInst::getOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 769 · function

```
AtomicOrdering llvm::AtomicRMWInst::getOrdering() const
```

AST · строки 769–771

```
770 Возвращает AtomicOrdering((getSubclassDataFromInstruction() >> 2) & 7)
```

<a id="sym-1926299"></a>

## llvm::AtomicRMWInst::getSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 775 · function

```
SynchronizationScope llvm::AtomicRMWInst::getSynchScope() const
```

AST · строки 775–777

```
776 Возвращает SynchronizationScope((getSubclassDataFromInstruction() & 2) >> 1)
```

<a id="sym-1926300"></a>

## llvm::AtomicRMWInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 779 · function

```
Value * llvm::AtomicRMWInst::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–779

```
779 Возвращает getOperand(0)
```

<a id="sym-1926301"></a>

## llvm::AtomicRMWInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 780 · function

```
const Value * llvm::AtomicRMWInst::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–780

```
780 Возвращает getOperand(0)
```

<a id="sym-1926302"></a>

## llvm::AtomicRMWInst::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 781 · function

```
unsigned llvm::AtomicRMWInst::getPointerOperandIndex()
```

AST · строки 781–781

```
781 Возвращает 0U
```

<a id="sym-1926303"></a>

## llvm::AtomicRMWInst::getValOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 783 · function

```
Value * llvm::AtomicRMWInst::getValOperand()
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–783

```
783 Возвращает getOperand(1)
```

<a id="sym-1926304"></a>

## llvm::AtomicRMWInst::getValOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 784 · function

```
const Value * llvm::AtomicRMWInst::getValOperand() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–784

```
784 Возвращает getOperand(1)
```

<a id="sym-1926305"></a>

## llvm::AtomicRMWInst::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 787 · function

```
unsigned llvm::AtomicRMWInst::getPointerAddressSpace() const
```

AST · строки 787–789

```
788 Возвращает getPointerOperand()->getType()->getPointerAddressSpace()
```

<a id="sym-1926306"></a>

## llvm::AtomicRMWInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 792 · function

```
bool llvm::AtomicRMWInst::classof(const Instruction * I)
```

AST · строки 792–794

```
793 Возвращает I->getOpcode() == Instruction::AtomicRMW
```

<a id="sym-1926307"></a>

## llvm::AtomicRMWInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 795 · function

```
bool llvm::AtomicRMWInst::classof(const Value * V)
```

AST · строки 795–797

```
796 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926308"></a>

## llvm::AtomicRMWInst::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 799 · prototype

```
void llvm::AtomicRMWInst::Init(BinOp Operation,Value * Ptr,Value * Val,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926309"></a>

## llvm::AtomicRMWInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 803 · function

```
void llvm::AtomicRMWInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 803–805

```
804 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926310"></a>

## llvm::DEFINE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 813 · function

```
llvm::DEFINE_TRANSPARENT_OPERAND_ACCESSORS(AtomicRMWInst,Value)
```

Границы Ctags · строки 813–825

```
823 Вызывает assert(Ty && "Invalid GetElementPtrInst indices for type!")
824 Возвращает Ty
```

<a id="sym-1926311"></a>

## llvm::GetElementPtrInst::GetElementPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 834 · prototype

```
llvm::GetElementPtrInst::GetElementPtrInst(const GetElementPtrInst & GEPI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926312"></a>

## llvm::GetElementPtrInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 835 · prototype

```
void llvm::GetElementPtrInst::init(Value * Ptr,ArrayRef<Value * > IdxList,const Twine & NameStr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1065](symbols-1927.md#sym-1926352) · [строка 1078](symbols-1927.md#sym-1926353)

<a id="sym-1926313"></a>

## llvm::GetElementPtrInst::GetElementPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 841 · prototype

```
llvm::GetElementPtrInst::GetElementPtrInst(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,unsigned Values,const Twine & NameStr,Instruction * InsertBefore)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926352)

Комментарий исходника

```
Constructors - Create a getelementptr instruction with a base pointer an
list of indices. The first ctor can optionally insert before an existing
instruction, the second appends the new instruction to the specified
BasicBlock.
```

<a id="sym-1926314"></a>

## llvm::GetElementPtrInst::GetElementPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 844 · prototype

```
llvm::GetElementPtrInst::GetElementPtrInst(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,unsigned Values,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926353)

<a id="sym-1926315"></a>

## llvm::GetElementPtrInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 851 · prototype

```
GetElementPtrInst * llvm::GetElementPtrInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926316"></a>

## llvm::GetElementPtrInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 854 · function

```
GetElementPtrInst * llvm::GetElementPtrInst::Create(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 854–868

```
858 Объявляет — unsigned Values = 1 + unsigned(IdxList.size());
859 Если (!PointeeType)
860   Записывает в PointeeType значение cast<PointerType>(Ptr->getType()->getScalarType())->getElementType()
862 Иначе
863   Вызывает assert( PointeeType == cast<PointerType>(Ptr->getType()->getScalarType())->getElementType())
866 Возвращает new (Values) GetElementPtrInst(PointeeType, Ptr, IdxList, Values, NameStr, InsertBefore)
```

<a id="sym-1926317"></a>

## llvm::GetElementPtrInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 869 · function

```
GetElementPtrInst * llvm::GetElementPtrInst::Create(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 869–883

```
873 Объявляет — unsigned Values = 1 + unsigned(IdxList.size());
874 Если (!PointeeType)
875   Записывает в PointeeType значение cast<PointerType>(Ptr->getType()->getScalarType())->getElementType()
877 Иначе
878   Вызывает assert( PointeeType == cast<PointerType>(Ptr->getType()->getScalarType())->getElementType())
881 Возвращает new (Values) GetElementPtrInst(PointeeType, Ptr, IdxList, Values, NameStr, InsertAtEnd)
```

<a id="sym-1926318"></a>

## llvm::GetElementPtrInst::CreateInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 887 · function

```
GetElementPtrInst * llvm::GetElementPtrInst::CreateInBounds(Value * Ptr,ArrayRef<Value * > IdxList,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Возвращает результат CreateInBounds с аргументами nullptr, Ptr, IdxList, NameStr, InsertBefore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–892

```
891 Возвращает CreateInBounds(nullptr, Ptr, IdxList, NameStr, InsertBefore)
```

<a id="sym-1926319"></a>

## llvm::GetElementPtrInst::CreateInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 894 · function

```
GetElementPtrInst * llvm::GetElementPtrInst::CreateInBounds(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 894–901

```
897 Объявляет — GetElementPtrInst *GEP = Create(PointeeType, Ptr, IdxList, NameStr, InsertBefore);
899 Вызывает GEP->setIsInBounds(true)
900 Возвращает GEP
```

<a id="sym-1926320"></a>

## llvm::GetElementPtrInst::CreateInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 902 · function

```
GetElementPtrInst * llvm::GetElementPtrInst::CreateInBounds(Value * Ptr,ArrayRef<Value * > IdxList,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Возвращает результат CreateInBounds с аргументами nullptr, Ptr, IdxList, NameStr, InsertAtEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–907

```
906 Возвращает CreateInBounds(nullptr, Ptr, IdxList, NameStr, InsertAtEnd)
```

<a id="sym-1926321"></a>

## llvm::GetElementPtrInst::CreateInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 908 · function

```
GetElementPtrInst * llvm::GetElementPtrInst::CreateInBounds(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 908–916

```
912 Объявляет — GetElementPtrInst *GEP = Create(PointeeType, Ptr, IdxList, NameStr, InsertAtEnd);
914 Вызывает GEP->setIsInBounds(true)
915 Возвращает GEP
```

<a id="sym-1926322"></a>

## llvm::GetElementPtrInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 919 · prototype

```
llvm::GetElementPtrInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926323"></a>

## llvm::GetElementPtrInst::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 922 · function

```
SequentialType * llvm::GetElementPtrInst::getType() const
```

AST · строки 922–924

```
923 Возвращает cast<SequentialType>(Instruction::getType())
```

<a id="sym-1926324"></a>

## llvm::GetElementPtrInst::getSourceElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 926 · function

```
Type * llvm::GetElementPtrInst::getSourceElementType() const
```

AST · строки 926–926

```
926 Возвращает SourceElementType
```

<a id="sym-1926325"></a>

## llvm::GetElementPtrInst::setSourceElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 928 · function

```
void llvm::GetElementPtrInst::setSourceElementType(Type * Ty)
```

Выполняет присваивание SourceElementType из Ty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 928–928

```
928 Записывает в SourceElementType значение Ty
```

<a id="sym-1926326"></a>

## llvm::GetElementPtrInst::setResultElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 929 · function

```
void llvm::GetElementPtrInst::setResultElementType(Type * Ty)
```

Выполняет присваивание ResultElementType из Ty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 929–929

```
929 Записывает в ResultElementType значение Ty
```

<a id="sym-1926327"></a>

## llvm::GetElementPtrInst::getResultElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 931 · function

```
Type * llvm::GetElementPtrInst::getResultElementType() const
```

AST · строки 931–935

```
932 Вызывает assert(ResultElementType == cast<PointerType>(getType()->getScalarType())->getElementType())
934 Возвращает ResultElementType
```

<a id="sym-1926328"></a>

## llvm::GetElementPtrInst::getAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 938 · function

```
unsigned llvm::GetElementPtrInst::getAddressSpace() const
```

Возвращает результат getPointerAddressSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–942

```
941 Возвращает getPointerAddressSpace()
```

<a id="sym-1926329"></a>

## llvm::GetElementPtrInst::getIndexedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 950 · prototype

```
Type * llvm::GetElementPtrInst::getIndexedType(Type * Ty,ArrayRef<Value * > IdxList)
```

Комментарий исходника

```
getIndexedType - Returns the type of the element that would be loaded with
a load instruction with the specified parameters.

Null is returned if the indices are invalid for the specified
pointer type.
```

<a id="sym-1926330"></a>

## llvm::GetElementPtrInst::getIndexedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 951 · prototype

```
Type * llvm::GetElementPtrInst::getIndexedType(Type * Ty,ArrayRef<Constant * > IdxList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926331"></a>

## llvm::GetElementPtrInst::getIndexedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 952 · prototype

```
Type * llvm::GetElementPtrInst::getIndexedType(Type * Ty,ArrayRef<uint64_t> IdxList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926332"></a>

## llvm::GetElementPtrInst::idx_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 954 · function

```
op_iterator llvm::GetElementPtrInst::idx_begin()
```

AST · строки 954–954

```
954 Возвращает op_begin()+1
```

<a id="sym-1926333"></a>

## llvm::GetElementPtrInst::idx_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 955 · function

```
const_op_iterator llvm::GetElementPtrInst::idx_begin() const
```

AST · строки 955–955

```
955 Возвращает op_begin()+1
```

<a id="sym-1926334"></a>

## llvm::GetElementPtrInst::idx_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 956 · function

```
op_iterator llvm::GetElementPtrInst::idx_end()
```

Возвращает результат op_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–956

```
956 Возвращает op_end()
```

<a id="sym-1926335"></a>

## llvm::GetElementPtrInst::idx_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 957 · function

```
const_op_iterator llvm::GetElementPtrInst::idx_end() const
```

Возвращает результат op_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–957

```
957 Возвращает op_end()
```

<a id="sym-1926336"></a>

## llvm::GetElementPtrInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 959 · function

```
Value * llvm::GetElementPtrInst::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 959–961

```
960 Возвращает getOperand(0)
```

<a id="sym-1926337"></a>

## llvm::GetElementPtrInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 962 · function

```
const Value * llvm::GetElementPtrInst::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–964

```
963 Возвращает getOperand(0)
```

<a id="sym-1926338"></a>

## llvm::GetElementPtrInst::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 965 · function

```
unsigned llvm::GetElementPtrInst::getPointerOperandIndex()
```

AST · строки 965–967

```
966 Возвращает 0U
```

<a id="sym-1926339"></a>

## llvm::GetElementPtrInst::getPointerOperandType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 971 · function

```
Type * llvm::GetElementPtrInst::getPointerOperandType() const
```

AST · строки 971–973

```
972 Возвращает getPointerOperand()->getType()
```

<a id="sym-1926340"></a>

## llvm::GetElementPtrInst::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 976 · function

```
unsigned llvm::GetElementPtrInst::getPointerAddressSpace() const
```

AST · строки 976–978

```
977 Возвращает getPointerOperandType()->getPointerAddressSpace()
```

<a id="sym-1926341"></a>

## llvm::GetElementPtrInst::getGEPReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 982 · function

```
Type * llvm::GetElementPtrInst::getGEPReturnType(Value * Ptr,ArrayRef<Value * > IdxList)
```

AST · строки 982–986

```
983 Возвращает getGEPReturnType( cast<PointerType>(Ptr->getType()->getScalarType())->getElementType(), Ptr, IdxList)
```

<a id="sym-1926342"></a>

## llvm::GetElementPtrInst::getGEPReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 987 · function

```
Type * llvm::GetElementPtrInst::getGEPReturnType(Type * ElTy,Value * Ptr,ArrayRef<Value * > IdxList)
```

AST · строки 987–1003

```
989 Объявляет — Type *PtrTy = PointerType::get(checkGEPType(getIndexedType(ElTy, IdxList)), Ptr->getType()->getPointerAddressSpace());
992 Если (Ptr->getType()->isVectorTy())
993   Объявляет — unsigned NumElem = Ptr->getType()->getVectorNumElements();
994   Возвращает VectorType::get(PtrTy, NumElem)
996 Перебор — for (Value *Index : IdxList)
997   Если (Index->getType()->isVectorTy())
998     Объявляет — unsigned NumElem = Index->getType()->getVectorNumElements();
999     Возвращает VectorType::get(PtrTy, NumElem)
1002 Возвращает PtrTy
```

<a id="sym-1926343"></a>

## llvm::GetElementPtrInst::getNumIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1005 · function

```
unsigned llvm::GetElementPtrInst::getNumIndices() const
```

AST · строки 1005–1007

```
1006 Возвращает getNumOperands() - 1
```

<a id="sym-1926344"></a>

## llvm::GetElementPtrInst::hasIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1009 · function

```
bool llvm::GetElementPtrInst::hasIndices() const
```

AST · строки 1009–1011

```
1010 Возвращает getNumOperands() > 1
```

<a id="sym-1926345"></a>

## llvm::GetElementPtrInst::hasAllZeroIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1016 · prototype

```
bool llvm::GetElementPtrInst::hasAllZeroIndices() const
```

Комментарий исходника

```
hasAllZeroIndices - Return true if all of the indices of this GEP are
zeros.  If so, the result pointer and the first operand have the same
value, just potentially different types.
```

<a id="sym-1926346"></a>

## llvm::GetElementPtrInst::hasAllConstantIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1021 · prototype

```
bool llvm::GetElementPtrInst::hasAllConstantIndices() const
```

Комментарий исходника

```
hasAllConstantIndices - Return true if all of the indices of this GEP are
constant integers.  If so, the result pointer and the first operand have
a constant offset between them.
```

<a id="sym-1926347"></a>

## llvm::GetElementPtrInst::setIsInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1025 · prototype

```
void llvm::GetElementPtrInst::setIsInBounds(bool b=true)
```

Комментарий исходника

```
setIsInBounds - Set or clear the inbounds flag on this GEP instruction.
See LangRef.html for the meaning of inbounds on a getelementptr.
```

<a id="sym-1926348"></a>

## llvm::GetElementPtrInst::isInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1028 · prototype

```
bool llvm::GetElementPtrInst::isInBounds() const
```

Комментарий исходника

```
isInBounds - Determine whether the GEP has the inbounds flag.
```

<a id="sym-1926349"></a>

## llvm::GetElementPtrInst::accumulateConstantOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1038 · prototype

```
bool llvm::GetElementPtrInst::accumulateConstantOffset(const DataLayout & DL,APInt & Offset) const
```

Комментарий исходника

```
\brief Accumulate the constant address offset of this GEP if possible.

This routine accepts an APInt into which it will accumulate the constant
offset of this GEP if the GEP is in fact constant. If the GEP is not
all-constant, it returns false and the value of the offset APInt is
undefined (it is *not* preserved!). The APInt passed into this routine
must be at least as wide as the IntPtr type for the address space of
the base GEP pointer.
```

<a id="sym-1926350"></a>

## llvm::GetElementPtrInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1041 · function

```
bool llvm::GetElementPtrInst::classof(const Instruction * I)
```

AST · строки 1041–1043

```
1042 Возвращает (I->getOpcode() == Instruction::GetElementPtr)
```

<a id="sym-1926351"></a>

## llvm::GetElementPtrInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1044 · function

```
bool llvm::GetElementPtrInst::classof(const Value * V)
```

AST · строки 1044–1046

```
1045 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926352"></a>

## llvm::GetElementPtrInst::GetElementPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1054 · function

```
llvm::GetElementPtrInst::GetElementPtrInst(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,unsigned Values,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 1054–1066

```
1058 Инициализирует — : Instruction(getGEPReturnType(PointeeType, Ptr, IdxList), GetElementPtr, OperandTraits<GetElementPtrInst>::op_end(this) - Values, Values, InsertBefore), SourceElementType(PointeeType), ResultElementType(getIndexedType(PointeeType, IdxList))
1063 Вызывает assert(ResultElementType == cast<PointerType>(getType()->getScalarType())->getElementType())
1065 Вызывает init(Ptr, IdxList, NameStr)
```

<a id="sym-1926353"></a>

## llvm::GetElementPtrInst::GetElementPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1067 · function

```
llvm::GetElementPtrInst::GetElementPtrInst(Type * PointeeType,Value * Ptr,ArrayRef<Value * > IdxList,unsigned Values,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1067–1079

```
1071 Инициализирует — : Instruction(getGEPReturnType(PointeeType, Ptr, IdxList), GetElementPtr, OperandTraits<GetElementPtrInst>::op_end(this) - Values, Values, InsertAtEnd), SourceElementType(PointeeType), ResultElementType(getIndexedType(PointeeType, IdxList))
1076 Вызывает assert(ResultElementType == cast<PointerType>(getType()->getScalarType())->getElementType())
1078 Вызывает init(Ptr, IdxList, NameStr)
```

<a id="sym-1926354"></a>

## llvm::ICmpInst::AssertOK

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1094 · function

```
void llvm::ICmpInst::AssertOK()
```

AST · строки 1094–1104

```
1095 Вызывает assert(getPredicate() >= CmpInst::FIRST_ICMP_PREDICATE && getPredicate() <= CmpInst::LAST_ICMP_PREDICATE && "Invalid ICmp predicate value")
1098 Вызывает assert(getOperand(0)->getType() == getOperand(1)->getType() && "Both operands to ICmp instruction are not of the same type!")
1101 Вызывает assert((getOperand(0)->getType()->isIntOrIntVectorTy() || getOperand(0)->getType()->isPtrOrPtrVectorTy()) && "Invalid operand types for ICmp instruction")
```

<a id="sym-1926355"></a>

## llvm::ICmpInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1110 · prototype

```
ICmpInst * llvm::ICmpInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical ICmpInst
```

<a id="sym-1926356"></a>

## llvm::ICmpInst::ICmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1114 · function

```
llvm::ICmpInst::ICmpInst(Instruction * InsertBefore,Predicate pred,Value * LHS,Value * RHS,const Twine & NameStr="")
```

AST · строки 1114–1126

```
1120 Инициализирует — : CmpInst(makeCmpResultType(LHS->getType()), Instruction::ICmp, pred, LHS, RHS, NameStr, InsertBefore)
1123 Ветка препроцессора — #ifndef NDEBUG
1124   Вызывает AssertOK()
```

<a id="sym-1926357"></a>

## llvm::ICmpInst::ICmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1129 · function

```
llvm::ICmpInst::ICmpInst(BasicBlock & InsertAtEnd,Predicate pred,Value * LHS,Value * RHS,const Twine & NameStr="")
```

AST · строки 1129–1141

```
1135 Инициализирует — : CmpInst(makeCmpResultType(LHS->getType()), Instruction::ICmp, pred, LHS, RHS, NameStr, &InsertAtEnd)
1138 Ветка препроцессора — #ifndef NDEBUG
1139   Вызывает AssertOK()
```

<a id="sym-1926358"></a>

## llvm::ICmpInst::ICmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1144 · function

```
llvm::ICmpInst::ICmpInst(Predicate pred,Value * LHS,Value * RHS,const Twine & NameStr="")
```

AST · строки 1144–1154

```
1149 Инициализирует — : CmpInst(makeCmpResultType(LHS->getType()), Instruction::ICmp, pred, LHS, RHS, NameStr)
1151 Ветка препроцессора — #ifndef NDEBUG
1152   Вызывает AssertOK()
```

<a id="sym-1926359"></a>

## llvm::ICmpInst::getSignedPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1160 · function

```
Predicate llvm::ICmpInst::getSignedPredicate() const
```

AST · строки 1160–1162

```
1161 Возвращает getSignedPredicate(getPredicate())
```

<a id="sym-1926360"></a>

## llvm::ICmpInst::getSignedPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1166 · prototype

```
Predicate llvm::ICmpInst::getSignedPredicate(Predicate pred)
```

Комментарий исходника

```
This is a static version that you can use without an instruction.
\brief Return the signed version of the predicate.
```

<a id="sym-1926361"></a>

## llvm::ICmpInst::getUnsignedPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1172 · function

```
Predicate llvm::ICmpInst::getUnsignedPredicate() const
```

AST · строки 1172–1174

```
1173 Возвращает getUnsignedPredicate(getPredicate())
```

<a id="sym-1926362"></a>

## llvm::ICmpInst::getUnsignedPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1178 · prototype

```
Predicate llvm::ICmpInst::getUnsignedPredicate(Predicate pred)
```

Комментарий исходника

```
This is a static version that you can use without an instruction.
\brief Return the unsigned version of the predicate.
```

<a id="sym-1926363"></a>

## llvm::ICmpInst::isEquality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1182 · function

```
bool llvm::ICmpInst::isEquality(Predicate P)
```

AST · строки 1182–1184

```
1183 Возвращает P == ICMP_EQ || P == ICMP_NE
```

<a id="sym-1926364"></a>

## llvm::ICmpInst::isEquality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1188 · function

```
bool llvm::ICmpInst::isEquality() const
```

AST · строки 1188–1190

```
1189 Возвращает isEquality(getPredicate())
```

<a id="sym-1926365"></a>

## llvm::ICmpInst::isCommutative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1194 · function

```
bool llvm::ICmpInst::isCommutative() const
```

Возвращает результат isEquality без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1194–1194

```
1194 Возвращает isEquality()
```

<a id="sym-1926366"></a>

## llvm::ICmpInst::isRelational

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1198 · function

```
bool llvm::ICmpInst::isRelational() const
```

AST · строки 1198–1200

```
1199 Возвращает !isEquality()
```

<a id="sym-1926367"></a>

## llvm::ICmpInst::isRelational

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1204 · function

```
bool llvm::ICmpInst::isRelational(Predicate P)
```

AST · строки 1204–1206

```
1205 Возвращает !isEquality(P)
```

<a id="sym-1926368"></a>

## llvm::ICmpInst::makeConstantRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1210 · prototype

```
ConstantRange llvm::ICmpInst::makeConstantRange(Predicate pred,const APInt & C)
```

Комментарий исходника

```
Initialize a set of values that all satisfy the predicate with C.
\brief Make a ConstantRange for a relation with a constant value.
```

<a id="sym-1926369"></a>

## llvm::ICmpInst::swapOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1217 · function

```
void llvm::ICmpInst::swapOperands()
```

AST · строки 1217–1220

```
1218 Вызывает setPredicate(getSwappedPredicate())
1219 Вызывает Op<0>().swap(Op<1>())
```

<a id="sym-1926370"></a>

## llvm::ICmpInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1223 · function

```
bool llvm::ICmpInst::classof(const Instruction * I)
```

AST · строки 1223–1225

```
1224 Возвращает I->getOpcode() == Instruction::ICmp
```

<a id="sym-1926371"></a>

## llvm::ICmpInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1226 · function

```
bool llvm::ICmpInst::classof(const Value * V)
```

AST · строки 1226–1228

```
1227 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926372"></a>

## llvm::FCmpInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1245 · prototype

```
FCmpInst * llvm::FCmpInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical FCmpInst
```

<a id="sym-1926373"></a>

## llvm::FCmpInst::FCmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1249 · function

```
llvm::FCmpInst::FCmpInst(Instruction * InsertBefore,Predicate pred,Value * LHS,Value * RHS,const Twine & NameStr="")
```

AST · строки 1249–1265

```
1255 Инициализирует — : CmpInst(makeCmpResultType(LHS->getType()), Instruction::FCmp, pred, LHS, RHS, NameStr, InsertBefore)
1258 Вызывает assert(pred <= FCmpInst::LAST_FCMP_PREDICATE && "Invalid FCmp predicate value")
1260 Вызывает assert(getOperand(0)->getType() == getOperand(1)->getType() && "Both operands to FCmp instruction are not of the same type!")
1263 Вызывает assert(getOperand(0)->getType()->isFPOrFPVectorTy() && "Invalid operand types for FCmp instruction")
```

<a id="sym-1926374"></a>

## llvm::FCmpInst::FCmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1268 · function

```
llvm::FCmpInst::FCmpInst(BasicBlock & InsertAtEnd,Predicate pred,Value * LHS,Value * RHS,const Twine & NameStr="")
```

AST · строки 1268–1284

```
1274 Инициализирует — : CmpInst(makeCmpResultType(LHS->getType()), Instruction::FCmp, pred, LHS, RHS, NameStr, &InsertAtEnd)
1277 Вызывает assert(pred <= FCmpInst::LAST_FCMP_PREDICATE && "Invalid FCmp predicate value")
1279 Вызывает assert(getOperand(0)->getType() == getOperand(1)->getType() && "Both operands to FCmp instruction are not of the same type!")
1282 Вызывает assert(getOperand(0)->getType()->isFPOrFPVectorTy() && "Invalid operand types for FCmp instruction")
```

<a id="sym-1926375"></a>

## llvm::FCmpInst::FCmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1287 · function

```
llvm::FCmpInst::FCmpInst(Predicate pred,Value * LHS,Value * RHS,const Twine & NameStr="")
```

AST · строки 1287–1301

```
1292 Инициализирует — : CmpInst(makeCmpResultType(LHS->getType()), Instruction::FCmp, pred, LHS, RHS, NameStr)
1294 Вызывает assert(pred <= FCmpInst::LAST_FCMP_PREDICATE && "Invalid FCmp predicate value")
1296 Вызывает assert(getOperand(0)->getType() == getOperand(1)->getType() && "Both operands to FCmp instruction are not of the same type!")
1299 Вызывает assert(getOperand(0)->getType()->isFPOrFPVectorTy() && "Invalid operand types for FCmp instruction")
```

<a id="sym-1926376"></a>

## llvm::FCmpInst::isEquality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1305 · function

```
bool llvm::FCmpInst::isEquality(Predicate Pred)
```

AST · строки 1305–1308

```
1306 Возвращает Pred == FCMP_OEQ || Pred == FCMP_ONE || Pred == FCMP_UEQ || Pred == FCMP_UNE
```

<a id="sym-1926377"></a>

## llvm::FCmpInst::isEquality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1312 · function

```
bool llvm::FCmpInst::isEquality() const
```

AST · строки 1312–1312

```
1312 Возвращает isEquality(getPredicate())
```

<a id="sym-1926378"></a>

## llvm::FCmpInst::isCommutative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1316 · function

```
bool llvm::FCmpInst::isCommutative() const
```

AST · строки 1316–1322

```
1317 Возвращает isEquality() || getPredicate() == FCMP_FALSE || getPredicate() == FCMP_TRUE || getPredicate() == FCMP_ORD || getPredicate() == FCMP_UNO
```

<a id="sym-1926379"></a>

## llvm::FCmpInst::isRelational

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1326 · function

```
bool llvm::FCmpInst::isRelational() const
```

AST · строки 1326–1326

```
1326 Возвращает !isEquality()
```

<a id="sym-1926380"></a>

## llvm::FCmpInst::swapOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1333 · function

```
void llvm::FCmpInst::swapOperands()
```

AST · строки 1333–1336

```
1334 Вызывает setPredicate(getSwappedPredicate())
1335 Вызывает Op<0>().swap(Op<1>())
```

<a id="sym-1926381"></a>

## llvm::FCmpInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1339 · function

```
bool llvm::FCmpInst::classof(const Instruction * I)
```

AST · строки 1339–1341

```
1340 Возвращает I->getOpcode() == Instruction::FCmp
```

<a id="sym-1926382"></a>

## llvm::FCmpInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1342 · function

```
bool llvm::FCmpInst::classof(const Value * V)
```

AST · строки 1342–1344

```
1343 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926383"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1356 · prototype

```
llvm::CallInst::CallInst(const CallInst & CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926384"></a>

## llvm::CallInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1357 · function

```
void llvm::CallInst::init(Value * Func,ArrayRef<Value * > Args,const Twine & NameStr)
```

AST · строки 1357–1361

```
1358 Вызывает init(cast<FunctionType>( cast<PointerType>(Func->getType())->getElementType()), Func, Args, NameStr)
```

<a id="sym-1926385"></a>

## llvm::CallInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1362 · prototype

```
void llvm::CallInst::init(FunctionType * FTy,Value * Func,ArrayRef<Value * > Args,const Twine & NameStr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1703](symbols-1927.md#sym-1926461) · [строка 1711](symbols-1927.md#sym-1926462)

<a id="sym-1926386"></a>

## llvm::CallInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1364 · prototype

```
void llvm::CallInst::init(Value * Func,const Twine & NameStr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1703](symbols-1927.md#sym-1926461) · [строка 1711](symbols-1927.md#sym-1926462)

<a id="sym-1926387"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1368 · prototype

```
llvm::CallInst::CallInst(FunctionType * Ty,Value * Func,ArrayRef<Value * > Args,const Twine & NameStr,Instruction * InsertBefore)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926462)

Комментарий исходника

```
Construct a CallInst given a range of arguments.
\brief Construct a CallInst from a range of arguments
```

<a id="sym-1926388"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1370 · function

```
llvm::CallInst::CallInst(Value * Func,ArrayRef<Value * > Args,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 1370–1374

```
1372 Инициализирует — : CallInst(cast<FunctionType>( cast<PointerType>(Func->getType())->getElementType()), Func, Args, NameStr, InsertBefore)
1374 Пустое тело функции.
```

<a id="sym-1926389"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1378 · prototype

```
llvm::CallInst::CallInst(Value * Func,ArrayRef<Value * > Args,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926461)

Комментарий исходника

```
Construct a CallInst given a range of arguments.
\brief Construct a CallInst from a range of arguments
```

<a id="sym-1926390"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1381 · prototype

```
llvm::CallInst::CallInst(Value * F,const Twine & NameStr,Instruction * InsertBefore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926391"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1383 · prototype

```
llvm::CallInst::CallInst(Value * F,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926392"></a>

## llvm::CallInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1387 · prototype

```
CallInst * llvm::CallInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926393"></a>

## llvm::CallInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1390 · function

```
CallInst * llvm::CallInst::Create(Value * Func,ArrayRef<Value * > Args,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 1390–1397

```
1394 Возвращает Create(cast<FunctionType>( cast<PointerType>(Func->getType())->getElementType()), Func, Args, NameStr, InsertBefore)
```

<a id="sym-1926394"></a>

## llvm::CallInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1398 · function

```
CallInst * llvm::CallInst::Create(FunctionType * Ty,Value * Func,ArrayRef<Value * > Args,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 1398–1403

```
1401 Возвращает new (unsigned(Args.size() + 1)) CallInst(Ty, Func, Args, NameStr, InsertBefore)
```

<a id="sym-1926395"></a>

## llvm::CallInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1404 · function

```
CallInst * llvm::CallInst::Create(Value * Func,ArrayRef<Value * > Args,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1404–1409

```
1407 Возвращает new(unsigned(Args.size() + 1)) CallInst(Func, Args, NameStr, InsertAtEnd)
```

<a id="sym-1926396"></a>

## llvm::CallInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1410 · function

```
CallInst * llvm::CallInst::Create(Value * F,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 1410–1413

```
1412 Возвращает new(1) CallInst(F, NameStr, InsertBefore)
```

<a id="sym-1926397"></a>

## llvm::CallInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1414 · function

```
CallInst * llvm::CallInst::Create(Value * F,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1414–1417

```
1416 Возвращает new(1) CallInst(F, NameStr, InsertAtEnd)
```

<a id="sym-1926398"></a>

## llvm::CallInst::CreateMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1424 · prototype

```
Instruction * llvm::CallInst::CreateMalloc(Instruction * InsertBefore,Type * IntPtrTy,Type * AllocTy,Value * AllocSize,Value * ArraySize=nullptr,Function * MallocF=nullptr,const Twine & Name="")
```

Комментарий исходника

```
CreateMalloc - Generate the IR for a call to malloc:
1. Compute the malloc call's argument as the specified type's size,
possibly multiplied by the array size if the array size is not
constant 1.
2. Call malloc with that argument.
3. Bitcast the result of the malloc call to the specified type.
```

<a id="sym-1926399"></a>

## llvm::CallInst::CreateMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1429 · prototype

```
Instruction * llvm::CallInst::CreateMalloc(BasicBlock * InsertAtEnd,Type * IntPtrTy,Type * AllocTy,Value * AllocSize,Value * ArraySize=nullptr,Function * MallocF=nullptr,const Twine & Name="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1926400"></a>

## llvm::CallInst::CreateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1435 · prototype

```
Instruction * llvm::CallInst::CreateFree(Value * Source,Instruction * InsertBefore)
```

Комментарий исходника

```
CreateFree - Generate the IR for a call to the builtin free function.
```

<a id="sym-1926401"></a>

## llvm::CallInst::CreateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1436 · prototype

```
Instruction * llvm::CallInst::CreateFree(Value * Source,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926402"></a>

## llvm::CallInst::getFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1440 · function

```
FunctionType * llvm::CallInst::getFunctionType() const
```

AST · строки 1440–1440

```
1440 Возвращает FTy
```

<a id="sym-1926403"></a>

## llvm::CallInst::mutateFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1442 · function

```
void llvm::CallInst::mutateFunctionType(FunctionType * FTy)
```

AST · строки 1442–1445

```
1443 Вызывает mutateType(FTy->getReturnType())
1444 Записывает в this->FTy значение FTy
```

<a id="sym-1926404"></a>

## llvm::CallInst::getTailCallKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1449 · function

```
TailCallKind llvm::CallInst::getTailCallKind() const
```

AST · строки 1449–1451

```
1450 Возвращает TailCallKind(getSubclassDataFromInstruction() & 3)
```

<a id="sym-1926405"></a>

## llvm::CallInst::isTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1452 · function

```
bool llvm::CallInst::isTailCall() const
```

AST · строки 1452–1454

```
1453 Возвращает (getSubclassDataFromInstruction() & 3) != TCK_None
```

<a id="sym-1926406"></a>

## llvm::CallInst::isMustTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1455 · function

```
bool llvm::CallInst::isMustTailCall() const
```

AST · строки 1455–1457

```
1456 Возвращает (getSubclassDataFromInstruction() & 3) == TCK_MustTail
```

<a id="sym-1926407"></a>

## llvm::CallInst::setTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1458 · function

```
void llvm::CallInst::setTailCall(bool isTC=true)
```

AST · строки 1458–1461

```
1459 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~3) | unsigned(isTC ? TCK_Tail : TCK_None))
```

<a id="sym-1926408"></a>

## llvm::CallInst::setTailCallKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1462 · function

```
void llvm::CallInst::setTailCallKind(TailCallKind TCK)
```

AST · строки 1462–1465

```
1463 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~3) | unsigned(TCK))
```

<a id="sym-1926409"></a>

## llvm::CallInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1468 · prototype

```
llvm::CallInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1926410"></a>

## llvm::CallInst::getNumArgOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1472 · function

```
unsigned llvm::CallInst::getNumArgOperands() const
```

AST · строки 1472–1472

```
1472 Возвращает getNumOperands() - 1
```

<a id="sym-1926411"></a>

## llvm::CallInst::getArgOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1476 · function

```
Value * llvm::CallInst::getArgOperand(unsigned i) const
```

Возвращает результат getOperand с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1476–1476

```
1476 Возвращает getOperand(i)
```

<a id="sym-1926412"></a>

## llvm::CallInst::setArgOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1477 · function

```
void llvm::CallInst::setArgOperand(unsigned i,Value * v)
```

Передаёт управление setOperand с аргументами i, v. Сам вызов записан как отдельная инструкция.

AST · строки 1477–1477

```
1477 Вызывает setOperand(i, v)
```

<a id="sym-1926413"></a>

## llvm::CallInst::arg_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1480 · function

```
iterator_range<op_iterator> llvm::CallInst::arg_operands()
```

AST · строки 1480–1484

```
1483 Возвращает iterator_range<op_iterator>(op_begin(), op_end() - 1)
```

<a id="sym-1926414"></a>

## llvm::CallInst::arg_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1487 · function

```
iterator_range<const_op_iterator> llvm::CallInst::arg_operands() const
```

AST · строки 1487–1489

```
1488 Возвращает iterator_range<const_op_iterator>(op_begin(), op_end() - 1)
```

<a id="sym-1926415"></a>

## llvm::CallInst::getArgOperandUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1492 · function

```
const Use & llvm::CallInst::getArgOperandUse(unsigned i) const
```

Возвращает результат getOperandUse с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1492–1492

```
1492 Возвращает getOperandUse(i)
```

<a id="sym-1926416"></a>

## llvm::CallInst::getArgOperandUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1493 · function

```
Use & llvm::CallInst::getArgOperandUse(unsigned i)
```

Возвращает результат getOperandUse с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1493–1493

```
1493 Возвращает getOperandUse(i)
```

<a id="sym-1926417"></a>

## llvm::CallInst::getCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1497 · function

```
CallingConv::ID llvm::CallInst::getCallingConv() const
```

AST · строки 1497–1499

```
1498 Возвращает static_cast<CallingConv::ID>(getSubclassDataFromInstruction() >> 2)
```

<a id="sym-1926418"></a>

## llvm::CallInst::setCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1500 · function

```
void llvm::CallInst::setCallingConv(CallingConv::ID CC)
```

AST · строки 1500–1503

```
1501 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & 3) | (static_cast<unsigned>(CC) << 2))
```

<a id="sym-1926419"></a>

## llvm::CallInst::getAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1507 · function

```
const AttributeSet & llvm::CallInst::getAttributes() const
```

Границы Ctags · строки 1507–1507

```
1507 Возвращает AttributeList
```

<a id="sym-1926420"></a>

## llvm::CallInst::setAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1511 · function

```
void llvm::CallInst::setAttributes(const AttributeSet & Attrs)
```

Выполняет присваивание AttributeList из Attrs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1511–1511

```
1511 Записывает в AttributeList значение Attrs
```

<a id="sym-1926421"></a>

## llvm::CallInst::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1514 · prototype

```
void llvm::CallInst::addAttribute(unsigned i,Attribute::AttrKind attr)
```

Комментарий исходника

```
addAttribute - adds the attribute to the list of attributes.
```

<a id="sym-1926422"></a>

## llvm::CallInst::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1517 · prototype

```
void llvm::CallInst::addAttribute(unsigned i,StringRef Kind,StringRef Value)
```

Комментарий исходника

```
addAttribute - adds the attribute to the list of attributes.
```

<a id="sym-1926423"></a>

## llvm::CallInst::removeAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1520 · prototype

```
void llvm::CallInst::removeAttribute(unsigned i,Attribute attr)
```

Комментарий исходника

```
removeAttribute - removes the attribute from the list of attributes.
```

<a id="sym-1926424"></a>

## llvm::CallInst::addDereferenceableAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1523 · prototype

```
void llvm::CallInst::addDereferenceableAttr(unsigned i,uint64_t Bytes)
```

Комментарий исходника

```
\brief adds the dereferenceable attribute to the list of attributes.
```

<a id="sym-1926425"></a>

## llvm::CallInst::addDereferenceableOrNullAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1527 · prototype

```
void llvm::CallInst::addDereferenceableOrNullAttr(unsigned i,uint64_t Bytes)
```

Комментарий исходника

```
\brief adds the dereferenceable_or_null attribute to the list of
attributes.
```

<a id="sym-1926426"></a>

## llvm::CallInst::hasFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1530 · function

```
bool llvm::CallInst::hasFnAttr(Attribute::AttrKind A) const
```

AST · строки 1530–1534

```
1531 Вызывает assert(A != Attribute::NoBuiltin && "Use CallInst::isNoBuiltin() to check for Attribute::NoBuiltin")
1533 Возвращает hasFnAttrImpl(A)
```

<a id="sym-1926427"></a>

## llvm::CallInst::hasFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1537 · function

```
bool llvm::CallInst::hasFnAttr(StringRef A) const
```

Возвращает результат hasFnAttrImpl с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1537–1539

```
1538 Возвращает hasFnAttrImpl(A)
```

<a id="sym-1926428"></a>

## llvm::CallInst::paramHasAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1542 · prototype

```
bool llvm::CallInst::paramHasAttr(unsigned i,Attribute::AttrKind A) const
```

Комментарий исходника

```
\brief Determine whether the call or the callee has the given attributes.
```

<a id="sym-1926429"></a>

## llvm::CallInst::getParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1545 · function

```
unsigned llvm::CallInst::getParamAlignment(unsigned i) const
```

Возвращает результат AttributeList.getParamAlignment с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1545–1547

```
1546 Возвращает AttributeList.getParamAlignment(i)
```

<a id="sym-1926430"></a>

## llvm::CallInst::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1551 · function

```
uint64_t llvm::CallInst::getDereferenceableBytes(unsigned i) const
```

Возвращает результат AttributeList.getDereferenceableBytes с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1551–1553

```
1552 Возвращает AttributeList.getDereferenceableBytes(i)
```

<a id="sym-1926431"></a>

## llvm::CallInst::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1557 · function

```
uint64_t llvm::CallInst::getDereferenceableOrNullBytes(unsigned i) const
```

Возвращает результат AttributeList.getDereferenceableOrNullBytes с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1557–1559

```
1558 Возвращает AttributeList.getDereferenceableOrNullBytes(i)
```

<a id="sym-1926432"></a>

## llvm::CallInst::isNoBuiltin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1563 · function

```
bool llvm::CallInst::isNoBuiltin() const
```

AST · строки 1563–1566

```
1564 Возвращает hasFnAttrImpl(Attribute::NoBuiltin) && !hasFnAttrImpl(Attribute::Builtin)
```

<a id="sym-1926433"></a>

## llvm::CallInst::isNoInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1569 · function

```
bool llvm::CallInst::isNoInline() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoInline. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1569–1569

```
1569 Возвращает hasFnAttr(Attribute::NoInline)
```

<a id="sym-1926434"></a>

## llvm::CallInst::setIsNoInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1570 · function

```
void llvm::CallInst::setIsNoInline()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoInline. Сам вызов записан как отдельная инструкция.

AST · строки 1570–1572

```
1571 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoInline)
```

<a id="sym-1926435"></a>

## llvm::CallInst::canReturnTwice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1575 · function

```
bool llvm::CallInst::canReturnTwice() const
```

Возвращает результат hasFnAttr с аргументами Attribute::ReturnsTwice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1575–1577

```
1576 Возвращает hasFnAttr(Attribute::ReturnsTwice)
```

<a id="sym-1926436"></a>

## llvm::CallInst::setCanReturnTwice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1578 · function

```
void llvm::CallInst::setCanReturnTwice()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ReturnsTwice. Сам вызов записан как отдельная инструкция.

AST · строки 1578–1580

```
1579 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::ReturnsTwice)
```

<a id="sym-1926437"></a>

## llvm::CallInst::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1583 · function

```
bool llvm::CallInst::doesNotAccessMemory() const
```

Возвращает результат hasFnAttr с аргументами Attribute::ReadNone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1583–1585

```
1584 Возвращает hasFnAttr(Attribute::ReadNone)
```

<a id="sym-1926438"></a>

## llvm::CallInst::setDoesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1586 · function

```
void llvm::CallInst::setDoesNotAccessMemory()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ReadNone. Сам вызов записан как отдельная инструкция.

AST · строки 1586–1588

```
1587 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::ReadNone)
```

<a id="sym-1926439"></a>

## llvm::CallInst::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1591 · function

```
bool llvm::CallInst::onlyReadsMemory() const
```

AST · строки 1591–1593

```
1592 Возвращает doesNotAccessMemory() || hasFnAttr(Attribute::ReadOnly)
```

<a id="sym-1926440"></a>

## llvm::CallInst::setOnlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1594 · function

```
void llvm::CallInst::setOnlyReadsMemory()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1594–1596

```
1595 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::ReadOnly)
```

<a id="sym-1926441"></a>

## llvm::CallInst::onlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1600 · function

```
bool llvm::CallInst::onlyAccessesArgMemory() const
```

Возвращает результат hasFnAttr с аргументами Attribute::ArgMemOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1600–1602

```
1601 Возвращает hasFnAttr(Attribute::ArgMemOnly)
```

<a id="sym-1926442"></a>

## llvm::CallInst::setOnlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1603 · function

```
void llvm::CallInst::setOnlyAccessesArgMemory()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ArgMemOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1603–1605

```
1604 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::ArgMemOnly)
```

<a id="sym-1926443"></a>

## llvm::CallInst::doesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1608 · function

```
bool llvm::CallInst::doesNotReturn() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoReturn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1608–1608

```
1608 Возвращает hasFnAttr(Attribute::NoReturn)
```

<a id="sym-1926444"></a>

## llvm::CallInst::setDoesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1609 · function

```
void llvm::CallInst::setDoesNotReturn()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoReturn. Сам вызов записан как отдельная инструкция.

AST · строки 1609–1611

```
1610 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoReturn)
```

<a id="sym-1926445"></a>

## llvm::CallInst::doesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1614 · function

```
bool llvm::CallInst::doesNotThrow() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoUnwind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1614–1614

```
1614 Возвращает hasFnAttr(Attribute::NoUnwind)
```

<a id="sym-1926446"></a>

## llvm::CallInst::setDoesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1615 · function

```
void llvm::CallInst::setDoesNotThrow()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoUnwind. Сам вызов записан как отдельная инструкция.

AST · строки 1615–1617

```
1616 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoUnwind)
```

<a id="sym-1926447"></a>

## llvm::CallInst::cannotDuplicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1620 · function

```
bool llvm::CallInst::cannotDuplicate() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoDuplicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1620–1620

```
1620 Возвращает hasFnAttr(Attribute::NoDuplicate)
```

<a id="sym-1926448"></a>

## llvm::CallInst::setCannotDuplicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1621 · function

```
void llvm::CallInst::setCannotDuplicate()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoDuplicate. Сам вызов записан как отдельная инструкция.

AST · строки 1621–1623

```
1622 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoDuplicate)
```

<a id="sym-1926449"></a>

## llvm::CallInst::hasStructRetAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1627 · function

```
bool llvm::CallInst::hasStructRetAttr() const
```

Возвращает результат paramHasAttr с аргументами 1, Attribute::StructRet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1627–1630

```
1629 Возвращает paramHasAttr(1, Attribute::StructRet)
```

<a id="sym-1926450"></a>

## llvm::CallInst::hasByValArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1633 · function

```
bool llvm::CallInst::hasByValArgument() const
```

Возвращает результат AttributeList.hasAttrSomewhere с аргументами Attribute::ByVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1633–1635

```
1634 Возвращает AttributeList.hasAttrSomewhere(Attribute::ByVal)
```

<a id="sym-1926451"></a>

## llvm::CallInst::getCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1640 · function

```
Function * llvm::CallInst::getCalledFunction() const
```

AST · строки 1640–1642

```
1641 Возвращает dyn_cast<Function>(Op<-1>())
```

<a id="sym-1926452"></a>

## llvm::CallInst::getCalledValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1646 · function

```
const Value * llvm::CallInst::getCalledValue() const
```

AST · строки 1646–1646

```
1646 Возвращает Op<-1>()
```

<a id="sym-1926453"></a>

## llvm::CallInst::getCalledValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1647 · function

```
Value * llvm::CallInst::getCalledValue()
```

AST · строки 1647–1647

```
1647 Возвращает Op<-1>()
```

<a id="sym-1926454"></a>

## llvm::CallInst::setCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1650 · function

```
void llvm::CallInst::setCalledFunction(Value * Fn)
```

AST · строки 1650–1654

```
1651 Вызывает setCalledFunction( cast<FunctionType>(cast<PointerType>(Fn->getType())->getElementType()), Fn)
```

<a id="sym-1926455"></a>

## llvm::CallInst::setCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1655 · function

```
void llvm::CallInst::setCalledFunction(FunctionType * FTy,Value * Fn)
```

AST · строки 1655–1660

```
1656 Записывает в this->FTy значение FTy
1657 Вызывает assert(FTy == cast<FunctionType>( cast<PointerType>(Fn->getType())->getElementType()))
1659 Записывает в Op<-1>() значение Fn
```

<a id="sym-1926456"></a>

## llvm::CallInst::isInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1663 · function

```
bool llvm::CallInst::isInlineAsm() const
```

AST · строки 1663–1665

```
1664 Возвращает isa<InlineAsm>(Op<-1>())
```

<a id="sym-1926457"></a>

## llvm::CallInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1668 · function

```
bool llvm::CallInst::classof(const Instruction * I)
```

AST · строки 1668–1670

```
1669 Возвращает I->getOpcode() == Instruction::Call
```

<a id="sym-1926458"></a>

## llvm::CallInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1671 · function

```
bool llvm::CallInst::classof(const Value * V)
```

AST · строки 1671–1673

```
1672 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926459"></a>

## llvm::CallInst::hasFnAttrImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1677 · function

```
bool llvm::CallInst::hasFnAttrImpl(AttrKind A) const
```

AST · строки 1677–1683

```
1678 Если (AttributeList.hasAttribute(AttributeSet::FunctionIndex, A))
1679   Возвращает true
1680 Если (const Function *F = getCalledFunction())
1681   Возвращает F->getAttributes().hasAttribute(AttributeSet::FunctionIndex, A)
1682 Возвращает false
```

<a id="sym-1926460"></a>

## llvm::CallInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1687 · function

```
void llvm::CallInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 1687–1689

```
1688 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926461"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1696 · function

```
llvm::CallInst::CallInst(Value * Func,ArrayRef<Value * > Args,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1696–1704

```
1698 Инициализирует — : Instruction(cast<FunctionType>(cast<PointerType>(Func->getType()) ->getElementType())->getReturnType(), Instruction::Call, OperandTraits<CallInst>::op_end(this) - (Args.size() + 1), unsigned(Args.size() + 1), InsertAtEnd)
1703 Вызывает init(Func, Args, NameStr)
```

<a id="sym-1926462"></a>

## llvm::CallInst::CallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1706 · function

```
llvm::CallInst::CallInst(FunctionType * Ty,Value * Func,ArrayRef<Value * > Args,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 1706–1712

```
1708 Инициализирует — : Instruction(Ty->getReturnType(), Instruction::Call, OperandTraits<CallInst>::op_end(this) - (Args.size() + 1), unsigned(Args.size() + 1), InsertBefore)
1711 Вызывает init(Ty, Func, Args, NameStr)
```

<a id="sym-1926463"></a>

## llvm::SelectInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1727 · function

```
void llvm::SelectInst::init(Value * C,Value * S1,Value * S2)
```

AST · строки 1727–1732

```
1728 Вызывает assert(!areInvalidOperands(C, S1, S2) && "Invalid operands for select")
1729 Записывает в Op<0>() значение C
1730 Записывает в Op<1>() значение S1
1731 Записывает в Op<2>() значение S2
```

<a id="sym-1926464"></a>

## llvm::SelectInst::SelectInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1734 · function

```
llvm::SelectInst::SelectInst(Value * C,Value * S1,Value * S2,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 1734–1740

```
1736 Инициализирует — : Instruction(S1->getType(), Instruction::Select, &Op<0>(), 3, InsertBefore)
1738 Вызывает init(C, S1, S2)
1739 Вызывает setName(NameStr)
```

<a id="sym-1926465"></a>

## llvm::SelectInst::SelectInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1741 · function

```
llvm::SelectInst::SelectInst(Value * C,Value * S1,Value * S2,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1741–1747

```
1743 Инициализирует — : Instruction(S1->getType(), Instruction::Select, &Op<0>(), 3, InsertAtEnd)
1745 Вызывает init(C, S1, S2)
1746 Вызывает setName(NameStr)
```

<a id="sym-1926466"></a>

## llvm::SelectInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1751 · prototype

```
SelectInst * llvm::SelectInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926467"></a>

## llvm::SelectInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1754 · function

```
SelectInst * llvm::SelectInst::Create(Value * C,Value * S1,Value * S2,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 1754–1758

```
1757 Возвращает new(3) SelectInst(C, S1, S2, NameStr, InsertBefore)
```

<a id="sym-1926468"></a>

## llvm::SelectInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1759 · function

```
SelectInst * llvm::SelectInst::Create(Value * C,Value * S1,Value * S2,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1759–1763

```
1762 Возвращает new(3) SelectInst(C, S1, S2, NameStr, InsertAtEnd)
```

<a id="sym-1926469"></a>

## llvm::SelectInst::getCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1765 · function

```
const Value * llvm::SelectInst::getCondition() const
```

AST · строки 1765–1765

```
1765 Возвращает Op<0>()
```

<a id="sym-1926470"></a>

## llvm::SelectInst::getTrueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1766 · function

```
const Value * llvm::SelectInst::getTrueValue() const
```

AST · строки 1766–1766

```
1766 Возвращает Op<1>()
```

<a id="sym-1926471"></a>

## llvm::SelectInst::getFalseValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1767 · function

```
const Value * llvm::SelectInst::getFalseValue() const
```

AST · строки 1767–1767

```
1767 Возвращает Op<2>()
```

<a id="sym-1926472"></a>

## llvm::SelectInst::getCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1768 · function

```
Value * llvm::SelectInst::getCondition()
```

AST · строки 1768–1768

```
1768 Возвращает Op<0>()
```

<a id="sym-1926473"></a>

## llvm::SelectInst::getTrueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1769 · function

```
Value * llvm::SelectInst::getTrueValue()
```

AST · строки 1769–1769

```
1769 Возвращает Op<1>()
```

<a id="sym-1926474"></a>

## llvm::SelectInst::getFalseValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1770 · function

```
Value * llvm::SelectInst::getFalseValue()
```

AST · строки 1770–1770

```
1770 Возвращает Op<2>()
```

<a id="sym-1926475"></a>

## llvm::SelectInst::areInvalidOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1774 · prototype

```
const char * llvm::SelectInst::areInvalidOperands(Value * Cond,Value * True,Value * False)
```

Комментарий исходника

```
areInvalidOperands - Return a string if the specified operands are invalid
for a select operation, otherwise return null.
```

<a id="sym-1926476"></a>

## llvm::SelectInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1777 · prototype

```
llvm::SelectInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926477"></a>

## llvm::SelectInst::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1779 · function

```
OtherOps llvm::SelectInst::getOpcode() const
```

AST · строки 1779–1781

```
1780 Возвращает static_cast<OtherOps>(Instruction::getOpcode())
```

<a id="sym-1926478"></a>

## llvm::SelectInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1784 · function

```
bool llvm::SelectInst::classof(const Instruction * I)
```

AST · строки 1784–1786

```
1785 Возвращает I->getOpcode() == Instruction::Select
```

<a id="sym-1926479"></a>

## llvm::SelectInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1787 · function

```
bool llvm::SelectInst::classof(const Value * V)
```

AST · строки 1787–1789

```
1788 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926480"></a>

## llvm::VAArgInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1809 · prototype

```
VAArgInst * llvm::VAArgInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926481"></a>

## llvm::VAArgInst::VAArgInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1812 · function

```
llvm::VAArgInst::VAArgInst(Value * List,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 1812–1816

```
1814 Инициализирует — : UnaryInstruction(Ty, VAArg, List, InsertBefore)
1815 Вызывает setName(NameStr)
```

<a id="sym-1926482"></a>

## llvm::VAArgInst::VAArgInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1817 · function

```
llvm::VAArgInst::VAArgInst(Value * List,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1817–1821

```
1819 Инициализирует — : UnaryInstruction(Ty, VAArg, List, InsertAtEnd)
1820 Вызывает setName(NameStr)
```

<a id="sym-1926483"></a>

## llvm::VAArgInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1823 · function

```
Value * llvm::VAArgInst::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1823–1823

```
1823 Возвращает getOperand(0)
```

<a id="sym-1926484"></a>

## llvm::VAArgInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1824 · function

```
const Value * llvm::VAArgInst::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1824–1824

```
1824 Возвращает getOperand(0)
```

<a id="sym-1926485"></a>

## llvm::VAArgInst::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1825 · function

```
unsigned llvm::VAArgInst::getPointerOperandIndex()
```

AST · строки 1825–1825

```
1825 Возвращает 0U
```

<a id="sym-1926486"></a>

## llvm::VAArgInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1828 · function

```
bool llvm::VAArgInst::classof(const Instruction * I)
```

AST · строки 1828–1830

```
1829 Возвращает I->getOpcode() == VAArg
```

<a id="sym-1926487"></a>

## llvm::VAArgInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1831 · function

```
bool llvm::VAArgInst::classof(const Value * V)
```

AST · строки 1831–1833

```
1832 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926488"></a>

## llvm::ExtractElementInst::ExtractElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1844 · prototype

```
llvm::ExtractElementInst::ExtractElementInst(Value * Vec,Value * Idx,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926489"></a>

## llvm::ExtractElementInst::ExtractElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1846 · prototype

```
llvm::ExtractElementInst::ExtractElementInst(Value * Vec,Value * Idx,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926490"></a>

## llvm::ExtractElementInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1851 · prototype

```
ExtractElementInst * llvm::ExtractElementInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926491"></a>

## llvm::ExtractElementInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1854 · function

```
ExtractElementInst * llvm::ExtractElementInst::Create(Value * Vec,Value * Idx,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 1854–1858

```
1857 Возвращает new(2) ExtractElementInst(Vec, Idx, NameStr, InsertBefore)
```

<a id="sym-1926492"></a>

## llvm::ExtractElementInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1859 · function

```
ExtractElementInst * llvm::ExtractElementInst::Create(Value * Vec,Value * Idx,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1859–1863

```
1862 Возвращает new(2) ExtractElementInst(Vec, Idx, NameStr, InsertAtEnd)
```

<a id="sym-1926493"></a>

## llvm::ExtractElementInst::isValidOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1867 · prototype

```
bool llvm::ExtractElementInst::isValidOperands(const Value * Vec,const Value * Idx)
```

Комментарий исходника

```
isValidOperands - Return true if an extractelement instruction can be
formed with the specified operands.
```

<a id="sym-1926494"></a>

## llvm::ExtractElementInst::getVectorOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1869 · function

```
Value * llvm::ExtractElementInst::getVectorOperand()
```

AST · строки 1869–1869

```
1869 Возвращает Op<0>()
```

<a id="sym-1926495"></a>

## llvm::ExtractElementInst::getIndexOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1870 · function

```
Value * llvm::ExtractElementInst::getIndexOperand()
```

AST · строки 1870–1870

```
1870 Возвращает Op<1>()
```

<a id="sym-1926496"></a>

## llvm::ExtractElementInst::getVectorOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1871 · function

```
const Value * llvm::ExtractElementInst::getVectorOperand() const
```

AST · строки 1871–1871

```
1871 Возвращает Op<0>()
```

<a id="sym-1926497"></a>

## llvm::ExtractElementInst::getIndexOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1872 · function

```
const Value * llvm::ExtractElementInst::getIndexOperand() const
```

AST · строки 1872–1872

```
1872 Возвращает Op<1>()
```

<a id="sym-1926498"></a>

## llvm::ExtractElementInst::getVectorOperandType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1874 · function

```
VectorType * llvm::ExtractElementInst::getVectorOperandType() const
```

AST · строки 1874–1876

```
1875 Возвращает cast<VectorType>(getVectorOperand()->getType())
```

<a id="sym-1926499"></a>

## llvm::ExtractElementInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1880 · prototype

```
llvm::ExtractElementInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926500"></a>

## llvm::ExtractElementInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1883 · function

```
bool llvm::ExtractElementInst::classof(const Instruction * I)
```

AST · строки 1883–1885

```
1884 Возвращает I->getOpcode() == Instruction::ExtractElement
```

<a id="sym-1926501"></a>

## llvm::ExtractElementInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1886 · function

```
bool llvm::ExtractElementInst::classof(const Value * V)
```

AST · строки 1886–1888

```
1887 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926502"></a>

## llvm::InsertElementInst::InsertElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1906 · prototype

```
llvm::InsertElementInst::InsertElementInst(Value * Vec,Value * NewElt,Value * Idx,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926503"></a>

## llvm::InsertElementInst::InsertElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1909 · prototype

```
llvm::InsertElementInst::InsertElementInst(Value * Vec,Value * NewElt,Value * Idx,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926504"></a>

## llvm::InsertElementInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1914 · prototype

```
InsertElementInst * llvm::InsertElementInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926505"></a>

## llvm::InsertElementInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1917 · function

```
InsertElementInst * llvm::InsertElementInst::Create(Value * Vec,Value * NewElt,Value * Idx,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 1917–1921

```
1920 Возвращает new(3) InsertElementInst(Vec, NewElt, Idx, NameStr, InsertBefore)
```

<a id="sym-1926506"></a>

## llvm::InsertElementInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1922 · function

```
InsertElementInst * llvm::InsertElementInst::Create(Value * Vec,Value * NewElt,Value * Idx,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 1922–1926

```
1925 Возвращает new(3) InsertElementInst(Vec, NewElt, Idx, NameStr, InsertAtEnd)
```

<a id="sym-1926507"></a>

## llvm::InsertElementInst::isValidOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1930 · prototype

```
bool llvm::InsertElementInst::isValidOperands(const Value * Vec,const Value * NewElt,const Value * Idx)
```

Комментарий исходника

```
isValidOperands - Return true if an insertelement instruction can be
formed with the specified operands.
```

<a id="sym-1926508"></a>

## llvm::InsertElementInst::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1935 · function

```
VectorType * llvm::InsertElementInst::getType() const
```

AST · строки 1935–1937

```
1936 Возвращает cast<VectorType>(Instruction::getType())
```

<a id="sym-1926509"></a>

## llvm::InsertElementInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1940 · prototype

```
llvm::InsertElementInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926510"></a>

## llvm::InsertElementInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1943 · function

```
bool llvm::InsertElementInst::classof(const Instruction * I)
```

AST · строки 1943–1945

```
1944 Возвращает I->getOpcode() == Instruction::InsertElement
```

<a id="sym-1926511"></a>

## llvm::InsertElementInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1946 · function

```
bool llvm::InsertElementInst::classof(const Value * V)
```

AST · строки 1946–1948

```
1947 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926512"></a>

## llvm::ShuffleVectorInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1969 · prototype

```
ShuffleVectorInst * llvm::ShuffleVectorInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926513"></a>

## llvm::ShuffleVectorInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1973 · function

```
void * llvm::ShuffleVectorInst::operator new(size_t s)
```

AST · строки 1973–1975

```
1974 Возвращает User::operator new(s, 3)
```

<a id="sym-1926514"></a>

## llvm::ShuffleVectorInst::ShuffleVectorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1976 · prototype

```
llvm::ShuffleVectorInst::ShuffleVectorInst(Value * V1,Value * V2,Value * Mask,const Twine & NameStr="",Instruction * InsertBefor=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926515"></a>

## llvm::ShuffleVectorInst::ShuffleVectorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1979 · prototype

```
llvm::ShuffleVectorInst::ShuffleVectorInst(Value * V1,Value * V2,Value * Mask,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926516"></a>

## llvm::ShuffleVectorInst::isValidOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1984 · prototype

```
bool llvm::ShuffleVectorInst::isValidOperands(const Value * V1,const Value * V2,const Value * Mask)
```

Комментарий исходника

```
isValidOperands - Return true if a shufflevector instruction can be
formed with the specified operands.
```

<a id="sym-1926517"></a>

## llvm::ShuffleVectorInst::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1989 · function

```
VectorType * llvm::ShuffleVectorInst::getType() const
```

AST · строки 1989–1991

```
1990 Возвращает cast<VectorType>(Instruction::getType())
```

<a id="sym-1926518"></a>

## llvm::ShuffleVectorInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1994 · prototype

```
llvm::ShuffleVectorInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926519"></a>

## llvm::ShuffleVectorInst::getMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 1996 · function

```
Constant * llvm::ShuffleVectorInst::getMask() const
```

AST · строки 1996–1998

```
1997 Возвращает cast<Constant>(getOperand(2))
```

<a id="sym-1926520"></a>

## llvm::ShuffleVectorInst::getMaskValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2003 · prototype

```
int llvm::ShuffleVectorInst::getMaskValue(Constant * Mask,unsigned i)
```

Комментарий исходника

```
getMaskValue - Return the index from the shuffle mask for the specified
output result.  This is either -1 if the element is undef or a number less
than 2*numelements.
```

<a id="sym-1926521"></a>

## llvm::ShuffleVectorInst::getMaskValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2005 · function

```
int llvm::ShuffleVectorInst::getMaskValue(unsigned i) const
```

AST · строки 2005–2007

```
2006 Возвращает getMaskValue(getMask(), i)
```

<a id="sym-1926522"></a>

## llvm::ShuffleVectorInst::getShuffleMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2011 · prototype

```
void llvm::ShuffleVectorInst::getShuffleMask(Constant * Mask,SmallVectorImpl<int> & Result)
```

Комментарий исходника

```
getShuffleMask - Return the full mask for this instruction, where each
element is the element number and undef's are returned as -1.
```

<a id="sym-1926523"></a>

## llvm::ShuffleVectorInst::getShuffleMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2013 · function

```
void llvm::ShuffleVectorInst::getShuffleMask(SmallVectorImpl<int> & Result) const
```

AST · строки 2013–2015

```
2014 Возвращает getShuffleMask(getMask(), Result)
```

<a id="sym-1926524"></a>

## llvm::ShuffleVectorInst::getShuffleMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2017 · function

```
SmallVector<int,16> llvm::ShuffleVectorInst::getShuffleMask() const
```

AST · строки 2017–2021

```
2018 Объявляет — SmallVector<int, 16> Mask;
2019 Вызывает getShuffleMask(Mask)
2020 Возвращает Mask
```

<a id="sym-1926525"></a>

## llvm::ShuffleVectorInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2025 · function

```
bool llvm::ShuffleVectorInst::classof(const Instruction * I)
```

AST · строки 2025–2027

```
2026 Возвращает I->getOpcode() == Instruction::ShuffleVector
```

<a id="sym-1926526"></a>

## llvm::ShuffleVectorInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2028 · function

```
bool llvm::ShuffleVectorInst::classof(const Value * V)
```

AST · строки 2028–2030

```
2029 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926527"></a>

## llvm::ExtractValueInst::ExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2050 · prototype

```
llvm::ExtractValueInst::ExtractValueInst(const ExtractValueInst & EVI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926528"></a>

## llvm::ExtractValueInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2051 · prototype

```
void llvm::ExtractValueInst::init(ArrayRef<unsigned> Idxs,const Twine & NameStr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2139](symbols-1927.md#sym-1926547) · [строка 2147](symbols-1927.md#sym-1926548)

<a id="sym-1926529"></a>

## llvm::ExtractValueInst::ExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2057 · prototype

```
llvm::ExtractValueInst::ExtractValueInst(Value * Agg,ArrayRef<unsigned> Idxs,const Twine & NameStr,Instruction * InsertBefore)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926547)

Комментарий исходника

```
Constructors - Create a extractvalue instruction with a base aggregate
value and a list of indices.  The first ctor can optionally insert before
an existing instruction, the second appends the new instruction to the
specified BasicBlock.
```

<a id="sym-1926530"></a>

## llvm::ExtractValueInst::ExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2061 · prototype

```
llvm::ExtractValueInst::ExtractValueInst(Value * Agg,ArrayRef<unsigned> Idxs,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926548)

<a id="sym-1926531"></a>

## llvm::ExtractValueInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2066 · function

```
void * llvm::ExtractValueInst::operator new(size_t s)
```

AST · строки 2066–2068

```
2067 Возвращает User::operator new(s, 1)
```

<a id="sym-1926532"></a>

## llvm::ExtractValueInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2072 · prototype

```
ExtractValueInst * llvm::ExtractValueInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926533"></a>

## llvm::ExtractValueInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2075 · function

```
ExtractValueInst * llvm::ExtractValueInst::Create(Value * Agg,ArrayRef<unsigned> Idxs,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 2075–2081

```
2079 Возвращает new ExtractValueInst(Agg, Idxs, NameStr, InsertBefore)
```

<a id="sym-1926534"></a>

## llvm::ExtractValueInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2082 · function

```
ExtractValueInst * llvm::ExtractValueInst::Create(Value * Agg,ArrayRef<unsigned> Idxs,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 2082–2087

```
2086 Возвращает new ExtractValueInst(Agg, Idxs, NameStr, InsertAtEnd)
```

<a id="sym-1926535"></a>

## llvm::ExtractValueInst::getIndexedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2093 · prototype

```
Type * llvm::ExtractValueInst::getIndexedType(Type * Agg,ArrayRef<unsigned> Idxs)
```

Комментарий исходника

```
getIndexedType - Returns the type of the element that would be extracted
with an extractvalue instruction with the specified parameters.

Null is returned if the indices are invalid for the specified type.
```

<a id="sym-1926536"></a>

## llvm::ExtractValueInst::idx_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2096 · function

```
idx_iterator llvm::ExtractValueInst::idx_begin() const
```

Возвращает результат Indices.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2096–2096

```
2096 Возвращает Indices.begin()
```

<a id="sym-1926537"></a>

## llvm::ExtractValueInst::idx_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2097 · function

```
idx_iterator llvm::ExtractValueInst::idx_end() const
```

Возвращает результат Indices.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2097–2097

```
2097 Возвращает Indices.end()
```

<a id="sym-1926538"></a>

## llvm::ExtractValueInst::indices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2098 · function

```
iterator_range<idx_iterator> llvm::ExtractValueInst::indices() const
```

AST · строки 2098–2100

```
2099 Возвращает iterator_range<idx_iterator>(idx_begin(), idx_end())
```

<a id="sym-1926539"></a>

## llvm::ExtractValueInst::getAggregateOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2102 · function

```
Value * llvm::ExtractValueInst::getAggregateOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2102–2104

```
2103 Возвращает getOperand(0)
```

<a id="sym-1926540"></a>

## llvm::ExtractValueInst::getAggregateOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2105 · function

```
const Value * llvm::ExtractValueInst::getAggregateOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2105–2107

```
2106 Возвращает getOperand(0)
```

<a id="sym-1926541"></a>

## llvm::ExtractValueInst::getAggregateOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2108 · function

```
unsigned llvm::ExtractValueInst::getAggregateOperandIndex()
```

AST · строки 2108–2110

```
2109 Возвращает 0U
```

<a id="sym-1926542"></a>

## llvm::ExtractValueInst::getIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2112 · function

```
ArrayRef<unsigned> llvm::ExtractValueInst::getIndices() const
```

AST · строки 2112–2114

```
2113 Возвращает Indices
```

<a id="sym-1926543"></a>

## llvm::ExtractValueInst::getNumIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2116 · function

```
unsigned llvm::ExtractValueInst::getNumIndices() const
```

AST · строки 2116–2118

```
2117 Возвращает (unsigned)Indices.size()
```

<a id="sym-1926544"></a>

## llvm::ExtractValueInst::hasIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2120 · function

```
bool llvm::ExtractValueInst::hasIndices() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2120–2122

```
2121 Возвращает true
```

<a id="sym-1926545"></a>

## llvm::ExtractValueInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2125 · function

```
bool llvm::ExtractValueInst::classof(const Instruction * I)
```

AST · строки 2125–2127

```
2126 Возвращает I->getOpcode() == Instruction::ExtractValue
```

<a id="sym-1926546"></a>

## llvm::ExtractValueInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2128 · function

```
bool llvm::ExtractValueInst::classof(const Value * V)
```

AST · строки 2128–2130

```
2129 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926547"></a>

## llvm::ExtractValueInst::ExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2133 · function

```
llvm::ExtractValueInst::ExtractValueInst(Value * Agg,ArrayRef<unsigned> Idxs,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 2133–2140

```
2137 Инициализирует — : UnaryInstruction(checkGEPType(getIndexedType(Agg->getType(), Idxs)), ExtractValue, Agg, InsertBefore)
2139 Вызывает init(Idxs, NameStr)
```

<a id="sym-1926548"></a>

## llvm::ExtractValueInst::ExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2141 · function

```
llvm::ExtractValueInst::ExtractValueInst(Value * Agg,ArrayRef<unsigned> Idxs,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 2141–2148

```
2145 Инициализирует — : UnaryInstruction(checkGEPType(getIndexedType(Agg->getType(), Idxs)), ExtractValue, Agg, InsertAtEnd)
2147 Вызывает init(Idxs, NameStr)
```

<a id="sym-1926549"></a>

## llvm::InsertValueInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2161 · prototype

```
void * llvm::InsertValueInst::operator new(size_t,unsigned)
```

Явное объявление · строки 2161–2161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926550"></a>

## llvm::InsertValueInst::InsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2162 · prototype

```
llvm::InsertValueInst::InsertValueInst(const InsertValueInst & IVI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926551"></a>

## llvm::InsertValueInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2163 · prototype

```
void llvm::InsertValueInst::init(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & NameStr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2273](symbols-1927.md#sym-1926575) · [строка 2283](symbols-1927.md#sym-1926576)

<a id="sym-1926552"></a>

## llvm::InsertValueInst::InsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2170 · prototype

```
llvm::InsertValueInst::InsertValueInst(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & NameStr,Instruction * InsertBefore)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926575)

Комментарий исходника

```
Constructors - Create a insertvalue instruction with a base aggregate
value, a value to insert, and a list of indices.  The first ctor can
optionally insert before an existing instruction, the second appends
the new instruction to the specified BasicBlock.
```

<a id="sym-1926553"></a>

## llvm::InsertValueInst::InsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2174 · prototype

```
llvm::InsertValueInst::InsertValueInst(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926576)

<a id="sym-1926554"></a>

## llvm::InsertValueInst::InsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2180 · prototype

```
llvm::InsertValueInst::InsertValueInst(Value * Agg,Value * Val,unsigned Idx,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
Constructors - These two constructors are convenience methods because one
and two index insertvalue instructions are so common.
```

<a id="sym-1926555"></a>

## llvm::InsertValueInst::InsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2183 · prototype

```
llvm::InsertValueInst::InsertValueInst(Value * Agg,Value * Val,unsigned Idx,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926556"></a>

## llvm::InsertValueInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2188 · prototype

```
InsertValueInst * llvm::InsertValueInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926557"></a>

## llvm::InsertValueInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2192 · function

```
void * llvm::InsertValueInst::operator new(size_t s)
```

AST · строки 2192–2194

```
2193 Возвращает User::operator new(s, 2)
```

<a id="sym-1926558"></a>

## llvm::InsertValueInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2196 · function

```
InsertValueInst * llvm::InsertValueInst::Create(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 2196–2201

```
2200 Возвращает new InsertValueInst(Agg, Val, Idxs, NameStr, InsertBefore)
```

<a id="sym-1926559"></a>

## llvm::InsertValueInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2202 · function

```
InsertValueInst * llvm::InsertValueInst::Create(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 2202–2207

```
2206 Возвращает new InsertValueInst(Agg, Val, Idxs, NameStr, InsertAtEnd)
```

<a id="sym-1926560"></a>

## llvm::InsertValueInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2210 · prototype

```
llvm::InsertValueInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926561"></a>

## llvm::InsertValueInst::idx_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2213 · function

```
idx_iterator llvm::InsertValueInst::idx_begin() const
```

Возвращает результат Indices.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2213–2213

```
2213 Возвращает Indices.begin()
```

<a id="sym-1926562"></a>

## llvm::InsertValueInst::idx_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2214 · function

```
idx_iterator llvm::InsertValueInst::idx_end() const
```

Возвращает результат Indices.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2214–2214

```
2214 Возвращает Indices.end()
```

<a id="sym-1926563"></a>

## llvm::InsertValueInst::indices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2215 · function

```
iterator_range<idx_iterator> llvm::InsertValueInst::indices() const
```

AST · строки 2215–2217

```
2216 Возвращает iterator_range<idx_iterator>(idx_begin(), idx_end())
```

<a id="sym-1926564"></a>

## llvm::InsertValueInst::getAggregateOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2219 · function

```
Value * llvm::InsertValueInst::getAggregateOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2219–2221

```
2220 Возвращает getOperand(0)
```

<a id="sym-1926565"></a>

## llvm::InsertValueInst::getAggregateOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2222 · function

```
const Value * llvm::InsertValueInst::getAggregateOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2222–2224

```
2223 Возвращает getOperand(0)
```

<a id="sym-1926566"></a>

## llvm::InsertValueInst::getAggregateOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2225 · function

```
unsigned llvm::InsertValueInst::getAggregateOperandIndex()
```

AST · строки 2225–2227

```
2226 Возвращает 0U
```

<a id="sym-1926567"></a>

## llvm::InsertValueInst::getInsertedValueOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2229 · function

```
Value * llvm::InsertValueInst::getInsertedValueOperand()
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2229–2231

```
2230 Возвращает getOperand(1)
```

<a id="sym-1926568"></a>

## llvm::InsertValueInst::getInsertedValueOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2232 · function

```
const Value * llvm::InsertValueInst::getInsertedValueOperand() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2232–2234

```
2233 Возвращает getOperand(1)
```

<a id="sym-1926569"></a>

## llvm::InsertValueInst::getInsertedValueOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2235 · function

```
unsigned llvm::InsertValueInst::getInsertedValueOperandIndex()
```

AST · строки 2235–2237

```
2236 Возвращает 1U
```

<a id="sym-1926570"></a>

## llvm::InsertValueInst::getIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2239 · function

```
ArrayRef<unsigned> llvm::InsertValueInst::getIndices() const
```

AST · строки 2239–2241

```
2240 Возвращает Indices
```

<a id="sym-1926571"></a>

## llvm::InsertValueInst::getNumIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2243 · function

```
unsigned llvm::InsertValueInst::getNumIndices() const
```

AST · строки 2243–2245

```
2244 Возвращает (unsigned)Indices.size()
```

<a id="sym-1926572"></a>

## llvm::InsertValueInst::hasIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2247 · function

```
bool llvm::InsertValueInst::hasIndices() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2247–2249

```
2248 Возвращает true
```

<a id="sym-1926573"></a>

## llvm::InsertValueInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2252 · function

```
bool llvm::InsertValueInst::classof(const Instruction * I)
```

AST · строки 2252–2254

```
2253 Возвращает I->getOpcode() == Instruction::InsertValue
```

<a id="sym-1926574"></a>

## llvm::InsertValueInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2255 · function

```
bool llvm::InsertValueInst::classof(const Value * V)
```

AST · строки 2255–2257

```
2256 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926575"></a>

## llvm::InsertValueInst::InsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2265 · function

```
llvm::InsertValueInst::InsertValueInst(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 2265–2274

```
2270 Инициализирует — : Instruction(Agg->getType(), InsertValue, OperandTraits<InsertValueInst>::op_begin(this), 2, InsertBefore)
2273 Вызывает init(Agg, Val, Idxs, NameStr)
```

<a id="sym-1926576"></a>

## llvm::InsertValueInst::InsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2275 · function

```
llvm::InsertValueInst::InsertValueInst(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 2275–2284

```
2280 Инициализирует — : Instruction(Agg->getType(), InsertValue, OperandTraits<InsertValueInst>::op_begin(this), 2, InsertAtEnd)
2283 Вызывает init(Agg, Val, Idxs, NameStr)
```

<a id="sym-1926577"></a>

## llvm::PHINode::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2297 · prototype

```
void * llvm::PHINode::operator new(size_t,unsigned)
```

Явное объявление · строки 2297–2297

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926578"></a>

## llvm::PHINode::PHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2301 · prototype

```
llvm::PHINode::PHINode(const PHINode & PN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926579"></a>

## llvm::PHINode::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2303 · function

```
void * llvm::PHINode::operator new(size_t s)
```

AST · строки 2303–2305

```
2304 Возвращает User::operator new(s)
```

<a id="sym-1926580"></a>

## llvm::PHINode::PHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2306 · function

```
llvm::PHINode::PHINode(Type * Ty,unsigned NumReservedValues,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 2306–2313

```
2309 Инициализирует — : Instruction(Ty, Instruction::PHI, nullptr, 0, InsertBefore), ReservedSpace(NumReservedValues)
2311 Вызывает setName(NameStr)
2312 Вызывает allocHungoffUses(ReservedSpace)
```

<a id="sym-1926581"></a>

## llvm::PHINode::PHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2315 · function

```
llvm::PHINode::PHINode(Type * Ty,unsigned NumReservedValues,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 2315–2321

```
2317 Инициализирует — : Instruction(Ty, Instruction::PHI, nullptr, 0, InsertAtEnd), ReservedSpace(NumReservedValues)
2319 Вызывает setName(NameStr)
2320 Вызывает allocHungoffUses(ReservedSpace)
```

<a id="sym-1926582"></a>

## llvm::PHINode::allocHungoffUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2326 · function

```
void llvm::PHINode::allocHungoffUses(unsigned N)
```

Передаёт управление User::allocHungoffUses с аргументами N, /* IsPhi */ true. Сам вызов записан как отдельная инструкция.

AST · строки 2326–2328

```
2327 Вызывает User::allocHungoffUses(N, /* IsPhi */ true)
```

<a id="sym-1926583"></a>

## llvm::PHINode::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2332 · prototype

```
PHINode * llvm::PHINode::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926584"></a>

## llvm::PHINode::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2337 · function

```
PHINode * llvm::PHINode::Create(Type * Ty,unsigned NumReservedValues,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 2337–2341

```
2340 Возвращает new PHINode(Ty, NumReservedValues, NameStr, InsertBefore)
```

<a id="sym-1926585"></a>

## llvm::PHINode::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2342 · function

```
PHINode * llvm::PHINode::Create(Type * Ty,unsigned NumReservedValues,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 2342–2345

```
2344 Возвращает new PHINode(Ty, NumReservedValues, NameStr, InsertAtEnd)
```

<a id="sym-1926586"></a>

## llvm::PHINode::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2348 · prototype

```
llvm::PHINode::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1926587"></a>

## llvm::PHINode::block_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2356 · function

```
block_iterator llvm::PHINode::block_begin()
```

AST · строки 2356–2358

```
2357 Возвращает reinterpret_cast<block_iterator>(op_begin() + ReservedSpace)
```

<a id="sym-1926588"></a>

## llvm::PHINode::block_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2360 · function

```
const_block_iterator llvm::PHINode::block_begin() const
```

AST · строки 2360–2362

```
2361 Возвращает reinterpret_cast<const_block_iterator>(op_begin() + ReservedSpace)
```

<a id="sym-1926589"></a>

## llvm::PHINode::block_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2364 · function

```
block_iterator llvm::PHINode::block_end()
```

AST · строки 2364–2366

```
2365 Возвращает block_begin() + getNumOperands()
```

<a id="sym-1926590"></a>

## llvm::PHINode::block_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2368 · function

```
const_block_iterator llvm::PHINode::block_end() const
```

AST · строки 2368–2370

```
2369 Возвращает block_begin() + getNumOperands()
```

<a id="sym-1926591"></a>

## llvm::PHINode::incoming_values

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2372 · function

```
op_range llvm::PHINode::incoming_values()
```

Возвращает результат operands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2372–2372

```
2372 Возвращает operands()
```

<a id="sym-1926592"></a>

## llvm::PHINode::incoming_values

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2374 · function

```
const_op_range llvm::PHINode::incoming_values() const
```

Возвращает результат operands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2374–2374

```
2374 Возвращает operands()
```

<a id="sym-1926593"></a>

## llvm::PHINode::getNumIncomingValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2378 · function

```
unsigned llvm::PHINode::getNumIncomingValues() const
```

Возвращает результат getNumOperands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2378–2378

```
2378 Возвращает getNumOperands()
```

<a id="sym-1926594"></a>

## llvm::PHINode::getIncomingValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2382 · function

```
Value * llvm::PHINode::getIncomingValue(unsigned i) const
```

Возвращает результат getOperand с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2382–2384

```
2383 Возвращает getOperand(i)
```

<a id="sym-1926595"></a>

## llvm::PHINode::setIncomingValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2385 · function

```
void llvm::PHINode::setIncomingValue(unsigned i,Value * V)
```

Передаёт управление setOperand с аргументами i, V. Сам вызов записан как отдельная инструкция.

AST · строки 2385–2387

```
2386 Вызывает setOperand(i, V)
```

<a id="sym-1926596"></a>

## llvm::PHINode::getOperandNumForIncomingValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2388 · function

```
unsigned llvm::PHINode::getOperandNumForIncomingValue(unsigned i)
```

AST · строки 2388–2390

```
2389 Возвращает i
```

<a id="sym-1926597"></a>

## llvm::PHINode::getIncomingValueNumForOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2391 · function

```
unsigned llvm::PHINode::getIncomingValueNumForOperand(unsigned i)
```

AST · строки 2391–2393

```
2392 Возвращает i
```

<a id="sym-1926598"></a>

## llvm::PHINode::getIncomingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2397 · function

```
BasicBlock * llvm::PHINode::getIncomingBlock(unsigned i) const
```

AST · строки 2397–2399

```
2398 Возвращает block_begin()[i]
```

<a id="sym-1926599"></a>

## llvm::PHINode::getIncomingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2404 · function

```
BasicBlock * llvm::PHINode::getIncomingBlock(const Use & U) const
```

AST · строки 2404–2407

```
2405 Вызывает assert(this == U.getUser() && "Iterator doesn't point to PHI's Uses?")
2406 Возвращает getIncomingBlock(unsigned(&U - op_begin()))
```

<a id="sym-1926600"></a>

## llvm::PHINode::getIncomingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2412 · function

```
BasicBlock * llvm::PHINode::getIncomingBlock(Value::const_user_iterator I) const
```

AST · строки 2412–2414

```
2413 Возвращает getIncomingBlock(I.getUse())
```

<a id="sym-1926601"></a>

## llvm::PHINode::setIncomingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2416 · function

```
void llvm::PHINode::setIncomingBlock(unsigned i,BasicBlock * BB)
```

AST · строки 2416–2418

```
2417 Записывает в block_begin()[i] значение BB
```

<a id="sym-1926602"></a>

## llvm::PHINode::addIncoming

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2422 · function

```
void llvm::PHINode::addIncoming(Value * V,BasicBlock * BB)
```

AST · строки 2422–2433

```
2423 Вызывает assert(V && "PHI node got a null value!")
2424 Вызывает assert(BB && "PHI node got a null basic block!")
2425 Вызывает assert(getType() == V->getType() && "All operands to PHI node must be the same type as the PHI node!")
2427 Если (getNumOperands() == ReservedSpace)
2428   Вызывает growOperands()
2430 Вызывает setNumHungOffUseOperands(getNumOperands() + 1)
2431 Вызывает setIncomingValue(getNumOperands() - 1, V)
2432 Вызывает setIncomingBlock(getNumOperands() - 1, BB)
```

<a id="sym-1926603"></a>

## llvm::PHINode::removeIncomingValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2443 · prototype

```
Value * llvm::PHINode::removeIncomingValue(unsigned Idx,bool DeletePHIIfEmpty=true)
```

Комментарий исходника

```
removeIncomingValue - Remove an incoming value.  This is useful if a
predecessor basic block is deleted.  The value removed is returned.

If the last incoming value for a PHI node is removed (and DeletePHIIfEmpty
is true), the PHI node is destroyed and any uses of it are replaced with
dummy values.  The only time there should be zero incoming values to a PHI
node is when the block is dead, so this strategy is sound.
```

<a id="sym-1926604"></a>

## llvm::PHINode::removeIncomingValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2445 · function

```
Value * llvm::PHINode::removeIncomingValue(const BasicBlock * BB,bool DeletePHIIfEmpty=true)
```

AST · строки 2445–2449

```
2446 Объявляет — int Idx = getBasicBlockIndex(BB);
2447 Вызывает assert(Idx >= 0 && "Invalid basic block argument to remove!")
2448 Возвращает removeIncomingValue(Idx, DeletePHIIfEmpty)
```

<a id="sym-1926605"></a>

## llvm::PHINode::getBasicBlockIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2454 · function

```
int llvm::PHINode::getBasicBlockIndex(const BasicBlock * BB) const
```

AST · строки 2454–2459

```
2455 Цикл — for (unsigned i = 0, e = getNumOperands(); i != e; ++i)
2456   Если (block_begin()[i] == BB)
2457     Возвращает i
2458 Возвращает -1
```

<a id="sym-1926606"></a>

## llvm::PHINode::getIncomingValueForBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2461 · function

```
Value * llvm::PHINode::getIncomingValueForBlock(const BasicBlock * BB) const
```

AST · строки 2461–2465

```
2462 Объявляет — int Idx = getBasicBlockIndex(BB);
2463 Вызывает assert(Idx >= 0 && "Invalid basic block argument!")
2464 Возвращает getIncomingValue(Idx)
```

<a id="sym-1926607"></a>

## llvm::PHINode::hasConstantValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2469 · prototype

```
Value * llvm::PHINode::hasConstantValue() const
```

Комментарий исходника

```
hasConstantValue - If the specified PHI node always merges together the
same value, return the value, otherwise return null.
```

<a id="sym-1926608"></a>

## llvm::PHINode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2472 · function

```
bool llvm::PHINode::classof(const Instruction * I)
```

AST · строки 2472–2474

```
2473 Возвращает I->getOpcode() == Instruction::PHI
```

<a id="sym-1926609"></a>

## llvm::PHINode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2475 · function

```
bool llvm::PHINode::classof(const Value * V)
```

AST · строки 2475–2477

```
2476 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926610"></a>

## llvm::PHINode::growOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2479 · prototype

```
void llvm::PHINode::growOperands()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2428](symbols-1927.md#sym-1926602)

<a id="sym-1926611"></a>

## llvm::LandingPadInst::LandingPadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2504 · prototype

```
llvm::LandingPadInst::LandingPadInst(const LandingPadInst & LP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926612"></a>

## llvm::LandingPadInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2508 · prototype

```
void * llvm::LandingPadInst::operator new(size_t,unsigned)
```

Явное объявление · строки 2508–2508

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926613"></a>

## llvm::LandingPadInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2510 · function

```
void * llvm::LandingPadInst::operator new(size_t s)
```

AST · строки 2510–2512

```
2511 Возвращает User::operator new(s)
```

<a id="sym-1926614"></a>

## llvm::LandingPadInst::growOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2513 · prototype

```
void llvm::LandingPadInst::growOperands(unsigned Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2573](symbols-1927.md#sym-1926629)

<a id="sym-1926615"></a>

## llvm::LandingPadInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2514 · prototype

```
void llvm::LandingPadInst::init(unsigned NumReservedValues,const Twine & NameStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926616"></a>

## llvm::LandingPadInst::LandingPadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2516 · prototype

```
llvm::LandingPadInst::LandingPadInst(Type * RetTy,unsigned NumReservedValues,const Twine & NameStr,Instruction * InsertBefore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926617"></a>

## llvm::LandingPadInst::LandingPadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2518 · prototype

```
llvm::LandingPadInst::LandingPadInst(Type * RetTy,unsigned NumReservedValues,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926618"></a>

## llvm::LandingPadInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2524 · prototype

```
LandingPadInst * llvm::LandingPadInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926619"></a>

## llvm::LandingPadInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2529 · prototype

```
LandingPadInst * llvm::LandingPadInst::Create(Type * RetTy,unsigned NumReservedClauses,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
Constructors - NumReservedClauses is a hint for the number of incoming
clauses that this landingpad will have (use 0 if you really have no idea).
```

<a id="sym-1926620"></a>

## llvm::LandingPadInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2532 · prototype

```
LandingPadInst * llvm::LandingPadInst::Create(Type * RetTy,unsigned NumReservedClauses,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926621"></a>

## llvm::LandingPadInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2536 · prototype

```
llvm::LandingPadInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1926622"></a>

## llvm::LandingPadInst::isCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2541 · function

```
bool llvm::LandingPadInst::isCleanup() const
```

AST · строки 2541–2541

```
2541 Возвращает getSubclassDataFromInstruction() & 1
```

<a id="sym-1926623"></a>

## llvm::LandingPadInst::setCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2544 · function

```
void llvm::LandingPadInst::setCleanup(bool V)
```

AST · строки 2544–2547

```
2545 Вызывает setInstructionSubclassData((getSubclassDataFromInstruction() & ~1) | (V ? 1 : 0))
```

<a id="sym-1926624"></a>

## llvm::LandingPadInst::addClause

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2550 · prototype

```
void llvm::LandingPadInst::addClause(Constant * ClauseVal)
```

Комментарий исходника

```
Add a catch or filter clause to the landing pad.
```

<a id="sym-1926625"></a>

## llvm::LandingPadInst::getClause

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2554 · function

```
Constant * llvm::LandingPadInst::getClause(unsigned Idx) const
```

AST · строки 2554–2556

```
2555 Возвращает cast<Constant>(getOperandList()[Idx])
```

<a id="sym-1926626"></a>

## llvm::LandingPadInst::isCatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2559 · function

```
bool llvm::LandingPadInst::isCatch(unsigned Idx) const
```

AST · строки 2559–2561

```
2560 Возвращает !isa<ArrayType>(getOperandList()[Idx]->getType())
```

<a id="sym-1926627"></a>

## llvm::LandingPadInst::isFilter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2564 · function

```
bool llvm::LandingPadInst::isFilter(unsigned Idx) const
```

AST · строки 2564–2566

```
2565 Возвращает isa<ArrayType>(getOperandList()[Idx]->getType())
```

<a id="sym-1926628"></a>

## llvm::LandingPadInst::getNumClauses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2569 · function

```
unsigned llvm::LandingPadInst::getNumClauses() const
```

Возвращает результат getNumOperands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2569–2569

```
2569 Возвращает getNumOperands()
```

<a id="sym-1926629"></a>

## llvm::LandingPadInst::reserveClauses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2573 · function

```
void llvm::LandingPadInst::reserveClauses(unsigned Size)
```

Передаёт управление growOperands с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 2573–2573

```
2573 Вызывает growOperands(Size)
```

<a id="sym-1926630"></a>

## llvm::LandingPadInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2576 · function

```
bool llvm::LandingPadInst::classof(const Instruction * I)
```

AST · строки 2576–2578

```
2577 Возвращает I->getOpcode() == Instruction::LandingPad
```

<a id="sym-1926631"></a>

## llvm::LandingPadInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2579 · function

```
bool llvm::LandingPadInst::classof(const Value * V)
```

AST · строки 2579–2581

```
2580 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926632"></a>

## llvm::ReturnInst::ReturnInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2599 · prototype

```
llvm::ReturnInst::ReturnInst(const ReturnInst & RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926633"></a>

## llvm::ReturnInst::ReturnInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2613 · prototype

```
llvm::ReturnInst::ReturnInst(LLVMContext & C,Value * retVal=nullptr,Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
ReturnInst constructors:
ReturnInst()                  - 'ret void' instruction
ReturnInst(    null)          - 'ret void' instruction
ReturnInst(Value* X)          - 'ret X'    instruction
ReturnInst(    null, Inst *I) - 'ret void' instruction, insert before I
ReturnInst(Value* X, Inst *I) - 'ret X'    instruction, insert before I
ReturnInst(    null, BB *B)   - 'ret void' instruction, insert @ end of B
ReturnInst(Value* X, BB *B)   - 'ret X'    instruction, insert @ end of B

NOTE: If the Value* passed is of type void then the constructor behaves as
if it was passed NULL.
```

<a id="sym-1926634"></a>

## llvm::ReturnInst::ReturnInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2615 · prototype

```
llvm::ReturnInst::ReturnInst(LLVMContext & C,Value * retVal,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926635"></a>

## llvm::ReturnInst::ReturnInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2616 · prototype

```
llvm::ReturnInst::ReturnInst(LLVMContext & C,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926636"></a>

## llvm::ReturnInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2620 · prototype

```
ReturnInst * llvm::ReturnInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926637"></a>

## llvm::ReturnInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2623 · function

```
ReturnInst * llvm::ReturnInst::Create(LLVMContext & C,Value * retVal=nullptr,Instruction * InsertBefore=nullptr)
```

AST · строки 2623–2626

```
2625 Возвращает new(!!retVal) ReturnInst(C, retVal, InsertBefore)
```

<a id="sym-1926638"></a>

## llvm::ReturnInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2627 · function

```
ReturnInst * llvm::ReturnInst::Create(LLVMContext & C,Value * retVal,BasicBlock * InsertAtEnd)
```

AST · строки 2627–2630

```
2629 Возвращает new(!!retVal) ReturnInst(C, retVal, InsertAtEnd)
```

<a id="sym-1926639"></a>

## llvm::ReturnInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2631 · function

```
ReturnInst * llvm::ReturnInst::Create(LLVMContext & C,BasicBlock * InsertAtEnd)
```

AST · строки 2631–2633

```
2632 Возвращает new(0) ReturnInst(C, InsertAtEnd)
```

<a id="sym-1926640"></a>

## llvm::ReturnInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2637 · prototype

```
llvm::ReturnInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1926641"></a>

## llvm::ReturnInst::getReturnValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2640 · function

```
Value * llvm::ReturnInst::getReturnValue() const
```

AST · строки 2640–2642

```
2641 Возвращает getNumOperands() != 0 ? getOperand(0) : nullptr
```

<a id="sym-1926642"></a>

## llvm::ReturnInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2644 · function

```
unsigned llvm::ReturnInst::getNumSuccessors() const
```

AST · строки 2644–2644

```
2644 Возвращает 0
```

<a id="sym-1926643"></a>

## llvm::ReturnInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2647 · function

```
bool llvm::ReturnInst::classof(const Instruction * I)
```

AST · строки 2647–2649

```
2648 Возвращает (I->getOpcode() == Instruction::Ret)
```

<a id="sym-1926644"></a>

## llvm::ReturnInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2650 · function

```
bool llvm::ReturnInst::classof(const Value * V)
```

AST · строки 2650–2652

```
2651 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926645"></a>

## llvm::ReturnInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2654 · prototype

```
BasicBlock * llvm::ReturnInst::getSuccessorV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926646"></a>

## llvm::ReturnInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2655 · prototype

```
unsigned llvm::ReturnInst::getNumSuccessorsV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926647"></a>

## llvm::ReturnInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2656 · prototype

```
void llvm::ReturnInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926648"></a>

## llvm::BranchInst::BranchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2677 · prototype

```
llvm::BranchInst::BranchInst(const BranchInst & BI)
```

Комментарий исходника

```
Ops list - Branches are strange.  The operands are ordered:
[Cond, FalseDest,] TrueDest.  This makes some accessors faster because
they don't have to check for cond/uncond branchness. These are mostly
accessed relative from op_end().
```

<a id="sym-1926649"></a>

## llvm::BranchInst::AssertOK

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2678 · prototype

```
void llvm::BranchInst::AssertOK()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926650"></a>

## llvm::BranchInst::BranchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2686 · prototype

```
llvm::BranchInst::BranchInst(BasicBlock * IfTrue,Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
BranchInst constructors (where {B, T, F} are blocks, and C is a condition):
BranchInst(BB *B)                           - 'br B'
BranchInst(BB* T, BB *F, Value *C)          - 'br C, T, F'
BranchInst(BB* B, Inst *I)                  - 'br B'        insert before I
BranchInst(BB* T, BB *F, Value *C, Inst *I) - 'br C, T, F', insert before I
BranchInst(BB* B, BB *I)                    - 'br B'        insert at end
BranchInst(BB* T, BB *F, Value *C, BB *I)   - 'br C, T, F', insert at end
```

<a id="sym-1926651"></a>

## llvm::BranchInst::BranchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2687 · prototype

```
llvm::BranchInst::BranchInst(BasicBlock * IfTrue,BasicBlock * IfFalse,Value * Cond,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926652"></a>

## llvm::BranchInst::BranchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2689 · prototype

```
llvm::BranchInst::BranchInst(BasicBlock * IfTrue,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926653"></a>

## llvm::BranchInst::BranchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2690 · prototype

```
llvm::BranchInst::BranchInst(BasicBlock * IfTrue,BasicBlock * IfFalse,Value * Cond,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926654"></a>

## llvm::BranchInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2695 · prototype

```
BranchInst * llvm::BranchInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926655"></a>

## llvm::BranchInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2698 · function

```
BranchInst * llvm::BranchInst::Create(BasicBlock * IfTrue,Instruction * InsertBefore=nullptr)
```

AST · строки 2698–2701

```
2700 Возвращает new(1) BranchInst(IfTrue, InsertBefore)
```

<a id="sym-1926656"></a>

## llvm::BranchInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2702 · function

```
BranchInst * llvm::BranchInst::Create(BasicBlock * IfTrue,BasicBlock * IfFalse,Value * Cond,Instruction * InsertBefore=nullptr)
```

AST · строки 2702–2705

```
2704 Возвращает new(3) BranchInst(IfTrue, IfFalse, Cond, InsertBefore)
```

<a id="sym-1926657"></a>

## llvm::BranchInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2706 · function

```
BranchInst * llvm::BranchInst::Create(BasicBlock * IfTrue,BasicBlock * InsertAtEnd)
```

AST · строки 2706–2708

```
2707 Возвращает new(1) BranchInst(IfTrue, InsertAtEnd)
```

<a id="sym-1926658"></a>

## llvm::BranchInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2709 · function

```
BranchInst * llvm::BranchInst::Create(BasicBlock * IfTrue,BasicBlock * IfFalse,Value * Cond,BasicBlock * InsertAtEnd)
```

AST · строки 2709–2712

```
2711 Возвращает new(3) BranchInst(IfTrue, IfFalse, Cond, InsertAtEnd)
```

<a id="sym-1926659"></a>

## llvm::BranchInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2715 · prototype

```
llvm::BranchInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Transparently provide more efficient getOperand methods.
```

<a id="sym-1926660"></a>

## llvm::BranchInst::isUnconditional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2717 · function

```
bool llvm::BranchInst::isUnconditional() const
```

AST · строки 2717–2717

```
2717 Возвращает getNumOperands() == 1
```

<a id="sym-1926661"></a>

## llvm::BranchInst::isConditional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2718 · function

```
bool llvm::BranchInst::isConditional() const
```

AST · строки 2718–2718

```
2718 Возвращает getNumOperands() == 3
```

<a id="sym-1926662"></a>

## llvm::BranchInst::getCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2720 · function

```
Value * llvm::BranchInst::getCondition() const
```

AST · строки 2720–2723

```
2721 Вызывает assert(isConditional() && "Cannot get condition of an uncond branch!")
2722 Возвращает Op<-3>()
```

<a id="sym-1926663"></a>

## llvm::BranchInst::setCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2725 · function

```
void llvm::BranchInst::setCondition(Value * V)
```

AST · строки 2725–2728

```
2726 Вызывает assert(isConditional() && "Cannot set condition of unconditional branch!")
2727 Записывает в Op<-3>() значение V
```

<a id="sym-1926664"></a>

## llvm::BranchInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2730 · function

```
unsigned llvm::BranchInst::getNumSuccessors() const
```

AST · строки 2730–2730

```
2730 Возвращает 1+isConditional()
```

<a id="sym-1926665"></a>

## llvm::BranchInst::getSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2732 · function

```
BasicBlock * llvm::BranchInst::getSuccessor(unsigned i) const
```

AST · строки 2732–2735

```
2733 Вызывает assert(i < getNumSuccessors() && "Successor # out of range for Branch!")
2734 Возвращает cast_or_null<BasicBlock>((&Op<-1>() - i)->get())
```

<a id="sym-1926666"></a>

## llvm::BranchInst::setSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2737 · function

```
void llvm::BranchInst::setSuccessor(unsigned idx,BasicBlock * NewSucc)
```

AST · строки 2737–2740

```
2738 Вызывает assert(idx < getNumSuccessors() && "Successor # out of range for Branch!")
2739 Записывает в *(&Op<-1>() - idx) значение (Value*)NewSucc
```

<a id="sym-1926667"></a>

## llvm::BranchInst::swapSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2747 · prototype

```
void llvm::BranchInst::swapSuccessors()
```

Комментарий исходника

```
\brief Swap the successors of this branch instruction.

Swaps the successors of the branch instruction. This also swaps any
branch weight metadata associated with the instruction so that it
continues to map correctly to each operand.
```

<a id="sym-1926668"></a>

## llvm::BranchInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2750 · function

```
bool llvm::BranchInst::classof(const Instruction * I)
```

AST · строки 2750–2752

```
2751 Возвращает (I->getOpcode() == Instruction::Br)
```

<a id="sym-1926669"></a>

## llvm::BranchInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2753 · function

```
bool llvm::BranchInst::classof(const Value * V)
```

AST · строки 2753–2755

```
2754 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926670"></a>

## llvm::BranchInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2757 · prototype

```
BasicBlock * llvm::BranchInst::getSuccessorV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926671"></a>

## llvm::BranchInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2758 · prototype

```
unsigned llvm::BranchInst::getNumSuccessorsV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926672"></a>

## llvm::BranchInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2759 · prototype

```
void llvm::BranchInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926673"></a>

## llvm::SwitchInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2776 · prototype

```
void * llvm::SwitchInst::operator new(size_t,unsigned)
```

Явное объявление · строки 2776–2776

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926674"></a>

## llvm::SwitchInst::SwitchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2782 · prototype

```
llvm::SwitchInst::SwitchInst(const SwitchInst & SI)
```

Комментарий исходника

```
Operand[0]    = Value to switch on
Operand[1]    = Default basic block destination
Operand[2n  ] = Value to match
Operand[2n+1] = BasicBlock to go to on match
```

<a id="sym-1926675"></a>

## llvm::SwitchInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2783 · prototype

```
void llvm::SwitchInst::init(Value * Value,BasicBlock * Default,unsigned NumReserved)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926676"></a>

## llvm::SwitchInst::growOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2784 · prototype

```
void llvm::SwitchInst::growOperands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926677"></a>

## llvm::SwitchInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2786 · function

```
void * llvm::SwitchInst::operator new(size_t s)
```

AST · строки 2786–2788

```
2787 Возвращает User::operator new(s)
```

<a id="sym-1926678"></a>

## llvm::SwitchInst::SwitchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2793 · prototype

```
llvm::SwitchInst::SwitchInst(Value * Value,BasicBlock * Default,unsigned NumCases,Instruction * InsertBefore)
```

Комментарий исходника

```
SwitchInst ctor - Create a new switch instruction, specifying a value to
switch on and a default destination.  The number of additional cases can
be specified here to make memory allocation more efficient.  This
constructor can also autoinsert before another instruction.
```

<a id="sym-1926679"></a>

## llvm::SwitchInst::SwitchInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2800 · prototype

```
llvm::SwitchInst::SwitchInst(Value * Value,BasicBlock * Default,unsigned NumCases,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
SwitchInst ctor - Create a new switch instruction, specifying a value to
switch on and a default destination.  The number of additional cases can
be specified here to make memory allocation more efficient.  This
constructor also autoinserts at the end of the specified BasicBlock.
```

<a id="sym-1926680"></a>

## llvm::SwitchInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2805 · prototype

```
SwitchInst * llvm::SwitchInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926681"></a>

## llvm::SwitchInst::CaseIteratorT::CaseIteratorT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2825 · function

```
llvm::SwitchInst::CaseIteratorT::CaseIteratorT(SwitchInstTy * SI,unsigned CaseNum)
```

AST · строки 2825–2828

```
2826 Записывает в this->SI значение SI
2827 Записывает в Index значение CaseNum
```

<a id="sym-1926682"></a>

## llvm::SwitchInst::CaseIteratorT::fromSuccessorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2832 · function

```
Self llvm::SwitchInst::CaseIteratorT::fromSuccessorIndex(SwitchInstTy * SI,unsigned SuccessorIndex)
```

AST · строки 2832–2838

```
2833 Вызывает assert(SuccessorIndex < SI->getNumSuccessors() && "Successor index # out of range!")
2835 Возвращает SuccessorIndex != 0 ? Self(SI, SuccessorIndex - 1) : Self(SI, DefaultPseudoIndex)
```

<a id="sym-1926683"></a>

## llvm::SwitchInst::CaseIteratorT::getCaseValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2841 · function

```
ConstantIntTy * llvm::SwitchInst::CaseIteratorT::getCaseValue()
```

AST · строки 2841–2844

```
2842 Вызывает assert(Index < SI->getNumCases() && "Index out the number of cases.")
2843 Возвращает reinterpret_cast<ConstantIntTy*>(SI->getOperand(2 + Index*2))
```

<a id="sym-1926684"></a>

## llvm::SwitchInst::CaseIteratorT::getCaseSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2847 · function

```
BasicBlockTy * llvm::SwitchInst::CaseIteratorT::getCaseSuccessor()
```

AST · строки 2847–2852

```
2848 Вызывает assert((Index < SI->getNumCases() || Index == DefaultPseudoIndex) && "Index out the number of cases.")
2851 Возвращает SI->getSuccessor(getSuccessorIndex())
```

<a id="sym-1926685"></a>

## llvm::SwitchInst::CaseIteratorT::getCaseIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2855 · function

```
unsigned llvm::SwitchInst::CaseIteratorT::getCaseIndex() const
```

AST · строки 2855–2855

```
2855 Возвращает Index
```

<a id="sym-1926686"></a>

## llvm::SwitchInst::CaseIteratorT::getSuccessorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2858 · function

```
unsigned llvm::SwitchInst::CaseIteratorT::getSuccessorIndex() const
```

AST · строки 2858–2862

```
2859 Вызывает assert((Index == DefaultPseudoIndex || Index < SI->getNumCases()) && "Index out the number of cases.")
2861 Возвращает Index != DefaultPseudoIndex ? Index + 1 : 0
```

<a id="sym-1926687"></a>

## llvm::SwitchInst::CaseIteratorT::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2864 · function

```
Self llvm::SwitchInst::CaseIteratorT::operator ++()
```

AST · строки 2864–2870

```
2867 Вызывает assert(Index+1 <= SI->getNumCases() && "Index out the number of cases.")
2868 Операция — ++Index
2869 Возвращает *this
```

<a id="sym-1926688"></a>

## llvm::SwitchInst::CaseIteratorT::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2871 · function

```
Self llvm::SwitchInst::CaseIteratorT::operator ++(int)
```

AST · строки 2871–2875

```
2872 Объявляет — Self tmp = *this;
2873 Операция — ++(*this)
2874 Возвращает tmp
```

<a id="sym-1926689"></a>

## llvm::SwitchInst::CaseIteratorT::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2876 · function

```
Self llvm::SwitchInst::CaseIteratorT::operator --()
```

AST · строки 2876–2884

```
2880 Вызывает assert((Index == 0 || Index-1 <= SI->getNumCases()) && "Index out the number of cases.")
2882 Операция — --Index
2883 Возвращает *this
```

<a id="sym-1926690"></a>

## llvm::SwitchInst::CaseIteratorT::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2885 · function

```
Self llvm::SwitchInst::CaseIteratorT::operator --(int)
```

AST · строки 2885–2889

```
2886 Объявляет — Self tmp = *this;
2887 Операция — --(*this)
2888 Возвращает tmp
```

<a id="sym-1926691"></a>

## llvm::SwitchInst::CaseIteratorT::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2890 · function

```
bool llvm::SwitchInst::CaseIteratorT::operator ==(const Self & RHS) const
```

AST · строки 2890–2893

```
2891 Вызывает assert(RHS.SI == SI && "Incompatible operators.")
2892 Возвращает RHS.Index == Index
```

<a id="sym-1926692"></a>

## llvm::SwitchInst::CaseIteratorT::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2894 · function

```
bool llvm::SwitchInst::CaseIteratorT::operator !=(const Self & RHS) const
```

AST · строки 2894–2897

```
2895 Вызывает assert(RHS.SI == SI && "Incompatible operators.")
2896 Возвращает RHS.Index != Index
```

<a id="sym-1926693"></a>

## llvm::SwitchInst::CaseIteratorT::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2898 · function

```
Self & llvm::SwitchInst::CaseIteratorT::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2898–2900

```
2899 Возвращает *this
```

<a id="sym-1926694"></a>

## llvm::SwitchInst::CaseIt::CaseIt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2912 · function

```
llvm::SwitchInst::CaseIt::CaseIt(const ParentTy & Src)
```

AST · строки 2912–2912

```
2912 Инициализирует — : ParentTy(Src)
2912 Пустое тело функции.
```

<a id="sym-1926695"></a>

## llvm::SwitchInst::CaseIt::CaseIt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2913 · function

```
llvm::SwitchInst::CaseIt::CaseIt(SwitchInst * SI,unsigned CaseNum)
```

AST · строки 2913–2913

```
2913 Инициализирует — : ParentTy(SI, CaseNum)
2913 Пустое тело функции.
```

<a id="sym-1926696"></a>

## llvm::SwitchInst::CaseIt::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2916 · function

```
void llvm::SwitchInst::CaseIt::setValue(ConstantInt * V)
```

AST · строки 2916–2919

```
2917 Вызывает assert(Index < SI->getNumCases() && "Index out the number of cases.")
2918 Вызывает SI->setOperand(2 + Index*2, reinterpret_cast<Value*>(V))
```

<a id="sym-1926697"></a>

## llvm::SwitchInst::CaseIt::setSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2922 · function

```
void llvm::SwitchInst::CaseIt::setSuccessor(BasicBlock * S)
```

AST · строки 2922–2924

```
2923 Вызывает SI->setSuccessor(getSuccessorIndex(), S)
```

<a id="sym-1926698"></a>

## llvm::SwitchInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2927 · function

```
SwitchInst * llvm::SwitchInst::Create(Value * Value,BasicBlock * Default,unsigned NumCases,Instruction * InsertBefore=nullptr)
```

AST · строки 2927–2931

```
2930 Возвращает new SwitchInst(Value, Default, NumCases, InsertBefore)
```

<a id="sym-1926699"></a>

## llvm::SwitchInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2932 · function

```
SwitchInst * llvm::SwitchInst::Create(Value * Value,BasicBlock * Default,unsigned NumCases,BasicBlock * InsertAtEnd)
```

AST · строки 2932–2935

```
2934 Возвращает new SwitchInst(Value, Default, NumCases, InsertAtEnd)
```

<a id="sym-1926700"></a>

## llvm::SwitchInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2938 · prototype

```
llvm::SwitchInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1926701"></a>

## llvm::SwitchInst::getCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2941 · function

```
Value * llvm::SwitchInst::getCondition() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2941–2941

```
2941 Возвращает getOperand(0)
```

<a id="sym-1926702"></a>

## llvm::SwitchInst::setCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2942 · function

```
void llvm::SwitchInst::setCondition(Value * V)
```

Передаёт управление setOperand с аргументами 0, V. Сам вызов записан как отдельная инструкция.

AST · строки 2942–2942

```
2942 Вызывает setOperand(0, V)
```

<a id="sym-1926703"></a>

## llvm::SwitchInst::getDefaultDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2944 · function

```
BasicBlock * llvm::SwitchInst::getDefaultDest() const
```

AST · строки 2944–2946

```
2945 Возвращает cast<BasicBlock>(getOperand(1))
```

<a id="sym-1926704"></a>

## llvm::SwitchInst::setDefaultDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2948 · function

```
void llvm::SwitchInst::setDefaultDest(BasicBlock * DefaultCase)
```

AST · строки 2948–2950

```
2949 Вызывает setOperand(1, reinterpret_cast<Value*>(DefaultCase))
```

<a id="sym-1926705"></a>

## llvm::SwitchInst::getNumCases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2954 · function

```
unsigned llvm::SwitchInst::getNumCases() const
```

AST · строки 2954–2956

```
2955 Возвращает getNumOperands()/2 - 1
```

<a id="sym-1926706"></a>

## llvm::SwitchInst::case_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2960 · function

```
CaseIt llvm::SwitchInst::case_begin()
```

Возвращает результат CaseIt с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2960–2962

```
2961 Возвращает CaseIt(this, 0)
```

<a id="sym-1926707"></a>

## llvm::SwitchInst::case_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2965 · function

```
ConstCaseIt llvm::SwitchInst::case_begin() const
```

Возвращает результат ConstCaseIt с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2965–2967

```
2966 Возвращает ConstCaseIt(this, 0)
```

<a id="sym-1926708"></a>

## llvm::SwitchInst::case_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2971 · function

```
CaseIt llvm::SwitchInst::case_end()
```

AST · строки 2971–2973

```
2972 Возвращает CaseIt(this, getNumCases())
```

<a id="sym-1926709"></a>

## llvm::SwitchInst::case_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2976 · function

```
ConstCaseIt llvm::SwitchInst::case_end() const
```

AST · строки 2976–2978

```
2977 Возвращает ConstCaseIt(this, getNumCases())
```

<a id="sym-1926710"></a>

## llvm::SwitchInst::cases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2981 · function

```
iterator_range<CaseIt> llvm::SwitchInst::cases()
```

AST · строки 2981–2983

```
2982 Возвращает iterator_range<CaseIt>(case_begin(), case_end())
```

<a id="sym-1926711"></a>

## llvm::SwitchInst::cases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2986 · function

```
iterator_range<ConstCaseIt> llvm::SwitchInst::cases() const
```

AST · строки 2986–2988

```
2987 Возвращает iterator_range<ConstCaseIt>(case_begin(), case_end())
```

<a id="sym-1926712"></a>

## llvm::SwitchInst::case_default

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2995 · function

```
CaseIt llvm::SwitchInst::case_default()
```

Возвращает результат CaseIt с аргументами this, DefaultPseudoIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2995–2997

```
2996 Возвращает CaseIt(this, DefaultPseudoIndex)
```

<a id="sym-1926713"></a>

## llvm::SwitchInst::case_default

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 2998 · function

```
ConstCaseIt llvm::SwitchInst::case_default() const
```

Возвращает результат ConstCaseIt с аргументами this, DefaultPseudoIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2998–3000

```
2999 Возвращает ConstCaseIt(this, DefaultPseudoIndex)
```

<a id="sym-1926714"></a>

## llvm::SwitchInst::findCaseValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3006 · function

```
CaseIt llvm::SwitchInst::findCaseValue(const ConstantInt * C)
```

AST · строки 3006–3011

```
3007 Цикл — for (CaseIt i = case_begin(), e = case_end(); i != e; ++i)
3008   Если (i.getCaseValue() == C)
3009     Возвращает i
3010 Возвращает case_default()
```

<a id="sym-1926715"></a>

## llvm::SwitchInst::findCaseValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3012 · function

```
ConstCaseIt llvm::SwitchInst::findCaseValue(const ConstantInt * C) const
```

AST · строки 3012–3017

```
3013 Цикл — for (ConstCaseIt i = case_begin(), e = case_end(); i != e; ++i)
3014   Если (i.getCaseValue() == C)
3015     Возвращает i
3016 Возвращает case_default()
```

<a id="sym-1926716"></a>

## llvm::SwitchInst::findCaseDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3021 · function

```
ConstantInt * llvm::SwitchInst::findCaseDest(BasicBlock * BB)
```

AST · строки 3021–3032

```
3022 Если (BB == getDefaultDest())
3022   Возвращает nullptr
3024 Объявляет — ConstantInt *CI = nullptr;
3025 Цикл — for (CaseIt i = case_begin(), e = case_end(); i != e; ++i)
3026   Если (i.getCaseSuccessor() == BB)
3027     Если (CI)
3027       Возвращает nullptr
3028     Иначе
3028       Записывает в CI значение i.getCaseValue()
3031 Возвращает CI
```

<a id="sym-1926717"></a>

## llvm::SwitchInst::addCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3038 · prototype

```
void llvm::SwitchInst::addCase(ConstantInt * OnVal,BasicBlock * Dest)
```

Комментарий исходника

```
addCase - Add an entry to the switch instruction...
Note:
This action invalidates case_end(). Old case_end() iterator will
point to the added case.
```

<a id="sym-1926718"></a>

## llvm::SwitchInst::removeCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3046 · prototype

```
void llvm::SwitchInst::removeCase(CaseIt i)
```

Комментарий исходника

```
removeCase - This method removes the specified case and its successor
from the switch instruction. Note that this operation may reorder the
remaining cases at index idx and above.
Note:
This action invalidates iterators for all cases following the one removed,
including the case_end() iterator.
```

<a id="sym-1926719"></a>

## llvm::SwitchInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3048 · function

```
unsigned llvm::SwitchInst::getNumSuccessors() const
```

AST · строки 3048–3048

```
3048 Возвращает getNumOperands()/2
```

<a id="sym-1926720"></a>

## llvm::SwitchInst::getSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3049 · function

```
BasicBlock * llvm::SwitchInst::getSuccessor(unsigned idx) const
```

AST · строки 3049–3052

```
3050 Вызывает assert(idx < getNumSuccessors() &&"Successor idx out of range for switch!")
3051 Возвращает cast<BasicBlock>(getOperand(idx*2+1))
```

<a id="sym-1926721"></a>

## llvm::SwitchInst::setSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3053 · function

```
void llvm::SwitchInst::setSuccessor(unsigned idx,BasicBlock * NewSucc)
```

AST · строки 3053–3056

```
3054 Вызывает assert(idx < getNumSuccessors() && "Successor # out of range for switch!")
3055 Вызывает setOperand(idx*2+1, (Value*)NewSucc)
```

<a id="sym-1926722"></a>

## llvm::SwitchInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3059 · function

```
bool llvm::SwitchInst::classof(const Instruction * I)
```

AST · строки 3059–3061

```
3060 Возвращает I->getOpcode() == Instruction::Switch
```

<a id="sym-1926723"></a>

## llvm::SwitchInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3062 · function

```
bool llvm::SwitchInst::classof(const Value * V)
```

AST · строки 3062–3064

```
3063 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926724"></a>

## llvm::SwitchInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3066 · prototype

```
BasicBlock * llvm::SwitchInst::getSuccessorV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926725"></a>

## llvm::SwitchInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3067 · prototype

```
unsigned llvm::SwitchInst::getNumSuccessorsV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926726"></a>

## llvm::SwitchInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3068 · prototype

```
void llvm::SwitchInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926727"></a>

## llvm::IndirectBrInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3086 · prototype

```
void * llvm::IndirectBrInst::operator new(size_t,unsigned)
```

Явное объявление · строки 3086–3086

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926728"></a>

## llvm::IndirectBrInst::IndirectBrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3092 · prototype

```
llvm::IndirectBrInst::IndirectBrInst(const IndirectBrInst & IBI)
```

Комментарий исходника

```
Operand[0]    = Value to switch on
Operand[1]    = Default basic block destination
Operand[2n  ] = Value to match
Operand[2n+1] = BasicBlock to go to on match
```

<a id="sym-1926729"></a>

## llvm::IndirectBrInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3093 · prototype

```
void llvm::IndirectBrInst::init(Value * Address,unsigned NumDests)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926730"></a>

## llvm::IndirectBrInst::growOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3094 · prototype

```
void llvm::IndirectBrInst::growOperands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926731"></a>

## llvm::IndirectBrInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3096 · function

```
void * llvm::IndirectBrInst::operator new(size_t s)
```

AST · строки 3096–3098

```
3097 Возвращает User::operator new(s)
```

<a id="sym-1926732"></a>

## llvm::IndirectBrInst::IndirectBrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3103 · prototype

```
llvm::IndirectBrInst::IndirectBrInst(Value * Address,unsigned NumDests,Instruction * InsertBefore)
```

Комментарий исходника

```
IndirectBrInst ctor - Create a new indirectbr instruction, specifying an
Address to jump to.  The number of expected destinations can be specified
here to make memory allocation more efficient.  This constructor can also
autoinsert before another instruction.
```

<a id="sym-1926733"></a>

## llvm::IndirectBrInst::IndirectBrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3109 · prototype

```
llvm::IndirectBrInst::IndirectBrInst(Value * Address,unsigned NumDests,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
IndirectBrInst ctor - Create a new indirectbr instruction, specifying an
Address to jump to.  The number of expected destinations can be specified
here to make memory allocation more efficient.  This constructor also
autoinserts at the end of the specified BasicBlock.
```

<a id="sym-1926734"></a>

## llvm::IndirectBrInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3113 · prototype

```
IndirectBrInst * llvm::IndirectBrInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926735"></a>

## llvm::IndirectBrInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3116 · function

```
IndirectBrInst * llvm::IndirectBrInst::Create(Value * Address,unsigned NumDests,Instruction * InsertBefore=nullptr)
```

AST · строки 3116–3119

```
3118 Возвращает new IndirectBrInst(Address, NumDests, InsertBefore)
```

<a id="sym-1926736"></a>

## llvm::IndirectBrInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3120 · function

```
IndirectBrInst * llvm::IndirectBrInst::Create(Value * Address,unsigned NumDests,BasicBlock * InsertAtEnd)
```

AST · строки 3120–3123

```
3122 Возвращает new IndirectBrInst(Address, NumDests, InsertAtEnd)
```

<a id="sym-1926737"></a>

## llvm::IndirectBrInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3126 · prototype

```
llvm::IndirectBrInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors.
```

<a id="sym-1926738"></a>

## llvm::IndirectBrInst::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3129 · function

```
Value * llvm::IndirectBrInst::getAddress()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3129–3129

```
3129 Возвращает getOperand(0)
```

<a id="sym-1926739"></a>

## llvm::IndirectBrInst::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3130 · function

```
const Value * llvm::IndirectBrInst::getAddress() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3130–3130

```
3130 Возвращает getOperand(0)
```

<a id="sym-1926740"></a>

## llvm::IndirectBrInst::setAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3131 · function

```
void llvm::IndirectBrInst::setAddress(Value * V)
```

Передаёт управление setOperand с аргументами 0, V. Сам вызов записан как отдельная инструкция.

AST · строки 3131–3131

```
3131 Вызывает setOperand(0, V)
```

<a id="sym-1926741"></a>

## llvm::IndirectBrInst::getNumDestinations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3136 · function

```
unsigned llvm::IndirectBrInst::getNumDestinations() const
```

AST · строки 3136–3136

```
3136 Возвращает getNumOperands()-1
```

<a id="sym-1926742"></a>

## llvm::IndirectBrInst::getDestination

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3139 · function

```
BasicBlock * llvm::IndirectBrInst::getDestination(unsigned i)
```

Возвращает результат getSuccessor с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3139–3139

```
3139 Возвращает getSuccessor(i)
```

<a id="sym-1926743"></a>

## llvm::IndirectBrInst::getDestination

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3140 · function

```
const BasicBlock * llvm::IndirectBrInst::getDestination(unsigned i) const
```

Возвращает результат getSuccessor с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3140–3140

```
3140 Возвращает getSuccessor(i)
```

<a id="sym-1926744"></a>

## llvm::IndirectBrInst::addDestination

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3144 · prototype

```
void llvm::IndirectBrInst::addDestination(BasicBlock * Dest)
```

Комментарий исходника

```
addDestination - Add a destination.
```

<a id="sym-1926745"></a>

## llvm::IndirectBrInst::removeDestination

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3148 · prototype

```
void llvm::IndirectBrInst::removeDestination(unsigned i)
```

Комментарий исходника

```
removeDestination - This method removes the specified successor from the
indirectbr instruction.
```

<a id="sym-1926746"></a>

## llvm::IndirectBrInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3150 · function

```
unsigned llvm::IndirectBrInst::getNumSuccessors() const
```

AST · строки 3150–3150

```
3150 Возвращает getNumOperands()-1
```

<a id="sym-1926747"></a>

## llvm::IndirectBrInst::getSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3151 · function

```
BasicBlock * llvm::IndirectBrInst::getSuccessor(unsigned i) const
```

AST · строки 3151–3153

```
3152 Возвращает cast<BasicBlock>(getOperand(i+1))
```

<a id="sym-1926748"></a>

## llvm::IndirectBrInst::setSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3154 · function

```
void llvm::IndirectBrInst::setSuccessor(unsigned i,BasicBlock * NewSucc)
```

AST · строки 3154–3156

```
3155 Вызывает setOperand(i+1, (Value*)NewSucc)
```

<a id="sym-1926749"></a>

## llvm::IndirectBrInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3159 · function

```
bool llvm::IndirectBrInst::classof(const Instruction * I)
```

AST · строки 3159–3161

```
3160 Возвращает I->getOpcode() == Instruction::IndirectBr
```

<a id="sym-1926750"></a>

## llvm::IndirectBrInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3162 · function

```
bool llvm::IndirectBrInst::classof(const Value * V)
```

AST · строки 3162–3164

```
3163 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926751"></a>

## llvm::IndirectBrInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3166 · prototype

```
BasicBlock * llvm::IndirectBrInst::getSuccessorV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926752"></a>

## llvm::IndirectBrInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3167 · prototype

```
unsigned llvm::IndirectBrInst::getNumSuccessorsV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926753"></a>

## llvm::IndirectBrInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3168 · prototype

```
void llvm::IndirectBrInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926754"></a>

## llvm::InvokeInst::InvokeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3188 · prototype

```
llvm::InvokeInst::InvokeInst(const InvokeInst & BI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926755"></a>

## llvm::InvokeInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3189 · function

```
void llvm::InvokeInst::init(Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,const Twine & NameStr)
```

AST · строки 3189–3194

```
3191 Вызывает init(cast<FunctionType>( cast<PointerType>(Func->getType())->getElementType()), Func, IfNormal, IfException, Args, NameStr)
```

<a id="sym-1926756"></a>

## llvm::InvokeInst::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3195 · prototype

```
void llvm::InvokeInst::init(FunctionType * FTy,Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,const Twine & NameStr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-1927.md#sym-1926824) · [строка 3510](symbols-1927.md#sym-1926825)

<a id="sym-1926757"></a>

## llvm::InvokeInst::InvokeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3202 · function

```
llvm::InvokeInst::InvokeInst(Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,unsigned Values,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 3202–3208

```
3205 Инициализирует — : InvokeInst(cast<FunctionType>( cast<PointerType>(Func->getType())->getElementType()), Func, IfNormal, IfException, Args, Values, NameStr, InsertBefore)
3208 Пустое тело функции.
```

<a id="sym-1926758"></a>

## llvm::InvokeInst::InvokeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3210 · prototype

```
llvm::InvokeInst::InvokeInst(FunctionType * Ty,Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,unsigned Values,const Twine & NameStr,Instruction * InsertBefore)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926824)

<a id="sym-1926759"></a>

## llvm::InvokeInst::InvokeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3217 · prototype

```
llvm::InvokeInst::InvokeInst(Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,unsigned Values,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

[Разбор связанной реализации](symbols-1927.md#sym-1926825)

Комментарий исходника

```
Construct an InvokeInst given a range of arguments.

\brief Construct an InvokeInst from a range of arguments
```

<a id="sym-1926760"></a>

## llvm::InvokeInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3223 · prototype

```
InvokeInst * llvm::InvokeInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926761"></a>

## llvm::InvokeInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3226 · function

```
InvokeInst * llvm::InvokeInst::Create(Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 3226–3233

```
3230 Возвращает Create(cast<FunctionType>( cast<PointerType>(Func->getType())->getElementType()), Func, IfNormal, IfException, Args, NameStr, InsertBefore)
```

<a id="sym-1926762"></a>

## llvm::InvokeInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3234 · function

```
InvokeInst * llvm::InvokeInst::Create(FunctionType * Ty,Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

AST · строки 3234–3241

```
3238 Объявляет — unsigned Values = unsigned(Args.size()) + 3;
3239 Возвращает new (Values) InvokeInst(Ty, Func, IfNormal, IfException, Args, Values, NameStr, InsertBefore)
```

<a id="sym-1926763"></a>

## llvm::InvokeInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3242 · function

```
InvokeInst * llvm::InvokeInst::Create(Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 3242–3249

```
3246 Объявляет — unsigned Values = unsigned(Args.size()) + 3;
3247 Возвращает new(Values) InvokeInst(Func, IfNormal, IfException, Args, Values, NameStr, InsertAtEnd)
```

<a id="sym-1926764"></a>

## llvm::InvokeInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3252 · prototype

```
llvm::InvokeInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1926765"></a>

## llvm::InvokeInst::getFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3254 · function

```
FunctionType * llvm::InvokeInst::getFunctionType() const
```

AST · строки 3254–3254

```
3254 Возвращает FTy
```

<a id="sym-1926766"></a>

## llvm::InvokeInst::mutateFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3256 · function

```
void llvm::InvokeInst::mutateFunctionType(FunctionType * FTy)
```

AST · строки 3256–3259

```
3257 Вызывает mutateType(FTy->getReturnType())
3258 Записывает в this->FTy значение FTy
```

<a id="sym-1926767"></a>

## llvm::InvokeInst::getNumArgOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3263 · function

```
unsigned llvm::InvokeInst::getNumArgOperands() const
```

AST · строки 3263–3263

```
3263 Возвращает getNumOperands() - 3
```

<a id="sym-1926768"></a>

## llvm::InvokeInst::getArgOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3267 · function

```
Value * llvm::InvokeInst::getArgOperand(unsigned i) const
```

Возвращает результат getOperand с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3267–3267

```
3267 Возвращает getOperand(i)
```

<a id="sym-1926769"></a>

## llvm::InvokeInst::setArgOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3268 · function

```
void llvm::InvokeInst::setArgOperand(unsigned i,Value * v)
```

Передаёт управление setOperand с аргументами i, v. Сам вызов записан как отдельная инструкция.

AST · строки 3268–3268

```
3268 Вызывает setOperand(i, v)
```

<a id="sym-1926770"></a>

## llvm::InvokeInst::arg_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3271 · function

```
iterator_range<op_iterator> llvm::InvokeInst::arg_operands()
```

AST · строки 3271–3273

```
3272 Возвращает iterator_range<op_iterator>(op_begin(), op_end() - 3)
```

<a id="sym-1926771"></a>

## llvm::InvokeInst::arg_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3276 · function

```
iterator_range<const_op_iterator> llvm::InvokeInst::arg_operands() const
```

AST · строки 3276–3278

```
3277 Возвращает iterator_range<const_op_iterator>(op_begin(), op_end() - 3)
```

<a id="sym-1926772"></a>

## llvm::InvokeInst::getArgOperandUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3281 · function

```
const Use & llvm::InvokeInst::getArgOperandUse(unsigned i) const
```

Возвращает результат getOperandUse с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3281–3281

```
3281 Возвращает getOperandUse(i)
```

<a id="sym-1926773"></a>

## llvm::InvokeInst::getArgOperandUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3282 · function

```
Use & llvm::InvokeInst::getArgOperandUse(unsigned i)
```

Возвращает результат getOperandUse с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3282–3282

```
3282 Возвращает getOperandUse(i)
```

<a id="sym-1926774"></a>

## llvm::InvokeInst::getCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3286 · function

```
CallingConv::ID llvm::InvokeInst::getCallingConv() const
```

AST · строки 3286–3288

```
3287 Возвращает static_cast<CallingConv::ID>(getSubclassDataFromInstruction())
```

<a id="sym-1926775"></a>

## llvm::InvokeInst::setCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3289 · function

```
void llvm::InvokeInst::setCallingConv(CallingConv::ID CC)
```

AST · строки 3289–3291

```
3290 Вызывает setInstructionSubclassData(static_cast<unsigned>(CC))
```

<a id="sym-1926776"></a>

## llvm::InvokeInst::getAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3295 · function

```
const AttributeSet & llvm::InvokeInst::getAttributes() const
```

Границы Ctags · строки 3295–3295

```
3295 Возвращает AttributeList
```

<a id="sym-1926777"></a>

## llvm::InvokeInst::setAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3299 · function

```
void llvm::InvokeInst::setAttributes(const AttributeSet & Attrs)
```

Выполняет присваивание AttributeList из Attrs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3299–3299

```
3299 Записывает в AttributeList значение Attrs
```

<a id="sym-1926778"></a>

## llvm::InvokeInst::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3302 · prototype

```
void llvm::InvokeInst::addAttribute(unsigned i,Attribute::AttrKind attr)
```

Комментарий исходника

```
addAttribute - adds the attribute to the list of attributes.
```

<a id="sym-1926779"></a>

## llvm::InvokeInst::removeAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3305 · prototype

```
void llvm::InvokeInst::removeAttribute(unsigned i,Attribute attr)
```

Комментарий исходника

```
removeAttribute - removes the attribute from the list of attributes.
```

<a id="sym-1926780"></a>

## llvm::InvokeInst::addDereferenceableAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3308 · prototype

```
void llvm::InvokeInst::addDereferenceableAttr(unsigned i,uint64_t Bytes)
```

Комментарий исходника

```
\brief adds the dereferenceable attribute to the list of attributes.
```

<a id="sym-1926781"></a>

## llvm::InvokeInst::addDereferenceableOrNullAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3312 · prototype

```
void llvm::InvokeInst::addDereferenceableOrNullAttr(unsigned i,uint64_t Bytes)
```

Комментарий исходника

```
\brief adds the dereferenceable_or_null attribute to the list of
attributes.
```

<a id="sym-1926782"></a>

## llvm::InvokeInst::hasFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3315 · function

```
bool llvm::InvokeInst::hasFnAttr(Attribute::AttrKind A) const
```

AST · строки 3315–3319

```
3316 Вызывает assert(A != Attribute::NoBuiltin && "Use CallInst::isNoBuiltin() to check for Attribute::NoBuiltin")
3318 Возвращает hasFnAttrImpl(A)
```

<a id="sym-1926783"></a>

## llvm::InvokeInst::paramHasAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3322 · prototype

```
bool llvm::InvokeInst::paramHasAttr(unsigned i,Attribute::AttrKind A) const
```

Комментарий исходника

```
\brief Determine whether the call or the callee has the given attributes.
```

<a id="sym-1926784"></a>

## llvm::InvokeInst::getParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3325 · function

```
unsigned llvm::InvokeInst::getParamAlignment(unsigned i) const
```

Возвращает результат AttributeList.getParamAlignment с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3325–3327

```
3326 Возвращает AttributeList.getParamAlignment(i)
```

<a id="sym-1926785"></a>

## llvm::InvokeInst::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3331 · function

```
uint64_t llvm::InvokeInst::getDereferenceableBytes(unsigned i) const
```

Возвращает результат AttributeList.getDereferenceableBytes с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3331–3333

```
3332 Возвращает AttributeList.getDereferenceableBytes(i)
```

<a id="sym-1926786"></a>

## llvm::InvokeInst::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3337 · function

```
uint64_t llvm::InvokeInst::getDereferenceableOrNullBytes(unsigned i) const
```

Возвращает результат AttributeList.getDereferenceableOrNullBytes с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3337–3339

```
3338 Возвращает AttributeList.getDereferenceableOrNullBytes(i)
```

<a id="sym-1926787"></a>

## llvm::InvokeInst::isNoBuiltin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3343 · function

```
bool llvm::InvokeInst::isNoBuiltin() const
```

AST · строки 3343–3348

```
3346 Возвращает hasFnAttrImpl(Attribute::NoBuiltin) && !hasFnAttrImpl(Attribute::Builtin)
```

<a id="sym-1926788"></a>

## llvm::InvokeInst::isNoInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3351 · function

```
bool llvm::InvokeInst::isNoInline() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoInline. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3351–3351

```
3351 Возвращает hasFnAttr(Attribute::NoInline)
```

<a id="sym-1926789"></a>

## llvm::InvokeInst::setIsNoInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3352 · function

```
void llvm::InvokeInst::setIsNoInline()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoInline. Сам вызов записан как отдельная инструкция.

AST · строки 3352–3354

```
3353 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoInline)
```

<a id="sym-1926790"></a>

## llvm::InvokeInst::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3357 · function

```
bool llvm::InvokeInst::doesNotAccessMemory() const
```

Возвращает результат hasFnAttr с аргументами Attribute::ReadNone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3357–3359

```
3358 Возвращает hasFnAttr(Attribute::ReadNone)
```

<a id="sym-1926791"></a>

## llvm::InvokeInst::setDoesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3360 · function

```
void llvm::InvokeInst::setDoesNotAccessMemory()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ReadNone. Сам вызов записан как отдельная инструкция.

AST · строки 3360–3362

```
3361 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::ReadNone)
```

<a id="sym-1926792"></a>

## llvm::InvokeInst::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3365 · function

```
bool llvm::InvokeInst::onlyReadsMemory() const
```

AST · строки 3365–3367

```
3366 Возвращает doesNotAccessMemory() || hasFnAttr(Attribute::ReadOnly)
```

<a id="sym-1926793"></a>

## llvm::InvokeInst::setOnlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3368 · function

```
void llvm::InvokeInst::setOnlyReadsMemory()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 3368–3370

```
3369 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::ReadOnly)
```

<a id="sym-1926794"></a>

## llvm::InvokeInst::onlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3374 · function

```
bool llvm::InvokeInst::onlyAccessesArgMemory() const
```

Возвращает результат hasFnAttr с аргументами Attribute::ArgMemOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3374–3376

```
3375 Возвращает hasFnAttr(Attribute::ArgMemOnly)
```

<a id="sym-1926795"></a>

## llvm::InvokeInst::setOnlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3377 · function

```
void llvm::InvokeInst::setOnlyAccessesArgMemory()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::ArgMemOnly. Сам вызов записан как отдельная инструкция.

AST · строки 3377–3379

```
3378 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::ArgMemOnly)
```

<a id="sym-1926796"></a>

## llvm::InvokeInst::doesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3382 · function

```
bool llvm::InvokeInst::doesNotReturn() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoReturn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3382–3382

```
3382 Возвращает hasFnAttr(Attribute::NoReturn)
```

<a id="sym-1926797"></a>

## llvm::InvokeInst::setDoesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3383 · function

```
void llvm::InvokeInst::setDoesNotReturn()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoReturn. Сам вызов записан как отдельная инструкция.

AST · строки 3383–3385

```
3384 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoReturn)
```

<a id="sym-1926798"></a>

## llvm::InvokeInst::doesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3388 · function

```
bool llvm::InvokeInst::doesNotThrow() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoUnwind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3388–3388

```
3388 Возвращает hasFnAttr(Attribute::NoUnwind)
```

<a id="sym-1926799"></a>

## llvm::InvokeInst::setDoesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3389 · function

```
void llvm::InvokeInst::setDoesNotThrow()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoUnwind. Сам вызов записан как отдельная инструкция.

AST · строки 3389–3391

```
3390 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoUnwind)
```

<a id="sym-1926800"></a>

## llvm::InvokeInst::cannotDuplicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3394 · function

```
bool llvm::InvokeInst::cannotDuplicate() const
```

Возвращает результат hasFnAttr с аргументами Attribute::NoDuplicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3394–3394

```
3394 Возвращает hasFnAttr(Attribute::NoDuplicate)
```

<a id="sym-1926801"></a>

## llvm::InvokeInst::setCannotDuplicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3395 · function

```
void llvm::InvokeInst::setCannotDuplicate()
```

Передаёт управление addAttribute с аргументами AttributeSet::FunctionIndex, Attribute::NoDuplicate. Сам вызов записан как отдельная инструкция.

AST · строки 3395–3397

```
3396 Вызывает addAttribute(AttributeSet::FunctionIndex, Attribute::NoDuplicate)
```

<a id="sym-1926802"></a>

## llvm::InvokeInst::hasStructRetAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3401 · function

```
bool llvm::InvokeInst::hasStructRetAttr() const
```

Возвращает результат paramHasAttr с аргументами 1, Attribute::StructRet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3401–3404

```
3403 Возвращает paramHasAttr(1, Attribute::StructRet)
```

<a id="sym-1926803"></a>

## llvm::InvokeInst::hasByValArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3407 · function

```
bool llvm::InvokeInst::hasByValArgument() const
```

Возвращает результат AttributeList.hasAttrSomewhere с аргументами Attribute::ByVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3407–3409

```
3408 Возвращает AttributeList.hasAttrSomewhere(Attribute::ByVal)
```

<a id="sym-1926804"></a>

## llvm::InvokeInst::getCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3414 · function

```
Function * llvm::InvokeInst::getCalledFunction() const
```

AST · строки 3414–3416

```
3415 Возвращает dyn_cast<Function>(Op<-3>())
```

<a id="sym-1926805"></a>

## llvm::InvokeInst::getCalledValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3420 · function

```
const Value * llvm::InvokeInst::getCalledValue() const
```

AST · строки 3420–3420

```
3420 Возвращает Op<-3>()
```

<a id="sym-1926806"></a>

## llvm::InvokeInst::getCalledValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3421 · function

```
Value * llvm::InvokeInst::getCalledValue()
```

AST · строки 3421–3421

```
3421 Возвращает Op<-3>()
```

<a id="sym-1926807"></a>

## llvm::InvokeInst::setCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3424 · function

```
void llvm::InvokeInst::setCalledFunction(Value * Fn)
```

AST · строки 3424–3428

```
3425 Вызывает setCalledFunction( cast<FunctionType>(cast<PointerType>(Fn->getType())->getElementType()), Fn)
```

<a id="sym-1926808"></a>

## llvm::InvokeInst::setCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3429 · function

```
void llvm::InvokeInst::setCalledFunction(FunctionType * FTy,Value * Fn)
```

AST · строки 3429–3434

```
3430 Записывает в this->FTy значение FTy
3431 Вызывает assert(FTy == cast<FunctionType>( cast<PointerType>(Fn->getType())->getElementType()))
3433 Записывает в Op<-3>() значение Fn
```

<a id="sym-1926809"></a>

## llvm::InvokeInst::getNormalDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3437 · function

```
BasicBlock * llvm::InvokeInst::getNormalDest() const
```

AST · строки 3437–3439

```
3438 Возвращает cast<BasicBlock>(Op<-2>())
```

<a id="sym-1926810"></a>

## llvm::InvokeInst::getUnwindDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3440 · function

```
BasicBlock * llvm::InvokeInst::getUnwindDest() const
```

AST · строки 3440–3442

```
3441 Возвращает cast<BasicBlock>(Op<-1>())
```

<a id="sym-1926811"></a>

## llvm::InvokeInst::setNormalDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3443 · function

```
void llvm::InvokeInst::setNormalDest(BasicBlock * B)
```

AST · строки 3443–3445

```
3444 Записывает в Op<-2>() значение reinterpret_cast<Value*>(B)
```

<a id="sym-1926812"></a>

## llvm::InvokeInst::setUnwindDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3446 · function

```
void llvm::InvokeInst::setUnwindDest(BasicBlock * B)
```

AST · строки 3446–3448

```
3447 Записывает в Op<-1>() значение reinterpret_cast<Value*>(B)
```

<a id="sym-1926813"></a>

## llvm::InvokeInst::getLandingPadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3452 · prototype

```
LandingPadInst * llvm::InvokeInst::getLandingPadInst() const
```

Комментарий исходника

```
getLandingPadInst - Get the landingpad instruction from the landing pad
block (the unwind destination).
```

<a id="sym-1926814"></a>

## llvm::InvokeInst::getSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3454 · function

```
BasicBlock * llvm::InvokeInst::getSuccessor(unsigned i) const
```

AST · строки 3454–3457

```
3455 Вызывает assert(i < 2 && "Successor # out of range for invoke!")
3456 Возвращает i == 0 ? getNormalDest() : getUnwindDest()
```

<a id="sym-1926815"></a>

## llvm::InvokeInst::setSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3459 · function

```
void llvm::InvokeInst::setSuccessor(unsigned idx,BasicBlock * NewSucc)
```

AST · строки 3459–3462

```
3460 Вызывает assert(idx < 2 && "Successor # out of range for invoke!")
3461 Записывает в *(&Op<-2>() + idx) значение reinterpret_cast<Value*>(NewSucc)
```

<a id="sym-1926816"></a>

## llvm::InvokeInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3464 · function

```
unsigned llvm::InvokeInst::getNumSuccessors() const
```

AST · строки 3464–3464

```
3464 Возвращает 2
```

<a id="sym-1926817"></a>

## llvm::InvokeInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3467 · function

```
bool llvm::InvokeInst::classof(const Instruction * I)
```

AST · строки 3467–3469

```
3468 Возвращает (I->getOpcode() == Instruction::Invoke)
```

<a id="sym-1926818"></a>

## llvm::InvokeInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3470 · function

```
bool llvm::InvokeInst::classof(const Value * V)
```

AST · строки 3470–3472

```
3471 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926819"></a>

## llvm::InvokeInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3475 · prototype

```
BasicBlock * llvm::InvokeInst::getSuccessorV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926820"></a>

## llvm::InvokeInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3476 · prototype

```
unsigned llvm::InvokeInst::getNumSuccessorsV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926821"></a>

## llvm::InvokeInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3477 · prototype

```
void llvm::InvokeInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926822"></a>

## llvm::InvokeInst::hasFnAttrImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3479 · prototype

```
bool llvm::InvokeInst::hasFnAttrImpl(Attribute::AttrKind A) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3318](symbols-1927.md#sym-1926782) · [строка 3346](symbols-1927.md#sym-1926787)

<a id="sym-1926823"></a>

## llvm::InvokeInst::setInstructionSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3483 · function

```
void llvm::InvokeInst::setInstructionSubclassData(unsigned short D)
```

Передаёт управление Instruction::setInstructionSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 3483–3485

```
3484 Вызывает Instruction::setInstructionSubclassData(D)
```

<a id="sym-1926824"></a>

## llvm::InvokeInst::InvokeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3492 · function

```
llvm::InvokeInst::InvokeInst(FunctionType * Ty,Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,unsigned Values,const Twine & NameStr,Instruction * InsertBefore)
```

AST · строки 3492–3500

```
3496 Инициализирует — : TerminatorInst(Ty->getReturnType(), Instruction::Invoke, OperandTraits<InvokeInst>::op_end(this) - Values, Values, InsertBefore)
3499 Вызывает init(Ty, Func, IfNormal, IfException, Args, NameStr)
```

<a id="sym-1926825"></a>

## llvm::InvokeInst::InvokeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3501 · function

```
llvm::InvokeInst::InvokeInst(Value * Func,BasicBlock * IfNormal,BasicBlock * IfException,ArrayRef<Value * > Args,unsigned Values,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

AST · строки 3501–3511

```
3505 Инициализирует — : TerminatorInst(cast<FunctionType>(cast<PointerType>(Func->getType()) ->getElementType())->getReturnType(), Instruction::Invoke, OperandTraits<InvokeInst>::op_end(this) - Values, Values, InsertAtEnd)
3510 Вызывает init(Func, IfNormal, IfException, Args, NameStr)
```

<a id="sym-1926826"></a>

## llvm::ResumeInst::ResumeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3523 · prototype

```
llvm::ResumeInst::ResumeInst(const ResumeInst & RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926827"></a>

## llvm::ResumeInst::ResumeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3525 · prototype

```
llvm::ResumeInst::ResumeInst(Value * Exn,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926828"></a>

## llvm::ResumeInst::ResumeInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3526 · prototype

```
llvm::ResumeInst::ResumeInst(Value * Exn,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926829"></a>

## llvm::ResumeInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3530 · prototype

```
ResumeInst * llvm::ResumeInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926830"></a>

## llvm::ResumeInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3533 · function

```
ResumeInst * llvm::ResumeInst::Create(Value * Exn,Instruction * InsertBefore=nullptr)
```

AST · строки 3533–3535

```
3534 Возвращает new(1) ResumeInst(Exn, InsertBefore)
```

<a id="sym-1926831"></a>

## llvm::ResumeInst::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3536 · function

```
ResumeInst * llvm::ResumeInst::Create(Value * Exn,BasicBlock * InsertAtEnd)
```

AST · строки 3536–3538

```
3537 Возвращает new(1) ResumeInst(Exn, InsertAtEnd)
```

<a id="sym-1926832"></a>

## llvm::ResumeInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3541 · prototype

```
llvm::ResumeInst::DECLARE_TRANSPARENT_OPERAND_ACCESSORS(Value)
```

[Одноимённые определения макроса](macros.md#macro-373)

Комментарий исходника

```
Provide fast operand accessors
```

<a id="sym-1926833"></a>

## llvm::ResumeInst::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3544 · function

```
Value * llvm::ResumeInst::getValue() const
```

AST · строки 3544–3544

```
3544 Возвращает Op<0>()
```

<a id="sym-1926834"></a>

## llvm::ResumeInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3546 · function

```
unsigned llvm::ResumeInst::getNumSuccessors() const
```

AST · строки 3546–3546

```
3546 Возвращает 0
```

<a id="sym-1926835"></a>

## llvm::ResumeInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3549 · function

```
bool llvm::ResumeInst::classof(const Instruction * I)
```

AST · строки 3549–3551

```
3550 Возвращает I->getOpcode() == Instruction::Resume
```

<a id="sym-1926836"></a>

## llvm::ResumeInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3552 · function

```
bool llvm::ResumeInst::classof(const Value * V)
```

AST · строки 3552–3554

```
3553 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926837"></a>

## llvm::ResumeInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3556 · prototype

```
BasicBlock * llvm::ResumeInst::getSuccessorV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926838"></a>

## llvm::ResumeInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3557 · prototype

```
unsigned llvm::ResumeInst::getNumSuccessorsV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926839"></a>

## llvm::ResumeInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3558 · prototype

```
void llvm::ResumeInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926840"></a>

## llvm::UnreachableInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3578 · prototype

```
void * llvm::UnreachableInst::operator new(size_t,unsigned)
```

Явное объявление · строки 3578–3578

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926841"></a>

## llvm::UnreachableInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3582 · prototype

```
UnreachableInst * llvm::UnreachableInst::cloneImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926842"></a>

## llvm::UnreachableInst::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3586 · function

```
void * llvm::UnreachableInst::operator new(size_t s)
```

AST · строки 3586–3588

```
3587 Возвращает User::operator new(s, 0)
```

<a id="sym-1926843"></a>

## llvm::UnreachableInst::UnreachableInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3589 · prototype

```
llvm::UnreachableInst::UnreachableInst(LLVMContext & C,Instruction * InsertBefore=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926844"></a>

## llvm::UnreachableInst::UnreachableInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3590 · prototype

```
llvm::UnreachableInst::UnreachableInst(LLVMContext & C,BasicBlock * InsertAtEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926845"></a>

## llvm::UnreachableInst::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3592 · function

```
unsigned llvm::UnreachableInst::getNumSuccessors() const
```

AST · строки 3592–3592

```
3592 Возвращает 0
```

<a id="sym-1926846"></a>

## llvm::UnreachableInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3595 · function

```
bool llvm::UnreachableInst::classof(const Instruction * I)
```

AST · строки 3595–3597

```
3596 Возвращает I->getOpcode() == Instruction::Unreachable
```

<a id="sym-1926847"></a>

## llvm::UnreachableInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3598 · function

```
bool llvm::UnreachableInst::classof(const Value * V)
```

AST · строки 3598–3600

```
3599 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926848"></a>

## llvm::UnreachableInst::getSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3602 · prototype

```
BasicBlock * llvm::UnreachableInst::getSuccessorV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926849"></a>

## llvm::UnreachableInst::getNumSuccessorsV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3603 · prototype

```
unsigned llvm::UnreachableInst::getNumSuccessorsV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926850"></a>

## llvm::UnreachableInst::setSuccessorV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3604 · prototype

```
void llvm::UnreachableInst::setSuccessorV(unsigned idx,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926851"></a>

## llvm::TruncInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3617 · prototype

```
TruncInst * llvm::TruncInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical TruncInst
```

<a id="sym-1926852"></a>

## llvm::TruncInst::TruncInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3621 · prototype

```
llvm::TruncInst::TruncInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926853"></a>

## llvm::TruncInst::TruncInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3629 · prototype

```
llvm::TruncInst::TruncInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926854"></a>

## llvm::TruncInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3637 · function

```
bool llvm::TruncInst::classof(const Instruction * I)
```

AST · строки 3637–3639

```
3638 Возвращает I->getOpcode() == Trunc
```

<a id="sym-1926855"></a>

## llvm::TruncInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3640 · function

```
bool llvm::TruncInst::classof(const Value * V)
```

AST · строки 3640–3642

```
3641 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926856"></a>

## llvm::ZExtInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3655 · prototype

```
ZExtInst * llvm::ZExtInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical ZExtInst
```

<a id="sym-1926857"></a>

## llvm::ZExtInst::ZExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3659 · prototype

```
llvm::ZExtInst::ZExtInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926858"></a>

## llvm::ZExtInst::ZExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3667 · prototype

```
llvm::ZExtInst::ZExtInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end semantics.
```

<a id="sym-1926859"></a>

## llvm::ZExtInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3675 · function

```
bool llvm::ZExtInst::classof(const Instruction * I)
```

AST · строки 3675–3677

```
3676 Возвращает I->getOpcode() == ZExt
```

<a id="sym-1926860"></a>

## llvm::ZExtInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3678 · function

```
bool llvm::ZExtInst::classof(const Value * V)
```

AST · строки 3678–3680

```
3679 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926861"></a>

## llvm::SExtInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3693 · prototype

```
SExtInst * llvm::SExtInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical SExtInst
```

<a id="sym-1926862"></a>

## llvm::SExtInst::SExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3697 · prototype

```
llvm::SExtInst::SExtInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926863"></a>

## llvm::SExtInst::SExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3705 · prototype

```
llvm::SExtInst::SExtInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926864"></a>

## llvm::SExtInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3713 · function

```
bool llvm::SExtInst::classof(const Instruction * I)
```

AST · строки 3713–3715

```
3714 Возвращает I->getOpcode() == SExt
```

<a id="sym-1926865"></a>

## llvm::SExtInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3716 · function

```
bool llvm::SExtInst::classof(const Value * V)
```

AST · строки 3716–3718

```
3717 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926866"></a>

## llvm::FPTruncInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3731 · prototype

```
FPTruncInst * llvm::FPTruncInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical FPTruncInst
```

<a id="sym-1926867"></a>

## llvm::FPTruncInst::FPTruncInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3735 · prototype

```
llvm::FPTruncInst::FPTruncInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926868"></a>

## llvm::FPTruncInst::FPTruncInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3743 · prototype

```
llvm::FPTruncInst::FPTruncInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926869"></a>

## llvm::FPTruncInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3751 · function

```
bool llvm::FPTruncInst::classof(const Instruction * I)
```

AST · строки 3751–3753

```
3752 Возвращает I->getOpcode() == FPTrunc
```

<a id="sym-1926870"></a>

## llvm::FPTruncInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3754 · function

```
bool llvm::FPTruncInst::classof(const Value * V)
```

AST · строки 3754–3756

```
3755 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926871"></a>

## llvm::FPExtInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3769 · prototype

```
FPExtInst * llvm::FPExtInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical FPExtInst
```

<a id="sym-1926872"></a>

## llvm::FPExtInst::FPExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3773 · prototype

```
llvm::FPExtInst::FPExtInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926873"></a>

## llvm::FPExtInst::FPExtInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3781 · prototype

```
llvm::FPExtInst::FPExtInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926874"></a>

## llvm::FPExtInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3789 · function

```
bool llvm::FPExtInst::classof(const Instruction * I)
```

AST · строки 3789–3791

```
3790 Возвращает I->getOpcode() == FPExt
```

<a id="sym-1926875"></a>

## llvm::FPExtInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3792 · function

```
bool llvm::FPExtInst::classof(const Value * V)
```

AST · строки 3792–3794

```
3793 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926876"></a>

## llvm::UIToFPInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3807 · prototype

```
UIToFPInst * llvm::UIToFPInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical UIToFPInst
```

<a id="sym-1926877"></a>

## llvm::UIToFPInst::UIToFPInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3811 · prototype

```
llvm::UIToFPInst::UIToFPInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926878"></a>

## llvm::UIToFPInst::UIToFPInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3819 · prototype

```
llvm::UIToFPInst::UIToFPInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926879"></a>

## llvm::UIToFPInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3827 · function

```
bool llvm::UIToFPInst::classof(const Instruction * I)
```

AST · строки 3827–3829

```
3828 Возвращает I->getOpcode() == UIToFP
```

<a id="sym-1926880"></a>

## llvm::UIToFPInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3830 · function

```
bool llvm::UIToFPInst::classof(const Value * V)
```

AST · строки 3830–3832

```
3831 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926881"></a>

## llvm::SIToFPInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3845 · prototype

```
SIToFPInst * llvm::SIToFPInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical SIToFPInst
```

<a id="sym-1926882"></a>

## llvm::SIToFPInst::SIToFPInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3849 · prototype

```
llvm::SIToFPInst::SIToFPInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926883"></a>

## llvm::SIToFPInst::SIToFPInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3857 · prototype

```
llvm::SIToFPInst::SIToFPInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926884"></a>

## llvm::SIToFPInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3865 · function

```
bool llvm::SIToFPInst::classof(const Instruction * I)
```

AST · строки 3865–3867

```
3866 Возвращает I->getOpcode() == SIToFP
```

<a id="sym-1926885"></a>

## llvm::SIToFPInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3868 · function

```
bool llvm::SIToFPInst::classof(const Value * V)
```

AST · строки 3868–3870

```
3869 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926886"></a>

## llvm::FPToUIInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3883 · prototype

```
FPToUIInst * llvm::FPToUIInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical FPToUIInst
```

<a id="sym-1926887"></a>

## llvm::FPToUIInst::FPToUIInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3887 · prototype

```
llvm::FPToUIInst::FPToUIInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926888"></a>

## llvm::FPToUIInst::FPToUIInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3895 · prototype

```
llvm::FPToUIInst::FPToUIInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926889"></a>

## llvm::FPToUIInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3903 · function

```
bool llvm::FPToUIInst::classof(const Instruction * I)
```

AST · строки 3903–3905

```
3904 Возвращает I->getOpcode() == FPToUI
```

<a id="sym-1926890"></a>

## llvm::FPToUIInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3906 · function

```
bool llvm::FPToUIInst::classof(const Value * V)
```

AST · строки 3906–3908

```
3907 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926891"></a>

## llvm::FPToSIInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3921 · prototype

```
FPToSIInst * llvm::FPToSIInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical FPToSIInst
```

<a id="sym-1926892"></a>

## llvm::FPToSIInst::FPToSIInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3925 · prototype

```
llvm::FPToSIInst::FPToSIInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926893"></a>

## llvm::FPToSIInst::FPToSIInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3933 · prototype

```
llvm::FPToSIInst::FPToSIInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926894"></a>

## llvm::FPToSIInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3941 · function

```
bool llvm::FPToSIInst::classof(const Instruction * I)
```

AST · строки 3941–3943

```
3942 Возвращает I->getOpcode() == FPToSI
```

<a id="sym-1926895"></a>

## llvm::FPToSIInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3944 · function

```
bool llvm::FPToSIInst::classof(const Value * V)
```

AST · строки 3944–3946

```
3945 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926896"></a>

## llvm::IntToPtrInst::IntToPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3957 · prototype

```
llvm::IntToPtrInst::IntToPtrInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926897"></a>

## llvm::IntToPtrInst::IntToPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3965 · prototype

```
llvm::IntToPtrInst::IntToPtrInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926898"></a>

## llvm::IntToPtrInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3975 · prototype

```
IntToPtrInst * llvm::IntToPtrInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical IntToPtrInst
```

<a id="sym-1926899"></a>

## llvm::IntToPtrInst::getAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3978 · function

```
unsigned llvm::IntToPtrInst::getAddressSpace() const
```

AST · строки 3978–3980

```
3979 Возвращает getType()->getPointerAddressSpace()
```

<a id="sym-1926900"></a>

## llvm::IntToPtrInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3983 · function

```
bool llvm::IntToPtrInst::classof(const Instruction * I)
```

AST · строки 3983–3985

```
3984 Возвращает I->getOpcode() == IntToPtr
```

<a id="sym-1926901"></a>

## llvm::IntToPtrInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 3986 · function

```
bool llvm::IntToPtrInst::classof(const Value * V)
```

AST · строки 3986–3988

```
3987 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926902"></a>

## llvm::PtrToIntInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4001 · prototype

```
PtrToIntInst * llvm::PtrToIntInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical PtrToIntInst
```

<a id="sym-1926903"></a>

## llvm::PtrToIntInst::PtrToIntInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4005 · prototype

```
llvm::PtrToIntInst::PtrToIntInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926904"></a>

## llvm::PtrToIntInst::PtrToIntInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4013 · prototype

```
llvm::PtrToIntInst::PtrToIntInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926905"></a>

## llvm::PtrToIntInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4021 · function

```
Value * llvm::PtrToIntInst::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4021–4021

```
4021 Возвращает getOperand(0)
```

<a id="sym-1926906"></a>

## llvm::PtrToIntInst::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4023 · function

```
const Value * llvm::PtrToIntInst::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4023–4023

```
4023 Возвращает getOperand(0)
```

<a id="sym-1926907"></a>

## llvm::PtrToIntInst::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4025 · function

```
unsigned llvm::PtrToIntInst::getPointerOperandIndex()
```

AST · строки 4025–4025

```
4025 Возвращает 0U
```

<a id="sym-1926908"></a>

## llvm::PtrToIntInst::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4028 · function

```
unsigned llvm::PtrToIntInst::getPointerAddressSpace() const
```

AST · строки 4028–4030

```
4029 Возвращает getPointerOperand()->getType()->getPointerAddressSpace()
```

<a id="sym-1926909"></a>

## llvm::PtrToIntInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4033 · function

```
bool llvm::PtrToIntInst::classof(const Instruction * I)
```

AST · строки 4033–4035

```
4034 Возвращает I->getOpcode() == PtrToInt
```

<a id="sym-1926910"></a>

## llvm::PtrToIntInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4036 · function

```
bool llvm::PtrToIntInst::classof(const Value * V)
```

AST · строки 4036–4038

```
4037 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926911"></a>

## llvm::BitCastInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4051 · prototype

```
BitCastInst * llvm::BitCastInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical BitCastInst
```

<a id="sym-1926912"></a>

## llvm::BitCastInst::BitCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4055 · prototype

```
llvm::BitCastInst::BitCastInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926913"></a>

## llvm::BitCastInst::BitCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4063 · prototype

```
llvm::BitCastInst::BitCastInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926914"></a>

## llvm::BitCastInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4071 · function

```
bool llvm::BitCastInst::classof(const Instruction * I)
```

AST · строки 4071–4073

```
4072 Возвращает I->getOpcode() == BitCast
```

<a id="sym-1926915"></a>

## llvm::BitCastInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4074 · function

```
bool llvm::BitCastInst::classof(const Value * V)
```

AST · строки 4074–4076

```
4075 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926916"></a>

## llvm::AddrSpaceCastInst::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4091 · prototype

```
AddrSpaceCastInst * llvm::AddrSpaceCastInst::cloneImpl() const
```

Комментарий исходника

```
\brief Clone an identical AddrSpaceCastInst
```

<a id="sym-1926917"></a>

## llvm::AddrSpaceCastInst::AddrSpaceCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4095 · prototype

```
llvm::AddrSpaceCastInst::AddrSpaceCastInst(Value * S,Type * Ty,const Twine & NameStr="",Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor with insert-before-instruction semantics
```

<a id="sym-1926918"></a>

## llvm::AddrSpaceCastInst::AddrSpaceCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4103 · prototype

```
llvm::AddrSpaceCastInst::AddrSpaceCastInst(Value * S,Type * Ty,const Twine & NameStr,BasicBlock * InsertAtEnd)
```

Комментарий исходника

```
\brief Constructor with insert-at-end-of-block semantics
```

<a id="sym-1926919"></a>

## llvm::AddrSpaceCastInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4111 · function

```
bool llvm::AddrSpaceCastInst::classof(const Instruction * I)
```

AST · строки 4111–4113

```
4112 Возвращает I->getOpcode() == AddrSpaceCast
```

<a id="sym-1926920"></a>

## llvm::AddrSpaceCastInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Instructions.h, строка 4114 · function

```
bool llvm::AddrSpaceCastInst::classof(const Value * V)
```

AST · строки 4114–4116

```
4115 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1926921"></a>

## llvm::IntrinsicInst::IntrinsicInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 39 · prototype

```
llvm::IntrinsicInst::IntrinsicInst()
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926922"></a>

## llvm::IntrinsicInst::IntrinsicInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 40 · prototype

```
llvm::IntrinsicInst::IntrinsicInst(const IntrinsicInst &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1926923"></a>

## llvm::IntrinsicInst::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 41 · prototype

```
void llvm::IntrinsicInst::operator =(const IntrinsicInst &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1926924"></a>

## llvm::IntrinsicInst::getIntrinsicID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 45 · function

```
Intrinsic::ID llvm::IntrinsicInst::getIntrinsicID() const
```

AST · строки 45–47

```
46 Возвращает getCalledFunction()->getIntrinsicID()
```

<a id="sym-1926925"></a>

## llvm::IntrinsicInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 50 · function

```
bool llvm::IntrinsicInst::classof(const CallInst * I)
```

AST · строки 50–54

```
51 Если (const Function *CF = I->getCalledFunction())
52   Возвращает CF->isIntrinsic()
53 Возвращает false
```

<a id="sym-1926926"></a>

## llvm::IntrinsicInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 55 · function

```
bool llvm::IntrinsicInst::classof(const Value * V)
```

AST · строки 55–57

```
56 Возвращает isa<CallInst>(V) && classof(cast<CallInst>(V))
```

<a id="sym-1926927"></a>

## llvm::DbgInfoIntrinsic::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 66 · function

```
bool llvm::DbgInfoIntrinsic::classof(const IntrinsicInst * I)
```

AST · строки 66–73

```
67 Выбор ветви — switch (I->getIntrinsicID())
68   Ветка Intrinsic::dbg_declare
69   Ветка Intrinsic::dbg_value
70     Возвращает true
71   Ветка default
71     Возвращает false
```

<a id="sym-1926928"></a>

## llvm::DbgInfoIntrinsic::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 74 · function

```
bool llvm::DbgInfoIntrinsic::classof(const Value * V)
```

AST · строки 74–76

```
75 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926929"></a>

## llvm::DbgInfoIntrinsic::StripCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 78 · prototype

```
Value * llvm::DbgInfoIntrinsic::StripCast(Value * C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1926930"></a>

## llvm::DbgDeclareInst::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 85 · prototype

```
Value * llvm::DbgDeclareInst::getAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926931"></a>

## llvm::DbgDeclareInst::getVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 86 · function

```
DILocalVariable * llvm::DbgDeclareInst::getVariable() const
```

AST · строки 86–88

```
87 Возвращает cast<DILocalVariable>(getRawVariable())
```

<a id="sym-1926932"></a>

## llvm::DbgDeclareInst::getExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 89 · function

```
DIExpression * llvm::DbgDeclareInst::getExpression() const
```

AST · строки 89–91

```
90 Возвращает cast<DIExpression>(getRawExpression())
```

<a id="sym-1926933"></a>

## llvm::DbgDeclareInst::setVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 93 · function

```
void llvm::DbgDeclareInst::setVariable(DIVariable * v)
```

AST · строки 93–93

```
93 Вызывает setArgOperand(1, MetadataAsValue::get(getContext(), v))
```

<a id="sym-1926934"></a>

## llvm::DbgDeclareInst::getRawVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 95 · function

```
Metadata * llvm::DbgDeclareInst::getRawVariable() const
```

AST · строки 95–97

```
96 Возвращает cast<MetadataAsValue>(getArgOperand(1))->getMetadata()
```

<a id="sym-1926935"></a>

## llvm::DbgDeclareInst::getRawExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 98 · function

```
Metadata * llvm::DbgDeclareInst::getRawExpression() const
```

AST · строки 98–100

```
99 Возвращает cast<MetadataAsValue>(getArgOperand(2))->getMetadata()
```

<a id="sym-1926936"></a>

## llvm::DbgDeclareInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 103 · function

```
bool llvm::DbgDeclareInst::classof(const IntrinsicInst * I)
```

AST · строки 103–105

```
104 Возвращает I->getIntrinsicID() == Intrinsic::dbg_declare
```

<a id="sym-1926937"></a>

## llvm::DbgDeclareInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 106 · function

```
bool llvm::DbgDeclareInst::classof(const Value * V)
```

AST · строки 106–108

```
107 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926938"></a>

## llvm::DbgValueInst::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 115 · prototype

```
const Value * llvm::DbgValueInst::getValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1926939"></a>

## llvm::DbgValueInst::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 116 · prototype

```
Value * llvm::DbgValueInst::getValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1926940"></a>

## llvm::DbgValueInst::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 117 · function

```
uint64_t llvm::DbgValueInst::getOffset() const
```

AST · строки 117–120

```
118 Возвращает cast<ConstantInt>( const_cast<Value*>(getArgOperand(1)))->getZExtValue()
```

<a id="sym-1926941"></a>

## llvm::DbgValueInst::getVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 121 · function

```
DILocalVariable * llvm::DbgValueInst::getVariable() const
```

AST · строки 121–123

```
122 Возвращает cast<DILocalVariable>(getRawVariable())
```

<a id="sym-1926942"></a>

## llvm::DbgValueInst::getExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 124 · function

```
DIExpression * llvm::DbgValueInst::getExpression() const
```

AST · строки 124–126

```
125 Возвращает cast<DIExpression>(getRawExpression())
```

<a id="sym-1926943"></a>

## llvm::DbgValueInst::setVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 128 · function

```
void llvm::DbgValueInst::setVariable(DIVariable * v)
```

AST · строки 128–128

```
128 Вызывает setArgOperand(2, MetadataAsValue::get(getContext(), v))
```

<a id="sym-1926944"></a>

## llvm::DbgValueInst::getRawVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 130 · function

```
Metadata * llvm::DbgValueInst::getRawVariable() const
```

AST · строки 130–132

```
131 Возвращает cast<MetadataAsValue>(getArgOperand(2))->getMetadata()
```

<a id="sym-1926945"></a>

## llvm::DbgValueInst::getRawExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 133 · function

```
Metadata * llvm::DbgValueInst::getRawExpression() const
```

AST · строки 133–135

```
134 Возвращает cast<MetadataAsValue>(getArgOperand(3))->getMetadata()
```

<a id="sym-1926946"></a>

## llvm::DbgValueInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 138 · function

```
bool llvm::DbgValueInst::classof(const IntrinsicInst * I)
```

AST · строки 138–140

```
139 Возвращает I->getIntrinsicID() == Intrinsic::dbg_value
```

<a id="sym-1926947"></a>

## llvm::DbgValueInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 141 · function

```
bool llvm::DbgValueInst::classof(const Value * V)
```

AST · строки 141–143

```
142 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926948"></a>

## llvm::MemIntrinsic::getRawDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 150 · function

```
Value * llvm::MemIntrinsic::getRawDest() const
```

AST · строки 150–150

```
150 Возвращает const_cast<Value*>(getArgOperand(0))
```

<a id="sym-1926949"></a>

## llvm::MemIntrinsic::getRawDestUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 151 · function

```
const Use & llvm::MemIntrinsic::getRawDestUse() const
```

Возвращает результат getArgOperandUse с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151–151

```
151 Возвращает getArgOperandUse(0)
```

<a id="sym-1926950"></a>

## llvm::MemIntrinsic::getRawDestUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 152 · function

```
Use & llvm::MemIntrinsic::getRawDestUse()
```

Возвращает результат getArgOperandUse с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–152

```
152 Возвращает getArgOperandUse(0)
```

<a id="sym-1926951"></a>

## llvm::MemIntrinsic::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 154 · function

```
Value * llvm::MemIntrinsic::getLength() const
```

AST · строки 154–154

```
154 Возвращает const_cast<Value*>(getArgOperand(2))
```

<a id="sym-1926952"></a>

## llvm::MemIntrinsic::getLengthUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 155 · function

```
const Use & llvm::MemIntrinsic::getLengthUse() const
```

Возвращает результат getArgOperandUse с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 155–155

```
155 Возвращает getArgOperandUse(2)
```

<a id="sym-1926953"></a>

## llvm::MemIntrinsic::getLengthUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 156 · function

```
Use & llvm::MemIntrinsic::getLengthUse()
```

Возвращает результат getArgOperandUse с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–156

```
156 Возвращает getArgOperandUse(2)
```

<a id="sym-1926954"></a>

## llvm::MemIntrinsic::getAlignmentCst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 158 · function

```
ConstantInt * llvm::MemIntrinsic::getAlignmentCst() const
```

AST · строки 158–160

```
159 Возвращает cast<ConstantInt>(const_cast<Value*>(getArgOperand(3)))
```

<a id="sym-1926955"></a>

## llvm::MemIntrinsic::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 162 · function

```
unsigned llvm::MemIntrinsic::getAlignment() const
```

AST · строки 162–164

```
163 Возвращает getAlignmentCst()->getZExtValue()
```

<a id="sym-1926956"></a>

## llvm::MemIntrinsic::getVolatileCst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 166 · function

```
ConstantInt * llvm::MemIntrinsic::getVolatileCst() const
```

AST · строки 166–168

```
167 Возвращает cast<ConstantInt>(const_cast<Value*>(getArgOperand(4)))
```

<a id="sym-1926957"></a>

## llvm::MemIntrinsic::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 169 · function

```
bool llvm::MemIntrinsic::isVolatile() const
```

AST · строки 169–171

```
170 Возвращает !getVolatileCst()->isZero()
```

<a id="sym-1926958"></a>

## llvm::MemIntrinsic::getDestAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 173 · function

```
unsigned llvm::MemIntrinsic::getDestAddressSpace() const
```

AST · строки 173–175

```
174 Возвращает cast<PointerType>(getRawDest()->getType())->getAddressSpace()
```

<a id="sym-1926959"></a>

## llvm::MemIntrinsic::getDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 180 · function

```
Value * llvm::MemIntrinsic::getDest() const
```

AST · строки 180–180

```
180 Возвращает getRawDest()->stripPointerCasts()
```

<a id="sym-1926960"></a>

## llvm::MemIntrinsic::setDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 184 · function

```
void llvm::MemIntrinsic::setDest(Value * Ptr)
```

AST · строки 184–188

```
185 Вызывает assert(getRawDest()->getType() == Ptr->getType() && "setDest called with pointer of wrong type!")
187 Вызывает setArgOperand(0, Ptr)
```

<a id="sym-1926961"></a>

## llvm::MemIntrinsic::setLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 190 · function

```
void llvm::MemIntrinsic::setLength(Value * L)
```

AST · строки 190–194

```
191 Вызывает assert(getLength()->getType() == L->getType() && "setLength called with value of wrong type!")
193 Вызывает setArgOperand(2, L)
```

<a id="sym-1926962"></a>

## llvm::MemIntrinsic::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 196 · function

```
void llvm::MemIntrinsic::setAlignment(Constant * A)
```

Передаёт управление setArgOperand с аргументами 3, A. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает setArgOperand(3, A)
```

<a id="sym-1926963"></a>

## llvm::MemIntrinsic::setVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 200 · function

```
void llvm::MemIntrinsic::setVolatile(Constant * V)
```

Передаёт управление setArgOperand с аргументами 4, V. Сам вызов записан как отдельная инструкция.

AST · строки 200–202

```
201 Вызывает setArgOperand(4, V)
```

<a id="sym-1926964"></a>

## llvm::MemIntrinsic::getAlignmentType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 204 · function

```
Type * llvm::MemIntrinsic::getAlignmentType() const
```

AST · строки 204–206

```
205 Возвращает getArgOperand(3)->getType()
```

<a id="sym-1926965"></a>

## llvm::MemIntrinsic::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 209 · function

```
bool llvm::MemIntrinsic::classof(const IntrinsicInst * I)
```

AST · строки 209–217

```
210 Выбор ветви — switch (I->getIntrinsicID())
211   Ветка Intrinsic::memcpy
212   Ветка Intrinsic::memmove
213   Ветка Intrinsic::memset
214     Возвращает true
215   Ветка default
215     Возвращает false
```

<a id="sym-1926966"></a>

## llvm::MemIntrinsic::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 218 · function

```
bool llvm::MemIntrinsic::classof(const Value * V)
```

AST · строки 218–220

```
219 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926967"></a>

## llvm::MemSetInst::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 229 · function

```
Value * llvm::MemSetInst::getValue() const
```

AST · строки 229–229

```
229 Возвращает const_cast<Value*>(getArgOperand(1))
```

<a id="sym-1926968"></a>

## llvm::MemSetInst::getValueUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 230 · function

```
const Use & llvm::MemSetInst::getValueUse() const
```

Возвращает результат getArgOperandUse с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–230

```
230 Возвращает getArgOperandUse(1)
```

<a id="sym-1926969"></a>

## llvm::MemSetInst::getValueUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 231 · function

```
Use & llvm::MemSetInst::getValueUse()
```

Возвращает результат getArgOperandUse с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 231–231

```
231 Возвращает getArgOperandUse(1)
```

<a id="sym-1926970"></a>

## llvm::MemSetInst::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 233 · function

```
void llvm::MemSetInst::setValue(Value * Val)
```

AST · строки 233–237

```
234 Вызывает assert(getValue()->getType() == Val->getType() && "setValue called with value of wrong type!")
236 Вызывает setArgOperand(1, Val)
```

<a id="sym-1926971"></a>

## llvm::MemSetInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 240 · function

```
bool llvm::MemSetInst::classof(const IntrinsicInst * I)
```

AST · строки 240–242

```
241 Возвращает I->getIntrinsicID() == Intrinsic::memset
```

<a id="sym-1926972"></a>

## llvm::MemSetInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 243 · function

```
bool llvm::MemSetInst::classof(const Value * V)
```

AST · строки 243–245

```
244 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926973"></a>

## llvm::MemTransferInst::getRawSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 254 · function

```
Value * llvm::MemTransferInst::getRawSource() const
```

AST · строки 254–254

```
254 Возвращает const_cast<Value*>(getArgOperand(1))
```

<a id="sym-1926974"></a>

## llvm::MemTransferInst::getRawSourceUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 255 · function

```
const Use & llvm::MemTransferInst::getRawSourceUse() const
```

Возвращает результат getArgOperandUse с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает getArgOperandUse(1)
```

<a id="sym-1926975"></a>

## llvm::MemTransferInst::getRawSourceUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 256 · function

```
Use & llvm::MemTransferInst::getRawSourceUse()
```

Возвращает результат getArgOperandUse с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–256

```
256 Возвращает getArgOperandUse(1)
```

<a id="sym-1926976"></a>

## llvm::MemTransferInst::getSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 261 · function

```
Value * llvm::MemTransferInst::getSource() const
```

AST · строки 261–261

```
261 Возвращает getRawSource()->stripPointerCasts()
```

<a id="sym-1926977"></a>

## llvm::MemTransferInst::getSourceAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 263 · function

```
unsigned llvm::MemTransferInst::getSourceAddressSpace() const
```

AST · строки 263–265

```
264 Возвращает cast<PointerType>(getRawSource()->getType())->getAddressSpace()
```

<a id="sym-1926978"></a>

## llvm::MemTransferInst::setSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 267 · function

```
void llvm::MemTransferInst::setSource(Value * Ptr)
```

AST · строки 267–271

```
268 Вызывает assert(getRawSource()->getType() == Ptr->getType() && "setSource called with pointer of wrong type!")
270 Вызывает setArgOperand(1, Ptr)
```

<a id="sym-1926979"></a>

## llvm::MemTransferInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 274 · function

```
bool llvm::MemTransferInst::classof(const IntrinsicInst * I)
```

AST · строки 274–277

```
275 Возвращает I->getIntrinsicID() == Intrinsic::memcpy || I->getIntrinsicID() == Intrinsic::memmove
```

<a id="sym-1926980"></a>

## llvm::MemTransferInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 278 · function

```
bool llvm::MemTransferInst::classof(const Value * V)
```

AST · строки 278–280

```
279 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926981"></a>

## llvm::MemCpyInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 289 · function

```
bool llvm::MemCpyInst::classof(const IntrinsicInst * I)
```

AST · строки 289–291

```
290 Возвращает I->getIntrinsicID() == Intrinsic::memcpy
```

<a id="sym-1926982"></a>

## llvm::MemCpyInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 292 · function

```
bool llvm::MemCpyInst::classof(const Value * V)
```

AST · строки 292–294

```
293 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926983"></a>

## llvm::MemMoveInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 302 · function

```
bool llvm::MemMoveInst::classof(const IntrinsicInst * I)
```

AST · строки 302–304

```
303 Возвращает I->getIntrinsicID() == Intrinsic::memmove
```

<a id="sym-1926984"></a>

## llvm::MemMoveInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 305 · function

```
bool llvm::MemMoveInst::classof(const Value * V)
```

AST · строки 305–307

```
306 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926985"></a>

## llvm::VAStartInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 314 · function

```
bool llvm::VAStartInst::classof(const IntrinsicInst * I)
```

AST · строки 314–316

```
315 Возвращает I->getIntrinsicID() == Intrinsic::vastart
```

<a id="sym-1926986"></a>

## llvm::VAStartInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 317 · function

```
bool llvm::VAStartInst::classof(const Value * V)
```

AST · строки 317–319

```
318 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926987"></a>

## llvm::VAStartInst::getArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 321 · function

```
Value * llvm::VAStartInst::getArgList() const
```

AST · строки 321–321

```
321 Возвращает const_cast<Value*>(getArgOperand(0))
```

<a id="sym-1926988"></a>

## llvm::VAEndInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 328 · function

```
bool llvm::VAEndInst::classof(const IntrinsicInst * I)
```

AST · строки 328–330

```
329 Возвращает I->getIntrinsicID() == Intrinsic::vaend
```

<a id="sym-1926989"></a>

## llvm::VAEndInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 331 · function

```
bool llvm::VAEndInst::classof(const Value * V)
```

AST · строки 331–333

```
332 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926990"></a>

## llvm::VAEndInst::getArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 335 · function

```
Value * llvm::VAEndInst::getArgList() const
```

AST · строки 335–335

```
335 Возвращает const_cast<Value*>(getArgOperand(0))
```

<a id="sym-1926991"></a>

## llvm::VACopyInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 342 · function

```
bool llvm::VACopyInst::classof(const IntrinsicInst * I)
```

AST · строки 342–344

```
343 Возвращает I->getIntrinsicID() == Intrinsic::vacopy
```

<a id="sym-1926992"></a>

## llvm::VACopyInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 345 · function

```
bool llvm::VACopyInst::classof(const Value * V)
```

AST · строки 345–347

```
346 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926993"></a>

## llvm::VACopyInst::getDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 349 · function

```
Value * llvm::VACopyInst::getDest() const
```

AST · строки 349–349

```
349 Возвращает const_cast<Value*>(getArgOperand(0))
```

<a id="sym-1926994"></a>

## llvm::VACopyInst::getSrc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 350 · function

```
Value * llvm::VACopyInst::getSrc() const
```

AST · строки 350–350

```
350 Возвращает const_cast<Value*>(getArgOperand(1))
```

<a id="sym-1926995"></a>

## llvm::InstrProfIncrementInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 356 · function

```
bool llvm::InstrProfIncrementInst::classof(const IntrinsicInst * I)
```

AST · строки 356–358

```
357 Возвращает I->getIntrinsicID() == Intrinsic::instrprof_increment
```

<a id="sym-1926996"></a>

## llvm::InstrProfIncrementInst::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 359 · function

```
bool llvm::InstrProfIncrementInst::classof(const Value * V)
```

AST · строки 359–361

```
360 Возвращает isa<IntrinsicInst>(V) && classof(cast<IntrinsicInst>(V))
```

<a id="sym-1926997"></a>

## llvm::InstrProfIncrementInst::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 363 · function

```
GlobalVariable * llvm::InstrProfIncrementInst::getName() const
```

AST · строки 363–366

```
364 Возвращает cast<GlobalVariable>( const_cast<Value *>(getArgOperand(0))->stripPointerCasts())
```

<a id="sym-1926998"></a>

## llvm::InstrProfIncrementInst::getHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 368 · function

```
ConstantInt * llvm::InstrProfIncrementInst::getHash() const
```

AST · строки 368–370

```
369 Возвращает cast<ConstantInt>(const_cast<Value *>(getArgOperand(1)))
```

<a id="sym-1926999"></a>

## llvm::InstrProfIncrementInst::getNumCounters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 372 · function

```
ConstantInt * llvm::InstrProfIncrementInst::getNumCounters() const
```

AST · строки 372–374

```
373 Возвращает cast<ConstantInt>(const_cast<Value *>(getArgOperand(2)))
```

<a id="sym-1927000"></a>

## llvm::InstrProfIncrementInst::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/IntrinsicInst.h, строка 376 · function

```
ConstantInt * llvm::InstrProfIncrementInst::getIndex() const
```

AST · строки 376–378

```
377 Возвращает cast<ConstantInt>(const_cast<Value *>(getArgOperand(3)))
```

