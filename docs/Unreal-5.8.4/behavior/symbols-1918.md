# Записи 1917001–1918000

[По модулям](README.md) · [Предыдущий том](symbols-1917.md) · [Следующий том](symbols-1919.md)

<a id="sym-1917001"></a>

## llvm::RegionPass::preparePassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 72 · prototype

```
void llvm::RegionPass::preparePassManager(PMStack & PMS)
```

Комментарий исходника

```
===--------------------------------------------------------------------===//
@name PassManager API

@{
```

<a id="sym-1917002"></a>

## llvm::RegionPass::assignPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 74 · prototype

```
void llvm::RegionPass::assignPassManager(PMStack & PMS,PassManagerType PMT=PMT_RegionPassManager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917003"></a>

## llvm::RegionPass::getPotentialPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 77 · function

```
PassManagerType llvm::RegionPass::getPotentialPassManagerType() const
```

AST · строки 77–79

```
78 Возвращает PMT_RegionPassManager
```

<a id="sym-1917004"></a>

## llvm::RGPassManager::RGPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 93 · prototype

```
llvm::RGPassManager::RGPassManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917005"></a>

## llvm::RGPassManager::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 98 · prototype

```
bool llvm::RGPassManager::runOnFunction(Function & F)
```

Комментарий исходника

```
@brief Execute all of the passes scheduled for execution.

@return True if any of the passes modifies the function.
```

<a id="sym-1917006"></a>

## llvm::RGPassManager::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 102 · prototype

```
void llvm::RGPassManager::getAnalysisUsage(AnalysisUsage & Info) const
```

Комментарий исходника

```
Pass Manager itself does not invalidate any analysis info.
RGPassManager needs RegionInfo.
```

<a id="sym-1917007"></a>

## llvm::RGPassManager::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 104 · function

```
StringRef llvm::RGPassManager::getPassName() const
```

AST · строки 104–106

```
105 Возвращает "Region Pass Manager"
```

<a id="sym-1917008"></a>

## llvm::RGPassManager::getAsPMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 108 · function

```
PMDataManager * llvm::RGPassManager::getAsPMDataManager()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 108–108

```
108 Возвращает this
```

<a id="sym-1917009"></a>

## llvm::RGPassManager::getAsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 109 · function

```
Pass * llvm::RGPassManager::getAsPass()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 109–109

```
109 Возвращает this
```

<a id="sym-1917010"></a>

## llvm::RGPassManager::dumpPassStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 112 · prototype

```
void llvm::RGPassManager::dumpPassStructure(unsigned Offset)
```

Комментарий исходника

```
@brief Print passes managed by this manager.
```

<a id="sym-1917011"></a>

## llvm::RGPassManager::getContainedPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 115 · function

```
Pass * llvm::RGPassManager::getContainedPass(unsigned N)
```

AST · строки 115–119

```
116 Вызывает assert(N < PassVector.size() && "Pass number out of range!")
117 Объявляет — Pass *FP = static_cast<Pass *>(PassVector[N]);
118 Возвращает FP
```

<a id="sym-1917012"></a>

## llvm::RGPassManager::getPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 121 · function

```
PassManagerType llvm::RGPassManager::getPassManagerType() const
```

AST · строки 121–123

```
122 Возвращает PMT_RegionPassManager
```

<a id="sym-1917013"></a>

## llvm::createRegionViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPrinter.h, строка 20 · prototype

```
FunctionPass * llvm::createRegionViewerPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917014"></a>

## llvm::createRegionOnlyViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPrinter.h, строка 21 · prototype

```
FunctionPass * llvm::createRegionOnlyViewerPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917015"></a>

## llvm::createRegionPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPrinter.h, строка 22 · prototype

```
FunctionPass * llvm::createRegionPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917016"></a>

## llvm::createRegionOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPrinter.h, строка 23 · prototype

```
FunctionPass * llvm::createRegionOnlyPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917017"></a>

## llvm::SCEV::SCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 74 · prototype

```
llvm::SCEV::SCEV(const SCEV &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1917018"></a>

## llvm::SCEV::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 75 · prototype

```
void llvm::SCEV::operator =(const SCEV &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1917019"></a>

## llvm::SCEV::SCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 102 · function

```
llvm::SCEV::SCEV(const FoldingSetNodeIDRef ID,unsigned SCEVTy)
```

AST · строки 102–103

```
102 Инициализирует — : FastID(ID), SCEVType(SCEVTy), SubclassData(0)
103 Пустое тело функции.
```

<a id="sym-1917020"></a>

## llvm::SCEV::getSCEVType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 105 · function

```
unsigned llvm::SCEV::getSCEVType() const
```

AST · строки 105–105

```
105 Возвращает SCEVType
```

<a id="sym-1917021"></a>

## llvm::SCEV::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 109 · prototype

```
Type * llvm::SCEV::getType() const
```

Комментарий исходника

```
getType - Return the LLVM type of this SCEV expression.
```

<a id="sym-1917022"></a>

## llvm::SCEV::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 113 · prototype

```
bool llvm::SCEV::isZero() const
```

Комментарий исходника

```
isZero - Return true if the expression is a constant zero.
```

<a id="sym-1917023"></a>

## llvm::SCEV::isOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 117 · prototype

```
bool llvm::SCEV::isOne() const
```

Комментарий исходника

```
isOne - Return true if the expression is a constant one.
```

<a id="sym-1917024"></a>

## llvm::SCEV::isAllOnesValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 122 · prototype

```
bool llvm::SCEV::isAllOnesValue() const
```

Комментарий исходника

```
isAllOnesValue - Return true if the expression is a constant
all-ones value.
```

<a id="sym-1917025"></a>

## llvm::SCEV::isNonConstantNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 126 · prototype

```
bool llvm::SCEV::isNonConstantNegative() const
```

Комментарий исходника

```
isNonConstantNegative - Return true if the specified scev is negated,
but not a constant.
```

<a id="sym-1917026"></a>

## llvm::SCEV::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 131 · prototype

```
void llvm::SCEV::print(raw_ostream & OS) const
```

Комментарий исходника

```
print - Print out the internal representation of this scalar to the
specified stream.  This should really only be used for debugging
purposes.
```

<a id="sym-1917027"></a>

## llvm::SCEV::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 136 · prototype

```
void llvm::SCEV::dump() const
```

Комментарий исходника

```
dump - This method is used for debugging.
```

<a id="sym-1917028"></a>

## llvm::FoldingSetTrait::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 143 · function

```
void llvm::FoldingSetTrait::Profile(const SCEV & X,FoldingSetNodeID & ID)
```

Выполняет присваивание ID из X.FastID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–145

```
144 Записывает в ID значение X.FastID
```

<a id="sym-1917029"></a>

## llvm::FoldingSetTrait::Equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 146 · function

```
bool llvm::FoldingSetTrait::Equals(const SCEV & X,const FoldingSetNodeID & ID,unsigned IDHash,FoldingSetNodeID & TempID)
```

Результат определяет оператор == для левого операнда ID и правого операнда X.FastID.

AST · строки 146–149

```
148 Возвращает ID == X.FastID
```

<a id="sym-1917030"></a>

## llvm::FoldingSetTrait::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 150 · function

```
unsigned llvm::FoldingSetTrait::ComputeHash(const SCEV & X,FoldingSetNodeID & TempID)
```

Возвращает результат X.FastID.ComputeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–152

```
151 Возвращает X.FastID.ComputeHash()
```

<a id="sym-1917031"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 155 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const SCEV & S)
```

Границы Ctags · строки 155–158

```
156 Вызывает S.print(OS)
157 Возвращает OS
```

<a id="sym-1917032"></a>

## llvm::SCEVCouldNotCompute::SCEVCouldNotCompute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 166 · prototype

```
llvm::SCEVCouldNotCompute::SCEVCouldNotCompute()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917033"></a>

## llvm::SCEVCouldNotCompute::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 169 · prototype

```
bool llvm::SCEVCouldNotCompute::classof(const SCEV * S)
```

Комментарий исходника

```
Methods for support type inquiry through isa, cast, and dyn_cast:
```

<a id="sym-1917034"></a>

## llvm::ScalarEvolution::maskFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 197 · function

```
SCEV::NoWrapFlags LLVM_ATTRIBUTE_UNUSED_RESULT llvm::ScalarEvolution::maskFlags(SCEV::NoWrapFlags Flags,int Mask)
```

AST · строки 197–199

```
198 Возвращает (SCEV::NoWrapFlags)(Flags & Mask)
```

<a id="sym-1917035"></a>

## llvm::ScalarEvolution::setFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 201 · function

```
SCEV::NoWrapFlags LLVM_ATTRIBUTE_UNUSED_RESULT llvm::ScalarEvolution::setFlags(SCEV::NoWrapFlags Flags,SCEV::NoWrapFlags OnFlags)
```

AST · строки 201–203

```
202 Возвращает (SCEV::NoWrapFlags)(Flags | OnFlags)
```

<a id="sym-1917036"></a>

## llvm::ScalarEvolution::clearFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 205 · function

```
SCEV::NoWrapFlags LLVM_ATTRIBUTE_UNUSED_RESULT llvm::ScalarEvolution::clearFlags(SCEV::NoWrapFlags Flags,SCEV::NoWrapFlags OffFlags)
```

AST · строки 205–207

```
206 Возвращает (SCEV::NoWrapFlags)(Flags & ~OffFlags)
```

<a id="sym-1917037"></a>

## llvm::ScalarEvolution::SCEVCallbackVH::deleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 214 · prototype

```
void llvm::ScalarEvolution::SCEVCallbackVH::deleted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917038"></a>

## llvm::ScalarEvolution::SCEVCallbackVH::allUsesReplacedWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 215 · prototype

```
void llvm::ScalarEvolution::SCEVCallbackVH::allUsesReplacedWith(Value * New)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917039"></a>

## llvm::ScalarEvolution::SCEVCallbackVH::SCEVCallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 217 · prototype

```
llvm::ScalarEvolution::SCEVCallbackVH::SCEVCallbackVH(Value * V,ScalarEvolution * SE=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917040"></a>

## llvm::ScalarEvolution::ExitLimit::ExitLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 271 · function

```
llvm::ScalarEvolution::ExitLimit::ExitLimit(const SCEV * E)
```

AST · строки 271–271

```
271 Инициализирует — : Exact(E), Max(E)
271 Пустое тело функции.
```

<a id="sym-1917041"></a>

## llvm::ScalarEvolution::ExitLimit::ExitLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 273 · function

```
llvm::ScalarEvolution::ExitLimit::ExitLimit(const SCEV * E,const SCEV * M)
```

AST · строки 273–273

```
273 Инициализирует — : Exact(E), Max(M)
273 Пустое тело функции.
```

<a id="sym-1917042"></a>

## llvm::ScalarEvolution::ExitLimit::hasAnyInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 277 · function

```
bool llvm::ScalarEvolution::ExitLimit::hasAnyInfo() const
```

AST · строки 277–280

```
278 Возвращает !isa<SCEVCouldNotCompute>(Exact) || !isa<SCEVCouldNotCompute>(Max)
```

<a id="sym-1917043"></a>

## llvm::ScalarEvolution::ExitNotTakenInfo::ExitNotTakenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 290 · function

```
llvm::ScalarEvolution::ExitNotTakenInfo::ExitNotTakenInfo()
```

AST · строки 290–290

```
290 Инициализирует — : ExitingBlock(nullptr), ExactNotTaken(nullptr)
290 Пустое тело функции.
```

<a id="sym-1917044"></a>

## llvm::ScalarEvolution::ExitNotTakenInfo::isCompleteList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 293 · function

```
bool llvm::ScalarEvolution::ExitNotTakenInfo::isCompleteList() const
```

AST · строки 293–295

```
294 Возвращает NextExit.getInt() == 0
```

<a id="sym-1917045"></a>

## llvm::ScalarEvolution::ExitNotTakenInfo::setIncomplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 297 · function

```
void llvm::ScalarEvolution::ExitNotTakenInfo::setIncomplete()
```

Передаёт управление NextExit.setInt с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 297–297

```
297 Вызывает NextExit.setInt(1)
```

<a id="sym-1917046"></a>

## llvm::ScalarEvolution::ExitNotTakenInfo::getNextExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 300 · function

```
ExitNotTakenInfo * llvm::ScalarEvolution::ExitNotTakenInfo::getNextExit() const
```

Возвращает результат NextExit.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–302

```
301 Возвращает NextExit.getPointer()
```

<a id="sym-1917047"></a>

## llvm::ScalarEvolution::ExitNotTakenInfo::setNextExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 304 · function

```
void llvm::ScalarEvolution::ExitNotTakenInfo::setNextExit(ExitNotTakenInfo * ENT)
```

Передаёт управление NextExit.setPointer с аргументами ENT. Сам вызов записан как отдельная инструкция.

AST · строки 304–304

```
304 Вызывает NextExit.setPointer(ENT)
```

<a id="sym-1917048"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::BackedgeTakenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 320 · function

```
llvm::ScalarEvolution::BackedgeTakenInfo::BackedgeTakenInfo()
```

AST · строки 320–320

```
320 Инициализирует — : Max(nullptr)
320 Пустое тело функции.
```

<a id="sym-1917049"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::BackedgeTakenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 323 · prototype

```
llvm::ScalarEvolution::BackedgeTakenInfo::BackedgeTakenInfo(SmallVectorImpl<std::pair<BasicBlock *,const SCEV * >> & ExitCounts,bool Complete,const SCEV * MaxCount)
```

Комментарий исходника

```
Initialize BackedgeTakenInfo from a list of exact exit counts.
```

<a id="sym-1917050"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::hasAnyInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 330 · function

```
bool llvm::ScalarEvolution::BackedgeTakenInfo::hasAnyInfo() const
```

AST · строки 330–332

```
331 Возвращает ExitNotTaken.ExitingBlock || !isa<SCEVCouldNotCompute>(Max)
```

<a id="sym-1917051"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::getExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 338 · prototype

```
const SCEV * llvm::ScalarEvolution::BackedgeTakenInfo::getExact(ScalarEvolution * SE) const
```

Комментарий исходника

```
getExact - Return an expression indicating the exact backedge-taken
count of the loop if it is known, or SCEVCouldNotCompute
otherwise. This is the number of times the loop header can be
guaranteed to execute, minus one.
```

<a id="sym-1917052"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::getExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 344 · prototype

```
const SCEV * llvm::ScalarEvolution::BackedgeTakenInfo::getExact(BasicBlock * ExitingBlock,ScalarEvolution * SE) const
```

Комментарий исходника

```
getExact - Return the number of times this loop exit may fall through
to the back edge, or SCEVCouldNotCompute. The loop is guaranteed not
to exit via this block before this number of iterations, but may exit
via another block.
```

<a id="sym-1917053"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::getMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 347 · prototype

```
const SCEV * llvm::ScalarEvolution::BackedgeTakenInfo::getMax(ScalarEvolution * SE) const
```

Комментарий исходника

```
getMax - Get the max backedge taken count for the loop.
```

<a id="sym-1917054"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::hasOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 351 · prototype

```
bool llvm::ScalarEvolution::BackedgeTakenInfo::hasOperand(const SCEV * S,ScalarEvolution * SE) const
```

Комментарий исходника

```
Return true if any backedge taken count expressions refer to the given
subexpression.
```

<a id="sym-1917055"></a>

## llvm::ScalarEvolution::BackedgeTakenInfo::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 354 · prototype

```
void llvm::ScalarEvolution::BackedgeTakenInfo::clear()
```

Комментарий исходника

```
clear - Invalidate this result and free associated memory.
```

<a id="sym-1917056"></a>

## llvm::ScalarEvolution::computeLoopDisposition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 380 · prototype

```
LoopDisposition llvm::ScalarEvolution::computeLoopDisposition(const SCEV * S,const Loop * L)
```

Комментарий исходника

```
computeLoopDisposition - Compute a LoopDisposition value.
```

<a id="sym-1917057"></a>

## llvm::ScalarEvolution::computeBlockDisposition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 389 · prototype

```
BlockDisposition llvm::ScalarEvolution::computeBlockDisposition(const SCEV * S,const BasicBlock * BB)
```

Комментарий исходника

```
computeBlockDisposition - Compute a BlockDisposition value.
```

<a id="sym-1917058"></a>

## llvm::ScalarEvolution::setRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 401 · function

```
const ConstantRange & llvm::ScalarEvolution::setRange(const SCEV * S,RangeSignHint Hint,const ConstantRange & CR)
```

Границы Ctags · строки 401–411

```
403 Объявляет — DenseMap<const SCEV *, ConstantRange> &Cache = Hint == HINT_RANGE_UNSIGNED ? UnsignedRanges : SignedRanges;
406 Объявляет — std::pair<DenseMap<const SCEV *, ConstantRange>::iterator, bool> Pair = Cache.insert(std::make_pair(S, CR));
408 Если (!Pair.second)
409   Записывает в Pair.first->second значение CR
410 Возвращает Pair.first->second
```

<a id="sym-1917059"></a>

## llvm::ScalarEvolution::getRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 414 · prototype

```
ConstantRange llvm::ScalarEvolution::getRange(const SCEV * S,RangeSignHint Hint)
```

Комментарий исходника

```
getRange - Determine the range for a particular SCEV.
```

<a id="sym-1917060"></a>

## llvm::ScalarEvolution::createSCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 418 · prototype

```
const SCEV * llvm::ScalarEvolution::createSCEV(Value * V)
```

Комментарий исходника

```
createSCEV - We know that there is no SCEV for the specified value.
Analyze the expression.
```

<a id="sym-1917061"></a>

## llvm::ScalarEvolution::createNodeForPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 422 · prototype

```
const SCEV * llvm::ScalarEvolution::createNodeForPHI(PHINode * PN)
```

Комментарий исходника

```
createNodeForPHI - Provide the special handling we need to analyze PHI
SCEVs.
```

<a id="sym-1917062"></a>

## llvm::ScalarEvolution::createNodeForGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 426 · prototype

```
const SCEV * llvm::ScalarEvolution::createNodeForGEP(GEPOperator * GEP)
```

Комментарий исходника

```
createNodeForGEP - Provide the special handling we need to analyze GEP
SCEVs.
```

<a id="sym-1917063"></a>

## llvm::ScalarEvolution::computeSCEVAtScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 431 · prototype

```
const SCEV * llvm::ScalarEvolution::computeSCEVAtScope(const SCEV * S,const Loop * L)
```

Комментарий исходника

```
computeSCEVAtScope - Implementation code for getSCEVAtScope; called
at most once for each SCEV+Loop pair.
```

<a id="sym-1917064"></a>

## llvm::ScalarEvolution::ForgetSymbolicName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 437 · prototype

```
void llvm::ScalarEvolution::ForgetSymbolicName(Instruction * I,const SCEV * SymName)
```

Комментарий исходника

```
ForgetSymbolicValue - This looks up computed SCEV values for all
instructions that depend on the given instruction and removes them from
the ValueExprMap map if they reference SymName. This is used during PHI
resolution.
```

<a id="sym-1917065"></a>

## llvm::ScalarEvolution::getBackedgeTakenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 442 · prototype

```
const BackedgeTakenInfo & llvm::ScalarEvolution::getBackedgeTakenInfo(const Loop * L)
```

Комментарий исходника

```
getBackedgeTakenInfo - Return the BackedgeTakenInfo for the given
loop, lazily computing new values if the loop hasn't been analyzed
yet.
```

<a id="sym-1917066"></a>

## llvm::ScalarEvolution::ComputeBackedgeTakenCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 446 · prototype

```
BackedgeTakenInfo llvm::ScalarEvolution::ComputeBackedgeTakenCount(const Loop * L)
```

Комментарий исходника

```
ComputeBackedgeTakenCount - Compute the number of times the specified
loop will iterate.
```

<a id="sym-1917067"></a>

## llvm::ScalarEvolution::ComputeExitLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 450 · prototype

```
ExitLimit llvm::ScalarEvolution::ComputeExitLimit(const Loop * L,BasicBlock * ExitingBlock)
```

Комментарий исходника

```
ComputeExitLimit - Compute the number of times the backedge of the
specified loop will execute if it exits via the specified block.
```

<a id="sym-1917068"></a>

## llvm::ScalarEvolution::ComputeExitLimitFromCond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 455 · prototype

```
ExitLimit llvm::ScalarEvolution::ComputeExitLimitFromCond(const Loop * L,Value * ExitCond,BasicBlock * TBB,BasicBlock * FBB,bool IsSubExpr)
```

Комментарий исходника

```
ComputeExitLimitFromCond - Compute the number of times the backedge of
the specified loop will execute if its exit condition were a conditional
branch of ExitCond, TBB, and FBB.
```

<a id="sym-1917069"></a>

## llvm::ScalarEvolution::ComputeExitLimitFromICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 464 · prototype

```
ExitLimit llvm::ScalarEvolution::ComputeExitLimitFromICmp(const Loop * L,ICmpInst * ExitCond,BasicBlock * TBB,BasicBlock * FBB,bool IsSubExpr)
```

Комментарий исходника

```
ComputeExitLimitFromICmp - Compute the number of times the backedge of
the specified loop will execute if its exit condition were a conditional
branch of the ICmpInst ExitCond, TBB, and FBB.
```

<a id="sym-1917070"></a>

## llvm::ScalarEvolution::ComputeExitLimitFromSingleExitSwitch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 474 · prototype

```
ExitLimit llvm::ScalarEvolution::ComputeExitLimitFromSingleExitSwitch(const Loop * L,SwitchInst * Switch,BasicBlock * ExitingBB,bool IsSubExpr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917071"></a>

## llvm::ScalarEvolution::ComputeLoadConstantCompareExitLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 480 · prototype

```
ExitLimit llvm::ScalarEvolution::ComputeLoadConstantCompareExitLimit(LoadInst * LI,Constant * RHS,const Loop * L,ICmpInst::Predicate p)
```

Комментарий исходника

```
ComputeLoadConstantCompareExitLimit - Given an exit condition
of 'icmp op load X, cst', try to see if we can compute the
backedge-taken count.
```

<a id="sym-1917072"></a>

## llvm::ScalarEvolution::ComputeExitCountExhaustively

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 490 · prototype

```
const SCEV * llvm::ScalarEvolution::ComputeExitCountExhaustively(const Loop * L,Value * Cond,bool ExitWhen)
```

Комментарий исходника

```
ComputeExitCountExhaustively - If the loop is known to execute a
constant number of times (the condition evolves only from constants),
try to evaluate a few iterations of the loop until we get the exit
condition gets a value of ExitWhen (true or false).  If we cannot
evaluate the exit count of the loop, return CouldNotCompute.
```

<a id="sym-1917073"></a>

## llvm::ScalarEvolution::HowFarToZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 497 · prototype

```
ExitLimit llvm::ScalarEvolution::HowFarToZero(const SCEV * V,const Loop * L,bool IsSubExpr)
```

Комментарий исходника

```
HowFarToZero - Return the number of times an exit condition comparing
the specified value to zero will execute.  If not computable, return
CouldNotCompute.
```

<a id="sym-1917074"></a>

## llvm::ScalarEvolution::HowFarToNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 502 · prototype

```
ExitLimit llvm::ScalarEvolution::HowFarToNonZero(const SCEV * V,const Loop * L)
```

Комментарий исходника

```
HowFarToNonZero - Return the number of times an exit condition checking
the specified value for nonzero will execute.  If not computable, return
CouldNotCompute.
```

<a id="sym-1917075"></a>

## llvm::ScalarEvolution::HowManyLessThans

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 508 · prototype

```
ExitLimit llvm::ScalarEvolution::HowManyLessThans(const SCEV * LHS,const SCEV * RHS,const Loop * L,bool isSigned,bool IsSubExpr)
```

Комментарий исходника

```
HowManyLessThans - Return the number of times an exit condition
containing the specified less-than comparison will execute.  If not
computable, return CouldNotCompute. isSigned specifies whether the
less-than is signed.
```

<a id="sym-1917076"></a>

## llvm::ScalarEvolution::HowManyGreaterThans

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 510 · prototype

```
ExitLimit llvm::ScalarEvolution::HowManyGreaterThans(const SCEV * LHS,const SCEV * RHS,const Loop * L,bool isSigned,bool IsSubExpr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917077"></a>

## llvm::ScalarEvolution::getPredecessorWithUniqueSuccessorForBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 518 · prototype

```
std::pair<BasicBlock *,BasicBlock * > llvm::ScalarEvolution::getPredecessorWithUniqueSuccessorForBB(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917078"></a>

## llvm::ScalarEvolution::isImpliedCond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 522 · prototype

```
bool llvm::ScalarEvolution::isImpliedCond(ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS,Value * FoundCondValue,bool Inverse)
```

Комментарий исходника

```
isImpliedCond - Test whether the condition described by Pred, LHS, and
RHS is true whenever the given FoundCondValue value evaluates to true.
```

<a id="sym-1917079"></a>

## llvm::ScalarEvolution::isImpliedCondOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 530 · prototype

```
bool llvm::ScalarEvolution::isImpliedCondOperands(ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS,const SCEV * FoundLHS,const SCEV * FoundRHS)
```

Комментарий исходника

```
isImpliedCondOperands - Test whether the condition described by Pred,
LHS, and RHS is true whenever the condition described by Pred, FoundLHS,
and FoundRHS is true.
```

<a id="sym-1917080"></a>

## llvm::ScalarEvolution::isImpliedCondOperandsHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 537 · prototype

```
bool llvm::ScalarEvolution::isImpliedCondOperandsHelper(ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS,const SCEV * FoundLHS,const SCEV * FoundRHS)
```

Комментарий исходника

```
isImpliedCondOperandsHelper - Test whether the condition described by
Pred, LHS, and RHS is true whenever the condition described by Pred,
FoundLHS, and FoundRHS is true.
```

<a id="sym-1917081"></a>

## llvm::ScalarEvolution::isImpliedCondOperandsViaRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 546 · prototype

```
bool llvm::ScalarEvolution::isImpliedCondOperandsViaRanges(ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS,const SCEV * FoundLHS,const SCEV * FoundRHS)
```

Комментарий исходника

```
isImpliedCondOperandsViaRanges - Test whether the condition described by
Pred, LHS, and RHS is true whenever the condition described by Pred,
FoundLHS, and FoundRHS is true.  Utility function used by
isImpliedCondOperands.
```

<a id="sym-1917082"></a>

## llvm::ScalarEvolution::getConstantEvolutionLoopExitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 555 · prototype

```
Constant * llvm::ScalarEvolution::getConstantEvolutionLoopExitValue(PHINode * PN,const APInt & BEs,const Loop * L)
```

Комментарий исходника

```
getConstantEvolutionLoopExitValue - If we know that the specified Phi is
in the header of its containing loop, we know the loop executes a
constant number of times, and the PHI node is just a recurrence
involving constants, fold it.
```

<a id="sym-1917083"></a>

## llvm::ScalarEvolution::isKnownPredicateWithRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 562 · prototype

```
bool llvm::ScalarEvolution::isKnownPredicateWithRanges(ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS)
```

Комментарий исходника

```
isKnownPredicateWithRanges - Test if the given expression is known to
satisfy the condition described by Pred and the known constant ranges
of LHS and RHS.
```

<a id="sym-1917084"></a>

## llvm::ScalarEvolution::forgetMemoizedResults

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 566 · prototype

```
void llvm::ScalarEvolution::forgetMemoizedResults(const SCEV * S)
```

Комментарий исходника

```
forgetMemoizedResults - Drop memoized information computed for S.
```

<a id="sym-1917085"></a>

## llvm::ScalarEvolution::checkValidity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 570 · prototype

```
bool llvm::ScalarEvolution::checkValidity(const SCEV * S) const
```

Комментарий исходника

```
Return false iff given SCEV contains a SCEVUnknown with NULL value-
pointer.
```

<a id="sym-1917086"></a>

## llvm::ScalarEvolution::proveNoWrapByVaryingStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 578 · prototype

```
bool llvm::ScalarEvolution::proveNoWrapByVaryingStart(const SCEV * Start,const SCEV * Step,const Loop * L)
```

Комментарий исходника

```
Return true if `ExtendOpTy`({`Start`,+,`Step`}) can be proved to be equal
to {`ExtendOpTy`(`Start`),+,`ExtendOpTy`(`Step`)}.  This is equivalent to
proving no signed (resp. unsigned) wrap in {`Start`,+,`Step`} if
`ExtendOpTy` is `SCEVSignExtendExpr` (resp. `SCEVZeroExtendExpr`).
```

<a id="sym-1917087"></a>

## llvm::ScalarEvolution::ScalarEvolution

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 583 · prototype

```
llvm::ScalarEvolution::ScalarEvolution()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917088"></a>

## llvm::ScalarEvolution::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 585 · function

```
LLVMContext & llvm::ScalarEvolution::getContext() const
```

Возвращает результат F->getContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 585–585

```
585 Возвращает F->getContext()
```

<a id="sym-1917089"></a>

## llvm::ScalarEvolution::isSCEVable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 591 · prototype

```
bool llvm::ScalarEvolution::isSCEVable(Type * Ty) const
```

Комментарий исходника

```
isSCEVable - Test if values of the given type are analyzable within
the SCEV framework. This primarily includes integer types, and it
can optionally include pointer types if the ScalarEvolution class
has access to target-specific information.
```

<a id="sym-1917090"></a>

## llvm::ScalarEvolution::getTypeSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 595 · prototype

```
uint64_t llvm::ScalarEvolution::getTypeSizeInBits(Type * Ty) const
```

Комментарий исходника

```
getTypeSizeInBits - Return the size in bits of the specified type,
for which isSCEVable must return true.
```

<a id="sym-1917091"></a>

## llvm::ScalarEvolution::getEffectiveSCEVType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 601 · prototype

```
Type * llvm::ScalarEvolution::getEffectiveSCEVType(Type * Ty) const
```

Комментарий исходника

```
getEffectiveSCEVType - Return a type with the same bitwidth as
the given type and which represents how SCEV will treat the given
type, for which isSCEVable must return true. For pointer types,
this is the pointer-sized integer type.
```

<a id="sym-1917092"></a>

## llvm::ScalarEvolution::getSCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 605 · prototype

```
const SCEV * llvm::ScalarEvolution::getSCEV(Value * V)
```

Комментарий исходника

```
getSCEV - Return a SCEV expression for the full generality of the
specified expression.
```

<a id="sym-1917093"></a>

## llvm::ScalarEvolution::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 607 · prototype

```
const SCEV * llvm::ScalarEvolution::getConstant(ConstantInt * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917094"></a>

## llvm::ScalarEvolution::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 608 · prototype

```
const SCEV * llvm::ScalarEvolution::getConstant(const APInt & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917095"></a>

## llvm::ScalarEvolution::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 609 · prototype

```
const SCEV * llvm::ScalarEvolution::getConstant(Type * Ty,uint64_t V,bool isSigned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917096"></a>

## llvm::ScalarEvolution::getTruncateExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 610 · prototype

```
const SCEV * llvm::ScalarEvolution::getTruncateExpr(const SCEV * Op,Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917097"></a>

## llvm::ScalarEvolution::getZeroExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 611 · prototype

```
const SCEV * llvm::ScalarEvolution::getZeroExtendExpr(const SCEV * Op,Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917098"></a>

## llvm::ScalarEvolution::getSignExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 612 · prototype

```
const SCEV * llvm::ScalarEvolution::getSignExtendExpr(const SCEV * Op,Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917099"></a>

## llvm::ScalarEvolution::getAnyExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 613 · prototype

```
const SCEV * llvm::ScalarEvolution::getAnyExtendExpr(const SCEV * Op,Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917100"></a>

## llvm::ScalarEvolution::getAddExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 614 · prototype

```
const SCEV * llvm::ScalarEvolution::getAddExpr(SmallVectorImpl<const SCEV * > & Ops,SCEV::NoWrapFlags Flags=SCEV::FlagAnyWrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917101"></a>

## llvm::ScalarEvolution::getAddExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 616 · function

```
const SCEV * llvm::ScalarEvolution::getAddExpr(const SCEV * LHS,const SCEV * RHS,SCEV::NoWrapFlags Flags=SCEV::FlagAnyWrap)
```

AST · строки 616–622

```
618 Объявляет — SmallVector<const SCEV *, 2> Ops;
619 Вызывает Ops.push_back(LHS)
620 Вызывает Ops.push_back(RHS)
621 Возвращает getAddExpr(Ops, Flags)
```

<a id="sym-1917102"></a>

## llvm::ScalarEvolution::getAddExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 623 · function

```
const SCEV * llvm::ScalarEvolution::getAddExpr(const SCEV * Op0,const SCEV * Op1,const SCEV * Op2,SCEV::NoWrapFlags Flags=SCEV::FlagAnyWrap)
```

AST · строки 623–630

```
625 Объявляет — SmallVector<const SCEV *, 3> Ops;
626 Вызывает Ops.push_back(Op0)
627 Вызывает Ops.push_back(Op1)
628 Вызывает Ops.push_back(Op2)
629 Возвращает getAddExpr(Ops, Flags)
```

<a id="sym-1917103"></a>

## llvm::ScalarEvolution::getMulExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 631 · prototype

```
const SCEV * llvm::ScalarEvolution::getMulExpr(SmallVectorImpl<const SCEV * > & Ops,SCEV::NoWrapFlags Flags=SCEV::FlagAnyWrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917104"></a>

## llvm::ScalarEvolution::getMulExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 633 · function

```
const SCEV * llvm::ScalarEvolution::getMulExpr(const SCEV * LHS,const SCEV * RHS,SCEV::NoWrapFlags Flags=SCEV::FlagAnyWrap)
```

AST · строки 633–640

```
636 Объявляет — SmallVector<const SCEV *, 2> Ops;
637 Вызывает Ops.push_back(LHS)
638 Вызывает Ops.push_back(RHS)
639 Возвращает getMulExpr(Ops, Flags)
```

<a id="sym-1917105"></a>

## llvm::ScalarEvolution::getMulExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 641 · function

```
const SCEV * llvm::ScalarEvolution::getMulExpr(const SCEV * Op0,const SCEV * Op1,const SCEV * Op2,SCEV::NoWrapFlags Flags=SCEV::FlagAnyWrap)
```

AST · строки 641–648

```
643 Объявляет — SmallVector<const SCEV *, 3> Ops;
644 Вызывает Ops.push_back(Op0)
645 Вызывает Ops.push_back(Op1)
646 Вызывает Ops.push_back(Op2)
647 Возвращает getMulExpr(Ops, Flags)
```

<a id="sym-1917106"></a>

## llvm::ScalarEvolution::getUDivExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 649 · prototype

```
const SCEV * llvm::ScalarEvolution::getUDivExpr(const SCEV * LHS,const SCEV * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917107"></a>

## llvm::ScalarEvolution::getUDivExactExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 650 · prototype

```
const SCEV * llvm::ScalarEvolution::getUDivExactExpr(const SCEV * LHS,const SCEV * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917108"></a>

## llvm::ScalarEvolution::getAddRecExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 651 · prototype

```
const SCEV * llvm::ScalarEvolution::getAddRecExpr(const SCEV * Start,const SCEV * Step,const Loop * L,SCEV::NoWrapFlags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917109"></a>

## llvm::ScalarEvolution::getAddRecExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 653 · prototype

```
const SCEV * llvm::ScalarEvolution::getAddRecExpr(SmallVectorImpl<const SCEV * > & Operands,const Loop * L,SCEV::NoWrapFlags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917110"></a>

## llvm::ScalarEvolution::getAddRecExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 655 · function

```
const SCEV * llvm::ScalarEvolution::getAddRecExpr(const SmallVectorImpl<const SCEV * > & Operands,const Loop * L,SCEV::NoWrapFlags Flags)
```

AST · строки 655–659

```
657 Объявляет — SmallVector<const SCEV *, 4> NewOp(Operands.begin(), Operands.end());
658 Возвращает getAddRecExpr(NewOp, L, Flags)
```

<a id="sym-1917111"></a>

## llvm::ScalarEvolution::getGEPExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 666 · prototype

```
const SCEV * llvm::ScalarEvolution::getGEPExpr(Type * PointeeType,const SCEV * BaseExpr,const SmallVectorImpl<const SCEV * > & IndexExprs,bool InBounds=false)
```

Комментарий исходника

```
\brief Returns an expression for a GEP

\p PointeeType The type used as the basis for the pointer arithmetics
\p BaseExpr The expression for the pointer operand.
\p IndexExprs The expressions for the indices.
\p InBounds Whether the GEP is in bounds.
```

<a id="sym-1917112"></a>

## llvm::ScalarEvolution::getSMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 669 · prototype

```
const SCEV * llvm::ScalarEvolution::getSMaxExpr(const SCEV * LHS,const SCEV * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917113"></a>

## llvm::ScalarEvolution::getSMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 670 · prototype

```
const SCEV * llvm::ScalarEvolution::getSMaxExpr(SmallVectorImpl<const SCEV * > & Operands)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917114"></a>

## llvm::ScalarEvolution::getUMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 671 · prototype

```
const SCEV * llvm::ScalarEvolution::getUMaxExpr(const SCEV * LHS,const SCEV * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917115"></a>

## llvm::ScalarEvolution::getUMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 672 · prototype

```
const SCEV * llvm::ScalarEvolution::getUMaxExpr(SmallVectorImpl<const SCEV * > & Operands)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917116"></a>

## llvm::ScalarEvolution::getSMinExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 673 · prototype

```
const SCEV * llvm::ScalarEvolution::getSMinExpr(const SCEV * LHS,const SCEV * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917117"></a>

## llvm::ScalarEvolution::getUMinExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 674 · prototype

```
const SCEV * llvm::ScalarEvolution::getUMinExpr(const SCEV * LHS,const SCEV * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917118"></a>

## llvm::ScalarEvolution::getUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 675 · prototype

```
const SCEV * llvm::ScalarEvolution::getUnknown(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917119"></a>

## llvm::ScalarEvolution::getCouldNotCompute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 676 · prototype

```
const SCEV * llvm::ScalarEvolution::getCouldNotCompute()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917120"></a>

## llvm::ScalarEvolution::getSizeOfExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 681 · prototype

```
const SCEV * llvm::ScalarEvolution::getSizeOfExpr(Type * IntTy,Type * AllocTy)
```

Комментарий исходника

```
getSizeOfExpr - Return an expression for sizeof AllocTy that is type
IntTy
```

<a id="sym-1917121"></a>

## llvm::ScalarEvolution::getOffsetOfExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 686 · prototype

```
const SCEV * llvm::ScalarEvolution::getOffsetOfExpr(Type * IntTy,StructType * STy,unsigned FieldNo)
```

Комментарий исходника

```
getOffsetOfExpr - Return an expression for offsetof on the given field
with type IntTy
```

<a id="sym-1917122"></a>

## llvm::ScalarEvolution::getNegativeSCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 690 · prototype

```
const SCEV * llvm::ScalarEvolution::getNegativeSCEV(const SCEV * V)
```

Комментарий исходника

```
getNegativeSCEV - Return the SCEV object corresponding to -V.
```

<a id="sym-1917123"></a>

## llvm::ScalarEvolution::getNotSCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 694 · prototype

```
const SCEV * llvm::ScalarEvolution::getNotSCEV(const SCEV * V)
```

Комментарий исходника

```
getNotSCEV - Return the SCEV object corresponding to ~V.
```

<a id="sym-1917124"></a>

## llvm::ScalarEvolution::getMinusSCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 697 · prototype

```
const SCEV * llvm::ScalarEvolution::getMinusSCEV(const SCEV * LHS,const SCEV * RHS,SCEV::NoWrapFlags Flags=SCEV::FlagAnyWrap)
```

Комментарий исходника

```
getMinusSCEV - Return LHS-RHS.  Minus is represented in SCEV as A+B*-1.
```

<a id="sym-1917125"></a>

## llvm::ScalarEvolution::getTruncateOrZeroExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 703 · prototype

```
const SCEV * llvm::ScalarEvolution::getTruncateOrZeroExtend(const SCEV * V,Type * Ty)
```

Комментарий исходника

```
getTruncateOrZeroExtend - Return a SCEV corresponding to a conversion
of the input value to the specified type.  If the type must be
extended, it is zero extended.
```

<a id="sym-1917126"></a>

## llvm::ScalarEvolution::getTruncateOrSignExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 708 · prototype

```
const SCEV * llvm::ScalarEvolution::getTruncateOrSignExtend(const SCEV * V,Type * Ty)
```

Комментарий исходника

```
getTruncateOrSignExtend - Return a SCEV corresponding to a conversion
of the input value to the specified type.  If the type must be
extended, it is sign extended.
```

<a id="sym-1917127"></a>

## llvm::ScalarEvolution::getNoopOrZeroExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 713 · prototype

```
const SCEV * llvm::ScalarEvolution::getNoopOrZeroExtend(const SCEV * V,Type * Ty)
```

Комментарий исходника

```
getNoopOrZeroExtend - Return a SCEV corresponding to a conversion of
the input value to the specified type.  If the type must be extended,
it is zero extended.  The conversion must not be narrowing.
```

<a id="sym-1917128"></a>

## llvm::ScalarEvolution::getNoopOrSignExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 718 · prototype

```
const SCEV * llvm::ScalarEvolution::getNoopOrSignExtend(const SCEV * V,Type * Ty)
```

Комментарий исходника

```
getNoopOrSignExtend - Return a SCEV corresponding to a conversion of
the input value to the specified type.  If the type must be extended,
it is sign extended.  The conversion must not be narrowing.
```

<a id="sym-1917129"></a>

## llvm::ScalarEvolution::getNoopOrAnyExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 724 · prototype

```
const SCEV * llvm::ScalarEvolution::getNoopOrAnyExtend(const SCEV * V,Type * Ty)
```

Комментарий исходника

```
getNoopOrAnyExtend - Return a SCEV corresponding to a conversion of
the input value to the specified type. If the type must be extended,
it is extended with unspecified bits. The conversion must not be
narrowing.
```

<a id="sym-1917130"></a>

## llvm::ScalarEvolution::getTruncateOrNoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 729 · prototype

```
const SCEV * llvm::ScalarEvolution::getTruncateOrNoop(const SCEV * V,Type * Ty)
```

Комментарий исходника

```
getTruncateOrNoop - Return a SCEV corresponding to a conversion of the
input value to the specified type.  The conversion must not be
widening.
```

<a id="sym-1917131"></a>

## llvm::ScalarEvolution::getUMaxFromMismatchedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 734 · prototype

```
const SCEV * llvm::ScalarEvolution::getUMaxFromMismatchedTypes(const SCEV * LHS,const SCEV * RHS)
```

Комментарий исходника

```
getUMaxFromMismatchedTypes - Promote the operands to the wider of
the types using zero-extension, and then perform a umax operation
with them.
```

<a id="sym-1917132"></a>

## llvm::ScalarEvolution::getUMinFromMismatchedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 740 · prototype

```
const SCEV * llvm::ScalarEvolution::getUMinFromMismatchedTypes(const SCEV * LHS,const SCEV * RHS)
```

Комментарий исходника

```
getUMinFromMismatchedTypes - Promote the operands to the wider of
the types using zero-extension, and then perform a umin operation
with them.
```

<a id="sym-1917133"></a>

## llvm::ScalarEvolution::getPointerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 747 · prototype

```
const SCEV * llvm::ScalarEvolution::getPointerBase(const SCEV * V)
```

Комментарий исходника

```
getPointerBase - Transitively follow the chain of pointer-type operands
until reaching a SCEV that does not have a single pointer operand. This
returns a SCEVUnknown pointer for well-formed pointer-type expressions,
but corner cases do exist.
```

<a id="sym-1917134"></a>

## llvm::ScalarEvolution::getSCEVAtScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 759 · prototype

```
const SCEV * llvm::ScalarEvolution::getSCEVAtScope(const SCEV * S,const Loop * L)
```

Комментарий исходника

```
getSCEVAtScope - Return a SCEV expression for the specified value
at the specified scope in the program.  The L value specifies a loop
nest to evaluate the expression at, where null is the top-level or a
specified loop is immediately inside of the loop.

This method can be used to compute the exit value for a variable defined
in a loop by querying what the value will hold in the parent loop.

In the case that a relevant loop exit value cannot be computed, the
original value V is returned.
```

<a id="sym-1917135"></a>

## llvm::ScalarEvolution::getSCEVAtScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 763 · prototype

```
const SCEV * llvm::ScalarEvolution::getSCEVAtScope(Value * V,const Loop * L)
```

Комментарий исходника

```
getSCEVAtScope - This is a convenience function which does
getSCEVAtScope(getSCEV(V), L).
```

<a id="sym-1917136"></a>

## llvm::ScalarEvolution::isLoopEntryGuardedByCond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 768 · prototype

```
bool llvm::ScalarEvolution::isLoopEntryGuardedByCond(const Loop * L,ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS)
```

Комментарий исходника

```
isLoopEntryGuardedByCond - Test whether entry to the loop is protected
by a conditional between LHS and RHS.  This is used to help avoid max
expressions in loop trip counts, and to eliminate casts.
```

<a id="sym-1917137"></a>

## llvm::ScalarEvolution::isLoopBackedgeGuardedByCond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 774 · prototype

```
bool llvm::ScalarEvolution::isLoopBackedgeGuardedByCond(const Loop * L,ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS)
```

Комментарий исходника

```
isLoopBackedgeGuardedByCond - Test whether the backedge of the loop is
protected by a conditional between LHS and RHS.  This is used to
to eliminate casts.
```

<a id="sym-1917138"></a>

## llvm::ScalarEvolution::getSmallConstantTripCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 782 · prototype

```
unsigned llvm::ScalarEvolution::getSmallConstantTripCount(Loop * L)
```

Комментарий исходника

```
\brief Returns the maximum trip count of the loop if it is a single-exit
loop and we can compute a small maximum for that loop.

Implemented in terms of the \c getSmallConstantTripCount overload with
the single exiting block passed to it. See that routine for details.
```

<a id="sym-1917139"></a>

## llvm::ScalarEvolution::getSmallConstantTripCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 791 · prototype

```
unsigned llvm::ScalarEvolution::getSmallConstantTripCount(Loop * L,BasicBlock * ExitingBlock)
```

Комментарий исходника

```
getSmallConstantTripCount - Returns the maximum trip count of this loop
as a normal unsigned value. Returns 0 if the trip count is unknown or
not constant. This "trip count" assumes that control exits via
ExitingBlock. More precisely, it is the number of times that control may
reach ExitingBlock before taking the branch. For loops with multiple
exits, it may not be the number times that the loop header executes if
the loop exits prematurely via another branch.
```

<a id="sym-1917140"></a>

## llvm::ScalarEvolution::getSmallConstantTripMultiple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 799 · prototype

```
unsigned llvm::ScalarEvolution::getSmallConstantTripMultiple(Loop * L)
```

Комментарий исходника

```
\brief Returns the largest constant divisor of the trip count of the
loop if it is a single-exit loop and we can compute a small maximum for
that loop.

Implemented in terms of the \c getSmallConstantTripMultiple overload with
the single exiting block passed to it. See that routine for details.
```

<a id="sym-1917141"></a>

## llvm::ScalarEvolution::getSmallConstantTripMultiple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 807 · prototype

```
unsigned llvm::ScalarEvolution::getSmallConstantTripMultiple(Loop * L,BasicBlock * ExitingBlock)
```

Комментарий исходника

```
getSmallConstantTripMultiple - Returns the largest constant divisor of
the trip count of this loop as a normal unsigned value, if
possible. This means that the actual trip count is always a multiple of
the returned value (don't forget the trip count could very well be zero
as well!). As explained in the comments for getSmallConstantTripCount,
this assumes that control exits the loop via ExitingBlock.
```

<a id="sym-1917142"></a>

## llvm::ScalarEvolution::getExitCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 812 · prototype

```
const SCEV * llvm::ScalarEvolution::getExitCount(Loop * L,BasicBlock * ExitingBlock)
```

Комментарий исходника

```
getExitCount - Get the expression for the number of loop iterations for
which this loop is guaranteed not to exit via ExitingBlock. Otherwise
return SCEVCouldNotCompute.
```

<a id="sym-1917143"></a>

## llvm::ScalarEvolution::getBackedgeTakenCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 825 · prototype

```
const SCEV * llvm::ScalarEvolution::getBackedgeTakenCount(const Loop * L)
```

Комментарий исходника

```
getBackedgeTakenCount - If the specified loop has a predictable
backedge-taken count, return it, otherwise return a SCEVCouldNotCompute
object. The backedge-taken count is the number of times the loop header
will be branched to from within the loop. This is one less than the
trip count of the loop, since it doesn't count the first iteration,
when the header is branched to from outside the loop.

Note that it is not valid to call this method on a loop without a
loop-invariant backedge-taken count (see
hasLoopInvariantBackedgeTakenCount).
```

<a id="sym-1917144"></a>

## llvm::ScalarEvolution::getMaxBackedgeTakenCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 830 · prototype

```
const SCEV * llvm::ScalarEvolution::getMaxBackedgeTakenCount(const Loop * L)
```

Комментарий исходника

```
getMaxBackedgeTakenCount - Similar to getBackedgeTakenCount, except
return the least SCEV value that is known never to be less than the
actual backedge taken count.
```

<a id="sym-1917145"></a>

## llvm::ScalarEvolution::hasLoopInvariantBackedgeTakenCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 834 · prototype

```
bool llvm::ScalarEvolution::hasLoopInvariantBackedgeTakenCount(const Loop * L)
```

Комментарий исходника

```
hasLoopInvariantBackedgeTakenCount - Return true if the specified loop
has an analyzable loop-invariant backedge-taken count.
```

<a id="sym-1917146"></a>

## llvm::ScalarEvolution::forgetLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 840 · prototype

```
void llvm::ScalarEvolution::forgetLoop(const Loop * L)
```

Комментарий исходника

```
forgetLoop - This method should be called by the client when it has
changed a loop in a way that may effect ScalarEvolution's ability to
compute a trip count, or if the loop is deleted.  This call is
potentially expensive for large loop bodies.
```

<a id="sym-1917147"></a>

## llvm::ScalarEvolution::forgetValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 845 · prototype

```
void llvm::ScalarEvolution::forgetValue(Value * V)
```

Комментарий исходника

```
forgetValue - This method should be called by the client when it has
changed a value in a way that may effect its value, or which may
disconnect it from a def-use chain linking it to a loop.
```

<a id="sym-1917148"></a>

## llvm::ScalarEvolution::forgetLoopDispositions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 852 · function

```
void llvm::ScalarEvolution::forgetLoopDispositions(const Loop * L)
```

Передаёт управление LoopDispositions.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 852–852

```
852 Вызывает LoopDispositions.clear()
```

<a id="sym-1917149"></a>

## llvm::ScalarEvolution::GetMinTrailingZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 859 · prototype

```
uint32_t llvm::ScalarEvolution::GetMinTrailingZeros(const SCEV * S)
```

Комментарий исходника

```
GetMinTrailingZeros - Determine the minimum number of zero bits that S
is guaranteed to end in (at every loop iteration).  It is, at the same
time, the minimum number of times S is divisible by 2.  For example,
given {4,+,8} it returns 2.  If S is guaranteed to be 0, it returns the
bitwidth of S.
```

<a id="sym-1917150"></a>

## llvm::ScalarEvolution::getUnsignedRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 863 · function

```
ConstantRange llvm::ScalarEvolution::getUnsignedRange(const SCEV * S)
```

Возвращает результат getRange с аргументами S, HINT_RANGE_UNSIGNED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–865

```
864 Возвращает getRange(S, HINT_RANGE_UNSIGNED)
```

<a id="sym-1917151"></a>

## llvm::ScalarEvolution::getSignedRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 869 · function

```
ConstantRange llvm::ScalarEvolution::getSignedRange(const SCEV * S)
```

Возвращает результат getRange с аргументами S, HINT_RANGE_SIGNED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–871

```
870 Возвращает getRange(S, HINT_RANGE_SIGNED)
```

<a id="sym-1917152"></a>

## llvm::ScalarEvolution::isKnownNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 875 · prototype

```
bool llvm::ScalarEvolution::isKnownNegative(const SCEV * S)
```

Комментарий исходника

```
isKnownNegative - Test if the given expression is known to be negative.
```

<a id="sym-1917153"></a>

## llvm::ScalarEvolution::isKnownPositive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 879 · prototype

```
bool llvm::ScalarEvolution::isKnownPositive(const SCEV * S)
```

Комментарий исходника

```
isKnownPositive - Test if the given expression is known to be positive.
```

<a id="sym-1917154"></a>

## llvm::ScalarEvolution::isKnownNonNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 884 · prototype

```
bool llvm::ScalarEvolution::isKnownNonNegative(const SCEV * S)
```

Комментарий исходника

```
isKnownNonNegative - Test if the given expression is known to be
non-negative.
```

<a id="sym-1917155"></a>

## llvm::ScalarEvolution::isKnownNonPositive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 889 · prototype

```
bool llvm::ScalarEvolution::isKnownNonPositive(const SCEV * S)
```

Комментарий исходника

```
isKnownNonPositive - Test if the given expression is known to be
non-positive.
```

<a id="sym-1917156"></a>

## llvm::ScalarEvolution::isKnownNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 894 · prototype

```
bool llvm::ScalarEvolution::isKnownNonZero(const SCEV * S)
```

Комментарий исходника

```
isKnownNonZero - Test if the given expression is known to be
non-zero.
```

<a id="sym-1917157"></a>

## llvm::ScalarEvolution::isKnownPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 899 · prototype

```
bool llvm::ScalarEvolution::isKnownPredicate(ICmpInst::Predicate Pred,const SCEV * LHS,const SCEV * RHS)
```

Комментарий исходника

```
isKnownPredicate - Test if the given expression is known to satisfy
the condition described by Pred, LHS, and RHS.
```

<a id="sym-1917158"></a>

## llvm::ScalarEvolution::SimplifyICmpOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 907 · prototype

```
bool llvm::ScalarEvolution::SimplifyICmpOperands(ICmpInst::Predicate & Pred,const SCEV * & LHS,const SCEV * & RHS,unsigned Depth=0)
```

Комментарий исходника

```
SimplifyICmpOperands - Simplify LHS and RHS in a comparison with
predicate Pred. Return true iff any changes were made. If the
operands are provably equal or unequal, LHS and RHS are set to
the same value and Pred is set to either ICMP_EQ or ICMP_NE.
```

<a id="sym-1917159"></a>

## llvm::ScalarEvolution::getLoopDisposition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 914 · prototype

```
LoopDisposition llvm::ScalarEvolution::getLoopDisposition(const SCEV * S,const Loop * L)
```

Комментарий исходника

```
getLoopDisposition - Return the "disposition" of the given SCEV with
respect to the given loop.
```

<a id="sym-1917160"></a>

## llvm::ScalarEvolution::isLoopInvariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 918 · prototype

```
bool llvm::ScalarEvolution::isLoopInvariant(const SCEV * S,const Loop * L)
```

Комментарий исходника

```
isLoopInvariant - Return true if the value of the given SCEV is
unchanging in the specified loop.
```

<a id="sym-1917161"></a>

## llvm::ScalarEvolution::hasComputableLoopEvolution

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 924 · prototype

```
bool llvm::ScalarEvolution::hasComputableLoopEvolution(const SCEV * S,const Loop * L)
```

Комментарий исходника

```
hasComputableLoopEvolution - Return true if the given SCEV changes value
in a known way in the specified loop.  This property being true implies
that the value is variant in the loop AND that we can emit an expression
to compute the value of the expression at any particular loop iteration.
```

<a id="sym-1917162"></a>

## llvm::ScalarEvolution::getBlockDisposition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 928 · prototype

```
BlockDisposition llvm::ScalarEvolution::getBlockDisposition(const SCEV * S,const BasicBlock * BB)
```

Комментарий исходника

```
getLoopDisposition - Return the "disposition" of the given SCEV with
respect to the given block.
```

<a id="sym-1917163"></a>

## llvm::ScalarEvolution::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 932 · prototype

```
bool llvm::ScalarEvolution::dominates(const SCEV * S,const BasicBlock * BB)
```

Комментарий исходника

```
dominates - Return true if elements that makes up the given SCEV
dominate the specified basic block.
```

<a id="sym-1917164"></a>

## llvm::ScalarEvolution::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 936 · prototype

```
bool llvm::ScalarEvolution::properlyDominates(const SCEV * S,const BasicBlock * BB)
```

Комментарий исходника

```
properlyDominates - Return true if elements that makes up the given SCEV
properly dominate the specified basic block.
```

<a id="sym-1917165"></a>

## llvm::ScalarEvolution::hasOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 940 · prototype

```
bool llvm::ScalarEvolution::hasOperand(const SCEV * S,const SCEV * Op) const
```

Комментарий исходника

```
hasOperand - Test whether the given SCEV has Op as a direct or
indirect operand.
```

<a id="sym-1917166"></a>

## llvm::ScalarEvolution::getElementSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 943 · prototype

```
const SCEV * llvm::ScalarEvolution::getElementSize(Instruction * Inst)
```

Комментарий исходника

```
Return the size of an element read or written by Inst.
```

<a id="sym-1917167"></a>

## llvm::ScalarEvolution::findArrayDimensions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 947 · prototype

```
void llvm::ScalarEvolution::findArrayDimensions(SmallVectorImpl<const SCEV * > & Terms,SmallVectorImpl<const SCEV * > & Sizes,const SCEV * ElementSize) const
```

Комментарий исходника

```
Compute the array dimensions Sizes from the set of Terms extracted from
the memory access function of this SCEVAddRecExpr.
```

<a id="sym-1917168"></a>

## llvm::ScalarEvolution::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 951 · prototype

```
bool llvm::ScalarEvolution::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917169"></a>

## llvm::ScalarEvolution::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 952 · prototype

```
void llvm::ScalarEvolution::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917170"></a>

## llvm::ScalarEvolution::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 953 · prototype

```
void llvm::ScalarEvolution::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917171"></a>

## llvm::ScalarEvolution::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 954 · prototype

```
void llvm::ScalarEvolution::print(raw_ostream & OS,const Module * =nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917172"></a>

## llvm::ScalarEvolution::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 955 · prototype

```
void llvm::ScalarEvolution::verifyAnalysis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917173"></a>

## llvm::ScalarEvolution::collectParametricTerms

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 958 · prototype

```
void llvm::ScalarEvolution::collectParametricTerms(const SCEV * Expr,SmallVectorImpl<const SCEV * > & Terms)
```

Комментарий исходника

```
Collect parametric terms occurring in step expressions.
```

<a id="sym-1917174"></a>

## llvm::ScalarEvolution::computeAccessFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 964 · prototype

```
void llvm::ScalarEvolution::computeAccessFunctions(const SCEV * Expr,SmallVectorImpl<const SCEV * > & Subscripts,SmallVectorImpl<const SCEV * > & Sizes)
```

Комментарий исходника

```
Return in Subscripts the access functions for each dimension in Sizes.
```

<a id="sym-1917175"></a>

## llvm::ScalarEvolution::delinearize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 1032 · prototype

```
void llvm::ScalarEvolution::delinearize(const SCEV * Expr,SmallVectorImpl<const SCEV * > & Subscripts,SmallVectorImpl<const SCEV * > & Sizes,const SCEV * ElementSize)
```

Комментарий исходника

```
Split this SCEVAddRecExpr into two vectors of SCEVs representing the
subscripts and sizes of an array access.

The delinearization is a 3 step process: the first two steps compute the
sizes of each subscript and the third step computes the access functions
for the delinearized array:

1. Find the terms in the step functions
2. Compute the array size
3. Compute the access function: divide the SCEV by the array size
starting with the innermost dimensions found in step 2. The Quotient
is the SCEV to be divided in the next step of the recursion. The
Remainder is the subscript of the innermost dimension. Loop over all
array dimensions computed in step 2.

To compute a uniform array size for several memory accesses to the same
object, one can collect in step 1 all the step terms for all the memory
accesses, and compute in step 2 a unique array shape. This guarantees
that the array shape will be the same across all memory accesses.

FIXME: We could derive the result of steps 1 and 2 from a description of
the array shape given in metadata.

Example:

A[][n][m]

for i
for j
for k
A[j+k][2i][5i] =

The initial SCEV:

A[{{{0,+,2*m+5}_i, +, n*m}_j, +, n*m}_k]

1. Find the different terms in the step functions:
-> [2*m, 5, n*m, n*m]

2. Compute the array size: sort and unique them
-> [n*m, 2*m, 5]
find the GCD of all the terms = 1
divide by the GCD and erase constant terms
-> [n*m, 2*m]
GCD = m
divide by GCD -> [n, 2]
remove constant terms
-> [n]
size of the array is A[unknown][n][m]

3. Compute the access function
a. Divide {{{0,+,2*m+5}_i, +, n*m}_j, +, n*m}_k by the innermost size m
Quotient: {{{0,+,2}_i, +, n}_j, +, n}_k
Remainder: {{{0,+,5}_i, +, 0}_j, +, 0}_k
The remainder is the subscript of the innermost array dimension: [5i].

b. Divide Quotient: {{{0,+,2}_i, +, n}_j, +, n}_k by next outer size n
Quotient: {{{0,+,0}_i, +, 1}_j, +, 1}_k
Remainder: {{{0,+,2}_i, +, 0}_j, +, 0}_k
The Remainder is the subscript of the next array dimension: [2i].

The subscript of the outermost dimension is the Quotient: [j+k].

Overall, we have: A[][n][m], and the access function: A[j+k][2i][5i].
```

<a id="sym-1917176"></a>

## llvm::ScalarEvolution::computeBECount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 1040 · prototype

```
const SCEV * llvm::ScalarEvolution::computeBECount(const SCEV * Delta,const SCEV * Stride,bool Equality)
```

Комментарий исходника

```
Compute the backedge taken count knowing the interval difference, the
stride and presence of the equality in the comparison.
```

<a id="sym-1917177"></a>

## llvm::ScalarEvolution::doesIVOverflowOnLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 1046 · prototype

```
bool llvm::ScalarEvolution::doesIVOverflowOnLT(const SCEV * RHS,const SCEV * Stride,bool IsSigned,bool NoWrap)
```

Комментарий исходника

```
Verify if an linear IV with positive stride can overflow when in a
less-than comparison, knowing the invariant term of the comparison,
the stride and the knowledge of NSW/NUW flags on the recurrence.
```

<a id="sym-1917178"></a>

## llvm::ScalarEvolution::doesIVOverflowOnGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolution.h, строка 1052 · prototype

```
bool llvm::ScalarEvolution::doesIVOverflowOnGT(const SCEV * RHS,const SCEV * Stride,bool IsSigned,bool NoWrap)
```

Комментарий исходника

```
Verify if an linear IV with negative stride can overflow when in a
greater-than comparison, knowing the invariant term of the comparison,
the stride and the knowledge of NSW/NUW flags on the recurrence.
```

<a id="sym-1917179"></a>

## llvm::isSafeToExpand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 29 · prototype

```
bool llvm::isSafeToExpand(const SCEV * S,ScalarEvolution & SE)
```

Комментарий исходника

```
Return true if the given expression is safe to expand in the sense that
all materialized values are safe to speculate.
```

<a id="sym-1917180"></a>

## llvm::SCEVExpander::SCEVExpander

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 94 · function

```
llvm::SCEVExpander::SCEVExpander(ScalarEvolution & se,const DataLayout & DL,const char * name)
```

AST · строки 94–102

```
96 Инициализирует — : SE(se), DL(DL), IVName(name), IVIncInsertLoop(nullptr), IVIncInsertPos(nullptr), CanonicalMode(true), LSRMode(false), Builder(se.getContext(), TargetFolder(DL))
99 Ветка препроцессора — #ifndef NDEBUG
100   Записывает в DebugType значение ""
```

<a id="sym-1917181"></a>

## llvm::SCEVExpander::setDebugType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 105 · function

```
void llvm::SCEVExpander::setDebugType(const char * s)
```

Выполняет присваивание DebugType из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в DebugType значение s
```

<a id="sym-1917182"></a>

## llvm::SCEVExpander::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 111 · function

```
void llvm::SCEVExpander::clear()
```

AST · строки 111–116

```
112 Вызывает InsertedExpressions.clear()
113 Вызывает InsertedValues.clear()
114 Вызывает InsertedPostIncValues.clear()
115 Вызывает ChainedPhis.clear()
```

<a id="sym-1917183"></a>

## llvm::SCEVExpander::isHighCostExpansion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 120 · function

```
bool llvm::SCEVExpander::isHighCostExpansion(const SCEV * Expr,Loop * L)
```

AST · строки 120–123

```
121 Объявляет — SmallPtrSet<const SCEV *, 8> Processed;
122 Возвращает isHighCostExpansionHelper(Expr, L, Processed)
```

<a id="sym-1917184"></a>

## llvm::SCEVExpander::getOrInsertCanonicalInductionVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 129 · prototype

```
PHINode * llvm::SCEVExpander::getOrInsertCanonicalInductionVariable(const Loop * L,Type * Ty)
```

Комментарий исходника

```
\brief This method returns the canonical induction variable of the
specified type for the specified loop (inserting one if there is none).
A canonical induction variable starts at zero and steps by one on each
iteration.
```

<a id="sym-1917185"></a>

## llvm::SCEVExpander::getIVIncOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 132 · prototype

```
Instruction * llvm::SCEVExpander::getIVIncOperand(Instruction * IncV,Instruction * InsertPos,bool allowScale)
```

Комментарий исходника

```
\brief Return the induction variable increment's IV operand.
```

<a id="sym-1917186"></a>

## llvm::SCEVExpander::hoistIVInc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 136 · prototype

```
bool llvm::SCEVExpander::hoistIVInc(Instruction * IncV,Instruction * InsertPos)
```

Комментарий исходника

```
\brief Utility for hoisting an IV increment.
```

<a id="sym-1917187"></a>

## llvm::SCEVExpander::replaceCongruentIVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 140 · prototype

```
unsigned llvm::SCEVExpander::replaceCongruentIVs(Loop * L,const DominatorTree * DT,SmallVectorImpl<WeakVH> & DeadInsts,const TargetTransformInfo * TTI=nullptr)
```

Комментарий исходника

```
\brief replace congruent phis with their most canonical
representative. Return the number of phis eliminated.
```

<a id="sym-1917188"></a>

## llvm::SCEVExpander::expandCodeFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 147 · prototype

```
Value * llvm::SCEVExpander::expandCodeFor(const SCEV * SH,Type * Ty,Instruction * I)
```

Комментарий исходника

```
\brief Insert code to directly compute the specified SCEV expression
into the program.  The inserted code is inserted into the specified
block.
```

<a id="sym-1917189"></a>

## llvm::SCEVExpander::setIVIncInsertPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 150 · function

```
void llvm::SCEVExpander::setIVIncInsertPos(const Loop * L,Instruction * Pos)
```

AST · строки 150–155

```
151 Вызывает assert(!CanonicalMode && "IV increment positions are not supported in CanonicalMode")
153 Записывает в IVIncInsertLoop значение L
154 Записывает в IVIncInsertPos значение Pos
```

<a id="sym-1917190"></a>

## llvm::SCEVExpander::setPostInc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 159 · function

```
void llvm::SCEVExpander::setPostInc(const PostIncLoopSet & L)
```

AST · строки 159–163

```
160 Вызывает assert(!CanonicalMode && "Post-inc expansion is not supported in CanonicalMode")
162 Записывает в PostIncLoops значение L
```

<a id="sym-1917191"></a>

## llvm::SCEVExpander::clearPostInc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 166 · function

```
void llvm::SCEVExpander::clearPostInc()
```

AST · строки 166–172

```
167 Вызывает PostIncLoops.clear()
171 Вызывает InsertedPostIncValues.clear()
```

<a id="sym-1917192"></a>

## llvm::SCEVExpander::disableCanonicalMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 177 · function

```
void llvm::SCEVExpander::disableCanonicalMode()
```

Выполняет присваивание CanonicalMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в CanonicalMode значение false
```

<a id="sym-1917193"></a>

## llvm::SCEVExpander::enableLSRMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 179 · function

```
void llvm::SCEVExpander::enableLSRMode()
```

Выполняет присваивание LSRMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в LSRMode значение true
```

<a id="sym-1917194"></a>

## llvm::SCEVExpander::clearInsertPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 184 · function

```
void llvm::SCEVExpander::clearInsertPoint()
```

Передаёт управление Builder.ClearInsertionPoint без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–186

```
185 Вызывает Builder.ClearInsertionPoint()
```

<a id="sym-1917195"></a>

## llvm::SCEVExpander::isInsertedInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 190 · function

```
bool llvm::SCEVExpander::isInsertedInstruction(Instruction * I) const
```

AST · строки 190–192

```
191 Возвращает InsertedValues.count(I) || InsertedPostIncValues.count(I)
```

<a id="sym-1917196"></a>

## llvm::SCEVExpander::setChainedPhi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 194 · function

```
void llvm::SCEVExpander::setChainedPhi(PHINode * PN)
```

Передаёт управление ChainedPhis.insert с аргументами PN. Сам вызов записан как отдельная инструкция.

AST · строки 194–194

```
194 Вызывает ChainedPhis.insert(PN)
```

<a id="sym-1917197"></a>

## llvm::SCEVExpander::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 197 · function

```
LLVMContext & llvm::SCEVExpander::getContext() const
```

Возвращает результат SE.getContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 197–197

```
197 Возвращает SE.getContext()
```

<a id="sym-1917198"></a>

## llvm::SCEVExpander::isHighCostExpansionHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 200 · prototype

```
bool llvm::SCEVExpander::isHighCostExpansionHelper(const SCEV * S,Loop * L,SmallPtrSetImpl<const SCEV * > & Processed)
```

Комментарий исходника

```
\brief Recursive helper function for isHighCostExpansion.
```

<a id="sym-1917199"></a>

## llvm::SCEVExpander::InsertBinop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 205 · prototype

```
Value * llvm::SCEVExpander::InsertBinop(Instruction::BinaryOps Opcode,Value * LHS,Value * RHS)
```

Комментарий исходника

```
\brief Insert the specified binary operator, doing a small amount
of work to avoid inserting an obviously redundant operation.
```

<a id="sym-1917200"></a>

## llvm::SCEVExpander::ReuseOrCreateCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 211 · prototype

```
Value * llvm::SCEVExpander::ReuseOrCreateCast(Value * V,Type * Ty,Instruction::CastOps Op,BasicBlock::iterator IP)
```

Комментарий исходника

```
\brief Arrange for there to be a cast of V to Ty at IP, reusing an
existing cast if a suitable one exists, moving an existing cast if a
suitable one exists but isn't in the right place, or or creating a new
one.
```

<a id="sym-1917201"></a>

## llvm::SCEVExpander::InsertNoopCastOfTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 217 · prototype

```
Value * llvm::SCEVExpander::InsertNoopCastOfTo(Value * V,Type * Ty)
```

Комментарий исходника

```
\brief Insert a cast of V to the specified type, which must be possible
with a noop cast, doing what we can to share the casts.
```

<a id="sym-1917202"></a>

## llvm::SCEVExpander::expandAddToGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 221 · prototype

```
Value * llvm::SCEVExpander::expandAddToGEP(const SCEV * const * op_begin,const SCEV * const * op_end,PointerType * PTy,Type * Ty,Value * V)
```

Комментарий исходника

```
\brief Expand a SCEVAddExpr with a pointer type into a GEP
instead of using ptrtoint+arithmetic+inttoptr.
```

<a id="sym-1917203"></a>

## llvm::SCEVExpander::expand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 225 · prototype

```
Value * llvm::SCEVExpander::expand(const SCEV * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917204"></a>

## llvm::SCEVExpander::expandCodeFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 231 · prototype

```
Value * llvm::SCEVExpander::expandCodeFor(const SCEV * SH,Type * Ty=nullptr)
```

Комментарий исходника

```
\brief Insert code to directly compute the specified SCEV expression
into the program.  The inserted code is inserted into the SCEVExpander's
current insertion point. If a type is specified, the result will be
expanded to have that type, with a cast if necessary.
```

<a id="sym-1917205"></a>

## llvm::SCEVExpander::getRelevantLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 234 · prototype

```
const Loop * llvm::SCEVExpander::getRelevantLoop(const SCEV *)
```

Комментарий исходника

```
\brief Determine the most "relevant" loop for the given SCEV.
```

<a id="sym-1917206"></a>

## llvm::SCEVExpander::visitConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 236 · function

```
Value * llvm::SCEVExpander::visitConstant(const SCEVConstant * S)
```

Возвращает результат S->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–238

```
237 Возвращает S->getValue()
```

<a id="sym-1917207"></a>

## llvm::SCEVExpander::visitTruncateExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 240 · prototype

```
Value * llvm::SCEVExpander::visitTruncateExpr(const SCEVTruncateExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917208"></a>

## llvm::SCEVExpander::visitZeroExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 242 · prototype

```
Value * llvm::SCEVExpander::visitZeroExtendExpr(const SCEVZeroExtendExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917209"></a>

## llvm::SCEVExpander::visitSignExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 244 · prototype

```
Value * llvm::SCEVExpander::visitSignExtendExpr(const SCEVSignExtendExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917210"></a>

## llvm::SCEVExpander::visitAddExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 246 · prototype

```
Value * llvm::SCEVExpander::visitAddExpr(const SCEVAddExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917211"></a>

## llvm::SCEVExpander::visitMulExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 248 · prototype

```
Value * llvm::SCEVExpander::visitMulExpr(const SCEVMulExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917212"></a>

## llvm::SCEVExpander::visitUDivExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 250 · prototype

```
Value * llvm::SCEVExpander::visitUDivExpr(const SCEVUDivExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917213"></a>

## llvm::SCEVExpander::visitAddRecExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 252 · prototype

```
Value * llvm::SCEVExpander::visitAddRecExpr(const SCEVAddRecExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917214"></a>

## llvm::SCEVExpander::visitSMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 254 · prototype

```
Value * llvm::SCEVExpander::visitSMaxExpr(const SCEVSMaxExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917215"></a>

## llvm::SCEVExpander::visitUMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 256 · prototype

```
Value * llvm::SCEVExpander::visitUMaxExpr(const SCEVUMaxExpr * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917216"></a>

## llvm::SCEVExpander::visitUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 258 · function

```
Value * llvm::SCEVExpander::visitUnknown(const SCEVUnknown * S)
```

Возвращает результат S->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает S->getValue()
```

<a id="sym-1917217"></a>

## llvm::SCEVExpander::rememberInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 262 · prototype

```
void llvm::SCEVExpander::rememberInstruction(Value * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917218"></a>

## llvm::SCEVExpander::isNormalAddRecExprPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 264 · prototype

```
bool llvm::SCEVExpander::isNormalAddRecExprPHI(PHINode * PN,Instruction * IncV,const Loop * L)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917219"></a>

## llvm::SCEVExpander::isExpandedAddRecExprPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 266 · prototype

```
bool llvm::SCEVExpander::isExpandedAddRecExprPHI(PHINode * PN,Instruction * IncV,const Loop * L)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917220"></a>

## llvm::SCEVExpander::expandAddRecExprLiterally

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 268 · prototype

```
Value * llvm::SCEVExpander::expandAddRecExprLiterally(const SCEVAddRecExpr *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917221"></a>

## llvm::SCEVExpander::getAddRecExprPHILiterally

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 269 · prototype

```
PHINode * llvm::SCEVExpander::getAddRecExprPHILiterally(const SCEVAddRecExpr * Normalized,const Loop * L,Type * ExpandTy,Type * IntTy,Type * & TruncTy,bool & InvertStep)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917222"></a>

## llvm::SCEVExpander::expandIVInc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpander.h, строка 275 · prototype

```
Value * llvm::SCEVExpander::expandIVInc(PHINode * PN,Value * StepV,const Loop * L,Type * ExpandTy,Type * IntTy,bool useSubtract)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917223"></a>

## llvm::SCEVConstant::SCEVConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 42 · function

```
llvm::SCEVConstant::SCEVConstant(const FoldingSetNodeIDRef ID,ConstantInt * v)
```

AST · строки 42–43

```
42 Инициализирует — : SCEV(ID, scConstant), V(v)
43 Пустое тело функции.
```

<a id="sym-1917224"></a>

## llvm::SCEVConstant::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 45 · function

```
ConstantInt * llvm::SCEVConstant::getValue() const
```

AST · строки 45–45

```
45 Возвращает V
```

<a id="sym-1917225"></a>

## llvm::SCEVConstant::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 47 · function

```
Type * llvm::SCEVConstant::getType() const
```

Возвращает результат V->getType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает V->getType()
```

<a id="sym-1917226"></a>

## llvm::SCEVConstant::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 50 · function

```
bool llvm::SCEVConstant::classof(const SCEV * S)
```

AST · строки 50–52

```
51 Возвращает S->getSCEVType() == scConstant
```

<a id="sym-1917227"></a>

## llvm::SCEVCastExpr::SCEVCastExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 63 · prototype

```
llvm::SCEVCastExpr::SCEVCastExpr(const FoldingSetNodeIDRef ID,unsigned SCEVTy,const SCEV * op,Type * ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917228"></a>

## llvm::SCEVCastExpr::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 67 · function

```
const SCEV * llvm::SCEVCastExpr::getOperand() const
```

AST · строки 67–67

```
67 Возвращает Op
```

<a id="sym-1917229"></a>

## llvm::SCEVCastExpr::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 68 · function

```
Type * llvm::SCEVCastExpr::getType() const
```

AST · строки 68–68

```
68 Возвращает Ty
```

<a id="sym-1917230"></a>

## llvm::SCEVCastExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 71 · function

```
bool llvm::SCEVCastExpr::classof(const SCEV * S)
```

AST · строки 71–75

```
72 Возвращает S->getSCEVType() == scTruncate || S->getSCEVType() == scZeroExtend || S->getSCEVType() == scSignExtend
```

<a id="sym-1917231"></a>

## llvm::SCEVTruncateExpr::SCEVTruncateExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 85 · prototype

```
llvm::SCEVTruncateExpr::SCEVTruncateExpr(const FoldingSetNodeIDRef ID,const SCEV * op,Type * ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917232"></a>

## llvm::SCEVTruncateExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 90 · function

```
bool llvm::SCEVTruncateExpr::classof(const SCEV * S)
```

AST · строки 90–92

```
91 Возвращает S->getSCEVType() == scTruncate
```

<a id="sym-1917233"></a>

## llvm::SCEVZeroExtendExpr::SCEVZeroExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 102 · prototype

```
llvm::SCEVZeroExtendExpr::SCEVZeroExtendExpr(const FoldingSetNodeIDRef ID,const SCEV * op,Type * ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917234"></a>

## llvm::SCEVZeroExtendExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 107 · function

```
bool llvm::SCEVZeroExtendExpr::classof(const SCEV * S)
```

AST · строки 107–109

```
108 Возвращает S->getSCEVType() == scZeroExtend
```

<a id="sym-1917235"></a>

## llvm::SCEVSignExtendExpr::SCEVSignExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 119 · prototype

```
llvm::SCEVSignExtendExpr::SCEVSignExtendExpr(const FoldingSetNodeIDRef ID,const SCEV * op,Type * ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917236"></a>

## llvm::SCEVSignExtendExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 124 · function

```
bool llvm::SCEVSignExtendExpr::classof(const SCEV * S)
```

AST · строки 124–126

```
125 Возвращает S->getSCEVType() == scSignExtend
```

<a id="sym-1917237"></a>

## llvm::SCEVNAryExpr::SCEVNAryExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 143 · function

```
llvm::SCEVNAryExpr::SCEVNAryExpr(const FoldingSetNodeIDRef ID,enum SCEVTypes T,const SCEV * const * O,size_t N)
```

AST · строки 143–145

```
145 Инициализирует — : SCEV(ID, T), Operands(O), NumOperands(N)
145 Пустое тело функции.
```

<a id="sym-1917238"></a>

## llvm::SCEVNAryExpr::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 148 · function

```
size_t llvm::SCEVNAryExpr::getNumOperands() const
```

AST · строки 148–148

```
148 Возвращает NumOperands
```

<a id="sym-1917239"></a>

## llvm::SCEVNAryExpr::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 149 · function

```
const SCEV * llvm::SCEVNAryExpr::getOperand(unsigned i) const
```

AST · строки 149–152

```
150 Вызывает assert(i < NumOperands && "Operand index out of range!")
151 Возвращает Operands[i]
```

<a id="sym-1917240"></a>

## llvm::SCEVNAryExpr::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 156 · function

```
op_iterator llvm::SCEVNAryExpr::op_begin() const
```

AST · строки 156–156

```
156 Возвращает Operands
```

<a id="sym-1917241"></a>

## llvm::SCEVNAryExpr::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 157 · function

```
op_iterator llvm::SCEVNAryExpr::op_end() const
```

AST · строки 157–157

```
157 Возвращает Operands + NumOperands
```

<a id="sym-1917242"></a>

## llvm::SCEVNAryExpr::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 158 · function

```
op_range llvm::SCEVNAryExpr::operands() const
```

AST · строки 158–160

```
159 Возвращает make_range(op_begin(), op_end())
```

<a id="sym-1917243"></a>

## llvm::SCEVNAryExpr::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 162 · function

```
Type * llvm::SCEVNAryExpr::getType() const
```

AST · строки 162–162

```
162 Возвращает getOperand(0)->getType()
```

<a id="sym-1917244"></a>

## llvm::SCEVNAryExpr::getNoWrapFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 164 · function

```
NoWrapFlags llvm::SCEVNAryExpr::getNoWrapFlags(NoWrapFlags Mask=NoWrapMask) const
```

AST · строки 164–166

```
165 Возвращает (NoWrapFlags)(SubclassData & Mask)
```

<a id="sym-1917245"></a>

## llvm::SCEVNAryExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 169 · function

```
bool llvm::SCEVNAryExpr::classof(const SCEV * S)
```

AST · строки 169–175

```
170 Возвращает S->getSCEVType() == scAddExpr || S->getSCEVType() == scMulExpr || S->getSCEVType() == scSMaxExpr || S->getSCEVType() == scUMaxExpr || S->getSCEVType() == scAddRecExpr
```

<a id="sym-1917246"></a>

## llvm::SCEVCommutativeExpr::SCEVCommutativeExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 184 · function

```
llvm::SCEVCommutativeExpr::SCEVCommutativeExpr(const FoldingSetNodeIDRef ID,enum SCEVTypes T,const SCEV * const * O,size_t N)
```

AST · строки 184–186

```
186 Инициализирует — : SCEVNAryExpr(ID, T, O, N)
186 Пустое тело функции.
```

<a id="sym-1917247"></a>

## llvm::SCEVCommutativeExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 190 · function

```
bool llvm::SCEVCommutativeExpr::classof(const SCEV * S)
```

AST · строки 190–195

```
191 Возвращает S->getSCEVType() == scAddExpr || S->getSCEVType() == scMulExpr || S->getSCEVType() == scSMaxExpr || S->getSCEVType() == scUMaxExpr
```

<a id="sym-1917248"></a>

## llvm::SCEVCommutativeExpr::setNoWrapFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 198 · function

```
void llvm::SCEVCommutativeExpr::setNoWrapFlags(NoWrapFlags Flags)
```

AST · строки 198–200

```
199 Обновляет SubclassData операцией |= с Flags
```

<a id="sym-1917249"></a>

## llvm::SCEVAddExpr::SCEVAddExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 210 · function

```
llvm::SCEVAddExpr::SCEVAddExpr(const FoldingSetNodeIDRef ID,const SCEV * const * O,size_t N)
```

AST · строки 210–213

```
212 Инициализирует — : SCEVCommutativeExpr(ID, scAddExpr, O, N)
212 Пустое тело функции.
```

<a id="sym-1917250"></a>

## llvm::SCEVAddExpr::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 216 · function

```
Type * llvm::SCEVAddExpr::getType() const
```

AST · строки 216–221

```
220 Возвращает getOperand(getNumOperands() - 1)->getType()
```

<a id="sym-1917251"></a>

## llvm::SCEVAddExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 224 · function

```
bool llvm::SCEVAddExpr::classof(const SCEV * S)
```

AST · строки 224–226

```
225 Возвращает S->getSCEVType() == scAddExpr
```

<a id="sym-1917252"></a>

## llvm::SCEVMulExpr::SCEVMulExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 235 · function

```
llvm::SCEVMulExpr::SCEVMulExpr(const FoldingSetNodeIDRef ID,const SCEV * const * O,size_t N)
```

AST · строки 235–238

```
237 Инициализирует — : SCEVCommutativeExpr(ID, scMulExpr, O, N)
237 Пустое тело функции.
```

<a id="sym-1917253"></a>

## llvm::SCEVMulExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 242 · function

```
bool llvm::SCEVMulExpr::classof(const SCEV * S)
```

AST · строки 242–244

```
243 Возвращает S->getSCEVType() == scMulExpr
```

<a id="sym-1917254"></a>

## llvm::SCEVUDivExpr::SCEVUDivExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 256 · function

```
llvm::SCEVUDivExpr::SCEVUDivExpr(const FoldingSetNodeIDRef ID,const SCEV * lhs,const SCEV * rhs)
```

AST · строки 256–257

```
257 Инициализирует — : SCEV(ID, scUDivExpr), LHS(lhs), RHS(rhs)
257 Пустое тело функции.
```

<a id="sym-1917255"></a>

## llvm::SCEVUDivExpr::getLHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 260 · function

```
const SCEV * llvm::SCEVUDivExpr::getLHS() const
```

AST · строки 260–260

```
260 Возвращает LHS
```

<a id="sym-1917256"></a>

## llvm::SCEVUDivExpr::getRHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 261 · function

```
const SCEV * llvm::SCEVUDivExpr::getRHS() const
```

AST · строки 261–261

```
261 Возвращает RHS
```

<a id="sym-1917257"></a>

## llvm::SCEVUDivExpr::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 263 · function

```
Type * llvm::SCEVUDivExpr::getType() const
```

AST · строки 263–270

```
269 Возвращает getRHS()->getType()
```

<a id="sym-1917258"></a>

## llvm::SCEVUDivExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 273 · function

```
bool llvm::SCEVUDivExpr::classof(const SCEV * S)
```

AST · строки 273–275

```
274 Возвращает S->getSCEVType() == scUDivExpr
```

<a id="sym-1917259"></a>

## llvm::SCEVAddRecExpr::SCEVAddRecExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 293 · function

```
llvm::SCEVAddRecExpr::SCEVAddRecExpr(const FoldingSetNodeIDRef ID,const SCEV * const * O,size_t N,const Loop * l)
```

AST · строки 293–295

```
295 Инициализирует — : SCEVNAryExpr(ID, scAddRecExpr, O, N), L(l)
295 Пустое тело функции.
```

<a id="sym-1917260"></a>

## llvm::SCEVAddRecExpr::getStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 298 · function

```
const SCEV * llvm::SCEVAddRecExpr::getStart() const
```

Возвращает результат индексирования Operands значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Operands.

AST · строки 298–298

```
298 Возвращает Operands[0]
```

<a id="sym-1917261"></a>

## llvm::SCEVAddRecExpr::getLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 299 · function

```
const Loop * llvm::SCEVAddRecExpr::getLoop() const
```

AST · строки 299–299

```
299 Возвращает L
```

<a id="sym-1917262"></a>

## llvm::SCEVAddRecExpr::getStepRecurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 305 · function

```
const SCEV * llvm::SCEVAddRecExpr::getStepRecurrence(ScalarEvolution & SE) const
```

AST · строки 305–310

```
306 Если (isAffine())
306   Возвращает getOperand(1)
307 Возвращает SE.getAddRecExpr(SmallVector<const SCEV *, 3>(op_begin()+1, op_end()), getLoop(), FlagAnyWrap)
```

<a id="sym-1917263"></a>

## llvm::SCEVAddRecExpr::isAffine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 314 · function

```
bool llvm::SCEVAddRecExpr::isAffine() const
```

AST · строки 314–318

```
317 Возвращает getNumOperands() == 2
```

<a id="sym-1917264"></a>

## llvm::SCEVAddRecExpr::isQuadratic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 323 · function

```
bool llvm::SCEVAddRecExpr::isQuadratic() const
```

AST · строки 323–325

```
324 Возвращает getNumOperands() == 3
```

<a id="sym-1917265"></a>

## llvm::SCEVAddRecExpr::setNoWrapFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 330 · function

```
void llvm::SCEVAddRecExpr::setNoWrapFlags(NoWrapFlags Flags)
```

AST · строки 330–334

```
331 Если (Flags & (FlagNUW | FlagNSW))
332   Записывает в Flags значение ScalarEvolution::setFlags(Flags, FlagNW)
333 Обновляет SubclassData операцией |= с Flags
```

<a id="sym-1917266"></a>

## llvm::SCEVAddRecExpr::evaluateAtIteration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 338 · prototype

```
const SCEV * llvm::SCEVAddRecExpr::evaluateAtIteration(const SCEV * It,ScalarEvolution & SE) const
```

Комментарий исходника

```
evaluateAtIteration - Return the value of this chain of recurrences at
the specified iteration number.
```

<a id="sym-1917267"></a>

## llvm::SCEVAddRecExpr::getNumIterationsInRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 346 · prototype

```
const SCEV * llvm::SCEVAddRecExpr::getNumIterationsInRange(ConstantRange Range,ScalarEvolution & SE) const
```

Комментарий исходника

```
getNumIterationsInRange - Return the number of iterations of this loop
that produce values in the specified constant range.  Another way of
looking at this is that it returns the first iteration number where the
value is not in the condition, thus computing the exit count.  If the
iteration count can't be computed, an instance of SCEVCouldNotCompute is
returned.
```

<a id="sym-1917268"></a>

## llvm::SCEVAddRecExpr::getPostIncExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 351 · function

```
const SCEVAddRecExpr * llvm::SCEVAddRecExpr::getPostIncExpr(ScalarEvolution & SE) const
```

AST · строки 351–353

```
352 Возвращает cast<SCEVAddRecExpr>(SE.getAddExpr(this, getStepRecurrence(SE)))
```

<a id="sym-1917269"></a>

## llvm::SCEVAddRecExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 356 · function

```
bool llvm::SCEVAddRecExpr::classof(const SCEV * S)
```

AST · строки 356–358

```
357 Возвращает S->getSCEVType() == scAddRecExpr
```

<a id="sym-1917270"></a>

## llvm::SCEVSMaxExpr::SCEVSMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 367 · function

```
llvm::SCEVSMaxExpr::SCEVSMaxExpr(const FoldingSetNodeIDRef ID,const SCEV * const * O,size_t N)
```

AST · строки 367–372

```
369 Инициализирует — : SCEVCommutativeExpr(ID, scSMaxExpr, O, N)
371 Вызывает setNoWrapFlags((NoWrapFlags)(FlagNUW | FlagNSW))
```

<a id="sym-1917271"></a>

## llvm::SCEVSMaxExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 376 · function

```
bool llvm::SCEVSMaxExpr::classof(const SCEV * S)
```

AST · строки 376–378

```
377 Возвращает S->getSCEVType() == scSMaxExpr
```

<a id="sym-1917272"></a>

## llvm::SCEVUMaxExpr::SCEVUMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 388 · function

```
llvm::SCEVUMaxExpr::SCEVUMaxExpr(const FoldingSetNodeIDRef ID,const SCEV * const * O,size_t N)
```

AST · строки 388–393

```
390 Инициализирует — : SCEVCommutativeExpr(ID, scUMaxExpr, O, N)
392 Вызывает setNoWrapFlags((NoWrapFlags)(FlagNUW | FlagNSW))
```

<a id="sym-1917273"></a>

## llvm::SCEVUMaxExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 397 · function

```
bool llvm::SCEVUMaxExpr::classof(const SCEV * S)
```

AST · строки 397–399

```
398 Возвращает S->getSCEVType() == scUMaxExpr
```

<a id="sym-1917274"></a>

## llvm::SCEVUnknown::deleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 411 · prototype

```
void llvm::SCEVUnknown::deleted()
```

Комментарий исходника

```
Implement CallbackVH.
```

<a id="sym-1917275"></a>

## llvm::SCEVUnknown::allUsesReplacedWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 412 · prototype

```
void llvm::SCEVUnknown::allUsesReplacedWith(Value * New)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917276"></a>

## llvm::SCEVUnknown::SCEVUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 423 · function

```
llvm::SCEVUnknown::SCEVUnknown(const FoldingSetNodeIDRef ID,Value * V,ScalarEvolution * se,SCEVUnknown * next)
```

AST · строки 423–425

```
424 Инициализирует — : SCEV(ID, scUnknown), CallbackVH(V), SE(se), Next(next)
425 Пустое тело функции.
```

<a id="sym-1917277"></a>

## llvm::SCEVUnknown::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 428 · function

```
Value * llvm::SCEVUnknown::getValue() const
```

Возвращает результат getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает getValPtr()
```

<a id="sym-1917278"></a>

## llvm::SCEVUnknown::isSizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 436 · prototype

```
bool llvm::SCEVUnknown::isSizeOf(Type * & AllocTy) const
```

Комментарий исходника

```
isSizeOf, isAlignOf, isOffsetOf - Test whether this is a special
constant representing a type size, alignment, or field offset in
a target-independent manner, and hasn't happened to have been
folded with other operations into something unrecognizable. This
is mainly only useful for pretty-printing and other situations
where it isn't absolutely required for these to succeed.
```

<a id="sym-1917279"></a>

## llvm::SCEVUnknown::isAlignOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 437 · prototype

```
bool llvm::SCEVUnknown::isAlignOf(Type * & AllocTy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917280"></a>

## llvm::SCEVUnknown::isOffsetOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 438 · prototype

```
bool llvm::SCEVUnknown::isOffsetOf(Type * & STy,Constant * & FieldNo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917281"></a>

## llvm::SCEVUnknown::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 440 · function

```
Type * llvm::SCEVUnknown::getType() const
```

AST · строки 440–440

```
440 Возвращает getValPtr()->getType()
```

<a id="sym-1917282"></a>

## llvm::SCEVUnknown::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 443 · function

```
bool llvm::SCEVUnknown::classof(const SCEV * S)
```

AST · строки 443–445

```
444 Возвращает S->getSCEVType() == scUnknown
```

<a id="sym-1917283"></a>

## llvm::SCEVVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 452 · function

```
RetVal llvm::SCEVVisitor::visit(const SCEV * S)
```

AST · строки 452–481

```
453 Выбор ветви — switch (S->getSCEVType())
454   Ветка scConstant
455     Возвращает ((SC*)this)->visitConstant((const SCEVConstant*)S)
456   Ветка scTruncate
457     Возвращает ((SC*)this)->visitTruncateExpr((const SCEVTruncateExpr*)S)
458   Ветка scZeroExtend
459     Возвращает ((SC*)this)->visitZeroExtendExpr((const SCEVZeroExtendExpr*)S)
460   Ветка scSignExtend
461     Возвращает ((SC*)this)->visitSignExtendExpr((const SCEVSignExtendExpr*)S)
462   Ветка scAddExpr
463     Возвращает ((SC*)this)->visitAddExpr((const SCEVAddExpr*)S)
464   Ветка scMulExpr
465     Возвращает ((SC*)this)->visitMulExpr((const SCEVMulExpr*)S)
466   Ветка scUDivExpr
467     Возвращает ((SC*)this)->visitUDivExpr((const SCEVUDivExpr*)S)
468   Ветка scAddRecExpr
469     Возвращает ((SC*)this)->visitAddRecExpr((const SCEVAddRecExpr*)S)
470   Ветка scSMaxExpr
471     Возвращает ((SC*)this)->visitSMaxExpr((const SCEVSMaxExpr*)S)
472   Ветка scUMaxExpr
473     Возвращает ((SC*)this)->visitUMaxExpr((const SCEVUMaxExpr*)S)
474   Ветка scUnknown
475     Возвращает ((SC*)this)->visitUnknown((const SCEVUnknown*)S)
476   Ветка scCouldNotCompute
477     Возвращает ((SC*)this)->visitCouldNotCompute((const SCEVCouldNotCompute*)S)
478   Ветка default
479     Вызывает llvm_unreachable("Unknown SCEV type!")
```

<a id="sym-1917284"></a>

## llvm::SCEVVisitor::visitCouldNotCompute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 483 · function

```
RetVal llvm::SCEVVisitor::visitCouldNotCompute(const SCEVCouldNotCompute * S)
```

Передаёт управление llvm_unreachable с аргументами "Invalid use of SCEVCouldNotCompute!". Сам вызов записан как отдельная инструкция.

AST · строки 483–485

```
484 Вызывает llvm_unreachable("Invalid use of SCEVCouldNotCompute!")
```

<a id="sym-1917285"></a>

## llvm::SCEVTraversal::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 501 · function

```
void llvm::SCEVTraversal::push(const SCEV * S)
```

AST · строки 501–504

```
502 Если (Visited.insert(S).second && Visitor.follow(S))
503   Вызывает Worklist.push_back(S)
```

<a id="sym-1917286"></a>

## llvm::SCEVTraversal::SCEVTraversal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 506 · function

```
llvm::SCEVTraversal::SCEVTraversal(SV & V)
```

AST · строки 506–506

```
506 Инициализирует — : Visitor(V)
506 Пустое тело функции.
```

<a id="sym-1917287"></a>

## llvm::SCEVTraversal::visitAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 508 · function

```
void llvm::SCEVTraversal::visitAll(const SCEV * Root)
```

AST · строки 508–546

```
509 Вызывает push(Root)
510 Цикл с условием — while (!Worklist.empty() && !Visitor.isDone())
511   Объявляет — const SCEV *S = Worklist.pop_back_val();
513   Выбор ветви — switch (S->getSCEVType())
514     Ветка scConstant
515     Ветка scUnknown
516       Выходит из ближайшего цикла или switch — break;
517     Ветка scTruncate
518     Ветка scZeroExtend
519     Ветка scSignExtend
520       Вызывает push(cast<SCEVCastExpr>(S)->getOperand())
521       Выходит из ближайшего цикла или switch — break;
522     Ветка scAddExpr
523     Ветка scMulExpr
524     Ветка scSMaxExpr
525     Ветка scUMaxExpr
526     Ветка scAddRecExpr
527       Объявляет — const SCEVNAryExpr *NAry = cast<SCEVNAryExpr>(S);
528       Цикл — for (SCEVNAryExpr::op_iterator I = NAry->op_begin(), E = NAry->op_end(); I != E; ++I)
530         Вызывает push(*I)
532       Выходит из ближайшего цикла или switch — break;
534     Ветка scUDivExpr
535       Объявляет — const SCEVUDivExpr *UDiv = cast<SCEVUDivExpr>(S);
536       Вызывает push(UDiv->getLHS())
537       Вызывает push(UDiv->getRHS())
538       Выходит из ближайшего цикла или switch — break;
540     Ветка scCouldNotCompute
541       Вызывает llvm_unreachable("Attempt to use a SCEVCouldNotCompute object!")
542     Ветка default
543       Вызывает llvm_unreachable("Unknown SCEV kind!")
```

<a id="sym-1917288"></a>

## llvm::visitAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 551 · function

```
void llvm::visitAll(const SCEV * Root,SV & Visitor)
```

AST · строки 551–554

```
552 Объявляет — SCEVTraversal<SV> T(Visitor);
553 Вызывает T.visitAll(Root)
```

<a id="sym-1917289"></a>

## llvm::SCEVParameterRewriter::rewrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 563 · function

```
const SCEV * llvm::SCEVParameterRewriter::rewrite(const SCEV * Scev,ScalarEvolution & SE,ValueToValueMap & Map,bool InterpretConsts=false)
```

AST · строки 563–568

```
566 Объявляет — SCEVParameterRewriter Rewriter(SE, Map, InterpretConsts);
567 Возвращает Rewriter.visit(Scev)
```

<a id="sym-1917290"></a>

## llvm::SCEVParameterRewriter::SCEVParameterRewriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 570 · function

```
llvm::SCEVParameterRewriter::SCEVParameterRewriter(ScalarEvolution & S,ValueToValueMap & M,bool C)
```

AST · строки 570–571

```
571 Инициализирует — : SE(S), Map(M), InterpretConsts(C)
571 Пустое тело функции.
```

<a id="sym-1917291"></a>

## llvm::SCEVParameterRewriter::visitConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 573 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitConstant(const SCEVConstant * Constant)
```

AST · строки 573–575

```
574 Возвращает Constant
```

<a id="sym-1917292"></a>

## llvm::SCEVParameterRewriter::visitTruncateExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 577 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitTruncateExpr(const SCEVTruncateExpr * Expr)
```

AST · строки 577–580

```
578 Объявляет — const SCEV *Operand = visit(Expr->getOperand());
579 Возвращает SE.getTruncateExpr(Operand, Expr->getType())
```

<a id="sym-1917293"></a>

## llvm::SCEVParameterRewriter::visitZeroExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 582 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitZeroExtendExpr(const SCEVZeroExtendExpr * Expr)
```

AST · строки 582–585

```
583 Объявляет — const SCEV *Operand = visit(Expr->getOperand());
584 Возвращает SE.getZeroExtendExpr(Operand, Expr->getType())
```

<a id="sym-1917294"></a>

## llvm::SCEVParameterRewriter::visitSignExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 587 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitSignExtendExpr(const SCEVSignExtendExpr * Expr)
```

AST · строки 587–590

```
588 Объявляет — const SCEV *Operand = visit(Expr->getOperand());
589 Возвращает SE.getSignExtendExpr(Operand, Expr->getType())
```

<a id="sym-1917295"></a>

## llvm::SCEVParameterRewriter::visitAddExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 592 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitAddExpr(const SCEVAddExpr * Expr)
```

AST · строки 592–597

```
593 Объявляет — SmallVector<const SCEV *, 2> Operands;
594 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
595   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
596 Возвращает SE.getAddExpr(Operands)
```

<a id="sym-1917296"></a>

## llvm::SCEVParameterRewriter::visitMulExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 599 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitMulExpr(const SCEVMulExpr * Expr)
```

AST · строки 599–604

```
600 Объявляет — SmallVector<const SCEV *, 2> Operands;
601 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
602   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
603 Возвращает SE.getMulExpr(Operands)
```

<a id="sym-1917297"></a>

## llvm::SCEVParameterRewriter::visitUDivExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 606 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitUDivExpr(const SCEVUDivExpr * Expr)
```

AST · строки 606–608

```
607 Возвращает SE.getUDivExpr(visit(Expr->getLHS()), visit(Expr->getRHS()))
```

<a id="sym-1917298"></a>

## llvm::SCEVParameterRewriter::visitAddRecExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 610 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitAddRecExpr(const SCEVAddRecExpr * Expr)
```

AST · строки 610–616

```
611 Объявляет — SmallVector<const SCEV *, 2> Operands;
612 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
613   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
614 Возвращает SE.getAddRecExpr(Operands, Expr->getLoop(), Expr->getNoWrapFlags())
```

<a id="sym-1917299"></a>

## llvm::SCEVParameterRewriter::visitSMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 618 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitSMaxExpr(const SCEVSMaxExpr * Expr)
```

AST · строки 618–623

```
619 Объявляет — SmallVector<const SCEV *, 2> Operands;
620 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
621   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
622 Возвращает SE.getSMaxExpr(Operands)
```

<a id="sym-1917300"></a>

## llvm::SCEVParameterRewriter::visitUMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 625 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitUMaxExpr(const SCEVUMaxExpr * Expr)
```

AST · строки 625–630

```
626 Объявляет — SmallVector<const SCEV *, 2> Operands;
627 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
628   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
629 Возвращает SE.getUMaxExpr(Operands)
```

<a id="sym-1917301"></a>

## llvm::SCEVParameterRewriter::visitUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 632 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitUnknown(const SCEVUnknown * Expr)
```

AST · строки 632–641

```
633 Объявляет — Value *V = Expr->getValue();
634 Если (Map.count(V))
635   Объявляет — Value *NV = Map[V];
636   Если (InterpretConsts && isa<ConstantInt>(NV))
637     Возвращает SE.getConstant(cast<ConstantInt>(NV))
638   Возвращает SE.getUnknown(NV)
640 Возвращает Expr
```

<a id="sym-1917302"></a>

## llvm::SCEVParameterRewriter::visitCouldNotCompute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 643 · function

```
const SCEV * llvm::SCEVParameterRewriter::visitCouldNotCompute(const SCEVCouldNotCompute * Expr)
```

AST · строки 643–645

```
644 Возвращает Expr
```

<a id="sym-1917303"></a>

## llvm::SCEVApplyRewriter::rewrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 660 · function

```
const SCEV * llvm::SCEVApplyRewriter::rewrite(const SCEV * Scev,LoopToScevMapT & Map,ScalarEvolution & SE)
```

AST · строки 660–664

```
662 Объявляет — SCEVApplyRewriter Rewriter(SE, Map);
663 Возвращает Rewriter.visit(Scev)
```

<a id="sym-1917304"></a>

## llvm::SCEVApplyRewriter::SCEVApplyRewriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 666 · function

```
llvm::SCEVApplyRewriter::SCEVApplyRewriter(ScalarEvolution & S,LoopToScevMapT & M)
```

AST · строки 666–667

```
667 Инициализирует — : SE(S), Map(M)
667 Пустое тело функции.
```

<a id="sym-1917305"></a>

## llvm::SCEVApplyRewriter::visitConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 669 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitConstant(const SCEVConstant * Constant)
```

AST · строки 669–671

```
670 Возвращает Constant
```

<a id="sym-1917306"></a>

## llvm::SCEVApplyRewriter::visitTruncateExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 673 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitTruncateExpr(const SCEVTruncateExpr * Expr)
```

AST · строки 673–676

```
674 Объявляет — const SCEV *Operand = visit(Expr->getOperand());
675 Возвращает SE.getTruncateExpr(Operand, Expr->getType())
```

<a id="sym-1917307"></a>

## llvm::SCEVApplyRewriter::visitZeroExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 678 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitZeroExtendExpr(const SCEVZeroExtendExpr * Expr)
```

AST · строки 678–681

```
679 Объявляет — const SCEV *Operand = visit(Expr->getOperand());
680 Возвращает SE.getZeroExtendExpr(Operand, Expr->getType())
```

<a id="sym-1917308"></a>

## llvm::SCEVApplyRewriter::visitSignExtendExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 683 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitSignExtendExpr(const SCEVSignExtendExpr * Expr)
```

AST · строки 683–686

```
684 Объявляет — const SCEV *Operand = visit(Expr->getOperand());
685 Возвращает SE.getSignExtendExpr(Operand, Expr->getType())
```

<a id="sym-1917309"></a>

## llvm::SCEVApplyRewriter::visitAddExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 688 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitAddExpr(const SCEVAddExpr * Expr)
```

AST · строки 688–693

```
689 Объявляет — SmallVector<const SCEV *, 2> Operands;
690 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
691   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
692 Возвращает SE.getAddExpr(Operands)
```

<a id="sym-1917310"></a>

## llvm::SCEVApplyRewriter::visitMulExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 695 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitMulExpr(const SCEVMulExpr * Expr)
```

AST · строки 695–700

```
696 Объявляет — SmallVector<const SCEV *, 2> Operands;
697 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
698   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
699 Возвращает SE.getMulExpr(Operands)
```

<a id="sym-1917311"></a>

## llvm::SCEVApplyRewriter::visitUDivExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 702 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitUDivExpr(const SCEVUDivExpr * Expr)
```

AST · строки 702–704

```
703 Возвращает SE.getUDivExpr(visit(Expr->getLHS()), visit(Expr->getRHS()))
```

<a id="sym-1917312"></a>

## llvm::SCEVApplyRewriter::visitAddRecExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 706 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitAddRecExpr(const SCEVAddRecExpr * Expr)
```

AST · строки 706–719

```
707 Объявляет — SmallVector<const SCEV *, 2> Operands;
708 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
709   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
711 Объявляет — const Loop *L = Expr->getLoop();
712 Объявляет — const SCEV *Res = SE.getAddRecExpr(Operands, L, Expr->getNoWrapFlags());
714 Если (0 == Map.count(L))
715   Возвращает Res
717 Объявляет — const SCEVAddRecExpr *Rec = (const SCEVAddRecExpr *) Res;
718 Возвращает Rec->evaluateAtIteration(Map[L], SE)
```

<a id="sym-1917313"></a>

## llvm::SCEVApplyRewriter::visitSMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 721 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitSMaxExpr(const SCEVSMaxExpr * Expr)
```

AST · строки 721–726

```
722 Объявляет — SmallVector<const SCEV *, 2> Operands;
723 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
724   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
725 Возвращает SE.getSMaxExpr(Operands)
```

<a id="sym-1917314"></a>

## llvm::SCEVApplyRewriter::visitUMaxExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 728 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitUMaxExpr(const SCEVUMaxExpr * Expr)
```

AST · строки 728–733

```
729 Объявляет — SmallVector<const SCEV *, 2> Operands;
730 Цикл — for (int i = 0, e = Expr->getNumOperands(); i < e; ++i)
731   Вызывает Operands.push_back(visit(Expr->getOperand(i)))
732 Возвращает SE.getUMaxExpr(Operands)
```

<a id="sym-1917315"></a>

## llvm::SCEVApplyRewriter::visitUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 735 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitUnknown(const SCEVUnknown * Expr)
```

AST · строки 735–737

```
736 Возвращает Expr
```

<a id="sym-1917316"></a>

## llvm::SCEVApplyRewriter::visitCouldNotCompute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 739 · function

```
const SCEV * llvm::SCEVApplyRewriter::visitCouldNotCompute(const SCEVCouldNotCompute * Expr)
```

AST · строки 739–741

```
740 Возвращает Expr
```

<a id="sym-1917317"></a>

## llvm::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionExpressions.h, строка 749 · function

```
const SCEV * llvm::apply(const SCEV * Scev,LoopToScevMapT & Map,ScalarEvolution & SE)
```

Возвращает результат SCEVApplyRewriter::rewrite с аргументами Scev, Map, SE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает SCEVApplyRewriter::rewrite(Scev, Map, SE)
```

<a id="sym-1917318"></a>

## llvm::TransformForPostIncUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ScalarEvolutionNormalization.h, строка 68 · prototype

```
const SCEV * llvm::TransformForPostIncUse(TransformKind Kind,const SCEV * S,Instruction * User,Value * OperandValToReplace,PostIncLoopSet & Loops,ScalarEvolution & SE,DominatorTree & DT)
```

Комментарий исходника

```
TransformForPostIncUse - Transform the given expression according to the
given transformation kind.
```

<a id="sym-1917319"></a>

## llvm::AbstractLatticeFunction::AbstractLatticeFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 50 · function

```
llvm::AbstractLatticeFunction::AbstractLatticeFunction(LatticeVal undefVal,LatticeVal overdefinedVal,LatticeVal untrackedVal)
```

AST · строки 50–55

```
52 Записывает в UndefVal значение undefVal
53 Записывает в OverdefinedVal значение overdefinedVal
54 Записывает в UntrackedVal значение untrackedVal
```

<a id="sym-1917320"></a>

## llvm::AbstractLatticeFunction::~AbstractLatticeFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 56 · prototype

```
llvm::AbstractLatticeFunction::~AbstractLatticeFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917321"></a>

## llvm::AbstractLatticeFunction::getUndefVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 58 · function

```
LatticeVal llvm::AbstractLatticeFunction::getUndefVal() const
```

AST · строки 58–58

```
58 Возвращает UndefVal
```

<a id="sym-1917322"></a>

## llvm::AbstractLatticeFunction::getOverdefinedVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 59 · function

```
LatticeVal llvm::AbstractLatticeFunction::getOverdefinedVal() const
```

AST · строки 59–59

```
59 Возвращает OverdefinedVal
```

<a id="sym-1917323"></a>

## llvm::AbstractLatticeFunction::getUntrackedVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 60 · function

```
LatticeVal llvm::AbstractLatticeFunction::getUntrackedVal() const
```

AST · строки 60–60

```
60 Возвращает UntrackedVal
```

<a id="sym-1917324"></a>

## llvm::AbstractLatticeFunction::IsUntrackedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 65 · function

```
bool llvm::AbstractLatticeFunction::IsUntrackedValue(Value * V)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–67

```
66 Возвращает false
```

<a id="sym-1917325"></a>

## llvm::AbstractLatticeFunction::ComputeConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 71 · function

```
LatticeVal llvm::AbstractLatticeFunction::ComputeConstant(Constant * C)
```

Возвращает результат getOverdefinedVal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает getOverdefinedVal()
```

<a id="sym-1917326"></a>

## llvm::AbstractLatticeFunction::IsSpecialCasedPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 77 · function

```
bool llvm::AbstractLatticeFunction::IsSpecialCasedPHI(PHINode * PN)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–79

```
78 Возвращает false
```

<a id="sym-1917327"></a>

## llvm::AbstractLatticeFunction::GetConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 84 · function

```
Constant * llvm::AbstractLatticeFunction::GetConstant(LatticeVal LV,Value * Val,SparseSolver & SS)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–86

```
85 Возвращает nullptr
```

<a id="sym-1917328"></a>

## llvm::AbstractLatticeFunction::ComputeArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 90 · function

```
LatticeVal llvm::AbstractLatticeFunction::ComputeArgument(Argument * I)
```

Возвращает результат getOverdefinedVal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает getOverdefinedVal()
```

<a id="sym-1917329"></a>

## llvm::AbstractLatticeFunction::MergeValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 97 · function

```
LatticeVal llvm::AbstractLatticeFunction::MergeValues(LatticeVal X,LatticeVal Y)
```

Возвращает результат getOverdefinedVal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает getOverdefinedVal()
```

<a id="sym-1917330"></a>

## llvm::AbstractLatticeFunction::ComputeInstructionState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 103 · function

```
LatticeVal llvm::AbstractLatticeFunction::ComputeInstructionState(Instruction & I,SparseSolver & SS)
```

Возвращает результат getOverdefinedVal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает getOverdefinedVal()
```

<a id="sym-1917331"></a>

## llvm::AbstractLatticeFunction::PrintValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 108 · prototype

```
void llvm::AbstractLatticeFunction::PrintValue(LatticeVal V,raw_ostream & OS)
```

Комментарий исходника

```
PrintValue - Render the specified lattice value to the specified stream.
```

<a id="sym-1917332"></a>

## llvm::SparseSolver::SparseSolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 134 · prototype

```
llvm::SparseSolver::SparseSolver(const SparseSolver &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1917333"></a>

## llvm::SparseSolver::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 135 · prototype

```
void llvm::SparseSolver::operator =(const SparseSolver &)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1917334"></a>

## llvm::SparseSolver::SparseSolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 137 · function

```
llvm::SparseSolver::SparseSolver(AbstractLatticeFunction * Lattice)
```

AST · строки 137–138

```
138 Инициализирует — : LatticeFunc(Lattice)
138 Пустое тело функции.
```

<a id="sym-1917335"></a>

## llvm::SparseSolver::~SparseSolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 139 · function

```
llvm::SparseSolver::~SparseSolver()
```

AST · строки 139–141

```
140 Операция — delete LatticeFunc
```

<a id="sym-1917336"></a>

## llvm::SparseSolver::Solve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 145 · prototype

```
void llvm::SparseSolver::Solve(Function & F)
```

Комментарий исходника

```
Solve - Solve for constants and executable blocks.
```

<a id="sym-1917337"></a>

## llvm::SparseSolver::Print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 147 · prototype

```
void llvm::SparseSolver::Print(Function & F,raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917338"></a>

## llvm::SparseSolver::getLatticeState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 152 · function

```
LatticeVal llvm::SparseSolver::getLatticeState(Value * V) const
```

AST · строки 152–155

```
153 Объявляет — DenseMap<Value*, LatticeVal>::const_iterator I = ValueState.find(V);
154 Возвращает I != ValueState.end() ? I->second : LatticeFunc->getUntrackedVal()
```

<a id="sym-1917339"></a>

## llvm::SparseSolver::getOrInitValueState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 163 · prototype

```
LatticeVal llvm::SparseSolver::getOrInitValueState(Value * V)
```

Комментарий исходника

```
getOrInitValueState - Return the LatticeVal object that corresponds to the
value, initializing the value's state if it hasn't been entered into the
map yet.   This function is necessary because not all values should start
out in the underdefined state... Arguments should be overdefined, and
constants should be marked as constants.
```

<a id="sym-1917340"></a>

## llvm::SparseSolver::isEdgeFeasible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 170 · prototype

```
bool llvm::SparseSolver::isEdgeFeasible(BasicBlock * From,BasicBlock * To,bool AggressiveUndef=false)
```

Комментарий исходника

```
isEdgeFeasible - Return true if the control flow edge from the 'From'
basic block to the 'To' basic block is currently feasible.  If
AggressiveUndef is true, then this treats values with unknown lattice
values as undefined.  This is generally only useful when solving the
lattice, not when querying it.
```

<a id="sym-1917341"></a>

## llvm::SparseSolver::isBlockExecutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 176 · function

```
bool llvm::SparseSolver::isBlockExecutable(BasicBlock * BB) const
```

Возвращает результат BBExecutable.count с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–178

```
177 Возвращает BBExecutable.count(BB)
```

<a id="sym-1917342"></a>

## llvm::SparseSolver::UpdateState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 183 · prototype

```
void llvm::SparseSolver::UpdateState(Instruction & Inst,LatticeVal V)
```

Комментарий исходника

```
UpdateState - When the state for some instruction is potentially updated,
this function notices and adds I to the worklist if needed.
```

<a id="sym-1917343"></a>

## llvm::SparseSolver::MarkBlockExecutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 187 · prototype

```
void llvm::SparseSolver::MarkBlockExecutable(BasicBlock * BB)
```

Комментарий исходника

```
MarkBlockExecutable - This method can be used by clients to mark all of
the blocks that are known to be intrinsically live in the processed unit.
```

<a id="sym-1917344"></a>

## llvm::SparseSolver::markEdgeExecutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 191 · prototype

```
void llvm::SparseSolver::markEdgeExecutable(BasicBlock * Source,BasicBlock * Dest)
```

Комментарий исходника

```
markEdgeExecutable - Mark a basic block as executable, adding it to the BB
work list if it is not already executable.
```

<a id="sym-1917345"></a>

## llvm::SparseSolver::getFeasibleSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 195 · prototype

```
void llvm::SparseSolver::getFeasibleSuccessors(TerminatorInst & TI,SmallVectorImpl<bool> & Succs,bool AggressiveUndef)
```

Комментарий исходника

```
getFeasibleSuccessors - Return a vector of booleans to indicate which
successors are reachable from a given terminator instruction.
```

<a id="sym-1917346"></a>

## llvm::SparseSolver::visitInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 198 · prototype

```
void llvm::SparseSolver::visitInst(Instruction & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917347"></a>

## llvm::SparseSolver::visitPHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 199 · prototype

```
void llvm::SparseSolver::visitPHINode(PHINode & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917348"></a>

## llvm::SparseSolver::visitTerminatorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/SparsePropagation.h, строка 200 · prototype

```
void llvm::SparseSolver::visitTerminatorInst(TerminatorInst & TI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917349"></a>

## llvm::TargetFolder::Fold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 36 · function

```
Constant * llvm::TargetFolder::Fold(Constant * C) const
```

AST · строки 36–41

```
37 Если (ConstantExpr *CE = dyn_cast<ConstantExpr>(C))
38   Если (Constant *CF = ConstantFoldConstantExpression(CE, DL))
39     Возвращает CF
40 Возвращает C
```

<a id="sym-1917350"></a>

## llvm::TargetFolder::TargetFolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 44 · function

```
llvm::TargetFolder::TargetFolder(const DataLayout & DL)
```

AST · строки 44–44

```
44 Инициализирует — : DL(DL)
44 Пустое тело функции.
```

<a id="sym-1917351"></a>

## llvm::TargetFolder::CreateAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 50 · function

```
Constant * llvm::TargetFolder::CreateAdd(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 50–53

```
52 Возвращает Fold(ConstantExpr::getAdd(LHS, RHS, HasNUW, HasNSW))
```

<a id="sym-1917352"></a>

## llvm::TargetFolder::CreateFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 54 · function

```
Constant * llvm::TargetFolder::CreateFAdd(Constant * LHS,Constant * RHS) const
```

AST · строки 54–56

```
55 Возвращает Fold(ConstantExpr::getFAdd(LHS, RHS))
```

<a id="sym-1917353"></a>

## llvm::TargetFolder::CreateSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 57 · function

```
Constant * llvm::TargetFolder::CreateSub(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 57–60

```
59 Возвращает Fold(ConstantExpr::getSub(LHS, RHS, HasNUW, HasNSW))
```

<a id="sym-1917354"></a>

## llvm::TargetFolder::CreateFSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 61 · function

```
Constant * llvm::TargetFolder::CreateFSub(Constant * LHS,Constant * RHS) const
```

AST · строки 61–63

```
62 Возвращает Fold(ConstantExpr::getFSub(LHS, RHS))
```

<a id="sym-1917355"></a>

## llvm::TargetFolder::CreateMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 64 · function

```
Constant * llvm::TargetFolder::CreateMul(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 64–67

```
66 Возвращает Fold(ConstantExpr::getMul(LHS, RHS, HasNUW, HasNSW))
```

<a id="sym-1917356"></a>

## llvm::TargetFolder::CreateFMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 68 · function

```
Constant * llvm::TargetFolder::CreateFMul(Constant * LHS,Constant * RHS) const
```

AST · строки 68–70

```
69 Возвращает Fold(ConstantExpr::getFMul(LHS, RHS))
```

<a id="sym-1917357"></a>

## llvm::TargetFolder::CreateUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 71 · function

```
Constant * llvm::TargetFolder::CreateUDiv(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 71–73

```
72 Возвращает Fold(ConstantExpr::getUDiv(LHS, RHS, isExact))
```

<a id="sym-1917358"></a>

## llvm::TargetFolder::CreateSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 74 · function

```
Constant * llvm::TargetFolder::CreateSDiv(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 74–76

```
75 Возвращает Fold(ConstantExpr::getSDiv(LHS, RHS, isExact))
```

<a id="sym-1917359"></a>

## llvm::TargetFolder::CreateFDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 77 · function

```
Constant * llvm::TargetFolder::CreateFDiv(Constant * LHS,Constant * RHS) const
```

AST · строки 77–79

```
78 Возвращает Fold(ConstantExpr::getFDiv(LHS, RHS))
```

<a id="sym-1917360"></a>

## llvm::TargetFolder::CreateURem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 80 · function

```
Constant * llvm::TargetFolder::CreateURem(Constant * LHS,Constant * RHS) const
```

AST · строки 80–82

```
81 Возвращает Fold(ConstantExpr::getURem(LHS, RHS))
```

<a id="sym-1917361"></a>

## llvm::TargetFolder::CreateSRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 83 · function

```
Constant * llvm::TargetFolder::CreateSRem(Constant * LHS,Constant * RHS) const
```

AST · строки 83–85

```
84 Возвращает Fold(ConstantExpr::getSRem(LHS, RHS))
```

<a id="sym-1917362"></a>

## llvm::TargetFolder::CreateFRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 86 · function

```
Constant * llvm::TargetFolder::CreateFRem(Constant * LHS,Constant * RHS) const
```

AST · строки 86–88

```
87 Возвращает Fold(ConstantExpr::getFRem(LHS, RHS))
```

<a id="sym-1917363"></a>

## llvm::TargetFolder::CreateShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 89 · function

```
Constant * llvm::TargetFolder::CreateShl(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 89–92

```
91 Возвращает Fold(ConstantExpr::getShl(LHS, RHS, HasNUW, HasNSW))
```

<a id="sym-1917364"></a>

## llvm::TargetFolder::CreateLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 93 · function

```
Constant * llvm::TargetFolder::CreateLShr(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 93–95

```
94 Возвращает Fold(ConstantExpr::getLShr(LHS, RHS, isExact))
```

<a id="sym-1917365"></a>

## llvm::TargetFolder::CreateAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 96 · function

```
Constant * llvm::TargetFolder::CreateAShr(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 96–98

```
97 Возвращает Fold(ConstantExpr::getAShr(LHS, RHS, isExact))
```

<a id="sym-1917366"></a>

## llvm::TargetFolder::CreateAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 99 · function

```
Constant * llvm::TargetFolder::CreateAnd(Constant * LHS,Constant * RHS) const
```

AST · строки 99–101

```
100 Возвращает Fold(ConstantExpr::getAnd(LHS, RHS))
```

<a id="sym-1917367"></a>

## llvm::TargetFolder::CreateOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 102 · function

```
Constant * llvm::TargetFolder::CreateOr(Constant * LHS,Constant * RHS) const
```

AST · строки 102–104

```
103 Возвращает Fold(ConstantExpr::getOr(LHS, RHS))
```

<a id="sym-1917368"></a>

## llvm::TargetFolder::CreateXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 105 · function

```
Constant * llvm::TargetFolder::CreateXor(Constant * LHS,Constant * RHS) const
```

AST · строки 105–107

```
106 Возвращает Fold(ConstantExpr::getXor(LHS, RHS))
```

<a id="sym-1917369"></a>

## llvm::TargetFolder::CreateBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 109 · function

```
Constant * llvm::TargetFolder::CreateBinOp(Instruction::BinaryOps Opc,Constant * LHS,Constant * RHS) const
```

AST · строки 109–112

```
111 Возвращает Fold(ConstantExpr::get(Opc, LHS, RHS))
```

<a id="sym-1917370"></a>

## llvm::TargetFolder::CreateNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 118 · function

```
Constant * llvm::TargetFolder::CreateNeg(Constant * C,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 118–121

```
120 Возвращает Fold(ConstantExpr::getNeg(C, HasNUW, HasNSW))
```

<a id="sym-1917371"></a>

## llvm::TargetFolder::CreateFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 122 · function

```
Constant * llvm::TargetFolder::CreateFNeg(Constant * C) const
```

AST · строки 122–124

```
123 Возвращает Fold(ConstantExpr::getFNeg(C))
```

<a id="sym-1917372"></a>

## llvm::TargetFolder::CreateNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 125 · function

```
Constant * llvm::TargetFolder::CreateNot(Constant * C) const
```

AST · строки 125–127

```
126 Возвращает Fold(ConstantExpr::getNot(C))
```

<a id="sym-1917373"></a>

## llvm::TargetFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 133 · function

```
Constant * llvm::TargetFolder::CreateGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList) const
```

AST · строки 133–136

```
135 Возвращает Fold(ConstantExpr::getGetElementPtr(Ty, C, IdxList))
```

<a id="sym-1917374"></a>

## llvm::TargetFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 137 · function

```
Constant * llvm::TargetFolder::CreateGetElementPtr(Type * Ty,Constant * C,Constant * Idx) const
```

AST · строки 137–142

```
141 Возвращает Fold(ConstantExpr::getGetElementPtr(Ty, C, Idx))
```

<a id="sym-1917375"></a>

## llvm::TargetFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 143 · function

```
Constant * llvm::TargetFolder::CreateGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList) const
```

AST · строки 143–146

```
145 Возвращает Fold(ConstantExpr::getGetElementPtr(Ty, C, IdxList))
```

<a id="sym-1917376"></a>

## llvm::TargetFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 148 · function

```
Constant * llvm::TargetFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList) const
```

AST · строки 148–151

```
150 Возвращает Fold(ConstantExpr::getInBoundsGetElementPtr(Ty, C, IdxList))
```

<a id="sym-1917377"></a>

## llvm::TargetFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 152 · function

```
Constant * llvm::TargetFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,Constant * Idx) const
```

AST · строки 152–158

```
157 Возвращает Fold(ConstantExpr::getInBoundsGetElementPtr(Ty, C, Idx))
```

<a id="sym-1917378"></a>

## llvm::TargetFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 159 · function

```
Constant * llvm::TargetFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList) const
```

AST · строки 159–162

```
161 Возвращает Fold(ConstantExpr::getInBoundsGetElementPtr(Ty, C, IdxList))
```

<a id="sym-1917379"></a>

## llvm::TargetFolder::CreateCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 168 · function

```
Constant * llvm::TargetFolder::CreateCast(Instruction::CastOps Op,Constant * C,Type * DestTy) const
```

AST · строки 168–173

```
170 Если (C->getType() == DestTy)
171   Возвращает C
172 Возвращает Fold(ConstantExpr::getCast(Op, C, DestTy))
```

<a id="sym-1917380"></a>

## llvm::TargetFolder::CreateIntCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 174 · function

```
Constant * llvm::TargetFolder::CreateIntCast(Constant * C,Type * DestTy,bool isSigned) const
```

AST · строки 174–179

```
176 Если (C->getType() == DestTy)
177   Возвращает C
178 Возвращает Fold(ConstantExpr::getIntegerCast(C, DestTy, isSigned))
```

<a id="sym-1917381"></a>

## llvm::TargetFolder::CreatePointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 180 · function

```
Constant * llvm::TargetFolder::CreatePointerCast(Constant * C,Type * DestTy) const
```

AST · строки 180–184

```
181 Если (C->getType() == DestTy)
182   Возвращает C
183 Возвращает Fold(ConstantExpr::getPointerCast(C, DestTy))
```

<a id="sym-1917382"></a>

## llvm::TargetFolder::CreateFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 185 · function

```
Constant * llvm::TargetFolder::CreateFPCast(Constant * C,Type * DestTy) const
```

AST · строки 185–189

```
186 Если (C->getType() == DestTy)
187   Возвращает C
188 Возвращает Fold(ConstantExpr::getFPCast(C, DestTy))
```

<a id="sym-1917383"></a>

## llvm::TargetFolder::CreateBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 190 · function

```
Constant * llvm::TargetFolder::CreateBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::BitCast, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–192

```
191 Возвращает CreateCast(Instruction::BitCast, C, DestTy)
```

<a id="sym-1917384"></a>

## llvm::TargetFolder::CreateIntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 193 · function

```
Constant * llvm::TargetFolder::CreateIntToPtr(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::IntToPtr, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает CreateCast(Instruction::IntToPtr, C, DestTy)
```

<a id="sym-1917385"></a>

## llvm::TargetFolder::CreatePtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 196 · function

```
Constant * llvm::TargetFolder::CreatePtrToInt(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::PtrToInt, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–198

```
197 Возвращает CreateCast(Instruction::PtrToInt, C, DestTy)
```

<a id="sym-1917386"></a>

## llvm::TargetFolder::CreateZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 199 · function

```
Constant * llvm::TargetFolder::CreateZExtOrBitCast(Constant * C,Type * DestTy) const
```

AST · строки 199–203

```
200 Если (C->getType() == DestTy)
201   Возвращает C
202 Возвращает Fold(ConstantExpr::getZExtOrBitCast(C, DestTy))
```

<a id="sym-1917387"></a>

## llvm::TargetFolder::CreateSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 204 · function

```
Constant * llvm::TargetFolder::CreateSExtOrBitCast(Constant * C,Type * DestTy) const
```

AST · строки 204–208

```
205 Если (C->getType() == DestTy)
206   Возвращает C
207 Возвращает Fold(ConstantExpr::getSExtOrBitCast(C, DestTy))
```

<a id="sym-1917388"></a>

## llvm::TargetFolder::CreateTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 209 · function

```
Constant * llvm::TargetFolder::CreateTruncOrBitCast(Constant * C,Type * DestTy) const
```

AST · строки 209–213

```
210 Если (C->getType() == DestTy)
211   Возвращает C
212 Возвращает Fold(ConstantExpr::getTruncOrBitCast(C, DestTy))
```

<a id="sym-1917389"></a>

## llvm::TargetFolder::CreatePointerBitCastOrAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 215 · function

```
Constant * llvm::TargetFolder::CreatePointerBitCastOrAddrSpaceCast(Constant * C,Type * DestTy) const
```

AST · строки 215–220

```
217 Если (C->getType() == DestTy)
218   Возвращает C
219 Возвращает Fold(ConstantExpr::getPointerBitCastOrAddrSpaceCast(C, DestTy))
```

<a id="sym-1917390"></a>

## llvm::TargetFolder::CreateICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 226 · function

```
Constant * llvm::TargetFolder::CreateICmp(CmpInst::Predicate P,Constant * LHS,Constant * RHS) const
```

AST · строки 226–229

```
228 Возвращает Fold(ConstantExpr::getCompare(P, LHS, RHS))
```

<a id="sym-1917391"></a>

## llvm::TargetFolder::CreateFCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 230 · function

```
Constant * llvm::TargetFolder::CreateFCmp(CmpInst::Predicate P,Constant * LHS,Constant * RHS) const
```

AST · строки 230–233

```
232 Возвращает Fold(ConstantExpr::getCompare(P, LHS, RHS))
```

<a id="sym-1917392"></a>

## llvm::TargetFolder::CreateSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 239 · function

```
Constant * llvm::TargetFolder::CreateSelect(Constant * C,Constant * True,Constant * False) const
```

AST · строки 239–241

```
240 Возвращает Fold(ConstantExpr::getSelect(C, True, False))
```

<a id="sym-1917393"></a>

## llvm::TargetFolder::CreateExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 243 · function

```
Constant * llvm::TargetFolder::CreateExtractElement(Constant * Vec,Constant * Idx) const
```

AST · строки 243–245

```
244 Возвращает Fold(ConstantExpr::getExtractElement(Vec, Idx))
```

<a id="sym-1917394"></a>

## llvm::TargetFolder::CreateInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 247 · function

```
Constant * llvm::TargetFolder::CreateInsertElement(Constant * Vec,Constant * NewElt,Constant * Idx) const
```

AST · строки 247–250

```
249 Возвращает Fold(ConstantExpr::getInsertElement(Vec, NewElt, Idx))
```

<a id="sym-1917395"></a>

## llvm::TargetFolder::CreateShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 252 · function

```
Constant * llvm::TargetFolder::CreateShuffleVector(Constant * V1,Constant * V2,Constant * Mask) const
```

AST · строки 252–255

```
254 Возвращает Fold(ConstantExpr::getShuffleVector(V1, V2, Mask))
```

<a id="sym-1917396"></a>

## llvm::TargetFolder::CreateExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 257 · function

```
Constant * llvm::TargetFolder::CreateExtractValue(Constant * Agg,ArrayRef<unsigned> IdxList) const
```

AST · строки 257–260

```
259 Возвращает Fold(ConstantExpr::getExtractValue(Agg, IdxList))
```

<a id="sym-1917397"></a>

## llvm::TargetFolder::CreateInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetFolder.h, строка 262 · function

```
Constant * llvm::TargetFolder::CreateInsertValue(Constant * Agg,Constant * Val,ArrayRef<unsigned> IdxList) const
```

AST · строки 262–265

```
264 Возвращает Fold(ConstantExpr::getInsertValue(Agg, Val, IdxList))
```

<a id="sym-1917398"></a>

## llvm::TargetLibraryInfoImpl::setState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 59 · function

```
void llvm::TargetLibraryInfoImpl::setState(LibFunc::Func F,AvailabilityState State)
```

AST · строки 59–62

```
60 Обновляет AvailableArray[F/4] операцией &= с ~(3 << 2*(F&3))
61 Обновляет AvailableArray[F/4] операцией |= с State << 2*(F&3)
```

<a id="sym-1917399"></a>

## llvm::TargetLibraryInfoImpl::getState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 63 · function

```
AvailabilityState llvm::TargetLibraryInfoImpl::getState(LibFunc::Func F) const
```

AST · строки 63–65

```
64 Возвращает static_cast<AvailabilityState>((AvailableArray[F/4] >> 2*(F&3)) & 3)
```

<a id="sym-1917400"></a>

## llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 86 · prototype

```
llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917401"></a>

## llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 87 · prototype

```
llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl(const Triple & T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917402"></a>

## llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 90 · prototype

```
llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl(const TargetLibraryInfoImpl & TLI)
```

Комментарий исходника

```
Provide value semantics.
```

<a id="sym-1917403"></a>

## llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 91 · prototype

```
llvm::TargetLibraryInfoImpl::TargetLibraryInfoImpl(TargetLibraryInfoImpl && TLI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917404"></a>

## llvm::TargetLibraryInfoImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 92 · prototype

```
TargetLibraryInfoImpl & llvm::TargetLibraryInfoImpl::operator =(const TargetLibraryInfoImpl & TLI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917405"></a>

## llvm::TargetLibraryInfoImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 93 · prototype

```
TargetLibraryInfoImpl & llvm::TargetLibraryInfoImpl::operator =(TargetLibraryInfoImpl && TLI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917406"></a>

## llvm::TargetLibraryInfoImpl::getLibFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 99 · prototype

```
bool llvm::TargetLibraryInfoImpl::getLibFunc(StringRef funcName,LibFunc::Func & F) const
```

Комментарий исходника

```
\brief Searches for a particular function name.

If it is one of the known library functions, return true and set F to the
corresponding value.
```

<a id="sym-1917407"></a>

## llvm::TargetLibraryInfoImpl::setUnavailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 102 · function

```
void llvm::TargetLibraryInfoImpl::setUnavailable(LibFunc::Func F)
```

Передаёт управление setState с аргументами F, Unavailable. Сам вызов записан как отдельная инструкция.

AST · строки 102–104

```
103 Вызывает setState(F, Unavailable)
```

<a id="sym-1917408"></a>

## llvm::TargetLibraryInfoImpl::setAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 107 · function

```
void llvm::TargetLibraryInfoImpl::setAvailable(LibFunc::Func F)
```

Передаёт управление setState с аргументами F, StandardName. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает setState(F, StandardName)
```

<a id="sym-1917409"></a>

## llvm::TargetLibraryInfoImpl::setAvailableWithName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 113 · function

```
void llvm::TargetLibraryInfoImpl::setAvailableWithName(LibFunc::Func F,StringRef Name)
```

AST · строки 113–121

```
114 Если (StandardNames[F] != Name)
115   Вызывает setState(F, CustomName)
116   Записывает в CustomNames[F] значение Name
117   Вызывает assert(CustomNames.find(F) != CustomNames.end())
118 Иначе
119   Вызывает setState(F, StandardName)
```

<a id="sym-1917410"></a>

## llvm::TargetLibraryInfoImpl::disableAllFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 126 · prototype

```
void llvm::TargetLibraryInfoImpl::disableAllFunctions()
```

Комментарий исходника

```
\brief Disables all builtins.

This can be used for options like -fno-builtin.
```

<a id="sym-1917411"></a>

## llvm::TargetLibraryInfoImpl::addVectorizableFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 130 · prototype

```
void llvm::TargetLibraryInfoImpl::addVectorizableFunctions(ArrayRef<VecDesc> Fns)
```

Комментарий исходника

```
addVectorizableFunctions - Add a set of scalar -> vector mappings,
queryable via getVectorizedFunction and getScalarizedFunction.
```

<a id="sym-1917412"></a>

## llvm::TargetLibraryInfoImpl::addVectorizableFunctionsFromVecLib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 134 · prototype

```
void llvm::TargetLibraryInfoImpl::addVectorizableFunctionsFromVecLib(enum VectorLibrary VecLib)
```

Комментарий исходника

```
Calls addVectorizableFunctions with a known preset of functions for the
given vector library.
```

<a id="sym-1917413"></a>

## llvm::TargetLibraryInfoImpl::isFunctionVectorizable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 138 · function

```
bool llvm::TargetLibraryInfoImpl::isFunctionVectorizable(StringRef F,unsigned VF) const
```

AST · строки 138–140

```
139 Возвращает !getVectorizedFunction(F, VF).empty()
```

<a id="sym-1917414"></a>

## llvm::TargetLibraryInfoImpl::isFunctionVectorizable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 144 · prototype

```
bool llvm::TargetLibraryInfoImpl::isFunctionVectorizable(StringRef F) const
```

Комментарий исходника

```
isFunctionVectorizable - Return true if the function F has a
vector equivalent with any vectorization factor.
```

<a id="sym-1917415"></a>

## llvm::TargetLibraryInfoImpl::getVectorizedFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 149 · prototype

```
StringRef llvm::TargetLibraryInfoImpl::getVectorizedFunction(StringRef F,unsigned VF) const
```

Комментарий исходника

```
getVectorizedFunction - Return the name of the equivalent of
F, vectorized with factor VF. If no such mapping exists,
return the empty string.
```

<a id="sym-1917416"></a>

## llvm::TargetLibraryInfoImpl::isFunctionScalarizable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 153 · function

```
bool llvm::TargetLibraryInfoImpl::isFunctionScalarizable(StringRef F,unsigned & VF) const
```

AST · строки 153–155

```
154 Возвращает !getScalarizedFunction(F, VF).empty()
```

<a id="sym-1917417"></a>

## llvm::TargetLibraryInfoImpl::getScalarizedFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 161 · prototype

```
StringRef llvm::TargetLibraryInfoImpl::getScalarizedFunction(StringRef F,unsigned & VF) const
```

Комментарий исходника

```
getScalarizedFunction - Return the name of the equivalent of
F, scalarized. If no such mapping exists, return the empty string.

Set VF to the vectorization factor.
```

<a id="sym-1917418"></a>

## llvm::TargetLibraryInfo::TargetLibraryInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 176 · function

```
llvm::TargetLibraryInfo::TargetLibraryInfo(const TargetLibraryInfoImpl & Impl)
```

AST · строки 176–176

```
176 Инициализирует — : Impl(&Impl)
176 Пустое тело функции.
```

<a id="sym-1917419"></a>

## llvm::TargetLibraryInfo::TargetLibraryInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 179 · function

```
llvm::TargetLibraryInfo::TargetLibraryInfo(const TargetLibraryInfo & TLI)
```

AST · строки 179–179

```
179 Инициализирует — : Impl(TLI.Impl)
179 Пустое тело функции.
```

<a id="sym-1917420"></a>

## llvm::TargetLibraryInfo::TargetLibraryInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 180 · function

```
llvm::TargetLibraryInfo::TargetLibraryInfo(TargetLibraryInfo && TLI)
```

AST · строки 180–180

```
180 Инициализирует — : Impl(TLI.Impl)
180 Пустое тело функции.
```

<a id="sym-1917421"></a>

## llvm::TargetLibraryInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 181 · function

```
TargetLibraryInfo & llvm::TargetLibraryInfo::operator =(const TargetLibraryInfo & TLI)
```

Границы Ctags · строки 181–184

```
182 Записывает в Impl значение TLI.Impl
183 Возвращает *this
```

<a id="sym-1917422"></a>

## llvm::TargetLibraryInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 185 · function

```
TargetLibraryInfo & llvm::TargetLibraryInfo::operator =(TargetLibraryInfo && TLI)
```

Границы Ctags · строки 185–188

```
186 Записывает в Impl значение TLI.Impl
187 Возвращает *this
```

<a id="sym-1917423"></a>

## llvm::TargetLibraryInfo::getLibFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 194 · function

```
bool llvm::TargetLibraryInfo::getLibFunc(StringRef funcName,LibFunc::Func & F) const
```

Возвращает результат Impl->getLibFunc с аргументами funcName, F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает Impl->getLibFunc(funcName, F)
```

<a id="sym-1917424"></a>

## llvm::TargetLibraryInfo::has

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 199 · function

```
bool llvm::TargetLibraryInfo::has(LibFunc::Func F) const
```

AST · строки 199–201

```
200 Возвращает Impl->getState(F) != TargetLibraryInfoImpl::Unavailable
```

<a id="sym-1917425"></a>

## llvm::TargetLibraryInfo::isFunctionVectorizable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 202 · function

```
bool llvm::TargetLibraryInfo::isFunctionVectorizable(StringRef F,unsigned VF) const
```

Возвращает результат Impl->isFunctionVectorizable с аргументами F, VF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает Impl->isFunctionVectorizable(F, VF)
```

<a id="sym-1917426"></a>

## llvm::TargetLibraryInfo::isFunctionVectorizable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 205 · function

```
bool llvm::TargetLibraryInfo::isFunctionVectorizable(StringRef F) const
```

Возвращает результат Impl->isFunctionVectorizable с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает Impl->isFunctionVectorizable(F)
```

<a id="sym-1917427"></a>

## llvm::TargetLibraryInfo::getVectorizedFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 208 · function

```
StringRef llvm::TargetLibraryInfo::getVectorizedFunction(StringRef F,unsigned VF) const
```

Возвращает результат Impl->getVectorizedFunction с аргументами F, VF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает Impl->getVectorizedFunction(F, VF)
```

<a id="sym-1917428"></a>

## llvm::TargetLibraryInfo::hasOptimizedCodeGen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 214 · function

```
bool llvm::TargetLibraryInfo::hasOptimizedCodeGen(LibFunc::Func F) const
```

AST · строки 214–242

```
215 Если (Impl->getState(F) == TargetLibraryInfoImpl::Unavailable)
216   Возвращает false
217 Выбор ветви — switch (F)
218   Ветка default
218     Выходит из ближайшего цикла или switch — break;
219   Ветка LibFunc::copysign
219   Ветка LibFunc::copysignf
219   Ветка LibFunc::copysignl
220   Ветка LibFunc::fabs
220   Ветка LibFunc::fabsf
220   Ветка LibFunc::fabsl
221   Ветка LibFunc::sin
221   Ветка LibFunc::sinf
221   Ветка LibFunc::sinl
222   Ветка LibFunc::cos
222   Ветка LibFunc::cosf
222   Ветка LibFunc::cosl
223   Ветка LibFunc::sqrt
223   Ветка LibFunc::sqrtf
223   Ветка LibFunc::sqrtl
224   Ветка LibFunc::sqrt_finite
224   Ветка LibFunc::sqrtf_finite
225   Ветка LibFunc::sqrtl_finite
226   Ветка LibFunc::fmax
226   Ветка LibFunc::fmaxf
226   Ветка LibFunc::fmaxl
227   Ветка LibFunc::fmin
227   Ветка LibFunc::fminf
227   Ветка LibFunc::fminl
228   Ветка LibFunc::floor
228   Ветка LibFunc::floorf
228   Ветка LibFunc::floorl
229   Ветка LibFunc::nearbyint
229   Ветка LibFunc::nearbyintf
229   Ветка LibFunc::nearbyintl
230   Ветка LibFunc::ceil
230   Ветка LibFunc::ceilf
230   Ветка LibFunc::ceill
231   Ветка LibFunc::rint
231   Ветка LibFunc::rintf
231   Ветка LibFunc::rintl
232   Ветка LibFunc::round
232   Ветка LibFunc::roundf
232   Ветка LibFunc::roundl
233   Ветка LibFunc::trunc
233   Ветка LibFunc::truncf
233   Ветка LibFunc::truncl
234   Ветка LibFunc::log2
234   Ветка LibFunc::log2f
234   Ветка LibFunc::log2l
235   Ветка LibFunc::exp2
235   Ветка LibFunc::exp2f
235   Ветка LibFunc::exp2l
236   Ветка LibFunc::memcmp
236   Ветка LibFunc::strcmp
236   Ветка LibFunc::strcpy
237   Ветка LibFunc::stpcpy
237   Ветка LibFunc::strlen
237   Ветка LibFunc::strnlen
238   Ветка LibFunc::memchr
239     Возвращает true
241 Возвращает false
```

<a id="sym-1917429"></a>

## llvm::TargetLibraryInfo::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 244 · function

```
StringRef llvm::TargetLibraryInfo::getName(LibFunc::Func F) const
```

AST · строки 244–252

```
245 Объявляет — auto State = Impl->getState(F);
246 Если (State == TargetLibraryInfoImpl::Unavailable)
247   Возвращает StringRef()
248 Если (State == TargetLibraryInfoImpl::StandardName)
249   Возвращает Impl->StandardNames[F]
250 Вызывает assert(State == TargetLibraryInfoImpl::CustomName)
251 Возвращает Impl->CustomNames.find(F)->second
```

<a id="sym-1917430"></a>

## llvm::TargetLibraryInfo::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 258 · function

```
bool llvm::TargetLibraryInfo::invalidate(Module &,const PreservedAnalyses &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–258

```
258 Возвращает false
```

<a id="sym-1917431"></a>

## llvm::TargetLibraryAnalysis::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 270 · function

```
void * llvm::TargetLibraryAnalysis::ID()
```

AST · строки 270–270

```
270 Возвращает (void *)&PassID
```

<a id="sym-1917432"></a>

## llvm::TargetLibraryAnalysis::TargetLibraryAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 276 · function

```
llvm::TargetLibraryAnalysis::TargetLibraryAnalysis()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1917433"></a>

## llvm::TargetLibraryAnalysis::TargetLibraryAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 282 · function

```
llvm::TargetLibraryAnalysis::TargetLibraryAnalysis(TargetLibraryInfoImpl PresetInfoImpl)
```

AST · строки 282–283

```
283 Инициализирует — : PresetInfoImpl(std::move(PresetInfoImpl))
283 Пустое тело функции.
```

<a id="sym-1917434"></a>

## llvm::TargetLibraryAnalysis::TargetLibraryAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 286 · function

```
llvm::TargetLibraryAnalysis::TargetLibraryAnalysis(TargetLibraryAnalysis && Arg)
```

AST · строки 286–287

```
287 Инициализирует — : PresetInfoImpl(std::move(Arg.PresetInfoImpl)), Impls(std::move(Arg.Impls))
287 Пустое тело функции.
```

<a id="sym-1917435"></a>

## llvm::TargetLibraryAnalysis::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 288 · function

```
TargetLibraryAnalysis & llvm::TargetLibraryAnalysis::operator =(TargetLibraryAnalysis && RHS)
```

Границы Ctags · строки 288–292

```
289 Записывает в PresetInfoImpl значение std::move(RHS.PresetInfoImpl)
290 Записывает в Impls значение std::move(RHS.Impls)
291 Возвращает *this
```

<a id="sym-1917436"></a>

## llvm::TargetLibraryAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 294 · prototype

```
TargetLibraryInfo llvm::TargetLibraryAnalysis::run(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917437"></a>

## llvm::TargetLibraryAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 295 · prototype

```
TargetLibraryInfo llvm::TargetLibraryAnalysis::run(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917438"></a>

## llvm::TargetLibraryAnalysis::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 298 · function

```
StringRef llvm::TargetLibraryAnalysis::name()
```

AST · строки 298–298

```
298 Возвращает "TargetLibraryAnalysis"
```

<a id="sym-1917439"></a>

## llvm::TargetLibraryAnalysis::lookupInfoImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 307 · prototype

```
TargetLibraryInfoImpl & llvm::TargetLibraryAnalysis::lookupInfoImpl(Triple T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917440"></a>

## llvm::TargetLibraryInfoWrapperPass::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 314 · prototype

```
void llvm::TargetLibraryInfoWrapperPass::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917441"></a>

## llvm::TargetLibraryInfoWrapperPass::TargetLibraryInfoWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 318 · prototype

```
llvm::TargetLibraryInfoWrapperPass::TargetLibraryInfoWrapperPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917442"></a>

## llvm::TargetLibraryInfoWrapperPass::TargetLibraryInfoWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 319 · prototype

```
llvm::TargetLibraryInfoWrapperPass::TargetLibraryInfoWrapperPass(const Triple & T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917443"></a>

## llvm::TargetLibraryInfoWrapperPass::TargetLibraryInfoWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 320 · prototype

```
llvm::TargetLibraryInfoWrapperPass::TargetLibraryInfoWrapperPass(const TargetLibraryInfoImpl & TLI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917444"></a>

## llvm::TargetLibraryInfoWrapperPass::getTLI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 322 · function

```
TargetLibraryInfo & llvm::TargetLibraryInfoWrapperPass::getTLI()
```

Границы Ctags · строки 322–322

```
322 Возвращает TLI
```

<a id="sym-1917445"></a>

## llvm::TargetLibraryInfoWrapperPass::getTLI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetLibraryInfo.h, строка 323 · function

```
const TargetLibraryInfo & llvm::TargetLibraryInfoWrapperPass::getTLI() const
```

Границы Ctags · строки 323–323

```
323 Возвращает TLI
```

<a id="sym-1917446"></a>

## llvm::MemIntrinsicInfo::MemIntrinsicInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 44 · function

```
llvm::MemIntrinsicInfo::MemIntrinsicInfo()
```

AST · строки 44–46

```
45 Инициализирует — : ReadMem(false), WriteMem(false), Vol(false), MatchingId(0), NumMemRefs(0), PtrVal(nullptr)
46 Пустое тело функции.
```

<a id="sym-1917447"></a>

## llvm::TargetTransformInfo::TargetTransformInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 65 · prototype

```
llvm::TargetTransformInfo::TargetTransformInfo(T Impl)
```

[Разбор связанной реализации](symbols-1918.md#sym-1917614)

Комментарий исходника

```
\brief Construct a TTI object using a type implementing the \c Concept
API below.

This is used by targets to construct a TTI wrapping their target-specific
implementaion that encodes appropriate costs for their target.
```

<a id="sym-1917448"></a>

## llvm::TargetTransformInfo::TargetTransformInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 72 · prototype

```
llvm::TargetTransformInfo::TargetTransformInfo(const DataLayout & DL)
```

Комментарий исходника

```
\brief Construct a baseline TTI object using a minimal implementation of
the \c Concept API below.

The TTI implementation will reflect the information in the DataLayout
provided if non-null.
```

<a id="sym-1917449"></a>

## llvm::TargetTransformInfo::TargetTransformInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 75 · prototype

```
llvm::TargetTransformInfo::TargetTransformInfo(TargetTransformInfo && Arg)
```

Комментарий исходника

```
Provide move semantics.
```

<a id="sym-1917450"></a>

## llvm::TargetTransformInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 76 · prototype

```
TargetTransformInfo & llvm::TargetTransformInfo::operator =(TargetTransformInfo && RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917451"></a>

## llvm::TargetTransformInfo::~TargetTransformInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 80 · prototype

```
llvm::TargetTransformInfo::~TargetTransformInfo()
```

Комментарий исходника

```
We need to define the destructor out-of-line to define our sub-classes
out-of-line.
```

<a id="sym-1917452"></a>

## llvm::TargetTransformInfo::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 87 · function

```
bool llvm::TargetTransformInfo::invalidate(Function &,const PreservedAnalyses &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–91

```
90 Возвращает false
```

<a id="sym-1917453"></a>

## llvm::TargetTransformInfo::getOperationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 131 · prototype

```
unsigned llvm::TargetTransformInfo::getOperationCost(unsigned Opcode,Type * Ty,Type * OpTy=nullptr) const
```

Комментарий исходника

```
\brief Estimate the cost of a specific operation when lowered.

Note that this is designed to work on an arbitrary synthetic opcode, and
thus work for hypothetical queries before an instruction has even been
formed. However, this does *not* work for GEPs, and must not be called
for a GEP instruction. Instead, use the dedicated getGEPCost interface as
analyzing a GEP's cost required more information.

Typically only the result type is required, and the operand type can be
omitted. However, if the opcode is one of the cast instructions, the
operand type is required.

The returned cost is defined in terms of \c TargetCostConstants, see its
comments for a detailed explanation of the cost values.
```

<a id="sym-1917454"></a>

## llvm::TargetTransformInfo::getGEPCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 139 · prototype

```
unsigned llvm::TargetTransformInfo::getGEPCost(const Value * Ptr,ArrayRef<const Value * > Operands) const
```

Комментарий исходника

```
\brief Estimate the cost of a GEP operation when lowered.

The contract for this function is the same as \c getOperationCost except
that it supports an interface that provides extra information specific to
the GEP operation.
```

<a id="sym-1917455"></a>

## llvm::TargetTransformInfo::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 150 · prototype

```
unsigned llvm::TargetTransformInfo::getCallCost(FunctionType * FTy,int NumArgs=-1) const
```

Комментарий исходника

```
\brief Estimate the cost of a function call when lowered.

The contract for this is the same as \c getOperationCost except that it
supports an interface that provides extra information specific to call
instructions.

This is the most basic query for estimating call cost: it only knows the
function type and (potentially) the number of arguments at the call site.
The latter is only interesting for varargs function types.
```

<a id="sym-1917456"></a>

## llvm::TargetTransformInfo::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 156 · prototype

```
unsigned llvm::TargetTransformInfo::getCallCost(const Function * F,int NumArgs=-1) const
```

Комментарий исходника

```
\brief Estimate the cost of calling a specific function when lowered.

This overload adds the ability to reason about the particular function
being called in the event it is a library call with special lowering.
```

<a id="sym-1917457"></a>

## llvm::TargetTransformInfo::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 161 · prototype

```
unsigned llvm::TargetTransformInfo::getCallCost(const Function * F,ArrayRef<const Value * > Arguments) const
```

Комментарий исходника

```
\brief Estimate the cost of calling a specific function when lowered.

This overload allows specifying a set of candidate argument values.
```

<a id="sym-1917458"></a>

## llvm::TargetTransformInfo::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 167 · prototype

```
unsigned llvm::TargetTransformInfo::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<Type * > ParamTys) const
```

Комментарий исходника

```
\brief Estimate the cost of an intrinsic when lowered.

Mirrors the \c getCallCost method but uses an intrinsic identifier.
```

<a id="sym-1917459"></a>

## llvm::TargetTransformInfo::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 173 · prototype

```
unsigned llvm::TargetTransformInfo::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<const Value * > Arguments) const
```

Комментарий исходника

```
\brief Estimate the cost of an intrinsic when lowered.

Mirrors the \c getCallCost method but uses an intrinsic identifier.
```

<a id="sym-1917460"></a>

## llvm::TargetTransformInfo::getUserCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 191 · prototype

```
unsigned llvm::TargetTransformInfo::getUserCost(const User * U) const
```

Комментарий исходника

```
\brief Estimate the cost of a given IR user when lowered.

This can estimate the cost of either a ConstantExpr or Instruction when
lowered. It has two primary advantages over the \c getOperationCost and
\c getGEPCost above, and one significant disadvantage: it can only be
used when the IR construct has already been formed.

The advantages are that it can inspect the SSA use graph to reason more
accurately about the cost. For example, all-constant-GEPs can often be
folded into a load or other instruction, but if they are used in some
other context they may not be folded. This routine can distinguish such
cases.

The returned cost is defined in terms of \c TargetCostConstants, see its
comments for a detailed explanation of the cost values.
```

<a id="sym-1917461"></a>

## llvm::TargetTransformInfo::hasBranchDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 198 · prototype

```
bool llvm::TargetTransformInfo::hasBranchDivergence() const
```

Комментарий исходника

```
\brief Return true if branch divergence exists.

Branch divergence has a significantly negative impact on GPU performance
when threads in the same wavefront take different paths due to conditional
branches.
```

<a id="sym-1917462"></a>

## llvm::TargetTransformInfo::isSourceOfDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 206 · prototype

```
bool llvm::TargetTransformInfo::isSourceOfDivergence(const Value * V) const
```

Комментарий исходника

```
\brief Returns whether V is a source of divergence.

This function provides the target-dependent information for
the target-independent DivergenceAnalysis. DivergenceAnalysis first
builds the dependency graph, and then runs the reachability algorithm
starting with the sources of divergence.
```

<a id="sym-1917463"></a>

## llvm::TargetTransformInfo::isLoweredToCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 220 · prototype

```
bool llvm::TargetTransformInfo::isLoweredToCall(const Function * F) const
```

Комментарий исходника

```
\brief Test whether calls to a function lower to actual program function
calls.

The idea is to test whether the program is likely to require a 'call'
instruction or equivalent in order to call the given function.

FIXME: It's not clear that this is a good or useful query API. Client's
should probably move to simpler cost metrics using the above.
Alternatively, we could split the cost interface into distinct code-size
and execution-speed costs. This would allow modelling the core of this
query more accurately as a call is a single small instruction, but
incurs significant execution cost.
```

<a id="sym-1917464"></a>

## llvm::TargetTransformInfo::getUnrollingPreferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 274 · prototype

```
void llvm::TargetTransformInfo::getUnrollingPreferences(Loop * L,UnrollingPreferences & UP) const
```

Комментарий исходника

```
\brief Get target-customized preferences for the generic loop unrolling
transformation. The caller will initialize UP with the current
target-independent defaults.
```

<a id="sym-1917465"></a>

## llvm::TargetTransformInfo::isLegalAddImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 294 · prototype

```
bool llvm::TargetTransformInfo::isLegalAddImmediate(int64_t Imm) const
```

Комментарий исходника

```
\brief Return true if the specified immediate is legal add immediate, that
is the target has add instructions which can add a register with the
immediate without having to materialize the immediate into a register.
```

<a id="sym-1917466"></a>

## llvm::TargetTransformInfo::isLegalICmpImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 300 · prototype

```
bool llvm::TargetTransformInfo::isLegalICmpImmediate(int64_t Imm) const
```

Комментарий исходника

```
\brief Return true if the specified immediate is legal icmp immediate,
that is the target has icmp instructions which can compare a register
against the immediate without having to materialize the immediate into a
register.
```

<a id="sym-1917467"></a>

## llvm::TargetTransformInfo::isLegalAddressingMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 307 · prototype

```
bool llvm::TargetTransformInfo::isLegalAddressingMode(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace=0) const
```

Комментарий исходника

```
\brief Return true if the addressing mode represented by AM is legal for
this target, for a load/store of the specified type.
The type may be VoidTy, in which case only return true if the addressing
mode is legal for a load/store of any legal type.
TODO: Handle pre/postinc as well.
```

<a id="sym-1917468"></a>

## llvm::TargetTransformInfo::isLegalMaskedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 315 · prototype

```
bool llvm::TargetTransformInfo::isLegalMaskedStore(Type * DataType,int Consecutive) const
```

Комментарий исходника

```
\brief Return true if the target works with masked instruction
AVX2 allows masks for consecutive load and store for i32 and i64 elements.
AVX-512 architecture will also allow masks for non-consecutive memory
accesses.
```

<a id="sym-1917469"></a>

## llvm::TargetTransformInfo::isLegalMaskedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 316 · prototype

```
bool llvm::TargetTransformInfo::isLegalMaskedLoad(Type * DataType,int Consecutive) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917470"></a>

## llvm::TargetTransformInfo::getScalingFactorCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 324 · prototype

```
int llvm::TargetTransformInfo::getScalingFactorCost(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace=0) const
```

Комментарий исходника

```
\brief Return the cost of the scaling factor used in the addressing
mode represented by AM for this target, for a load/store
of the specified type.
If the AM is supported, the return value must be >= 0.
If the AM is not supported, it returns a negative value.
TODO: Handle pre/postinc as well.
```

<a id="sym-1917471"></a>

## llvm::TargetTransformInfo::isTruncateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 331 · prototype

```
bool llvm::TargetTransformInfo::isTruncateFree(Type * Ty1,Type * Ty2) const
```

Комментарий исходника

```
\brief Return true if it's free to truncate a value of type Ty1 to type
Ty2. e.g. On x86 it's free to truncate a i32 value in register EAX to i16
by referencing its sub-register AX.
```

<a id="sym-1917472"></a>

## llvm::TargetTransformInfo::isProfitableToHoist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 335 · prototype

```
bool llvm::TargetTransformInfo::isProfitableToHoist(Instruction * I) const
```

Комментарий исходника

```
\brief Return true if it is profitable to hoist instruction in the
then/else to before if.
```

<a id="sym-1917473"></a>

## llvm::TargetTransformInfo::isTypeLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 338 · prototype

```
bool llvm::TargetTransformInfo::isTypeLegal(Type * Ty) const
```

Комментарий исходника

```
\brief Return true if this type is legal.
```

<a id="sym-1917474"></a>

## llvm::TargetTransformInfo::getJumpBufAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 341 · prototype

```
unsigned llvm::TargetTransformInfo::getJumpBufAlignment() const
```

Комментарий исходника

```
\brief Returns the target's jmp_buf alignment in bytes.
```

<a id="sym-1917475"></a>

## llvm::TargetTransformInfo::getJumpBufSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 344 · prototype

```
unsigned llvm::TargetTransformInfo::getJumpBufSize() const
```

Комментарий исходника

```
\brief Returns the target's jmp_buf size in bytes.
```

<a id="sym-1917476"></a>

## llvm::TargetTransformInfo::shouldBuildLookupTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 348 · prototype

```
bool llvm::TargetTransformInfo::shouldBuildLookupTables() const
```

Комментарий исходника

```
\brief Return true if switches should be turned into lookup tables for the
target.
```

<a id="sym-1917477"></a>

## llvm::TargetTransformInfo::enableAggressiveInterleaving

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 351 · prototype

```
bool llvm::TargetTransformInfo::enableAggressiveInterleaving(bool LoopHasReductions) const
```

Комментарий исходника

```
\brief Don't restrict interleaved unrolling to small loops.
```

<a id="sym-1917478"></a>

## llvm::TargetTransformInfo::getPopcntSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 354 · prototype

```
PopcntSupportKind llvm::TargetTransformInfo::getPopcntSupport(unsigned IntTyWidthInBit) const
```

Комментарий исходника

```
\brief Return hardware support for population count.
```

<a id="sym-1917479"></a>

## llvm::TargetTransformInfo::haveFastSqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 357 · prototype

```
bool llvm::TargetTransformInfo::haveFastSqrt(Type * Ty) const
```

Комментарий исходника

```
\brief Return true if the hardware has a fast square-root instruction.
```

<a id="sym-1917480"></a>

## llvm::TargetTransformInfo::getFPOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 361 · prototype

```
unsigned llvm::TargetTransformInfo::getFPOpCost(Type * Ty) const
```

Комментарий исходника

```
\brief Return the expected cost of supporting the floating point operation
of the specified type.
```

<a id="sym-1917481"></a>

## llvm::TargetTransformInfo::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 365 · prototype

```
unsigned llvm::TargetTransformInfo::getIntImmCost(const APInt & Imm,Type * Ty) const
```

Комментарий исходника

```
\brief Return the expected cost of materializing for the given integer
immediate of the specified type.
```

<a id="sym-1917482"></a>

## llvm::TargetTransformInfo::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 370 · prototype

```
unsigned llvm::TargetTransformInfo::getIntImmCost(unsigned Opc,unsigned Idx,const APInt & Imm,Type * Ty) const
```

Комментарий исходника

```
\brief Return the expected cost of materialization for the given integer
immediate of the specified type for a given instruction. The cost can be
zero if the immediate can be folded into the specified instruction.
```

<a id="sym-1917483"></a>

## llvm::TargetTransformInfo::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 372 · prototype

```
unsigned llvm::TargetTransformInfo::getIntImmCost(Intrinsic::ID IID,unsigned Idx,const APInt & Imm,Type * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917484"></a>

## llvm::TargetTransformInfo::getNumberOfRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 402 · prototype

```
unsigned llvm::TargetTransformInfo::getNumberOfRegisters(bool Vector) const
```

Комментарий исходника

```
\return The number of scalar or vector registers that the target has.
If 'Vectors' is true, it returns the number of vector registers. If it is
set to false, it returns the number of scalar registers.
```

<a id="sym-1917485"></a>

## llvm::TargetTransformInfo::getRegisterBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 405 · prototype

```
unsigned llvm::TargetTransformInfo::getRegisterBitWidth(bool Vector) const
```

Комментарий исходника

```
\return The width of the largest scalar or vector register type.
```

<a id="sym-1917486"></a>

## llvm::TargetTransformInfo::getMaxInterleaveFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 410 · prototype

```
unsigned llvm::TargetTransformInfo::getMaxInterleaveFactor(unsigned VF) const
```

Комментарий исходника

```
\return The maximum interleave factor that any transform should try to
perform for this target. This number depends on the level of parallelism
and the number of execution units in the CPU.
```

<a id="sym-1917487"></a>

## llvm::TargetTransformInfo::getArithmeticInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 414 · prototype

```
unsigned llvm::TargetTransformInfo::getArithmeticInstrCost(unsigned Opcode,Type * Ty,OperandValueKind Opd1Info=OK_AnyValue,OperandValueKind Opd2Info=OK_AnyValue,OperandValueProperties Opd1PropInfo=OP_None,OperandValueProperties Opd2PropInfo=OP_None) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917488"></a>

## llvm::TargetTransformInfo::getShuffleCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 423 · prototype

```
unsigned llvm::TargetTransformInfo::getShuffleCost(ShuffleKind Kind,Type * Tp,int Index=0,Type * SubTp=nullptr) const
```

Комментарий исходника

```
\return The cost of a shuffle instruction of kind Kind and of type Tp.
The index and subtype parameters are used by the subvector insertion and
extraction shuffle kinds.
```

<a id="sym-1917489"></a>

## llvm::TargetTransformInfo::getCastInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 428 · prototype

```
unsigned llvm::TargetTransformInfo::getCastInstrCost(unsigned Opcode,Type * Dst,Type * Src) const
```

Комментарий исходника

```
\return The expected cost of cast instructions, such as bitcast, trunc,
zext, etc.
```

<a id="sym-1917490"></a>

## llvm::TargetTransformInfo::getCFInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 432 · prototype

```
unsigned llvm::TargetTransformInfo::getCFInstrCost(unsigned Opcode) const
```

Комментарий исходника

```
\return The expected cost of control-flow related instructions such as
Phi, Ret, Br.
```

<a id="sym-1917491"></a>

## llvm::TargetTransformInfo::getCmpSelInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 435 · prototype

```
unsigned llvm::TargetTransformInfo::getCmpSelInstrCost(unsigned Opcode,Type * ValTy,Type * CondTy=nullptr) const
```

Комментарий исходника

```
\returns The expected cost of compare and select instructions.
```

<a id="sym-1917492"></a>

## llvm::TargetTransformInfo::getVectorInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 440 · prototype

```
unsigned llvm::TargetTransformInfo::getVectorInstrCost(unsigned Opcode,Type * Val,unsigned Index=-1) const
```

Комментарий исходника

```
\return The expected cost of vector Insert and Extract.
Use -1 to indicate that there is no information on the index value.
```

<a id="sym-1917493"></a>

## llvm::TargetTransformInfo::getMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 444 · prototype

```
unsigned llvm::TargetTransformInfo::getMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace) const
```

Комментарий исходника

```
\return The cost of Load and Store instructions.
```

<a id="sym-1917494"></a>

## llvm::TargetTransformInfo::getMaskedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 448 · prototype

```
unsigned llvm::TargetTransformInfo::getMaskedMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace) const
```

Комментарий исходника

```
\return The cost of masked Load and Store instructions.
```

<a id="sym-1917495"></a>

## llvm::TargetTransformInfo::getInterleavedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 459 · prototype

```
unsigned llvm::TargetTransformInfo::getInterleavedMemoryOpCost(unsigned Opcode,Type * VecTy,unsigned Factor,ArrayRef<unsigned> Indices,unsigned Alignment,unsigned AddressSpace) const
```

Комментарий исходника

```
\return The cost of the interleaved memory operation.
\p Opcode is the memory operation code
\p VecTy is the vector type of the interleaved access.
\p Factor is the interleave factor
\p Indices is the indices for interleaved load members (as interleaved
load allows gaps)
\p Alignment is the alignment of the memory operation
\p AddressSpace is address space of the pointer.
```

<a id="sym-1917496"></a>

## llvm::TargetTransformInfo::getReductionCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 478 · prototype

```
unsigned llvm::TargetTransformInfo::getReductionCost(unsigned Opcode,Type * Ty,bool IsPairwiseForm) const
```

Комментарий исходника

```
\brief Calculate the cost of performing a vector reduction.

This is the cost of reducing the vector value of type \p Ty to a scalar
value using the operation denoted by \p Opcode. The form of the reduction
can either be a pairwise reduction or a reduction that splits the vector
at every reduction level.

Pairwise:
(v0, v1, v2, v3)
((v0+v1), (v2, v3), undef, undef)
Split:
(v0, v1, v2, v3)
((v0+v2), (v1+v3), undef, undef)
```

<a id="sym-1917497"></a>

## llvm::TargetTransformInfo::getIntrinsicInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 482 · prototype

```
unsigned llvm::TargetTransformInfo::getIntrinsicInstrCost(Intrinsic::ID ID,Type * RetTy,ArrayRef<Type * > Tys) const
```

Комментарий исходника

```
\returns The cost of Intrinsic instructions.
```

<a id="sym-1917498"></a>

## llvm::TargetTransformInfo::getCallInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 486 · prototype

```
unsigned llvm::TargetTransformInfo::getCallInstrCost(Function * F,Type * RetTy,ArrayRef<Type * > Tys) const
```

Комментарий исходника

```
\returns The cost of Call instructions.
```

<a id="sym-1917499"></a>

## llvm::TargetTransformInfo::getNumberOfParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 491 · prototype

```
unsigned llvm::TargetTransformInfo::getNumberOfParts(Type * Tp) const
```

Комментарий исходника

```
\returns The number of pieces into which the provided type must be
split during legalization. Zero is returned when the answer is unknown.
```

<a id="sym-1917500"></a>

## llvm::TargetTransformInfo::getAddressComputationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 500 · prototype

```
unsigned llvm::TargetTransformInfo::getAddressComputationCost(Type * Ty,bool IsComplex=false) const
```

Комментарий исходника

```
\returns The cost of the address computation. For most targets this can be
merged into the instruction indexing mode. Some targets might want to
distinguish between address computation for memory operations on vector
types and scalar types. Such targets should override this function.
The 'IsComplex' parameter is a hint that the address computation is likely
to involve multiple instructions and as such unlikely to be merged into
the address indexing mode.
```

<a id="sym-1917501"></a>

## llvm::TargetTransformInfo::getCostOfKeepingLiveOverCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 507 · prototype

```
unsigned llvm::TargetTransformInfo::getCostOfKeepingLiveOverCall(ArrayRef<Type * > Tys) const
```

Комментарий исходника

```
\returns The cost, if any, of keeping values of the given types alive
over a callsite.

Some types may require the use of register classes that do not have
any callee-saved registers, so would require a spill and fill.
```

<a id="sym-1917502"></a>

## llvm::TargetTransformInfo::getTgtMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 513 · prototype

```
bool llvm::TargetTransformInfo::getTgtMemIntrinsic(IntrinsicInst * Inst,MemIntrinsicInfo & Info) const
```

Комментарий исходника

```
\returns True if the intrinsic is a supported memory intrinsic.  Info
will contain additional information - whether the intrinsic may write
or read to memory, volatility and the pointer.  Info is undefined
if false is returned.
```

<a id="sym-1917503"></a>

## llvm::TargetTransformInfo::getOrCreateResultFromMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 519 · prototype

```
Value * llvm::TargetTransformInfo::getOrCreateResultFromMemIntrinsic(IntrinsicInst * Inst,Type * ExpectedType) const
```

Комментарий исходника

```
\returns A value which is the result of the given memory intrinsic.  New
instructions may be created to extract the result from the given intrinsic
memory operation.  Returns nullptr if the target cannot create a result
from the given intrinsic.
```

<a id="sym-1917504"></a>

## llvm::TargetTransformInfo::hasCompatibleFunctionAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 524 · prototype

```
bool llvm::TargetTransformInfo::hasCompatibleFunctionAttributes(const Function * Caller,const Function * Callee) const
```

Комментарий исходника

```
\returns True if the two functions have compatible attributes for inlining
purposes.
```

<a id="sym-1917505"></a>

## llvm::TargetTransformInfo::Concept::~Concept

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 543 · prototype

```
llvm::TargetTransformInfo::Concept::~Concept()
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917506"></a>

## llvm::TargetTransformInfo::Concept::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 544 · prototype

```
const DataLayout & llvm::TargetTransformInfo::Concept::getDataLayout() const
```

Явное объявление · строки 544–544

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917507"></a>

## llvm::TargetTransformInfo::Concept::getOperationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 545 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getOperationCost(unsigned Opcode,Type * Ty,Type * OpTy)
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917508"></a>

## llvm::TargetTransformInfo::Concept::getGEPCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 546 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getGEPCost(const Value * Ptr,ArrayRef<const Value * > Operands)
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917509"></a>

## llvm::TargetTransformInfo::Concept::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 548 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCallCost(FunctionType * FTy,int NumArgs)
```

Явное объявление · строки 548–548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917510"></a>

## llvm::TargetTransformInfo::Concept::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 549 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCallCost(const Function * F,int NumArgs)
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917511"></a>

## llvm::TargetTransformInfo::Concept::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 550 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCallCost(const Function * F,ArrayRef<const Value * > Arguments)
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917512"></a>

## llvm::TargetTransformInfo::Concept::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 552 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<Type * > ParamTys)
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917513"></a>

## llvm::TargetTransformInfo::Concept::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 554 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<const Value * > Arguments)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917514"></a>

## llvm::TargetTransformInfo::Concept::getUserCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 556 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getUserCost(const User * U)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917515"></a>

## llvm::TargetTransformInfo::Concept::hasBranchDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 557 · prototype

```
bool llvm::TargetTransformInfo::Concept::hasBranchDivergence()
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917516"></a>

## llvm::TargetTransformInfo::Concept::isSourceOfDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 558 · prototype

```
bool llvm::TargetTransformInfo::Concept::isSourceOfDivergence(const Value * V)
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917517"></a>

## llvm::TargetTransformInfo::Concept::isLoweredToCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 559 · prototype

```
bool llvm::TargetTransformInfo::Concept::isLoweredToCall(const Function * F)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917518"></a>

## llvm::TargetTransformInfo::Concept::getUnrollingPreferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 560 · prototype

```
void llvm::TargetTransformInfo::Concept::getUnrollingPreferences(Loop * L,UnrollingPreferences & UP)
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917519"></a>

## llvm::TargetTransformInfo::Concept::isLegalAddImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 561 · prototype

```
bool llvm::TargetTransformInfo::Concept::isLegalAddImmediate(int64_t Imm)
```

Явное объявление · строки 561–561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917520"></a>

## llvm::TargetTransformInfo::Concept::isLegalICmpImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 562 · prototype

```
bool llvm::TargetTransformInfo::Concept::isLegalICmpImmediate(int64_t Imm)
```

Явное объявление · строки 562–562

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917521"></a>

## llvm::TargetTransformInfo::Concept::isLegalAddressingMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 563 · prototype

```
bool llvm::TargetTransformInfo::Concept::isLegalAddressingMode(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

Явное объявление · строки 563–563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917522"></a>

## llvm::TargetTransformInfo::Concept::isLegalMaskedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 567 · prototype

```
bool llvm::TargetTransformInfo::Concept::isLegalMaskedStore(Type * DataType,int Consecutive)
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917523"></a>

## llvm::TargetTransformInfo::Concept::isLegalMaskedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 568 · prototype

```
bool llvm::TargetTransformInfo::Concept::isLegalMaskedLoad(Type * DataType,int Consecutive)
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917524"></a>

## llvm::TargetTransformInfo::Concept::getScalingFactorCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 569 · prototype

```
int llvm::TargetTransformInfo::Concept::getScalingFactorCost(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917525"></a>

## llvm::TargetTransformInfo::Concept::isTruncateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 572 · prototype

```
bool llvm::TargetTransformInfo::Concept::isTruncateFree(Type * Ty1,Type * Ty2)
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917526"></a>

## llvm::TargetTransformInfo::Concept::isProfitableToHoist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 573 · prototype

```
bool llvm::TargetTransformInfo::Concept::isProfitableToHoist(Instruction * I)
```

Явное объявление · строки 573–573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917527"></a>

## llvm::TargetTransformInfo::Concept::isTypeLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 574 · prototype

```
bool llvm::TargetTransformInfo::Concept::isTypeLegal(Type * Ty)
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917528"></a>

## llvm::TargetTransformInfo::Concept::getJumpBufAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 575 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getJumpBufAlignment()
```

Явное объявление · строки 575–575

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917529"></a>

## llvm::TargetTransformInfo::Concept::getJumpBufSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 576 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getJumpBufSize()
```

Явное объявление · строки 576–576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917530"></a>

## llvm::TargetTransformInfo::Concept::shouldBuildLookupTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 577 · prototype

```
bool llvm::TargetTransformInfo::Concept::shouldBuildLookupTables()
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917531"></a>

## llvm::TargetTransformInfo::Concept::enableAggressiveInterleaving

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 578 · prototype

```
bool llvm::TargetTransformInfo::Concept::enableAggressiveInterleaving(bool LoopHasReductions)
```

Явное объявление · строки 578–578

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917532"></a>

## llvm::TargetTransformInfo::Concept::getPopcntSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 579 · prototype

```
PopcntSupportKind llvm::TargetTransformInfo::Concept::getPopcntSupport(unsigned IntTyWidthInBit)
```

Явное объявление · строки 579–579

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917533"></a>

## llvm::TargetTransformInfo::Concept::haveFastSqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 580 · prototype

```
bool llvm::TargetTransformInfo::Concept::haveFastSqrt(Type * Ty)
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917534"></a>

## llvm::TargetTransformInfo::Concept::getFPOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 581 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getFPOpCost(Type * Ty)
```

Явное объявление · строки 581–581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917535"></a>

## llvm::TargetTransformInfo::Concept::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 582 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getIntImmCost(const APInt & Imm,Type * Ty)
```

Явное объявление · строки 582–582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917536"></a>

## llvm::TargetTransformInfo::Concept::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 583 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getIntImmCost(unsigned Opc,unsigned Idx,const APInt & Imm,Type * Ty)
```

Явное объявление · строки 583–583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917537"></a>

## llvm::TargetTransformInfo::Concept::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 585 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getIntImmCost(Intrinsic::ID IID,unsigned Idx,const APInt & Imm,Type * Ty)
```

Явное объявление · строки 585–585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917538"></a>

## llvm::TargetTransformInfo::Concept::getNumberOfRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 587 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getNumberOfRegisters(bool Vector)
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917539"></a>

## llvm::TargetTransformInfo::Concept::getRegisterBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 588 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getRegisterBitWidth(bool Vector)
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917540"></a>

## llvm::TargetTransformInfo::Concept::getMaxInterleaveFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 589 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getMaxInterleaveFactor(unsigned VF)
```

Явное объявление · строки 589–589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917541"></a>

## llvm::TargetTransformInfo::Concept::getArithmeticInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 591 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getArithmeticInstrCost(unsigned Opcode,Type * Ty,OperandValueKind Opd1Info,OperandValueKind Opd2Info,OperandValueProperties Opd1PropInfo,OperandValueProperties Opd2PropInfo)
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917542"></a>

## llvm::TargetTransformInfo::Concept::getShuffleCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 595 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getShuffleCost(ShuffleKind Kind,Type * Tp,int Index,Type * SubTp)
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917543"></a>

## llvm::TargetTransformInfo::Concept::getCastInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 597 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCastInstrCost(unsigned Opcode,Type * Dst,Type * Src)
```

Явное объявление · строки 597–597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917544"></a>

## llvm::TargetTransformInfo::Concept::getCFInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 598 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCFInstrCost(unsigned Opcode)
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917545"></a>

## llvm::TargetTransformInfo::Concept::getCmpSelInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 599 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCmpSelInstrCost(unsigned Opcode,Type * ValTy,Type * CondTy)
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917546"></a>

## llvm::TargetTransformInfo::Concept::getVectorInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 601 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getVectorInstrCost(unsigned Opcode,Type * Val,unsigned Index)
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917547"></a>

## llvm::TargetTransformInfo::Concept::getMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 603 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917548"></a>

## llvm::TargetTransformInfo::Concept::getMaskedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 606 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getMaskedMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace)
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917549"></a>

## llvm::TargetTransformInfo::Concept::getInterleavedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 609 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getInterleavedMemoryOpCost(unsigned Opcode,Type * VecTy,unsigned Factor,ArrayRef<unsigned> Indices,unsigned Alignment,unsigned AddressSpace)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917550"></a>

## llvm::TargetTransformInfo::Concept::getReductionCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 614 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getReductionCost(unsigned Opcode,Type * Ty,bool IsPairwiseForm)
```

Явное объявление · строки 614–614

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917551"></a>

## llvm::TargetTransformInfo::Concept::getIntrinsicInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 616 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getIntrinsicInstrCost(Intrinsic::ID ID,Type * RetTy,ArrayRef<Type * > Tys)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917552"></a>

## llvm::TargetTransformInfo::Concept::getCallInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 618 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCallInstrCost(Function * F,Type * RetTy,ArrayRef<Type * > Tys)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917553"></a>

## llvm::TargetTransformInfo::Concept::getNumberOfParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 620 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getNumberOfParts(Type * Tp)
```

Явное объявление · строки 620–620

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917554"></a>

## llvm::TargetTransformInfo::Concept::getAddressComputationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 621 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getAddressComputationCost(Type * Ty,bool IsComplex)
```

Явное объявление · строки 621–621

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917555"></a>

## llvm::TargetTransformInfo::Concept::getCostOfKeepingLiveOverCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 622 · prototype

```
unsigned llvm::TargetTransformInfo::Concept::getCostOfKeepingLiveOverCall(ArrayRef<Type * > Tys)
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917556"></a>

## llvm::TargetTransformInfo::Concept::getTgtMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 623 · prototype

```
bool llvm::TargetTransformInfo::Concept::getTgtMemIntrinsic(IntrinsicInst * Inst,MemIntrinsicInfo & Info)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917557"></a>

## llvm::TargetTransformInfo::Concept::getOrCreateResultFromMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 625 · prototype

```
Value * llvm::TargetTransformInfo::Concept::getOrCreateResultFromMemIntrinsic(IntrinsicInst * Inst,Type * ExpectedType)
```

Явное объявление · строки 625–625

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917558"></a>

## llvm::TargetTransformInfo::Concept::hasCompatibleFunctionAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 627 · prototype

```
bool llvm::TargetTransformInfo::Concept::hasCompatibleFunctionAttributes(const Function * Caller,const Function * Callee) const
```

Явное объявление · строки 627–627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1917559"></a>

## llvm::TargetTransformInfo::Model::Model

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 636 · function

```
llvm::TargetTransformInfo::Model::Model(T Impl)
```

AST · строки 636–636

```
636 Инициализирует — : Impl(std::move(Impl))
636 Пустое тело функции.
```

<a id="sym-1917560"></a>

## llvm::TargetTransformInfo::Model::~Model

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 637 · function

```
llvm::TargetTransformInfo::Model::~Model()
```

AST · строки 637–637

```
637 Пустое тело функции.
```

<a id="sym-1917561"></a>

## llvm::TargetTransformInfo::Model::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 639 · function

```
const DataLayout & llvm::TargetTransformInfo::Model::getDataLayout() const
```

Возвращает результат Impl.getDataLayout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 639–641

```
640 Возвращает Impl.getDataLayout()
```

<a id="sym-1917562"></a>

## llvm::TargetTransformInfo::Model::getOperationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 643 · function

```
unsigned llvm::TargetTransformInfo::Model::getOperationCost(unsigned Opcode,Type * Ty,Type * OpTy)
```

Возвращает результат Impl.getOperationCost с аргументами Opcode, Ty, OpTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–645

```
644 Возвращает Impl.getOperationCost(Opcode, Ty, OpTy)
```

<a id="sym-1917563"></a>

## llvm::TargetTransformInfo::Model::getGEPCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 646 · function

```
unsigned llvm::TargetTransformInfo::Model::getGEPCost(const Value * Ptr,ArrayRef<const Value * > Operands)
```

Возвращает результат Impl.getGEPCost с аргументами Ptr, Operands. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает Impl.getGEPCost(Ptr, Operands)
```

<a id="sym-1917564"></a>

## llvm::TargetTransformInfo::Model::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 650 · function

```
unsigned llvm::TargetTransformInfo::Model::getCallCost(FunctionType * FTy,int NumArgs)
```

Возвращает результат Impl.getCallCost с аргументами FTy, NumArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–652

```
651 Возвращает Impl.getCallCost(FTy, NumArgs)
```

<a id="sym-1917565"></a>

## llvm::TargetTransformInfo::Model::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 653 · function

```
unsigned llvm::TargetTransformInfo::Model::getCallCost(const Function * F,int NumArgs)
```

Возвращает результат Impl.getCallCost с аргументами F, NumArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–655

```
654 Возвращает Impl.getCallCost(F, NumArgs)
```

<a id="sym-1917566"></a>

## llvm::TargetTransformInfo::Model::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 656 · function

```
unsigned llvm::TargetTransformInfo::Model::getCallCost(const Function * F,ArrayRef<const Value * > Arguments)
```

Возвращает результат Impl.getCallCost с аргументами F, Arguments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает Impl.getCallCost(F, Arguments)
```

<a id="sym-1917567"></a>

## llvm::TargetTransformInfo::Model::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 660 · function

```
unsigned llvm::TargetTransformInfo::Model::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<Type * > ParamTys)
```

Возвращает результат Impl.getIntrinsicCost с аргументами IID, RetTy, ParamTys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает Impl.getIntrinsicCost(IID, RetTy, ParamTys)
```

<a id="sym-1917568"></a>

## llvm::TargetTransformInfo::Model::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 664 · function

```
unsigned llvm::TargetTransformInfo::Model::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<const Value * > Arguments)
```

Возвращает результат Impl.getIntrinsicCost с аргументами IID, RetTy, Arguments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает Impl.getIntrinsicCost(IID, RetTy, Arguments)
```

<a id="sym-1917569"></a>

## llvm::TargetTransformInfo::Model::getUserCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 668 · function

```
unsigned llvm::TargetTransformInfo::Model::getUserCost(const User * U)
```

Возвращает результат Impl.getUserCost с аргументами U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–668

```
668 Возвращает Impl.getUserCost(U)
```

<a id="sym-1917570"></a>

## llvm::TargetTransformInfo::Model::hasBranchDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 669 · function

```
bool llvm::TargetTransformInfo::Model::hasBranchDivergence()
```

Возвращает результат Impl.hasBranchDivergence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–669

```
669 Возвращает Impl.hasBranchDivergence()
```

<a id="sym-1917571"></a>

## llvm::TargetTransformInfo::Model::isSourceOfDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 670 · function

```
bool llvm::TargetTransformInfo::Model::isSourceOfDivergence(const Value * V)
```

Возвращает результат Impl.isSourceOfDivergence с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–672

```
671 Возвращает Impl.isSourceOfDivergence(V)
```

<a id="sym-1917572"></a>

## llvm::TargetTransformInfo::Model::isLoweredToCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 673 · function

```
bool llvm::TargetTransformInfo::Model::isLoweredToCall(const Function * F)
```

Возвращает результат Impl.isLoweredToCall с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–675

```
674 Возвращает Impl.isLoweredToCall(F)
```

<a id="sym-1917573"></a>

## llvm::TargetTransformInfo::Model::getUnrollingPreferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 676 · function

```
void llvm::TargetTransformInfo::Model::getUnrollingPreferences(Loop * L,UnrollingPreferences & UP)
```

Возвращает результат Impl.getUnrollingPreferences с аргументами L, UP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–678

```
677 Возвращает Impl.getUnrollingPreferences(L, UP)
```

<a id="sym-1917574"></a>

## llvm::TargetTransformInfo::Model::isLegalAddImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 679 · function

```
bool llvm::TargetTransformInfo::Model::isLegalAddImmediate(int64_t Imm)
```

Возвращает результат Impl.isLegalAddImmediate с аргументами Imm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–681

```
680 Возвращает Impl.isLegalAddImmediate(Imm)
```

<a id="sym-1917575"></a>

## llvm::TargetTransformInfo::Model::isLegalICmpImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 682 · function

```
bool llvm::TargetTransformInfo::Model::isLegalICmpImmediate(int64_t Imm)
```

Возвращает результат Impl.isLegalICmpImmediate с аргументами Imm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–684

```
683 Возвращает Impl.isLegalICmpImmediate(Imm)
```

<a id="sym-1917576"></a>

## llvm::TargetTransformInfo::Model::isLegalAddressingMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 685 · function

```
bool llvm::TargetTransformInfo::Model::isLegalAddressingMode(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

Возвращает результат Impl.isLegalAddressingMode с аргументами Ty, BaseGV, BaseOffset, HasBaseReg, Scale, AddrSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–690

```
688 Возвращает Impl.isLegalAddressingMode(Ty, BaseGV, BaseOffset, HasBaseReg, Scale, AddrSpace)
```

<a id="sym-1917577"></a>

## llvm::TargetTransformInfo::Model::isLegalMaskedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 691 · function

```
bool llvm::TargetTransformInfo::Model::isLegalMaskedStore(Type * DataType,int Consecutive)
```

Возвращает результат Impl.isLegalMaskedStore с аргументами DataType, Consecutive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–693

```
692 Возвращает Impl.isLegalMaskedStore(DataType, Consecutive)
```

<a id="sym-1917578"></a>

## llvm::TargetTransformInfo::Model::isLegalMaskedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 694 · function

```
bool llvm::TargetTransformInfo::Model::isLegalMaskedLoad(Type * DataType,int Consecutive)
```

Возвращает результат Impl.isLegalMaskedLoad с аргументами DataType, Consecutive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–696

```
695 Возвращает Impl.isLegalMaskedLoad(DataType, Consecutive)
```

<a id="sym-1917579"></a>

## llvm::TargetTransformInfo::Model::getScalingFactorCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 697 · function

```
int llvm::TargetTransformInfo::Model::getScalingFactorCost(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

Возвращает результат Impl.getScalingFactorCost с аргументами Ty, BaseGV, BaseOffset, HasBaseReg, Scale, AddrSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–702

```
700 Возвращает Impl.getScalingFactorCost(Ty, BaseGV, BaseOffset, HasBaseReg, Scale, AddrSpace)
```

<a id="sym-1917580"></a>

## llvm::TargetTransformInfo::Model::isTruncateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 703 · function

```
bool llvm::TargetTransformInfo::Model::isTruncateFree(Type * Ty1,Type * Ty2)
```

Возвращает результат Impl.isTruncateFree с аргументами Ty1, Ty2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–705

```
704 Возвращает Impl.isTruncateFree(Ty1, Ty2)
```

<a id="sym-1917581"></a>

## llvm::TargetTransformInfo::Model::isProfitableToHoist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 706 · function

```
bool llvm::TargetTransformInfo::Model::isProfitableToHoist(Instruction * I)
```

Возвращает результат Impl.isProfitableToHoist с аргументами I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–708

```
707 Возвращает Impl.isProfitableToHoist(I)
```

<a id="sym-1917582"></a>

## llvm::TargetTransformInfo::Model::isTypeLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 709 · function

```
bool llvm::TargetTransformInfo::Model::isTypeLegal(Type * Ty)
```

Возвращает результат Impl.isTypeLegal с аргументами Ty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–709

```
709 Возвращает Impl.isTypeLegal(Ty)
```

<a id="sym-1917583"></a>

## llvm::TargetTransformInfo::Model::getJumpBufAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 710 · function

```
unsigned llvm::TargetTransformInfo::Model::getJumpBufAlignment()
```

Возвращает результат Impl.getJumpBufAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–710

```
710 Возвращает Impl.getJumpBufAlignment()
```

<a id="sym-1917584"></a>

## llvm::TargetTransformInfo::Model::getJumpBufSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 711 · function

```
unsigned llvm::TargetTransformInfo::Model::getJumpBufSize()
```

Возвращает результат Impl.getJumpBufSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–711

```
711 Возвращает Impl.getJumpBufSize()
```

<a id="sym-1917585"></a>

## llvm::TargetTransformInfo::Model::shouldBuildLookupTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 712 · function

```
bool llvm::TargetTransformInfo::Model::shouldBuildLookupTables()
```

Возвращает результат Impl.shouldBuildLookupTables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–714

```
713 Возвращает Impl.shouldBuildLookupTables()
```

<a id="sym-1917586"></a>

## llvm::TargetTransformInfo::Model::enableAggressiveInterleaving

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 715 · function

```
bool llvm::TargetTransformInfo::Model::enableAggressiveInterleaving(bool LoopHasReductions)
```

Возвращает результат Impl.enableAggressiveInterleaving с аргументами LoopHasReductions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–717

```
716 Возвращает Impl.enableAggressiveInterleaving(LoopHasReductions)
```

<a id="sym-1917587"></a>

## llvm::TargetTransformInfo::Model::getPopcntSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 718 · function

```
PopcntSupportKind llvm::TargetTransformInfo::Model::getPopcntSupport(unsigned IntTyWidthInBit)
```

Возвращает результат Impl.getPopcntSupport с аргументами IntTyWidthInBit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–720

```
719 Возвращает Impl.getPopcntSupport(IntTyWidthInBit)
```

<a id="sym-1917588"></a>

## llvm::TargetTransformInfo::Model::haveFastSqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 721 · function

```
bool llvm::TargetTransformInfo::Model::haveFastSqrt(Type * Ty)
```

Возвращает результат Impl.haveFastSqrt с аргументами Ty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–721

```
721 Возвращает Impl.haveFastSqrt(Ty)
```

<a id="sym-1917589"></a>

## llvm::TargetTransformInfo::Model::getFPOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 723 · function

```
unsigned llvm::TargetTransformInfo::Model::getFPOpCost(Type * Ty)
```

Возвращает результат Impl.getFPOpCost с аргументами Ty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–725

```
724 Возвращает Impl.getFPOpCost(Ty)
```

<a id="sym-1917590"></a>

## llvm::TargetTransformInfo::Model::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 727 · function

```
unsigned llvm::TargetTransformInfo::Model::getIntImmCost(const APInt & Imm,Type * Ty)
```

Возвращает результат Impl.getIntImmCost с аргументами Imm, Ty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–729

```
728 Возвращает Impl.getIntImmCost(Imm, Ty)
```

<a id="sym-1917591"></a>

## llvm::TargetTransformInfo::Model::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 730 · function

```
unsigned llvm::TargetTransformInfo::Model::getIntImmCost(unsigned Opc,unsigned Idx,const APInt & Imm,Type * Ty)
```

Возвращает результат Impl.getIntImmCost с аргументами Opc, Idx, Imm, Ty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает Impl.getIntImmCost(Opc, Idx, Imm, Ty)
```

<a id="sym-1917592"></a>

## llvm::TargetTransformInfo::Model::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 734 · function

```
unsigned llvm::TargetTransformInfo::Model::getIntImmCost(Intrinsic::ID IID,unsigned Idx,const APInt & Imm,Type * Ty)
```

Возвращает результат Impl.getIntImmCost с аргументами IID, Idx, Imm, Ty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает Impl.getIntImmCost(IID, Idx, Imm, Ty)
```

<a id="sym-1917593"></a>

## llvm::TargetTransformInfo::Model::getNumberOfRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 738 · function

```
unsigned llvm::TargetTransformInfo::Model::getNumberOfRegisters(bool Vector)
```

Возвращает результат Impl.getNumberOfRegisters с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–740

```
739 Возвращает Impl.getNumberOfRegisters(Vector)
```

<a id="sym-1917594"></a>

## llvm::TargetTransformInfo::Model::getRegisterBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 741 · function

```
unsigned llvm::TargetTransformInfo::Model::getRegisterBitWidth(bool Vector)
```

Возвращает результат Impl.getRegisterBitWidth с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–743

```
742 Возвращает Impl.getRegisterBitWidth(Vector)
```

<a id="sym-1917595"></a>

## llvm::TargetTransformInfo::Model::getMaxInterleaveFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 744 · function

```
unsigned llvm::TargetTransformInfo::Model::getMaxInterleaveFactor(unsigned VF)
```

Возвращает результат Impl.getMaxInterleaveFactor с аргументами VF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–746

```
745 Возвращает Impl.getMaxInterleaveFactor(VF)
```

<a id="sym-1917596"></a>

## llvm::TargetTransformInfo::Model::getArithmeticInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 748 · function

```
unsigned llvm::TargetTransformInfo::Model::getArithmeticInstrCost(unsigned Opcode,Type * Ty,OperandValueKind Opd1Info,OperandValueKind Opd2Info,OperandValueProperties Opd1PropInfo,OperandValueProperties Opd2PropInfo)
```

Возвращает результат Impl.getArithmeticInstrCost с аргументами Opcode, Ty, Opd1Info, Opd2Info, Opd1PropInfo, Opd2PropInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–754

```
752 Возвращает Impl.getArithmeticInstrCost(Opcode, Ty, Opd1Info, Opd2Info, Opd1PropInfo, Opd2PropInfo)
```

<a id="sym-1917597"></a>

## llvm::TargetTransformInfo::Model::getShuffleCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 755 · function

```
unsigned llvm::TargetTransformInfo::Model::getShuffleCost(ShuffleKind Kind,Type * Tp,int Index,Type * SubTp)
```

Возвращает результат Impl.getShuffleCost с аргументами Kind, Tp, Index, SubTp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает Impl.getShuffleCost(Kind, Tp, Index, SubTp)
```

<a id="sym-1917598"></a>

## llvm::TargetTransformInfo::Model::getCastInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 759 · function

```
unsigned llvm::TargetTransformInfo::Model::getCastInstrCost(unsigned Opcode,Type * Dst,Type * Src)
```

Возвращает результат Impl.getCastInstrCost с аргументами Opcode, Dst, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–761

```
760 Возвращает Impl.getCastInstrCost(Opcode, Dst, Src)
```

<a id="sym-1917599"></a>

## llvm::TargetTransformInfo::Model::getCFInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 762 · function

```
unsigned llvm::TargetTransformInfo::Model::getCFInstrCost(unsigned Opcode)
```

Возвращает результат Impl.getCFInstrCost с аргументами Opcode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–764

```
763 Возвращает Impl.getCFInstrCost(Opcode)
```

<a id="sym-1917600"></a>

## llvm::TargetTransformInfo::Model::getCmpSelInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 765 · function

```
unsigned llvm::TargetTransformInfo::Model::getCmpSelInstrCost(unsigned Opcode,Type * ValTy,Type * CondTy)
```

Возвращает результат Impl.getCmpSelInstrCost с аргументами Opcode, ValTy, CondTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает Impl.getCmpSelInstrCost(Opcode, ValTy, CondTy)
```

<a id="sym-1917601"></a>

## llvm::TargetTransformInfo::Model::getVectorInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 769 · function

```
unsigned llvm::TargetTransformInfo::Model::getVectorInstrCost(unsigned Opcode,Type * Val,unsigned Index)
```

Возвращает результат Impl.getVectorInstrCost с аргументами Opcode, Val, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает Impl.getVectorInstrCost(Opcode, Val, Index)
```

<a id="sym-1917602"></a>

## llvm::TargetTransformInfo::Model::getMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 773 · function

```
unsigned llvm::TargetTransformInfo::Model::getMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace)
```

Возвращает результат Impl.getMemoryOpCost с аргументами Opcode, Src, Alignment, AddressSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает Impl.getMemoryOpCost(Opcode, Src, Alignment, AddressSpace)
```

<a id="sym-1917603"></a>

## llvm::TargetTransformInfo::Model::getMaskedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 777 · function

```
unsigned llvm::TargetTransformInfo::Model::getMaskedMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace)
```

Возвращает результат Impl.getMaskedMemoryOpCost с аргументами Opcode, Src, Alignment, AddressSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает Impl.getMaskedMemoryOpCost(Opcode, Src, Alignment, AddressSpace)
```

<a id="sym-1917604"></a>

## llvm::TargetTransformInfo::Model::getInterleavedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 781 · function

```
unsigned llvm::TargetTransformInfo::Model::getInterleavedMemoryOpCost(unsigned Opcode,Type * VecTy,unsigned Factor,ArrayRef<unsigned> Indices,unsigned Alignment,unsigned AddressSpace)
```

Возвращает результат Impl.getInterleavedMemoryOpCost с аргументами Opcode, VecTy, Factor, Indices, Alignment, AddressSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–788

```
786 Возвращает Impl.getInterleavedMemoryOpCost(Opcode, VecTy, Factor, Indices, Alignment, AddressSpace)
```

<a id="sym-1917605"></a>

## llvm::TargetTransformInfo::Model::getReductionCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 789 · function

```
unsigned llvm::TargetTransformInfo::Model::getReductionCost(unsigned Opcode,Type * Ty,bool IsPairwiseForm)
```

Возвращает результат Impl.getReductionCost с аргументами Opcode, Ty, IsPairwiseForm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает Impl.getReductionCost(Opcode, Ty, IsPairwiseForm)
```

<a id="sym-1917606"></a>

## llvm::TargetTransformInfo::Model::getIntrinsicInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 793 · function

```
unsigned llvm::TargetTransformInfo::Model::getIntrinsicInstrCost(Intrinsic::ID ID,Type * RetTy,ArrayRef<Type * > Tys)
```

Возвращает результат Impl.getIntrinsicInstrCost с аргументами ID, RetTy, Tys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает Impl.getIntrinsicInstrCost(ID, RetTy, Tys)
```

<a id="sym-1917607"></a>

## llvm::TargetTransformInfo::Model::getCallInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 797 · function

```
unsigned llvm::TargetTransformInfo::Model::getCallInstrCost(Function * F,Type * RetTy,ArrayRef<Type * > Tys)
```

Возвращает результат Impl.getCallInstrCost с аргументами F, RetTy, Tys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–800

```
799 Возвращает Impl.getCallInstrCost(F, RetTy, Tys)
```

<a id="sym-1917608"></a>

## llvm::TargetTransformInfo::Model::getNumberOfParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 801 · function

```
unsigned llvm::TargetTransformInfo::Model::getNumberOfParts(Type * Tp)
```

Возвращает результат Impl.getNumberOfParts с аргументами Tp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–803

```
802 Возвращает Impl.getNumberOfParts(Tp)
```

<a id="sym-1917609"></a>

## llvm::TargetTransformInfo::Model::getAddressComputationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 804 · function

```
unsigned llvm::TargetTransformInfo::Model::getAddressComputationCost(Type * Ty,bool IsComplex)
```

Возвращает результат Impl.getAddressComputationCost с аргументами Ty, IsComplex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–806

```
805 Возвращает Impl.getAddressComputationCost(Ty, IsComplex)
```

<a id="sym-1917610"></a>

## llvm::TargetTransformInfo::Model::getCostOfKeepingLiveOverCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 807 · function

```
unsigned llvm::TargetTransformInfo::Model::getCostOfKeepingLiveOverCall(ArrayRef<Type * > Tys)
```

Возвращает результат Impl.getCostOfKeepingLiveOverCall с аргументами Tys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–809

```
808 Возвращает Impl.getCostOfKeepingLiveOverCall(Tys)
```

<a id="sym-1917611"></a>

## llvm::TargetTransformInfo::Model::getTgtMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 810 · function

```
bool llvm::TargetTransformInfo::Model::getTgtMemIntrinsic(IntrinsicInst * Inst,MemIntrinsicInfo & Info)
```

Возвращает результат Impl.getTgtMemIntrinsic с аргументами Inst, Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает Impl.getTgtMemIntrinsic(Inst, Info)
```

<a id="sym-1917612"></a>

## llvm::TargetTransformInfo::Model::getOrCreateResultFromMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 814 · function

```
Value * llvm::TargetTransformInfo::Model::getOrCreateResultFromMemIntrinsic(IntrinsicInst * Inst,Type * ExpectedType)
```

Возвращает результат Impl.getOrCreateResultFromMemIntrinsic с аргументами Inst, ExpectedType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–817

```
816 Возвращает Impl.getOrCreateResultFromMemIntrinsic(Inst, ExpectedType)
```

<a id="sym-1917613"></a>

## llvm::TargetTransformInfo::Model::hasCompatibleFunctionAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 818 · function

```
bool llvm::TargetTransformInfo::Model::hasCompatibleFunctionAttributes(const Function * Caller,const Function * Callee) const
```

Возвращает результат Impl.hasCompatibleFunctionAttributes с аргументами Caller, Callee. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает Impl.hasCompatibleFunctionAttributes(Caller, Callee)
```

<a id="sym-1917614"></a>

## llvm::TargetTransformInfo::TargetTransformInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 825 · function

```
llvm::TargetTransformInfo::TargetTransformInfo(T Impl)
```

AST · строки 825–826

```
826 Инициализирует — : TTIImpl(new Model<T>(Impl))
826 Пустое тело функции.
```

<a id="sym-1917615"></a>

## llvm::TargetIRAnalysis::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 844 · function

```
void * llvm::TargetIRAnalysis::ID()
```

AST · строки 844–844

```
844 Возвращает (void *)&PassID
```

<a id="sym-1917616"></a>

## llvm::TargetIRAnalysis::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 847 · function

```
StringRef llvm::TargetIRAnalysis::name()
```

AST · строки 847–847

```
847 Возвращает "TargetIRAnalysis"
```

<a id="sym-1917617"></a>

## llvm::TargetIRAnalysis::TargetIRAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 853 · prototype

```
llvm::TargetIRAnalysis::TargetIRAnalysis()
```

Комментарий исходника

```
\brief Default construct a target IR analysis.

This will use the module's datalayout to construct a baseline
conservative TTI result.
```

<a id="sym-1917618"></a>

## llvm::TargetIRAnalysis::TargetIRAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 859 · prototype

```
llvm::TargetIRAnalysis::TargetIRAnalysis(std::function<Result (Function &)> TTICallback)
```

Комментарий исходника

```
\brief Construct an IR analysis pass around a target-provide callback.

The callback will be called with a particular function for which the TTI
is needed and must return a TTI object for that function.
```

<a id="sym-1917619"></a>

## llvm::TargetIRAnalysis::TargetIRAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 862 · function

```
llvm::TargetIRAnalysis::TargetIRAnalysis(const TargetIRAnalysis & Arg)
```

AST · строки 862–863

```
863 Инициализирует — : TTICallback(Arg.TTICallback)
863 Пустое тело функции.
```

<a id="sym-1917620"></a>

## llvm::TargetIRAnalysis::TargetIRAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 864 · function

```
llvm::TargetIRAnalysis::TargetIRAnalysis(TargetIRAnalysis && Arg)
```

AST · строки 864–865

```
865 Инициализирует — : TTICallback(std::move(Arg.TTICallback))
865 Пустое тело функции.
```

<a id="sym-1917621"></a>

## llvm::TargetIRAnalysis::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 866 · function

```
TargetIRAnalysis & llvm::TargetIRAnalysis::operator =(const TargetIRAnalysis & RHS)
```

Границы Ctags · строки 866–869

```
867 Записывает в TTICallback значение RHS.TTICallback
868 Возвращает *this
```

<a id="sym-1917622"></a>

## llvm::TargetIRAnalysis::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 870 · function

```
TargetIRAnalysis & llvm::TargetIRAnalysis::operator =(TargetIRAnalysis && RHS)
```

Границы Ctags · строки 870–873

```
871 Записывает в TTICallback значение std::move(RHS.TTICallback)
872 Возвращает *this
```

<a id="sym-1917623"></a>

## llvm::TargetIRAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 875 · prototype

```
Result llvm::TargetIRAnalysis::run(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917624"></a>

## llvm::TargetIRAnalysis::getDefaultTTI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 893 · prototype

```
Result llvm::TargetIRAnalysis::getDefaultTTI(Function & F)
```

Комментарий исходника

```
\brief Helper function used as the callback in the default constructor.
```

<a id="sym-1917625"></a>

## llvm::TargetTransformInfoWrapperPass::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 904 · prototype

```
void llvm::TargetTransformInfoWrapperPass::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917626"></a>

## llvm::TargetTransformInfoWrapperPass::TargetTransformInfoWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 913 · prototype

```
llvm::TargetTransformInfoWrapperPass::TargetTransformInfoWrapperPass()
```

Комментарий исходника

```
\brief We must provide a default constructor for the pass but it should
never be used.

Use the constructor below or call one of the creation routines.
```

<a id="sym-1917627"></a>

## llvm::TargetTransformInfoWrapperPass::TargetTransformInfoWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 915 · prototype

```
llvm::TargetTransformInfoWrapperPass::TargetTransformInfoWrapperPass(TargetIRAnalysis TIRA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917628"></a>

## llvm::TargetTransformInfoWrapperPass::getTTI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 917 · prototype

```
TargetTransformInfo & llvm::TargetTransformInfoWrapperPass::getTTI(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917629"></a>

## llvm::createTargetTransformInfoWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfo.h, строка 924 · prototype

```
ImmutablePass * llvm::createTargetTransformInfoWrapperPass(TargetIRAnalysis TIRA)
```

Комментарий исходника

```
\brief Create an analysis pass wrapper around a TTI object.

This analysis pass just holds the TTI instance and makes it available to
clients.
```

<a id="sym-1917630"></a>

## llvm::TargetTransformInfoImplBase::TargetTransformInfoImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 35 · function

```
llvm::TargetTransformInfoImplBase::TargetTransformInfoImplBase(const DataLayout & DL)
```

AST · строки 35–35

```
35 Инициализирует — : DL(DL)
35 Пустое тело функции.
```

<a id="sym-1917631"></a>

## llvm::TargetTransformInfoImplBase::TargetTransformInfoImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 39 · function

```
llvm::TargetTransformInfoImplBase::TargetTransformInfoImplBase(const TargetTransformInfoImplBase & Arg)
```

AST · строки 39–40

```
40 Инициализирует — : DL(Arg.DL)
40 Пустое тело функции.
```

<a id="sym-1917632"></a>

## llvm::TargetTransformInfoImplBase::TargetTransformInfoImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 41 · function

```
llvm::TargetTransformInfoImplBase::TargetTransformInfoImplBase(TargetTransformInfoImplBase && Arg)
```

AST · строки 41–41

```
41 Инициализирует — : DL(Arg.DL)
41 Пустое тело функции.
```

<a id="sym-1917633"></a>

## llvm::TargetTransformInfoImplBase::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 43 · function

```
const DataLayout & llvm::TargetTransformInfoImplBase::getDataLayout() const
```

Границы Ctags · строки 43–43

```
43 Возвращает DL
```

<a id="sym-1917634"></a>

## llvm::TargetTransformInfoImplBase::getOperationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 45 · function

```
unsigned llvm::TargetTransformInfoImplBase::getOperationCost(unsigned Opcode,Type * Ty,Type * OpTy)
```

AST · строки 45–93

```
46 Выбор ветви — switch (Opcode)
47   Ветка default
49     Возвращает TTI::TCC_Basic
51   Ветка Instruction::GetElementPtr
52     Вызывает llvm_unreachable("Use getGEPCost for GEP operations!")
54   Ветка Instruction::BitCast
55     Вызывает assert(OpTy && "Cast instructions must provide the operand type")
56     Если (Ty == OpTy || (Ty->isPointerTy() && OpTy->isPointerTy()))
58       Возвращает TTI::TCC_Free
61     Возвращает TTI::TCC_Basic
63   Ветка Instruction::IntToPtr
66     Объявляет — unsigned OpSize = OpTy->getScalarSizeInBits();
67     Если (DL.isLegalInteger(OpSize) && OpSize <= DL.getPointerTypeSizeInBits(Ty))
69       Возвращает TTI::TCC_Free
72     Возвращает TTI::TCC_Basic
74   Ветка Instruction::PtrToInt
77     Объявляет — unsigned DestSize = Ty->getScalarSizeInBits();
78     Если (DL.isLegalInteger(DestSize) && DestSize >= DL.getPointerTypeSizeInBits(OpTy))
80       Возвращает TTI::TCC_Free
83     Возвращает TTI::TCC_Basic
85   Ветка Instruction::Trunc
88     Если (DL.isLegalInteger(DL.getTypeSizeInBits(Ty)))
89       Возвращает TTI::TCC_Free
91     Возвращает TTI::TCC_Basic
```

<a id="sym-1917635"></a>

## llvm::TargetTransformInfoImplBase::getGEPCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 95 · function

```
unsigned llvm::TargetTransformInfoImplBase::getGEPCost(const Value * Ptr,ArrayRef<const Value * > Operands)
```

AST · строки 95–103

```
98 Цикл — for (unsigned Idx = 0, Size = Operands.size(); Idx != Size; ++Idx)
99   Если (!isa<Constant>(Operands[Idx]))
100     Возвращает TTI::TCC_Basic
102 Возвращает TTI::TCC_Free
```

<a id="sym-1917636"></a>

## llvm::TargetTransformInfoImplBase::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 105 · function

```
unsigned llvm::TargetTransformInfoImplBase::getCallCost(FunctionType * FTy,int NumArgs)
```

AST · строки 105–118

```
106 Вызывает assert(FTy && "FunctionType must be provided to this routine.")
112 Если (NumArgs < 0)
115   Записывает в NumArgs значение FTy->getNumParams()
117 Возвращает TTI::TCC_Basic * (NumArgs + 1)
```

<a id="sym-1917637"></a>

## llvm::TargetTransformInfoImplBase::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 120 · function

```
unsigned llvm::TargetTransformInfoImplBase::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<Type * > ParamTys)
```

AST · строки 120–148

```
122 Выбор ветви — switch (IID)
123   Ветка default
127     Возвращает TTI::TCC_Basic
129   Ветка Intrinsic::annotation
130   Ветка Intrinsic::assume
131   Ветка Intrinsic::dbg_declare
132   Ветка Intrinsic::dbg_value
133   Ветка Intrinsic::invariant_start
134   Ветка Intrinsic::invariant_end
135   Ветка Intrinsic::lifetime_start
136   Ветка Intrinsic::lifetime_end
137   Ветка Intrinsic::objectsize
138   Ветка Intrinsic::ptr_annotation
139   Ветка Intrinsic::var_annotation
140   Ветка Intrinsic::experimental_gc_result_int
141   Ветка Intrinsic::experimental_gc_result_float
142   Ветка Intrinsic::experimental_gc_result_ptr
143   Ветка Intrinsic::experimental_gc_result
144   Ветка Intrinsic::experimental_gc_relocate
146     Возвращает TTI::TCC_Free
```

<a id="sym-1917638"></a>

## llvm::TargetTransformInfoImplBase::hasBranchDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 150 · function

```
bool llvm::TargetTransformInfoImplBase::hasBranchDivergence()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-1917639"></a>

## llvm::TargetTransformInfoImplBase::isSourceOfDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 152 · function

```
bool llvm::TargetTransformInfoImplBase::isSourceOfDivergence(const Value * V)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-1917640"></a>

## llvm::TargetTransformInfoImplBase::isLoweredToCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 154 · function

```
bool llvm::TargetTransformInfoImplBase::isLoweredToCall(const Function * F)
```

AST · строки 154–186

```
160 Если (F->isIntrinsic())
161   Возвращает false
163 Если (F->hasLocalLinkage() || !F->hasName())
164   Возвращает true
166 Объявляет — StringRef Name = F->getName();
169 Если (Name == "copysign" || Name == "copysignf" || Name == "copysignl" || Name == "fabs" || Name == "fabsf" || Name == "fabsl" || Name == "sin" || Name == "fmin" || Name == "fminf" || Name == "fminl" || Name == "fmax" || Name == "fmaxf" || Name == "fmaxl" || Name == "sinf" || Name == "sinl" || Name == "cos" || Name == "cosf" || Name == "cosl" || Name == "sqrt" || Name == "sqrtf" || Name == "sqrtl")
175   Возвращает false
178 Если (Name == "pow" || Name == "powf" || Name == "powl" || Name == "exp2" || Name == "exp2l" || Name == "exp2f" || Name == "floor" || Name == "floorf" || Name == "ceil" || Name == "round" || Name == "ffs" || Name == "ffsl" || Name == "abs" || Name == "labs" || Name == "llabs")
183   Возвращает false
185 Возвращает true
```

<a id="sym-1917641"></a>

## llvm::TargetTransformInfoImplBase::getUnrollingPreferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 188 · function

```
void llvm::TargetTransformInfoImplBase::getUnrollingPreferences(Loop *,TTI::UnrollingPreferences &)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1917642"></a>

## llvm::TargetTransformInfoImplBase::isLegalAddImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 190 · function

```
bool llvm::TargetTransformInfoImplBase::isLegalAddImmediate(int64_t Imm)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-1917643"></a>

## llvm::TargetTransformInfoImplBase::isLegalICmpImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 192 · function

```
bool llvm::TargetTransformInfoImplBase::isLegalICmpImmediate(int64_t Imm)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-1917644"></a>

## llvm::TargetTransformInfoImplBase::isLegalAddressingMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 194 · function

```
bool llvm::TargetTransformInfoImplBase::isLegalAddressingMode(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

AST · строки 194–200

```
199 Возвращает !BaseGV && BaseOffset == 0 && (Scale == 0 || Scale == 1)
```

<a id="sym-1917645"></a>

## llvm::TargetTransformInfoImplBase::isLegalMaskedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 202 · function

```
bool llvm::TargetTransformInfoImplBase::isLegalMaskedStore(Type * DataType,int Consecutive)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1917646"></a>

## llvm::TargetTransformInfoImplBase::isLegalMaskedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 204 · function

```
bool llvm::TargetTransformInfoImplBase::isLegalMaskedLoad(Type * DataType,int Consecutive)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–204

```
204 Возвращает false
```

<a id="sym-1917647"></a>

## llvm::TargetTransformInfoImplBase::getScalingFactorCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 206 · function

```
int llvm::TargetTransformInfoImplBase::getScalingFactorCost(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

AST · строки 206–213

```
209 Если (isLegalAddressingMode(Ty, BaseGV, BaseOffset, HasBaseReg, Scale, AddrSpace))
211   Возвращает 0
212 Возвращает -1
```

<a id="sym-1917648"></a>

## llvm::TargetTransformInfoImplBase::isTruncateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 215 · function

```
bool llvm::TargetTransformInfoImplBase::isTruncateFree(Type * Ty1,Type * Ty2)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–215

```
215 Возвращает false
```

<a id="sym-1917649"></a>

## llvm::TargetTransformInfoImplBase::isProfitableToHoist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 217 · function

```
bool llvm::TargetTransformInfoImplBase::isProfitableToHoist(Instruction * I)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–217

```
217 Возвращает true
```

<a id="sym-1917650"></a>

## llvm::TargetTransformInfoImplBase::isTypeLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 219 · function

```
bool llvm::TargetTransformInfoImplBase::isTypeLegal(Type * Ty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–219

```
219 Возвращает false
```

<a id="sym-1917651"></a>

## llvm::TargetTransformInfoImplBase::getJumpBufAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 221 · function

```
unsigned llvm::TargetTransformInfoImplBase::getJumpBufAlignment()
```

AST · строки 221–221

```
221 Возвращает 0
```

<a id="sym-1917652"></a>

## llvm::TargetTransformInfoImplBase::getJumpBufSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 223 · function

```
unsigned llvm::TargetTransformInfoImplBase::getJumpBufSize()
```

AST · строки 223–223

```
223 Возвращает 0
```

<a id="sym-1917653"></a>

## llvm::TargetTransformInfoImplBase::shouldBuildLookupTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 225 · function

```
bool llvm::TargetTransformInfoImplBase::shouldBuildLookupTables()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–225

```
225 Возвращает true
```

<a id="sym-1917654"></a>

## llvm::TargetTransformInfoImplBase::enableAggressiveInterleaving

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 227 · function

```
bool llvm::TargetTransformInfoImplBase::enableAggressiveInterleaving(bool LoopHasReductions)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–227

```
227 Возвращает false
```

<a id="sym-1917655"></a>

## llvm::TargetTransformInfoImplBase::getPopcntSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 229 · function

```
TTI::PopcntSupportKind llvm::TargetTransformInfoImplBase::getPopcntSupport(unsigned IntTyWidthInBit)
```

AST · строки 229–231

```
230 Возвращает TTI::PSK_Software
```

<a id="sym-1917656"></a>

## llvm::TargetTransformInfoImplBase::haveFastSqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 233 · function

```
bool llvm::TargetTransformInfoImplBase::haveFastSqrt(Type * Ty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-1917657"></a>

## llvm::TargetTransformInfoImplBase::getFPOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 235 · function

```
unsigned llvm::TargetTransformInfoImplBase::getFPOpCost(Type * Ty)
```

AST · строки 235–235

```
235 Возвращает TargetTransformInfo::TCC_Basic
```

<a id="sym-1917658"></a>

## llvm::TargetTransformInfoImplBase::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 237 · function

```
unsigned llvm::TargetTransformInfoImplBase::getIntImmCost(const APInt & Imm,Type * Ty)
```

AST · строки 237–237

```
237 Возвращает TTI::TCC_Basic
```

<a id="sym-1917659"></a>

## llvm::TargetTransformInfoImplBase::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 239 · function

```
unsigned llvm::TargetTransformInfoImplBase::getIntImmCost(unsigned Opcode,unsigned Idx,const APInt & Imm,Type * Ty)
```

AST · строки 239–242

```
241 Возвращает TTI::TCC_Free
```

<a id="sym-1917660"></a>

## llvm::TargetTransformInfoImplBase::getIntImmCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 244 · function

```
unsigned llvm::TargetTransformInfoImplBase::getIntImmCost(Intrinsic::ID IID,unsigned Idx,const APInt & Imm,Type * Ty)
```

AST · строки 244–247

```
246 Возвращает TTI::TCC_Free
```

<a id="sym-1917661"></a>

## llvm::TargetTransformInfoImplBase::getNumberOfRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 249 · function

```
unsigned llvm::TargetTransformInfoImplBase::getNumberOfRegisters(bool Vector)
```

AST · строки 249–249

```
249 Возвращает 8
```

<a id="sym-1917662"></a>

## llvm::TargetTransformInfoImplBase::getRegisterBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 251 · function

```
unsigned llvm::TargetTransformInfoImplBase::getRegisterBitWidth(bool Vector)
```

AST · строки 251–251

```
251 Возвращает 32
```

<a id="sym-1917663"></a>

## llvm::TargetTransformInfoImplBase::getMaxInterleaveFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 253 · function

```
unsigned llvm::TargetTransformInfoImplBase::getMaxInterleaveFactor(unsigned VF)
```

AST · строки 253–253

```
253 Возвращает 1
```

<a id="sym-1917664"></a>

## llvm::TargetTransformInfoImplBase::getArithmeticInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 255 · function

```
unsigned llvm::TargetTransformInfoImplBase::getArithmeticInstrCost(unsigned Opcode,Type * Ty,TTI::OperandValueKind Opd1Info,TTI::OperandValueKind Opd2Info,TTI::OperandValueProperties Opd1PropInfo,TTI::OperandValueProperties Opd2PropInfo)
```

AST · строки 255–261

```
260 Возвращает 1
```

<a id="sym-1917665"></a>

## llvm::TargetTransformInfoImplBase::getShuffleCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 263 · function

```
unsigned llvm::TargetTransformInfoImplBase::getShuffleCost(TTI::ShuffleKind Kind,Type * Ty,int Index,Type * SubTp)
```

AST · строки 263–266

```
265 Возвращает 1
```

<a id="sym-1917666"></a>

## llvm::TargetTransformInfoImplBase::getCastInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 268 · function

```
unsigned llvm::TargetTransformInfoImplBase::getCastInstrCost(unsigned Opcode,Type * Dst,Type * Src)
```

AST · строки 268–268

```
268 Возвращает 1
```

<a id="sym-1917667"></a>

## llvm::TargetTransformInfoImplBase::getCFInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 270 · function

```
unsigned llvm::TargetTransformInfoImplBase::getCFInstrCost(unsigned Opcode)
```

AST · строки 270–270

```
270 Возвращает 1
```

<a id="sym-1917668"></a>

## llvm::TargetTransformInfoImplBase::getCmpSelInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 272 · function

```
unsigned llvm::TargetTransformInfoImplBase::getCmpSelInstrCost(unsigned Opcode,Type * ValTy,Type * CondTy)
```

AST · строки 272–274

```
273 Возвращает 1
```

<a id="sym-1917669"></a>

## llvm::TargetTransformInfoImplBase::getVectorInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 276 · function

```
unsigned llvm::TargetTransformInfoImplBase::getVectorInstrCost(unsigned Opcode,Type * Val,unsigned Index)
```

AST · строки 276–278

```
277 Возвращает 1
```

<a id="sym-1917670"></a>

## llvm::TargetTransformInfoImplBase::getMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 280 · function

```
unsigned llvm::TargetTransformInfoImplBase::getMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace)
```

AST · строки 280–283

```
282 Возвращает 1
```

<a id="sym-1917671"></a>

## llvm::TargetTransformInfoImplBase::getMaskedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 285 · function

```
unsigned llvm::TargetTransformInfoImplBase::getMaskedMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace)
```

AST · строки 285–288

```
287 Возвращает 1
```

<a id="sym-1917672"></a>

## llvm::TargetTransformInfoImplBase::getInterleavedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 290 · function

```
unsigned llvm::TargetTransformInfoImplBase::getInterleavedMemoryOpCost(unsigned Opcode,Type * VecTy,unsigned Factor,ArrayRef<unsigned> Indices,unsigned Alignment,unsigned AddressSpace)
```

AST · строки 290–296

```
295 Возвращает 1
```

<a id="sym-1917673"></a>

## llvm::TargetTransformInfoImplBase::getIntrinsicInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 298 · function

```
unsigned llvm::TargetTransformInfoImplBase::getIntrinsicInstrCost(Intrinsic::ID ID,Type * RetTy,ArrayRef<Type * > Tys)
```

AST · строки 298–301

```
300 Возвращает 1
```

<a id="sym-1917674"></a>

## llvm::TargetTransformInfoImplBase::getCallInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 303 · function

```
unsigned llvm::TargetTransformInfoImplBase::getCallInstrCost(Function * F,Type * RetTy,ArrayRef<Type * > Tys)
```

AST · строки 303–305

```
304 Возвращает 1
```

<a id="sym-1917675"></a>

## llvm::TargetTransformInfoImplBase::getNumberOfParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 307 · function

```
unsigned llvm::TargetTransformInfoImplBase::getNumberOfParts(Type * Tp)
```

AST · строки 307–307

```
307 Возвращает 0
```

<a id="sym-1917676"></a>

## llvm::TargetTransformInfoImplBase::getAddressComputationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 309 · function

```
unsigned llvm::TargetTransformInfoImplBase::getAddressComputationCost(Type * Tp,bool)
```

AST · строки 309–309

```
309 Возвращает 0
```

<a id="sym-1917677"></a>

## llvm::TargetTransformInfoImplBase::getReductionCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 311 · function

```
unsigned llvm::TargetTransformInfoImplBase::getReductionCost(unsigned,Type *,bool)
```

AST · строки 311–311

```
311 Возвращает 1
```

<a id="sym-1917678"></a>

## llvm::TargetTransformInfoImplBase::getCostOfKeepingLiveOverCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 313 · function

```
unsigned llvm::TargetTransformInfoImplBase::getCostOfKeepingLiveOverCall(ArrayRef<Type * > Tys)
```

AST · строки 313–313

```
313 Возвращает 0
```

<a id="sym-1917679"></a>

## llvm::TargetTransformInfoImplBase::getTgtMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 315 · function

```
bool llvm::TargetTransformInfoImplBase::getTgtMemIntrinsic(IntrinsicInst * Inst,MemIntrinsicInfo & Info)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–317

```
316 Возвращает false
```

<a id="sym-1917680"></a>

## llvm::TargetTransformInfoImplBase::getOrCreateResultFromMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 319 · function

```
Value * llvm::TargetTransformInfoImplBase::getOrCreateResultFromMemIntrinsic(IntrinsicInst * Inst,Type * ExpectedType)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 319–322

```
321 Возвращает nullptr
```

<a id="sym-1917681"></a>

## llvm::TargetTransformInfoImplBase::hasCompatibleFunctionAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 324 · function

```
bool llvm::TargetTransformInfoImplBase::hasCompatibleFunctionAttributes(const Function * Caller,const Function * Callee) const
```

AST · строки 324–330

```
326 Возвращает (Caller->getFnAttribute("target-cpu") == Callee->getFnAttribute("target-cpu")) && (Caller->getFnAttribute("target-features") == Callee->getFnAttribute("target-features"))
```

<a id="sym-1917682"></a>

## llvm::TargetTransformInfoImplCRTPBase::TargetTransformInfoImplCRTPBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 341 · function

```
llvm::TargetTransformInfoImplCRTPBase::TargetTransformInfoImplCRTPBase(const DataLayout & DL)
```

AST · строки 341–341

```
341 Инициализирует — : BaseT(DL)
341 Пустое тело функции.
```

<a id="sym-1917683"></a>

## llvm::TargetTransformInfoImplCRTPBase::TargetTransformInfoImplCRTPBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 345 · function

```
llvm::TargetTransformInfoImplCRTPBase::TargetTransformInfoImplCRTPBase(const TargetTransformInfoImplCRTPBase & Arg)
```

AST · строки 345–346

```
346 Инициализирует — : BaseT(static_cast<const BaseT &>(Arg))
346 Пустое тело функции.
```

<a id="sym-1917684"></a>

## llvm::TargetTransformInfoImplCRTPBase::TargetTransformInfoImplCRTPBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 347 · function

```
llvm::TargetTransformInfoImplCRTPBase::TargetTransformInfoImplCRTPBase(TargetTransformInfoImplCRTPBase && Arg)
```

AST · строки 347–348

```
348 Инициализирует — : BaseT(std::move(static_cast<BaseT &>(Arg)))
348 Пустое тело функции.
```

<a id="sym-1917685"></a>

## llvm::TargetTransformInfoImplCRTPBase::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 352 · function

```
unsigned llvm::TargetTransformInfoImplCRTPBase::getCallCost(const Function * F,int NumArgs)
```

AST · строки 352–372

```
353 Вызывает assert(F && "A concrete function must be provided to this routine.")
355 Если (NumArgs < 0)
358   Записывает в NumArgs значение F->arg_size()
360 Если (Intrinsic::ID IID = F->getIntrinsicID())
361   Объявляет — FunctionType *FTy = F->getFunctionType();
362   Объявляет — SmallVector<Type *, 8> ParamTys(FTy->param_begin(), FTy->param_end());
363   Возвращает static_cast<T *>(this) ->getIntrinsicCost(IID, FTy->getReturnType(), ParamTys)
367 Если (!static_cast<T *>(this)->isLoweredToCall(F))
368   Возвращает TTI::TCC_Basic
371 Возвращает static_cast<T *>(this)->getCallCost(F->getFunctionType(), NumArgs)
```

<a id="sym-1917686"></a>

## llvm::TargetTransformInfoImplCRTPBase::getCallCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 374 · function

```
unsigned llvm::TargetTransformInfoImplCRTPBase::getCallCost(const Function * F,ArrayRef<const Value * > Arguments)
```

AST · строки 374–379

```
378 Возвращает static_cast<T *>(this)->getCallCost(F, Arguments.size())
```

<a id="sym-1917687"></a>

## llvm::TargetTransformInfoImplCRTPBase::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 383 · function

```
unsigned llvm::TargetTransformInfoImplCRTPBase::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<const Value * > Arguments)
```

AST · строки 383–393

```
388 Объявляет — SmallVector<Type *, 8> ParamTys;
389 Вызывает ParamTys.reserve(Arguments.size())
390 Цикл — for (unsigned Idx = 0, Size = Arguments.size(); Idx != Size; ++Idx)
391   Вызывает ParamTys.push_back(Arguments[Idx]->getType())
392 Возвращает static_cast<T *>(this)->getIntrinsicCost(IID, RetTy, ParamTys)
```

<a id="sym-1917688"></a>

## llvm::TargetTransformInfoImplCRTPBase::getUserCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/TargetTransformInfoImpl.h, строка 395 · function

```
unsigned llvm::TargetTransformInfoImplCRTPBase::getUserCost(const User * U)
```

AST · строки 395–429

```
396 Если (isa<PHINode>(U))
397   Возвращает TTI::TCC_Free
399 Если (const GEPOperator *GEP = dyn_cast<GEPOperator>(U))
400   Объявляет — SmallVector<const Value *, 4> Indices(GEP->idx_begin(), GEP->idx_end());
401   Возвращает static_cast<T *>(this) ->getGEPCost(GEP->getPointerOperand(), Indices)
405 Если (auto CS = ImmutableCallSite(U))
406   Объявляет — const Function *F = CS.getCalledFunction();
407   Если (!F)
409     Объявляет — Type *FTy = CS.getCalledValue()->getType()->getPointerElementType();
410     Возвращает static_cast<T *>(this) ->getCallCost(cast<FunctionType>(FTy), CS.arg_size())
414   Объявляет — SmallVector<const Value *, 8> Arguments(CS.arg_begin(), CS.arg_end());
415   Возвращает static_cast<T *>(this)->getCallCost(F, Arguments)
418 Если (const CastInst *CI = dyn_cast<CastInst>(U))
422   Если (isa<CmpInst>(CI->getOperand(0)))
423     Возвращает TTI::TCC_Free
426 Возвращает static_cast<T *>(this)->getOperationCost( Operator::getOpcode(U), U->getType(), U->getNumOperands() == 1 ? U->getOperand(0)->getType() : nullptr)
```

<a id="sym-1917689"></a>

## llvm::Trace::Trace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 39 · function

```
llvm::Trace::Trace(const std::vector<BasicBlock * > & vBB)
```

AST · строки 39–39

```
39 Инициализирует — : BasicBlocks (vBB)
39 Пустое тело функции.
```

<a id="sym-1917690"></a>

## llvm::Trace::getEntryBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 44 · function

```
BasicBlock * llvm::Trace::getEntryBasicBlock() const
```

Возвращает результат индексирования BasicBlocks значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа BasicBlocks.

AST · строки 44–44

```
44 Возвращает BasicBlocks[0]
```

<a id="sym-1917691"></a>

## llvm::Trace::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 48 · function

```
BasicBlock * llvm::Trace::operator [](unsigned i) const
```

Возвращает результат индексирования BasicBlocks значением i. Проверка допустимости индекса внутри оператора [] зависит от типа BasicBlocks.

AST · строки 48–48

```
48 Возвращает BasicBlocks[i]
```

<a id="sym-1917692"></a>

## llvm::Trace::getBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 49 · function

```
BasicBlock * llvm::Trace::getBlock(unsigned i) const
```

Возвращает результат индексирования BasicBlocks значением i. Проверка допустимости индекса внутри оператора [] зависит от типа BasicBlocks.

AST · строки 49–49

```
49 Возвращает BasicBlocks[i]
```

<a id="sym-1917693"></a>

## llvm::Trace::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 53 · prototype

```
Function * llvm::Trace::getFunction() const
```

Комментарий исходника

```
getFunction - Return this trace's parent function.
```

<a id="sym-1917694"></a>

## llvm::Trace::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 58 · prototype

```
Module * llvm::Trace::getModule() const
```

Комментарий исходника

```
getModule - Return this Module that contains this trace's parent
function.
```

<a id="sym-1917695"></a>

## llvm::Trace::getBlockIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 62 · function

```
int llvm::Trace::getBlockIndex(const BasicBlock * X) const
```

AST · строки 62–67

```
63 Цикл — for (unsigned i = 0, e = BasicBlocks.size(); i != e; ++i)
64   Если (BasicBlocks[i] == X)
65     Возвращает i
66 Возвращает -1
```

<a id="sym-1917696"></a>

## llvm::Trace::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 72 · function

```
bool llvm::Trace::contains(const BasicBlock * X) const
```

AST · строки 72–74

```
73 Возвращает getBlockIndex(X) != -1
```

<a id="sym-1917697"></a>

## llvm::Trace::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 79 · function

```
bool llvm::Trace::dominates(const BasicBlock * B1,const BasicBlock * B2) const
```

AST · строки 79–83

```
80 Объявляет — int B1Idx = getBlockIndex(B1), B2Idx = getBlockIndex(B2);
81 Вызывает assert(B1Idx != -1 && B2Idx != -1 && "Block is not in the trace!")
82 Возвращает B1Idx <= B2Idx
```

<a id="sym-1917698"></a>

## llvm::Trace::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 91 · function

```
iterator llvm::Trace::begin()
```

Возвращает результат BasicBlocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает BasicBlocks.begin()
```

<a id="sym-1917699"></a>

## llvm::Trace::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 92 · function

```
const_iterator llvm::Trace::begin() const
```

Возвращает результат BasicBlocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает BasicBlocks.begin()
```

<a id="sym-1917700"></a>

## llvm::Trace::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 93 · function

```
iterator llvm::Trace::end()
```

Возвращает результат BasicBlocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает BasicBlocks.end()
```

<a id="sym-1917701"></a>

## llvm::Trace::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 94 · function

```
const_iterator llvm::Trace::end() const
```

Возвращает результат BasicBlocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает BasicBlocks.end()
```

<a id="sym-1917702"></a>

## llvm::Trace::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 96 · function

```
reverse_iterator llvm::Trace::rbegin()
```

Возвращает результат BasicBlocks.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает BasicBlocks.rbegin()
```

<a id="sym-1917703"></a>

## llvm::Trace::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 97 · function

```
const_reverse_iterator llvm::Trace::rbegin() const
```

Возвращает результат BasicBlocks.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает BasicBlocks.rbegin()
```

<a id="sym-1917704"></a>

## llvm::Trace::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 98 · function

```
reverse_iterator llvm::Trace::rend()
```

Возвращает результат BasicBlocks.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает BasicBlocks.rend()
```

<a id="sym-1917705"></a>

## llvm::Trace::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 99 · function

```
const_reverse_iterator llvm::Trace::rend() const
```

Возвращает результат BasicBlocks.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает BasicBlocks.rend()
```

<a id="sym-1917706"></a>

## llvm::Trace::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 101 · function

```
unsigned llvm::Trace::size() const
```

Возвращает результат BasicBlocks.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает BasicBlocks.size()
```

<a id="sym-1917707"></a>

## llvm::Trace::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 102 · function

```
bool llvm::Trace::empty() const
```

Возвращает результат BasicBlocks.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает BasicBlocks.empty()
```

<a id="sym-1917708"></a>

## llvm::Trace::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 104 · function

```
iterator llvm::Trace::erase(iterator q)
```

AST · строки 104–104

```
104 Возвращает BasicBlocks.erase (q)
```

<a id="sym-1917709"></a>

## llvm::Trace::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 105 · function

```
iterator llvm::Trace::erase(iterator q1,iterator q2)
```

AST · строки 105–105

```
105 Возвращает BasicBlocks.erase (q1, q2)
```

<a id="sym-1917710"></a>

## llvm::Trace::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 109 · prototype

```
void llvm::Trace::print(raw_ostream & O) const
```

Комментарий исходника

```
print - Write trace to output stream.
```

<a id="sym-1917711"></a>

## llvm::Trace::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Trace.h, строка 114 · prototype

```
void llvm::Trace::dump() const
```

Комментарий исходника

```
dump - Debugger convenience method; writes trace to standard error
output stream.
```

<a id="sym-1917712"></a>

## llvm::computeKnownBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 42 · prototype

```
void llvm::computeKnownBits(Value * V,APInt & KnownZero,APInt & KnownOne,const DataLayout & DL,unsigned Depth=0,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
Determine which bits of V are known to be either zero or one and return
them in the KnownZero/KnownOne bit sets.

This function is defined on values with integer type, values with pointer
type, and vectors of integers.  In the case
where V is a vector, the known zero and known one values are the
same width as the vector element, and the bit is set only if it is true
for all of the elements in the vector.
```

<a id="sym-1917713"></a>

## llvm::computeKnownBitsFromRangeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 49 · prototype

```
void llvm::computeKnownBitsFromRangeMetadata(const MDNode & Ranges,APInt & KnownZero)
```

Комментарий исходника

```
Compute known bits from the range metadata.
\p KnownZero the set of bits that are known to be zero
```

<a id="sym-1917714"></a>

## llvm::haveNoCommonBitsSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 52 · prototype

```
bool llvm::haveNoCommonBitsSet(Value * LHS,Value * RHS,const DataLayout & DL,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
Returns true if LHS and RHS have no common bits set.
```

<a id="sym-1917715"></a>

## llvm::ComputeSignBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 59 · prototype

```
void llvm::ComputeSignBit(Value * V,bool & KnownZero,bool & KnownOne,const DataLayout & DL,unsigned Depth=0,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
ComputeSignBit - Determine whether the sign bit is known to be zero or
one.  Convenience wrapper around computeKnownBits.
```

<a id="sym-1917716"></a>

## llvm::isKnownToBeAPowerOfTwo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 70 · prototype

```
bool llvm::isKnownToBeAPowerOfTwo(Value * V,const DataLayout & DL,bool OrZero=false,unsigned Depth=0,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
isKnownToBeAPowerOfTwo - Return true if the given value is known to have
exactly one bit set when defined. For vectors return true if every
element is known to be a power of two when defined.  Supports values with
integer or pointer type and vectors of integers.  If 'OrZero' is set then
returns true if the given value is either a power of two or zero.
```

<a id="sym-1917717"></a>

## llvm::isKnownNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 80 · prototype

```
bool llvm::isKnownNonZero(Value * V,const DataLayout & DL,unsigned Depth=0,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
isKnownNonZero - Return true if the given value is known to be non-zero
when defined.  For vectors return true if every element is known to be
non-zero when defined.  Supports values with integer or pointer type and
vectors of integers.
```

<a id="sym-1917718"></a>

## llvm::MaskedValueIsZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 94 · prototype

```
bool llvm::MaskedValueIsZero(Value * V,const APInt & Mask,const DataLayout & DL,unsigned Depth=0,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
MaskedValueIsZero - Return true if 'V & Mask' is known to be zero.  We use
this predicate to simplify operations downstream.  Mask is known to be
zero for bits that V cannot have.

This function is defined on values with integer type, values with pointer
type, and vectors of integers.  In the case
where V is a vector, the mask, known zero, and known one values are the
same width as the vector element, and the bit is set only if it is true
for all of the elements in the vector.
```

<a id="sym-1917719"></a>

## llvm::ComputeNumSignBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 107 · prototype

```
unsigned llvm::ComputeNumSignBits(Value * Op,const DataLayout & DL,unsigned Depth=0,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
ComputeNumSignBits - Return the number of times the sign bit of the
register is replicated into the other bits.  We know that at least 1 bit
is always equal to the sign bit (itself), but other cases can give us
information.  For example, immediately after an "ashr X, 2", we know that
the top 3 bits are all equal to each other, so we return 3.

'Op' must have a scalar integer type.
```

<a id="sym-1917720"></a>

## llvm::ComputeMultiple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 117 · prototype

```
bool llvm::ComputeMultiple(Value * V,unsigned Base,Value * & Multiple,bool LookThroughSExt=false,unsigned Depth=0)
```

Комментарий исходника

```
ComputeMultiple - This function computes the integer multiple of Base that
equals V.  If successful, it returns true and returns the multiple in
Multiple.  If unsuccessful, it returns false.  Also, if V can be
simplified to an integer, then the simplified V is returned in Val.  Look
through sext only if LookThroughSExt=true.
```

<a id="sym-1917721"></a>

## llvm::CannotBeNegativeZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 124 · prototype

```
bool llvm::CannotBeNegativeZero(const Value * V,unsigned Depth=0)
```

Комментарий исходника

```
CannotBeNegativeZero - Return true if we can prove that the specified FP
value is never equal to -0.0.
```

<a id="sym-1917722"></a>

## llvm::CannotBeOrderedLessThanZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 129 · prototype

```
bool llvm::CannotBeOrderedLessThanZero(const Value * V,unsigned Depth=0)
```

Комментарий исходника

```
CannotBeOrderedLessThanZero - Return true if we can prove that the
specified FP value is either a NaN or never less than 0.0.
```

<a id="sym-1917723"></a>

## llvm::isBytewiseValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 136 · prototype

```
Value * llvm::isBytewiseValue(Value * V)
```

Комментарий исходника

```
isBytewiseValue - If the specified value can be set by repeating the same
byte in memory, return the i8 value that it is represented with.  This is
true for all i8 values obviously, but is also true for i32 0, i32 -1,
i16 0xF0F0, double 0.0 etc.  If the value can't be handled with a repeated
byte store (e.g. i16 0x1234), return null.
```

<a id="sym-1917724"></a>

## llvm::FindInsertedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 144 · prototype

```
Value * llvm::FindInsertedValue(Value * V,ArrayRef<unsigned> idx_range,Instruction * InsertBefore=nullptr)
```

Комментарий исходника

```
FindInsertedValue - Given an aggregrate and an sequence of indices, see if
the scalar value indexed is already around as a register, for example if
it were inserted directly into the aggregrate.

If InsertBefore is not null, this function will duplicate (modified)
insertvalues when a part of a nested struct is extracted.
```

<a id="sym-1917725"></a>

## llvm::GetPointerBaseWithConstantOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 151 · prototype

```
Value * llvm::GetPointerBaseWithConstantOffset(Value * Ptr,int64_t & Offset,const DataLayout & DL)
```

Комментарий исходника

```
GetPointerBaseWithConstantOffset - Analyze the specified pointer to see if
it can be expressed as a base pointer plus a constant offset.  Return the
base and offset to the caller.
```

<a id="sym-1917726"></a>

## llvm::GetPointerBaseWithConstantOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 154 · function

```
const Value * llvm::GetPointerBaseWithConstantOffset(const Value * Ptr,int64_t & Offset,const DataLayout & DL)
```

AST · строки 154–158

```
156 Возвращает GetPointerBaseWithConstantOffset(const_cast<Value *>(Ptr), Offset, DL)
```

<a id="sym-1917727"></a>

## llvm::getConstantStringInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 166 · prototype

```
bool llvm::getConstantStringInfo(const Value * V,StringRef & Str,uint64_t Offset=0,bool TrimAtNul=true)
```

Комментарий исходника

```
getConstantStringInfo - This function computes the length of a
null-terminated C string pointed to by V.  If successful, it returns true
and returns the string in Str.  If unsuccessful, it returns false.  This
does not include the trailing nul character by default.  If TrimAtNul is
set to false, then this returns any trailing nul characters as well as any
other characters that come after it.
```

<a id="sym-1917728"></a>

## llvm::GetStringLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 171 · prototype

```
uint64_t llvm::GetStringLength(Value * V)
```

Комментарий исходника

```
GetStringLength - If we can compute the length of the string pointed to by
the specified pointer, return 'len+1'.  If we can't, return 0.
```

<a id="sym-1917729"></a>

## llvm::GetUnderlyingObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 178 · prototype

```
Value * llvm::GetUnderlyingObject(Value * V,const DataLayout & DL,unsigned MaxLookup=6)
```

Комментарий исходника

```
GetUnderlyingObject - This method strips off any GEP address adjustments
and pointer casts from the specified value, returning the original object
being addressed.  Note that the returned value has pointer type if the
specified value does.  If the MaxLookup value is non-zero, it limits the
number of instructions to be stripped off.
```

<a id="sym-1917730"></a>

## llvm::GetUnderlyingObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 180 · function

```
const Value * llvm::GetUnderlyingObject(const Value * V,const DataLayout & DL,unsigned MaxLookup=6)
```

AST · строки 180–184

```
183 Возвращает GetUnderlyingObject(const_cast<Value *>(V), DL, MaxLookup)
```

<a id="sym-1917731"></a>

## llvm::GetUnderlyingObjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 214 · prototype

```
void llvm::GetUnderlyingObjects(Value * V,SmallVectorImpl<Value * > & Objects,const DataLayout & DL,LoopInfo * LI=nullptr,unsigned MaxLookup=6)
```

Комментарий исходника

```
\brief This method is similar to GetUnderlyingObject except that it can
look through phi and select instructions and return multiple objects.

If LoopInfo is passed, loop phis are further analyzed.  If a pointer
accesses different objects in each iteration, we don't look through the
phi node. E.g. consider this loop nest:

int **A;
for (i)
for (j) {
A[i][j] = A[i-1][j] * B[j]
}

This is transformed by Load-PRE to stash away A[i] for the next iteration
of the outer loop:

Curr = A[0];          // Prev_0
for (i: 1..N) {
Prev = Curr;        // Prev = PHI (Prev_0, Curr)
Curr = A[i];
for (j: 0..N) {
Curr[j] = Prev[j] * B[j]
}
}

Since A[i] and A[i-1] are independent pointers, getUnderlyingObjects
should not assume that Curr and Prev share the same underlying object thus
it shouldn't look through the phi above.
```

<a id="sym-1917732"></a>

## llvm::onlyUsedByLifetimeMarkers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 220 · prototype

```
bool llvm::onlyUsedByLifetimeMarkers(const Value * V)
```

Комментарий исходника

```
onlyUsedByLifetimeMarkers - Return true if the only users of this pointer
are lifetime markers.
```

<a id="sym-1917733"></a>

## llvm::isDereferenceablePointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 226 · prototype

```
bool llvm::isDereferenceablePointer(const Value * V,const DataLayout & DL,const Instruction * CtxI=nullptr,const DominatorTree * DT=nullptr,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
isDereferenceablePointer - Return true if this is always a dereferenceable
pointer. If the context instruction is specified perform context-sensitive
analysis and return true if the pointer is dereferenceable at the
specified instruction.
```

<a id="sym-1917734"></a>

## llvm::isSafeToSpeculativelyExecute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 255 · prototype

```
bool llvm::isSafeToSpeculativelyExecute(const Value * V,const Instruction * CtxI=nullptr,const DominatorTree * DT=nullptr,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
isSafeToSpeculativelyExecute - Return true if the instruction does not
have any effects besides calculating the result and does not have
undefined behavior.

This method never returns true for an instruction that returns true for
mayHaveSideEffects; however, this method also does some other checks in
addition. It checks for undefined behavior, like dividing by zero or
loading from an invalid pointer (but not for undefined results, like a
shift with a shift amount larger than the width of the result). It checks
for malloc and alloca because speculatively executing them might cause a
memory leak. It also returns false for instructions related to control
flow, specifically terminators and PHI nodes.

If the CtxI is specified this method performs context-sensitive analysis
and returns true if it is safe to execute the instruction immediately
before the CtxI.

If the CtxI is NOT specified this method only looks at the instruction
itself and its operands, so if this method returns true, it is safe to
move the instruction as long as the correct dominance relationships for
the operands and users hold.

This method can return true for instructions that read memory;
for such instructions, moving them may change the resulting value.
```

<a id="sym-1917735"></a>

## llvm::isKnownNonNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 263 · prototype

```
bool llvm::isKnownNonNull(const Value * V,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
isKnownNonNull - Return true if this pointer couldn't possibly be null by
its definition.  This returns true for allocas, non-extern-weak globals
and byval arguments.
```

<a id="sym-1917736"></a>

## llvm::isKnownNonNullAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 269 · prototype

```
bool llvm::isKnownNonNullAt(const Value * V,const Instruction * CtxI=nullptr,const DominatorTree * DT=nullptr,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
isKnownNonNullAt - Return true if this pointer couldn't possibly be null.
If the context instruction is specified perform context-sensitive analysis
and return true if the pointer couldn't possibly be null at the specified
instruction.
```

<a id="sym-1917737"></a>

## llvm::isValidAssumeForContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 277 · prototype

```
bool llvm::isValidAssumeForContext(const Instruction * I,const Instruction * CxtI,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
Return true if it is valid to use the assumptions provided by an
assume intrinsic, I, at the point in the control-flow identified by the
context instruction, CxtI.
```

<a id="sym-1917738"></a>

## llvm::computeOverflowForUnsignedMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 281 · prototype

```
OverflowResult llvm::computeOverflowForUnsignedMul(Value * LHS,Value * RHS,const DataLayout & DL,AssumptionCache * AC,const Instruction * CxtI,const DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917739"></a>

## llvm::computeOverflowForUnsignedAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 286 · prototype

```
OverflowResult llvm::computeOverflowForUnsignedAdd(Value * LHS,Value * RHS,const DataLayout & DL,AssumptionCache * AC,const Instruction * CxtI,const DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917740"></a>

## llvm::matchSelectPattern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ValueTracking.h, строка 317 · prototype

```
SelectPatternFlavor llvm::matchSelectPattern(Value * V,Value * & LHS,Value * & RHS,Instruction::CastOps * CastOp=nullptr)
```

Комментарий исходника

```
Pattern match integer [SU]MIN, [SU]MAX and ABS idioms, returning the kind
and providing the out parameter results if we successfully match.

If CastOp is not nullptr, also match MIN/MAX idioms where the type does
not match that of the original select. If this is the case, the cast
operation (one of Trunc,SExt,Zext) that must be done to transform the
type of LHS and RHS into the type of V is returned in CastOp.

For example:
%1 = icmp slt i32 %a, i32 4
%2 = sext i32 %a to i64
%3 = select i1 %1, i64 %2, i64 4

-> LHS = %a, RHS = i32 4, *CastOp = Instruction::SExt
```

<a id="sym-1917741"></a>

## llvm::isTriviallyVectorizable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 33 · prototype

```
bool llvm::isTriviallyVectorizable(Intrinsic::ID ID)
```

Комментарий исходника

```
\brief Identify if the intrinsic is trivially vectorizable.
This method returns true if the intrinsic's argument types are all
scalars for the scalar form of the intrinsic and all vectors for
the vector form of the intrinsic.
```

<a id="sym-1917742"></a>

## llvm::hasVectorInstrinsicScalarOpd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 37 · prototype

```
bool llvm::hasVectorInstrinsicScalarOpd(Intrinsic::ID ID,unsigned ScalarOpdIdx)
```

Комментарий исходника

```
\brief Identifies if the intrinsic has a scalar operand. It checks for
ctlz,cttz and powi special intrinsics whose argument is scalar.
```

<a id="sym-1917743"></a>

## llvm::checkUnaryFloatSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 44 · prototype

```
Intrinsic::ID llvm::checkUnaryFloatSignature(const CallInst & I,Intrinsic::ID ValidIntrinsicID)
```

Комментарий исходника

```
\brief Identify if call has a unary float signature
It returns input intrinsic ID if call has a single argument,
argument type and call instruction type should be floating
point type and call should only reads memory.
else return not_intrinsic.
```

<a id="sym-1917744"></a>

## llvm::checkBinaryFloatSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 52 · prototype

```
Intrinsic::ID llvm::checkBinaryFloatSignature(const CallInst & I,Intrinsic::ID ValidIntrinsicID)
```

Комментарий исходника

```
\brief Identify if call has a binary float signature
It returns input intrinsic ID if call has two arguments,
arguments type and call instruction type should be floating
point type and call should only reads memory.
else return not_intrinsic.
```

<a id="sym-1917745"></a>

## llvm::getIntrinsicIDForCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 58 · prototype

```
Intrinsic::ID llvm::getIntrinsicIDForCall(CallInst * CI,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
\brief Returns intrinsic ID for call.
For the input call instruction it finds mapping intrinsic and returns
its intrinsic ID, in case it does not found it return not_intrinsic.
```

<a id="sym-1917746"></a>

## llvm::getGEPInductionOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 63 · prototype

```
unsigned llvm::getGEPInductionOperand(const GetElementPtrInst * Gep)
```

Комментарий исходника

```
\brief Find the operand of the GEP that should be checked for consecutive
stores. This ignores trailing indices that have no effect on the final
pointer.
```

<a id="sym-1917747"></a>

## llvm::stripGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 68 · prototype

```
Value * llvm::stripGetElementPtr(Value * Ptr,ScalarEvolution * SE,Loop * Lp)
```

Комментарий исходника

```
\brief If the argument is a GEP, then returns the operand identified by
getGEPInductionOperand. However, if there is some other non-loop-invariant
operand, it returns that instead.
```

<a id="sym-1917748"></a>

## llvm::getUniqueCastUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 71 · prototype

```
Value * llvm::getUniqueCastUse(Value * Ptr,Loop * Lp,Type * Ty)
```

Комментарий исходника

```
\brief If a value has only one user that is a CastInst, return it.
```

<a id="sym-1917749"></a>

## llvm::getStrideFromPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 75 · prototype

```
Value * llvm::getStrideFromPointer(Value * Ptr,ScalarEvolution * SE,Loop * Lp)
```

Комментарий исходника

```
\brief Get the stride of a pointer access in a loop. Looks for symbolic
strides "a[i*stride]". Returns the symbolic stride, or null otherwise.
```

<a id="sym-1917750"></a>

## llvm::findScalarElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/VectorUtils.h, строка 80 · prototype

```
Value * llvm::findScalarElement(Value * V,unsigned EltNo)
```

Комментарий исходника

```
\brief Given a vector and an element number, see if the scalar value is
already around as a register, for example if it were inserted then extracted
from the vector.
```

<a id="sym-1917751"></a>

## llvm::parseAssemblyFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/AsmParser/Parser.h, строка 37 · prototype

```
std::unique_ptr<Module> llvm::parseAssemblyFile(StringRef Filename,SMDiagnostic & Error,LLVMContext & Context,SlotMapping * Slots=nullptr)
```

Комментарий исходника

```
This function is the main interface to the LLVM Assembly Parser. It parses
an ASCII file that (presumably) contains LLVM Assembly code. It returns a
Module (intermediate representation) with the corresponding features. Note
that this does not verify that the generated Module is valid, so you should
run the verifier after parsing the file to check that it is okay.
\brief Parse LLVM Assembly from a file
\param Filename The name of the file to parse
\param Error Error result info.
\param Context Context in which to allocate globals info.
\param Slots The optional slot mapping that will be initialized during
parsing.
```

<a id="sym-1917752"></a>

## llvm::parseAssemblyString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/AsmParser/Parser.h, строка 53 · prototype

```
std::unique_ptr<Module> llvm::parseAssemblyString(StringRef AsmString,SMDiagnostic & Error,LLVMContext & Context,SlotMapping * Slots=nullptr)
```

Комментарий исходника

```
The function is a secondary interface to the LLVM Assembly Parser. It parses
an ASCII string that (presumably) contains LLVM Assembly code. It returns a
Module (intermediate representation) with the corresponding features. Note
that this does not verify that the generated Module is valid, so you should
run the verifier after parsing the file to check that it is okay.
\brief Parse LLVM Assembly from a string
\param AsmString The string containing assembly
\param Error Error result info.
\param Context Context in which to allocate globals info.
\param Slots The optional slot mapping that will be initialized during
parsing.
```

<a id="sym-1917753"></a>

## llvm::parseAssembly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/AsmParser/Parser.h, строка 64 · prototype

```
std::unique_ptr<Module> llvm::parseAssembly(MemoryBufferRef F,SMDiagnostic & Err,LLVMContext & Context,SlotMapping * Slots=nullptr)
```

Комментарий исходника

```
parseAssemblyFile and parseAssemblyString are wrappers around this function.
\brief Parse LLVM Assembly from a MemoryBuffer.
\param F The MemoryBuffer containing assembly
\param Err Error result info.
\param Slots The optional slot mapping that will be initialized during
parsing.
```

<a id="sym-1917754"></a>

## llvm::parseAssemblyInto

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/AsmParser/Parser.h, строка 79 · prototype

```
bool llvm::parseAssemblyInto(MemoryBufferRef F,Module & M,SMDiagnostic & Err,SlotMapping * Slots=nullptr)
```

Комментарий исходника

```
This function is the low-level interface to the LLVM Assembly Parser.
This is kept as an independent function instead of being inlined into
parseAssembly for the convenience of interactive users that want to add
recently parsed bits to an existing module.

\param F The MemoryBuffer containing assembly
\param M The module to add data to.
\param Err Error result info.
\param Slots The optional slot mapping that will be initialized during
parsing.
\return true on error.
```

<a id="sym-1917755"></a>

## llvm::BitCodeAbbrevOp::BitCodeAbbrevOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 100 · function

```
llvm::BitCodeAbbrevOp::BitCodeAbbrevOp(uint64_t V)
```

AST · строки 100–100

```
100 Инициализирует — : Val(V), IsLiteral(true)
100 Пустое тело функции.
```

<a id="sym-1917756"></a>

## llvm::BitCodeAbbrevOp::BitCodeAbbrevOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 101 · function

```
llvm::BitCodeAbbrevOp::BitCodeAbbrevOp(Encoding E,uint64_t Data=0)
```

AST · строки 101–102

```
102 Инициализирует — : Val(Data), IsLiteral(false), Enc(E)
102 Пустое тело функции.
```

<a id="sym-1917757"></a>

## llvm::BitCodeAbbrevOp::isLiteral

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 104 · function

```
bool llvm::BitCodeAbbrevOp::isLiteral() const
```

AST · строки 104–104

```
104 Возвращает IsLiteral
```

<a id="sym-1917758"></a>

## llvm::BitCodeAbbrevOp::isEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 105 · function

```
bool llvm::BitCodeAbbrevOp::isEncoding() const
```

Возвращает результат применения оператора ! к IsLiteral.

AST · строки 105–105

```
105 Возвращает !IsLiteral
```

<a id="sym-1917759"></a>

## llvm::BitCodeAbbrevOp::getLiteralValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 108 · function

```
uint64_t llvm::BitCodeAbbrevOp::getLiteralValue() const
```

AST · строки 108–108

```
108 Вызывает assert(isLiteral())
108 Возвращает Val
```

<a id="sym-1917760"></a>

## llvm::BitCodeAbbrevOp::getEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 111 · function

```
Encoding llvm::BitCodeAbbrevOp::getEncoding() const
```

AST · строки 111–111

```
111 Вызывает assert(isEncoding())
111 Возвращает (Encoding)Enc
```

<a id="sym-1917761"></a>

## llvm::BitCodeAbbrevOp::getEncodingData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 112 · function

```
uint64_t llvm::BitCodeAbbrevOp::getEncodingData() const
```

AST · строки 112–115

```
113 Вызывает assert(isEncoding() && hasEncodingData())
114 Возвращает Val
```

<a id="sym-1917762"></a>

## llvm::BitCodeAbbrevOp::hasEncodingData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 117 · function

```
bool llvm::BitCodeAbbrevOp::hasEncodingData() const
```

AST · строки 117–117

```
117 Возвращает hasEncodingData(getEncoding())
```

<a id="sym-1917763"></a>

## llvm::BitCodeAbbrevOp::hasEncodingData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 118 · function

```
bool llvm::BitCodeAbbrevOp::hasEncodingData(Encoding E)
```

AST · строки 118–129

```
119 Выбор ветви — switch (E)
120   Ветка Fixed
121   Ветка VBR
122     Возвращает true
123   Ветка Array
124   Ветка Char6
125   Ветка Blob
126     Возвращает false
128 Вызывает report_fatal_error("Invalid encoding")
```

<a id="sym-1917764"></a>

## llvm::BitCodeAbbrevOp::isChar6

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 132 · function

```
bool llvm::BitCodeAbbrevOp::isChar6(char C)
```

AST · строки 132–138

```
133 Если (C >= 'a' && C <= 'z')
133   Возвращает true
134 Если (C >= 'A' && C <= 'Z')
134   Возвращает true
135 Если (C >= '0' && C <= '9')
135   Возвращает true
136 Если (C == '.' || C == '_')
136   Возвращает true
137 Возвращает false
```

<a id="sym-1917765"></a>

## llvm::BitCodeAbbrevOp::EncodeChar6

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 139 · function

```
unsigned llvm::BitCodeAbbrevOp::EncodeChar6(char C)
```

AST · строки 139–146

```
140 Если (C >= 'a' && C <= 'z')
140   Возвращает C-'a'
141 Если (C >= 'A' && C <= 'Z')
141   Возвращает C-'A'+26
142 Если (C >= '0' && C <= '9')
142   Возвращает C-'0'+26+26
143 Если (C == '.')
143   Возвращает 62
144 Если (C == '_')
144   Возвращает 63
145 Вызывает llvm_unreachable("Not a value Char6 character!")
```

<a id="sym-1917766"></a>

## llvm::BitCodeAbbrevOp::DecodeChar6

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 148 · function

```
char llvm::BitCodeAbbrevOp::DecodeChar6(unsigned V)
```

AST · строки 148–156

```
149 Вызывает assert((V & ~63) == 0 && "Not a Char6 encoded character!")
150 Если (V < 26)
150   Возвращает V+'a'
151 Если (V < 26+26)
151   Возвращает V-26+'A'
152 Если (V < 26+26+10)
152   Возвращает V-26-26+'0'
153 Если (V == 62)
153   Возвращает '.'
154 Если (V == 63)
154   Возвращает '_'
155 Вызывает llvm_unreachable("Not a value Char6 character!")
```

<a id="sym-1917767"></a>

## llvm::BitCodeAbbrev::~BitCodeAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 168 · prototype

```
llvm::BitCodeAbbrev::~BitCodeAbbrev()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1917768"></a>

## llvm::BitCodeAbbrev::getNumOperandInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 172 · function

```
unsigned llvm::BitCodeAbbrev::getNumOperandInfos() const
```

AST · строки 172–174

```
173 Возвращает static_cast<unsigned>(OperandList.size())
```

<a id="sym-1917769"></a>

## llvm::BitCodeAbbrev::getOperandInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 175 · function

```
const BitCodeAbbrevOp & llvm::BitCodeAbbrev::getOperandInfo(unsigned N) const
```

Возвращает результат индексирования OperandList значением N. Проверка допустимости индекса внутри оператора [] зависит от типа OperandList.

Границы Ctags · строки 175–177

```
176 Возвращает OperandList[N]
```

<a id="sym-1917770"></a>

## llvm::BitCodeAbbrev::Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitCodes.h, строка 179 · function

```
void llvm::BitCodeAbbrev::Add(const BitCodeAbbrevOp & OpInfo)
```

Передаёт управление OperandList.push_back с аргументами OpInfo. Сам вызов записан как отдельная инструкция.

AST · строки 179–181

```
180 Вызывает OperandList.push_back(OpInfo)
```

<a id="sym-1917771"></a>

## llvm::createBitcodeWriterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitcodeWriterPass.h, строка 32 · prototype

```
ModulePass * llvm::createBitcodeWriterPass(raw_ostream & Str,bool ShouldPreserveUseListOrder=false)
```

Комментарий исходника

```
\brief Create and return a pass that writes the module to the specified
ostream. Note that this pass is designed for use with the legacy pass
manager.

If \c ShouldPreserveUseListOrder, encode use-list order so it can be
reproduced when deserialized.
```

<a id="sym-1917772"></a>

## llvm::BitcodeWriterPass::BitcodeWriterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitcodeWriterPass.h, строка 48 · function

```
llvm::BitcodeWriterPass::BitcodeWriterPass(raw_ostream & OS,bool ShouldPreserveUseListOrder=false)
```

AST · строки 48–50

```
50 Инициализирует — : OS(OS), ShouldPreserveUseListOrder(ShouldPreserveUseListOrder)
50 Пустое тело функции.
```

<a id="sym-1917773"></a>

## llvm::BitcodeWriterPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitcodeWriterPass.h, строка 54 · prototype

```
PreservedAnalyses llvm::BitcodeWriterPass::run(Module & M)
```

Комментарий исходника

```
\brief Run the bitcode writer pass, and output the module to the selected
output stream.
```

<a id="sym-1917774"></a>

## llvm::BitcodeWriterPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitcodeWriterPass.h, строка 56 · function

```
StringRef llvm::BitcodeWriterPass::name()
```

AST · строки 56–56

```
56 Возвращает "BitcodeWriterPass"
```

<a id="sym-1917775"></a>

## llvm::BitstreamUseTracker::extendRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 40 · prototype

```
ExtendResult llvm::BitstreamUseTracker::extendRange(UseRange & R,UseRange & NewRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917776"></a>

## llvm::BitstreamUseTracker::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 41 · prototype

```
bool llvm::BitstreamUseTracker::contains(const UseRange & UR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917777"></a>

## llvm::BitstreamUseTracker::considerMergeRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 42 · prototype

```
bool llvm::BitstreamUseTracker::considerMergeRight(size_t idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917778"></a>

## llvm::BitstreamUseTracker::AutoTrack::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 47 · function

```
void llvm::BitstreamUseTracker::AutoTrack::end(uint64_t end)
```

Передаёт управление BitstreamUseTracker::track с аргументами BT, begin, end. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает BitstreamUseTracker::track(BT, begin, end)
```

<a id="sym-1917779"></a>

## llvm::BitstreamUseTracker::start

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 51 · function

```
AutoTrack llvm::BitstreamUseTracker::start(BitstreamUseTracker * BT,uint64_t begin)
```

AST · строки 51–53

```
52 Объявляет — AutoTrack AT;
52 Записывает в AT.BT значение BT
52 Записывает в AT.begin значение begin
52 Возвращает AT
```

<a id="sym-1917780"></a>

## llvm::BitstreamUseTracker::ScopeTrack::~ScopeTrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 58 · prototype

```
llvm::BitstreamUseTracker::ScopeTrack::~ScopeTrack()
```

[Разбор связанной реализации](symbols-1918.md#sym-1917837)

<a id="sym-1917781"></a>

## llvm::BitstreamUseTracker::scope_track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 60 · prototype

```
ScopeTrack llvm::BitstreamUseTracker::scope_track(BitstreamCursor * BC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917782"></a>

## llvm::BitstreamUseTracker::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 61 · prototype

```
void llvm::BitstreamUseTracker::track(BitstreamUseTracker * BT,uint64_t begin,uint64_t end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917783"></a>

## llvm::BitstreamUseTracker::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 62 · prototype

```
void llvm::BitstreamUseTracker::insert(uint64_t begin,uint64_t end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917784"></a>

## llvm::BitstreamUseTracker::isDense

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 63 · prototype

```
bool llvm::BitstreamUseTracker::isDense(uint64_t endBitoffset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917785"></a>

## llvm::BitstreamReader::BitstreamReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 91 · prototype

```
llvm::BitstreamReader::BitstreamReader(const BitstreamReader &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1917786"></a>

## llvm::BitstreamReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 92 · prototype

```
void llvm::BitstreamReader::operator =(const BitstreamReader &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1917787"></a>

## llvm::BitstreamReader::BitstreamReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 94 · function

```
llvm::BitstreamReader::BitstreamReader()
```

AST · строки 94–95

```
94 Инициализирует — : IgnoreBlockInfoNames(true)
94 Пустое тело функции.
```

<a id="sym-1917788"></a>

## llvm::BitstreamReader::BitstreamReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 97 · function

```
llvm::BitstreamReader::BitstreamReader(const unsigned char * Start,const unsigned char * End)
```

AST · строки 97–100

```
98 Инициализирует — : IgnoreBlockInfoNames(true)
99 Вызывает init(Start, End)
```

<a id="sym-1917789"></a>

## llvm::BitstreamReader::BitstreamReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 104 · function

```
llvm::BitstreamReader::BitstreamReader(std::unique_ptr<MemoryObject> BitcodeBytes)
```

AST · строки 104–105

```
105 Инициализирует — : BitcodeBytes(std::move(BitcodeBytes)), IgnoreBlockInfoNames(true)
105 Пустое тело функции.
```

<a id="sym-1917790"></a>

## llvm::BitstreamReader::BitstreamReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 107 · function

```
llvm::BitstreamReader::BitstreamReader(BitstreamReader && Other)
```

AST · строки 107–109

```
108 Записывает в *this значение std::move(Other)
```

<a id="sym-1917791"></a>

## llvm::BitstreamReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 111 · function

```
BitstreamReader & llvm::BitstreamReader::operator =(BitstreamReader && Other)
```

Границы Ctags · строки 111–117

```
112 Записывает в BitcodeBytes значение std::move(Other.BitcodeBytes)
114 Вызывает std::swap(BlockInfoRecords, Other.BlockInfoRecords)
115 Записывает в IgnoreBlockInfoNames значение Other.IgnoreBlockInfoNames
116 Возвращает *this
```

<a id="sym-1917792"></a>

## llvm::BitstreamReader::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 119 · function

```
void llvm::BitstreamReader::init(const unsigned char * Start,const unsigned char * End)
```

AST · строки 119–122

```
120 Вызывает assert(((End-Start) & 3) == 0 &&"Bitcode stream not a multiple of 4 bytes")
121 Вызывает BitcodeBytes.reset(getNonStreamedMemoryObject(Start, End))
```

<a id="sym-1917793"></a>

## llvm::BitstreamReader::getBitcodeBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 124 · function

```
MemoryObject & llvm::BitstreamReader::getBitcodeBytes()
```

Границы Ctags · строки 124–124

```
124 Возвращает *BitcodeBytes
```

<a id="sym-1917794"></a>

## llvm::BitstreamReader::CollectBlockInfoNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 127 · function

```
void llvm::BitstreamReader::CollectBlockInfoNames()
```

Выполняет присваивание IgnoreBlockInfoNames из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в IgnoreBlockInfoNames значение false
```

<a id="sym-1917795"></a>

## llvm::BitstreamReader::isIgnoringBlockInfoNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 128 · function

```
bool llvm::BitstreamReader::isIgnoringBlockInfoNames()
```

AST · строки 128–128

```
128 Возвращает IgnoreBlockInfoNames
```

<a id="sym-1917796"></a>

## llvm::BitstreamReader::hasBlockInfoRecords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 137 · function

```
bool llvm::BitstreamReader::hasBlockInfoRecords() const
```

AST · строки 137–137

```
137 Возвращает !BlockInfoRecords.empty()
```

<a id="sym-1917797"></a>

## llvm::BitstreamReader::getBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 141 · function

```
const BlockInfo * llvm::BitstreamReader::getBlockInfo(unsigned BlockID) const
```

AST · строки 141–151

```
143 Если (!BlockInfoRecords.empty() && BlockInfoRecords.back().BlockID == BlockID)
144   Возвращает &BlockInfoRecords.back()
146 Цикл — for (unsigned i = 0, e = static_cast<unsigned>(BlockInfoRecords.size()); i != e; ++i)
148   Если (BlockInfoRecords[i].BlockID == BlockID)
149     Возвращает &BlockInfoRecords[i]
150 Возвращает nullptr
```

<a id="sym-1917798"></a>

## llvm::BitstreamReader::getOrCreateBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 153 · function

```
BlockInfo & llvm::BitstreamReader::getOrCreateBlockInfo(unsigned BlockID)
```

Границы Ctags · строки 153–161

```
154 Если (const BlockInfo *BI = getBlockInfo(BlockID))
155   Возвращает *const_cast<BlockInfo*>(BI)
158 Вызывает BlockInfoRecords.emplace_back()
159 Записывает в BlockInfoRecords.back().BlockID значение BlockID
160 Возвращает BlockInfoRecords.back()
```

<a id="sym-1917799"></a>

## llvm::BitstreamReader::takeBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 167 · function

```
void llvm::BitstreamReader::takeBlockInfo(BitstreamReader && Other)
```

AST · строки 167–170

```
168 Вызывает assert(!hasBlockInfoRecords())
169 Записывает в BlockInfoRecords значение std::move(Other.BlockInfoRecords)
```

<a id="sym-1917800"></a>

## llvm::BitstreamEntry::getError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 186 · function

```
BitstreamEntry llvm::BitstreamEntry::getError()
```

AST · строки 186–188

```
187 Объявляет — BitstreamEntry E;
187 Записывает в E.Kind значение Error
187 Возвращает E
```

<a id="sym-1917801"></a>

## llvm::BitstreamEntry::getEndBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 189 · function

```
BitstreamEntry llvm::BitstreamEntry::getEndBlock()
```

AST · строки 189–191

```
190 Объявляет — BitstreamEntry E;
190 Записывает в E.Kind значение EndBlock
190 Возвращает E
```

<a id="sym-1917802"></a>

## llvm::BitstreamEntry::getSubBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 192 · function

```
BitstreamEntry llvm::BitstreamEntry::getSubBlock(unsigned ID)
```

AST · строки 192–194

```
193 Объявляет — BitstreamEntry E;
193 Записывает в E.Kind значение SubBlock
193 Записывает в E.ID значение ID
193 Возвращает E
```

<a id="sym-1917803"></a>

## llvm::BitstreamEntry::getRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 195 · function

```
BitstreamEntry llvm::BitstreamEntry::getRecord(unsigned AbbrevID)
```

AST · строки 195–197

```
196 Объявляет — BitstreamEntry E;
196 Записывает в E.Kind значение Record
196 Записывает в E.ID значение AbbrevID
196 Возвращает E
```

<a id="sym-1917804"></a>

## llvm::BitstreamCursor::Block::Block

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 235 · function

```
llvm::BitstreamCursor::Block::Block(unsigned PCS)
```

AST · строки 235–235

```
235 Инициализирует — : PrevCodeSize(PCS)
235 Пустое тело функции.
```

<a id="sym-1917805"></a>

## llvm::BitstreamCursor::AddRecordElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 241 · prototype

```
void llvm::BitstreamCursor::AddRecordElements(BitCodeAbbrevOp::Encoding enc,uint64_t encData,unsigned NumElts,SmallVectorImpl<T> & Vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917806"></a>

## llvm::BitstreamCursor::BitstreamCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 246 · function

```
llvm::BitstreamCursor::BitstreamCursor()
```

Передаёт управление init с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 246–246

```
246 Вызывает init(nullptr)
```

<a id="sym-1917807"></a>

## llvm::BitstreamCursor::BitstreamCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 248 · function

```
llvm::BitstreamCursor::BitstreamCursor(BitstreamReader & R)
```

Передаёт управление init с аргументами &R. Сам вызов записан как отдельная инструкция.

AST · строки 248–248

```
248 Вызывает init(&R)
```

<a id="sym-1917808"></a>

## llvm::BitstreamCursor::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 250 · function

```
void llvm::BitstreamCursor::init(BitstreamReader * R)
```

AST · строки 250–258

```
251 Вызывает freeState()
253 Записывает в BitStream значение R
254 Записывает в NextChar значение 0
255 Записывает в Size значение 0
256 Записывает в BitsInCurWord значение 0
257 Записывает в CurCodeSize значение 2
```

<a id="sym-1917809"></a>

## llvm::BitstreamCursor::freeState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 260 · prototype

```
void llvm::BitstreamCursor::freeState()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 251](symbols-1918.md#sym-1917808)

<a id="sym-1917810"></a>

## llvm::BitstreamCursor::canSkipToPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 262 · function

```
bool llvm::BitstreamCursor::canSkipToPos(size_t pos) const
```

AST · строки 262–266

```
264 Возвращает pos == 0 || BitStream->getBitcodeBytes().isValidAddress( static_cast<uint64_t>(pos - 1))
```

<a id="sym-1917811"></a>

## llvm::BitstreamCursor::AtEndOfStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 268 · function

```
bool llvm::BitstreamCursor::AtEndOfStream()
```

AST · строки 268–275

```
269 Если (BitsInCurWord != 0)
270   Возвращает false
271 Если (Size != 0)
272   Возвращает Size == NextChar
273 Вызывает fillCurWord()
274 Возвращает BitsInCurWord == 0
```

<a id="sym-1917812"></a>

## llvm::BitstreamCursor::getAbbrevIDWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 278 · function

```
unsigned llvm::BitstreamCursor::getAbbrevIDWidth() const
```

AST · строки 278–278

```
278 Возвращает CurCodeSize
```

<a id="sym-1917813"></a>

## llvm::BitstreamCursor::GetCurrentBitNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 281 · function

```
uint64_t llvm::BitstreamCursor::GetCurrentBitNo() const
```

AST · строки 281–283

```
282 Возвращает NextChar*CHAR_BIT - BitsInCurWord
```

<a id="sym-1917814"></a>

## llvm::BitstreamCursor::getBitStreamReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 285 · function

```
BitstreamReader * llvm::BitstreamCursor::getBitStreamReader()
```

AST · строки 285–287

```
286 Возвращает BitStream
```

<a id="sym-1917815"></a>

## llvm::BitstreamCursor::getBitStreamReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 288 · function

```
const BitstreamReader * llvm::BitstreamCursor::getBitStreamReader() const
```

AST · строки 288–290

```
289 Возвращает BitStream
```

<a id="sym-1917816"></a>

## llvm::BitstreamCursor::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 304 · function

```
BitstreamEntry llvm::BitstreamCursor::advance(unsigned Flags=0)
```

AST · строки 304–327

```
305 Цикл с условием — while (1)
306   Объявляет — unsigned Code = ReadCode();
307   Если (Code == bitc::END_BLOCK)
309     Если (!(Flags & AF_DontPopBlockAtEnd) && ReadBlockEnd())
310       Возвращает BitstreamEntry::getError()
311     Возвращает BitstreamEntry::getEndBlock()
314   Если (Code == bitc::ENTER_SUBBLOCK)
315     Возвращает BitstreamEntry::getSubBlock(ReadSubBlockID())
317   Если (Code == bitc::DEFINE_ABBREV && !(Flags & AF_DontAutoprocessAbbrevs))
321     Вызывает ReadAbbrevRecord()
322     Переходит к следующей итерации — continue;
325   Возвращает BitstreamEntry::getRecord(Code)
```

<a id="sym-1917817"></a>

## llvm::BitstreamCursor::advanceSkippingSubblocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 331 · function

```
BitstreamEntry llvm::BitstreamCursor::advanceSkippingSubblocks(unsigned Flags=0,unsigned * pCount=nullptr)
```

AST · строки 331–343

```
332 Цикл с условием — while (1)
334   Объявляет — BitstreamEntry Entry = advance(Flags);
335   Если (Entry.Kind != BitstreamEntry::SubBlock)
336     Возвращает Entry
339   Если (pCount)
339     Обновляет *pCount операцией += с 1
340   Если (SkipBlock())
341     Возвращает BitstreamEntry::getError()
```

<a id="sym-1917818"></a>

## llvm::BitstreamCursor::JumpToBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 346 · function

```
void llvm::BitstreamCursor::JumpToBit(uint64_t BitNo)
```

AST · строки 346–358

```
347 Объявляет — size_t ByteNo = size_t(BitNo/8) & ~(sizeof(word_t)-1);
348 Объявляет — unsigned WordBitNo = unsigned(BitNo & (sizeof(word_t)*8-1));
349 Вызывает assert(canSkipToPos(ByteNo) && "Invalid location")
352 Записывает в NextChar значение ByteNo
353 Записывает в BitsInCurWord значение 0
356 Если (WordBitNo)
357   Вызывает Read(WordBitNo)
```

<a id="sym-1917819"></a>

## llvm::BitstreamCursor::fillCurWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 360 · function

```
void llvm::BitstreamCursor::fillCurWord()
```

AST · строки 360–381

```
361 Если (Size != 0 && NextChar >= Size)
362   Вызывает report_fatal_error("Unexpected end of file")
365 Объявляет — uint8_t Array[sizeof(word_t)] = {0};
367 Объявляет — uint64_t BytesRead = BitStream->getBitcodeBytes().readBytes(Array, sizeof(Array), NextChar);
371 Если (BytesRead == 0)
372   Записывает в Size значение NextChar
373   Завершает вызов без значения
376 Записывает в CurWord значение support::endian::read<word_t, support::little, support::unaligned>( Array)
379 Обновляет NextChar операцией += с BytesRead
380 Записывает в BitsInCurWord значение BytesRead * 8
```

<a id="sym-1917820"></a>

## llvm::BitstreamCursor::Read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 383 · function

```
word_t llvm::BitstreamCursor::Read(unsigned NumBits)
```

AST · строки 383–422

```
384 Объявляет — static const unsigned BitsInWord = MaxChunkSize;
386 Вызывает assert(NumBits && NumBits <= BitsInWord && "Cannot return zero or more than BitsInWord bits!")
389 Объявляет — static const unsigned Mask = sizeof(word_t) > 4 ? 0x3f : 0x1f;
392 Объявляет — auto T = BitstreamUseTracker::scope_track(this);
393 Если (BitsInCurWord >= NumBits)
394   Объявляет — word_t R = CurWord & (~word_t(0) >> (BitsInWord - NumBits));
397   Обновляет CurWord операцией >>= с (NumBits & Mask)
399   Обновляет BitsInCurWord операцией -= с NumBits
400   Возвращает R
403 Объявляет — word_t R = BitsInCurWord ? CurWord : 0;
404 Объявляет — unsigned BitsLeft = NumBits - BitsInCurWord;
406 Вызывает fillCurWord()
409 Если (BitsLeft > BitsInCurWord)
410   Возвращает 0
412 Объявляет — word_t R2 = CurWord & (~word_t(0) >> (BitsInWord - BitsLeft));
415 Обновляет CurWord операцией >>= с (BitsLeft & Mask)
417 Обновляет BitsInCurWord операцией -= с BitsLeft
419 Обновляет R операцией |= с R2 << (NumBits - BitsLeft)
421 Возвращает R
```

<a id="sym-1917821"></a>

## llvm::BitstreamCursor::ReadVBR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 424 · function

```
uint32_t llvm::BitstreamCursor::ReadVBR(unsigned NumBits)
```

AST · строки 424–440

```
425 Объявляет — uint32_t Piece = Read(NumBits);
426 Если ((Piece & (1U << (NumBits-1))) == 0)
427   Возвращает Piece
429 Объявляет — uint32_t Result = 0;
430 Объявляет — unsigned NextBit = 0;
431 Цикл с условием — while (1)
432   Обновляет Result операцией |= с (Piece & ((1U << (NumBits-1))-1)) << NextBit
434   Если ((Piece & (1U << (NumBits-1))) == 0)
435     Возвращает Result
437   Обновляет NextBit операцией += с NumBits-1
438   Записывает в Piece значение Read(NumBits)
```

<a id="sym-1917822"></a>

## llvm::BitstreamCursor::ReadVBR64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 444 · function

```
uint64_t llvm::BitstreamCursor::ReadVBR64(unsigned NumBits)
```

AST · строки 444–460

```
445 Объявляет — uint32_t Piece = Read(NumBits);
446 Если ((Piece & (1U << (NumBits-1))) == 0)
447   Возвращает uint64_t(Piece)
449 Объявляет — uint64_t Result = 0;
450 Объявляет — unsigned NextBit = 0;
451 Цикл с условием — while (1)
452   Обновляет Result операцией |= с uint64_t(Piece & ((1U << (NumBits-1))-1)) << NextBit
454   Если ((Piece & (1U << (NumBits-1))) == 0)
455     Возвращает Result
457   Обновляет NextBit операцией += с NumBits-1
458   Записывает в Piece значение Read(NumBits)
```

<a id="sym-1917823"></a>

## llvm::BitstreamCursor::SkipToFourByteBoundary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 463 · function

```
void llvm::BitstreamCursor::SkipToFourByteBoundary()
```

AST · строки 463–475

```
466 Объявляет — auto T = BitstreamUseTracker::scope_track(this);
467 Если (sizeof(word_t) > 4 && BitsInCurWord >= 32)
469   Обновляет CurWord операцией >>= с BitsInCurWord-32
470   Записывает в BitsInCurWord значение 32
471   Завершает вызов без значения
474 Записывает в BitsInCurWord значение 0
```

<a id="sym-1917824"></a>

## llvm::BitstreamCursor::ReadCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 478 · function

```
unsigned llvm::BitstreamCursor::ReadCode()
```

Возвращает результат Read с аргументами CurCodeSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–480

```
479 Возвращает Read(CurCodeSize)
```

<a id="sym-1917825"></a>

## llvm::BitstreamCursor::PeekCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 483 · function

```
unsigned llvm::BitstreamCursor::PeekCode()
```

AST · строки 483–488

```
484 Объявляет — auto BitPos = GetCurrentBitNo();
485 Объявляет — unsigned result = Read(CurCodeSize);
486 Вызывает JumpToBit(BitPos)
487 Возвращает result
```

<a id="sym-1917826"></a>

## llvm::BitstreamCursor::ReadSubBlockID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 496 · function

```
unsigned llvm::BitstreamCursor::ReadSubBlockID()
```

Возвращает результат ReadVBR с аргументами bitc::BlockIDWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–498

```
497 Возвращает ReadVBR(bitc::BlockIDWidth)
```

<a id="sym-1917827"></a>

## llvm::BitstreamCursor::SkipBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 502 · function

```
bool llvm::BitstreamCursor::SkipBlock()
```

AST · строки 502–517

```
505 Вызывает ReadVBR(bitc::CodeLenWidth)
506 Вызывает SkipToFourByteBoundary()
507 Объявляет — unsigned NumFourBytes = Read(bitc::BlockSizeWidth);
511 Объявляет — size_t SkipTo = GetCurrentBitNo() + NumFourBytes*4*8;
512 Если (AtEndOfStream() || !canSkipToPos(SkipTo/8))
513   Возвращает true
515 Вызывает JumpToBit(SkipTo)
516 Возвращает false
```

<a id="sym-1917828"></a>

## llvm::BitstreamCursor::EnterSubBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 521 · prototype

```
bool llvm::BitstreamCursor::EnterSubBlock(unsigned BlockID,unsigned * NumWordsP=nullptr)
```

Комментарий исходника

```
Having read the ENTER_SUBBLOCK abbrevid, enter the block, and return true
if the block has an error.
```

<a id="sym-1917829"></a>

## llvm::BitstreamCursor::ReadBlockEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 523 · function

```
bool llvm::BitstreamCursor::ReadBlockEnd()
```

AST · строки 523–532

```
524 Если (BlockScope.empty())
524   Возвращает true
528 Вызывает SkipToFourByteBoundary()
530 Вызывает popBlockScope()
531 Возвращает false
```

<a id="sym-1917830"></a>

## llvm::BitstreamCursor::popBlockScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 536 · function

```
void llvm::BitstreamCursor::popBlockScope()
```

AST · строки 536–541

```
537 Записывает в CurCodeSize значение BlockScope.back().PrevCodeSize
539 Записывает в CurAbbrevs значение std::move(BlockScope.back().PrevAbbrevs)
540 Вызывает BlockScope.pop_back()
```

<a id="sym-1917831"></a>

## llvm::BitstreamCursor::getAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 549 · function

```
const BitCodeAbbrev * llvm::BitstreamCursor::getAbbrev(unsigned AbbrevID)
```

AST · строки 549–554

```
550 Объявляет — unsigned AbbrevNo = AbbrevID - bitc::FIRST_APPLICATION_ABBREV;
551 Если (AbbrevNo >= CurAbbrevs.size())
552   Вызывает report_fatal_error("Invalid abbrev number")
553 Возвращает CurAbbrevs[AbbrevNo].get()
```

<a id="sym-1917832"></a>

## llvm::BitstreamCursor::skipRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 557 · prototype

```
void llvm::BitstreamCursor::skipRecord(unsigned AbbrevID)
```

Комментарий исходника

```
Read the current record and discard it.
```

<a id="sym-1917833"></a>

## llvm::BitstreamCursor::readRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 559 · prototype

```
unsigned llvm::BitstreamCursor::readRecord(unsigned AbbrevID,SmallVectorImpl<uint64_t> & Vals,StringRef * Blob=nullptr,SmallVectorImpl<uint8_t> * Uint8Vals=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917834"></a>

## llvm::BitstreamCursor::peekRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 562 · prototype

```
unsigned llvm::BitstreamCursor::peekRecord(unsigned AbbrevID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917835"></a>

## llvm::BitstreamCursor::ReadAbbrevRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 567 · prototype

```
void llvm::BitstreamCursor::ReadAbbrevRecord()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//
Abbrev Processing
===--------------------------------------------------------------------===//
```

<a id="sym-1917836"></a>

## llvm::BitstreamCursor::ReadBlockInfoBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 569 · prototype

```
bool llvm::BitstreamCursor::ReadBlockInfoBlock(unsigned * pCount=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917837"></a>

## llvm::BitstreamUseTracker::ScopeTrack::~ScopeTrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamReader.h, строка 573 · function

```
llvm::BitstreamUseTracker::ScopeTrack::~ScopeTrack()
```

Границы Ctags · строки 573–576

```
574 Если (auto *Tracker = BC->getBitStreamReader()->Tracker)
575   Вызывает Tracker->insert(begin, BC->GetCurrentBitNo())
```

<a id="sym-1917838"></a>

## llvm::BitstreamWriter::Block::Block

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 50 · function

```
llvm::BitstreamWriter::Block::Block(unsigned PCS,unsigned SSW)
```

AST · строки 50–50

```
50 Инициализирует — : PrevCodeSize(PCS), StartSizeWord(SSW)
50 Пустое тело функции.
```

<a id="sym-1917839"></a>

## llvm::BitstreamWriter::BackpatchWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 66 · function

```
void llvm::BitstreamWriter::BackpatchWord(unsigned ByteNo,unsigned NewWord)
```

Передаёт управление support::endian::write32le с аргументами &Out[ByteNo], NewWord. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает support::endian::write32le(&Out[ByteNo], NewWord)
```

<a id="sym-1917840"></a>

## llvm::BitstreamWriter::WriteByte

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 70 · function

```
void llvm::BitstreamWriter::WriteByte(unsigned char Value)
```

Передаёт управление Out.push_back с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 70–72

```
71 Вызывает Out.push_back(Value)
```

<a id="sym-1917841"></a>

## llvm::BitstreamWriter::WriteWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 74 · function

```
void llvm::BitstreamWriter::WriteWord(unsigned Value)
```

AST · строки 74–78

```
75 Записывает в Value значение support::endian::byte_swap<uint32_t, support::little>(Value)
76 Вызывает Out.append(reinterpret_cast<const char *>(&Value), reinterpret_cast<const char *>(&Value + 1))
```

<a id="sym-1917842"></a>

## llvm::BitstreamWriter::GetBufferOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 80 · function

```
unsigned llvm::BitstreamWriter::GetBufferOffset() const
```

Возвращает результат Out.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает Out.size()
```

<a id="sym-1917843"></a>

## llvm::BitstreamWriter::GetWordIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 84 · function

```
unsigned llvm::BitstreamWriter::GetWordIndex() const
```

AST · строки 84–88

```
85 Объявляет — unsigned Offset = GetBufferOffset();
86 Вызывает assert((Offset & 3) == 0 && "Not 32-bit aligned")
87 Возвращает Offset / 4
```

<a id="sym-1917844"></a>

## llvm::BitstreamWriter::BitstreamWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 91 · function

```
llvm::BitstreamWriter::BitstreamWriter(SmallVectorImpl<char> & O)
```

AST · строки 91–92

```
92 Инициализирует — : Out(O), CurBit(0), CurValue(0), CurCodeSize(2)
92 Пустое тело функции.
```

<a id="sym-1917845"></a>

## llvm::BitstreamWriter::~BitstreamWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 94 · function

```
llvm::BitstreamWriter::~BitstreamWriter()
```

AST · строки 94–99

```
95 Ветка препроцессора — #if 0 // HLSL Change - these are not true when recovering from OOM
96   Вызывает assert(CurBit == 0 && "Unflushed data remaining")
97   Вызывает assert(BlockScope.empty() && CurAbbrevs.empty() && "Block imbalance")
```

<a id="sym-1917846"></a>

## llvm::BitstreamWriter::GetCurrentBitNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 102 · function

```
uint64_t llvm::BitstreamWriter::GetCurrentBitNo() const
```

AST · строки 102–102

```
102 Возвращает GetBufferOffset() * 8 + CurBit
```

<a id="sym-1917847"></a>

## llvm::BitstreamWriter::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 108 · function

```
void llvm::BitstreamWriter::Emit(uint32_t Val,unsigned NumBits)
```

AST · строки 108–125

```
109 Вызывает assert(NumBits && NumBits <= 32 && "Invalid value size!")
110 Вызывает assert((Val & ~(~0U >> (32-NumBits))) == 0 && "High bits set!")
111 Обновляет CurValue операцией |= с Val << CurBit
112 Если (CurBit + NumBits < 32)
113   Обновляет CurBit операцией += с NumBits
114   Завершает вызов без значения
118 Вызывает WriteWord(CurValue)
120 Если (CurBit)
121   Записывает в CurValue значение Val >> (32-CurBit)
122 Иначе
123   Записывает в CurValue значение 0
124 Записывает в CurBit значение (CurBit+NumBits) & 31
```

<a id="sym-1917848"></a>

## llvm::BitstreamWriter::Emit64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 127 · function

```
void llvm::BitstreamWriter::Emit64(uint64_t Val,unsigned NumBits)
```

AST · строки 127–134

```
128 Если (NumBits <= 32)
129   Вызывает Emit((uint32_t)Val, NumBits)
130 Иначе
131   Вызывает Emit((uint32_t)Val, 32)
132   Вызывает Emit((uint32_t)(Val >> 32), NumBits-32)
```

<a id="sym-1917849"></a>

## llvm::BitstreamWriter::FlushToWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 136 · function

```
void llvm::BitstreamWriter::FlushToWord()
```

AST · строки 136–142

```
137 Если (CurBit)
138   Вызывает WriteWord(CurValue)
139   Записывает в CurBit значение 0
140   Записывает в CurValue значение 0
```

<a id="sym-1917850"></a>

## llvm::BitstreamWriter::EmitVBR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 144 · function

```
void llvm::BitstreamWriter::EmitVBR(uint32_t Val,unsigned NumBits)
```

AST · строки 144–155

```
145 Вызывает assert(NumBits <= 32 && "Too many bits to emit!")
146 Объявляет — uint32_t Threshold = 1U << (NumBits-1);
149 Цикл с условием — while (Val >= Threshold)
150   Вызывает Emit((Val & ((1 << (NumBits-1))-1)) | (1 << (NumBits-1)), NumBits)
151   Обновляет Val операцией >>= с NumBits-1
154 Вызывает Emit(Val, NumBits)
```

<a id="sym-1917851"></a>

## llvm::BitstreamWriter::EmitVBR64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 157 · function

```
void llvm::BitstreamWriter::EmitVBR64(uint64_t Val,unsigned NumBits)
```

AST · строки 157–172

```
158 Вызывает assert(NumBits <= 32 && "Too many bits to emit!")
159 Если ((uint32_t)Val == Val)
160   Возвращает EmitVBR((uint32_t)Val, NumBits)
162 Объявляет — uint32_t Threshold = 1U << (NumBits-1);
165 Цикл с условием — while (Val >= Threshold)
166   Вызывает Emit(((uint32_t)Val & ((1 << (NumBits-1))-1)) | (1 << (NumBits-1)), NumBits)
168   Обновляет Val операцией >>= с NumBits-1
171 Вызывает Emit((uint32_t)Val, NumBits)
```

<a id="sym-1917852"></a>

## llvm::BitstreamWriter::EmitCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 175 · function

```
void llvm::BitstreamWriter::EmitCode(unsigned Val)
```

Передаёт управление Emit с аргументами Val, CurCodeSize. Сам вызов записан как отдельная инструкция.

AST · строки 175–177

```
176 Вызывает Emit(Val, CurCodeSize)
```

<a id="sym-1917853"></a>

## llvm::BitstreamWriter::getBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 185 · function

```
BlockInfo * llvm::BitstreamWriter::getBlockInfo(unsigned BlockID)
```

AST · строки 185–195

```
187 Если (!BlockInfoRecords.empty() && BlockInfoRecords.back().BlockID == BlockID)
188   Возвращает &BlockInfoRecords.back()
190 Цикл — for (unsigned i = 0, e = static_cast<unsigned>(BlockInfoRecords.size()); i != e; ++i)
192   Если (BlockInfoRecords[i].BlockID == BlockID)
193     Возвращает &BlockInfoRecords[i]
194 Возвращает nullptr
```

<a id="sym-1917854"></a>

## llvm::BitstreamWriter::EnterSubblock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 197 · function

```
void llvm::BitstreamWriter::EnterSubblock(unsigned BlockID,unsigned CodeLen)
```

AST · строки 197–224

```
200 Вызывает EmitCode(bitc::ENTER_SUBBLOCK)
201 Вызывает EmitVBR(BlockID, bitc::BlockIDWidth)
202 Вызывает EmitVBR(CodeLen, bitc::CodeLenWidth)
203 Вызывает FlushToWord()
205 Объявляет — unsigned BlockSizeWordIndex = GetWordIndex();
206 Объявляет — unsigned OldCodeSize = CurCodeSize;
209 Вызывает Emit(0, bitc::BlockSizeWidth)
211 Записывает в CurCodeSize значение CodeLen
215 Вызывает BlockScope.emplace_back(OldCodeSize, BlockSizeWordIndex)
216 Вызывает BlockScope.back().PrevAbbrevs.swap(CurAbbrevs)
220 Если (BlockInfo *Info = getBlockInfo(BlockID))
221   Вызывает CurAbbrevs.insert(CurAbbrevs.end(), Info->Abbrevs.begin(), Info->Abbrevs.end())
```

<a id="sym-1917855"></a>

## llvm::BitstreamWriter::ExitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 226 · function

```
void llvm::BitstreamWriter::ExitBlock()
```

AST · строки 226–246

```
227 Вызывает assert(!BlockScope.empty() && "Block scope imbalance!")
228 Объявляет — const Block &B = BlockScope.back();
232 Вызывает EmitCode(bitc::END_BLOCK)
233 Вызывает FlushToWord()
236 Объявляет — unsigned SizeInWords = GetWordIndex() - B.StartSizeWord - 1;
237 Объявляет — unsigned ByteNo = B.StartSizeWord*4;
240 Вызывает BackpatchWord(ByteNo, SizeInWords)
243 Записывает в CurCodeSize значение B.PrevCodeSize
244 Записывает в CurAbbrevs значение std::move(B.PrevAbbrevs)
245 Вызывает BlockScope.pop_back()
```

<a id="sym-1917856"></a>

## llvm::BitstreamWriter::EmitAbbreviatedLiteral

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 256 · function

```
void llvm::BitstreamWriter::EmitAbbreviatedLiteral(const BitCodeAbbrevOp & Op,uintty V)
```

AST · строки 256–262

```
257 Вызывает assert(Op.isLiteral() && "Not a literal")
260 Вызывает assert(V == Op.getLiteralValue() && "Invalid abbrev for record!")
```

<a id="sym-1917857"></a>

## llvm::BitstreamWriter::EmitAbbreviatedField

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 267 · function

```
void llvm::BitstreamWriter::EmitAbbreviatedField(const BitCodeAbbrevOp & Op,uintty V)
```

AST · строки 267–285

```
268 Вызывает assert(!Op.isLiteral() && "Literals should use EmitAbbreviatedLiteral!")
271 Выбор ветви — switch (Op.getEncoding())
272   Ветка default
272     Вызывает llvm_unreachable("Unknown encoding!")
273   Ветка BitCodeAbbrevOp::Fixed
274     Если (Op.getEncodingData())
275       Вызывает Emit((unsigned)V, (unsigned)Op.getEncodingData())
276     Выходит из ближайшего цикла или switch — break;
277   Ветка BitCodeAbbrevOp::VBR
278     Если (Op.getEncodingData())
279       Вызывает EmitVBR64(V, (unsigned)Op.getEncodingData())
280     Выходит из ближайшего цикла или switch — break;
281   Ветка BitCodeAbbrevOp::Char6
282     Вызывает Emit(BitCodeAbbrevOp::EncodeChar6((char)V), 6)
283     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1917858"></a>

## llvm::BitstreamWriter::EmitRecordWithAbbrevImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 292 · function

```
void llvm::BitstreamWriter::EmitRecordWithAbbrevImpl(unsigned Abbrev,SmallVectorImpl<uintty> & Vals,StringRef Blob)
```

AST · строки 292–380

```
294 Объявляет — const char *BlobData = Blob.data();
295 Объявляет — unsigned BlobLen = (unsigned) Blob.size();
296 Объявляет — unsigned AbbrevNo = Abbrev-bitc::FIRST_APPLICATION_ABBREV;
297 Вызывает assert(AbbrevNo < CurAbbrevs.size() && "Invalid abbrev #!")
298 Объявляет — const BitCodeAbbrev *Abbv = CurAbbrevs[AbbrevNo].get();
300 Вызывает EmitCode(Abbrev)
302 Объявляет — unsigned RecordIdx = 0;
303 Цикл — for (unsigned i = 0, e = static_cast<unsigned>(Abbv->getNumOperandInfos()); i != e; ++i)
305   Объявляет — const BitCodeAbbrevOp &Op = Abbv->getOperandInfo(i);
306   Если (Op.isLiteral())
307     Вызывает assert(RecordIdx < Vals.size() && "Invalid abbrev/record")
308     Вызывает EmitAbbreviatedLiteral(Op, Vals[RecordIdx])
309     Операция — ++RecordIdx
310   Иначе
310     Если (Op.getEncoding() == BitCodeAbbrevOp::Array)
312       Вызывает assert(i+2 == e && "array op not second to last?")
313       Объявляет — const BitCodeAbbrevOp &EltEnc = Abbv->getOperandInfo(++i);
317       Если (BlobData)
318         Вызывает assert(RecordIdx == Vals.size() && "Blob data and record entries specified for array!")
321         Вызывает EmitVBR(static_cast<uint32_t>(BlobLen), 6)
324         Цикл — for (unsigned i = 0; i != BlobLen; ++i)
325           Вызывает EmitAbbreviatedField(EltEnc, (unsigned char)BlobData[i])
328         Записывает в BlobData значение nullptr
329       Иначе
331         Вызывает EmitVBR(static_cast<uint32_t>(Vals.size()-RecordIdx), 6)
334         Цикл — for (unsigned e = Vals.size(); RecordIdx != e; ++RecordIdx)
335           Вызывает EmitAbbreviatedField(EltEnc, Vals[RecordIdx])
337     Иначе
337       Если (Op.getEncoding() == BitCodeAbbrevOp::Blob)
342         Если (BlobData)
343           Вызывает EmitVBR(static_cast<uint32_t>(BlobLen), 6)
344           Вызывает assert(RecordIdx == Vals.size() && "Blob data and record entries specified for blob operand!")
346         Иначе
347           Вызывает EmitVBR(static_cast<uint32_t>(Vals.size()-RecordIdx), 6)
351         Вызывает FlushToWord()
354         Если (BlobData)
355           Цикл — for (unsigned i = 0; i != BlobLen; ++i)
356             Вызывает WriteByte((unsigned char)BlobData[i])
359           Записывает в BlobData значение nullptr
360         Иначе
361           Цикл — for (unsigned e = Vals.size(); RecordIdx != e; ++RecordIdx)
362             Вызывает assert(isUInt<8>(Vals[RecordIdx]) && "Value too large to emit as blob")
364             Вызывает WriteByte((unsigned char)Vals[RecordIdx])
369         Цикл с условием — while (GetBufferOffset() & 3)
370           Вызывает WriteByte(0)
371       Иначе
372         Вызывает assert(RecordIdx < Vals.size() && "Invalid abbrev/record")
373         Вызывает EmitAbbreviatedField(Op, Vals[RecordIdx])
374         Операция — ++RecordIdx
377 Вызывает assert(RecordIdx == Vals.size() && "Not all record operands emitted!")
378 Вызывает assert(BlobData == nullptr && "Blob data specified for record that doesn't use it!")
```

<a id="sym-1917859"></a>

## llvm::BitstreamWriter::EmitRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 387 · function

```
void llvm::BitstreamWriter::EmitRecord(unsigned Code,SmallVectorImpl<uintty> & Vals,unsigned Abbrev=0)
```

AST · строки 387–404

```
389 Если (!Abbrev)
392   Вызывает EmitCode(bitc::UNABBREV_RECORD)
393   Вызывает EmitVBR(Code, 6)
394   Вызывает EmitVBR(static_cast<uint32_t>(Vals.size()), 6)
395   Цикл — for (unsigned i = 0, e = static_cast<unsigned>(Vals.size()); i != e; ++i)
396     Вызывает EmitVBR64(Vals[i], 6)
397   Завершает вызов без значения
401 Вызывает Vals.insert(Vals.begin(), Code)
403 Вызывает EmitRecordWithAbbrev(Abbrev, Vals)
```

<a id="sym-1917860"></a>

## llvm::BitstreamWriter::EmitRecordWithAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 410 · function

```
void llvm::BitstreamWriter::EmitRecordWithAbbrev(unsigned Abbrev,SmallVectorImpl<uintty> & Vals)
```

AST · строки 410–412

```
411 Вызывает EmitRecordWithAbbrevImpl(Abbrev, Vals, StringRef())
```

<a id="sym-1917861"></a>

## llvm::BitstreamWriter::EmitRecordWithBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 420 · function

```
void llvm::BitstreamWriter::EmitRecordWithBlob(unsigned Abbrev,SmallVectorImpl<uintty> & Vals,StringRef Blob)
```

Передаёт управление EmitRecordWithAbbrevImpl с аргументами Abbrev, Vals, Blob. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает EmitRecordWithAbbrevImpl(Abbrev, Vals, Blob)
```

<a id="sym-1917862"></a>

## llvm::BitstreamWriter::EmitRecordWithBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 425 · function

```
void llvm::BitstreamWriter::EmitRecordWithBlob(unsigned Abbrev,SmallVectorImpl<uintty> & Vals,const char * BlobData,unsigned BlobLen)
```

AST · строки 425–428

```
427 Возвращает EmitRecordWithAbbrevImpl(Abbrev, Vals, StringRef(BlobData, BlobLen))
```

<a id="sym-1917863"></a>

## llvm::BitstreamWriter::EmitRecordWithArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 433 · function

```
void llvm::BitstreamWriter::EmitRecordWithArray(unsigned Abbrev,SmallVectorImpl<uintty> & Vals,StringRef Array)
```

Передаёт управление EmitRecordWithAbbrevImpl с аргументами Abbrev, Vals, Array. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает EmitRecordWithAbbrevImpl(Abbrev, Vals, Array)
```

<a id="sym-1917864"></a>

## llvm::BitstreamWriter::EmitRecordWithArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 438 · function

```
void llvm::BitstreamWriter::EmitRecordWithArray(unsigned Abbrev,SmallVectorImpl<uintty> & Vals,const char * ArrayData,unsigned ArrayLen)
```

AST · строки 438–442

```
440 Возвращает EmitRecordWithAbbrevImpl(Abbrev, Vals, StringRef(ArrayData, ArrayLen))
```

<a id="sym-1917865"></a>

## llvm::BitstreamWriter::EncodeAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 450 · function

```
void llvm::BitstreamWriter::EncodeAbbrev(BitCodeAbbrev * Abbv)
```

AST · строки 450–465

```
451 Вызывает EmitCode(bitc::DEFINE_ABBREV)
452 Вызывает EmitVBR(Abbv->getNumOperandInfos(), 5)
453 Цикл — for (unsigned i = 0, e = static_cast<unsigned>(Abbv->getNumOperandInfos()); i != e; ++i)
455   Объявляет — const BitCodeAbbrevOp &Op = Abbv->getOperandInfo(i);
456   Вызывает Emit(Op.isLiteral(), 1)
457   Если (Op.isLiteral())
458     Вызывает EmitVBR64(Op.getLiteralValue(), 8)
459   Иначе
460     Вызывает Emit(Op.getEncoding(), 3)
461     Если (Op.hasEncodingData())
462       Вызывает EmitVBR64(Op.getEncodingData(), 5)
```

<a id="sym-1917866"></a>

## llvm::BitstreamWriter::EmitAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 470 · function

```
unsigned llvm::BitstreamWriter::EmitAbbrev(BitCodeAbbrev * Abbv)
```

AST · строки 470–476

```
472 Вызывает EncodeAbbrev(Abbv)
473 Вызывает CurAbbrevs.push_back(Abbv)
474 Возвращает static_cast<unsigned>(CurAbbrevs.size())-1 + bitc::FIRST_APPLICATION_ABBREV
```

<a id="sym-1917867"></a>

## llvm::BitstreamWriter::EnterBlockInfoBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 483 · function

```
void llvm::BitstreamWriter::EnterBlockInfoBlock(unsigned CodeWidth)
```

AST · строки 483–486

```
484 Вызывает EnterSubblock(bitc::BLOCKINFO_BLOCK_ID, CodeWidth)
485 Записывает в BlockInfoCurBID значение ~0U
```

<a id="sym-1917868"></a>

## llvm::BitstreamWriter::SwitchToBlockID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 490 · function

```
void llvm::BitstreamWriter::SwitchToBlockID(unsigned BlockID)
```

AST · строки 490–496

```
491 Если (BlockInfoCurBID == BlockID)
491   Завершает вызов без значения
492 Объявляет — SmallVector<unsigned, 2> V;
493 Вызывает V.push_back(BlockID)
494 Вызывает EmitRecord(bitc::BLOCKINFO_CODE_SETBID, V)
495 Записывает в BlockInfoCurBID значение BlockID
```

<a id="sym-1917869"></a>

## llvm::BitstreamWriter::getOrCreateBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 498 · function

```
BlockInfo & llvm::BitstreamWriter::getOrCreateBlockInfo(unsigned BlockID)
```

Границы Ctags · строки 498–506

```
499 Если (BlockInfo *BI = getBlockInfo(BlockID))
500   Возвращает *BI
503 Вызывает BlockInfoRecords.emplace_back()
504 Записывает в BlockInfoRecords.back().BlockID значение BlockID
505 Возвращает BlockInfoRecords.back()
```

<a id="sym-1917870"></a>

## llvm::BitstreamWriter::EmitBlockInfoAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/BitstreamWriter.h, строка 512 · function

```
unsigned llvm::BitstreamWriter::EmitBlockInfoAbbrev(unsigned BlockID,BitCodeAbbrev * Abbv)
```

AST · строки 512–521

```
513 Вызывает SwitchToBlockID(BlockID)
514 Вызывает EncodeAbbrev(Abbv)
517 Объявляет — BlockInfo &Info = getOrCreateBlockInfo(BlockID);
518 Вызывает Info.Abbrevs.push_back(Abbv)
520 Возвращает Info.Abbrevs.size()-1+bitc::FIRST_APPLICATION_ABBREV
```

<a id="sym-1917871"></a>

## llvm::getLazyBitcodeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 37 · prototype

```
ErrorOr<std::unique_ptr<Module>> llvm::getLazyBitcodeModule(std::unique_ptr<MemoryBuffer> && Buffer,LLVMContext & Context,DiagnosticHandlerFunction DiagnosticHandler=nullptr,bool ShouldLazyLoadMetadata=false,bool ShouldTrackBitstreamUsage=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917872"></a>

## llvm::getStreamedBitcodeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 45 · prototype

```
ErrorOr<std::unique_ptr<Module>> llvm::getStreamedBitcodeModule(StringRef Name,std::unique_ptr<DataStreamer> Streamer,LLVMContext & Context,DiagnosticHandlerFunction DiagnosticHandler=nullptr)
```

Комментарий исходника

```
Read the header of the specified stream and prepare for lazy
deserialization and streaming of function bodies.
```

<a id="sym-1917873"></a>

## llvm::getBitcodeTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 54 · prototype

```
std::string llvm::getBitcodeTargetTriple(MemoryBufferRef Buffer,LLVMContext & Context,DiagnosticHandlerFunction DiagnosticHandler=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917874"></a>

## llvm::parseBitcodeFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 59 · prototype

```
ErrorOr<std::unique_ptr<Module>> llvm::parseBitcodeFile(MemoryBufferRef Buffer,LLVMContext & Context,DiagnosticHandlerFunction DiagnosticHandler=nullptr,bool ShouldTrackBitstreamUsage=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917875"></a>

## llvm::WriteBitcodeToFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 71 · prototype

```
void llvm::WriteBitcodeToFile(const Module * M,raw_ostream & Out,bool ShouldPreserveUseListOrder=false)
```

Комментарий исходника

```
\brief Write the specified module to the specified raw output stream.

For streams where it matters, the given stream should be in "binary"
mode.

If \c ShouldPreserveUseListOrder, encode the use-list order for each \a
Value in \c M.  These will be reconstructed exactly when \a M is
deserialized.
```

<a id="sym-1917876"></a>

## llvm::isBitcodeWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 77 · function

```
bool llvm::isBitcodeWrapper(const unsigned char * BufPtr,const unsigned char * BufEnd)
```

AST · строки 77–86

```
81 Возвращает BufPtr != BufEnd && BufPtr[0] == 0xDE && BufPtr[1] == 0xC0 && BufPtr[2] == 0x17 && BufPtr[3] == 0x0B
```

<a id="sym-1917877"></a>

## llvm::isRawBitcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 91 · function

```
bool llvm::isRawBitcode(const unsigned char * BufPtr,const unsigned char * BufEnd)
```

AST · строки 91–100

```
95 Возвращает BufPtr != BufEnd && BufPtr[0] == 'B' && BufPtr[1] == 'C' && BufPtr[2] == 0xc0 && BufPtr[3] == 0xde
```

<a id="sym-1917878"></a>

## llvm::isBitcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 105 · function

```
bool llvm::isBitcode(const unsigned char * BufPtr,const unsigned char * BufEnd)
```

AST · строки 105–109

```
107 Возвращает isBitcodeWrapper(BufPtr, BufEnd) || isRawBitcode(BufPtr, BufEnd)
```

<a id="sym-1917879"></a>

## llvm::SkipBitcodeWrapperHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 127 · function

```
bool llvm::SkipBitcodeWrapperHeader(const unsigned char * & BufPtr,const unsigned char * & BufEnd,bool VerifyBufferSize)
```

AST · строки 127–148

```
130 Операция — enum { KnownHeaderSize = 4*4, // Size of header we read. OffsetField = 2*4, // Offset in bytes to Offset field. SizeField = 3*4 // Offset in bytes to Size field. }
137 Если (BufEnd-BufPtr < KnownHeaderSize)
137   Возвращает true
139 Объявляет — unsigned Offset = support::endian::read32le(&BufPtr[OffsetField]);
140 Объявляет — unsigned Size = support::endian::read32le(&BufPtr[SizeField]);
143 Если (VerifyBufferSize && Offset+Size > unsigned(BufEnd-BufPtr))
144   Возвращает true
145 Обновляет BufPtr операцией += с Offset
146 Записывает в BufEnd значение BufPtr+Size
147 Возвращает false
```

<a id="sym-1917880"></a>

## llvm::BitcodeErrorCategory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 150 · prototype

```
const std::error_category & llvm::BitcodeErrorCategory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917881"></a>

## llvm::make_error_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 152 · function

```
std::error_code llvm::make_error_code(BitcodeError E)
```

AST · строки 152–154

```
153 Возвращает std::error_code(static_cast<int>(E), BitcodeErrorCategory())
```

<a id="sym-1917882"></a>

## llvm::BitcodeDiagnosticInfo::BitcodeDiagnosticInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 161 · prototype

```
llvm::BitcodeDiagnosticInfo::BitcodeDiagnosticInfo(std::error_code EC,DiagnosticSeverity Severity,const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917883"></a>

## llvm::BitcodeDiagnosticInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 163 · prototype

```
void llvm::BitcodeDiagnosticInfo::print(DiagnosticPrinter & DP) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917884"></a>

## llvm::BitcodeDiagnosticInfo::getError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 164 · function

```
std::error_code llvm::BitcodeDiagnosticInfo::getError() const
```

AST · строки 164–164

```
164 Возвращает EC
```

<a id="sym-1917885"></a>

## llvm::BitcodeDiagnosticInfo::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Bitcode/ReaderWriter.h, строка 166 · function

```
bool llvm::BitcodeDiagnosticInfo::classof(const DiagnosticInfo * DI)
```

AST · строки 166–168

```
167 Возвращает DI->getKind() == DK_Bitcode
```

<a id="sym-1917886"></a>

## llvm::ComputeLinearIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 49 · prototype

```
unsigned llvm::ComputeLinearIndex(Type * Ty,const unsigned * Indices,const unsigned * IndicesEnd,unsigned CurIndex=0)
```

Комментарий исходника

```
\brief Compute the linearized index of a member in a nested
aggregate/struct/array.

Given an LLVM IR aggregate type and a sequence of insertvalue or
extractvalue indices that identify a member, return the linearized index of
the start of the member, i.e the number of element in memory before the
seeked one. This is disconnected from the number of bytes.

\param Ty is the type indexed by \p Indices.
\param Indices is an optional pointer in the indices list to the current
index.
\param IndicesEnd is the end of the indices list.
\param CurIndex is the current index in the recursion.

\returns \p CurIndex plus the linear index in \p Ty  the indices list.
```

<a id="sym-1917887"></a>

## llvm::ComputeLinearIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 54 · function

```
unsigned llvm::ComputeLinearIndex(Type * Ty,ArrayRef<unsigned> Indices,unsigned CurIndex=0)
```

AST · строки 54–58

```
57 Возвращает ComputeLinearIndex(Ty, Indices.begin(), Indices.end(), CurIndex)
```

<a id="sym-1917888"></a>

## llvm::ComputeValueVTs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 67 · prototype

```
void llvm::ComputeValueVTs(const TargetLowering & TLI,const DataLayout & DL,Type * Ty,SmallVectorImpl<EVT> & ValueVTs,SmallVectorImpl<uint64_t> * Offsets=nullptr,uint64_t StartingOffset=0)
```

Комментарий исходника

```
ComputeValueVTs - Given an LLVM IR type, compute a sequence of
EVTs that represent all the individual underlying
non-aggregate types that comprise it.

If Offsets is non-null, it points to a vector to be filled in
with the in-memory offsets of each of the individual values.
```

<a id="sym-1917889"></a>

## llvm::ExtractTypeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 73 · prototype

```
GlobalValue * llvm::ExtractTypeInfo(Value * V)
```

Комментарий исходника

```
ExtractTypeInfo - Returns the type info, possibly bitcast, encoded in V.
```

<a id="sym-1917890"></a>

## llvm::hasInlineAsmMemConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 77 · prototype

```
bool llvm::hasInlineAsmMemConstraint(InlineAsm::ConstraintInfoVector & CInfos,const TargetLowering & TLI)
```

Комментарий исходника

```
hasInlineAsmMemConstraint - Return true if the inline asm instruction being
processed uses a memory 'm' constraint.
```

<a id="sym-1917891"></a>

## llvm::getFCmpCondCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 84 · prototype

```
ISD::CondCode llvm::getFCmpCondCode(FCmpInst::Predicate Pred)
```

Комментарий исходника

```
getFCmpCondCode - Return the ISD condition code corresponding to
the given LLVM IR floating-point condition code.  This includes
consideration of global floating-point math flags.
```

<a id="sym-1917892"></a>

## llvm::getFCmpCodeWithoutNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 88 · prototype

```
ISD::CondCode llvm::getFCmpCodeWithoutNaN(ISD::CondCode CC)
```

Комментарий исходника

```
getFCmpCodeWithoutNaN - Given an ISD condition code comparing floats,
return the equivalent code if we're allowed to assume that NaNs won't occur.
```

<a id="sym-1917893"></a>

## llvm::getICmpCondCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 93 · prototype

```
ISD::CondCode llvm::getICmpCondCode(ICmpInst::Predicate Pred)
```

Комментарий исходника

```
getICmpCondCode - Return the ISD condition code corresponding to
the given LLVM IR integer condition code.
```

<a id="sym-1917894"></a>

## llvm::isInTailCallPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 101 · prototype

```
bool llvm::isInTailCallPosition(ImmutableCallSite CS,const TargetMachine & TM)
```

Комментарий исходника

```
Test if the given instruction is in a position to be optimized
with a tail-call. This roughly means that it's in a block with
a return and there's nothing that needs to be scheduled
between it and the return.

This function only tests target-independent requirements.
```

<a id="sym-1917895"></a>

## llvm::returnTypeIsEligibleForTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 106 · prototype

```
bool llvm::returnTypeIsEligibleForTailCall(const Function * F,const Instruction * I,const ReturnInst * Ret,const TargetLoweringBase & TLI)
```

Комментарий исходника

```
Test if given that the input instruction is in the tail call position if the
return type or any attributes of the function will inhibit tail call
optimization.
```

<a id="sym-1917896"></a>

## llvm::canBeOmittedFromSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Analysis.h, строка 116 · prototype

```
bool llvm::canBeOmittedFromSymbolTable(const GlobalValue * GV)
```

Комментарий исходника

```
True if GV can be left out of the object symbol table. This is the case
for linkonce_odr values whose address is not significant. While legal, it is
not normally profitable to omit them from the .o symbol table. Using this
analysis makes sense when the information can be passed down to the linker
or we are in LTO.
```

<a id="sym-1917897"></a>

## llvm::AsmPrinter::HandlerInfo::HandlerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 129 · function

```
llvm::AsmPrinter::HandlerInfo::HandlerInfo(AsmPrinterHandler * Handler,const char * TimerName,const char * TimerGroupName)
```

AST · строки 129–132

```
131 Инициализирует — : Handler(Handler), TimerName(TimerName), TimerGroupName(TimerGroupName)
132 Пустое тело функции.
```

<a id="sym-1917898"></a>

## llvm::AsmPrinter::AsmPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 142 · prototype

```
llvm::AsmPrinter::AsmPrinter(TargetMachine & TM,std::unique_ptr<MCStreamer> Streamer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917899"></a>

## llvm::AsmPrinter::getDwarfDebug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 147 · function

```
DwarfDebug * llvm::AsmPrinter::getDwarfDebug()
```

AST · строки 147–147

```
147 Возвращает DD
```

<a id="sym-1917900"></a>

## llvm::AsmPrinter::getDwarfDebug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 148 · function

```
DwarfDebug * llvm::AsmPrinter::getDwarfDebug() const
```

AST · строки 148–148

```
148 Возвращает DD
```

<a id="sym-1917901"></a>

## llvm::AsmPrinter::isVerbose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 152 · function

```
bool llvm::AsmPrinter::isVerbose() const
```

AST · строки 152–152

```
152 Возвращает VerboseAsm
```

<a id="sym-1917902"></a>

## llvm::AsmPrinter::getFunctionNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 156 · prototype

```
unsigned llvm::AsmPrinter::getFunctionNumber() const
```

Комментарий исходника

```
Return a unique ID for the current function.
```

<a id="sym-1917903"></a>

## llvm::AsmPrinter::getFunctionBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 158 · function

```
MCSymbol * llvm::AsmPrinter::getFunctionBegin() const
```

AST · строки 158–158

```
158 Возвращает CurrentFnBegin
```

<a id="sym-1917904"></a>

## llvm::AsmPrinter::getFunctionEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 159 · function

```
MCSymbol * llvm::AsmPrinter::getFunctionEnd() const
```

AST · строки 159–159

```
159 Возвращает CurrentFnEnd
```

<a id="sym-1917905"></a>

## llvm::AsmPrinter::getCurExceptionSym

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 160 · prototype

```
MCSymbol * llvm::AsmPrinter::getCurExceptionSym()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917906"></a>

## llvm::AsmPrinter::getObjFileLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 163 · prototype

```
const TargetLoweringObjectFile & llvm::AsmPrinter::getObjFileLowering() const
```

Комментарий исходника

```
Return information about object file lowering.
```

<a id="sym-1917907"></a>

## llvm::AsmPrinter::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 166 · prototype

```
const DataLayout & llvm::AsmPrinter::getDataLayout() const
```

Комментарий исходника

```
Return information about data layout.
```

<a id="sym-1917908"></a>

## llvm::AsmPrinter::getSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 169 · prototype

```
const MCSubtargetInfo & llvm::AsmPrinter::getSubtargetInfo() const
```

Комментарий исходника

```
Return information about subtarget.
```

<a id="sym-1917909"></a>

## llvm::AsmPrinter::EmitToStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 171 · prototype

```
void llvm::AsmPrinter::EmitToStreamer(MCStreamer & S,const MCInst & Inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917910"></a>

## llvm::AsmPrinter::getTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 174 · prototype

```
StringRef llvm::AsmPrinter::getTargetTriple() const
```

Комментарий исходника

```
Return the target triple string.
```

<a id="sym-1917911"></a>

## llvm::AsmPrinter::getCurrentSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 177 · prototype

```
const MCSection * llvm::AsmPrinter::getCurrentSection() const
```

Комментарий исходника

```
Return the current section we are emitting to.
```

<a id="sym-1917912"></a>

## llvm::AsmPrinter::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 179 · prototype

```
void llvm::AsmPrinter::getNameWithPrefix(SmallVectorImpl<char> & Name,const GlobalValue * GV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917913"></a>

## llvm::AsmPrinter::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 182 · prototype

```
MCSymbol * llvm::AsmPrinter::getSymbol(const GlobalValue * GV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917914"></a>

## llvm::AsmPrinter::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 190 · prototype

```
void llvm::AsmPrinter::getAnalysisUsage(AnalysisUsage & AU) const
```

Комментарий исходника

```
Record analysis usage.
```

<a id="sym-1917915"></a>

## llvm::AsmPrinter::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 194 · prototype

```
bool llvm::AsmPrinter::doInitialization(Module & M)
```

Комментарий исходника

```
Set up the AsmPrinter when we are working on a new module. If your pass
overrides this, it must make sure to explicitly call this implementation.
```

<a id="sym-1917916"></a>

## llvm::AsmPrinter::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 198 · prototype

```
bool llvm::AsmPrinter::doFinalization(Module & M)
```

Комментарий исходника

```
Shut down the asmprinter. If you override this in your pass, you must make
sure to call it explicitly.
```

<a id="sym-1917917"></a>

## llvm::AsmPrinter::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 201 · function

```
bool llvm::AsmPrinter::runOnMachineFunction(MachineFunction & MF)
```

AST · строки 201–205

```
202 Вызывает SetupMachineFunction(MF)
203 Вызывает EmitFunctionBody()
204 Возвращает false
```

<a id="sym-1917918"></a>

## llvm::AsmPrinter::SetupMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 213 · prototype

```
void llvm::AsmPrinter::SetupMachineFunction(MachineFunction & MF)
```

Комментарий исходника

```
This should be called when a new MachineFunction is being processed from
runOnMachineFunction.
```

<a id="sym-1917919"></a>

## llvm::AsmPrinter::EmitFunctionBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 216 · prototype

```
void llvm::AsmPrinter::EmitFunctionBody()
```

Комментарий исходника

```
This method emits the body and trailer for a function.
```

<a id="sym-1917920"></a>

## llvm::AsmPrinter::emitCFIInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 218 · prototype

```
void llvm::AsmPrinter::emitCFIInstruction(const MachineInstr & MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917921"></a>

## llvm::AsmPrinter::emitFrameAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 220 · prototype

```
void llvm::AsmPrinter::emitFrameAlloc(const MachineInstr & MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917922"></a>

## llvm::AsmPrinter::needsCFIMoves

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 223 · prototype

```
CFIMoveType llvm::AsmPrinter::needsCFIMoves()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917923"></a>

## llvm::AsmPrinter::needsSEHMoves

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 225 · prototype

```
bool llvm::AsmPrinter::needsSEHMoves()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917924"></a>

## llvm::AsmPrinter::EmitConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 231 · prototype

```
void llvm::AsmPrinter::EmitConstantPool()
```

Комментарий исходника

```
Print to the current output stream assembly representations of the
constants in the constant pool MCP. This is used to print out constants
which have been "spilled to memory" by the code generator.
```

<a id="sym-1917925"></a>

## llvm::AsmPrinter::EmitJumpTableInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 236 · prototype

```
void llvm::AsmPrinter::EmitJumpTableInfo()
```

Комментарий исходника

```
Print assembly representations of the jump tables used by the current
function to the current output stream.
```

<a id="sym-1917926"></a>

## llvm::AsmPrinter::EmitGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 239 · prototype

```
void llvm::AsmPrinter::EmitGlobalVariable(const GlobalVariable * GV)
```

Комментарий исходника

```
Emit the specified global variable to the .s file.
```

<a id="sym-1917927"></a>

## llvm::AsmPrinter::EmitSpecialLLVMGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 243 · prototype

```
bool llvm::AsmPrinter::EmitSpecialLLVMGlobal(const GlobalVariable * GV)
```

Комментарий исходника

```
Check to see if the specified global is a special global used by LLVM. If
so, emit it and return true, otherwise do nothing and return false.
```

<a id="sym-1917928"></a>

## llvm::AsmPrinter::EmitAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 251 · prototype

```
void llvm::AsmPrinter::EmitAlignment(unsigned NumBits,const GlobalObject * GO=nullptr) const
```

Комментарий исходника

```
Emit an alignment directive to the specified power of two boundary. For
example, if you pass in 3 here, you will get an 8 byte alignment. If a
global value is specified, and if that global has an explicit alignment
requested, it will override the alignment request if required for
correctness.
```

<a id="sym-1917929"></a>

## llvm::AsmPrinter::lowerConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 254 · prototype

```
const MCExpr * llvm::AsmPrinter::lowerConstant(const Constant * CV)
```

Комментарий исходника

```
Lower the specified LLVM Constant to an MCExpr.
```

<a id="sym-1917930"></a>

## llvm::AsmPrinter::EmitGlobalConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 257 · prototype

```
void llvm::AsmPrinter::EmitGlobalConstant(const Constant * CV)
```

Комментарий исходника

```
\brief Print a general LLVM constant to the .s file.
```

<a id="sym-1917931"></a>

## llvm::AsmPrinter::computeGlobalGOTEquivs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 267 · prototype

```
void llvm::AsmPrinter::computeGlobalGOTEquivs(Module & M)
```

Комментарий исходника

```
\brief Unnamed constant global variables solely contaning a pointer to
another globals variable act like a global variable "proxy", or GOT
equivalents, i.e., it's only used to hold the address of the latter. One
optimization is to replace accesses to these proxies by using the GOT
entry for the final global instead. Hence, we select GOT equivalent
candidates among all the module global variables, avoid emitting them
unnecessarily and finally replace references to them by pc relative
accesses to GOT entries.
```

<a id="sym-1917932"></a>

## llvm::AsmPrinter::emitGlobalGOTEquivs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 272 · prototype

```
void llvm::AsmPrinter::emitGlobalGOTEquivs()
```

Комментарий исходника

```
\brief Constant expressions using GOT equivalent globals may not be
eligible for PC relative GOT entry conversion, in such cases we need to
emit the proxies we previously omitted in EmitGlobalVariable.
```

<a id="sym-1917933"></a>

## llvm::AsmPrinter::EmitStartOfAsmFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 283 · function

```
void llvm::AsmPrinter::EmitStartOfAsmFile(Module &)
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1917934"></a>

## llvm::AsmPrinter::EmitEndOfAsmFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 287 · function

```
void llvm::AsmPrinter::EmitEndOfAsmFile(Module &)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1917935"></a>

## llvm::AsmPrinter::EmitFunctionBodyStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 291 · function

```
void llvm::AsmPrinter::EmitFunctionBodyStart()
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1917936"></a>

## llvm::AsmPrinter::EmitFunctionBodyEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 295 · function

```
void llvm::AsmPrinter::EmitFunctionBodyEnd()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1917937"></a>

## llvm::AsmPrinter::EmitBasicBlockStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 301 · prototype

```
void llvm::AsmPrinter::EmitBasicBlockStart(const MachineBasicBlock & MBB) const
```

Комментарий исходника

```
Targets can override this to emit stuff at the start of a basic block.
By default, this method prints the label for the specified
MachineBasicBlock, an alignment (if present) and a comment describing it
if appropriate.
```

<a id="sym-1917938"></a>

## llvm::AsmPrinter::EmitBasicBlockEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 304 · function

```
void llvm::AsmPrinter::EmitBasicBlockEnd(const MachineBasicBlock & MBB)
```

AST · строки 304–304

```
304 Пустое тело функции.
```

<a id="sym-1917939"></a>

## llvm::AsmPrinter::EmitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 307 · function

```
void llvm::AsmPrinter::EmitInstruction(const MachineInstr *)
```

Передаёт управление llvm_unreachable с аргументами "EmitInstruction not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 307–309

```
308 Вызывает llvm_unreachable("EmitInstruction not implemented")
```

<a id="sym-1917940"></a>

## llvm::AsmPrinter::GetCPISymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 312 · prototype

```
MCSymbol * llvm::AsmPrinter::GetCPISymbol(unsigned CPID) const
```

Комментарий исходника

```
Return the symbol for the specified constant pool entry.
```

<a id="sym-1917941"></a>

## llvm::AsmPrinter::EmitFunctionEntryLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 314 · prototype

```
void llvm::AsmPrinter::EmitFunctionEntryLabel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1917942"></a>

## llvm::AsmPrinter::EmitMachineConstantPoolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 316 · prototype

```
void llvm::AsmPrinter::EmitMachineConstantPoolValue(MachineConstantPoolValue * MCPV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917943"></a>

## llvm::AsmPrinter::EmitXXStructor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 320 · function

```
void llvm::AsmPrinter::EmitXXStructor(const Constant * CV)
```

Передаёт управление EmitGlobalConstant с аргументами CV. Сам вызов записан как отдельная инструкция.

AST · строки 320–320

```
320 Вызывает EmitGlobalConstant(CV)
```

<a id="sym-1917944"></a>

## llvm::AsmPrinter::isBlockOnlyReachableByFallthrough

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 326 · prototype

```
bool llvm::AsmPrinter::isBlockOnlyReachableByFallthrough(const MachineBasicBlock * MBB) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917945"></a>

## llvm::AsmPrinter::emitImplicitDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 330 · prototype

```
void llvm::AsmPrinter::emitImplicitDef(const MachineInstr * MI) const
```

Комментарий исходника

```
Targets can override this to customize the output of IMPLICIT_DEF
instructions in verbose mode.
```

<a id="sym-1917946"></a>

## llvm::AsmPrinter::createTempSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 336 · prototype

```
MCSymbol * llvm::AsmPrinter::createTempSymbol(const Twine & Name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917947"></a>

## llvm::AsmPrinter::getSymbolWithGlobalValueBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 340 · prototype

```
MCSymbol * llvm::AsmPrinter::getSymbolWithGlobalValueBase(const GlobalValue * GV,StringRef Suffix) const
```

Комментарий исходника

```
Return the MCSymbol for a private symbol with global value name as its
base, with the specified suffix.
```

<a id="sym-1917948"></a>

## llvm::AsmPrinter::GetExternalSymbolSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 344 · prototype

```
MCSymbol * llvm::AsmPrinter::GetExternalSymbolSymbol(StringRef Sym) const
```

Комментарий исходника

```
Return the MCSymbol for the specified ExternalSymbol.
```

<a id="sym-1917949"></a>

## llvm::AsmPrinter::GetJTISymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 347 · prototype

```
MCSymbol * llvm::AsmPrinter::GetJTISymbol(unsigned JTID,bool isLinkerPrivate=false) const
```

Комментарий исходника

```
Return the symbol for the specified jump table entry.
```

<a id="sym-1917950"></a>

## llvm::AsmPrinter::GetJTSetSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 351 · prototype

```
MCSymbol * llvm::AsmPrinter::GetJTSetSymbol(unsigned UID,unsigned MBBID) const
```

Комментарий исходника

```
Return the symbol for the specified jump table .set
FIXME: privatize to AsmPrinter.
```

<a id="sym-1917951"></a>

## llvm::AsmPrinter::GetBlockAddressSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 355 · prototype

```
MCSymbol * llvm::AsmPrinter::GetBlockAddressSymbol(const BlockAddress * BA) const
```

Комментарий исходника

```
Return the MCSymbol used to satisfy BlockAddress uses of the specified
basic block.
```

<a id="sym-1917952"></a>

## llvm::AsmPrinter::GetBlockAddressSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 356 · prototype

```
MCSymbol * llvm::AsmPrinter::GetBlockAddressSymbol(const BasicBlock * BB) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917953"></a>

## llvm::AsmPrinter::printOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 363 · prototype

```
void llvm::AsmPrinter::printOffset(int64_t Offset,raw_ostream & OS) const
```

Комментарий исходника

```
This is just convenient handler for printing offsets.
```

<a id="sym-1917954"></a>

## llvm::AsmPrinter::EmitInt8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 367 · prototype

```
void llvm::AsmPrinter::EmitInt8(int Value) const
```

Комментарий исходника

```
Emit a byte directive and value.
```

<a id="sym-1917955"></a>

## llvm::AsmPrinter::EmitInt16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 371 · prototype

```
void llvm::AsmPrinter::EmitInt16(int Value) const
```

Комментарий исходника

```
Emit a short directive and value.
```

<a id="sym-1917956"></a>

## llvm::AsmPrinter::EmitInt32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 375 · prototype

```
void llvm::AsmPrinter::EmitInt32(int Value) const
```

Комментарий исходника

```
Emit a long directive and value.
```

<a id="sym-1917957"></a>

## llvm::AsmPrinter::EmitLabelDifference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 380 · prototype

```
void llvm::AsmPrinter::EmitLabelDifference(const MCSymbol * Hi,const MCSymbol * Lo,unsigned Size) const
```

Комментарий исходника

```
Emit something like ".long Hi-Lo" where the size in bytes of the directive
is specified by Size and Hi/Lo specify the labels.  This implicitly uses
.set if it is available.
```

<a id="sym-1917958"></a>

## llvm::AsmPrinter::EmitLabelPlusOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 386 · prototype

```
void llvm::AsmPrinter::EmitLabelPlusOffset(const MCSymbol * Label,uint64_t Offset,unsigned Size,bool IsSectionRelative=false) const
```

Комментарий исходника

```
Emit something like ".long Label+Offset" where the size in bytes of the
directive is specified by Size and Label specifies the label.  This
implicitly uses .set if it is available.
```

<a id="sym-1917959"></a>

## llvm::AsmPrinter::EmitLabelReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 391 · function

```
void llvm::AsmPrinter::EmitLabelReference(const MCSymbol * Label,unsigned Size,bool IsSectionRelative=false) const
```

Передаёт управление EmitLabelPlusOffset с аргументами Label, 0, Size, IsSectionRelative. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает EmitLabelPlusOffset(Label, 0, Size, IsSectionRelative)
```

<a id="sym-1917960"></a>

## llvm::AsmPrinter::EmitSLEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 401 · prototype

```
void llvm::AsmPrinter::EmitSLEB128(int64_t Value,const char * Desc=nullptr) const
```

Комментарий исходника

```
Emit the specified signed leb128 value.
```

<a id="sym-1917961"></a>

## llvm::AsmPrinter::EmitULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 404 · prototype

```
void llvm::AsmPrinter::EmitULEB128(uint64_t Value,const char * Desc=nullptr,unsigned PadTo=0) const
```

Комментарий исходника

```
Emit the specified unsigned leb128 value.
```

<a id="sym-1917962"></a>

## llvm::AsmPrinter::EmitCFAByte

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 408 · prototype

```
void llvm::AsmPrinter::EmitCFAByte(unsigned Val) const
```

Комментарий исходника

```
Emit a .byte 42 directive for a DW_CFA_xxx value.
```

<a id="sym-1917963"></a>

## llvm::AsmPrinter::EmitEncodingByte

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 413 · prototype

```
void llvm::AsmPrinter::EmitEncodingByte(unsigned Val,const char * Desc=nullptr) const
```

Комментарий исходника

```
Emit a .byte 42 directive that corresponds to an encoding.  If verbose
assembly output is enabled, we output comments describing the encoding.
Desc is a string saying what the encoding is specifying (e.g. "LSDA").
```

<a id="sym-1917964"></a>

## llvm::AsmPrinter::GetSizeOfEncodedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 416 · prototype

```
unsigned llvm::AsmPrinter::GetSizeOfEncodedValue(unsigned Encoding) const
```

Комментарий исходника

```
Return the size of the encoding in bytes.
```

<a id="sym-1917965"></a>

## llvm::AsmPrinter::EmitTTypeReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 419 · prototype

```
void llvm::AsmPrinter::EmitTTypeReference(const GlobalValue * GV,unsigned Encoding) const
```

Комментарий исходника

```
Emit reference to a ttype global with a specified encoding.
```

<a id="sym-1917966"></a>

## llvm::AsmPrinter::emitDwarfSymbolReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 424 · prototype

```
void llvm::AsmPrinter::emitDwarfSymbolReference(const MCSymbol * Label,bool ForceOffset=false) const
```

Комментарий исходника

```
Emit a reference to a symbol for use in dwarf. Different object formats
represent this in different ways. Some use a relocation others encode
the label offset in its section.
```

<a id="sym-1917967"></a>

## llvm::AsmPrinter::emitDwarfStringOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 432 · prototype

```
void llvm::AsmPrinter::emitDwarfStringOffset(DwarfStringPoolEntryRef S) const
```

Комментарий исходника

```
Emit the 4-byte offset of a string from the start of its section.

When possible, emit a DwarfStringPool section offset without any
relocations, and without using the symbol.  Otherwise, defers to \a
emitDwarfSymbolReference().
```

<a id="sym-1917968"></a>

## llvm::AsmPrinter::getISAEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 435 · function

```
unsigned llvm::AsmPrinter::getISAEncoding()
```

AST · строки 435–435

```
435 Возвращает 0
```

<a id="sym-1917969"></a>

## llvm::AsmPrinter::EmitDwarfRegOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 438 · prototype

```
void llvm::AsmPrinter::EmitDwarfRegOp(ByteStreamer & BS,const MachineLocation & MLoc) const
```

Комментарий исходника

```
EmitDwarfRegOp - Emit a dwarf register operation.
```

<a id="sym-1917970"></a>

## llvm::AsmPrinter::emitCFIInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 446 · prototype

```
void llvm::AsmPrinter::emitCFIInstruction(const MCCFIInstruction & Inst) const
```

Комментарий исходника

```
\brief Emit frame instruction to describe the layout of the frame.
```

<a id="sym-1917971"></a>

## llvm::AsmPrinter::emitDwarfAbbrevs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 449 · prototype

```
void llvm::AsmPrinter::emitDwarfAbbrevs(const std::vector<DIEAbbrev * > & Abbrevs) const
```

Комментарий исходника

```
\brief Emit Dwarf abbreviation table.
```

<a id="sym-1917972"></a>

## llvm::AsmPrinter::emitDwarfDIE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 452 · prototype

```
void llvm::AsmPrinter::emitDwarfDIE(const DIE & Die) const
```

Комментарий исходника

```
\brief Recursively emit Dwarf DIE tree.
```

<a id="sym-1917973"></a>

## llvm::AsmPrinter::PrintSpecial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 467 · prototype

```
void llvm::AsmPrinter::PrintSpecial(const MachineInstr * MI,raw_ostream & OS,const char * Code) const
```

Комментарий исходника

```
Print information related to the specified machine instr that is
independent of the operand, and may be independent of the instr itself.
This can be useful for portably encoding the comment character or other
bits of target-specific knowledge into the asmstrings.  The syntax used is
${:comment}.  Targets can override this to add support for their own
strange codes.
```

<a id="sym-1917974"></a>

## llvm::AsmPrinter::PrintAsmOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 473 · prototype

```
bool llvm::AsmPrinter::PrintAsmOperand(const MachineInstr * MI,unsigned OpNo,unsigned AsmVariant,const char * ExtraCode,raw_ostream & OS)
```

Комментарий исходника

```
Print the specified operand of MI, an INLINEASM instruction, using the
specified assembler variant.  Targets should override this to format as
appropriate.  This method can return true if the operand is erroneous.
```

<a id="sym-1917975"></a>

## llvm::AsmPrinter::PrintAsmMemoryOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 481 · prototype

```
bool llvm::AsmPrinter::PrintAsmMemoryOperand(const MachineInstr * MI,unsigned OpNo,unsigned AsmVariant,const char * ExtraCode,raw_ostream & OS)
```

Комментарий исходника

```
Print the specified operand of MI, an INLINEASM instruction, using the
specified assembler variant as an address. Targets should override this to
format as appropriate.  This method can return true if the operand is
erroneous.
```

<a id="sym-1917976"></a>

## llvm::AsmPrinter::emitInlineAsmStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 487 · prototype

```
void llvm::AsmPrinter::emitInlineAsmStart() const
```

Комментарий исходника

```
Let the target do anything it needs to do before emitting inlineasm.
\p StartInfo - the subtarget info before parsing inline asm
```

<a id="sym-1917977"></a>

## llvm::AsmPrinter::emitInlineAsmEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 495 · prototype

```
void llvm::AsmPrinter::emitInlineAsmEnd(const MCSubtargetInfo & StartInfo,const MCSubtargetInfo * EndInfo) const
```

Комментарий исходника

```
Let the target do anything it needs to do after emitting inlineasm.
This callback can be used restore the original mode in case the
inlineasm contains directives to switch modes.
\p StartInfo - the original subtarget info before inline asm
\p EndInfo   - the final subtarget info after parsing the inline asm,
or NULL if the value is unknown.
```

<a id="sym-1917978"></a>

## llvm::AsmPrinter::EmitFunctionHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 506 · prototype

```
void llvm::AsmPrinter::EmitFunctionHeader()
```

Комментарий исходника

```
This method emits the header for the current function.
```

<a id="sym-1917979"></a>

## llvm::AsmPrinter::EmitInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 510 · prototype

```
void llvm::AsmPrinter::EmitInlineAsm(StringRef Str,const MCSubtargetInfo & STI,const MCTargetOptions & MCOptions,const MDNode * LocMDNode=nullptr,InlineAsm::AsmDialect AsmDialect=InlineAsm::AD_ATT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917980"></a>

## llvm::AsmPrinter::EmitInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 517 · prototype

```
void llvm::AsmPrinter::EmitInlineAsm(const MachineInstr * MI) const
```

Комментарий исходника

```
This method formats and emits the specified machine instruction that is an
inline asm.
```

<a id="sym-1917981"></a>

## llvm::AsmPrinter::EmitVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 525 · prototype

```
void llvm::AsmPrinter::EmitVisibility(MCSymbol * Sym,unsigned Visibility,bool IsDefinition=true) const
```

Комментарий исходника

```
This emits visibility information about symbol, if this is suported by the
target.
```

<a id="sym-1917982"></a>

## llvm::AsmPrinter::EmitLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 528 · prototype

```
void llvm::AsmPrinter::EmitLinkage(const GlobalValue * GV,MCSymbol * GVSym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917983"></a>

## llvm::AsmPrinter::EmitJumpTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 530 · prototype

```
void llvm::AsmPrinter::EmitJumpTableEntry(const MachineJumpTableInfo * MJTI,const MachineBasicBlock * MBB,unsigned uid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1917984"></a>

## llvm::AsmPrinter::EmitLLVMUsedList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 532 · prototype

```
void llvm::AsmPrinter::EmitLLVMUsedList(const ConstantArray * InitList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917985"></a>

## llvm::AsmPrinter::EmitModuleIdents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 534 · prototype

```
void llvm::AsmPrinter::EmitModuleIdents(Module & M)
```

Комментарий исходника

```
Emit llvm.ident metadata in an '.ident' directive.
```

<a id="sym-1917986"></a>

## llvm::AsmPrinter::EmitXXStructorList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 535 · prototype

```
void llvm::AsmPrinter::EmitXXStructorList(const Constant * List,bool isCtor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917987"></a>

## llvm::AsmPrinter::GetOrCreateGCPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/AsmPrinter.h, строка 536 · prototype

```
GCMetadataPrinter * llvm::AsmPrinter::GetOrCreateGCPrinter(GCStrategy & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1917988"></a>

## llvm::BasicTTIImplBase::getScalarizationOverhead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 47 · function

```
unsigned llvm::BasicTTIImplBase::getScalarizationOverhead(Type * Ty,bool Insert,bool Extract)
```

AST · строки 47–61

```
48 Вызывает assert(Ty->isVectorTy() && "Can only scalarize vectors")
49 Объявляет — unsigned Cost = 0;
51 Цикл — for (int i = 0, e = Ty->getVectorNumElements(); i < e; ++i)
52   Если (Insert)
53     Обновляет Cost операцией += с static_cast<T *>(this) ->getVectorInstrCost(Instruction::InsertElement, Ty, i)
55   Если (Extract)
56     Обновляет Cost операцией += с static_cast<T *>(this) ->getVectorInstrCost(Instruction::ExtractElement, Ty, i)
60 Возвращает Cost
```

<a id="sym-1917989"></a>

## llvm::BasicTTIImplBase::getAltShuffleOverhead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 64 · function

```
unsigned llvm::BasicTTIImplBase::getAltShuffleOverhead(Type * Ty)
```

AST · строки 64–81

```
65 Вызывает assert(Ty->isVectorTy() && "Can only shuffle vectors")
66 Объявляет — unsigned Cost = 0;
74 Цикл — for (int i = 0, e = Ty->getVectorNumElements(); i < e; ++i)
75   Обновляет Cost операцией += с static_cast<T *>(this) ->getVectorInstrCost(Instruction::InsertElement, Ty, i)
77   Обновляет Cost операцией += с static_cast<T *>(this) ->getVectorInstrCost(Instruction::ExtractElement, Ty, i)
80 Возвращает Cost
```

<a id="sym-1917990"></a>

## llvm::BasicTTIImplBase::getST

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 84 · function

```
const TargetSubtargetInfo * llvm::BasicTTIImplBase::getST() const
```

AST · строки 84–86

```
85 Возвращает static_cast<const T *>(this)->getST()
```

<a id="sym-1917991"></a>

## llvm::BasicTTIImplBase::getTLI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 89 · function

```
const TargetLoweringBase * llvm::BasicTTIImplBase::getTLI() const
```

AST · строки 89–91

```
90 Возвращает static_cast<const T *>(this)->getTLI()
```

<a id="sym-1917992"></a>

## llvm::BasicTTIImplBase::BasicTTIImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 94 · function

```
llvm::BasicTTIImplBase::BasicTTIImplBase(const TargetMachine * TM,const DataLayout & DL)
```

AST · строки 94–95

```
95 Инициализирует — : BaseT(DL)
95 Пустое тело функции.
```

<a id="sym-1917993"></a>

## llvm::BasicTTIImplBase::BasicTTIImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 101 · function

```
llvm::BasicTTIImplBase::BasicTTIImplBase(const BasicTTIImplBase & Arg)
```

AST · строки 101–102

```
102 Инициализирует — : BaseT(static_cast<const BaseT &>(Arg))
102 Пустое тело функции.
```

<a id="sym-1917994"></a>

## llvm::BasicTTIImplBase::BasicTTIImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 103 · function

```
llvm::BasicTTIImplBase::BasicTTIImplBase(BasicTTIImplBase && Arg)
```

AST · строки 103–104

```
104 Инициализирует — : BaseT(std::move(static_cast<BaseT &>(Arg)))
104 Пустое тело функции.
```

<a id="sym-1917995"></a>

## llvm::BasicTTIImplBase::hasBranchDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 109 · function

```
bool llvm::BasicTTIImplBase::hasBranchDivergence()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-1917996"></a>

## llvm::BasicTTIImplBase::isSourceOfDivergence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 111 · function

```
bool llvm::BasicTTIImplBase::isSourceOfDivergence(const Value * V)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-1917997"></a>

## llvm::BasicTTIImplBase::isLegalAddImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 113 · function

```
bool llvm::BasicTTIImplBase::isLegalAddImmediate(int64_t imm)
```

AST · строки 113–115

```
114 Возвращает getTLI()->isLegalAddImmediate(imm)
```

<a id="sym-1917998"></a>

## llvm::BasicTTIImplBase::isLegalICmpImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 117 · function

```
bool llvm::BasicTTIImplBase::isLegalICmpImmediate(int64_t imm)
```

AST · строки 117–119

```
118 Возвращает getTLI()->isLegalICmpImmediate(imm)
```

<a id="sym-1917999"></a>

## llvm::BasicTTIImplBase::isLegalAddressingMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 121 · function

```
bool llvm::BasicTTIImplBase::isLegalAddressingMode(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

AST · строки 121–130

```
124 Объявляет — TargetLoweringBase::AddrMode AM;
125 Записывает в AM.BaseGV значение BaseGV
126 Записывает в AM.BaseOffs значение BaseOffset
127 Записывает в AM.HasBaseReg значение HasBaseReg
128 Записывает в AM.Scale значение Scale
129 Возвращает getTLI()->isLegalAddressingMode(DL, AM, Ty, AddrSpace)
```

<a id="sym-1918000"></a>

## llvm::BasicTTIImplBase::getScalingFactorCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 132 · function

```
int llvm::BasicTTIImplBase::getScalingFactorCost(Type * Ty,GlobalValue * BaseGV,int64_t BaseOffset,bool HasBaseReg,int64_t Scale,unsigned AddrSpace)
```

AST · строки 132–140

```
134 Объявляет — TargetLoweringBase::AddrMode AM;
135 Записывает в AM.BaseGV значение BaseGV
136 Записывает в AM.BaseOffs значение BaseOffset
137 Записывает в AM.HasBaseReg значение HasBaseReg
138 Записывает в AM.Scale значение Scale
139 Возвращает getTLI()->getScalingFactorCost(DL, AM, Ty, AddrSpace)
```

