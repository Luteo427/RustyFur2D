# Записи 1921001–1922000

[По модулям](README.md) · [Предыдущий том](symbols-1921.md) · [Следующий том](symbols-1923.md)

<a id="sym-1921001"></a>

## llvm::SUnitIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 631 · function

```
bool llvm::SUnitIterator::operator ==(const SUnitIterator & x) const
```

Результат определяет оператор == для левого операнда Operand и правого операнда x.Operand.

AST · строки 631–633

```
632 Возвращает Operand == x.Operand
```

<a id="sym-1921002"></a>

## llvm::SUnitIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 634 · function

```
bool llvm::SUnitIterator::operator !=(const SUnitIterator & x) const
```

AST · строки 634–634

```
634 Возвращает !operator==(x)
```

<a id="sym-1921003"></a>

## llvm::SUnitIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 636 · function

```
pointer llvm::SUnitIterator::operator *() const
```

AST · строки 636–638

```
637 Возвращает Node->Preds[Operand].getSUnit()
```

<a id="sym-1921004"></a>

## llvm::SUnitIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 639 · function

```
pointer llvm::SUnitIterator::operator ->() const
```

AST с фрагментами · строки 639–639

```
639 Возвращает operator*()
```

<a id="sym-1921005"></a>

## llvm::SUnitIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 641 · function

```
SUnitIterator & llvm::SUnitIterator::operator ++()
```

Границы Ctags · строки 641–644

```
642 Операция — ++Operand
643 Возвращает *this
```

<a id="sym-1921006"></a>

## llvm::SUnitIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 645 · function

```
SUnitIterator llvm::SUnitIterator::operator ++(int)
```

AST · строки 645–647

```
646 Объявляет — SUnitIterator tmp = *this;
646 Операция — ++*this
646 Возвращает tmp
```

<a id="sym-1921007"></a>

## llvm::SUnitIterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 649 · function

```
SUnitIterator llvm::SUnitIterator::begin(SUnit * N)
```

Возвращает результат SUnitIterator с аргументами N, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–649

```
649 Возвращает SUnitIterator(N, 0)
```

<a id="sym-1921008"></a>

## llvm::SUnitIterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 650 · function

```
SUnitIterator llvm::SUnitIterator::end(SUnit * N)
```

AST · строки 650–652

```
651 Возвращает SUnitIterator(N, (unsigned)N->Preds.size())
```

<a id="sym-1921009"></a>

## llvm::SUnitIterator::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 654 · function

```
unsigned llvm::SUnitIterator::getOperand() const
```

AST · строки 654–654

```
654 Возвращает Operand
```

<a id="sym-1921010"></a>

## llvm::SUnitIterator::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 655 · function

```
const SUnit * llvm::SUnitIterator::getNode() const
```

AST · строки 655–655

```
655 Возвращает Node
```

<a id="sym-1921011"></a>

## llvm::SUnitIterator::isCtrlDep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 657 · function

```
bool llvm::SUnitIterator::isCtrlDep() const
```

AST · строки 657–659

```
658 Возвращает getSDep().isCtrl()
```

<a id="sym-1921012"></a>

## llvm::SUnitIterator::isArtificialDep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 660 · function

```
bool llvm::SUnitIterator::isArtificialDep() const
```

AST · строки 660–662

```
661 Возвращает getSDep().isArtificial()
```

<a id="sym-1921013"></a>

## llvm::SUnitIterator::getSDep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 663 · function

```
const SDep & llvm::SUnitIterator::getSDep() const
```

Возвращает результат индексирования Node->Preds значением Operand. Проверка допустимости индекса внутри оператора [] зависит от типа Node->Preds.

Границы Ctags · строки 663–665

```
664 Возвращает Node->Preds[Operand]
```

<a id="sym-1921014"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 671 · function

```
NodeType * llvm::GraphTraits::getEntryNode(SUnit * N)
```

AST · строки 671–671

```
671 Возвращает N
```

<a id="sym-1921015"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 672 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат SUnitIterator::begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–674

```
673 Возвращает SUnitIterator::begin(N)
```

<a id="sym-1921016"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 675 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат SUnitIterator::end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–677

```
676 Возвращает SUnitIterator::end(N)
```

<a id="sym-1921017"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 682 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(ScheduleDAG * G)
```

Возвращает результат G->SUnits.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–684

```
683 Возвращает G->SUnits.begin()
```

<a id="sym-1921018"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 685 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(ScheduleDAG * G)
```

Возвращает результат G->SUnits.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–687

```
686 Возвращает G->SUnits.end()
```

<a id="sym-1921019"></a>

## llvm::ScheduleDAGTopologicalSort::DFS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 711 · prototype

```
void llvm::ScheduleDAGTopologicalSort::DFS(const SUnit * SU,int UpperBound,bool & HasLoop)
```

Комментарий исходника

```
DFS - make a DFS traversal and mark all nodes affected by the
edge insertion. These nodes will later get new topological indexes
by means of the Shift method.
```

<a id="sym-1921020"></a>

## llvm::ScheduleDAGTopologicalSort::Shift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 715 · prototype

```
void llvm::ScheduleDAGTopologicalSort::Shift(BitVector & Visited,int LowerBound,int UpperBound)
```

Комментарий исходника

```
Shift - reassign topological indexes for the nodes in the DAG
to preserve the topological ordering.
```

<a id="sym-1921021"></a>

## llvm::ScheduleDAGTopologicalSort::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 718 · prototype

```
void llvm::ScheduleDAGTopologicalSort::Allocate(int n,int index)
```

Комментарий исходника

```
Allocate - assign the topological index to the node n.
```

<a id="sym-1921022"></a>

## llvm::ScheduleDAGTopologicalSort::ScheduleDAGTopologicalSort

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 721 · prototype

```
llvm::ScheduleDAGTopologicalSort::ScheduleDAGTopologicalSort(std::vector<SUnit> & SUnits,SUnit * ExitSU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921023"></a>

## llvm::ScheduleDAGTopologicalSort::InitDAGTopologicalSorting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 725 · prototype

```
void llvm::ScheduleDAGTopologicalSort::InitDAGTopologicalSorting()
```

Комментарий исходника

```
InitDAGTopologicalSorting - create the initial topological
ordering from the DAG to be scheduled.
```

<a id="sym-1921024"></a>

## llvm::ScheduleDAGTopologicalSort::IsReachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 728 · prototype

```
bool llvm::ScheduleDAGTopologicalSort::IsReachable(const SUnit * SU,const SUnit * TargetSU)
```

Комментарий исходника

```
IsReachable - Checks if SU is reachable from TargetSU.
```

<a id="sym-1921025"></a>

## llvm::ScheduleDAGTopologicalSort::WillCreateCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 731 · prototype

```
bool llvm::ScheduleDAGTopologicalSort::WillCreateCycle(SUnit * TargetSU,SUnit * SU)
```

Комментарий исходника

```
WillCreateCycle - Return true if addPred(TargetSU, SU) creates a cycle.
```

<a id="sym-1921026"></a>

## llvm::ScheduleDAGTopologicalSort::AddPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 735 · prototype

```
void llvm::ScheduleDAGTopologicalSort::AddPred(SUnit * Y,SUnit * X)
```

Комментарий исходника

```
AddPred - Updates the topological ordering to accommodate an edge
to be added from SUnit X to SUnit Y.
```

<a id="sym-1921027"></a>

## llvm::ScheduleDAGTopologicalSort::RemovePred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 740 · prototype

```
void llvm::ScheduleDAGTopologicalSort::RemovePred(SUnit * M,SUnit * N)
```

Комментарий исходника

```
RemovePred - Updates the topological ordering to accommodate an
an edge to be removed from the specified node N from the predecessors
of the current node M.
```

<a id="sym-1921028"></a>

## llvm::ScheduleDAGTopologicalSort::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 744 · function

```
iterator llvm::ScheduleDAGTopologicalSort::begin()
```

Возвращает результат Index2Node.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–744

```
744 Возвращает Index2Node.begin()
```

<a id="sym-1921029"></a>

## llvm::ScheduleDAGTopologicalSort::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 745 · function

```
const_iterator llvm::ScheduleDAGTopologicalSort::begin() const
```

Возвращает результат Index2Node.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–745

```
745 Возвращает Index2Node.begin()
```

<a id="sym-1921030"></a>

## llvm::ScheduleDAGTopologicalSort::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 746 · function

```
iterator llvm::ScheduleDAGTopologicalSort::end()
```

Возвращает результат Index2Node.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–746

```
746 Возвращает Index2Node.end()
```

<a id="sym-1921031"></a>

## llvm::ScheduleDAGTopologicalSort::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 747 · function

```
const_iterator llvm::ScheduleDAGTopologicalSort::end() const
```

Возвращает результат Index2Node.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–747

```
747 Возвращает Index2Node.end()
```

<a id="sym-1921032"></a>

## llvm::ScheduleDAGTopologicalSort::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 751 · function

```
reverse_iterator llvm::ScheduleDAGTopologicalSort::rbegin()
```

Возвращает результат Index2Node.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–751

```
751 Возвращает Index2Node.rbegin()
```

<a id="sym-1921033"></a>

## llvm::ScheduleDAGTopologicalSort::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 752 · function

```
const_reverse_iterator llvm::ScheduleDAGTopologicalSort::rbegin() const
```

Возвращает результат Index2Node.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–752

```
752 Возвращает Index2Node.rbegin()
```

<a id="sym-1921034"></a>

## llvm::ScheduleDAGTopologicalSort::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 753 · function

```
reverse_iterator llvm::ScheduleDAGTopologicalSort::rend()
```

Возвращает результат Index2Node.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–753

```
753 Возвращает Index2Node.rend()
```

<a id="sym-1921035"></a>

## llvm::ScheduleDAGTopologicalSort::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 754 · function

```
const_reverse_iterator llvm::ScheduleDAGTopologicalSort::rend() const
```

Возвращает результат Index2Node.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–754

```
754 Возвращает Index2Node.rend()
```

<a id="sym-1921036"></a>

## llvm::VReg2SUnit::VReg2SUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 38 · function

```
llvm::VReg2SUnit::VReg2SUnit(unsigned reg,SUnit * su)
```

AST · строки 38–38

```
38 Инициализирует — : VirtReg(reg), SU(su)
38 Пустое тело функции.
```

<a id="sym-1921037"></a>

## llvm::VReg2SUnit::getSparseSetIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 40 · function

```
unsigned llvm::VReg2SUnit::getSparseSetIndex() const
```

Возвращает результат TargetRegisterInfo::virtReg2Index с аргументами VirtReg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает TargetRegisterInfo::virtReg2Index(VirtReg)
```

<a id="sym-1921038"></a>

## llvm::PhysRegSUOper::PhysRegSUOper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 52 · function

```
llvm::PhysRegSUOper::PhysRegSUOper(SUnit * su,int op,unsigned R)
```

AST · строки 52–52

```
52 Инициализирует — : SU(su), OpIdx(op), Reg(R)
52 Пустое тело функции.
```

<a id="sym-1921039"></a>

## llvm::PhysRegSUOper::getSparseSetIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 54 · function

```
unsigned llvm::PhysRegSUOper::getSparseSetIndex() const
```

AST · строки 54–54

```
54 Возвращает Reg
```

<a id="sym-1921040"></a>

## llvm::ScheduleDAGInstrs::ScheduleDAGInstrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 155 · prototype

```
llvm::ScheduleDAGInstrs::ScheduleDAGInstrs(MachineFunction & mf,const MachineLoopInfo * mli,bool IsPostRAFlag,bool RemoveKillFlags=false,LiveIntervals * LIS=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921041"></a>

## llvm::ScheduleDAGInstrs::~ScheduleDAGInstrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 161 · function

```
llvm::ScheduleDAGInstrs::~ScheduleDAGInstrs()
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1921042"></a>

## llvm::ScheduleDAGInstrs::isPostRA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 163 · function

```
bool llvm::ScheduleDAGInstrs::isPostRA() const
```

AST · строки 163–163

```
163 Возвращает IsPostRA
```

<a id="sym-1921043"></a>

## llvm::ScheduleDAGInstrs::getLIS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 166 · function

```
LiveIntervals * llvm::ScheduleDAGInstrs::getLIS() const
```

AST · строки 166–166

```
166 Возвращает LIS
```

<a id="sym-1921044"></a>

## llvm::ScheduleDAGInstrs::getSchedModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 169 · function

```
const TargetSchedModel * llvm::ScheduleDAGInstrs::getSchedModel() const
```

Применяет унарный оператор & к SchedModel и возвращает результат.

AST · строки 169–169

```
169 Возвращает &SchedModel
```

<a id="sym-1921045"></a>

## llvm::ScheduleDAGInstrs::getSchedClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 172 · function

```
const MCSchedClassDesc * llvm::ScheduleDAGInstrs::getSchedClass(SUnit * SU) const
```

AST · строки 172–176

```
173 Если (!SU->SchedClass && SchedModel.hasInstrSchedModel())
174   Записывает в SU->SchedClass значение SchedModel.resolveSchedClass(SU->getInstr())
175 Возвращает SU->SchedClass
```

<a id="sym-1921046"></a>

## llvm::ScheduleDAGInstrs::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 179 · function

```
MachineBasicBlock::iterator llvm::ScheduleDAGInstrs::begin() const
```

AST · строки 179–179

```
179 Возвращает RegionBegin
```

<a id="sym-1921047"></a>

## llvm::ScheduleDAGInstrs::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 182 · function

```
MachineBasicBlock::iterator llvm::ScheduleDAGInstrs::end() const
```

AST · строки 182–182

```
182 Возвращает RegionEnd
```

<a id="sym-1921048"></a>

## llvm::ScheduleDAGInstrs::newSUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 185 · prototype

```
SUnit * llvm::ScheduleDAGInstrs::newSUnit(MachineInstr * MI)
```

[Разбор связанной реализации](symbols-1922.md#sym-1921069)

Комментарий исходника

```
newSUnit - Creates a new SUnit and return a ptr to it.
```

<a id="sym-1921049"></a>

## llvm::ScheduleDAGInstrs::getSUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 188 · prototype

```
SUnit * llvm::ScheduleDAGInstrs::getSUnit(MachineInstr * MI) const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921070)

Комментарий исходника

```
getSUnit - Return an existing SUnit for this MI, or NULL.
```

<a id="sym-1921050"></a>

## llvm::ScheduleDAGInstrs::startBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 191 · prototype

```
void llvm::ScheduleDAGInstrs::startBlock(MachineBasicBlock * BB)
```

Комментарий исходника

```
startBlock - Prepare to perform scheduling in the given block.
```

<a id="sym-1921051"></a>

## llvm::ScheduleDAGInstrs::finishBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 194 · prototype

```
void llvm::ScheduleDAGInstrs::finishBlock()
```

Комментарий исходника

```
finishBlock - Clean up after scheduling in the given block.
```

<a id="sym-1921052"></a>

## llvm::ScheduleDAGInstrs::enterRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 197 · prototype

```
void llvm::ScheduleDAGInstrs::enterRegion(MachineBasicBlock * bb,MachineBasicBlock::iterator begin,MachineBasicBlock::iterator end,unsigned regioninstrs)
```

Комментарий исходника

```
Initialize the scheduler state for the next scheduling region.
```

<a id="sym-1921053"></a>

## llvm::ScheduleDAGInstrs::exitRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 203 · prototype

```
void llvm::ScheduleDAGInstrs::exitRegion()
```

Комментарий исходника

```
Notify that the scheduler has finished scheduling the current region.
```

<a id="sym-1921054"></a>

## llvm::ScheduleDAGInstrs::buildSchedGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 207 · prototype

```
void llvm::ScheduleDAGInstrs::buildSchedGraph(AliasAnalysis * AA,RegPressureTracker * RPTracker=nullptr,PressureDiffs * PDiffs=nullptr)
```

Комментарий исходника

```
buildSchedGraph - Build SUnits from the MachineBasicBlock that we are
input.
```

<a id="sym-1921055"></a>

## llvm::ScheduleDAGInstrs::addSchedBarrierDeps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 218 · prototype

```
void llvm::ScheduleDAGInstrs::addSchedBarrierDeps()
```

Комментарий исходника

```
addSchedBarrierDeps - Add dependencies from instructions in the current
list of instructions being scheduled to scheduling barrier. We want to
make sure instructions which define registers that are either used by
the terminator or are live-out are properly scheduled. This is
especially important when the definition latency of the return value(s)
are too high to be hidden by the branch or when the liveout registers
used by instructions in the fallthrough block.
```

<a id="sym-1921056"></a>

## llvm::ScheduleDAGInstrs::schedule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 225 · prototype

```
void llvm::ScheduleDAGInstrs::schedule()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1921057"></a>

## llvm::ScheduleDAGInstrs::finalizeSchedule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 229 · function

```
void llvm::ScheduleDAGInstrs::finalizeSchedule()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-1921058"></a>

## llvm::ScheduleDAGInstrs::dumpNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 231 · prototype

```
void llvm::ScheduleDAGInstrs::dumpNode(const SUnit * SU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921059"></a>

## llvm::ScheduleDAGInstrs::getGraphNodeLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 234 · prototype

```
std::string llvm::ScheduleDAGInstrs::getGraphNodeLabel(const SUnit * SU) const
```

Комментарий исходника

```
Return a label for a DAG node that points to an instruction.
```

<a id="sym-1921060"></a>

## llvm::ScheduleDAGInstrs::getDAGName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 237 · prototype

```
std::string llvm::ScheduleDAGInstrs::getDAGName() const
```

Комментарий исходника

```
Return a label for the region of code covered by the DAG.
```

<a id="sym-1921061"></a>

## llvm::ScheduleDAGInstrs::fixupKills

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 240 · prototype

```
void llvm::ScheduleDAGInstrs::fixupKills(MachineBasicBlock * MBB)
```

Комментарий исходника

```
\brief Fix register kill flags that scheduling has made invalid.
```

<a id="sym-1921062"></a>

## llvm::ScheduleDAGInstrs::initSUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 242 · prototype

```
void llvm::ScheduleDAGInstrs::initSUnits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921063"></a>

## llvm::ScheduleDAGInstrs::addPhysRegDataDeps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 243 · prototype

```
void llvm::ScheduleDAGInstrs::addPhysRegDataDeps(SUnit * SU,unsigned OperIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921064"></a>

## llvm::ScheduleDAGInstrs::addPhysRegDeps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 244 · prototype

```
void llvm::ScheduleDAGInstrs::addPhysRegDeps(SUnit * SU,unsigned OperIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921065"></a>

## llvm::ScheduleDAGInstrs::addVRegDefDeps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 245 · prototype

```
void llvm::ScheduleDAGInstrs::addVRegDefDeps(SUnit * SU,unsigned OperIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921066"></a>

## llvm::ScheduleDAGInstrs::addVRegUseDeps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 246 · prototype

```
void llvm::ScheduleDAGInstrs::addVRegUseDeps(SUnit * SU,unsigned OperIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921067"></a>

## llvm::ScheduleDAGInstrs::startBlockForKills

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 249 · prototype

```
void llvm::ScheduleDAGInstrs::startBlockForKills(MachineBasicBlock * BB)
```

Комментарий исходника

```
\brief PostRA helper for rewriting kill flags.
```

<a id="sym-1921068"></a>

## llvm::ScheduleDAGInstrs::toggleKillFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 255 · prototype

```
bool llvm::ScheduleDAGInstrs::toggleKillFlag(MachineInstr * MI,MachineOperand & MO)
```

Комментарий исходника

```
\brief Toggle a register operand kill flag.

Other adjustments may be made to the instruction if necessary. Return
true if the operand has been deleted, false if not.
```

<a id="sym-1921069"></a>

## llvm::ScheduleDAGInstrs::newSUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 259 · function

```
SUnit * llvm::ScheduleDAGInstrs::newSUnit(MachineInstr * MI)
```

AST · строки 259–268

```
260 Ветка препроцессора — #ifndef NDEBUG
261   Объявляет — const SUnit *Addr = SUnits.empty() ? nullptr : &SUnits[0];
263 Вызывает SUnits.emplace_back(MI, (unsigned)SUnits.size())
264 Вызывает assert((Addr == nullptr || Addr == &SUnits[0]) && "SUnits std::vector reallocated on the fly!")
266 Записывает в SUnits.back().OrigNode значение &SUnits.back()
267 Возвращает &SUnits.back()
```

<a id="sym-1921070"></a>

## llvm::ScheduleDAGInstrs::getSUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAGInstrs.h, строка 271 · function

```
SUnit * llvm::ScheduleDAGInstrs::getSUnit(MachineInstr * MI) const
```

AST · строки 271–276

```
272 Объявляет — DenseMap<MachineInstr*, SUnit*>::const_iterator I = MISUnitMap.find(MI);
273 Если (I == MISUnitMap.end())
274   Возвращает nullptr
275 Возвращает I->second
```

<a id="sym-1921071"></a>

## llvm::ILPValue::ILPValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 41 · function

```
llvm::ILPValue::ILPValue(unsigned count,unsigned length)
```

AST · строки 41–42

```
41 Инициализирует — : InstrCount(count), Length(length)
42 Пустое тело функции.
```

<a id="sym-1921072"></a>

## llvm::ILPValue::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 45 · function

```
bool llvm::ILPValue::operator <(ILPValue RHS) const
```

AST · строки 45–48

```
46 Возвращает (uint64_t)InstrCount * RHS.Length < (uint64_t)Length * RHS.InstrCount
```

<a id="sym-1921073"></a>

## llvm::ILPValue::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 49 · function

```
bool llvm::ILPValue::operator >(ILPValue RHS) const
```

AST · строки 49–51

```
50 Возвращает RHS < *this
```

<a id="sym-1921074"></a>

## llvm::ILPValue::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 52 · function

```
bool llvm::ILPValue::operator <=(ILPValue RHS) const
```

AST · строки 52–55

```
53 Возвращает (uint64_t)InstrCount * RHS.Length <= (uint64_t)Length * RHS.InstrCount
```

<a id="sym-1921075"></a>

## llvm::ILPValue::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 56 · function

```
bool llvm::ILPValue::operator >=(ILPValue RHS) const
```

AST · строки 56–58

```
57 Возвращает RHS <= *this
```

<a id="sym-1921076"></a>

## llvm::ILPValue::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 60 · prototype

```
void llvm::ILPValue::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921077"></a>

## llvm::ILPValue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 62 · prototype

```
void llvm::ILPValue::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921078"></a>

## llvm::SchedDFSResult::NodeData::NodeData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 81 · function

```
llvm::SchedDFSResult::NodeData::NodeData()
```

AST · строки 81–81

```
81 Инициализирует — : InstrCount(0), SubtreeID(InvalidSubtreeID)
81 Пустое тело функции.
```

<a id="sym-1921079"></a>

## llvm::SchedDFSResult::TreeData::TreeData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 89 · function

```
llvm::SchedDFSResult::TreeData::TreeData()
```

AST · строки 89–89

```
89 Инициализирует — : ParentTreeID(InvalidSubtreeID), SubInstrCount(0)
89 Пустое тело функции.
```

<a id="sym-1921080"></a>

## llvm::SchedDFSResult::Connection::Connection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 97 · function

```
llvm::SchedDFSResult::Connection::Connection(unsigned tree,unsigned level)
```

AST · строки 97–97

```
97 Инициализирует — : TreeID(tree), Level(level)
97 Пустое тело функции.
```

<a id="sym-1921081"></a>

## llvm::SchedDFSResult::SchedDFSResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 117 · function

```
llvm::SchedDFSResult::SchedDFSResult(bool IsBU,unsigned lim)
```

AST · строки 117–118

```
118 Инициализирует — : IsBottomUp(IsBU), SubtreeLimit(lim)
118 Пустое тело функции.
```

<a id="sym-1921082"></a>

## llvm::SchedDFSResult::getSubtreeLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 121 · function

```
unsigned llvm::SchedDFSResult::getSubtreeLimit() const
```

AST · строки 121–121

```
121 Возвращает SubtreeLimit
```

<a id="sym-1921083"></a>

## llvm::SchedDFSResult::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 126 · function

```
bool llvm::SchedDFSResult::empty() const
```

Возвращает результат DFSNodeData.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает DFSNodeData.empty()
```

<a id="sym-1921084"></a>

## llvm::SchedDFSResult::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 129 · function

```
void llvm::SchedDFSResult::clear()
```

AST · строки 129–134

```
130 Вызывает DFSNodeData.clear()
131 Вызывает DFSTreeData.clear()
132 Вызывает SubtreeConnections.clear()
133 Вызывает SubtreeConnectLevels.clear()
```

<a id="sym-1921085"></a>

## llvm::SchedDFSResult::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 137 · function

```
void llvm::SchedDFSResult::resize(unsigned NumSUnits)
```

Передаёт управление DFSNodeData.resize с аргументами NumSUnits. Сам вызов записан как отдельная инструкция.

AST · строки 137–139

```
138 Вызывает DFSNodeData.resize(NumSUnits)
```

<a id="sym-1921086"></a>

## llvm::SchedDFSResult::compute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 142 · prototype

```
void llvm::SchedDFSResult::compute(ArrayRef<SUnit> SUnits)
```

Комментарий исходника

```
\brief Compute various metrics for the DAG with given roots.
```

<a id="sym-1921087"></a>

## llvm::SchedDFSResult::getNumInstrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 146 · function

```
unsigned llvm::SchedDFSResult::getNumInstrs(const SUnit * SU) const
```

AST · строки 146–148

```
147 Возвращает DFSNodeData[SU->NodeNum].InstrCount
```

<a id="sym-1921088"></a>

## llvm::SchedDFSResult::getNumSubInstrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 152 · function

```
unsigned llvm::SchedDFSResult::getNumSubInstrs(unsigned SubtreeID) const
```

AST · строки 152–154

```
153 Возвращает DFSTreeData[SubtreeID].SubInstrCount
```

<a id="sym-1921089"></a>

## llvm::SchedDFSResult::getILP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 159 · function

```
ILPValue llvm::SchedDFSResult::getILP(const SUnit * SU) const
```

AST · строки 159–161

```
160 Возвращает ILPValue(DFSNodeData[SU->NodeNum].InstrCount, 1 + SU->getDepth())
```

<a id="sym-1921090"></a>

## llvm::SchedDFSResult::getNumSubtrees

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 164 · function

```
unsigned llvm::SchedDFSResult::getNumSubtrees() const
```

Возвращает результат SubtreeConnectLevels.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает SubtreeConnectLevels.size()
```

<a id="sym-1921091"></a>

## llvm::SchedDFSResult::getSubtreeID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 170 · function

```
unsigned llvm::SchedDFSResult::getSubtreeID(const SUnit * SU) const
```

AST · строки 170–175

```
171 Если (empty())
172   Возвращает 0
173 Вызывает assert(SU->NodeNum < DFSNodeData.size() && "New Node")
174 Возвращает DFSNodeData[SU->NodeNum].SubtreeID
```

<a id="sym-1921092"></a>

## llvm::SchedDFSResult::getSubtreeLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 181 · function

```
unsigned llvm::SchedDFSResult::getSubtreeLevel(unsigned SubtreeID) const
```

Возвращает результат индексирования SubtreeConnectLevels значением SubtreeID. Проверка допустимости индекса внутри оператора [] зависит от типа SubtreeConnectLevels.

AST · строки 181–183

```
182 Возвращает SubtreeConnectLevels[SubtreeID]
```

<a id="sym-1921093"></a>

## llvm::SchedDFSResult::scheduleTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 187 · prototype

```
void llvm::SchedDFSResult::scheduleTree(unsigned SubtreeID)
```

Комментарий исходника

```
\brief Scheduler callback to update SubtreeConnectLevels when a tree is
initially scheduled.
```

<a id="sym-1921094"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDFS.h, строка 190 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const ILPValue & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921095"></a>

## llvm::ScheduleHazardRecognizer::ScheduleHazardRecognizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 34 · function

```
llvm::ScheduleHazardRecognizer::ScheduleHazardRecognizer()
```

AST · строки 34–34

```
34 Инициализирует — : MaxLookAhead(0)
34 Пустое тело функции.
```

<a id="sym-1921096"></a>

## llvm::ScheduleHazardRecognizer::~ScheduleHazardRecognizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 35 · prototype

```
llvm::ScheduleHazardRecognizer::~ScheduleHazardRecognizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921097"></a>

## llvm::ScheduleHazardRecognizer::getMaxLookAhead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 43 · function

```
unsigned llvm::ScheduleHazardRecognizer::getMaxLookAhead() const
```

AST · строки 43–43

```
43 Возвращает MaxLookAhead
```

<a id="sym-1921098"></a>

## llvm::ScheduleHazardRecognizer::isEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 45 · function

```
bool llvm::ScheduleHazardRecognizer::isEnabled() const
```

Результат определяет оператор != для левого операнда MaxLookAhead и правого операнда 0.

AST · строки 45–45

```
45 Возвращает MaxLookAhead != 0
```

<a id="sym-1921099"></a>

## llvm::ScheduleHazardRecognizer::atIssueLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 51 · function

```
bool llvm::ScheduleHazardRecognizer::atIssueLimit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1921100"></a>

## llvm::ScheduleHazardRecognizer::getHazardType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 60 · function

```
HazardType llvm::ScheduleHazardRecognizer::getHazardType(SUnit * m,int Stalls=0)
```

AST · строки 60–62

```
61 Возвращает NoHazard
```

<a id="sym-1921101"></a>

## llvm::ScheduleHazardRecognizer::Reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 67 · function

```
void llvm::ScheduleHazardRecognizer::Reset()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1921102"></a>

## llvm::ScheduleHazardRecognizer::EmitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 71 · function

```
void llvm::ScheduleHazardRecognizer::EmitInstruction(SUnit *)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1921103"></a>

## llvm::ScheduleHazardRecognizer::PreEmitNoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 78 · function

```
unsigned llvm::ScheduleHazardRecognizer::PreEmitNoops(SUnit *)
```

AST · строки 78–80

```
79 Возвращает 0
```

<a id="sym-1921104"></a>

## llvm::ScheduleHazardRecognizer::ShouldPreferAnother

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 85 · function

```
bool llvm::ScheduleHazardRecognizer::ShouldPreferAnother(SUnit *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–87

```
86 Возвращает false
```

<a id="sym-1921105"></a>

## llvm::ScheduleHazardRecognizer::AdvanceCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 94 · function

```
void llvm::ScheduleHazardRecognizer::AdvanceCycle()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1921106"></a>

## llvm::ScheduleHazardRecognizer::RecedeCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 99 · function

```
void llvm::ScheduleHazardRecognizer::RecedeCycle()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1921107"></a>

## llvm::ScheduleHazardRecognizer::EmitNoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleHazardRecognizer.h, строка 103 · function

```
void llvm::ScheduleHazardRecognizer::EmitNoop()
```

Передаёт управление AdvanceCycle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает AdvanceCycle()
```

<a id="sym-1921108"></a>

## llvm::RegisterScheduler::RegisterScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 42 · function

```
llvm::RegisterScheduler::RegisterScheduler(const char * N,const char * D,FunctionPassCtor C)
```

AST · строки 42–44

```
43 Инициализирует — : MachinePassRegistryNode(N, D, (MachinePassCtor)C)
44 Вызывает Registry.Add(this)
```

<a id="sym-1921109"></a>

## llvm::RegisterScheduler::~RegisterScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 45 · function

```
llvm::RegisterScheduler::~RegisterScheduler()
```

Передаёт управление Registry.Remove с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает Registry.Remove(this)
```

<a id="sym-1921110"></a>

## llvm::RegisterScheduler::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 50 · function

```
RegisterScheduler * llvm::RegisterScheduler::getNext() const
```

AST · строки 50–52

```
51 Возвращает (RegisterScheduler *)MachinePassRegistryNode::getNext()
```

<a id="sym-1921111"></a>

## llvm::RegisterScheduler::getList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 53 · function

```
RegisterScheduler * llvm::RegisterScheduler::getList()
```

AST · строки 53–55

```
54 Возвращает (RegisterScheduler *)Registry.getList()
```

<a id="sym-1921112"></a>

## llvm::RegisterScheduler::getDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 56 · function

```
FunctionPassCtor llvm::RegisterScheduler::getDefault()
```

AST · строки 56–58

```
57 Возвращает (FunctionPassCtor)Registry.getDefault()
```

<a id="sym-1921113"></a>

## llvm::RegisterScheduler::setDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 59 · function

```
void llvm::RegisterScheduler::setDefault(FunctionPassCtor C)
```

AST · строки 59–61

```
60 Вызывает Registry.setDefault((MachinePassCtor)C)
```

<a id="sym-1921114"></a>

## llvm::RegisterScheduler::setListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 62 · function

```
void llvm::RegisterScheduler::setListener(MachinePassRegistryListener * L)
```

Передаёт управление Registry.setListener с аргументами L. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает Registry.setListener(L)
```

<a id="sym-1921115"></a>

## llvm::createBURRListDAGScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 69 · prototype

```
ScheduleDAGSDNodes * llvm::createBURRListDAGScheduler(SelectionDAGISel * IS,CodeGenOpt::Level OptLevel)
```

Комментарий исходника

```
createBURRListDAGScheduler - This creates a bottom up register usage
reduction list scheduler.
```

<a id="sym-1921116"></a>

## llvm::createSourceListDAGScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 74 · prototype

```
ScheduleDAGSDNodes * llvm::createSourceListDAGScheduler(SelectionDAGISel * IS,CodeGenOpt::Level OptLevel)
```

Комментарий исходника

```
createBURRListDAGScheduler - This creates a bottom up list scheduler that
schedules nodes in source code order when possible.
```

<a id="sym-1921117"></a>

## llvm::createHybridListDAGScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 81 · prototype

```
ScheduleDAGSDNodes * llvm::createHybridListDAGScheduler(SelectionDAGISel * IS,CodeGenOpt::Level)
```

Комментарий исходника

```
createHybridListDAGScheduler - This creates a bottom up register pressure
aware list scheduler that make use of latency information to avoid stalls
for long latency instructions in low register pressure mode. In high
register pressure mode it schedules to reduce register pressure.
```

<a id="sym-1921118"></a>

## llvm::createILPListDAGScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 88 · prototype

```
ScheduleDAGSDNodes * llvm::createILPListDAGScheduler(SelectionDAGISel * IS,CodeGenOpt::Level)
```

Комментарий исходника

```
createILPListDAGScheduler - This creates a bottom up register pressure
aware list scheduler that tries to increase instruction level parallelism
in low register pressure mode. In high register pressure mode it schedules
to reduce register pressure.
```

<a id="sym-1921119"></a>

## llvm::createFastDAGScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 93 · prototype

```
ScheduleDAGSDNodes * llvm::createFastDAGScheduler(SelectionDAGISel * IS,CodeGenOpt::Level OptLevel)
```

Комментарий исходника

```
createFastDAGScheduler - This creates a "fast" scheduler.
```

<a id="sym-1921120"></a>

## llvm::createVLIWDAGScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 99 · prototype

```
ScheduleDAGSDNodes * llvm::createVLIWDAGScheduler(SelectionDAGISel * IS,CodeGenOpt::Level OptLevel)
```

Комментарий исходника

```
createVLIWDAGScheduler - Scheduler for VLIW targets. This creates top down
DFA driven list scheduler with clustering heuristic to control
register pressure.
```

<a id="sym-1921121"></a>

## llvm::createDefaultScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 103 · prototype

```
ScheduleDAGSDNodes * llvm::createDefaultScheduler(SelectionDAGISel * IS,CodeGenOpt::Level OptLevel)
```

Комментарий исходника

```
createDefaultScheduler - This creates an instruction scheduler appropriate
for the target.
```

<a id="sym-1921122"></a>

## llvm::createDAGLinearizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SchedulerRegistry.h, строка 108 · prototype

```
ScheduleDAGSDNodes * llvm::createDAGLinearizer(SelectionDAGISel * IS,CodeGenOpt::Level OptLevel)
```

Комментарий исходника

```
createDAGLinearizer - This creates a "no-scheduling" scheduler which
linearize the DAG using topological order.
```

<a id="sym-1921123"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::Scoreboard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 50 · function

```
llvm::ScoreboardHazardRecognizer::Scoreboard::Scoreboard()
```

AST · строки 50–50

```
50 Инициализирует — :Data(nullptr), Depth(0), Head(0)
50 Пустое тело функции.
```

<a id="sym-1921124"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::~Scoreboard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 51 · function

```
llvm::ScoreboardHazardRecognizer::Scoreboard::~Scoreboard()
```

AST · строки 51–53

```
52 Операция — delete[] Data
```

<a id="sym-1921125"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::getDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 55 · function

```
size_t llvm::ScoreboardHazardRecognizer::Scoreboard::getDepth() const
```

AST · строки 55–55

```
55 Возвращает Depth
```

<a id="sym-1921126"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 56 · function

```
unsigned & llvm::ScoreboardHazardRecognizer::Scoreboard::operator [](size_t idx) const
```

Границы Ctags · строки 56–62

```
58 Вызывает assert(Depth && !(Depth & (Depth - 1)) && "Scoreboard was not initialized properly!")
61 Возвращает Data[(Head + idx) & (Depth-1)]
```

<a id="sym-1921127"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 64 · function

```
void llvm::ScoreboardHazardRecognizer::Scoreboard::reset(size_t d=1)
```

AST · строки 64–72

```
65 Если (!Data)
66   Записывает в Depth значение d
67   Записывает в Data значение new unsigned[Depth]
70 Вызывает memset(Data, 0, Depth * sizeof(Data[0]))
71 Записывает в Head значение 0
```

<a id="sym-1921128"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 74 · function

```
void llvm::ScoreboardHazardRecognizer::Scoreboard::advance()
```

AST · строки 74–76

```
75 Записывает в Head значение (Head + 1) & (Depth-1)
```

<a id="sym-1921129"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::recede

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 78 · function

```
void llvm::ScoreboardHazardRecognizer::Scoreboard::recede()
```

AST · строки 78–80

```
79 Записывает в Head значение (Head - 1) & (Depth-1)
```

<a id="sym-1921130"></a>

## llvm::ScoreboardHazardRecognizer::Scoreboard::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 83 · prototype

```
void llvm::ScoreboardHazardRecognizer::Scoreboard::dump() const
```

Комментарий исходника

```
Print the scoreboard.
```

<a id="sym-1921131"></a>

## llvm::ScoreboardHazardRecognizer::ScoreboardHazardRecognizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 107 · prototype

```
llvm::ScoreboardHazardRecognizer::ScoreboardHazardRecognizer(const InstrItineraryData * ItinData,const ScheduleDAG * DAG,const char * ParentDebugType="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1921132"></a>

## llvm::ScoreboardHazardRecognizer::atIssueLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 113 · prototype

```
bool llvm::ScoreboardHazardRecognizer::atIssueLimit() const
```

Комментарий исходника

```
atIssueLimit - Return true if no more instructions may be issued in this
cycle.
```

<a id="sym-1921133"></a>

## llvm::ScoreboardHazardRecognizer::getHazardType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 117 · prototype

```
HazardType llvm::ScoreboardHazardRecognizer::getHazardType(SUnit * SU,int Stalls)
```

Комментарий исходника

```
Stalls provides an cycle offset at which SU will be scheduled. It will be
negative for bottom-up scheduling.
```

<a id="sym-1921134"></a>

## llvm::ScoreboardHazardRecognizer::Reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 118 · prototype

```
void llvm::ScoreboardHazardRecognizer::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921135"></a>

## llvm::ScoreboardHazardRecognizer::EmitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 119 · prototype

```
void llvm::ScoreboardHazardRecognizer::EmitInstruction(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921136"></a>

## llvm::ScoreboardHazardRecognizer::AdvanceCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 120 · prototype

```
void llvm::ScoreboardHazardRecognizer::AdvanceCycle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921137"></a>

## llvm::ScoreboardHazardRecognizer::RecedeCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScoreboardHazardRecognizer.h, строка 121 · prototype

```
void llvm::ScoreboardHazardRecognizer::RecedeCycle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921138"></a>

## llvm::SDVTListNode::SDVTListNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 56 · function

```
llvm::SDVTListNode::SDVTListNode(const FoldingSetNodeIDRef ID,const EVT * VT,unsigned int Num)
```

AST · строки 56–59

```
56 Инициализирует — : FastID(ID), VTs(VT), NumVTs(Num)
58 Записывает в HashValue значение ID.ComputeHash()
```

<a id="sym-1921139"></a>

## llvm::SDVTListNode::getSDVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 60 · function

```
SDVTList llvm::SDVTListNode::getSDVTList()
```

AST · строки 60–63

```
61 Объявляет — SDVTList result = {VTs, NumVTs};
62 Возвращает result
```

<a id="sym-1921140"></a>

## llvm::FoldingSetTrait::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 69 · function

```
void llvm::FoldingSetTrait::Profile(const SDVTListNode & X,FoldingSetNodeID & ID)
```

Выполняет присваивание ID из X.FastID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–71

```
70 Записывает в ID значение X.FastID
```

<a id="sym-1921141"></a>

## llvm::FoldingSetTrait::Equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 72 · function

```
bool llvm::FoldingSetTrait::Equals(const SDVTListNode & X,const FoldingSetNodeID & ID,unsigned IDHash,FoldingSetNodeID & TempID)
```

AST · строки 72–77

```
74 Если (X.HashValue != IDHash)
75   Возвращает false
76 Возвращает ID == X.FastID
```

<a id="sym-1921142"></a>

## llvm::FoldingSetTrait::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 78 · function

```
unsigned llvm::FoldingSetTrait::ComputeHash(const SDVTListNode & X,FoldingSetNodeID & TempID)
```

AST · строки 78–80

```
79 Возвращает X.HashValue
```

<a id="sym-1921143"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 87 · function

```
SDNode * llvm::ilist_traits::createSentinel() const
```

AST · строки 87–89

```
88 Возвращает static_cast<SDNode*>(&Sentinel)
```

<a id="sym-1921144"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 90 · function

```
void llvm::ilist_traits::destroySentinel(SDNode *)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1921145"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 92 · function

```
SDNode * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает createSentinel()
```

<a id="sym-1921146"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 93 · function

```
SDNode * llvm::ilist_traits::ensureHead(SDNode *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает createSentinel()
```

<a id="sym-1921147"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 94 · function

```
void llvm::ilist_traits::noteHead(SDNode *,SDNode *)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1921148"></a>

## llvm::ilist_traits::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 96 · function

```
void llvm::ilist_traits::deleteNode(SDNode *)
```

Передаёт управление llvm_unreachable с аргументами "ilist_traits<SDNode> shouldn't see a deleteNode call!". Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает llvm_unreachable("ilist_traits<SDNode> shouldn't see a deleteNode call!")
```

<a id="sym-1921149"></a>

## llvm::ilist_traits::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 100 · prototype

```
void llvm::ilist_traits::createNode(const SDNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921150"></a>

## llvm::SDDbgInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 121 · prototype

```
void llvm::SDDbgInfo::operator =(const SDDbgInfo &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1921151"></a>

## llvm::SDDbgInfo::SDDbgInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 122 · prototype

```
llvm::SDDbgInfo::SDDbgInfo(const SDDbgInfo &)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1921152"></a>

## llvm::SDDbgInfo::SDDbgInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 124 · function

```
llvm::SDDbgInfo::SDDbgInfo()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1921153"></a>

## llvm::SDDbgInfo::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 126 · function

```
void llvm::SDDbgInfo::add(SDDbgValue * V,const SDNode * Node,bool isParameter)
```

AST · строки 126–132

```
127 Если (isParameter)
128   Вызывает ByvalParmDbgValues.push_back(V)
129 Иначе
129   Вызывает DbgValues.push_back(V)
130 Если (Node)
131   Вызывает DbgValMap[Node].push_back(V)
```

<a id="sym-1921154"></a>

## llvm::SDDbgInfo::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 136 · prototype

```
void llvm::SDDbgInfo::erase(const SDNode * Node)
```

Комментарий исходника

```
\brief Invalidate all DbgValues attached to the node and remove
it from the Node-to-DbgValues map.
```

<a id="sym-1921155"></a>

## llvm::SDDbgInfo::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 138 · function

```
void llvm::SDDbgInfo::clear()
```

AST · строки 138–143

```
139 Вызывает DbgValMap.clear()
140 Вызывает DbgValues.clear()
141 Вызывает ByvalParmDbgValues.clear()
142 Вызывает Alloc.Reset()
```

<a id="sym-1921156"></a>

## llvm::SDDbgInfo::getAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 145 · function

```
BumpPtrAllocator & llvm::SDDbgInfo::getAlloc()
```

Границы Ctags · строки 145–145

```
145 Возвращает Alloc
```

<a id="sym-1921157"></a>

## llvm::SDDbgInfo::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 147 · function

```
bool llvm::SDDbgInfo::empty() const
```

AST · строки 147–149

```
148 Возвращает DbgValues.empty() && ByvalParmDbgValues.empty()
```

<a id="sym-1921158"></a>

## llvm::SDDbgInfo::getSDDbgValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 151 · function

```
ArrayRef<SDDbgValue * > llvm::SDDbgInfo::getSDDbgValues(const SDNode * Node)
```

AST · строки 151–156

```
152 Объявляет — DbgValMapType::iterator I = DbgValMap.find(Node);
153 Если (I != DbgValMap.end())
154   Возвращает I->second
155 Возвращает ArrayRef<SDDbgValue*>()
```

<a id="sym-1921159"></a>

## llvm::SDDbgInfo::DbgBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 159 · function

```
DbgIterator llvm::SDDbgInfo::DbgBegin()
```

Возвращает результат DbgValues.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает DbgValues.begin()
```

<a id="sym-1921160"></a>

## llvm::SDDbgInfo::DbgEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 160 · function

```
DbgIterator llvm::SDDbgInfo::DbgEnd()
```

Возвращает результат DbgValues.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает DbgValues.end()
```

<a id="sym-1921161"></a>

## llvm::SDDbgInfo::ByvalParmDbgBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 161 · function

```
DbgIterator llvm::SDDbgInfo::ByvalParmDbgBegin()
```

Возвращает результат ByvalParmDbgValues.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает ByvalParmDbgValues.begin()
```

<a id="sym-1921162"></a>

## llvm::SDDbgInfo::ByvalParmDbgEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 162 · function

```
DbgIterator llvm::SDDbgInfo::ByvalParmDbgEnd()
```

Возвращает результат ByvalParmDbgValues.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает ByvalParmDbgValues.end()
```

<a id="sym-1921163"></a>

## llvm::checkForCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 166 · prototype

```
void llvm::checkForCycles(const SelectionDAG * DAG,bool force=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921164"></a>

## llvm::SelectionDAG::DAGUpdateListener::DAGUpdateListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 229 · function

```
llvm::SelectionDAG::DAGUpdateListener::DAGUpdateListener(SelectionDAG & D)
```

AST · строки 229–232

```
230 Инициализирует — : Next(D.UpdateListeners), DAG(D)
231 Записывает в DAG.UpdateListeners значение this
```

<a id="sym-1921165"></a>

## llvm::SelectionDAG::DAGUpdateListener::~DAGUpdateListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 234 · function

```
llvm::SelectionDAG::DAGUpdateListener::~DAGUpdateListener()
```

AST · строки 234–238

```
235 Вызывает assert(DAG.UpdateListeners == this && "DAGUpdateListeners must be destroyed in LIFO order")
237 Записывает в DAG.UpdateListeners значение Next
```

<a id="sym-1921166"></a>

## llvm::SelectionDAG::DAGUpdateListener::NodeDeleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 242 · prototype

```
void llvm::SelectionDAG::DAGUpdateListener::NodeDeleted(SDNode * N,SDNode * E)
```

Комментарий исходника

```
The node N that was deleted and, if E is not null, an
equivalent node E that replaced it.
```

<a id="sym-1921167"></a>

## llvm::SelectionDAG::DAGUpdateListener::NodeUpdated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 245 · prototype

```
void llvm::SelectionDAG::DAGUpdateListener::NodeUpdated(SDNode * N)
```

Комментарий исходника

```
The node N that was updated.
```

<a id="sym-1921168"></a>

## llvm::SelectionDAG::setSubgraphColorHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 265 · prototype

```
bool llvm::SelectionDAG::setSubgraphColorHelper(SDNode * N,const char * Color,DenseSet<SDNode * > & visited,int level,bool & printed)
```

Комментарий исходника

```
Implementation of setSubgraphColor.
Return whether we had to truncate the search.
```

<a id="sym-1921169"></a>

## llvm::SelectionDAG::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 269 · prototype

```
void llvm::SelectionDAG::operator =(const SelectionDAG &)
```

Явное объявление · строки 269–269

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1921170"></a>

## llvm::SelectionDAG::SelectionDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 270 · prototype

```
llvm::SelectionDAG::SelectionDAG(const SelectionDAG &)
```

Явное объявление · строки 270–270

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1921171"></a>

## llvm::SelectionDAG::SelectionDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 273 · prototype

```
llvm::SelectionDAG::SelectionDAG(const TargetMachine & TM,llvm::CodeGenOpt::Level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921172"></a>

## llvm::SelectionDAG::~SelectionDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 274 · prototype

```
llvm::SelectionDAG::~SelectionDAG()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921173"></a>

## llvm::SelectionDAG::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 277 · prototype

```
void llvm::SelectionDAG::init(MachineFunction & mf)
```

Комментарий исходника

```
Prepare this SelectionDAG to process code in the given MachineFunction.
```

<a id="sym-1921174"></a>

## llvm::SelectionDAG::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 281 · prototype

```
void llvm::SelectionDAG::clear()
```

Комментарий исходника

```
Clear state and free memory necessary to make this
SelectionDAG ready to process a new block.
```

<a id="sym-1921175"></a>

## llvm::SelectionDAG::getMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 283 · function

```
MachineFunction & llvm::SelectionDAG::getMachineFunction() const
```

Границы Ctags · строки 283–283

```
283 Возвращает *MF
```

<a id="sym-1921176"></a>

## llvm::SelectionDAG::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 284 · function

```
const DataLayout & llvm::SelectionDAG::getDataLayout() const
```

Возвращает результат MF->getDataLayout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 284–284

```
284 Возвращает MF->getDataLayout()
```

<a id="sym-1921177"></a>

## llvm::SelectionDAG::getTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 285 · function

```
const TargetMachine & llvm::SelectionDAG::getTarget() const
```

Границы Ctags · строки 285–285

```
285 Возвращает TM
```

<a id="sym-1921178"></a>

## llvm::SelectionDAG::getSubtarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 286 · function

```
const TargetSubtargetInfo & llvm::SelectionDAG::getSubtarget() const
```

Возвращает результат MF->getSubtarget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 286–286

```
286 Возвращает MF->getSubtarget()
```

<a id="sym-1921179"></a>

## llvm::SelectionDAG::getTargetLoweringInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 287 · function

```
const TargetLowering & llvm::SelectionDAG::getTargetLoweringInfo() const
```

Границы Ctags · строки 287–287

```
287 Возвращает *TLI
```

<a id="sym-1921180"></a>

## llvm::SelectionDAG::getSelectionDAGInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 288 · function

```
const TargetSelectionDAGInfo & llvm::SelectionDAG::getSelectionDAGInfo() const
```

Границы Ctags · строки 288–288

```
288 Возвращает *TSI
```

<a id="sym-1921181"></a>

## llvm::SelectionDAG::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 289 · function

```
LLVMContext * llvm::SelectionDAG::getContext() const
```

AST · строки 289–289

```
289 Возвращает Context
```

<a id="sym-1921182"></a>

## llvm::SelectionDAG::viewGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 292 · prototype

```
void llvm::SelectionDAG::viewGraph(const std::string & Title)
```

Комментарий исходника

```
Pop up a GraphViz/gv window with the DAG rendered using 'dot'.
```

<a id="sym-1921183"></a>

## llvm::SelectionDAG::viewGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 293 · prototype

```
void llvm::SelectionDAG::viewGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921184"></a>

## llvm::SelectionDAG::clearGraphAttrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 301 · prototype

```
void llvm::SelectionDAG::clearGraphAttrs()
```

Комментарий исходника

```
Clear all previously defined node graph attributes.
Intended to be used from a debugging tool (eg. gdb).
```

<a id="sym-1921185"></a>

## llvm::SelectionDAG::setGraphAttrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 304 · prototype

```
void llvm::SelectionDAG::setGraphAttrs(const SDNode * N,const char * Attrs)
```

Комментарий исходника

```
Set graph attributes for a node. (eg. "color=red".)
```

<a id="sym-1921186"></a>

## llvm::SelectionDAG::getGraphAttrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 308 · prototype

```
const std::string llvm::SelectionDAG::getGraphAttrs(const SDNode * N) const
```

Комментарий исходника

```
Get graph attributes for a node. (eg. "color=red".)
Used from getNodeAttributes.
```

<a id="sym-1921187"></a>

## llvm::SelectionDAG::setGraphColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 311 · prototype

```
void llvm::SelectionDAG::setGraphColor(const SDNode * N,const char * Color)
```

Комментарий исходника

```
Convenience for setting node color attribute.
```

<a id="sym-1921188"></a>

## llvm::SelectionDAG::setSubgraphColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 314 · prototype

```
void llvm::SelectionDAG::setSubgraphColor(SDNode * N,const char * Color)
```

Комментарий исходника

```
Convenience for setting subgraph color attribute.
```

<a id="sym-1921189"></a>

## llvm::SelectionDAG::allnodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 317 · function

```
allnodes_const_iterator llvm::SelectionDAG::allnodes_begin() const
```

Возвращает результат AllNodes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает AllNodes.begin()
```

<a id="sym-1921190"></a>

## llvm::SelectionDAG::allnodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 318 · function

```
allnodes_const_iterator llvm::SelectionDAG::allnodes_end() const
```

Возвращает результат AllNodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает AllNodes.end()
```

<a id="sym-1921191"></a>

## llvm::SelectionDAG::allnodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 320 · function

```
allnodes_iterator llvm::SelectionDAG::allnodes_begin()
```

Возвращает результат AllNodes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает AllNodes.begin()
```

<a id="sym-1921192"></a>

## llvm::SelectionDAG::allnodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 321 · function

```
allnodes_iterator llvm::SelectionDAG::allnodes_end()
```

Возвращает результат AllNodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает AllNodes.end()
```

<a id="sym-1921193"></a>

## llvm::SelectionDAG::allnodes_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 322 · function

```
ilist<SDNode>::size_type llvm::SelectionDAG::allnodes_size() const
```

Возвращает результат AllNodes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–324

```
323 Возвращает AllNodes.size()
```

<a id="sym-1921194"></a>

## llvm::SelectionDAG::allnodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 326 · function

```
iterator_range<allnodes_iterator> llvm::SelectionDAG::allnodes()
```

AST · строки 326–328

```
327 Возвращает iterator_range<allnodes_iterator>(allnodes_begin(), allnodes_end())
```

<a id="sym-1921195"></a>

## llvm::SelectionDAG::allnodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 329 · function

```
iterator_range<allnodes_const_iterator> llvm::SelectionDAG::allnodes() const
```

AST · строки 329–332

```
330 Возвращает iterator_range<allnodes_const_iterator>(allnodes_begin(), allnodes_end())
```

<a id="sym-1921196"></a>

## llvm::SelectionDAG::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 335 · function

```
const SDValue & llvm::SelectionDAG::getRoot() const
```

Границы Ctags · строки 335–335

```
335 Возвращает Root
```

<a id="sym-1921197"></a>

## llvm::SelectionDAG::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 338 · function

```
SDValue llvm::SelectionDAG::getEntryNode() const
```

AST · строки 338–340

```
339 Возвращает SDValue(const_cast<SDNode *>(&EntryNode), 0)
```

<a id="sym-1921198"></a>

## llvm::SelectionDAG::setRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 344 · function

```
const SDValue & llvm::SelectionDAG::setRoot(SDValue N)
```

Границы Ctags · строки 344–353

```
345 Вызывает assert((!N.getNode() || N.getValueType() == MVT::Other) && "DAG root value is not a chain!")
347 Если (N.getNode())
348   Вызывает checkForCycles(N.getNode(), this)
349 Записывает в Root значение N
350 Если (N.getNode())
351   Вызывает checkForCycles(this)
352 Возвращает Root
```

<a id="sym-1921199"></a>

## llvm::SelectionDAG::Combine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 359 · prototype

```
void llvm::SelectionDAG::Combine(CombineLevel Level,AliasAnalysis & AA,CodeGenOpt::Level OptLevel)
```

Комментарий исходника

```
This iterates over the nodes in the SelectionDAG, folding
certain types of nodes together, or eliminating superfluous nodes.  The
Level argument controls whether Combine is allowed to produce nodes and
types that are illegal on the target.
```

<a id="sym-1921200"></a>

## llvm::SelectionDAG::LegalizeTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 368 · prototype

```
bool llvm::SelectionDAG::LegalizeTypes()
```

Комментарий исходника

```
This transforms the SelectionDAG into a SelectionDAG that
only uses types natively supported by the target.
Returns "true" if it made any changes.

Note that this is an involved process that may invalidate pointers into
the graph.
```

<a id="sym-1921201"></a>

## llvm::SelectionDAG::Legalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 376 · prototype

```
void llvm::SelectionDAG::Legalize()
```

Комментарий исходника

```
This transforms the SelectionDAG into a SelectionDAG that is
compatible with the target instruction selector, as indicated by the
TargetLowering object.

Note that this is an involved process that may invalidate pointers into
the graph.
```

<a id="sym-1921202"></a>

## llvm::SelectionDAG::LegalizeOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 397 · prototype

```
bool llvm::SelectionDAG::LegalizeOp(SDNode * N,SmallSetVector<SDNode *,16> & UpdatedNodes)
```

Комментарий исходника

```
\brief Transforms a SelectionDAG node and any operands to it into a node
that is compatible with the target instruction selector, as indicated by
the TargetLowering object.

\returns true if \c N is a valid, legal node after calling this.

This essentially runs a single recursive walk of the \c Legalize process
over the given node (and its operands). This can be used to incrementally
legalize the DAG. All of the nodes which are directly replaced,
potentially including N, are added to the output parameter \c
UpdatedNodes so that the delta to the DAG can be understood by the
caller.

When this returns false, N has been legalized in a way that make the
pointer passed in no longer valid. It may have even been deleted from the
DAG, and so it shouldn't be used further. When this returns true, the
N passed in is a legal node, and can be immediately processed as such.
This may still have done some work on the DAG, and will still populate
UpdatedNodes with any new nodes replacing those originally in the DAG.
```

<a id="sym-1921203"></a>

## llvm::SelectionDAG::LegalizeVectors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 410 · prototype

```
bool llvm::SelectionDAG::LegalizeVectors()
```

Комментарий исходника

```
This transforms the SelectionDAG into a SelectionDAG
that only uses vector math operations supported by the target.  This is
necessary as a separate step from Legalize because unrolling a vector
operation can introduce illegal types, which requires running
LegalizeTypes again.

This returns true if it made any changes; in that case, LegalizeTypes
is called again before Legalize.

Note that this is an involved process that may invalidate pointers into
the graph.
```

<a id="sym-1921204"></a>

## llvm::SelectionDAG::RemoveDeadNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 413 · prototype

```
void llvm::SelectionDAG::RemoveDeadNodes()
```

Комментарий исходника

```
This method deletes all unreachable nodes in the SelectionDAG.
```

<a id="sym-1921205"></a>

## llvm::SelectionDAG::DeleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 417 · prototype

```
void llvm::SelectionDAG::DeleteNode(SDNode * N)
```

Комментарий исходника

```
Remove the specified node from the system.  This node must
have no referrers.
```

<a id="sym-1921206"></a>

## llvm::SelectionDAG::getVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 420 · prototype

```
SDVTList llvm::SelectionDAG::getVTList(EVT VT)
```

Комментарий исходника

```
Return an SDVTList that represents the list of values specified.
```

<a id="sym-1921207"></a>

## llvm::SelectionDAG::getVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 421 · prototype

```
SDVTList llvm::SelectionDAG::getVTList(EVT VT1,EVT VT2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921208"></a>

## llvm::SelectionDAG::getVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 422 · prototype

```
SDVTList llvm::SelectionDAG::getVTList(EVT VT1,EVT VT2,EVT VT3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921209"></a>

## llvm::SelectionDAG::getVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 423 · prototype

```
SDVTList llvm::SelectionDAG::getVTList(EVT VT1,EVT VT2,EVT VT3,EVT VT4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921210"></a>

## llvm::SelectionDAG::getVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 424 · prototype

```
SDVTList llvm::SelectionDAG::getVTList(ArrayRef<EVT> VTs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921211"></a>

## llvm::SelectionDAG::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 429 · prototype

```
SDValue llvm::SelectionDAG::getConstant(uint64_t Val,SDLoc DL,EVT VT,bool isTarget=false,bool isOpaque=false)
```

Употребления имени в той же области · [строка 438](symbols-1922.md#sym-1921215) · [строка 442](symbols-1922.md#sym-1921216) · [строка 446](symbols-1922.md#sym-1921217)

Комментарий исходника

```
===--------------------------------------------------------------------===//
Node creation methods.
```

<a id="sym-1921212"></a>

## llvm::SelectionDAG::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 431 · prototype

```
SDValue llvm::SelectionDAG::getConstant(const APInt & Val,SDLoc DL,EVT VT,bool isTarget=false,bool isOpaque=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 438](symbols-1922.md#sym-1921215) · [строка 442](symbols-1922.md#sym-1921216) · [строка 446](symbols-1922.md#sym-1921217)

<a id="sym-1921213"></a>

## llvm::SelectionDAG::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 433 · prototype

```
SDValue llvm::SelectionDAG::getConstant(const ConstantInt & Val,SDLoc DL,EVT VT,bool isTarget=false,bool isOpaque=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 438](symbols-1922.md#sym-1921215) · [строка 442](symbols-1922.md#sym-1921216) · [строка 446](symbols-1922.md#sym-1921217)

<a id="sym-1921214"></a>

## llvm::SelectionDAG::getIntPtrConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 435 · prototype

```
SDValue llvm::SelectionDAG::getIntPtrConstant(uint64_t Val,SDLoc DL,bool isTarget=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921215"></a>

## llvm::SelectionDAG::getTargetConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 436 · function

```
SDValue llvm::SelectionDAG::getTargetConstant(uint64_t Val,SDLoc DL,EVT VT,bool isOpaque=false)
```

Возвращает результат getConstant с аргументами Val, DL, VT, true, isOpaque. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает getConstant(Val, DL, VT, true, isOpaque)
```

<a id="sym-1921216"></a>

## llvm::SelectionDAG::getTargetConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 440 · function

```
SDValue llvm::SelectionDAG::getTargetConstant(const APInt & Val,SDLoc DL,EVT VT,bool isOpaque=false)
```

Возвращает результат getConstant с аргументами Val, DL, VT, true, isOpaque. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает getConstant(Val, DL, VT, true, isOpaque)
```

<a id="sym-1921217"></a>

## llvm::SelectionDAG::getTargetConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 444 · function

```
SDValue llvm::SelectionDAG::getTargetConstant(const ConstantInt & Val,SDLoc DL,EVT VT,bool isOpaque=false)
```

Возвращает результат getConstant с аргументами Val, DL, VT, true, isOpaque. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает getConstant(Val, DL, VT, true, isOpaque)
```

<a id="sym-1921218"></a>

## llvm::SelectionDAG::getConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 450 · prototype

```
SDValue llvm::SelectionDAG::getConstantFP(double Val,SDLoc DL,EVT VT,bool isTarget=false)
```

Употребления имени в той же области · [строка 456](symbols-1922.md#sym-1921221) · [строка 459](symbols-1922.md#sym-1921222) · [строка 462](symbols-1922.md#sym-1921223)

Комментарий исходника

```
The forms below that take a double should only be used for simple
constants that can be exactly represented in VT.  No checks are made.
```

<a id="sym-1921219"></a>

## llvm::SelectionDAG::getConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 451 · prototype

```
SDValue llvm::SelectionDAG::getConstantFP(const APFloat & Val,SDLoc DL,EVT VT,bool isTarget=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 456](symbols-1922.md#sym-1921221) · [строка 459](symbols-1922.md#sym-1921222) · [строка 462](symbols-1922.md#sym-1921223)

<a id="sym-1921220"></a>

## llvm::SelectionDAG::getConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 453 · prototype

```
SDValue llvm::SelectionDAG::getConstantFP(const ConstantFP & CF,SDLoc DL,EVT VT,bool isTarget=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 456](symbols-1922.md#sym-1921221) · [строка 459](symbols-1922.md#sym-1921222) · [строка 462](symbols-1922.md#sym-1921223)

<a id="sym-1921221"></a>

## llvm::SelectionDAG::getTargetConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 455 · function

```
SDValue llvm::SelectionDAG::getTargetConstantFP(double Val,SDLoc DL,EVT VT)
```

Возвращает результат getConstantFP с аргументами Val, DL, VT, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–457

```
456 Возвращает getConstantFP(Val, DL, VT, true)
```

<a id="sym-1921222"></a>

## llvm::SelectionDAG::getTargetConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 458 · function

```
SDValue llvm::SelectionDAG::getTargetConstantFP(const APFloat & Val,SDLoc DL,EVT VT)
```

Возвращает результат getConstantFP с аргументами Val, DL, VT, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–460

```
459 Возвращает getConstantFP(Val, DL, VT, true)
```

<a id="sym-1921223"></a>

## llvm::SelectionDAG::getTargetConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 461 · function

```
SDValue llvm::SelectionDAG::getTargetConstantFP(const ConstantFP & Val,SDLoc DL,EVT VT)
```

Возвращает результат getConstantFP с аргументами Val, DL, VT, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–463

```
462 Возвращает getConstantFP(Val, DL, VT, true)
```

<a id="sym-1921224"></a>

## llvm::SelectionDAG::getGlobalAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 464 · prototype

```
SDValue llvm::SelectionDAG::getGlobalAddress(const GlobalValue * GV,SDLoc DL,EVT VT,int64_t offset=0,bool isTargetGA=false,unsigned char TargetFlags=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 470](symbols-1922.md#sym-1921225)

<a id="sym-1921225"></a>

## llvm::SelectionDAG::getTargetGlobalAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 467 · function

```
SDValue llvm::SelectionDAG::getTargetGlobalAddress(const GlobalValue * GV,SDLoc DL,EVT VT,int64_t offset=0,unsigned char TargetFlags=0)
```

Возвращает результат getGlobalAddress с аргументами GV, DL, VT, offset, true, TargetFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–471

```
470 Возвращает getGlobalAddress(GV, DL, VT, offset, true, TargetFlags)
```

<a id="sym-1921226"></a>

## llvm::SelectionDAG::getFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 472 · prototype

```
SDValue llvm::SelectionDAG::getFrameIndex(int FI,EVT VT,bool isTarget=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 474](symbols-1922.md#sym-1921227)

<a id="sym-1921227"></a>

## llvm::SelectionDAG::getTargetFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 473 · function

```
SDValue llvm::SelectionDAG::getTargetFrameIndex(int FI,EVT VT)
```

Возвращает результат getFrameIndex с аргументами FI, VT, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–475

```
474 Возвращает getFrameIndex(FI, VT, true)
```

<a id="sym-1921228"></a>

## llvm::SelectionDAG::getJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 476 · prototype

```
SDValue llvm::SelectionDAG::getJumpTable(int JTI,EVT VT,bool isTarget=false,unsigned char TargetFlags=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 479](symbols-1922.md#sym-1921229)

<a id="sym-1921229"></a>

## llvm::SelectionDAG::getTargetJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 478 · function

```
SDValue llvm::SelectionDAG::getTargetJumpTable(int JTI,EVT VT,unsigned char TargetFlags=0)
```

Возвращает результат getJumpTable с аргументами JTI, VT, true, TargetFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–480

```
479 Возвращает getJumpTable(JTI, VT, true, TargetFlags)
```

<a id="sym-1921230"></a>

## llvm::SelectionDAG::getConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 481 · prototype

```
SDValue llvm::SelectionDAG::getConstantPool(const Constant * C,EVT VT,unsigned Align=0,int Offs=0,bool isT=false,unsigned char TargetFlags=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 487](symbols-1922.md#sym-1921231) · [строка 495](symbols-1922.md#sym-1921233)

<a id="sym-1921231"></a>

## llvm::SelectionDAG::getTargetConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 484 · function

```
SDValue llvm::SelectionDAG::getTargetConstantPool(const Constant * C,EVT VT,unsigned Align=0,int Offset=0,unsigned char TargetFlags=0)
```

Возвращает результат getConstantPool с аргументами C, VT, Align, Offset, true, TargetFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–488

```
487 Возвращает getConstantPool(C, VT, Align, Offset, true, TargetFlags)
```

<a id="sym-1921232"></a>

## llvm::SelectionDAG::getConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 489 · prototype

```
SDValue llvm::SelectionDAG::getConstantPool(MachineConstantPoolValue * C,EVT VT,unsigned Align=0,int Offs=0,bool isT=false,unsigned char TargetFlags=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 487](symbols-1922.md#sym-1921231) · [строка 495](symbols-1922.md#sym-1921233)

<a id="sym-1921233"></a>

## llvm::SelectionDAG::getTargetConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 492 · function

```
SDValue llvm::SelectionDAG::getTargetConstantPool(MachineConstantPoolValue * C,EVT VT,unsigned Align=0,int Offset=0,unsigned char TargetFlags=0)
```

Возвращает результат getConstantPool с аргументами C, VT, Align, Offset, true, TargetFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–496

```
495 Возвращает getConstantPool(C, VT, Align, Offset, true, TargetFlags)
```

<a id="sym-1921234"></a>

## llvm::SelectionDAG::getTargetIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 497 · prototype

```
SDValue llvm::SelectionDAG::getTargetIndex(int Index,EVT VT,int64_t Offset=0,unsigned char TargetFlags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921235"></a>

## llvm::SelectionDAG::getBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 501 · prototype

```
SDValue llvm::SelectionDAG::getBasicBlock(MachineBasicBlock * MBB)
```

Комментарий исходника

```
When generating a branch to a BB, we don't in general know enough
to provide debug info for the BB at that time, so keep this one around.
```

<a id="sym-1921236"></a>

## llvm::SelectionDAG::getBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 502 · prototype

```
SDValue llvm::SelectionDAG::getBasicBlock(MachineBasicBlock * MBB,SDLoc dl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921237"></a>

## llvm::SelectionDAG::getExternalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 503 · prototype

```
SDValue llvm::SelectionDAG::getExternalSymbol(const char * Sym,EVT VT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921238"></a>

## llvm::SelectionDAG::getExternalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 504 · prototype

```
SDValue llvm::SelectionDAG::getExternalSymbol(const char * Sym,SDLoc dl,EVT VT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921239"></a>

## llvm::SelectionDAG::getTargetExternalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 505 · prototype

```
SDValue llvm::SelectionDAG::getTargetExternalSymbol(const char * Sym,EVT VT,unsigned char TargetFlags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921240"></a>

## llvm::SelectionDAG::getMCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 507 · prototype

```
SDValue llvm::SelectionDAG::getMCSymbol(MCSymbol * Sym,EVT VT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921241"></a>

## llvm::SelectionDAG::getValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 509 · prototype

```
SDValue llvm::SelectionDAG::getValueType(EVT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921242"></a>

## llvm::SelectionDAG::getRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 510 · prototype

```
SDValue llvm::SelectionDAG::getRegister(unsigned Reg,EVT VT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921243"></a>

## llvm::SelectionDAG::getRegisterMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 511 · prototype

```
SDValue llvm::SelectionDAG::getRegisterMask(const uint32_t * RegMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921244"></a>

## llvm::SelectionDAG::getEHLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 512 · prototype

```
SDValue llvm::SelectionDAG::getEHLabel(SDLoc dl,SDValue Root,MCSymbol * Label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921245"></a>

## llvm::SelectionDAG::getBlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 513 · prototype

```
SDValue llvm::SelectionDAG::getBlockAddress(const BlockAddress * BA,EVT VT,int64_t Offset=0,bool isTarget=false,unsigned char TargetFlags=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 519](symbols-1922.md#sym-1921246)

<a id="sym-1921246"></a>

## llvm::SelectionDAG::getTargetBlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 516 · function

```
SDValue llvm::SelectionDAG::getTargetBlockAddress(const BlockAddress * BA,EVT VT,int64_t Offset=0,unsigned char TargetFlags=0)
```

Возвращает результат getBlockAddress с аргументами BA, VT, Offset, true, TargetFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–520

```
519 Возвращает getBlockAddress(BA, VT, Offset, true, TargetFlags)
```

<a id="sym-1921247"></a>

## llvm::SelectionDAG::getCopyToReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 522 · function

```
SDValue llvm::SelectionDAG::getCopyToReg(SDValue Chain,SDLoc dl,unsigned Reg,SDValue N)
```

AST · строки 522–525

```
523 Возвращает getNode(ISD::CopyToReg, dl, MVT::Other, Chain, getRegister(Reg, N.getValueType()), N)
```

<a id="sym-1921248"></a>

## llvm::SelectionDAG::getCopyToReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 530 · function

```
SDValue llvm::SelectionDAG::getCopyToReg(SDValue Chain,SDLoc dl,unsigned Reg,SDValue N,SDValue Glue)
```

AST · строки 530–536

```
532 Объявляет — SDVTList VTs = getVTList(MVT::Other, MVT::Glue);
533 Объявляет — SDValue Ops[] = { Chain, getRegister(Reg, N.getValueType()), N, Glue };
534 Возвращает getNode(ISD::CopyToReg, dl, VTs, ArrayRef<SDValue>(Ops, Glue.getNode() ? 4 : 3))
```

<a id="sym-1921249"></a>

## llvm::SelectionDAG::getCopyToReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 539 · function

```
SDValue llvm::SelectionDAG::getCopyToReg(SDValue Chain,SDLoc dl,SDValue Reg,SDValue N,SDValue Glue)
```

AST · строки 539–545

```
541 Объявляет — SDVTList VTs = getVTList(MVT::Other, MVT::Glue);
542 Объявляет — SDValue Ops[] = { Chain, Reg, N, Glue };
543 Возвращает getNode(ISD::CopyToReg, dl, VTs, ArrayRef<SDValue>(Ops, Glue.getNode() ? 4 : 3))
```

<a id="sym-1921250"></a>

## llvm::SelectionDAG::getCopyFromReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 547 · function

```
SDValue llvm::SelectionDAG::getCopyFromReg(SDValue Chain,SDLoc dl,unsigned Reg,EVT VT)
```

AST · строки 547–551

```
548 Объявляет — SDVTList VTs = getVTList(VT, MVT::Other);
549 Объявляет — SDValue Ops[] = { Chain, getRegister(Reg, VT) };
550 Возвращает getNode(ISD::CopyFromReg, dl, VTs, Ops)
```

<a id="sym-1921251"></a>

## llvm::SelectionDAG::getCopyFromReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 556 · function

```
SDValue llvm::SelectionDAG::getCopyFromReg(SDValue Chain,SDLoc dl,unsigned Reg,EVT VT,SDValue Glue)
```

AST · строки 556–562

```
558 Объявляет — SDVTList VTs = getVTList(VT, MVT::Other, MVT::Glue);
559 Объявляет — SDValue Ops[] = { Chain, getRegister(Reg, VT), Glue };
560 Возвращает getNode(ISD::CopyFromReg, dl, VTs, ArrayRef<SDValue>(Ops, Glue.getNode() ? 3 : 2))
```

<a id="sym-1921252"></a>

## llvm::SelectionDAG::getCondCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 564 · prototype

```
SDValue llvm::SelectionDAG::getCondCode(ISD::CondCode Cond)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921253"></a>

## llvm::SelectionDAG::getConvertRndSat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 568 · prototype

```
SDValue llvm::SelectionDAG::getConvertRndSat(EVT VT,SDLoc dl,SDValue Val,SDValue DTy,SDValue STy,SDValue Rnd,SDValue Sat,ISD::CvtCode Code)
```

Комментарий исходника

```
Returns the ConvertRndSat Note: Avoid using this node because it may
disappear in the future and most targets don't support it.
```

<a id="sym-1921254"></a>

## llvm::SelectionDAG::getVectorShuffle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 575 · prototype

```
SDValue llvm::SelectionDAG::getVectorShuffle(EVT VT,SDLoc dl,SDValue N1,SDValue N2,const int * MaskElts)
```

Комментарий исходника

```
Return an ISD::VECTOR_SHUFFLE node. The number of elements in VT,
which must be a vector type, must match the number of mask elements
NumElts. An integer mask element equal to -1 is treated as undefined.
```

<a id="sym-1921255"></a>

## llvm::SelectionDAG::getVectorShuffle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 577 · function

```
SDValue llvm::SelectionDAG::getVectorShuffle(EVT VT,SDLoc dl,SDValue N1,SDValue N2,ArrayRef<int> MaskElts)
```

AST · строки 577–582

```
579 Вызывает assert(VT.getVectorNumElements() == MaskElts.size() && "Must have the same number of vector elements as mask elements!")
581 Возвращает getVectorShuffle(VT, dl, N1, N2, MaskElts.data())
```

<a id="sym-1921256"></a>

## llvm::SelectionDAG::getCommutedVectorShuffle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 588 · prototype

```
SDValue llvm::SelectionDAG::getCommutedVectorShuffle(const ShuffleVectorSDNode & SV)
```

Комментарий исходника

```
\brief Returns an ISD::VECTOR_SHUFFLE node semantically equivalent to
the shuffle node in input but with swapped operands.

Example: shuffle A, B, <0,5,2,7> -> shuffle B, A, <4,1,6,3>
```

<a id="sym-1921257"></a>

## llvm::SelectionDAG::getAnyExtOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 592 · prototype

```
SDValue llvm::SelectionDAG::getAnyExtOrTrunc(SDValue Op,SDLoc DL,EVT VT)
```

Комментарий исходника

```
Convert Op, which must be of integer type, to the
integer type VT, by either any-extending or truncating it.
```

<a id="sym-1921258"></a>

## llvm::SelectionDAG::getSExtOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 596 · prototype

```
SDValue llvm::SelectionDAG::getSExtOrTrunc(SDValue Op,SDLoc DL,EVT VT)
```

Комментарий исходника

```
Convert Op, which must be of integer type, to the
integer type VT, by either sign-extending or truncating it.
```

<a id="sym-1921259"></a>

## llvm::SelectionDAG::getZExtOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 600 · prototype

```
SDValue llvm::SelectionDAG::getZExtOrTrunc(SDValue Op,SDLoc DL,EVT VT)
```

Комментарий исходника

```
Convert Op, which must be of integer type, to the
integer type VT, by either zero-extending or truncating it.
```

<a id="sym-1921260"></a>

## llvm::SelectionDAG::getZeroExtendInReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 604 · prototype

```
SDValue llvm::SelectionDAG::getZeroExtendInReg(SDValue Op,SDLoc DL,EVT SrcTy)
```

Комментарий исходника

```
Return the expression required to zero extend the Op
value assuming it was the smaller SrcTy value.
```

<a id="sym-1921261"></a>

## llvm::SelectionDAG::getAnyExtendVectorInReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 610 · prototype

```
SDValue llvm::SelectionDAG::getAnyExtendVectorInReg(SDValue Op,SDLoc DL,EVT VT)
```

Комментарий исходника

```
Return an operation which will any-extend the low lanes of the operand
into the specified vector type. For example,
this can convert a v16i8 into a v4i32 by any-extending the low four
lanes of the operand from i8 to i32.
```

<a id="sym-1921262"></a>

## llvm::SelectionDAG::getSignExtendVectorInReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 616 · prototype

```
SDValue llvm::SelectionDAG::getSignExtendVectorInReg(SDValue Op,SDLoc DL,EVT VT)
```

Комментарий исходника

```
Return an operation which will sign extend the low lanes of the operand
into the specified vector type. For example,
this can convert a v16i8 into a v4i32 by sign extending the low four
lanes of the operand from i8 to i32.
```

<a id="sym-1921263"></a>

## llvm::SelectionDAG::getZeroExtendVectorInReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 622 · prototype

```
SDValue llvm::SelectionDAG::getZeroExtendVectorInReg(SDValue Op,SDLoc DL,EVT VT)
```

Комментарий исходника

```
Return an operation which will zero extend the low lanes of the operand
into the specified vector type. For example,
this can convert a v16i8 into a v4i32 by zero extending the low four
lanes of the operand from i8 to i32.
```

<a id="sym-1921264"></a>

## llvm::SelectionDAG::getBoolExtOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 627 · prototype

```
SDValue llvm::SelectionDAG::getBoolExtOrTrunc(SDValue Op,SDLoc SL,EVT VT,EVT OpVT)
```

Комментарий исходника

```
Convert Op, which must be of integer type, to the integer type VT,
by using an extension appropriate for the target's
BooleanContent for type OpVT or truncating it.
```

<a id="sym-1921265"></a>

## llvm::SelectionDAG::getNOT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 630 · prototype

```
SDValue llvm::SelectionDAG::getNOT(SDLoc DL,SDValue Val,EVT VT)
```

Комментарий исходника

```
Create a bitwise NOT operation as (XOR Val, -1).
```

<a id="sym-1921266"></a>

## llvm::SelectionDAG::getLogicalNOT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 633 · prototype

```
SDValue llvm::SelectionDAG::getLogicalNOT(SDLoc DL,SDValue Val,EVT VT)
```

Комментарий исходника

```
\brief Create a logical NOT operation as (XOR Val, BooleanOne).
```

<a id="sym-1921267"></a>

## llvm::SelectionDAG::getCALLSEQ_START

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 637 · function

```
SDValue llvm::SelectionDAG::getCALLSEQ_START(SDValue Chain,SDValue Op,SDLoc DL)
```

AST · строки 637–641

```
638 Объявляет — SDVTList VTs = getVTList(MVT::Other, MVT::Glue);
639 Объявляет — SDValue Ops[] = { Chain, Op };
640 Возвращает getNode(ISD::CALLSEQ_START, DL, VTs, Ops)
```

<a id="sym-1921268"></a>

## llvm::SelectionDAG::getCALLSEQ_END

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 646 · function

```
SDValue llvm::SelectionDAG::getCALLSEQ_END(SDValue Chain,SDValue Op1,SDValue Op2,SDValue InGlue,SDLoc DL)
```

AST · строки 646–656

```
648 Объявляет — SDVTList NodeTys = getVTList(MVT::Other, MVT::Glue);
649 Объявляет — SmallVector<SDValue, 4> Ops;
650 Вызывает Ops.push_back(Chain)
651 Вызывает Ops.push_back(Op1)
652 Вызывает Ops.push_back(Op2)
653 Если (InGlue.getNode())
654   Вызывает Ops.push_back(InGlue)
655 Возвращает getNode(ISD::CALLSEQ_END, DL, NodeTys, Ops)
```

<a id="sym-1921269"></a>

## llvm::SelectionDAG::getUNDEF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 659 · function

```
SDValue llvm::SelectionDAG::getUNDEF(EVT VT)
```

AST · строки 659–661

```
660 Возвращает getNode(ISD::UNDEF, SDLoc(), VT)
```

<a id="sym-1921270"></a>

## llvm::SelectionDAG::getGLOBAL_OFFSET_TABLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 664 · function

```
SDValue llvm::SelectionDAG::getGLOBAL_OFFSET_TABLE(EVT VT)
```

AST · строки 664–666

```
665 Возвращает getNode(ISD::GLOBAL_OFFSET_TABLE, SDLoc(), VT)
```

<a id="sym-1921271"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 670 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT,ArrayRef<SDUse> Ops)
```

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

Комментарий исходника

```
Gets or creates the specified node.
```

<a id="sym-1921272"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 672 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921273"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 674 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,ArrayRef<EVT> ResultTys,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921274"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 676 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,SDVTList VTs,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921275"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 680 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT)
```

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

Комментарий исходника

```
Specialize based on number of operands.
```

<a id="sym-1921276"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 681 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT,SDValue N)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921277"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 682 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT,SDValue N1,SDValue N2,const SDNodeFlags * Flags=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921278"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 684 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT,SDValue N1,SDValue N2,SDValue N3)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921279"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 686 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT,SDValue N1,SDValue N2,SDValue N3,SDValue N4)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921280"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 688 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,EVT VT,SDValue N1,SDValue N2,SDValue N3,SDValue N4,SDValue N5)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921281"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 693 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,SDVTList VTs)
```

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

Комментарий исходника

```
Specialize again based on number of operands for nodes with a VTList
rather than a single VT.
```

<a id="sym-1921282"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 694 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,SDVTList VTs,SDValue N)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921283"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 695 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,SDVTList VTs,SDValue N1,SDValue N2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921284"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 697 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,SDVTList VTs,SDValue N1,SDValue N2,SDValue N3)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921285"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 699 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,SDVTList VTs,SDValue N1,SDValue N2,SDValue N3,SDValue N4)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921286"></a>

## llvm::SelectionDAG::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 701 · prototype

```
SDValue llvm::SelectionDAG::getNode(unsigned Opcode,SDLoc DL,SDVTList VTs,SDValue N1,SDValue N2,SDValue N3,SDValue N4,SDValue N5)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1922.md#sym-1921247) · [строка 534](symbols-1922.md#sym-1921248) · [строка 543](symbols-1922.md#sym-1921249) · [строка 550](symbols-1922.md#sym-1921250)

<a id="sym-1921287"></a>

## llvm::SelectionDAG::getStackArgumentTokenFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 707 · prototype

```
SDValue llvm::SelectionDAG::getStackArgumentTokenFactor(SDValue Chain)
```

Комментарий исходника

```
Compute a TokenFactor to force all the incoming stack arguments to be
loaded from the stack. This is used in tail call lowering to protect
stack arguments from being clobbered.
```

<a id="sym-1921288"></a>

## llvm::SelectionDAG::getMemcpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 709 · prototype

```
SDValue llvm::SelectionDAG::getMemcpy(SDValue Chain,SDLoc dl,SDValue Dst,SDValue Src,SDValue Size,unsigned Align,bool isVol,bool AlwaysInline,bool isTailCall,MachinePointerInfo DstPtrInfo,MachinePointerInfo SrcPtrInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921289"></a>

## llvm::SelectionDAG::getMemmove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 714 · prototype

```
SDValue llvm::SelectionDAG::getMemmove(SDValue Chain,SDLoc dl,SDValue Dst,SDValue Src,SDValue Size,unsigned Align,bool isVol,bool isTailCall,MachinePointerInfo DstPtrInfo,MachinePointerInfo SrcPtrInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921290"></a>

## llvm::SelectionDAG::getMemset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 719 · prototype

```
SDValue llvm::SelectionDAG::getMemset(SDValue Chain,SDLoc dl,SDValue Dst,SDValue Src,SDValue Size,unsigned Align,bool isVol,bool isTailCall,MachinePointerInfo DstPtrInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921291"></a>

## llvm::SelectionDAG::getSetCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 726 · function

```
SDValue llvm::SelectionDAG::getSetCC(SDLoc DL,EVT VT,SDValue LHS,SDValue RHS,ISD::CondCode Cond)
```

AST · строки 726–735

```
728 Вызывает assert(LHS.getValueType().isVector() == RHS.getValueType().isVector() && "Cannot compare scalars to vectors")
730 Вызывает assert(LHS.getValueType().isVector() == VT.isVector() && "Cannot compare scalars to vectors")
732 Вызывает assert(Cond != ISD::SETCC_INVALID && "Cannot create a setCC of an invalid node.")
734 Возвращает getNode(ISD::SETCC, DL, VT, LHS, RHS, getCondCode(Cond))
```

<a id="sym-1921292"></a>

## llvm::SelectionDAG::getSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 739 · function

```
SDValue llvm::SelectionDAG::getSelect(SDLoc DL,EVT VT,SDValue Cond,SDValue LHS,SDValue RHS)
```

AST · строки 739–747

```
741 Вызывает assert(LHS.getValueType() == RHS.getValueType() && "Cannot use select on differing types")
743 Вызывает assert(VT.isVector() == LHS.getValueType().isVector() && "Cannot mix vectors and scalars")
745 Возвращает getNode(Cond.getValueType().isVector() ? ISD::VSELECT : ISD::SELECT, DL, VT, Cond, LHS, RHS)
```

<a id="sym-1921293"></a>

## llvm::SelectionDAG::getSelectCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 752 · function

```
SDValue llvm::SelectionDAG::getSelectCC(SDLoc DL,SDValue LHS,SDValue RHS,SDValue True,SDValue False,ISD::CondCode Cond)
```

AST · строки 752–756

```
754 Возвращает getNode(ISD::SELECT_CC, DL, True.getValueType(), LHS, RHS, True, False, getCondCode(Cond))
```

<a id="sym-1921294"></a>

## llvm::SelectionDAG::getVAArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 760 · prototype

```
SDValue llvm::SelectionDAG::getVAArg(EVT VT,SDLoc dl,SDValue Chain,SDValue Ptr,SDValue SV,unsigned Align)
```

Комментарий исходника

```
VAArg produces a result and token chain, and takes a pointer
and a source value as input.
```

<a id="sym-1921295"></a>

## llvm::SelectionDAG::getAtomicCmpSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 767 · prototype

```
SDValue llvm::SelectionDAG::getAtomicCmpSwap(unsigned Opcode,SDLoc dl,EVT MemVT,SDVTList VTs,SDValue Chain,SDValue Ptr,SDValue Cmp,SDValue Swp,MachinePointerInfo PtrInfo,unsigned Alignment,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope)
```

Комментарий исходника

```
Gets a node for an atomic cmpxchg op. There are two
valid Opcodes. ISD::ATOMIC_CMO_SWAP produces the value loaded and a
chain result. ISD::ATOMIC_CMP_SWAP_WITH_SUCCESS produces the value loaded,
a success flag (initially i1), and a chain.
```

<a id="sym-1921296"></a>

## llvm::SelectionDAG::getAtomicCmpSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 773 · prototype

```
SDValue llvm::SelectionDAG::getAtomicCmpSwap(unsigned Opcode,SDLoc dl,EVT MemVT,SDVTList VTs,SDValue Chain,SDValue Ptr,SDValue Cmp,SDValue Swp,MachineMemOperand * MMO,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921297"></a>

## llvm::SelectionDAG::getAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 782 · prototype

```
SDValue llvm::SelectionDAG::getAtomic(unsigned Opcode,SDLoc dl,EVT MemVT,SDValue Chain,SDValue Ptr,SDValue Val,const Value * PtrVal,unsigned Alignment,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

Комментарий исходника

```
Gets a node for an atomic op, produces result (if relevant)
and chain and takes 2 operands.
```

<a id="sym-1921298"></a>

## llvm::SelectionDAG::getAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 786 · prototype

```
SDValue llvm::SelectionDAG::getAtomic(unsigned Opcode,SDLoc dl,EVT MemVT,SDValue Chain,SDValue Ptr,SDValue Val,MachineMemOperand * MMO,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921299"></a>

## llvm::SelectionDAG::getAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 793 · prototype

```
SDValue llvm::SelectionDAG::getAtomic(unsigned Opcode,SDLoc dl,EVT MemVT,EVT VT,SDValue Chain,SDValue Ptr,MachineMemOperand * MMO,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

Комментарий исходника

```
Gets a node for an atomic op, produces result and chain and
takes 1 operand.
```

<a id="sym-1921300"></a>

## llvm::SelectionDAG::getAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 800 · prototype

```
SDValue llvm::SelectionDAG::getAtomic(unsigned Opcode,SDLoc dl,EVT MemVT,SDVTList VTList,ArrayRef<SDValue> Ops,MachineMemOperand * MMO,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope)
```

Комментарий исходника

```
Gets a node for an atomic op, produces result and chain and takes N
operands.
```

<a id="sym-1921301"></a>

## llvm::SelectionDAG::getAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 805 · prototype

```
SDValue llvm::SelectionDAG::getAtomic(unsigned Opcode,SDLoc dl,EVT MemVT,SDVTList VTList,ArrayRef<SDValue> Ops,MachineMemOperand * MMO,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921302"></a>

## llvm::SelectionDAG::getMemIntrinsicNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 813 · prototype

```
SDValue llvm::SelectionDAG::getMemIntrinsicNode(unsigned Opcode,SDLoc dl,SDVTList VTList,ArrayRef<SDValue> Ops,EVT MemVT,MachinePointerInfo PtrInfo,unsigned Align=0,bool Vol=false,bool ReadMem=true,bool WriteMem=true,unsigned Size=0)
```

Комментарий исходника

```
Creates a MemIntrinsicNode that may produce a
result and takes a list of operands. Opcode may be INTRINSIC_VOID,
INTRINSIC_W_CHAIN, or a target-specific opcode with a value not
less than FIRST_TARGET_MEMORY_OPCODE.
```

<a id="sym-1921303"></a>

## llvm::SelectionDAG::getMemIntrinsicNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 820 · prototype

```
SDValue llvm::SelectionDAG::getMemIntrinsicNode(unsigned Opcode,SDLoc dl,SDVTList VTList,ArrayRef<SDValue> Ops,EVT MemVT,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921304"></a>

## llvm::SelectionDAG::getMergeValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 825 · prototype

```
SDValue llvm::SelectionDAG::getMergeValues(ArrayRef<SDValue> Ops,SDLoc dl)
```

Комментарий исходника

```
Create a MERGE_VALUES node from the given operands.
```

<a id="sym-1921305"></a>

## llvm::SelectionDAG::getLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 830 · prototype

```
SDValue llvm::SelectionDAG::getLoad(EVT VT,SDLoc dl,SDValue Chain,SDValue Ptr,MachinePointerInfo PtrInfo,bool isVolatile,bool isNonTemporal,bool isInvariant,unsigned Alignment,const AAMDNodes & AAInfo=AAMDNodes (),const MDNode * Ranges=nullptr)
```

Комментарий исходника

```
Loads are not normal binary operators: their result type is not
determined by their operands, and they produce a value AND a token chain.
```

<a id="sym-1921306"></a>

## llvm::SelectionDAG::getLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 835 · prototype

```
SDValue llvm::SelectionDAG::getLoad(EVT VT,SDLoc dl,SDValue Chain,SDValue Ptr,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921307"></a>

## llvm::SelectionDAG::getExtLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 837 · prototype

```
SDValue llvm::SelectionDAG::getExtLoad(ISD::LoadExtType ExtType,SDLoc dl,EVT VT,SDValue Chain,SDValue Ptr,MachinePointerInfo PtrInfo,EVT MemVT,bool isVolatile,bool isNonTemporal,bool isInvariant,unsigned Alignment,const AAMDNodes & AAInfo=AAMDNodes ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1921308"></a>

## llvm::SelectionDAG::getExtLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 842 · prototype

```
SDValue llvm::SelectionDAG::getExtLoad(ISD::LoadExtType ExtType,SDLoc dl,EVT VT,SDValue Chain,SDValue Ptr,EVT MemVT,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921309"></a>

## llvm::SelectionDAG::getIndexedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 845 · prototype

```
SDValue llvm::SelectionDAG::getIndexedLoad(SDValue OrigLoad,SDLoc dl,SDValue Base,SDValue Offset,ISD::MemIndexedMode AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921310"></a>

## llvm::SelectionDAG::getLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 847 · prototype

```
SDValue llvm::SelectionDAG::getLoad(ISD::MemIndexedMode AM,ISD::LoadExtType ExtType,EVT VT,SDLoc dl,SDValue Chain,SDValue Ptr,SDValue Offset,MachinePointerInfo PtrInfo,EVT MemVT,bool isVolatile,bool isNonTemporal,bool isInvariant,unsigned Alignment,const AAMDNodes & AAInfo=AAMDNodes (),const MDNode * Ranges=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921311"></a>

## llvm::SelectionDAG::getLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 854 · prototype

```
SDValue llvm::SelectionDAG::getLoad(ISD::MemIndexedMode AM,ISD::LoadExtType ExtType,EVT VT,SDLoc dl,SDValue Chain,SDValue Ptr,SDValue Offset,EVT MemVT,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921312"></a>

## llvm::SelectionDAG::getStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 860 · prototype

```
SDValue llvm::SelectionDAG::getStore(SDValue Chain,SDLoc dl,SDValue Val,SDValue Ptr,MachinePointerInfo PtrInfo,bool isVolatile,bool isNonTemporal,unsigned Alignment,const AAMDNodes & AAInfo=AAMDNodes ())
```

Комментарий исходника

```
Helper function to build ISD::STORE nodes.
```

<a id="sym-1921313"></a>

## llvm::SelectionDAG::getStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 864 · prototype

```
SDValue llvm::SelectionDAG::getStore(SDValue Chain,SDLoc dl,SDValue Val,SDValue Ptr,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921314"></a>

## llvm::SelectionDAG::getTruncStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 866 · prototype

```
SDValue llvm::SelectionDAG::getTruncStore(SDValue Chain,SDLoc dl,SDValue Val,SDValue Ptr,MachinePointerInfo PtrInfo,EVT TVT,bool isNonTemporal,bool isVolatile,unsigned Alignment,const AAMDNodes & AAInfo=AAMDNodes ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1921315"></a>

## llvm::SelectionDAG::getTruncStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 871 · prototype

```
SDValue llvm::SelectionDAG::getTruncStore(SDValue Chain,SDLoc dl,SDValue Val,SDValue Ptr,EVT TVT,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921316"></a>

## llvm::SelectionDAG::getIndexedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 873 · prototype

```
SDValue llvm::SelectionDAG::getIndexedStore(SDValue OrigStoe,SDLoc dl,SDValue Base,SDValue Offset,ISD::MemIndexedMode AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921317"></a>

## llvm::SelectionDAG::getMaskedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 876 · prototype

```
SDValue llvm::SelectionDAG::getMaskedLoad(EVT VT,SDLoc dl,SDValue Chain,SDValue Ptr,SDValue Mask,SDValue Src0,EVT MemVT,MachineMemOperand * MMO,ISD::LoadExtType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921318"></a>

## llvm::SelectionDAG::getMaskedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 879 · prototype

```
SDValue llvm::SelectionDAG::getMaskedStore(SDValue Chain,SDLoc dl,SDValue Val,SDValue Ptr,SDValue Mask,EVT MemVT,MachineMemOperand * MMO,bool IsTrunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921319"></a>

## llvm::SelectionDAG::getMaskedGather

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 882 · prototype

```
SDValue llvm::SelectionDAG::getMaskedGather(SDVTList VTs,EVT VT,SDLoc dl,ArrayRef<SDValue> Ops,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921320"></a>

## llvm::SelectionDAG::getMaskedScatter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 884 · prototype

```
SDValue llvm::SelectionDAG::getMaskedScatter(SDVTList VTs,EVT VT,SDLoc dl,ArrayRef<SDValue> Ops,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921321"></a>

## llvm::SelectionDAG::getSrcValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 887 · prototype

```
SDValue llvm::SelectionDAG::getSrcValue(const Value * v)
```

Комментарий исходника

```
Construct a node to track a Value* through the backend.
```

<a id="sym-1921322"></a>

## llvm::SelectionDAG::getMDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 890 · prototype

```
SDValue llvm::SelectionDAG::getMDNode(const MDNode * MD)
```

Комментарий исходника

```
Return an MDNodeSDNode which holds an MDNode.
```

<a id="sym-1921323"></a>

## llvm::SelectionDAG::getBitcast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 894 · prototype

```
SDValue llvm::SelectionDAG::getBitcast(EVT VT,SDValue V)
```

Комментарий исходника

```
Return a bitcast using the SDLoc of the value operand, and casting to the
provided type. Use getNode to set a custom SDLoc.
```

<a id="sym-1921324"></a>

## llvm::SelectionDAG::getAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 897 · prototype

```
SDValue llvm::SelectionDAG::getAddrSpaceCast(SDLoc dl,EVT VT,SDValue Ptr,unsigned SrcAS,unsigned DestAS)
```

Комментарий исходника

```
Return an AddrSpaceCastSDNode.
```

<a id="sym-1921325"></a>

## llvm::SelectionDAG::getShiftAmountOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 902 · prototype

```
SDValue llvm::SelectionDAG::getShiftAmountOperand(EVT LHSTy,SDValue Op)
```

Комментарий исходника

```
Return the specified value casted to
the target's desired shift amount type.
```

<a id="sym-1921326"></a>

## llvm::SelectionDAG::UpdateNodeOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 910 · prototype

```
SDNode * llvm::SelectionDAG::UpdateNodeOperands(SDNode * N,SDValue Op)
```

Комментарий исходника

```
*Mutate* the specified node in-place to have the
specified operands.  If the resultant node already exists in the DAG,
this does not modify the specified node, instead it returns the node that
already exists.  If the resultant node does not exist in the DAG, the
input node is returned.  As a degenerate case, if you specify the same
input operands as the node already has, the input node is returned.
```

<a id="sym-1921327"></a>

## llvm::SelectionDAG::UpdateNodeOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 911 · prototype

```
SDNode * llvm::SelectionDAG::UpdateNodeOperands(SDNode * N,SDValue Op1,SDValue Op2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921328"></a>

## llvm::SelectionDAG::UpdateNodeOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 912 · prototype

```
SDNode * llvm::SelectionDAG::UpdateNodeOperands(SDNode * N,SDValue Op1,SDValue Op2,SDValue Op3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921329"></a>

## llvm::SelectionDAG::UpdateNodeOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 914 · prototype

```
SDNode * llvm::SelectionDAG::UpdateNodeOperands(SDNode * N,SDValue Op1,SDValue Op2,SDValue Op3,SDValue Op4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921330"></a>

## llvm::SelectionDAG::UpdateNodeOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 916 · prototype

```
SDNode * llvm::SelectionDAG::UpdateNodeOperands(SDNode * N,SDValue Op1,SDValue Op2,SDValue Op3,SDValue Op4,SDValue Op5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921331"></a>

## llvm::SelectionDAG::UpdateNodeOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 918 · prototype

```
SDNode * llvm::SelectionDAG::UpdateNodeOperands(SDNode * N,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921332"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 924 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT)
```

Комментарий исходника

```
These are used for target selectors to *mutate* the
specified node to have the specified return type, Target opcode, and
operands.  Note that target opcodes are stored as
~TargetOpcode in the node opcode field.  The resultant node is returned.
```

<a id="sym-1921333"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 925 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT,SDValue Op1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921334"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 926 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT,SDValue Op1,SDValue Op2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921335"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 928 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT,SDValue Op1,SDValue Op2,SDValue Op3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921336"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 930 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921337"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 932 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT1,EVT VT2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921338"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 933 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT1,EVT VT2,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921339"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 935 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT1,EVT VT2,EVT VT3,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921340"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 937 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned MachineOpc,EVT VT1,EVT VT2,EVT VT3,EVT VT4,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921341"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 939 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT1,EVT VT2,SDValue Op1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921342"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 941 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT1,EVT VT2,SDValue Op1,SDValue Op2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921343"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 943 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT1,EVT VT2,SDValue Op1,SDValue Op2,SDValue Op3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921344"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 945 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,EVT VT1,EVT VT2,EVT VT3,SDValue Op1,SDValue Op2,SDValue Op3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921345"></a>

## llvm::SelectionDAG::SelectNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 947 · prototype

```
SDNode * llvm::SelectionDAG::SelectNodeTo(SDNode * N,unsigned TargetOpc,SDVTList VTs,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921346"></a>

## llvm::SelectionDAG::MorphNodeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 952 · prototype

```
SDNode * llvm::SelectionDAG::MorphNodeTo(SDNode * N,unsigned Opc,SDVTList VTs,ArrayRef<SDValue> Ops)
```

Комментарий исходника

```
This *mutates* the specified node to have the specified
return type, opcode, and operands.
```

<a id="sym-1921347"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 961 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT)
```

Комментарий исходника

```
These are used for target selectors to create a new node
with specified return type(s), MachineInstr opcode, and operands.

Note that getMachineNode returns the resultant node.  If there is already
a node of the specified opcode and operands, it returns that node instead
of the current one.
```

<a id="sym-1921348"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 962 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT,SDValue Op1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921349"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 964 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT,SDValue Op1,SDValue Op2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921350"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 966 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT,SDValue Op1,SDValue Op2,SDValue Op3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921351"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 968 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921352"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 970 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921353"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 971 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,SDValue Op1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921354"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 973 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,SDValue Op1,SDValue Op2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921355"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 975 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,SDValue Op1,SDValue Op2,SDValue Op3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921356"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 977 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921357"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 979 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,EVT VT3,SDValue Op1,SDValue Op2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921358"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 981 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,EVT VT3,SDValue Op1,SDValue Op2,SDValue Op3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921359"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 984 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,EVT VT3,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921360"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 986 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,EVT VT1,EVT VT2,EVT VT3,EVT VT4,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921361"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 988 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,ArrayRef<EVT> ResultTys,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921362"></a>

## llvm::SelectionDAG::getMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 991 · prototype

```
MachineSDNode * llvm::SelectionDAG::getMachineNode(unsigned Opcode,SDLoc dl,SDVTList VTs,ArrayRef<SDValue> Ops)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921363"></a>

## llvm::SelectionDAG::getTargetExtractSubreg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 995 · prototype

```
SDValue llvm::SelectionDAG::getTargetExtractSubreg(int SRIdx,SDLoc DL,EVT VT,SDValue Operand)
```

Комментарий исходника

```
A convenience function for creating TargetInstrInfo::EXTRACT_SUBREG nodes.
```

<a id="sym-1921364"></a>

## llvm::SelectionDAG::getTargetInsertSubreg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 999 · prototype

```
SDValue llvm::SelectionDAG::getTargetInsertSubreg(int SRIdx,SDLoc DL,EVT VT,SDValue Operand,SDValue Subreg)
```

Комментарий исходника

```
A convenience function for creating TargetInstrInfo::INSERT_SUBREG nodes.
```

<a id="sym-1921365"></a>

## llvm::SelectionDAG::getNodeIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1003 · prototype

```
SDNode * llvm::SelectionDAG::getNodeIfExists(unsigned Opcode,SDVTList VTs,ArrayRef<SDValue> Ops,const SDNodeFlags * Flags=nullptr)
```

Комментарий исходника

```
Get the specified node if it's already available, or else return NULL.
```

<a id="sym-1921366"></a>

## llvm::SelectionDAG::getDbgValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1007 · prototype

```
SDDbgValue * llvm::SelectionDAG::getDbgValue(MDNode * Var,MDNode * Expr,SDNode * N,unsigned R,bool IsIndirect,uint64_t Off,DebugLoc DL,unsigned O)
```

Комментарий исходника

```
Creates a SDDbgValue node.
```

<a id="sym-1921367"></a>

## llvm::SelectionDAG::getConstantDbgValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1012 · prototype

```
SDDbgValue * llvm::SelectionDAG::getConstantDbgValue(MDNode * Var,MDNode * Expr,const Value * C,uint64_t Off,DebugLoc DL,unsigned O)
```

Комментарий исходника

```
Constant
```

<a id="sym-1921368"></a>

## llvm::SelectionDAG::getFrameIndexDbgValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1016 · prototype

```
SDDbgValue * llvm::SelectionDAG::getFrameIndexDbgValue(MDNode * Var,MDNode * Expr,unsigned FI,uint64_t Off,DebugLoc DL,unsigned O)
```

Комментарий исходника

```
FrameIndex
```

<a id="sym-1921369"></a>

## llvm::SelectionDAG::RemoveDeadNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1022 · prototype

```
void llvm::SelectionDAG::RemoveDeadNode(SDNode * N)
```

Комментарий исходника

```
Remove the specified node from the system. If any of its
operands then becomes dead, remove them as well. Inform UpdateListener
for each node deleted.
```

<a id="sym-1921370"></a>

## llvm::SelectionDAG::RemoveDeadNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1026 · prototype

```
void llvm::SelectionDAG::RemoveDeadNodes(SmallVectorImpl<SDNode * > & DeadNodes)
```

Комментарий исходника

```
This method deletes the unreachable nodes in the
given list, and any nodes that become unreachable as a result.
```

<a id="sym-1921371"></a>

## llvm::SelectionDAG::ReplaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1043 · prototype

```
void llvm::SelectionDAG::ReplaceAllUsesWith(SDValue From,SDValue Op)
```

Комментарий исходника

```
Modify anything using 'From' to use 'To' instead.
This can cause recursive merging of nodes in the DAG.  Use the first
version if 'From' is known to have a single result, use the second
if you have two nodes with identical results (or if 'To' has a superset
of the results of 'From'), use the third otherwise.

These methods all take an optional UpdateListener, which (if not null) is
informed about nodes that are deleted and modified due to recursive
changes in the dag.

These functions only replace all existing uses. It's possible that as
these replacements are being performed, CSE may cause the From node
to be given new uses. These new uses of From are left in place, and
not automatically transferred to To.
```

<a id="sym-1921372"></a>

## llvm::SelectionDAG::ReplaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1044 · prototype

```
void llvm::SelectionDAG::ReplaceAllUsesWith(SDNode * From,SDNode * To)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921373"></a>

## llvm::SelectionDAG::ReplaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1045 · prototype

```
void llvm::SelectionDAG::ReplaceAllUsesWith(SDNode * From,const SDValue * To)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921374"></a>

## llvm::SelectionDAG::ReplaceAllUsesOfValueWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1049 · prototype

```
void llvm::SelectionDAG::ReplaceAllUsesOfValueWith(SDValue From,SDValue To)
```

Комментарий исходника

```
Replace any uses of From with To, leaving
uses of other values produced by From.Val alone.
```

<a id="sym-1921375"></a>

## llvm::SelectionDAG::ReplaceAllUsesOfValuesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1054 · prototype

```
void llvm::SelectionDAG::ReplaceAllUsesOfValuesWith(const SDValue * From,const SDValue * To,unsigned Num)
```

Комментарий исходника

```
Like ReplaceAllUsesOfValueWith, but for multiple values at once.
This correctly handles the case where
there is an overlap between the From values and the To values.
```

<a id="sym-1921376"></a>

## llvm::SelectionDAG::AssignTopologicalOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1060 · prototype

```
unsigned llvm::SelectionDAG::AssignTopologicalOrder()
```

Комментарий исходника

```
Topological-sort the AllNodes list and a
assign a unique node id for each node in the DAG based on their
topological order. Returns the number of nodes.
```

<a id="sym-1921377"></a>

## llvm::SelectionDAG::RepositionNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1065 · function

```
void llvm::SelectionDAG::RepositionNode(allnodes_iterator Position,SDNode * N)
```

AST · строки 1065–1067

```
1066 Вызывает AllNodes.insert(Position, AllNodes.remove(N))
```

<a id="sym-1921378"></a>

## llvm::SelectionDAG::isCommutativeBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1070 · function

```
bool llvm::SelectionDAG::isCommutativeBinOp(unsigned Opcode)
```

AST · строки 1070–1094

```
1073 Выбор ветви — switch (Opcode)
1074   Ветка ISD::ADD
1075   Ветка ISD::MUL
1076   Ветка ISD::MULHU
1077   Ветка ISD::MULHS
1078   Ветка ISD::SMUL_LOHI
1079   Ветка ISD::UMUL_LOHI
1080   Ветка ISD::FADD
1081   Ветка ISD::FMUL
1082   Ветка ISD::AND
1083   Ветка ISD::OR
1084   Ветка ISD::XOR
1085   Ветка ISD::SADDO
1086   Ветка ISD::UADDO
1087   Ветка ISD::ADDC
1088   Ветка ISD::ADDE
1089   Ветка ISD::FMINNUM
1090   Ветка ISD::FMAXNUM
1091     Возвращает true
1092   Ветка default
1092     Возвращает false
```

<a id="sym-1921379"></a>

## llvm::SelectionDAG::EVTToAPFloatSemantics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1098 · function

```
const fltSemantics & llvm::SelectionDAG::EVTToAPFloatSemantics(EVT VT)
```

Границы Ctags · строки 1098–1108

```
1099 Выбор ветви — switch (VT.getScalarType().getSimpleVT().SimpleTy)
1100   Ветка default
1100     Вызывает llvm_unreachable("Unknown FP format")
1101   Ветка MVT::f16
1101     Возвращает APFloat::IEEEhalf
1102   Ветка MVT::f32
1102     Возвращает APFloat::IEEEsingle
1103   Ветка MVT::f64
1103     Возвращает APFloat::IEEEdouble
1104   Ветка MVT::f80
1104     Возвращает APFloat::x87DoubleExtended
1105   Ветка MVT::f128
1105     Возвращает APFloat::IEEEquad
1106   Ветка MVT::ppcf128
1106     Возвращает APFloat::PPCDoubleDouble
```

<a id="sym-1921380"></a>

## llvm::SelectionDAG::AddDbgValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1112 · prototype

```
void llvm::SelectionDAG::AddDbgValue(SDDbgValue * DB,SDNode * SD,bool isParameter)
```

Комментарий исходника

```
Add a dbg_value SDNode. If SD is non-null that means the
value is produced by SD.
```

<a id="sym-1921381"></a>

## llvm::SelectionDAG::GetDbgValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1115 · function

```
ArrayRef<SDDbgValue * > llvm::SelectionDAG::GetDbgValues(const SDNode * SD)
```

Возвращает результат DbgInfo->getSDDbgValues с аргументами SD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1115–1117

```
1116 Возвращает DbgInfo->getSDDbgValues(SD)
```

<a id="sym-1921382"></a>

## llvm::SelectionDAG::TransferDbgValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1120 · prototype

```
void llvm::SelectionDAG::TransferDbgValues(SDValue From,SDValue To)
```

Комментарий исходника

```
Transfer SDDbgValues.
```

<a id="sym-1921383"></a>

## llvm::SelectionDAG::hasDebugValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1124 · function

```
bool llvm::SelectionDAG::hasDebugValues() const
```

AST · строки 1124–1124

```
1124 Возвращает !DbgInfo->empty()
```

<a id="sym-1921384"></a>

## llvm::SelectionDAG::DbgBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1126 · function

```
SDDbgInfo::DbgIterator llvm::SelectionDAG::DbgBegin()
```

Возвращает результат DbgInfo->DbgBegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1126

```
1126 Возвращает DbgInfo->DbgBegin()
```

<a id="sym-1921385"></a>

## llvm::SelectionDAG::DbgEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1127 · function

```
SDDbgInfo::DbgIterator llvm::SelectionDAG::DbgEnd()
```

Возвращает результат DbgInfo->DbgEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1127

```
1127 Возвращает DbgInfo->DbgEnd()
```

<a id="sym-1921386"></a>

## llvm::SelectionDAG::ByvalParmDbgBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1128 · function

```
SDDbgInfo::DbgIterator llvm::SelectionDAG::ByvalParmDbgBegin()
```

Возвращает результат DbgInfo->ByvalParmDbgBegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1130

```
1129 Возвращает DbgInfo->ByvalParmDbgBegin()
```

<a id="sym-1921387"></a>

## llvm::SelectionDAG::ByvalParmDbgEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1131 · function

```
SDDbgInfo::DbgIterator llvm::SelectionDAG::ByvalParmDbgEnd()
```

Возвращает результат DbgInfo->ByvalParmDbgEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1131–1133

```
1132 Возвращает DbgInfo->ByvalParmDbgEnd()
```

<a id="sym-1921388"></a>

## llvm::SelectionDAG::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1135 · prototype

```
void llvm::SelectionDAG::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921389"></a>

## llvm::SelectionDAG::CreateStackTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1140 · prototype

```
SDValue llvm::SelectionDAG::CreateStackTemporary(EVT VT,unsigned minAlign=1)
```

Комментарий исходника

```
Create a stack temporary, suitable for holding the
specified value type.  If minAlign is specified, the slot size will have
at least that alignment.
```

<a id="sym-1921390"></a>

## llvm::SelectionDAG::CreateStackTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1144 · prototype

```
SDValue llvm::SelectionDAG::CreateStackTemporary(EVT VT1,EVT VT2)
```

Комментарий исходника

```
Create a stack temporary suitable for holding
either of the specified value types.
```

<a id="sym-1921391"></a>

## llvm::SelectionDAG::FoldConstantArithmetic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1146 · prototype

```
SDValue llvm::SelectionDAG::FoldConstantArithmetic(unsigned Opcode,SDLoc DL,EVT VT,SDNode * Cst1,SDNode * Cst2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921392"></a>

## llvm::SelectionDAG::FoldConstantArithmetic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1149 · prototype

```
SDValue llvm::SelectionDAG::FoldConstantArithmetic(unsigned Opcode,SDLoc DL,EVT VT,const ConstantSDNode * Cst1,const ConstantSDNode * Cst2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921393"></a>

## llvm::SelectionDAG::FoldSetCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1154 · prototype

```
SDValue llvm::SelectionDAG::FoldSetCC(EVT VT,SDValue N1,SDValue N2,ISD::CondCode Cond,SDLoc dl)
```

Комментарий исходника

```
Constant fold a setcc to true or false.
```

<a id="sym-1921394"></a>

## llvm::SelectionDAG::SignBitIsZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1159 · prototype

```
bool llvm::SelectionDAG::SignBitIsZero(SDValue Op,unsigned Depth=0) const
```

Комментарий исходника

```
Return true if the sign bit of Op is known to be zero.
We use this predicate to simplify operations downstream.
```

<a id="sym-1921395"></a>

## llvm::SelectionDAG::MaskedValueIsZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1164 · prototype

```
bool llvm::SelectionDAG::MaskedValueIsZero(SDValue Op,const APInt & Mask,unsigned Depth=0) const
```

Комментарий исходника

```
Return true if 'Op & Mask' is known to be zero.  We
use this predicate to simplify operations downstream.  Op and Mask are
known to be the same type.
```

<a id="sym-1921396"></a>

## llvm::SelectionDAG::computeKnownBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1171 · prototype

```
void llvm::SelectionDAG::computeKnownBits(SDValue Op,APInt & KnownZero,APInt & KnownOne,unsigned Depth=0) const
```

Комментарий исходника

```
Determine which bits of Op are known to be either zero or one and return
them in the KnownZero/KnownOne bitsets.  Targets can implement the
computeKnownBitsForTargetNode method in the TargetLowering class to allow
target nodes to be understood.
```

<a id="sym-1921397"></a>

## llvm::SelectionDAG::ComputeNumSignBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1181 · prototype

```
unsigned llvm::SelectionDAG::ComputeNumSignBits(SDValue Op,unsigned Depth=0) const
```

Комментарий исходника

```
Return the number of times the sign bit of the
register is replicated into the other bits.  We know that at least 1 bit
is always equal to the sign bit (itself), but other cases can give us
information.  For example, immediately after an "SRA X, 2", we know that
the top 3 bits are all equal to each other, so we return 3.  Targets can
implement the ComputeNumSignBitsForTarget method in the TargetLowering
class to allow target nodes to be understood.
```

<a id="sym-1921398"></a>

## llvm::SelectionDAG::isBaseWithConstantOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1188 · prototype

```
bool llvm::SelectionDAG::isBaseWithConstantOffset(SDValue Op) const
```

Комментарий исходника

```
Return true if the specified operand is an
ISD::ADD with a ConstantSDNode on the right-hand side, or if it is an
ISD::OR with a ConstantSDNode that is guaranteed to have the same
semantics as an ADD.  This handles the equivalence:
X|Cst == X+Cst iff X&Cst = 0.
```

<a id="sym-1921399"></a>

## llvm::SelectionDAG::isKnownNeverNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1191 · prototype

```
bool llvm::SelectionDAG::isKnownNeverNaN(SDValue Op) const
```

Комментарий исходника

```
Test whether the given SDValue is known to never be NaN.
```

<a id="sym-1921400"></a>

## llvm::SelectionDAG::isKnownNeverZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1195 · prototype

```
bool llvm::SelectionDAG::isKnownNeverZero(SDValue Op) const
```

Комментарий исходника

```
Test whether the given SDValue is known to never be
positive or negative Zero.
```

<a id="sym-1921401"></a>

## llvm::SelectionDAG::isEqualTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1200 · prototype

```
bool llvm::SelectionDAG::isEqualTo(SDValue A,SDValue B) const
```

Комментарий исходника

```
Test whether two SDValues are known to compare equal. This
is true if they are the same value, or if one is negative zero and the
other positive zero.
```

<a id="sym-1921402"></a>

## llvm::SelectionDAG::UnrollVectorOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1208 · prototype

```
SDValue llvm::SelectionDAG::UnrollVectorOp(SDNode * N,unsigned ResNE=0)
```

Комментарий исходника

```
Utility function used by legalize and lowering to
"unroll" a vector operation by splitting out the scalars and operating
on each element individually.  If the ResNE is 0, fully unroll the vector
op. If ResNE is less than the width of the vector op, unroll up to ResNE.
If the  ResNE is greater than the width of the vector op, unroll the
vector op and fill the end of the resulting vector with UNDEFS.
```

<a id="sym-1921403"></a>

## llvm::SelectionDAG::isConsecutiveLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1212 · prototype

```
bool llvm::SelectionDAG::isConsecutiveLoad(LoadSDNode * LD,LoadSDNode * Base,unsigned Bytes,int Dist) const
```

Комментарий исходника

```
Return true if LD is loading 'Bytes' bytes from a location that is 'Dist'
units away from the location that the 'Base' load is loading from.
```

<a id="sym-1921404"></a>

## llvm::SelectionDAG::InferPtrAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1217 · prototype

```
unsigned llvm::SelectionDAG::InferPtrAlignment(SDValue Ptr) const
```

Комментарий исходника

```
Infer alignment of a load / store address. Return 0 if
it cannot be inferred.
```

<a id="sym-1921405"></a>

## llvm::SelectionDAG::GetSplitDestVTs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1221 · prototype

```
std::pair<EVT,EVT> llvm::SelectionDAG::GetSplitDestVTs(const EVT & VT) const
```

Комментарий исходника

```
Compute the VTs needed for the low/hi parts of a type
which is split (or expanded) into two not necessarily identical pieces.
```

<a id="sym-1921406"></a>

## llvm::SelectionDAG::SplitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1225 · prototype

```
std::pair<SDValue,SDValue> llvm::SelectionDAG::SplitVector(const SDValue & N,const SDLoc & DL,const EVT & LoVT,const EVT & HiVT)
```

Комментарий исходника

```
Split the vector with EXTRACT_SUBVECTOR using the provides
VTs and return the low/high part.
```

<a id="sym-1921407"></a>

## llvm::SelectionDAG::SplitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1229 · function

```
std::pair<SDValue,SDValue> llvm::SelectionDAG::SplitVector(const SDValue & N,const SDLoc & DL)
```

AST · строки 1229–1233

```
1230 Объявляет — EVT LoVT, HiVT;
1231 Записывает в std::tie(LoVT, HiVT) значение GetSplitDestVTs(N.getValueType())
1232 Возвращает SplitVector(N, DL, LoVT, HiVT)
```

<a id="sym-1921408"></a>

## llvm::SelectionDAG::SplitVectorOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1237 · function

```
std::pair<SDValue,SDValue> llvm::SelectionDAG::SplitVectorOperand(const SDNode * N,unsigned OpNo)
```

AST · строки 1237–1240

```
1239 Возвращает SplitVector(N->getOperand(OpNo), SDLoc(N))
```

<a id="sym-1921409"></a>

## llvm::SelectionDAG::ExtractVectorElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1244 · prototype

```
void llvm::SelectionDAG::ExtractVectorElements(SDValue Op,SmallVectorImpl<SDValue> & Args,unsigned Start=0,unsigned Count=0)
```

Комментарий исходника

```
Append the extracted elements from Start to Count out of the vector Op
in Args. If Count is 0, all of the elements will be extracted.
```

<a id="sym-1921410"></a>

## llvm::SelectionDAG::getEVTAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1247 · prototype

```
unsigned llvm::SelectionDAG::getEVTAlignment(EVT MemoryVT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921411"></a>

## llvm::SelectionDAG::InsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1250 · prototype

```
void llvm::SelectionDAG::InsertNode(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921412"></a>

## llvm::SelectionDAG::RemoveNodeFromCSEMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1251 · prototype

```
bool llvm::SelectionDAG::RemoveNodeFromCSEMaps(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921413"></a>

## llvm::SelectionDAG::AddModifiedNodeToCSEMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1252 · prototype

```
void llvm::SelectionDAG::AddModifiedNodeToCSEMaps(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921414"></a>

## llvm::SelectionDAG::FindModifiedNodeSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1253 · prototype

```
SDNode * llvm::SelectionDAG::FindModifiedNodeSlot(SDNode * N,SDValue Op,void * & InsertPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921415"></a>

## llvm::SelectionDAG::FindModifiedNodeSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1254 · prototype

```
SDNode * llvm::SelectionDAG::FindModifiedNodeSlot(SDNode * N,SDValue Op1,SDValue Op2,void * & InsertPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921416"></a>

## llvm::SelectionDAG::FindModifiedNodeSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1256 · prototype

```
SDNode * llvm::SelectionDAG::FindModifiedNodeSlot(SDNode * N,ArrayRef<SDValue> Ops,void * & InsertPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921417"></a>

## llvm::SelectionDAG::UpdadeSDLocOnMergedSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1258 · prototype

```
SDNode * llvm::SelectionDAG::UpdadeSDLocOnMergedSDNode(SDNode * N,SDLoc loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921418"></a>

## llvm::SelectionDAG::DeleteNodeNotInCSEMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1260 · prototype

```
void llvm::SelectionDAG::DeleteNodeNotInCSEMaps(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921419"></a>

## llvm::SelectionDAG::DeallocateNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1261 · prototype

```
void llvm::SelectionDAG::DeallocateNode(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921420"></a>

## llvm::SelectionDAG::allnodes_clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1263 · prototype

```
void llvm::SelectionDAG::allnodes_clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921421"></a>

## llvm::SelectionDAG::GetBinarySDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1265 · prototype

```
BinarySDNode * llvm::SelectionDAG::GetBinarySDNode(unsigned Opcode,SDLoc DL,SDVTList VTs,SDValue N1,SDValue N2,const SDNodeFlags * Flags=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921422"></a>

## llvm::SelectionDAG::FindNodeOrInsertPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1273 · prototype

```
SDNode * llvm::SelectionDAG::FindNodeOrInsertPos(const FoldingSetNodeID & ID,void * & InsertPos)
```

Комментарий исходника

```
Look up the node specified by ID in CSEMap.  If it exists, return it.  If
not, return the insertion token that will make insertion faster.  This
overload is for nodes other than Constant or ConstantFP, use the other one
for those.
```

<a id="sym-1921423"></a>

## llvm::SelectionDAG::FindNodeOrInsertPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1278 · prototype

```
SDNode * llvm::SelectionDAG::FindNodeOrInsertPos(const FoldingSetNodeID & ID,DebugLoc DL,void * & InsertPos)
```

Комментарий исходника

```
Look up the node specified by ID in CSEMap.  If it exists, return it.  If
not, return the insertion token that will make insertion faster.  Performs
additional processing for constant nodes.
```

<a id="sym-1921424"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1297 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(SelectionDAG * G)
```

Возвращает результат G->allnodes_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1299

```
1298 Возвращает G->allnodes_begin()
```

<a id="sym-1921425"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAG.h, строка 1300 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(SelectionDAG * G)
```

Возвращает результат G->allnodes_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1300–1302

```
1301 Возвращает G->allnodes_end()
```

<a id="sym-1921426"></a>

## llvm::SelectionDAGISel::SelectionDAGISel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 59 · prototype

```
llvm::SelectionDAGISel::SelectionDAGISel(TargetMachine & tm,CodeGenOpt::Level OL=CodeGenOpt::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921427"></a>

## llvm::SelectionDAGISel::getTargetLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 63 · function

```
const TargetLowering * llvm::SelectionDAGISel::getTargetLowering() const
```

AST · строки 63–63

```
63 Возвращает TLI
```

<a id="sym-1921428"></a>

## llvm::SelectionDAGISel::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 65 · prototype

```
void llvm::SelectionDAGISel::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921429"></a>

## llvm::SelectionDAGISel::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 67 · prototype

```
bool llvm::SelectionDAGISel::runOnMachineFunction(MachineFunction & MF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921430"></a>

## llvm::SelectionDAGISel::EmitFunctionEntryCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 69 · function

```
void llvm::SelectionDAGISel::EmitFunctionEntryCode()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1921431"></a>

## llvm::SelectionDAGISel::PreprocessISelDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 73 · function

```
void llvm::SelectionDAGISel::PreprocessISelDAG()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1921432"></a>

## llvm::SelectionDAGISel::PostprocessISelDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 77 · function

```
void llvm::SelectionDAGISel::PostprocessISelDAG()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1921433"></a>

## llvm::SelectionDAGISel::Select

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 80 · prototype

```
SDNode * llvm::SelectionDAGISel::Select(SDNode * N)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1921434"></a>

## llvm::SelectionDAGISel::SelectInlineAsmMemoryOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 87 · function

```
bool llvm::SelectionDAGISel::SelectInlineAsmMemoryOperand(const SDValue & Op,unsigned ConstraintID,std::vector<SDValue> & OutOps)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–91

```
90 Возвращает true
```

<a id="sym-1921435"></a>

## llvm::SelectionDAGISel::IsProfitableToFold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 95 · prototype

```
bool llvm::SelectionDAGISel::IsProfitableToFold(SDValue N,SDNode * U,SDNode * Root) const
```

Комментарий исходника

```
IsProfitableToFold - Returns true if it's profitable to fold the specific
operand node N of U during instruction selection that starts at Root.
```

<a id="sym-1921436"></a>

## llvm::SelectionDAGISel::IsLegalToFold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 101 · prototype

```
bool llvm::SelectionDAGISel::IsLegalToFold(SDValue N,SDNode * U,SDNode * Root,CodeGenOpt::Level OptLevel,bool IgnoreChains=false)
```

Комментарий исходника

```
IsLegalToFold - Returns true if the specific operand node N of
U can be folded during instruction selection that starts at Root.
FIXME: This is a static member function because the MSP430/X86
targets, which uses it during isel.  This could become a proper member.
```

<a id="sym-1921437"></a>

## llvm::SelectionDAGISel::getNumFixedFromVariadicInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 171 · function

```
int llvm::SelectionDAGISel::getNumFixedFromVariadicInfo(unsigned Flags)
```

AST · строки 171–173

```
172 Возвращает ((Flags&OPFL_VariadicInfo) >> 4)-1
```

<a id="sym-1921438"></a>

## llvm::SelectionDAGISel::ReplaceUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 183 · function

```
void llvm::SelectionDAGISel::ReplaceUses(SDValue F,SDValue T)
```

Передаёт управление CurDAG->ReplaceAllUsesOfValueWith с аргументами F, T. Сам вызов записан как отдельная инструкция.

AST · строки 183–185

```
184 Вызывает CurDAG->ReplaceAllUsesOfValueWith(F, T)
```

<a id="sym-1921439"></a>

## llvm::SelectionDAGISel::ReplaceUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 189 · function

```
void llvm::SelectionDAGISel::ReplaceUses(const SDValue * F,const SDValue * T,unsigned Num)
```

Передаёт управление CurDAG->ReplaceAllUsesOfValuesWith с аргументами F, T, Num. Сам вызов записан как отдельная инструкция.

AST · строки 189–191

```
190 Вызывает CurDAG->ReplaceAllUsesOfValuesWith(F, T, Num)
```

<a id="sym-1921440"></a>

## llvm::SelectionDAGISel::ReplaceUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 195 · function

```
void llvm::SelectionDAGISel::ReplaceUses(SDNode * F,SDNode * T)
```

Передаёт управление CurDAG->ReplaceAllUsesWith с аргументами F, T. Сам вызов записан как отдельная инструкция.

AST · строки 195–197

```
196 Вызывает CurDAG->ReplaceAllUsesWith(F, T)
```

<a id="sym-1921441"></a>

## llvm::SelectionDAGISel::SelectInlineAsmMemoryOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 202 · prototype

```
void llvm::SelectionDAGISel::SelectInlineAsmMemoryOperands(std::vector<SDValue> & Ops,SDLoc DL)
```

Комментарий исходника

```
SelectInlineAsmMemoryOperands - Calls to this are automatically generated
by tblgen.  Others should not call it.
```

<a id="sym-1921442"></a>

## llvm::SelectionDAGISel::CheckAndMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 207 · prototype

```
bool llvm::SelectionDAGISel::CheckAndMask(SDValue LHS,ConstantSDNode * RHS,int64_t DesiredMaskS) const
```

Комментарий исходника

```
Calls to these predicates are generated by tblgen.
```

<a id="sym-1921443"></a>

## llvm::SelectionDAGISel::CheckOrMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 209 · prototype

```
bool llvm::SelectionDAGISel::CheckOrMask(SDValue LHS,ConstantSDNode * RHS,int64_t DesiredMaskS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921444"></a>

## llvm::SelectionDAGISel::CheckPatternPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 217 · function

```
bool llvm::SelectionDAGISel::CheckPatternPredicate(unsigned PredNo) const
```

Передаёт управление llvm_unreachable с аргументами "Tblgen should generate the implementation of this!". Сам вызов записан как отдельная инструкция.

AST · строки 217–219

```
218 Вызывает llvm_unreachable("Tblgen should generate the implementation of this!")
```

<a id="sym-1921445"></a>

## llvm::SelectionDAGISel::CheckNodePredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 225 · function

```
bool llvm::SelectionDAGISel::CheckNodePredicate(SDNode * N,unsigned PredNo) const
```

Передаёт управление llvm_unreachable с аргументами "Tblgen should generate the implementation of this!". Сам вызов записан как отдельная инструкция.

AST · строки 225–227

```
226 Вызывает llvm_unreachable("Tblgen should generate the implementation of this!")
```

<a id="sym-1921446"></a>

## llvm::SelectionDAGISel::CheckComplexPattern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 229 · function

```
bool llvm::SelectionDAGISel::CheckComplexPattern(SDNode * Root,SDNode * Parent,SDValue N,unsigned PatternNo,SmallVectorImpl<std::pair<SDValue,SDNode * >> & Result)
```

Передаёт управление llvm_unreachable с аргументами "Tblgen should generate the implementation of this!". Сам вызов записан как отдельная инструкция.

AST · строки 229–233

```
232 Вызывает llvm_unreachable("Tblgen should generate the implementation of this!")
```

<a id="sym-1921447"></a>

## llvm::SelectionDAGISel::RunSDNodeXForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 235 · function

```
SDValue llvm::SelectionDAGISel::RunSDNodeXForm(SDValue V,unsigned XFormNo)
```

Передаёт управление llvm_unreachable с аргументами "Tblgen should generate this!". Сам вызов записан как отдельная инструкция.

AST · строки 235–237

```
236 Вызывает llvm_unreachable("Tblgen should generate this!")
```

<a id="sym-1921448"></a>

## llvm::SelectionDAGISel::SelectCodeCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 239 · prototype

```
SDNode * llvm::SelectionDAGISel::SelectCodeCommon(SDNode * NodeToMatch,const unsigned char * MatcherTable,unsigned TableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921449"></a>

## llvm::SelectionDAGISel::ComplexPatternFuncMutatesDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 245 · function

```
bool llvm::SelectionDAGISel::ComplexPatternFuncMutatesDAG() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–247

```
246 Возвращает false
```

<a id="sym-1921450"></a>

## llvm::SelectionDAGISel::Select_INLINEASM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 252 · prototype

```
SDNode * llvm::SelectionDAGISel::Select_INLINEASM(SDNode * N)
```

Комментарий исходника

```
Calls to these functions are generated by tblgen.
```

<a id="sym-1921451"></a>

## llvm::SelectionDAGISel::Select_READ_REGISTER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 253 · prototype

```
SDNode * llvm::SelectionDAGISel::Select_READ_REGISTER(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921452"></a>

## llvm::SelectionDAGISel::Select_WRITE_REGISTER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 254 · prototype

```
SDNode * llvm::SelectionDAGISel::Select_WRITE_REGISTER(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921453"></a>

## llvm::SelectionDAGISel::Select_UNDEF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 255 · prototype

```
SDNode * llvm::SelectionDAGISel::Select_UNDEF(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921454"></a>

## llvm::SelectionDAGISel::CannotYetSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 256 · prototype

```
void llvm::SelectionDAGISel::CannotYetSelect(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921455"></a>

## llvm::SelectionDAGISel::DoInstructionSelection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 259 · prototype

```
void llvm::SelectionDAGISel::DoInstructionSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921456"></a>

## llvm::SelectionDAGISel::MorphNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 260 · prototype

```
SDNode * llvm::SelectionDAGISel::MorphNode(SDNode * Node,unsigned TargetOpc,SDVTList VTs,ArrayRef<SDValue> Ops,unsigned EmitNodeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921457"></a>

## llvm::SelectionDAGISel::PrepareEHLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 266 · prototype

```
bool llvm::SelectionDAGISel::PrepareEHLandingPad()
```

Комментарий исходника

```
Prepares the landing pad to take incoming values or do other EH
personality specific tasks. Returns true if the block should be
instruction selected, false if no code should be emitted for it.
```

<a id="sym-1921458"></a>

## llvm::SelectionDAGISel::SelectAllBasicBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 269 · prototype

```
void llvm::SelectionDAGISel::SelectAllBasicBlocks(const Function & Fn)
```

Комментарий исходника

```
\brief Perform instruction selection on all basic blocks in the function.
```

<a id="sym-1921459"></a>

## llvm::SelectionDAGISel::SelectBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 274 · prototype

```
void llvm::SelectionDAGISel::SelectBasicBlock(BasicBlock::const_iterator Begin,BasicBlock::const_iterator End,bool & HadTailCall)
```

Комментарий исходника

```
\brief Perform instruction selection on a single basic block, for
instructions between \p Begin and \p End.  \p HadTailCall will be set
to true if a call in the block was translated as a tail call.
```

<a id="sym-1921460"></a>

## llvm::SelectionDAGISel::FinishBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 277 · prototype

```
void llvm::SelectionDAGISel::FinishBasicBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921461"></a>

## llvm::SelectionDAGISel::CodeGenAndEmitDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 279 · prototype

```
void llvm::SelectionDAGISel::CodeGenAndEmitDAG()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921462"></a>

## llvm::SelectionDAGISel::LowerArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 283 · prototype

```
void llvm::SelectionDAGISel::LowerArguments(const Function & F)
```

Комментарий исходника

```
\brief Generate instructions for lowering the incoming arguments of the
given function.
```

<a id="sym-1921463"></a>

## llvm::SelectionDAGISel::ComputeLiveOutVRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 285 · prototype

```
void llvm::SelectionDAGISel::ComputeLiveOutVRegInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921464"></a>

## llvm::SelectionDAGISel::CreateScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 291 · prototype

```
ScheduleDAGSDNodes * llvm::SelectionDAGISel::CreateScheduler()
```

Комментарий исходника

```
Create the scheduler. If a specific scheduler was specified
via the SchedulerRegistry, use it, otherwise select the
one preferred by the target.
```

<a id="sym-1921465"></a>

## llvm::SelectionDAGISel::UpdateChainsAndGlue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGISel.h, строка 297 · prototype

```
void llvm::SelectionDAGISel::UpdateChainsAndGlue(SDNode * NodeToMatch,SDValue InputChain,const SmallVectorImpl<SDNode * > & ChainNodesMatched,SDValue InputGlue,const SmallVectorImpl<SDNode * > & F,bool isMorphNodeTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921466"></a>

## llvm::checkForCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 53 · prototype

```
void llvm::checkForCycles(const SDNode * N,const SelectionDAG * DAG=nullptr,bool force=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921467"></a>

## llvm::ISD::isBuildVectorAllOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 70 · prototype

```
bool llvm::ISD::isBuildVectorAllOnes(const SDNode * N)
```

Комментарий исходника

```
Return true if the specified node is a
BUILD_VECTOR where all of the elements are ~0 or undef.
```

<a id="sym-1921468"></a>

## llvm::ISD::isBuildVectorAllZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 74 · prototype

```
bool llvm::ISD::isBuildVectorAllZeros(const SDNode * N)
```

Комментарий исходника

```
Return true if the specified node is a
BUILD_VECTOR where all of the elements are 0 or undef.
```

<a id="sym-1921469"></a>

## llvm::ISD::isBuildVectorOfConstantSDNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 78 · prototype

```
bool llvm::ISD::isBuildVectorOfConstantSDNodes(const SDNode * N)
```

Комментарий исходника

```
\brief Return true if the specified node is a BUILD_VECTOR node of
all ConstantSDNode or undef.
```

<a id="sym-1921470"></a>

## llvm::ISD::isBuildVectorOfConstantFPSDNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 82 · prototype

```
bool llvm::ISD::isBuildVectorOfConstantFPSDNodes(const SDNode * N)
```

Комментарий исходника

```
\brief Return true if the specified node is a BUILD_VECTOR node of
all ConstantFPSDNode or undef.
```

<a id="sym-1921471"></a>

## llvm::ISD::isScalarToVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 87 · prototype

```
bool llvm::ISD::isScalarToVector(const SDNode * N)
```

Комментарий исходника

```
Return true if the specified node is a
ISD::SCALAR_TO_VECTOR node or a BUILD_VECTOR node where only the low
element is not an undef.
```

<a id="sym-1921472"></a>

## llvm::ISD::allOperandsUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 91 · prototype

```
bool llvm::ISD::allOperandsUndef(const SDNode * N)
```

Комментарий исходника

```
Return true if the node has at least one operand
and all operands of the specified node are ISD::UNDEF.
```

<a id="sym-1921473"></a>

## llvm::SDValue::SDValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 111 · function

```
llvm::SDValue::SDValue()
```

AST · строки 111–111

```
111 Инициализирует — : Node(nullptr), ResNo(0)
111 Пустое тело функции.
```

<a id="sym-1921474"></a>

## llvm::SDValue::SDValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 112 · prototype

```
llvm::SDValue::SDValue(SDNode * node,unsigned resno)
```

[Разбор связанной реализации](symbols-1922.md#sym-1921620)

<a id="sym-1921475"></a>

## llvm::SDValue::getResNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 115 · function

```
unsigned llvm::SDValue::getResNo() const
```

AST · строки 115–115

```
115 Возвращает ResNo
```

<a id="sym-1921476"></a>

## llvm::SDValue::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 118 · function

```
SDNode * llvm::SDValue::getNode() const
```

AST · строки 118–118

```
118 Возвращает Node
```

<a id="sym-1921477"></a>

## llvm::SDValue::setNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 121 · function

```
void llvm::SDValue::setNode(SDNode * N)
```

Выполняет присваивание Node из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в Node значение N
```

<a id="sym-1921478"></a>

## llvm::SDValue::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 123 · function

```
SDNode * llvm::SDValue::operator ->() const
```

AST · строки 123–123

```
123 Возвращает Node
```

<a id="sym-1921479"></a>

## llvm::SDValue::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 125 · function

```
bool llvm::SDValue::operator ==(const SDValue & O) const
```

AST · строки 125–127

```
126 Возвращает Node == O.Node && ResNo == O.ResNo
```

<a id="sym-1921480"></a>

## llvm::SDValue::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 128 · function

```
bool llvm::SDValue::operator !=(const SDValue & O) const
```

AST · строки 128–130

```
129 Возвращает !operator==(O)
```

<a id="sym-1921481"></a>

## llvm::SDValue::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 131 · function

```
bool llvm::SDValue::operator <(const SDValue & O) const
```

AST · строки 131–133

```
132 Возвращает std::tie(Node, ResNo) < std::tie(O.Node, O.ResNo)
```

<a id="sym-1921482"></a>

## llvm::SDValue::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 134 · function

```
llvm::SDValue::operator bool() const
```

Результат определяет оператор != для левого операнда Node и правого операнда nullptr.

Границы Ctags · строки 134–136

```
135 Возвращает Node != nullptr
```

<a id="sym-1921483"></a>

## llvm::SDValue::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 138 · function

```
SDValue llvm::SDValue::getValue(unsigned R) const
```

Возвращает результат SDValue с аргументами Node, R. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает SDValue(Node, R)
```

<a id="sym-1921484"></a>

## llvm::SDValue::isOperandOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 143 · prototype

```
bool llvm::SDValue::isOperandOf(const SDNode * N) const
```

Комментарий исходника

```
Return true if this node is an operand of N.
```

<a id="sym-1921485"></a>

## llvm::SDValue::getValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 146 · prototype

```
EVT llvm::SDValue::getValueType() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921622)

Комментарий исходника

```
Return the ValueType of the referenced return value.
```

<a id="sym-1921486"></a>

## llvm::SDValue::getSimpleValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 149 · function

```
MVT llvm::SDValue::getSimpleValueType() const
```

AST · строки 149–151

```
150 Возвращает getValueType().getSimpleVT()
```

<a id="sym-1921487"></a>

## llvm::SDValue::getValueSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 154 · function

```
unsigned llvm::SDValue::getValueSizeInBits() const
```

AST · строки 154–156

```
155 Возвращает getValueType().getSizeInBits()
```

<a id="sym-1921488"></a>

## llvm::SDValue::getScalarValueSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 158 · function

```
unsigned llvm::SDValue::getScalarValueSizeInBits() const
```

AST · строки 158–160

```
159 Возвращает getValueType().getScalarType().getSizeInBits()
```

<a id="sym-1921489"></a>

## llvm::SDValue::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 163 · prototype

```
unsigned llvm::SDValue::getOpcode() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921621)

Комментарий исходника

```
Forwarding methods - These forward to the corresponding methods in SDNode.
```

<a id="sym-1921490"></a>

## llvm::SDValue::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 164 · prototype

```
unsigned llvm::SDValue::getNumOperands() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921623)

<a id="sym-1921491"></a>

## llvm::SDValue::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 165 · prototype

```
const SDValue & llvm::SDValue::getOperand(unsigned i) const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921624)

<a id="sym-1921492"></a>

## llvm::SDValue::getConstantOperandVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 166 · prototype

```
uint64_t llvm::SDValue::getConstantOperandVal(unsigned i) const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921625)

<a id="sym-1921493"></a>

## llvm::SDValue::isTargetMemoryOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 167 · prototype

```
bool llvm::SDValue::isTargetMemoryOpcode() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921627)

<a id="sym-1921494"></a>

## llvm::SDValue::isTargetOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 168 · prototype

```
bool llvm::SDValue::isTargetOpcode() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921626)

<a id="sym-1921495"></a>

## llvm::SDValue::isMachineOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 169 · prototype

```
bool llvm::SDValue::isMachineOpcode() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921628)

<a id="sym-1921496"></a>

## llvm::SDValue::getMachineOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 170 · prototype

```
unsigned llvm::SDValue::getMachineOpcode() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921629)

<a id="sym-1921497"></a>

## llvm::SDValue::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 171 · prototype

```
const DebugLoc & llvm::SDValue::getDebugLoc() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921632)

<a id="sym-1921498"></a>

## llvm::SDValue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 172 · prototype

```
void llvm::SDValue::dump() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921633)

<a id="sym-1921499"></a>

## llvm::SDValue::dumpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 173 · prototype

```
void llvm::SDValue::dumpr() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921634)

<a id="sym-1921500"></a>

## llvm::SDValue::reachesChainWithoutSideEffects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 180 · prototype

```
bool llvm::SDValue::reachesChainWithoutSideEffects(SDValue Dest,unsigned Depth=2) const
```

Комментарий исходника

```
Return true if this operand (which must be a chain) reaches the
specified operand without crossing any side-effecting instructions.
In practice, this looks through token factors and non-volatile loads.
In order to remain efficient, this only
looks a couple of nodes in, it does not do an exhaustive search.
```

<a id="sym-1921501"></a>

## llvm::SDValue::use_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 184 · prototype

```
bool llvm::SDValue::use_empty() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921630)

Комментарий исходника

```
Return true if there are no nodes using value ResNo of Node.
```

<a id="sym-1921502"></a>

## llvm::SDValue::hasOneUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 187 · prototype

```
bool llvm::SDValue::hasOneUse() const
```

[Разбор связанной реализации](symbols-1922.md#sym-1921631)

Комментарий исходника

```
Return true if there is exactly one node using value ResNo of Node.
```

<a id="sym-1921503"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 192 · function

```
SDValue llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 192–196

```
193 Объявляет — SDValue V;
194 Записывает в V.ResNo значение -1U
195 Возвращает V
```

<a id="sym-1921504"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 197 · function

```
SDValue llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 197–201

```
198 Объявляет — SDValue V;
199 Записывает в V.ResNo значение -2U
200 Возвращает V
```

<a id="sym-1921505"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 202 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const SDValue & Val)
```

AST · строки 202–205

```
203 Возвращает ((unsigned)((uintptr_t)Val.getNode() >> 4) ^ (unsigned)((uintptr_t)Val.getNode() >> 9)) + Val.getResNo()
```

<a id="sym-1921506"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 206 · function

```
bool llvm::DenseMapInfo::isEqual(const SDValue & LHS,const SDValue & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 206–208

```
207 Возвращает LHS == RHS
```

<a id="sym-1921507"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 217 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(SDValue & Val)
```

Возвращает результат Val.getNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает Val.getNode()
```

<a id="sym-1921508"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 223 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const SDValue & Val)
```

Возвращает результат Val.getNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает Val.getNode()
```

<a id="sym-1921509"></a>

## llvm::SDUse::SDUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 242 · prototype

```
llvm::SDUse::SDUse(const SDUse & U)
```

Явное объявление · строки 242–242

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1921510"></a>

## llvm::SDUse::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 243 · prototype

```
void llvm::SDUse::operator =(const SDUse & U)
```

Явное объявление · строки 243–243

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1921511"></a>

## llvm::SDUse::SDUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 246 · function

```
llvm::SDUse::SDUse()
```

AST · строки 246–246

```
246 Инициализирует — : Val(), User(nullptr), Prev(nullptr), Next(nullptr)
246 Пустое тело функции.
```

<a id="sym-1921512"></a>

## llvm::SDUse::operator const SDValue&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 249 · function

```
llvm::SDUse::operator const SDValue&() const
```

Границы Ctags · строки 249–249

```
249 Возвращает Val
```

<a id="sym-1921513"></a>

## llvm::SDUse::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 253 · function

```
const SDValue & llvm::SDUse::get() const
```

Границы Ctags · строки 253–253

```
253 Возвращает Val
```

<a id="sym-1921514"></a>

## llvm::SDUse::getUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 256 · function

```
SDNode * llvm::SDUse::getUser()
```

AST · строки 256–256

```
256 Возвращает User
```

<a id="sym-1921515"></a>

## llvm::SDUse::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 259 · function

```
SDUse * llvm::SDUse::getNext() const
```

AST · строки 259–259

```
259 Возвращает Next
```

<a id="sym-1921516"></a>

## llvm::SDUse::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 262 · function

```
SDNode * llvm::SDUse::getNode() const
```

Возвращает результат Val.getNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает Val.getNode()
```

<a id="sym-1921517"></a>

## llvm::SDUse::getResNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 264 · function

```
unsigned llvm::SDUse::getResNo() const
```

Возвращает результат Val.getResNo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает Val.getResNo()
```

<a id="sym-1921518"></a>

## llvm::SDUse::getValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 266 · function

```
EVT llvm::SDUse::getValueType() const
```

Возвращает результат Val.getValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает Val.getValueType()
```

<a id="sym-1921519"></a>

## llvm::SDUse::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 269 · function

```
bool llvm::SDUse::operator ==(const SDValue & V) const
```

Результат определяет оператор == для левого операнда Val и правого операнда V.

AST · строки 269–271

```
270 Возвращает Val == V
```

<a id="sym-1921520"></a>

## llvm::SDUse::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 274 · function

```
bool llvm::SDUse::operator !=(const SDValue & V) const
```

Результат определяет оператор != для левого операнда Val и правого операнда V.

AST · строки 274–276

```
275 Возвращает Val != V
```

<a id="sym-1921521"></a>

## llvm::SDUse::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 279 · function

```
bool llvm::SDUse::operator <(const SDValue & V) const
```

Результат определяет оператор < для левого операнда Val и правого операнда V.

AST · строки 279–281

```
280 Возвращает Val < V
```

<a id="sym-1921522"></a>

## llvm::SDUse::setUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 287 · function

```
void llvm::SDUse::setUser(SDNode * p)
```

Выполняет присваивание User из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в User значение p
```

<a id="sym-1921523"></a>

## llvm::SDUse::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 291 · prototype

```
void llvm::SDUse::set(const SDValue & V)
```

[Разбор связанной реализации](symbols-1922.md#sym-1921635)

Комментарий исходника

```
Remove this use from its existing use list, assign it the
given value, and add it to the new value's node's use list.
```

<a id="sym-1921524"></a>

## llvm::SDUse::setInitial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 294 · prototype

```
void llvm::SDUse::setInitial(const SDValue & V)
```

[Разбор связанной реализации](symbols-1922.md#sym-1921636)

Комментарий исходника

```
Like set, but only supports initializing a newly-allocated
SDUse with a non-null value.
```

<a id="sym-1921525"></a>

## llvm::SDUse::setNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 297 · prototype

```
void llvm::SDUse::setNode(SDNode * N)
```

[Разбор связанной реализации](symbols-1922.md#sym-1921637)

Комментарий исходника

```
Like set, but only sets the Node portion of the value,
leaving the ResNo portion unmodified.
```

<a id="sym-1921526"></a>

## llvm::SDUse::addToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 299 · function

```
void llvm::SDUse::addToList(SDUse ** List)
```

AST · строки 299–304

```
300 Записывает в Next значение *List
301 Если (Next)
301   Записывает в Next->Prev значение &Next
302 Записывает в Prev значение List
303 Записывает в *List значение this
```

<a id="sym-1921527"></a>

## llvm::SDUse::removeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 306 · function

```
void llvm::SDUse::removeFromList()
```

AST · строки 306–309

```
307 Записывает в *Prev значение Next
308 Если (Next)
308   Записывает в Next->Prev значение Prev
```

<a id="sym-1921528"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 316 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(SDUse & Val)
```

Возвращает результат Val.getNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–318

```
317 Возвращает Val.getNode()
```

<a id="sym-1921529"></a>

## llvm::SDNode::getValueTypeList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 371 · prototype

```
const EVT * llvm::SDNode::getValueTypeList(EVT VT)
```

Комментарий исходника

```
Return a pointer to the specified value type.
```

<a id="sym-1921530"></a>

## llvm::SDNode::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 385 · function

```
unsigned llvm::SDNode::getOpcode() const
```

AST · строки 385–385

```
385 Возвращает (unsigned short)NodeType
```

<a id="sym-1921531"></a>

## llvm::SDNode::isTargetOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 389 · function

```
bool llvm::SDNode::isTargetOpcode() const
```

Результат определяет оператор >= для левого операнда NodeType и правого операнда ISD::BUILTIN_OP_END.

AST · строки 389–389

```
389 Возвращает NodeType >= ISD::BUILTIN_OP_END
```

<a id="sym-1921532"></a>

## llvm::SDNode::isTargetMemoryOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 394 · function

```
bool llvm::SDNode::isTargetMemoryOpcode() const
```

Результат определяет оператор >= для левого операнда NodeType и правого операнда ISD::FIRST_TARGET_MEMORY_OPCODE.

AST · строки 394–396

```
395 Возвращает NodeType >= ISD::FIRST_TARGET_MEMORY_OPCODE
```

<a id="sym-1921533"></a>

## llvm::SDNode::isMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 403 · function

```
bool llvm::SDNode::isMemIntrinsic() const
```

AST · строки 403–406

```
404 Возвращает (NodeType == ISD::INTRINSIC_W_CHAIN || NodeType == ISD::INTRINSIC_VOID) && ((SubclassData >> 13) & 1)
```

<a id="sym-1921534"></a>

## llvm::SDNode::isMachineOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 410 · function

```
bool llvm::SDNode::isMachineOpcode() const
```

Результат определяет оператор < для левого операнда NodeType и правого операнда 0.

AST · строки 410–410

```
410 Возвращает NodeType < 0
```

<a id="sym-1921535"></a>

## llvm::SDNode::getMachineOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 415 · function

```
unsigned llvm::SDNode::getMachineOpcode() const
```

AST · строки 415–418

```
416 Вызывает assert(isMachineOpcode() && "Not a MachineInstr opcode!")
417 Возвращает ~NodeType
```

<a id="sym-1921536"></a>

## llvm::SDNode::getHasDebugValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 421 · function

```
bool llvm::SDNode::getHasDebugValue() const
```

AST · строки 421–421

```
421 Возвращает HasDebugValue
```

<a id="sym-1921537"></a>

## llvm::SDNode::setHasDebugValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 424 · function

```
void llvm::SDNode::setHasDebugValue(bool b)
```

Выполняет присваивание HasDebugValue из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–424

```
424 Записывает в HasDebugValue значение b
```

<a id="sym-1921538"></a>

## llvm::SDNode::use_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 427 · function

```
bool llvm::SDNode::use_empty() const
```

Результат определяет оператор == для левого операнда UseList и правого операнда nullptr.

AST · строки 427–427

```
427 Возвращает UseList == nullptr
```

<a id="sym-1921539"></a>

## llvm::SDNode::hasOneUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 430 · function

```
bool llvm::SDNode::hasOneUse() const
```

AST · строки 430–432

```
431 Возвращает !use_empty() && std::next(use_begin()) == use_end()
```

<a id="sym-1921540"></a>

## llvm::SDNode::use_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 436 · function

```
size_t llvm::SDNode::use_size() const
```

AST · строки 436–436

```
436 Возвращает std::distance(use_begin(), use_end())
```

<a id="sym-1921541"></a>

## llvm::SDNode::getNodeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 439 · function

```
int llvm::SDNode::getNodeId() const
```

AST · строки 439–439

```
439 Возвращает NodeId
```

<a id="sym-1921542"></a>

## llvm::SDNode::setNodeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 442 · function

```
void llvm::SDNode::setNodeId(int Id)
```

Выполняет присваивание NodeId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 442–442

```
442 Записывает в NodeId значение Id
```

<a id="sym-1921543"></a>

## llvm::SDNode::getIROrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 445 · function

```
unsigned llvm::SDNode::getIROrder() const
```

AST · строки 445–445

```
445 Возвращает IROrder
```

<a id="sym-1921544"></a>

## llvm::SDNode::setIROrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 448 · function

```
void llvm::SDNode::setIROrder(unsigned Order)
```

Выполняет присваивание IROrder из Order. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–448

```
448 Записывает в IROrder значение Order
```

<a id="sym-1921545"></a>

## llvm::SDNode::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 451 · function

```
const DebugLoc & llvm::SDNode::getDebugLoc() const
```

Границы Ctags · строки 451–451

```
451 Возвращает debugLoc
```

<a id="sym-1921546"></a>

## llvm::SDNode::setDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 455 · function

```
void llvm::SDNode::setDebugLoc(DebugLoc dl)
```

AST · строки 455–455

```
455 Записывает в debugLoc значение std::move(dl)
```

<a id="sym-1921547"></a>

## llvm::SDNode::use_iterator::use_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 461 · function

```
llvm::SDNode::use_iterator::use_iterator(SDUse * op)
```

AST · строки 461–462

```
461 Инициализирует — : Op(op)
461 Пустое тело функции.
```

<a id="sym-1921548"></a>

## llvm::SDNode::use_iterator::use_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 471 · function

```
llvm::SDNode::use_iterator::use_iterator(const use_iterator & I)
```

AST · строки 471–471

```
471 Инициализирует — : Op(I.Op)
471 Пустое тело функции.
```

<a id="sym-1921549"></a>

## llvm::SDNode::use_iterator::use_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 472 · function

```
llvm::SDNode::use_iterator::use_iterator()
```

AST · строки 472–472

```
472 Инициализирует — : Op(nullptr)
472 Пустое тело функции.
```

<a id="sym-1921550"></a>

## llvm::SDNode::use_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 474 · function

```
bool llvm::SDNode::use_iterator::operator ==(const use_iterator & x) const
```

Результат определяет оператор == для левого операнда Op и правого операнда x.Op.

AST · строки 474–476

```
475 Возвращает Op == x.Op
```

<a id="sym-1921551"></a>

## llvm::SDNode::use_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 477 · function

```
bool llvm::SDNode::use_iterator::operator !=(const use_iterator & x) const
```

AST · строки 477–479

```
478 Возвращает !operator==(x)
```

<a id="sym-1921552"></a>

## llvm::SDNode::use_iterator::atEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 482 · function

```
bool llvm::SDNode::use_iterator::atEnd() const
```

Результат определяет оператор == для левого операнда Op и правого операнда nullptr.

AST · строки 482–482

```
482 Возвращает Op == nullptr
```

<a id="sym-1921553"></a>

## llvm::SDNode::use_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 485 · function

```
use_iterator & llvm::SDNode::use_iterator::operator ++()
```

Границы Ctags · строки 485–489

```
486 Вызывает assert(Op && "Cannot increment end iterator!")
487 Записывает в Op значение Op->getNext()
488 Возвращает *this
```

<a id="sym-1921554"></a>

## llvm::SDNode::use_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 491 · function

```
use_iterator llvm::SDNode::use_iterator::operator ++(int)
```

AST · строки 491–493

```
492 Объявляет — use_iterator tmp = *this;
492 Операция — ++*this
492 Возвращает tmp
```

<a id="sym-1921555"></a>

## llvm::SDNode::use_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 496 · function

```
SDNode * llvm::SDNode::use_iterator::operator *() const
```

AST · строки 496–499

```
497 Вызывает assert(Op && "Cannot dereference end iterator!")
498 Возвращает Op->getUser()
```

<a id="sym-1921556"></a>

## llvm::SDNode::use_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 501 · function

```
SDNode * llvm::SDNode::use_iterator::operator ->() const
```

AST с фрагментами · строки 501–501

```
501 Возвращает operator*()
```

<a id="sym-1921557"></a>

## llvm::SDNode::use_iterator::getUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 503 · function

```
SDUse & llvm::SDNode::use_iterator::getUse() const
```

Границы Ctags · строки 503–503

```
503 Возвращает *Op
```

<a id="sym-1921558"></a>

## llvm::SDNode::use_iterator::getOperandNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 506 · function

```
unsigned llvm::SDNode::use_iterator::getOperandNo() const
```

AST · строки 506–509

```
507 Вызывает assert(Op && "Cannot dereference end iterator!")
508 Возвращает (unsigned)(Op - Op->getUser()->OperandList)
```

<a id="sym-1921559"></a>

## llvm::SDNode::use_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 513 · function

```
use_iterator llvm::SDNode::use_begin() const
```

Возвращает результат use_iterator с аргументами UseList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–515

```
514 Возвращает use_iterator(UseList)
```

<a id="sym-1921560"></a>

## llvm::SDNode::use_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 517 · function

```
use_iterator llvm::SDNode::use_end()
```

Возвращает результат use_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–517

```
517 Возвращает use_iterator(nullptr)
```

<a id="sym-1921561"></a>

## llvm::SDNode::uses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 519 · function

```
iterator_range<use_iterator> llvm::SDNode::uses()
```

AST · строки 519–521

```
520 Возвращает iterator_range<use_iterator>(use_begin(), use_end())
```

<a id="sym-1921562"></a>

## llvm::SDNode::uses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 522 · function

```
iterator_range<use_iterator> llvm::SDNode::uses() const
```

AST · строки 522–524

```
523 Возвращает iterator_range<use_iterator>(use_begin(), use_end())
```

<a id="sym-1921563"></a>

## llvm::SDNode::hasNUsesOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 528 · prototype

```
bool llvm::SDNode::hasNUsesOfValue(unsigned NUses,unsigned Value) const
```

Комментарий исходника

```
Return true if there are exactly NUSES uses of the indicated value.
This method ignores uses of other values defined by this operation.
```

<a id="sym-1921564"></a>

## llvm::SDNode::hasAnyUseOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 532 · prototype

```
bool llvm::SDNode::hasAnyUseOfValue(unsigned Value) const
```

Комментарий исходника

```
Return true if there are any use of the indicated value.
This method ignores uses of other values defined by this operation.
```

<a id="sym-1921565"></a>

## llvm::SDNode::isOnlyUserOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 535 · prototype

```
bool llvm::SDNode::isOnlyUserOf(const SDNode * N) const
```

Комментарий исходника

```
Return true if this node is the only use of N.
```

<a id="sym-1921566"></a>

## llvm::SDNode::isOperandOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 538 · prototype

```
bool llvm::SDNode::isOperandOf(const SDNode * N) const
```

Комментарий исходника

```
Return true if this node is an operand of N.
```

<a id="sym-1921567"></a>

## llvm::SDNode::isPredecessorOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 543 · function

```
bool llvm::SDNode::isPredecessorOf(const SDNode * N) const
```

Возвращает результат N->hasPredecessor с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–545

```
544 Возвращает N->hasPredecessor(this)
```

<a id="sym-1921568"></a>

## llvm::SDNode::hasPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 551 · prototype

```
bool llvm::SDNode::hasPredecessor(const SDNode * N) const
```

Комментарий исходника

```
Return true if N is a predecessor of this node.
N is either an operand of this node, or can be reached by recursively
traversing up the operands.
NOTE: This is an expensive method. Use it carefully.
```

<a id="sym-1921569"></a>

## llvm::SDNode::hasPredecessorHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 562 · prototype

```
bool llvm::SDNode::hasPredecessorHelper(const SDNode * N,SmallPtrSetImpl<const SDNode * > & Visited,SmallVectorImpl<const SDNode * > & Worklist) const
```

Комментарий исходника

```
Return true if N is a predecessor of this node.
N is either an operand of this node, or can be reached by recursively
traversing up the operands.
In this helper the Visited and worklist sets are held externally to
cache predecessors over multiple invocations. If you want to test for
multiple predecessors this method is preferable to multiple calls to
hasPredecessor. Be sure to clear Visited and Worklist if the DAG
changes.
NOTE: This is still very expensive. Use carefully.
```

<a id="sym-1921570"></a>

## llvm::SDNode::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 567 · function

```
unsigned llvm::SDNode::getNumOperands() const
```

AST · строки 567–567

```
567 Возвращает NumOperands
```

<a id="sym-1921571"></a>

## llvm::SDNode::getConstantOperandVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 570 · prototype

```
uint64_t llvm::SDNode::getConstantOperandVal(unsigned Num) const
```

Комментарий исходника

```
Helper method returns the integer value of a ConstantSDNode operand.
```

<a id="sym-1921572"></a>

## llvm::SDNode::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 572 · function

```
const SDValue & llvm::SDNode::getOperand(unsigned Num) const
```

Границы Ctags · строки 572–575

```
573 Вызывает assert(Num < NumOperands && "Invalid child # of SDNode!")
574 Возвращает OperandList[Num]
```

<a id="sym-1921573"></a>

## llvm::SDNode::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 578 · function

```
op_iterator llvm::SDNode::op_begin() const
```

AST · строки 578–578

```
578 Возвращает OperandList
```

<a id="sym-1921574"></a>

## llvm::SDNode::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 579 · function

```
op_iterator llvm::SDNode::op_end() const
```

AST · строки 579–579

```
579 Возвращает OperandList+NumOperands
```

<a id="sym-1921575"></a>

## llvm::SDNode::ops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 580 · function

```
ArrayRef<SDUse> llvm::SDNode::ops() const
```

AST · строки 580–580

```
580 Возвращает makeArrayRef(op_begin(), op_end())
```

<a id="sym-1921576"></a>

## llvm::SDNode::value_op_iterator::value_op_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 588 · function

```
llvm::SDNode::value_op_iterator::value_op_iterator(SDUse * U=nullptr)
```

AST · строки 588–589

```
589 Инициализирует — : iterator_adaptor_base(U)
589 Пустое тело функции.
```

<a id="sym-1921577"></a>

## llvm::SDNode::value_op_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 591 · function

```
const SDValue & llvm::SDNode::value_op_iterator::operator *() const
```

Возвращает результат I->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 591–591

```
591 Возвращает I->get()
```

<a id="sym-1921578"></a>

## llvm::SDNode::op_values

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 594 · function

```
iterator_range<value_op_iterator> llvm::SDNode::op_values() const
```

AST · строки 594–597

```
595 Возвращает iterator_range<value_op_iterator>(value_op_iterator(op_begin()), value_op_iterator(op_end()))
```

<a id="sym-1921579"></a>

## llvm::SDNode::getVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 599 · function

```
SDVTList llvm::SDNode::getVTList() const
```

AST · строки 599–602

```
600 Объявляет — SDVTList X = { ValueList, NumValues };
601 Возвращает X
```

<a id="sym-1921580"></a>

## llvm::SDNode::getGluedNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 606 · function

```
SDNode * llvm::SDNode::getGluedNode() const
```

AST · строки 606–611

```
607 Если (getNumOperands() != 0 && getOperand(getNumOperands()-1).getValueType() == MVT::Glue)
609   Возвращает getOperand(getNumOperands()-1).getNode()
610 Возвращает nullptr
```

<a id="sym-1921581"></a>

## llvm::SDNode::getGluedMachineNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 615 · function

```
const SDNode * llvm::SDNode::getGluedMachineNode() const
```

AST · строки 615–627

```
616 Объявляет — const SDNode *FoundNode = this;
620 Цикл с условием — while (!FoundNode->isMachineOpcode())
621   Объявляет — const SDNode *N = FoundNode->getGluedNode();
622   Если (!N)
622     Выходит из ближайшего цикла или switch — break;
623   Записывает в FoundNode значение N
626 Возвращает FoundNode
```

<a id="sym-1921582"></a>

## llvm::SDNode::getGluedUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 631 · function

```
SDNode * llvm::SDNode::getGluedUser() const
```

AST · строки 631–636

```
632 Цикл — for (use_iterator UI = use_begin(), UE = use_end(); UI != UE; ++UI)
633   Если (UI.getUse().get().getValueType() == MVT::Glue)
634     Возвращает *UI
635 Возвращает nullptr
```

<a id="sym-1921583"></a>

## llvm::SDNode::getNumValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 639 · function

```
unsigned llvm::SDNode::getNumValues() const
```

AST · строки 639–639

```
639 Возвращает NumValues
```

<a id="sym-1921584"></a>

## llvm::SDNode::getValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 642 · function

```
EVT llvm::SDNode::getValueType(unsigned ResNo) const
```

AST · строки 642–645

```
643 Вызывает assert(ResNo < NumValues && "Illegal result number!")
644 Возвращает ValueList[ResNo]
```

<a id="sym-1921585"></a>

## llvm::SDNode::getSimpleValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 648 · function

```
MVT llvm::SDNode::getSimpleValueType(unsigned ResNo) const
```

AST · строки 648–650

```
649 Возвращает getValueType(ResNo).getSimpleVT()
```

<a id="sym-1921586"></a>

## llvm::SDNode::getValueSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 653 · function

```
unsigned llvm::SDNode::getValueSizeInBits(unsigned ResNo) const
```

AST · строки 653–655

```
654 Возвращает getValueType(ResNo).getSizeInBits()
```

<a id="sym-1921587"></a>

## llvm::SDNode::value_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 658 · function

```
value_iterator llvm::SDNode::value_begin() const
```

AST · строки 658–658

```
658 Возвращает ValueList
```

<a id="sym-1921588"></a>

## llvm::SDNode::value_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 659 · function

```
value_iterator llvm::SDNode::value_end() const
```

AST · строки 659–659

```
659 Возвращает ValueList+NumValues
```

<a id="sym-1921589"></a>

## llvm::SDNode::getOperationName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 662 · prototype

```
std::string llvm::SDNode::getOperationName(const SelectionDAG * G=nullptr) const
```

Комментарий исходника

```
Return the opcode of this operation for printing.
```

<a id="sym-1921590"></a>

## llvm::SDNode::getIndexedModeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 663 · prototype

```
const char * llvm::SDNode::getIndexedModeName(ISD::MemIndexedMode AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921591"></a>

## llvm::SDNode::print_types

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 664 · prototype

```
void llvm::SDNode::print_types(raw_ostream & OS,const SelectionDAG * G) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921592"></a>

## llvm::SDNode::print_details

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 665 · prototype

```
void llvm::SDNode::print_details(raw_ostream & OS,const SelectionDAG * G) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921593"></a>

## llvm::SDNode::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 666 · prototype

```
void llvm::SDNode::print(raw_ostream & OS,const SelectionDAG * G=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921594"></a>

## llvm::SDNode::printr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 667 · prototype

```
void llvm::SDNode::printr(raw_ostream & OS,const SelectionDAG * G=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921595"></a>

## llvm::SDNode::printrFull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 675 · prototype

```
void llvm::SDNode::printrFull(raw_ostream & O,const SelectionDAG * G=nullptr) const
```

Комментарий исходника

```
Print a SelectionDAG node and all children down to
the leaves.  The given SelectionDAG allows target-specific nodes
to be printed in human-readable form.  Unlike printr, this will
print the whole DAG, including children that appear multiple
times.
```

<a id="sym-1921596"></a>

## llvm::SDNode::printrWithDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 683 · prototype

```
void llvm::SDNode::printrWithDepth(raw_ostream & O,const SelectionDAG * G=nullptr,unsigned depth=100) const
```

Комментарий исходника

```
Print a SelectionDAG node and children up to
depth "depth."  The given SelectionDAG allows target-specific
nodes to be printed in human-readable form.  Unlike printr, this
will print children that appear multiple times wherever they are
used.
```

<a id="sym-1921597"></a>

## llvm::SDNode::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 688 · prototype

```
void llvm::SDNode::dump() const
```

Комментарий исходника

```
Dump this node, for debugging.
```

<a id="sym-1921598"></a>

## llvm::SDNode::dumpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 691 · prototype

```
void llvm::SDNode::dumpr() const
```

Комментарий исходника

```
Dump (recursively) this node and its use-def subgraph.
```

<a id="sym-1921599"></a>

## llvm::SDNode::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 696 · prototype

```
void llvm::SDNode::dump(const SelectionDAG * G) const
```

Комментарий исходника

```
Dump this node, for debugging.
The given SelectionDAG allows target-specific nodes to be printed
in human-readable form.
```

<a id="sym-1921600"></a>

## llvm::SDNode::dumpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 701 · prototype

```
void llvm::SDNode::dumpr(const SelectionDAG * G) const
```

Комментарий исходника

```
Dump (recursively) this node and its use-def subgraph.
The given SelectionDAG allows target-specific nodes to be printed
in human-readable form.
```

<a id="sym-1921601"></a>

## llvm::SDNode::dumprFull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 707 · prototype

```
void llvm::SDNode::dumprFull(const SelectionDAG * G=nullptr) const
```

Комментарий исходника

```
printrFull to dbgs().  The given SelectionDAG allows
target-specific nodes to be printed in human-readable form.
Unlike dumpr, this will print the whole DAG, including children
that appear multiple times.
```

<a id="sym-1921602"></a>

## llvm::SDNode::dumprWithDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 714 · prototype

```
void llvm::SDNode::dumprWithDepth(const SelectionDAG * G=nullptr,unsigned depth=100) const
```

Комментарий исходника

```
printrWithDepth to dbgs().  The given
SelectionDAG allows target-specific nodes to be printed in
human-readable form.  Unlike dumpr, this will print children
that appear multiple times wherever they are used.
```

<a id="sym-1921603"></a>

## llvm::SDNode::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 718 · prototype

```
void llvm::SDNode::Profile(FoldingSetNodeID & ID) const
```

Комментарий исходника

```
Gather unique data for the node.
```

<a id="sym-1921604"></a>

## llvm::SDNode::addUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 721 · function

```
void llvm::SDNode::addUse(SDUse & U)
```

Передаёт управление U.addToList с аргументами &UseList. Сам вызов записан как отдельная инструкция.

AST · строки 721–721

```
721 Вызывает U.addToList(&UseList)
```

<a id="sym-1921605"></a>

## llvm::SDNode::getSDVTList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 724 · function

```
SDVTList llvm::SDNode::getSDVTList(EVT VT)
```

AST · строки 724–727

```
725 Объявляет — SDVTList Ret = { getValueTypeList(VT), 1 };
726 Возвращает Ret
```

<a id="sym-1921606"></a>

## llvm::SDNode::SDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 729 · function

```
llvm::SDNode::SDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,ArrayRef<SDValue> Ops)
```

AST · строки 729–747

```
731 Инициализирует — : NodeType(Opc), OperandsNeedDelete(true), HasDebugValue(false), SubclassData(0), NodeId(-1), OperandList(Ops.size() ? new SDUse[Ops.size()] : nullptr), ValueList(VTs.VTs), UseList(nullptr), NumOperands(Ops.size()), NumValues(VTs.NumVTs), IROrder(Order), debugLoc(std::move(dl))
736 Вызывает assert(debugLoc.hasTrivialDestructor() && "Expected trivial destructor")
737 Вызывает assert(NumOperands == Ops.size() && "NumOperands wasn't wide enough for its operands!")
739 Вызывает assert(NumValues == VTs.NumVTs && "NumValues wasn't wide enough for its operands!")
741 Цикл — for (unsigned i = 0; i != Ops.size(); ++i)
742   Вызывает assert(OperandList && "no operands available")
743   Вызывает OperandList[i].setUser(this)
744   Вызывает OperandList[i].setInitial(Ops[i])
746 Вызывает checkForCycles(this)
```

<a id="sym-1921607"></a>

## llvm::SDNode::SDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 751 · function

```
llvm::SDNode::SDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs)
```

AST · строки 751–759

```
752 Инициализирует — : NodeType(Opc), OperandsNeedDelete(false), HasDebugValue(false), SubclassData(0), NodeId(-1), OperandList(nullptr), ValueList(VTs.VTs), UseList(nullptr), NumOperands(0), NumValues(VTs.NumVTs), IROrder(Order), debugLoc(std::move(dl))
756 Вызывает assert(debugLoc.hasTrivialDestructor() && "Expected trivial destructor")
757 Вызывает assert(NumValues == VTs.NumVTs && "NumValues wasn't wide enough for its operands!")
```

<a id="sym-1921608"></a>

## llvm::SDNode::InitOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 762 · function

```
void llvm::SDNode::InitOperands(SDUse * Ops,const SDValue & Op0)
```

AST · строки 762–768

```
763 Вызывает Ops[0].setUser(this)
764 Вызывает Ops[0].setInitial(Op0)
765 Записывает в NumOperands значение 1
766 Записывает в OperandList значение Ops
767 Вызывает checkForCycles(this)
```

<a id="sym-1921609"></a>

## llvm::SDNode::InitOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 771 · function

```
void llvm::SDNode::InitOperands(SDUse * Ops,const SDValue & Op0,const SDValue & Op1)
```

AST · строки 771–779

```
772 Вызывает Ops[0].setUser(this)
773 Вызывает Ops[0].setInitial(Op0)
774 Вызывает Ops[1].setUser(this)
775 Вызывает Ops[1].setInitial(Op1)
776 Записывает в NumOperands значение 2
777 Записывает в OperandList значение Ops
778 Вызывает checkForCycles(this)
```

<a id="sym-1921610"></a>

## llvm::SDNode::InitOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 782 · function

```
void llvm::SDNode::InitOperands(SDUse * Ops,const SDValue & Op0,const SDValue & Op1,const SDValue & Op2)
```

AST · строки 782–793

```
784 Вызывает Ops[0].setUser(this)
785 Вызывает Ops[0].setInitial(Op0)
786 Вызывает Ops[1].setUser(this)
787 Вызывает Ops[1].setInitial(Op1)
788 Вызывает Ops[2].setUser(this)
789 Вызывает Ops[2].setInitial(Op2)
790 Записывает в NumOperands значение 3
791 Записывает в OperandList значение Ops
792 Вызывает checkForCycles(this)
```

<a id="sym-1921611"></a>

## llvm::SDNode::InitOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 796 · function

```
void llvm::SDNode::InitOperands(SDUse * Ops,const SDValue & Op0,const SDValue & Op1,const SDValue & Op2,const SDValue & Op3)
```

AST · строки 796–809

```
798 Вызывает Ops[0].setUser(this)
799 Вызывает Ops[0].setInitial(Op0)
800 Вызывает Ops[1].setUser(this)
801 Вызывает Ops[1].setInitial(Op1)
802 Вызывает Ops[2].setUser(this)
803 Вызывает Ops[2].setInitial(Op2)
804 Вызывает Ops[3].setUser(this)
805 Вызывает Ops[3].setInitial(Op3)
806 Записывает в NumOperands значение 4
807 Записывает в OperandList значение Ops
808 Вызывает checkForCycles(this)
```

<a id="sym-1921612"></a>

## llvm::SDNode::InitOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 812 · function

```
void llvm::SDNode::InitOperands(SDUse * Ops,const SDValue * Vals,unsigned N)
```

AST · строки 812–822

```
813 Цикл — for (unsigned i = 0; i != N; ++i)
814   Вызывает Ops[i].setUser(this)
815   Вызывает Ops[i].setInitial(Vals[i])
817 Записывает в NumOperands значение N
818 Вызывает assert(NumOperands == N && "NumOperands wasn't wide enough for its operands!")
820 Записывает в OperandList значение Ops
821 Вызывает checkForCycles(this)
```

<a id="sym-1921613"></a>

## llvm::SDNode::DropOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 825 · prototype

```
void llvm::SDNode::DropOperands()
```

Комментарий исходника

```
Release the operands and set this node to have zero operands.
```

<a id="sym-1921614"></a>

## llvm::SDLoc::SDLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 845 · function

```
llvm::SDLoc::SDLoc()
```

AST · строки 845–845

```
845 Инициализирует — : Ptr(nullptr), IROrder(0)
845 Пустое тело функции.
```

<a id="sym-1921615"></a>

## llvm::SDLoc::SDLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 846 · function

```
llvm::SDLoc::SDLoc(const SDNode * N)
```

AST · строки 846–848

```
846 Инициализирует — : Ptr(N), IROrder(-1)
847 Вызывает assert(N && "null SDNode")
```

<a id="sym-1921616"></a>

## llvm::SDLoc::SDLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 849 · function

```
llvm::SDLoc::SDLoc(const SDValue V)
```

AST · строки 849–851

```
849 Инициализирует — : Ptr(V.getNode()), IROrder(-1)
850 Вызывает assert(Ptr && "null SDNode")
```

<a id="sym-1921617"></a>

## llvm::SDLoc::SDLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 852 · function

```
llvm::SDLoc::SDLoc(const Instruction * I,int Order)
```

AST · строки 852–854

```
852 Инициализирует — : Ptr(I), IROrder(Order)
853 Вызывает assert(Order >= 0 && "bad IROrder")
```

<a id="sym-1921618"></a>

## llvm::SDLoc::getIROrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 855 · function

```
unsigned llvm::SDLoc::getIROrder()
```

AST · строки 855–861

```
856 Если (IROrder >= 0 || Ptr == nullptr)
857   Возвращает (unsigned)IROrder
859 Объявляет — const SDNode *N = (const SDNode*)(Ptr);
860 Возвращает N->getIROrder()
```

<a id="sym-1921619"></a>

## llvm::SDLoc::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 862 · function

```
DebugLoc llvm::SDLoc::getDebugLoc()
```

AST · строки 862–872

```
863 Если (!Ptr)
864   Возвращает DebugLoc()
866 Если (IROrder >= 0)
867   Объявляет — const Instruction *I = (const Instruction*)(Ptr);
868   Возвращает I->getDebugLoc()
870 Объявляет — const SDNode *N = (const SDNode*)(Ptr);
871 Возвращает N->getDebugLoc()
```

<a id="sym-1921620"></a>

## llvm::SDValue::SDValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 878 · function

```
llvm::SDValue::SDValue(SDNode * node,unsigned resno)
```

AST · строки 878–883

```
879 Инициализирует — : Node(node), ResNo(resno)
880 Вызывает assert((!Node || ResNo < Node->getNumValues()) && "Invalid result number for the given node!")
882 Вызывает assert(ResNo < -2U && "Cannot use result numbers reserved for DenseMaps.")
```

<a id="sym-1921621"></a>

## llvm::SDValue::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 885 · function

```
unsigned llvm::SDValue::getOpcode() const
```

Возвращает результат Node->getOpcode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–887

```
886 Возвращает Node->getOpcode()
```

<a id="sym-1921622"></a>

## llvm::SDValue::getValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 888 · function

```
EVT llvm::SDValue::getValueType() const
```

Возвращает результат Node->getValueType с аргументами ResNo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–890

```
889 Возвращает Node->getValueType(ResNo)
```

<a id="sym-1921623"></a>

## llvm::SDValue::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 891 · function

```
unsigned llvm::SDValue::getNumOperands() const
```

Возвращает результат Node->getNumOperands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–893

```
892 Возвращает Node->getNumOperands()
```

<a id="sym-1921624"></a>

## llvm::SDValue::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 894 · function

```
const SDValue & llvm::SDValue::getOperand(unsigned i) const
```

Возвращает результат Node->getOperand с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 894–896

```
895 Возвращает Node->getOperand(i)
```

<a id="sym-1921625"></a>

## llvm::SDValue::getConstantOperandVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 897 · function

```
uint64_t llvm::SDValue::getConstantOperandVal(unsigned i) const
```

Возвращает результат Node->getConstantOperandVal с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–899

```
898 Возвращает Node->getConstantOperandVal(i)
```

<a id="sym-1921626"></a>

## llvm::SDValue::isTargetOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 900 · function

```
bool llvm::SDValue::isTargetOpcode() const
```

Возвращает результат Node->isTargetOpcode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–902

```
901 Возвращает Node->isTargetOpcode()
```

<a id="sym-1921627"></a>

## llvm::SDValue::isTargetMemoryOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 903 · function

```
bool llvm::SDValue::isTargetMemoryOpcode() const
```

Возвращает результат Node->isTargetMemoryOpcode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–905

```
904 Возвращает Node->isTargetMemoryOpcode()
```

<a id="sym-1921628"></a>

## llvm::SDValue::isMachineOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 906 · function

```
bool llvm::SDValue::isMachineOpcode() const
```

Возвращает результат Node->isMachineOpcode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–908

```
907 Возвращает Node->isMachineOpcode()
```

<a id="sym-1921629"></a>

## llvm::SDValue::getMachineOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 909 · function

```
unsigned llvm::SDValue::getMachineOpcode() const
```

Возвращает результат Node->getMachineOpcode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–911

```
910 Возвращает Node->getMachineOpcode()
```

<a id="sym-1921630"></a>

## llvm::SDValue::use_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 912 · function

```
bool llvm::SDValue::use_empty() const
```

AST · строки 912–914

```
913 Возвращает !Node->hasAnyUseOfValue(ResNo)
```

<a id="sym-1921631"></a>

## llvm::SDValue::hasOneUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 915 · function

```
bool llvm::SDValue::hasOneUse() const
```

Возвращает результат Node->hasNUsesOfValue с аргументами 1, ResNo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–917

```
916 Возвращает Node->hasNUsesOfValue(1, ResNo)
```

<a id="sym-1921632"></a>

## llvm::SDValue::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 918 · function

```
const DebugLoc & llvm::SDValue::getDebugLoc() const
```

Возвращает результат Node->getDebugLoc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 918–920

```
919 Возвращает Node->getDebugLoc()
```

<a id="sym-1921633"></a>

## llvm::SDValue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 921 · function

```
void llvm::SDValue::dump() const
```

Возвращает результат Node->dump без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–923

```
922 Возвращает Node->dump()
```

<a id="sym-1921634"></a>

## llvm::SDValue::dumpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 924 · function

```
void llvm::SDValue::dumpr() const
```

Возвращает результат Node->dumpr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–926

```
925 Возвращает Node->dumpr()
```

<a id="sym-1921635"></a>

## llvm::SDUse::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 929 · function

```
void llvm::SDUse::set(const SDValue & V)
```

AST · строки 929–933

```
930 Если (Val.getNode())
930   Вызывает removeFromList()
931 Записывает в Val значение V
932 Если (V.getNode())
932   Вызывает V.getNode()->addUse(*this)
```

<a id="sym-1921636"></a>

## llvm::SDUse::setInitial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 935 · function

```
void llvm::SDUse::setInitial(const SDValue & V)
```

AST · строки 935–938

```
936 Записывает в Val значение V
937 Вызывает V.getNode()->addUse(*this)
```

<a id="sym-1921637"></a>

## llvm::SDUse::setNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 940 · function

```
void llvm::SDUse::setNode(SDNode * N)
```

AST · строки 940–944

```
941 Если (Val.getNode())
941   Вызывает removeFromList()
942 Вызывает Val.setNode(N)
943 Если (N)
943   Вызывает N->addUse(*this)
```

<a id="sym-1921638"></a>

## llvm::SDNodeFlags::SDNodeFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 962 · function

```
llvm::SDNodeFlags::SDNodeFlags()
```

AST · строки 962–971

```
963 Записывает в NoUnsignedWrap значение false
964 Записывает в NoSignedWrap значение false
965 Записывает в Exact значение false
966 Записывает в UnsafeAlgebra значение false
967 Записывает в NoNaNs значение false
968 Записывает в NoInfs значение false
969 Записывает в NoSignedZeros значение false
970 Записывает в AllowReciprocal значение false
```

<a id="sym-1921639"></a>

## llvm::SDNodeFlags::setNoUnsignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 974 · function

```
void llvm::SDNodeFlags::setNoUnsignedWrap(bool b)
```

Выполняет присваивание NoUnsignedWrap из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 974–974

```
974 Записывает в NoUnsignedWrap значение b
```

<a id="sym-1921640"></a>

## llvm::SDNodeFlags::setNoSignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 975 · function

```
void llvm::SDNodeFlags::setNoSignedWrap(bool b)
```

Выполняет присваивание NoSignedWrap из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 975–975

```
975 Записывает в NoSignedWrap значение b
```

<a id="sym-1921641"></a>

## llvm::SDNodeFlags::setExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 976 · function

```
void llvm::SDNodeFlags::setExact(bool b)
```

Выполняет присваивание Exact из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 976–976

```
976 Записывает в Exact значение b
```

<a id="sym-1921642"></a>

## llvm::SDNodeFlags::setUnsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 977 · function

```
void llvm::SDNodeFlags::setUnsafeAlgebra(bool b)
```

Выполняет присваивание UnsafeAlgebra из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 977–977

```
977 Записывает в UnsafeAlgebra значение b
```

<a id="sym-1921643"></a>

## llvm::SDNodeFlags::setNoNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 978 · function

```
void llvm::SDNodeFlags::setNoNaNs(bool b)
```

Выполняет присваивание NoNaNs из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 978–978

```
978 Записывает в NoNaNs значение b
```

<a id="sym-1921644"></a>

## llvm::SDNodeFlags::setNoInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 979 · function

```
void llvm::SDNodeFlags::setNoInfs(bool b)
```

Выполняет присваивание NoInfs из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 979–979

```
979 Записывает в NoInfs значение b
```

<a id="sym-1921645"></a>

## llvm::SDNodeFlags::setNoSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 980 · function

```
void llvm::SDNodeFlags::setNoSignedZeros(bool b)
```

Выполняет присваивание NoSignedZeros из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 980–980

```
980 Записывает в NoSignedZeros значение b
```

<a id="sym-1921646"></a>

## llvm::SDNodeFlags::setAllowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 981 · function

```
void llvm::SDNodeFlags::setAllowReciprocal(bool b)
```

Выполняет присваивание AllowReciprocal из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 981–981

```
981 Записывает в AllowReciprocal значение b
```

<a id="sym-1921647"></a>

## llvm::SDNodeFlags::hasNoUnsignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 984 · function

```
bool llvm::SDNodeFlags::hasNoUnsignedWrap() const
```

AST · строки 984–984

```
984 Возвращает NoUnsignedWrap
```

<a id="sym-1921648"></a>

## llvm::SDNodeFlags::hasNoSignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 985 · function

```
bool llvm::SDNodeFlags::hasNoSignedWrap() const
```

AST · строки 985–985

```
985 Возвращает NoSignedWrap
```

<a id="sym-1921649"></a>

## llvm::SDNodeFlags::hasExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 986 · function

```
bool llvm::SDNodeFlags::hasExact() const
```

AST · строки 986–986

```
986 Возвращает Exact
```

<a id="sym-1921650"></a>

## llvm::SDNodeFlags::hasUnsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 987 · function

```
bool llvm::SDNodeFlags::hasUnsafeAlgebra() const
```

AST · строки 987–987

```
987 Возвращает UnsafeAlgebra
```

<a id="sym-1921651"></a>

## llvm::SDNodeFlags::hasNoNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 988 · function

```
bool llvm::SDNodeFlags::hasNoNaNs() const
```

AST · строки 988–988

```
988 Возвращает NoNaNs
```

<a id="sym-1921652"></a>

## llvm::SDNodeFlags::hasNoInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 989 · function

```
bool llvm::SDNodeFlags::hasNoInfs() const
```

AST · строки 989–989

```
989 Возвращает NoInfs
```

<a id="sym-1921653"></a>

## llvm::SDNodeFlags::hasNoSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 990 · function

```
bool llvm::SDNodeFlags::hasNoSignedZeros() const
```

AST · строки 990–990

```
990 Возвращает NoSignedZeros
```

<a id="sym-1921654"></a>

## llvm::SDNodeFlags::hasAllowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 991 · function

```
bool llvm::SDNodeFlags::hasAllowReciprocal() const
```

AST · строки 991–991

```
991 Возвращает AllowReciprocal
```

<a id="sym-1921655"></a>

## llvm::SDNodeFlags::getRawFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 995 · function

```
unsigned llvm::SDNodeFlags::getRawFlags() const
```

AST · строки 995–999

```
996 Возвращает (NoUnsignedWrap << 0) | (NoSignedWrap << 1) | (Exact << 2) | (UnsafeAlgebra << 3) | (NoNaNs << 4) | (NoInfs << 5) | (NoSignedZeros << 6) | (AllowReciprocal << 7)
```

<a id="sym-1921656"></a>

## llvm::UnarySDNode::UnarySDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1007 · function

```
llvm::UnarySDNode::UnarySDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,SDValue X)
```

AST · строки 1007–1011

```
1009 Инициализирует — : SDNode(Opc, Order, dl, VTs)
1010 Вызывает InitOperands(&Op, X)
```

<a id="sym-1921657"></a>

## llvm::BinarySDNode::BinarySDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1019 · function

```
llvm::BinarySDNode::BinarySDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,SDValue X,SDValue Y)
```

AST · строки 1019–1023

```
1021 Инициализирует — : SDNode(Opc, Order, dl, VTs)
1022 Вызывает InitOperands(Ops, X, Y)
```

<a id="sym-1921658"></a>

## llvm::isBinOpWithFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1027 · function

```
bool llvm::isBinOpWithFlags(unsigned Opcode)
```

AST · строки 1027–1046

```
1028 Выбор ветви — switch (Opcode)
1029   Ветка ISD::SDIV
1030   Ветка ISD::UDIV
1031   Ветка ISD::SRA
1032   Ветка ISD::SRL
1033   Ветка ISD::MUL
1034   Ветка ISD::ADD
1035   Ветка ISD::SUB
1036   Ветка ISD::SHL
1037   Ветка ISD::FADD
1038   Ветка ISD::FDIV
1039   Ветка ISD::FMUL
1040   Ветка ISD::FREM
1041   Ветка ISD::FSUB
1042     Возвращает true
1043   Ветка default
1044     Возвращает false
```

<a id="sym-1921659"></a>

## llvm::BinaryWithFlagsSDNode::BinaryWithFlagsSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1053 · function

```
llvm::BinaryWithFlagsSDNode::BinaryWithFlagsSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,SDValue X,SDValue Y,const SDNodeFlags & NodeFlags)
```

AST · строки 1053–1055

```
1055 Инициализирует — : BinarySDNode(Opc, Order, dl, VTs, X, Y), Flags(NodeFlags)
1055 Пустое тело функции.
```

<a id="sym-1921660"></a>

## llvm::BinaryWithFlagsSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1056 · function

```
bool llvm::BinaryWithFlagsSDNode::classof(const SDNode * N)
```

AST · строки 1056–1058

```
1057 Возвращает isBinOpWithFlags(N->getOpcode())
```

<a id="sym-1921661"></a>

## llvm::TernarySDNode::TernarySDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1066 · function

```
llvm::TernarySDNode::TernarySDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,SDValue X,SDValue Y,SDValue Z)
```

AST · строки 1066–1070

```
1068 Инициализирует — : SDNode(Opc, Order, dl, VTs)
1069 Вызывает InitOperands(Ops, X, Y, Z)
```

<a id="sym-1921662"></a>

## llvm::HandleSDNode::HandleSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1081 · function

```
llvm::HandleSDNode::HandleSDNode(SDValue X)
```

AST · строки 1081–1084

```
1082 Инициализирует — : SDNode(ISD::HANDLENODE, 0, DebugLoc(), getSDVTList(MVT::Other))
1083 Вызывает InitOperands(&Op, X)
```

<a id="sym-1921663"></a>

## llvm::HandleSDNode::~HandleSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1085 · prototype

```
llvm::HandleSDNode::~HandleSDNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921664"></a>

## llvm::HandleSDNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1086 · function

```
const SDValue & llvm::HandleSDNode::getValue() const
```

Границы Ctags · строки 1086–1086

```
1086 Возвращает Op
```

<a id="sym-1921665"></a>

## llvm::AddrSpaceCastSDNode::AddrSpaceCastSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1095 · prototype

```
llvm::AddrSpaceCastSDNode::AddrSpaceCastSDNode(unsigned Order,DebugLoc dl,EVT VT,SDValue X,unsigned SrcAS,unsigned DestAS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921666"></a>

## llvm::AddrSpaceCastSDNode::getSrcAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1098 · function

```
unsigned llvm::AddrSpaceCastSDNode::getSrcAddressSpace() const
```

AST · строки 1098–1098

```
1098 Возвращает SrcAddrSpace
```

<a id="sym-1921667"></a>

## llvm::AddrSpaceCastSDNode::getDestAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1099 · function

```
unsigned llvm::AddrSpaceCastSDNode::getDestAddressSpace() const
```

AST · строки 1099–1099

```
1099 Возвращает DestAddrSpace
```

<a id="sym-1921668"></a>

## llvm::AddrSpaceCastSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1101 · function

```
bool llvm::AddrSpaceCastSDNode::classof(const SDNode * N)
```

AST · строки 1101–1103

```
1102 Возвращает N->getOpcode() == ISD::ADDRSPACECAST
```

<a id="sym-1921669"></a>

## llvm::MemSDNode::MemSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1117 · prototype

```
llvm::MemSDNode::MemSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,EVT MemoryVT,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921670"></a>

## llvm::MemSDNode::MemSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1120 · prototype

```
llvm::MemSDNode::MemSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,ArrayRef<SDValue> Ops,EVT MemoryVT,MachineMemOperand * MMO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921671"></a>

## llvm::MemSDNode::readMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1123 · function

```
bool llvm::MemSDNode::readMem() const
```

Возвращает результат MMO->isLoad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1123–1123

```
1123 Возвращает MMO->isLoad()
```

<a id="sym-1921672"></a>

## llvm::MemSDNode::writeMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1124 · function

```
bool llvm::MemSDNode::writeMem() const
```

Возвращает результат MMO->isStore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1124

```
1124 Возвращает MMO->isStore()
```

<a id="sym-1921673"></a>

## llvm::MemSDNode::getOriginalAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1127 · function

```
unsigned llvm::MemSDNode::getOriginalAlignment() const
```

Возвращает результат MMO->getBaseAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1129

```
1128 Возвращает MMO->getBaseAlignment()
```

<a id="sym-1921674"></a>

## llvm::MemSDNode::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1130 · function

```
unsigned llvm::MemSDNode::getAlignment() const
```

Возвращает результат MMO->getAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1132

```
1131 Возвращает MMO->getAlignment()
```

<a id="sym-1921675"></a>

## llvm::MemSDNode::getRawSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1137 · function

```
unsigned llvm::MemSDNode::getRawSubclassData() const
```

AST · строки 1137–1139

```
1138 Возвращает SubclassData
```

<a id="sym-1921676"></a>

## llvm::MemSDNode::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1143 · function

```
bool llvm::MemSDNode::isVolatile() const
```

AST · строки 1143–1143

```
1143 Возвращает (SubclassData >> 5) & 1
```

<a id="sym-1921677"></a>

## llvm::MemSDNode::isNonTemporal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1144 · function

```
bool llvm::MemSDNode::isNonTemporal() const
```

AST · строки 1144–1144

```
1144 Возвращает (SubclassData >> 6) & 1
```

<a id="sym-1921678"></a>

## llvm::MemSDNode::isInvariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1145 · function

```
bool llvm::MemSDNode::isInvariant() const
```

AST · строки 1145–1145

```
1145 Возвращает (SubclassData >> 7) & 1
```

<a id="sym-1921679"></a>

## llvm::MemSDNode::getOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1147 · function

```
AtomicOrdering llvm::MemSDNode::getOrdering() const
```

AST · строки 1147–1149

```
1148 Возвращает AtomicOrdering((SubclassData >> 8) & 15)
```

<a id="sym-1921680"></a>

## llvm::MemSDNode::getSynchScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1150 · function

```
SynchronizationScope llvm::MemSDNode::getSynchScope() const
```

AST · строки 1150–1152

```
1151 Возвращает SynchronizationScope((SubclassData >> 12) & 1)
```

<a id="sym-1921681"></a>

## llvm::MemSDNode::getSrcValueOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1155 · function

```
int64_t llvm::MemSDNode::getSrcValueOffset() const
```

Возвращает результат MMO->getOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1155

```
1155 Возвращает MMO->getOffset()
```

<a id="sym-1921682"></a>

## llvm::MemSDNode::getAAInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1158 · function

```
AAMDNodes llvm::MemSDNode::getAAInfo() const
```

Возвращает результат MMO->getAAInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1158–1158

```
1158 Возвращает MMO->getAAInfo()
```

<a id="sym-1921683"></a>

## llvm::MemSDNode::getRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1161 · function

```
const MDNode * llvm::MemSDNode::getRanges() const
```

Возвращает результат MMO->getRanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1161

```
1161 Возвращает MMO->getRanges()
```

<a id="sym-1921684"></a>

## llvm::MemSDNode::getMemoryVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1164 · function

```
EVT llvm::MemSDNode::getMemoryVT() const
```

AST · строки 1164–1164

```
1164 Возвращает MemoryVT
```

<a id="sym-1921685"></a>

## llvm::MemSDNode::getMemOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1168 · function

```
MachineMemOperand * llvm::MemSDNode::getMemOperand() const
```

AST · строки 1168–1168

```
1168 Возвращает MMO
```

<a id="sym-1921686"></a>

## llvm::MemSDNode::getPointerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1170 · function

```
const MachinePointerInfo & llvm::MemSDNode::getPointerInfo() const
```

Возвращает результат MMO->getPointerInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1170–1172

```
1171 Возвращает MMO->getPointerInfo()
```

<a id="sym-1921687"></a>

## llvm::MemSDNode::getAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1175 · function

```
unsigned llvm::MemSDNode::getAddressSpace() const
```

AST · строки 1175–1177

```
1176 Возвращает getPointerInfo().getAddrSpace()
```

<a id="sym-1921688"></a>

## llvm::MemSDNode::refineAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1183 · function

```
void llvm::MemSDNode::refineAlignment(const MachineMemOperand * NewMMO)
```

Передаёт управление MMO->refineAlignment с аргументами NewMMO. Сам вызов записан как отдельная инструкция.

AST · строки 1183–1185

```
1184 Вызывает MMO->refineAlignment(NewMMO)
```

<a id="sym-1921689"></a>

## llvm::MemSDNode::getChain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1187 · function

```
const SDValue & llvm::MemSDNode::getChain() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1187–1187

```
1187 Возвращает getOperand(0)
```

<a id="sym-1921690"></a>

## llvm::MemSDNode::getBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1188 · function

```
const SDValue & llvm::MemSDNode::getBasePtr() const
```

Границы Ctags · строки 1188–1190

```
1189 Возвращает getOperand(getOpcode() == ISD::STORE ? 2 : 1)
```

<a id="sym-1921691"></a>

## llvm::MemSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1193 · function

```
bool llvm::MemSDNode::classof(const SDNode * N)
```

AST · строки 1193–1220

```
1196 Возвращает N->getOpcode() == ISD::LOAD || N->getOpcode() == ISD::STORE || N->getOpcode() == ISD::PREFETCH || N->getOpcode() == ISD::ATOMIC_CMP_SWAP || N->getOpcode() == ISD::ATOMIC_CMP_SWAP_WITH_SUCCESS || N->getOpcode() == ISD::ATOMIC_SWAP || N->getOpcode() == ISD::ATOMIC_LOAD_ADD || N->getOpcode() == ISD::ATOMIC_LOAD_SUB || N->getOpcode() == ISD::ATOMIC_LOAD_AND || N->getOpcode() == ISD::ATOMIC_LOAD_OR || N->getOpcode() == ISD::ATOMIC_LOAD_XOR || N->getOpcode() == ISD::ATOMIC_LOAD_NAND || N->getOpcode() == ISD::ATOMIC_LOAD_MIN || N->getOpcode() == ISD::ATOMIC_LOAD_MAX || N->getOpcode() == ISD::ATOMIC_LOAD_UMIN || N->getOpcode() == ISD::ATOMIC_LOAD_UMAX || N->getOpcode() == ISD::ATOMIC_LOAD || N->getOpcode() == ISD::ATOMIC_STORE || N->getOpcode() == ISD::MLOAD || N->getOpcode() == ISD::MSTORE || N->getOpcode() == ISD::MGATHER || N->getOpcode() == ISD::MSCATTER || N->isMemIntrinsic() || N->isTargetMemoryOpcode()
```

<a id="sym-1921692"></a>

## llvm::AtomicSDNode::InitAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1231 · function

```
void llvm::AtomicSDNode::InitAtomic(AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope)
```

AST · строки 1231–1249

```
1235 Вызывает assert((SuccessOrdering & 15) == SuccessOrdering && "Ordering may not require more than 4 bits!")
1237 Вызывает assert((FailureOrdering & 15) == FailureOrdering && "Ordering may not require more than 4 bits!")
1239 Вызывает assert((SynchScope & 1) == SynchScope && "SynchScope may not require more than 1 bit!")
1241 Обновляет SubclassData операцией |= с SuccessOrdering << 8
1242 Обновляет SubclassData операцией |= с SynchScope << 12
1243 Записывает в this->FailureOrdering значение FailureOrdering
1244 Вызывает assert(getSuccessOrdering() == SuccessOrdering && "Ordering encoding error!")
1246 Вызывает assert(getFailureOrdering() == FailureOrdering && "Ordering encoding error!")
1248 Вызывает assert(getSynchScope() == SynchScope && "Synch-scope encoding error!")
```

<a id="sym-1921693"></a>

## llvm::AtomicSDNode::AtomicSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1260 · function

```
llvm::AtomicSDNode::AtomicSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTL,EVT MemVT,SDValue Chain,SDValue Ptr,SDValue Cmp,SDValue Swp,MachineMemOperand * MMO,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

AST · строки 1260–1267

```
1264 Инициализирует — : MemSDNode(Opc, Order, dl, VTL, MemVT, MMO)
1265 Вызывает InitAtomic(Ordering, Ordering, SynchScope)
1266 Вызывает InitOperands(Ops, Chain, Ptr, Cmp, Swp)
```

<a id="sym-1921694"></a>

## llvm::AtomicSDNode::AtomicSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1268 · function

```
llvm::AtomicSDNode::AtomicSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTL,EVT MemVT,SDValue Chain,SDValue Ptr,SDValue Val,MachineMemOperand * MMO,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

AST · строки 1268–1276

```
1273 Инициализирует — : MemSDNode(Opc, Order, dl, VTL, MemVT, MMO)
1274 Вызывает InitAtomic(Ordering, Ordering, SynchScope)
1275 Вызывает InitOperands(Ops, Chain, Ptr, Val)
```

<a id="sym-1921695"></a>

## llvm::AtomicSDNode::AtomicSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1277 · function

```
llvm::AtomicSDNode::AtomicSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTL,EVT MemVT,SDValue Chain,SDValue Ptr,MachineMemOperand * MMO,AtomicOrdering Ordering,SynchronizationScope SynchScope)
```

AST · строки 1277–1285

```
1282 Инициализирует — : MemSDNode(Opc, Order, dl, VTL, MemVT, MMO)
1283 Вызывает InitAtomic(Ordering, Ordering, SynchScope)
1284 Вызывает InitOperands(Ops, Chain, Ptr)
```

<a id="sym-1921696"></a>

## llvm::AtomicSDNode::AtomicSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1286 · function

```
llvm::AtomicSDNode::AtomicSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTL,EVT MemVT,const SDValue * AllOps,SDUse * DynOps,unsigned NumOps,MachineMemOperand * MMO,AtomicOrdering SuccessOrdering,AtomicOrdering FailureOrdering,SynchronizationScope SynchScope)
```

AST · строки 1286–1296

```
1291 Инициализирует — : MemSDNode(Opc, Order, dl, VTL, MemVT, MMO)
1292 Вызывает InitAtomic(SuccessOrdering, FailureOrdering, SynchScope)
1293 Вызывает assert((DynOps || NumOps <= array_lengthof(Ops)) && "Too many ops for internal storage!")
1295 Вызывает InitOperands(DynOps ? DynOps : Ops, AllOps, NumOps)
```

<a id="sym-1921697"></a>

## llvm::AtomicSDNode::getBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1298 · function

```
const SDValue & llvm::AtomicSDNode::getBasePtr() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1298–1298

```
1298 Возвращает getOperand(1)
```

<a id="sym-1921698"></a>

## llvm::AtomicSDNode::getVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1299 · function

```
const SDValue & llvm::AtomicSDNode::getVal() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1299–1299

```
1299 Возвращает getOperand(2)
```

<a id="sym-1921699"></a>

## llvm::AtomicSDNode::getSuccessOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1301 · function

```
AtomicOrdering llvm::AtomicSDNode::getSuccessOrdering() const
```

Возвращает результат getOrdering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1303

```
1302 Возвращает getOrdering()
```

<a id="sym-1921700"></a>

## llvm::AtomicSDNode::getFailureOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1307 · function

```
AtomicOrdering llvm::AtomicSDNode::getFailureOrdering() const
```

AST · строки 1307–1309

```
1308 Возвращает FailureOrdering
```

<a id="sym-1921701"></a>

## llvm::AtomicSDNode::isCompareAndSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1311 · function

```
bool llvm::AtomicSDNode::isCompareAndSwap() const
```

AST · строки 1311–1314

```
1312 Объявляет — unsigned Op = getOpcode();
1313 Возвращает Op == ISD::ATOMIC_CMP_SWAP || Op == ISD::ATOMIC_CMP_SWAP_WITH_SUCCESS
```

<a id="sym-1921702"></a>

## llvm::AtomicSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1317 · function

```
bool llvm::AtomicSDNode::classof(const SDNode * N)
```

AST · строки 1317–1333

```
1318 Возвращает N->getOpcode() == ISD::ATOMIC_CMP_SWAP || N->getOpcode() == ISD::ATOMIC_CMP_SWAP_WITH_SUCCESS || N->getOpcode() == ISD::ATOMIC_SWAP || N->getOpcode() == ISD::ATOMIC_LOAD_ADD || N->getOpcode() == ISD::ATOMIC_LOAD_SUB || N->getOpcode() == ISD::ATOMIC_LOAD_AND || N->getOpcode() == ISD::ATOMIC_LOAD_OR || N->getOpcode() == ISD::ATOMIC_LOAD_XOR || N->getOpcode() == ISD::ATOMIC_LOAD_NAND || N->getOpcode() == ISD::ATOMIC_LOAD_MIN || N->getOpcode() == ISD::ATOMIC_LOAD_MAX || N->getOpcode() == ISD::ATOMIC_LOAD_UMIN || N->getOpcode() == ISD::ATOMIC_LOAD_UMAX || N->getOpcode() == ISD::ATOMIC_LOAD || N->getOpcode() == ISD::ATOMIC_STORE
```

<a id="sym-1921703"></a>

## llvm::MemIntrinsicSDNode::MemIntrinsicSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1342 · function

```
llvm::MemIntrinsicSDNode::MemIntrinsicSDNode(unsigned Opc,unsigned Order,DebugLoc dl,SDVTList VTs,ArrayRef<SDValue> Ops,EVT MemoryVT,MachineMemOperand * MMO)
```

AST · строки 1342–1347

```
1345 Инициализирует — : MemSDNode(Opc, Order, dl, VTs, Ops, MemoryVT, MMO)
1346 Обновляет SubclassData операцией |= с 1u << 13
```

<a id="sym-1921704"></a>

## llvm::MemIntrinsicSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1350 · function

```
bool llvm::MemIntrinsicSDNode::classof(const SDNode * N)
```

AST · строки 1350–1356

```
1353 Возвращает N->isMemIntrinsic() || N->getOpcode() == ISD::PREFETCH || N->isTargetMemoryOpcode()
```

<a id="sym-1921705"></a>

## llvm::ShuffleVectorSDNode::ShuffleVectorSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1375 · function

```
llvm::ShuffleVectorSDNode::ShuffleVectorSDNode(EVT VT,unsigned Order,DebugLoc dl,SDValue N1,SDValue N2,const int * M)
```

AST · строки 1375–1379

```
1377 Инициализирует — : SDNode(ISD::VECTOR_SHUFFLE, Order, dl, getSDVTList(VT)), Mask(M)
1378 Вызывает InitOperands(Ops, N1, N2)
```

<a id="sym-1921706"></a>

## llvm::ShuffleVectorSDNode::getMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1382 · function

```
ArrayRef<int> llvm::ShuffleVectorSDNode::getMask() const
```

AST · строки 1382–1385

```
1383 Объявляет — EVT VT = getValueType(0);
1384 Возвращает makeArrayRef(Mask, VT.getVectorNumElements())
```

<a id="sym-1921707"></a>

## llvm::ShuffleVectorSDNode::getMaskElt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1386 · function

```
int llvm::ShuffleVectorSDNode::getMaskElt(unsigned Idx) const
```

AST · строки 1386–1389

```
1387 Вызывает assert(Idx < getValueType(0).getVectorNumElements() && "Idx out of range!")
1388 Возвращает Mask[Idx]
```

<a id="sym-1921708"></a>

## llvm::ShuffleVectorSDNode::isSplat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1391 · function

```
bool llvm::ShuffleVectorSDNode::isSplat() const
```

AST · строки 1391–1391

```
1391 Возвращает isSplatMask(Mask, getValueType(0))
```

<a id="sym-1921709"></a>

## llvm::ShuffleVectorSDNode::getSplatIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1392 · function

```
int llvm::ShuffleVectorSDNode::getSplatIndex() const
```

AST · строки 1392–1400

```
1393 Вызывает assert(isSplat() && "Cannot get splat index for non-splat!")
1394 Объявляет — EVT VT = getValueType(0);
1395 Цикл — for (unsigned i = 0, e = VT.getVectorNumElements(); i != e; ++i)
1396   Если (Mask[i] >= 0)
1397     Возвращает Mask[i]
1399 Вызывает llvm_unreachable("Splat with all undef indices?")
```

<a id="sym-1921710"></a>

## llvm::ShuffleVectorSDNode::isSplatMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1401 · prototype

```
bool llvm::ShuffleVectorSDNode::isSplatMask(const int * Mask,EVT VT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1391](symbols-1922.md#sym-1921708)

<a id="sym-1921711"></a>

## llvm::ShuffleVectorSDNode::commuteMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1405 · function

```
void llvm::ShuffleVectorSDNode::commuteMask(SmallVectorImpl<int> & Mask)
```

AST · строки 1405–1416

```
1406 Объявляет — unsigned NumElems = Mask.size();
1407 Цикл — for (unsigned i = 0; i != NumElems; ++i)
1408   Объявляет — int idx = Mask[i];
1409   Если (idx < 0)
1410     Переходит к следующей итерации — continue;
1411   Иначе
1411     Если (idx < (int)NumElems)
1412       Записывает в Mask[i] значение idx + NumElems
1413     Иначе
1414       Записывает в Mask[i] значение idx - NumElems
```

<a id="sym-1921712"></a>

## llvm::ShuffleVectorSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1418 · function

```
bool llvm::ShuffleVectorSDNode::classof(const SDNode * N)
```

AST · строки 1418–1420

```
1419 Возвращает N->getOpcode() == ISD::VECTOR_SHUFFLE
```

<a id="sym-1921713"></a>

## llvm::ConstantSDNode::ConstantSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1426 · function

```
llvm::ConstantSDNode::ConstantSDNode(bool isTarget,bool isOpaque,const ConstantInt * val,DebugLoc DL,EVT VT)
```

AST · строки 1426–1431

```
1428 Инициализирует — : SDNode(isTarget ? ISD::TargetConstant : ISD::Constant, 0, DL, getSDVTList(VT)), Value(val)
1430 Обновляет SubclassData операцией |= с (uint16_t)isOpaque
```

<a id="sym-1921714"></a>

## llvm::ConstantSDNode::getConstantIntValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1434 · function

```
const ConstantInt * llvm::ConstantSDNode::getConstantIntValue() const
```

AST · строки 1434–1434

```
1434 Возвращает Value
```

<a id="sym-1921715"></a>

## llvm::ConstantSDNode::getAPIntValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1435 · function

```
const APInt & llvm::ConstantSDNode::getAPIntValue() const
```

Возвращает результат Value->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1435–1435

```
1435 Возвращает Value->getValue()
```

<a id="sym-1921716"></a>

## llvm::ConstantSDNode::getZExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1436 · function

```
uint64_t llvm::ConstantSDNode::getZExtValue() const
```

Возвращает результат Value->getZExtValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1436–1436

```
1436 Возвращает Value->getZExtValue()
```

<a id="sym-1921717"></a>

## llvm::ConstantSDNode::getSExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1437 · function

```
int64_t llvm::ConstantSDNode::getSExtValue() const
```

Возвращает результат Value->getSExtValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1437–1437

```
1437 Возвращает Value->getSExtValue()
```

<a id="sym-1921718"></a>

## llvm::ConstantSDNode::isOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1439 · function

```
bool llvm::ConstantSDNode::isOne() const
```

Возвращает результат Value->isOne без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1439–1439

```
1439 Возвращает Value->isOne()
```

<a id="sym-1921719"></a>

## llvm::ConstantSDNode::isNullValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1440 · function

```
bool llvm::ConstantSDNode::isNullValue() const
```

Возвращает результат Value->isNullValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1440

```
1440 Возвращает Value->isNullValue()
```

<a id="sym-1921720"></a>

## llvm::ConstantSDNode::isAllOnesValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1441 · function

```
bool llvm::ConstantSDNode::isAllOnesValue() const
```

Возвращает результат Value->isAllOnesValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1441–1441

```
1441 Возвращает Value->isAllOnesValue()
```

<a id="sym-1921721"></a>

## llvm::ConstantSDNode::isOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1443 · function

```
bool llvm::ConstantSDNode::isOpaque() const
```

AST · строки 1443–1443

```
1443 Возвращает SubclassData & 1
```

<a id="sym-1921722"></a>

## llvm::ConstantSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1445 · function

```
bool llvm::ConstantSDNode::classof(const SDNode * N)
```

AST · строки 1445–1448

```
1446 Возвращает N->getOpcode() == ISD::Constant || N->getOpcode() == ISD::TargetConstant
```

<a id="sym-1921723"></a>

## llvm::ConstantFPSDNode::ConstantFPSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1454 · function

```
llvm::ConstantFPSDNode::ConstantFPSDNode(bool isTarget,const ConstantFP * val,DebugLoc DL,EVT VT)
```

AST · строки 1454–1457

```
1455 Инициализирует — : SDNode(isTarget ? ISD::TargetConstantFP : ISD::ConstantFP, 0, DL, getSDVTList(VT)), Value(val)
1456 Пустое тело функции.
```

<a id="sym-1921724"></a>

## llvm::ConstantFPSDNode::getValueAPF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1460 · function

```
const APFloat & llvm::ConstantFPSDNode::getValueAPF() const
```

Возвращает результат Value->getValueAPF без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1460–1460

```
1460 Возвращает Value->getValueAPF()
```

<a id="sym-1921725"></a>

## llvm::ConstantFPSDNode::getConstantFPValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1461 · function

```
const ConstantFP * llvm::ConstantFPSDNode::getConstantFPValue() const
```

AST · строки 1461–1461

```
1461 Возвращает Value
```

<a id="sym-1921726"></a>

## llvm::ConstantFPSDNode::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1464 · function

```
bool llvm::ConstantFPSDNode::isZero() const
```

Возвращает результат Value->isZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1464–1464

```
1464 Возвращает Value->isZero()
```

<a id="sym-1921727"></a>

## llvm::ConstantFPSDNode::isNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1467 · function

```
bool llvm::ConstantFPSDNode::isNaN() const
```

Возвращает результат Value->isNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1467–1467

```
1467 Возвращает Value->isNaN()
```

<a id="sym-1921728"></a>

## llvm::ConstantFPSDNode::isInfinity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1470 · function

```
bool llvm::ConstantFPSDNode::isInfinity() const
```

Возвращает результат Value->isInfinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1470–1470

```
1470 Возвращает Value->isInfinity()
```

<a id="sym-1921729"></a>

## llvm::ConstantFPSDNode::isNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1473 · function

```
bool llvm::ConstantFPSDNode::isNegative() const
```

Возвращает результат Value->isNegative без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1473

```
1473 Возвращает Value->isNegative()
```

<a id="sym-1921730"></a>

## llvm::ConstantFPSDNode::isExactlyValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1483 · function

```
bool llvm::ConstantFPSDNode::isExactlyValue(double V) const
```

AST · строки 1483–1489

```
1484 Объявляет — bool ignored;
1485 Объявляет — APFloat Tmp(V);
1486 Вызывает Tmp.convert(Value->getValueAPF().getSemantics(), APFloat::rmNearestTiesToEven, &ignored)
1488 Возвращает isExactlyValue(Tmp)
```

<a id="sym-1921731"></a>

## llvm::ConstantFPSDNode::isExactlyValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1490 · prototype

```
bool llvm::ConstantFPSDNode::isExactlyValue(const APFloat & V) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921732"></a>

## llvm::ConstantFPSDNode::isValueValidForType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1492 · prototype

```
bool llvm::ConstantFPSDNode::isValueValidForType(EVT VT,const APFloat & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921733"></a>

## llvm::ConstantFPSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1494 · function

```
bool llvm::ConstantFPSDNode::classof(const SDNode * N)
```

AST · строки 1494–1497

```
1495 Возвращает N->getOpcode() == ISD::ConstantFP || N->getOpcode() == ISD::TargetConstantFP
```

<a id="sym-1921734"></a>

## llvm::GlobalAddressSDNode::GlobalAddressSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1505 · prototype

```
llvm::GlobalAddressSDNode::GlobalAddressSDNode(unsigned Opc,unsigned Order,DebugLoc DL,const GlobalValue * GA,EVT VT,int64_t o,unsigned char TargetFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921735"></a>

## llvm::GlobalAddressSDNode::getGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1510 · function

```
const GlobalValue * llvm::GlobalAddressSDNode::getGlobal() const
```

AST · строки 1510–1510

```
1510 Возвращает TheGlobal
```

<a id="sym-1921736"></a>

## llvm::GlobalAddressSDNode::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1511 · function

```
int64_t llvm::GlobalAddressSDNode::getOffset() const
```

AST · строки 1511–1511

```
1511 Возвращает Offset
```

<a id="sym-1921737"></a>

## llvm::GlobalAddressSDNode::getTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1512 · function

```
unsigned char llvm::GlobalAddressSDNode::getTargetFlags() const
```

AST · строки 1512–1512

```
1512 Возвращает TargetFlags
```

<a id="sym-1921738"></a>

## llvm::GlobalAddressSDNode::getAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1514 · prototype

```
unsigned llvm::GlobalAddressSDNode::getAddressSpace() const
```

Комментарий исходника

```
Return the address space this GlobalAddress belongs to.
```

<a id="sym-1921739"></a>

## llvm::GlobalAddressSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1516 · function

```
bool llvm::GlobalAddressSDNode::classof(const SDNode * N)
```

AST · строки 1516–1521

```
1517 Возвращает N->getOpcode() == ISD::GlobalAddress || N->getOpcode() == ISD::TargetGlobalAddress || N->getOpcode() == ISD::GlobalTLSAddress || N->getOpcode() == ISD::TargetGlobalTLSAddress
```

<a id="sym-1921740"></a>

## llvm::FrameIndexSDNode::FrameIndexSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1527 · function

```
llvm::FrameIndexSDNode::FrameIndexSDNode(int fi,EVT VT,bool isTarg)
```

AST · строки 1527–1530

```
1528 Инициализирует — : SDNode(isTarg ? ISD::TargetFrameIndex : ISD::FrameIndex, 0, DebugLoc(), getSDVTList(VT)), FI(fi)
1529 Пустое тело функции.
```

<a id="sym-1921741"></a>

## llvm::FrameIndexSDNode::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1533 · function

```
int llvm::FrameIndexSDNode::getIndex() const
```

AST · строки 1533–1533

```
1533 Возвращает FI
```

<a id="sym-1921742"></a>

## llvm::FrameIndexSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1535 · function

```
bool llvm::FrameIndexSDNode::classof(const SDNode * N)
```

AST · строки 1535–1538

```
1536 Возвращает N->getOpcode() == ISD::FrameIndex || N->getOpcode() == ISD::TargetFrameIndex
```

<a id="sym-1921743"></a>

## llvm::JumpTableSDNode::JumpTableSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1545 · function

```
llvm::JumpTableSDNode::JumpTableSDNode(int jti,EVT VT,bool isTarg,unsigned char TF)
```

AST · строки 1545–1548

```
1546 Инициализирует — : SDNode(isTarg ? ISD::TargetJumpTable : ISD::JumpTable, 0, DebugLoc(), getSDVTList(VT)), JTI(jti), TargetFlags(TF)
1547 Пустое тело функции.
```

<a id="sym-1921744"></a>

## llvm::JumpTableSDNode::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1551 · function

```
int llvm::JumpTableSDNode::getIndex() const
```

AST · строки 1551–1551

```
1551 Возвращает JTI
```

<a id="sym-1921745"></a>

## llvm::JumpTableSDNode::getTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1552 · function

```
unsigned char llvm::JumpTableSDNode::getTargetFlags() const
```

AST · строки 1552–1552

```
1552 Возвращает TargetFlags
```

<a id="sym-1921746"></a>

## llvm::JumpTableSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1554 · function

```
bool llvm::JumpTableSDNode::classof(const SDNode * N)
```

AST · строки 1554–1557

```
1555 Возвращает N->getOpcode() == ISD::JumpTable || N->getOpcode() == ISD::TargetJumpTable
```

<a id="sym-1921747"></a>

## llvm::ConstantPoolSDNode::ConstantPoolSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1569 · function

```
llvm::ConstantPoolSDNode::ConstantPoolSDNode(bool isTarget,const Constant * c,EVT VT,int o,unsigned Align,unsigned char TF)
```

AST · строки 1569–1576

```
1571 Инициализирует — : SDNode(isTarget ? ISD::TargetConstantPool : ISD::ConstantPool, 0, DebugLoc(), getSDVTList(VT)), Offset(o), Alignment(Align), TargetFlags(TF)
1574 Вызывает assert(Offset >= 0 && "Offset is too large")
1575 Записывает в Val.ConstVal значение c
```

<a id="sym-1921748"></a>

## llvm::ConstantPoolSDNode::ConstantPoolSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1577 · function

```
llvm::ConstantPoolSDNode::ConstantPoolSDNode(bool isTarget,MachineConstantPoolValue * v,EVT VT,int o,unsigned Align,unsigned char TF)
```

AST · строки 1577–1585

```
1579 Инициализирует — : SDNode(isTarget ? ISD::TargetConstantPool : ISD::ConstantPool, 0, DebugLoc(), getSDVTList(VT)), Offset(o), Alignment(Align), TargetFlags(TF)
1582 Вызывает assert(Offset >= 0 && "Offset is too large")
1583 Записывает в Val.MachineCPVal значение v
1584 Обновляет Offset операцией |= с 1 << (sizeof(unsigned)*CHAR_BIT-1)
```

<a id="sym-1921749"></a>

## llvm::ConstantPoolSDNode::isMachineConstantPoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1588 · function

```
bool llvm::ConstantPoolSDNode::isMachineConstantPoolEntry() const
```

Результат определяет оператор < для левого операнда Offset и правого операнда 0.

AST · строки 1588–1590

```
1589 Возвращает Offset < 0
```

<a id="sym-1921750"></a>

## llvm::ConstantPoolSDNode::getConstVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1592 · function

```
const Constant * llvm::ConstantPoolSDNode::getConstVal() const
```

AST · строки 1592–1595

```
1593 Вызывает assert(!isMachineConstantPoolEntry() && "Wrong constantpool type")
1594 Возвращает Val.ConstVal
```

<a id="sym-1921751"></a>

## llvm::ConstantPoolSDNode::getMachineCPVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1597 · function

```
MachineConstantPoolValue * llvm::ConstantPoolSDNode::getMachineCPVal() const
```

AST · строки 1597–1600

```
1598 Вызывает assert(isMachineConstantPoolEntry() && "Wrong constantpool type")
1599 Возвращает Val.MachineCPVal
```

<a id="sym-1921752"></a>

## llvm::ConstantPoolSDNode::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1602 · function

```
int llvm::ConstantPoolSDNode::getOffset() const
```

AST · строки 1602–1604

```
1603 Возвращает Offset & ~(1 << (sizeof(unsigned)*CHAR_BIT-1))
```

<a id="sym-1921753"></a>

## llvm::ConstantPoolSDNode::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1608 · function

```
unsigned llvm::ConstantPoolSDNode::getAlignment() const
```

AST · строки 1608–1608

```
1608 Возвращает Alignment
```

<a id="sym-1921754"></a>

## llvm::ConstantPoolSDNode::getTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1609 · function

```
unsigned char llvm::ConstantPoolSDNode::getTargetFlags() const
```

AST · строки 1609–1609

```
1609 Возвращает TargetFlags
```

<a id="sym-1921755"></a>

## llvm::ConstantPoolSDNode::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1611 · prototype

```
Type * llvm::ConstantPoolSDNode::getType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921756"></a>

## llvm::ConstantPoolSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1613 · function

```
bool llvm::ConstantPoolSDNode::classof(const SDNode * N)
```

AST · строки 1613–1616

```
1614 Возвращает N->getOpcode() == ISD::ConstantPool || N->getOpcode() == ISD::TargetConstantPool
```

<a id="sym-1921757"></a>

## llvm::TargetIndexSDNode::TargetIndexSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1627 · function

```
llvm::TargetIndexSDNode::TargetIndexSDNode(int Idx,EVT VT,int64_t Ofs,unsigned char TF)
```

AST · строки 1627–1629

```
1628 Инициализирует — : SDNode(ISD::TargetIndex, 0, DebugLoc(), getSDVTList(VT)), TargetFlags(TF), Index(Idx), Offset(Ofs)
1629 Пустое тело функции.
```

<a id="sym-1921758"></a>

## llvm::TargetIndexSDNode::getTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1632 · function

```
unsigned char llvm::TargetIndexSDNode::getTargetFlags() const
```

AST · строки 1632–1632

```
1632 Возвращает TargetFlags
```

<a id="sym-1921759"></a>

## llvm::TargetIndexSDNode::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1633 · function

```
int llvm::TargetIndexSDNode::getIndex() const
```

AST · строки 1633–1633

```
1633 Возвращает Index
```

<a id="sym-1921760"></a>

## llvm::TargetIndexSDNode::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1634 · function

```
int64_t llvm::TargetIndexSDNode::getOffset() const
```

AST · строки 1634–1634

```
1634 Возвращает Offset
```

<a id="sym-1921761"></a>

## llvm::TargetIndexSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1636 · function

```
bool llvm::TargetIndexSDNode::classof(const SDNode * N)
```

AST · строки 1636–1638

```
1637 Возвращает N->getOpcode() == ISD::TargetIndex
```

<a id="sym-1921762"></a>

## llvm::BasicBlockSDNode::BasicBlockSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1647 · function

```
llvm::BasicBlockSDNode::BasicBlockSDNode(MachineBasicBlock * mbb)
```

AST · строки 1647–1649

```
1648 Инициализирует — : SDNode(ISD::BasicBlock, 0, DebugLoc(), getSDVTList(MVT::Other)), MBB(mbb)
1649 Пустое тело функции.
```

<a id="sym-1921763"></a>

## llvm::BasicBlockSDNode::getBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1652 · function

```
MachineBasicBlock * llvm::BasicBlockSDNode::getBasicBlock() const
```

AST · строки 1652–1652

```
1652 Возвращает MBB
```

<a id="sym-1921764"></a>

## llvm::BasicBlockSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1654 · function

```
bool llvm::BasicBlockSDNode::classof(const SDNode * N)
```

AST · строки 1654–1656

```
1655 Возвращает N->getOpcode() == ISD::BasicBlock
```

<a id="sym-1921765"></a>

## llvm::BuildVectorSDNode::BuildVectorSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1662 · prototype

```
llvm::BuildVectorSDNode::BuildVectorSDNode()
```

Явное объявление · строки 1662–1662

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1921766"></a>

## llvm::BuildVectorSDNode::isConstantSplat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1673 · prototype

```
bool llvm::BuildVectorSDNode::isConstantSplat(APInt & SplatValue,APInt & SplatUndef,unsigned & SplatBitSize,bool & HasAnyUndefs,unsigned MinSplatBits=0,bool isBigEndian=false) const
```

Комментарий исходника

```
Check if this is a constant splat, and if so, find the
smallest element size that splats the vector.  If MinSplatBits is
nonzero, the element size must be at least that large.  Note that the
splat element may be the entire vector (i.e., a one element vector).
Returns the splat element value in SplatValue.  Any undefined bits in
that value are zero, and the corresponding bits in the SplatUndef mask
are set.  The SplatBitSize value is set to the splat element size in
bits.  HasAnyUndefs is set to true if any bits in the vector are
undefined.  isBigEndian describes the endianness of the target.
```

<a id="sym-1921767"></a>

## llvm::BuildVectorSDNode::getSplatValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1682 · prototype

```
SDValue llvm::BuildVectorSDNode::getSplatValue(BitVector * UndefElements=nullptr) const
```

Комментарий исходника

```
\brief Returns the splatted value or a null value if this is not a splat.

If passed a non-null UndefElements bitvector, it will resize it to match
the vector width and set the bits where elements are undef.
```

<a id="sym-1921768"></a>

## llvm::BuildVectorSDNode::getConstantSplatNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1690 · prototype

```
ConstantSDNode * llvm::BuildVectorSDNode::getConstantSplatNode(BitVector * UndefElements=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921769"></a>

## llvm::BuildVectorSDNode::getConstantFPSplatNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1698 · prototype

```
ConstantFPSDNode * llvm::BuildVectorSDNode::getConstantFPSplatNode(BitVector * UndefElements=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921770"></a>

## llvm::BuildVectorSDNode::isConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1700 · prototype

```
bool llvm::BuildVectorSDNode::isConstant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921771"></a>

## llvm::BuildVectorSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1702 · function

```
bool llvm::BuildVectorSDNode::classof(const SDNode * N)
```

AST · строки 1702–1704

```
1703 Возвращает N->getOpcode() == ISD::BUILD_VECTOR
```

<a id="sym-1921772"></a>

## llvm::SrcValueSDNode::SrcValueSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1715 · function

```
llvm::SrcValueSDNode::SrcValueSDNode(const Value * v)
```

AST · строки 1715–1716

```
1716 Инициализирует — : SDNode(ISD::SRCVALUE, 0, DebugLoc(), getSDVTList(MVT::Other)), V(v)
1716 Пустое тело функции.
```

<a id="sym-1921773"></a>

## llvm::SrcValueSDNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1720 · function

```
const Value * llvm::SrcValueSDNode::getValue() const
```

AST · строки 1720–1720

```
1720 Возвращает V
```

<a id="sym-1921774"></a>

## llvm::SrcValueSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1722 · function

```
bool llvm::SrcValueSDNode::classof(const SDNode * N)
```

AST · строки 1722–1724

```
1723 Возвращает N->getOpcode() == ISD::SRCVALUE
```

<a id="sym-1921775"></a>

## llvm::MDNodeSDNode::MDNodeSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1730 · function

```
llvm::MDNodeSDNode::MDNodeSDNode(const MDNode * md)
```

AST · строки 1730–1732

```
1731 Инициализирует — : SDNode(ISD::MDNODE_SDNODE, 0, DebugLoc(), getSDVTList(MVT::Other)), MD(md)
1732 Пустое тело функции.
```

<a id="sym-1921776"></a>

## llvm::MDNodeSDNode::getMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1735 · function

```
const MDNode * llvm::MDNodeSDNode::getMD() const
```

AST · строки 1735–1735

```
1735 Возвращает MD
```

<a id="sym-1921777"></a>

## llvm::MDNodeSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1737 · function

```
bool llvm::MDNodeSDNode::classof(const SDNode * N)
```

AST · строки 1737–1739

```
1738 Возвращает N->getOpcode() == ISD::MDNODE_SDNODE
```

<a id="sym-1921778"></a>

## llvm::RegisterSDNode::RegisterSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1745 · function

```
llvm::RegisterSDNode::RegisterSDNode(unsigned reg,EVT VT)
```

AST · строки 1745–1747

```
1746 Инициализирует — : SDNode(ISD::Register, 0, DebugLoc(), getSDVTList(VT)), Reg(reg)
1746 Пустое тело функции.
```

<a id="sym-1921779"></a>

## llvm::RegisterSDNode::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1750 · function

```
unsigned llvm::RegisterSDNode::getReg() const
```

AST · строки 1750–1750

```
1750 Возвращает Reg
```

<a id="sym-1921780"></a>

## llvm::RegisterSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1752 · function

```
bool llvm::RegisterSDNode::classof(const SDNode * N)
```

AST · строки 1752–1754

```
1753 Возвращает N->getOpcode() == ISD::Register
```

<a id="sym-1921781"></a>

## llvm::RegisterMaskSDNode::RegisterMaskSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1761 · function

```
llvm::RegisterMaskSDNode::RegisterMaskSDNode(const uint32_t * mask)
```

AST · строки 1761–1763

```
1762 Инициализирует — : SDNode(ISD::RegisterMask, 0, DebugLoc(), getSDVTList(MVT::Untyped)), RegMask(mask)
1763 Пустое тело функции.
```

<a id="sym-1921782"></a>

## llvm::RegisterMaskSDNode::getRegMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1766 · function

```
const uint32_t * llvm::RegisterMaskSDNode::getRegMask() const
```

AST · строки 1766–1766

```
1766 Возвращает RegMask
```

<a id="sym-1921783"></a>

## llvm::RegisterMaskSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1768 · function

```
bool llvm::RegisterMaskSDNode::classof(const SDNode * N)
```

AST · строки 1768–1770

```
1769 Возвращает N->getOpcode() == ISD::RegisterMask
```

<a id="sym-1921784"></a>

## llvm::BlockAddressSDNode::BlockAddressSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1778 · function

```
llvm::BlockAddressSDNode::BlockAddressSDNode(unsigned NodeTy,EVT VT,const BlockAddress * ba,int64_t o,unsigned char Flags)
```

AST · строки 1778–1782

```
1780 Инициализирует — : SDNode(NodeTy, 0, DebugLoc(), getSDVTList(VT)), BA(ba), Offset(o), TargetFlags(Flags)
1781 Пустое тело функции.
```

<a id="sym-1921785"></a>

## llvm::BlockAddressSDNode::getBlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1784 · function

```
const BlockAddress * llvm::BlockAddressSDNode::getBlockAddress() const
```

AST · строки 1784–1784

```
1784 Возвращает BA
```

<a id="sym-1921786"></a>

## llvm::BlockAddressSDNode::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1785 · function

```
int64_t llvm::BlockAddressSDNode::getOffset() const
```

AST · строки 1785–1785

```
1785 Возвращает Offset
```

<a id="sym-1921787"></a>

## llvm::BlockAddressSDNode::getTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1786 · function

```
unsigned char llvm::BlockAddressSDNode::getTargetFlags() const
```

AST · строки 1786–1786

```
1786 Возвращает TargetFlags
```

<a id="sym-1921788"></a>

## llvm::BlockAddressSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1788 · function

```
bool llvm::BlockAddressSDNode::classof(const SDNode * N)
```

AST · строки 1788–1791

```
1789 Возвращает N->getOpcode() == ISD::BlockAddress || N->getOpcode() == ISD::TargetBlockAddress
```

<a id="sym-1921789"></a>

## llvm::EHLabelSDNode::EHLabelSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1798 · function

```
llvm::EHLabelSDNode::EHLabelSDNode(unsigned Order,DebugLoc dl,SDValue ch,MCSymbol * L)
```

AST · строки 1798–1801

```
1799 Инициализирует — : SDNode(ISD::EH_LABEL, Order, dl, getSDVTList(MVT::Other)), Label(L)
1800 Вызывает InitOperands(&Chain, ch)
```

<a id="sym-1921790"></a>

## llvm::EHLabelSDNode::getLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1803 · function

```
MCSymbol * llvm::EHLabelSDNode::getLabel() const
```

AST · строки 1803–1803

```
1803 Возвращает Label
```

<a id="sym-1921791"></a>

## llvm::EHLabelSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1805 · function

```
bool llvm::EHLabelSDNode::classof(const SDNode * N)
```

AST · строки 1805–1807

```
1806 Возвращает N->getOpcode() == ISD::EH_LABEL
```

<a id="sym-1921792"></a>

## llvm::ExternalSymbolSDNode::ExternalSymbolSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1815 · function

```
llvm::ExternalSymbolSDNode::ExternalSymbolSDNode(bool isTarget,const char * Sym,unsigned char TF,EVT VT)
```

AST · строки 1815–1818

```
1816 Инициализирует — : SDNode(isTarget ? ISD::TargetExternalSymbol : ISD::ExternalSymbol, 0, DebugLoc(), getSDVTList(VT)), Symbol(Sym), TargetFlags(TF)
1817 Пустое тело функции.
```

<a id="sym-1921793"></a>

## llvm::ExternalSymbolSDNode::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1821 · function

```
const char * llvm::ExternalSymbolSDNode::getSymbol() const
```

AST · строки 1821–1821

```
1821 Возвращает Symbol
```

<a id="sym-1921794"></a>

## llvm::ExternalSymbolSDNode::getTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1822 · function

```
unsigned char llvm::ExternalSymbolSDNode::getTargetFlags() const
```

AST · строки 1822–1822

```
1822 Возвращает TargetFlags
```

<a id="sym-1921795"></a>

## llvm::ExternalSymbolSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1824 · function

```
bool llvm::ExternalSymbolSDNode::classof(const SDNode * N)
```

AST · строки 1824–1827

```
1825 Возвращает N->getOpcode() == ISD::ExternalSymbol || N->getOpcode() == ISD::TargetExternalSymbol
```

<a id="sym-1921796"></a>

## llvm::MCSymbolSDNode::MCSymbolSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1834 · function

```
llvm::MCSymbolSDNode::MCSymbolSDNode(MCSymbol * Symbol,EVT VT)
```

AST · строки 1834–1835

```
1835 Инициализирует — : SDNode(ISD::MCSymbol, 0, DebugLoc(), getSDVTList(VT)), Symbol(Symbol)
1835 Пустое тело функции.
```

<a id="sym-1921797"></a>

## llvm::MCSymbolSDNode::getMCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1838 · function

```
MCSymbol * llvm::MCSymbolSDNode::getMCSymbol() const
```

AST · строки 1838–1838

```
1838 Возвращает Symbol
```

<a id="sym-1921798"></a>

## llvm::MCSymbolSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1840 · function

```
bool llvm::MCSymbolSDNode::classof(const SDNode * N)
```

AST · строки 1840–1842

```
1841 Возвращает N->getOpcode() == ISD::MCSymbol
```

<a id="sym-1921799"></a>

## llvm::CondCodeSDNode::CondCodeSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1848 · function

```
llvm::CondCodeSDNode::CondCodeSDNode(ISD::CondCode Cond)
```

AST · строки 1848–1851

```
1849 Инициализирует — : SDNode(ISD::CONDCODE, 0, DebugLoc(), getSDVTList(MVT::Other)), Condition(Cond)
1850 Пустое тело функции.
```

<a id="sym-1921800"></a>

## llvm::CondCodeSDNode::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1854 · function

```
ISD::CondCode llvm::CondCodeSDNode::get() const
```

AST · строки 1854–1854

```
1854 Возвращает Condition
```

<a id="sym-1921801"></a>

## llvm::CondCodeSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1856 · function

```
bool llvm::CondCodeSDNode::classof(const SDNode * N)
```

AST · строки 1856–1858

```
1857 Возвращает N->getOpcode() == ISD::CONDCODE
```

<a id="sym-1921802"></a>

## llvm::CvtRndSatSDNode::CvtRndSatSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1866 · function

```
llvm::CvtRndSatSDNode::CvtRndSatSDNode(EVT VT,unsigned Order,DebugLoc dl,ArrayRef<SDValue> Ops,ISD::CvtCode Code)
```

AST · строки 1866–1871

```
1868 Инициализирует — : SDNode(ISD::CONVERT_RNDSAT, Order, dl, getSDVTList(VT), Ops), CvtCode(Code)
1870 Вызывает assert(Ops.size() == 5 && "wrong number of operations")
```

<a id="sym-1921803"></a>

## llvm::CvtRndSatSDNode::getCvtCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1873 · function

```
ISD::CvtCode llvm::CvtRndSatSDNode::getCvtCode() const
```

AST · строки 1873–1873

```
1873 Возвращает CvtCode
```

<a id="sym-1921804"></a>

## llvm::CvtRndSatSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1875 · function

```
bool llvm::CvtRndSatSDNode::classof(const SDNode * N)
```

AST · строки 1875–1877

```
1876 Возвращает N->getOpcode() == ISD::CONVERT_RNDSAT
```

<a id="sym-1921805"></a>

## llvm::VTSDNode::VTSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1885 · function

```
llvm::VTSDNode::VTSDNode(EVT VT)
```

AST · строки 1885–1888

```
1886 Инициализирует — : SDNode(ISD::VALUETYPE, 0, DebugLoc(), getSDVTList(MVT::Other)), ValueType(VT)
1887 Пустое тело функции.
```

<a id="sym-1921806"></a>

## llvm::VTSDNode::getVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1891 · function

```
EVT llvm::VTSDNode::getVT() const
```

AST · строки 1891–1891

```
1891 Возвращает ValueType
```

<a id="sym-1921807"></a>

## llvm::VTSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1893 · function

```
bool llvm::VTSDNode::classof(const SDNode * N)
```

AST · строки 1893–1895

```
1894 Возвращает N->getOpcode() == ISD::VALUETYPE
```

<a id="sym-1921808"></a>

## llvm::LSBaseSDNode::LSBaseSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1908 · function

```
llvm::LSBaseSDNode::LSBaseSDNode(ISD::NodeType NodeTy,unsigned Order,DebugLoc dl,SDValue * Operands,unsigned numOperands,SDVTList VTs,ISD::MemIndexedMode AM,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 1908–1918

```
1912 Инициализирует — : MemSDNode(NodeTy, Order, dl, VTs, MemVT, MMO)
1913 Обновляет SubclassData операцией |= с AM << 2
1914 Вызывает assert(getAddressingMode() == AM && "MemIndexedMode encoding error!")
1915 Вызывает InitOperands(Ops, Operands, numOperands)
1916 Вызывает assert((getOffset().getOpcode() == ISD::UNDEF || isIndexed()) && "Only indexed loads and stores have a non-undef offset operand")
```

<a id="sym-1921809"></a>

## llvm::LSBaseSDNode::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1920 · function

```
const SDValue & llvm::LSBaseSDNode::getOffset() const
```

Границы Ctags · строки 1920–1922

```
1921 Возвращает getOperand(getOpcode() == ISD::LOAD ? 2 : 3)
```

<a id="sym-1921810"></a>

## llvm::LSBaseSDNode::getAddressingMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1926 · function

```
ISD::MemIndexedMode llvm::LSBaseSDNode::getAddressingMode() const
```

AST · строки 1926–1928

```
1927 Возвращает ISD::MemIndexedMode((SubclassData >> 2) & 7)
```

<a id="sym-1921811"></a>

## llvm::LSBaseSDNode::isIndexed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1931 · function

```
bool llvm::LSBaseSDNode::isIndexed() const
```

AST · строки 1931–1931

```
1931 Возвращает getAddressingMode() != ISD::UNINDEXED
```

<a id="sym-1921812"></a>

## llvm::LSBaseSDNode::isUnindexed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1934 · function

```
bool llvm::LSBaseSDNode::isUnindexed() const
```

AST · строки 1934–1934

```
1934 Возвращает getAddressingMode() == ISD::UNINDEXED
```

<a id="sym-1921813"></a>

## llvm::LSBaseSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1936 · function

```
bool llvm::LSBaseSDNode::classof(const SDNode * N)
```

AST · строки 1936–1939

```
1937 Возвращает N->getOpcode() == ISD::LOAD || N->getOpcode() == ISD::STORE
```

<a id="sym-1921814"></a>

## llvm::LoadSDNode::LoadSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1945 · function

```
llvm::LoadSDNode::LoadSDNode(SDValue * ChainPtrOff,unsigned Order,DebugLoc dl,SDVTList VTs,ISD::MemIndexedMode AM,ISD::LoadExtType ETy,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 1945–1953

```
1948 Инициализирует — : LSBaseSDNode(ISD::LOAD, Order, dl, ChainPtrOff, 3, VTs, AM, MemVT, MMO)
1949 Обновляет SubclassData операцией |= с (unsigned short)ETy
1950 Вызывает assert(getExtensionType() == ETy && "LoadExtType encoding error!")
1951 Вызывает assert(readMem() && "Load MachineMemOperand is not a load!")
1952 Вызывает assert(!writeMem() && "Load MachineMemOperand is a store!")
```

<a id="sym-1921815"></a>

## llvm::LoadSDNode::getExtensionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1958 · function

```
ISD::LoadExtType llvm::LoadSDNode::getExtensionType() const
```

Возвращает результат ISD::LoadExtType с аргументами SubclassData & 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1958–1960

```
1959 Возвращает ISD::LoadExtType(SubclassData & 3)
```

<a id="sym-1921816"></a>

## llvm::LoadSDNode::getBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1962 · function

```
const SDValue & llvm::LoadSDNode::getBasePtr() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1962–1962

```
1962 Возвращает getOperand(1)
```

<a id="sym-1921817"></a>

## llvm::LoadSDNode::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1963 · function

```
const SDValue & llvm::LoadSDNode::getOffset() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1963–1963

```
1963 Возвращает getOperand(2)
```

<a id="sym-1921818"></a>

## llvm::LoadSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1965 · function

```
bool llvm::LoadSDNode::classof(const SDNode * N)
```

AST · строки 1965–1967

```
1966 Возвращает N->getOpcode() == ISD::LOAD
```

<a id="sym-1921819"></a>

## llvm::StoreSDNode::StoreSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1973 · function

```
llvm::StoreSDNode::StoreSDNode(SDValue * ChainValuePtrOff,unsigned Order,DebugLoc dl,SDVTList VTs,ISD::MemIndexedMode AM,bool isTrunc,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 1973–1982

```
1976 Инициализирует — : LSBaseSDNode(ISD::STORE, Order, dl, ChainValuePtrOff, 4, VTs, AM, MemVT, MMO)
1978 Обновляет SubclassData операцией |= с (unsigned short)isTrunc
1979 Вызывает assert(isTruncatingStore() == isTrunc && "isTrunc encoding error!")
1980 Вызывает assert(!readMem() && "Store MachineMemOperand is a load!")
1981 Вызывает assert(writeMem() && "Store MachineMemOperand is not a store!")
```

<a id="sym-1921820"></a>

## llvm::StoreSDNode::isTruncatingStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1988 · function

```
bool llvm::StoreSDNode::isTruncatingStore() const
```

AST · строки 1988–1988

```
1988 Возвращает SubclassData & 1
```

<a id="sym-1921821"></a>

## llvm::StoreSDNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1990 · function

```
const SDValue & llvm::StoreSDNode::getValue() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1990–1990

```
1990 Возвращает getOperand(1)
```

<a id="sym-1921822"></a>

## llvm::StoreSDNode::getBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1991 · function

```
const SDValue & llvm::StoreSDNode::getBasePtr() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1991–1991

```
1991 Возвращает getOperand(2)
```

<a id="sym-1921823"></a>

## llvm::StoreSDNode::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1992 · function

```
const SDValue & llvm::StoreSDNode::getOffset() const
```

Возвращает результат getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1992–1992

```
1992 Возвращает getOperand(3)
```

<a id="sym-1921824"></a>

## llvm::StoreSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 1994 · function

```
bool llvm::StoreSDNode::classof(const SDNode * N)
```

AST · строки 1994–1996

```
1995 Возвращает N->getOpcode() == ISD::STORE
```

<a id="sym-1921825"></a>

## llvm::MaskedLoadStoreSDNode::MaskedLoadStoreSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2005 · function

```
llvm::MaskedLoadStoreSDNode::MaskedLoadStoreSDNode(ISD::NodeType NodeTy,unsigned Order,DebugLoc dl,SDValue * Operands,unsigned numOperands,SDVTList VTs,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 2005–2010

```
2008 Инициализирует — : MemSDNode(NodeTy, Order, dl, VTs, MemVT, MMO)
2009 Вызывает InitOperands(Ops, Operands, numOperands)
```

<a id="sym-1921826"></a>

## llvm::MaskedLoadStoreSDNode::getBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2016 · function

```
const SDValue & llvm::MaskedLoadStoreSDNode::getBasePtr() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2016–2016

```
2016 Возвращает getOperand(1)
```

<a id="sym-1921827"></a>

## llvm::MaskedLoadStoreSDNode::getMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2017 · function

```
const SDValue & llvm::MaskedLoadStoreSDNode::getMask() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2017–2017

```
2017 Возвращает getOperand(2)
```

<a id="sym-1921828"></a>

## llvm::MaskedLoadStoreSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2019 · function

```
bool llvm::MaskedLoadStoreSDNode::classof(const SDNode * N)
```

AST · строки 2019–2022

```
2020 Возвращает N->getOpcode() == ISD::MLOAD || N->getOpcode() == ISD::MSTORE
```

<a id="sym-1921829"></a>

## llvm::MaskedLoadSDNode::MaskedLoadSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2029 · function

```
llvm::MaskedLoadSDNode::MaskedLoadSDNode(unsigned Order,DebugLoc dl,SDValue * Operands,unsigned numOperands,SDVTList VTs,ISD::LoadExtType ETy,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 2029–2035

```
2032 Инициализирует — : MaskedLoadStoreSDNode(ISD::MLOAD, Order, dl, Operands, numOperands, VTs, MemVT, MMO)
2034 Обновляет SubclassData операцией |= с (unsigned short)ETy
```

<a id="sym-1921830"></a>

## llvm::MaskedLoadSDNode::getExtensionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2037 · function

```
ISD::LoadExtType llvm::MaskedLoadSDNode::getExtensionType() const
```

Возвращает результат ISD::LoadExtType с аргументами SubclassData & 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2037–2039

```
2038 Возвращает ISD::LoadExtType(SubclassData & 3)
```

<a id="sym-1921831"></a>

## llvm::MaskedLoadSDNode::getSrc0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2040 · function

```
const SDValue & llvm::MaskedLoadSDNode::getSrc0() const
```

Возвращает результат getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2040–2040

```
2040 Возвращает getOperand(3)
```

<a id="sym-1921832"></a>

## llvm::MaskedLoadSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2041 · function

```
bool llvm::MaskedLoadSDNode::classof(const SDNode * N)
```

AST · строки 2041–2043

```
2042 Возвращает N->getOpcode() == ISD::MLOAD
```

<a id="sym-1921833"></a>

## llvm::MaskedStoreSDNode::MaskedStoreSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2051 · function

```
llvm::MaskedStoreSDNode::MaskedStoreSDNode(unsigned Order,DebugLoc dl,SDValue * Operands,unsigned numOperands,SDVTList VTs,bool isTrunc,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 2051–2057

```
2054 Инициализирует — : MaskedLoadStoreSDNode(ISD::MSTORE, Order, dl, Operands, numOperands, VTs, MemVT, MMO)
2056 Обновляет SubclassData операцией |= с (unsigned short)isTrunc
```

<a id="sym-1921834"></a>

## llvm::MaskedStoreSDNode::isTruncatingStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2061 · function

```
bool llvm::MaskedStoreSDNode::isTruncatingStore() const
```

AST · строки 2061–2061

```
2061 Возвращает SubclassData & 1
```

<a id="sym-1921835"></a>

## llvm::MaskedStoreSDNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2063 · function

```
const SDValue & llvm::MaskedStoreSDNode::getValue() const
```

Возвращает результат getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2063–2063

```
2063 Возвращает getOperand(3)
```

<a id="sym-1921836"></a>

## llvm::MaskedStoreSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2065 · function

```
bool llvm::MaskedStoreSDNode::classof(const SDNode * N)
```

AST · строки 2065–2067

```
2066 Возвращает N->getOpcode() == ISD::MSTORE
```

<a id="sym-1921837"></a>

## llvm::MaskedGatherScatterSDNode::MaskedGatherScatterSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2078 · function

```
llvm::MaskedGatherScatterSDNode::MaskedGatherScatterSDNode(ISD::NodeType NodeTy,unsigned Order,DebugLoc dl,ArrayRef<SDValue> Operands,SDVTList VTs,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 2078–2084

```
2081 Инициализирует — : MemSDNode(NodeTy, Order, dl, VTs, MemVT, MMO)
2082 Вызывает assert(Operands.size() == 5 && "Incompatible number of operands")
2083 Вызывает InitOperands(Ops, Operands.data(), Operands.size())
```

<a id="sym-1921838"></a>

## llvm::MaskedGatherScatterSDNode::getBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2090 · function

```
const SDValue & llvm::MaskedGatherScatterSDNode::getBasePtr() const
```

Возвращает результат getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2090–2090

```
2090 Возвращает getOperand(3)
```

<a id="sym-1921839"></a>

## llvm::MaskedGatherScatterSDNode::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2091 · function

```
const SDValue & llvm::MaskedGatherScatterSDNode::getIndex() const
```

Возвращает результат getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2091–2091

```
2091 Возвращает getOperand(4)
```

<a id="sym-1921840"></a>

## llvm::MaskedGatherScatterSDNode::getMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2092 · function

```
const SDValue & llvm::MaskedGatherScatterSDNode::getMask() const
```

Возвращает результат getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2092–2092

```
2092 Возвращает getOperand(2)
```

<a id="sym-1921841"></a>

## llvm::MaskedGatherScatterSDNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2093 · function

```
const SDValue & llvm::MaskedGatherScatterSDNode::getValue() const
```

Возвращает результат getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2093–2093

```
2093 Возвращает getOperand(1)
```

<a id="sym-1921842"></a>

## llvm::MaskedGatherScatterSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2095 · function

```
bool llvm::MaskedGatherScatterSDNode::classof(const SDNode * N)
```

AST · строки 2095–2098

```
2096 Возвращает N->getOpcode() == ISD::MGATHER || N->getOpcode() == ISD::MSCATTER
```

<a id="sym-1921843"></a>

## llvm::MaskedGatherSDNode::MaskedGatherSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2106 · function

```
llvm::MaskedGatherSDNode::MaskedGatherSDNode(unsigned Order,DebugLoc dl,ArrayRef<SDValue> Operands,SDVTList VTs,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 2106–2117

```
2108 Инициализирует — : MaskedGatherScatterSDNode(ISD::MGATHER, Order, dl, Operands, VTs, MemVT, MMO)
2110 Вызывает assert(getValue().getValueType() == getValueType(0) && "Incompatible type of the PathThru value in MaskedGatherSDNode")
2112 Вызывает assert(getMask().getValueType().getVectorNumElements() == getValueType(0).getVectorNumElements() && "Vector width mismatch between mask and data")
2115 Вызывает assert(getMask().getValueType().getScalarType() == MVT::i1 && "Vector width mismatch between mask and data")
```

<a id="sym-1921844"></a>

## llvm::MaskedGatherSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2119 · function

```
bool llvm::MaskedGatherSDNode::classof(const SDNode * N)
```

AST · строки 2119–2121

```
2120 Возвращает N->getOpcode() == ISD::MGATHER
```

<a id="sym-1921845"></a>

## llvm::MaskedScatterSDNode::MaskedScatterSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2130 · function

```
llvm::MaskedScatterSDNode::MaskedScatterSDNode(unsigned Order,DebugLoc dl,ArrayRef<SDValue> Operands,SDVTList VTs,EVT MemVT,MachineMemOperand * MMO)
```

AST · строки 2130–2139

```
2132 Инициализирует — : MaskedGatherScatterSDNode(ISD::MSCATTER, Order, dl, Operands, VTs, MemVT, MMO)
2134 Вызывает assert(getMask().getValueType().getVectorNumElements() == getValue().getValueType().getVectorNumElements() && "Vector width mismatch between mask and data")
2137 Вызывает assert(getMask().getValueType().getScalarType() == MVT::i1 && "Vector width mismatch between mask and data")
```

<a id="sym-1921846"></a>

## llvm::MaskedScatterSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2141 · function

```
bool llvm::MaskedScatterSDNode::classof(const SDNode * N)
```

AST · строки 2141–2143

```
2142 Возвращает N->getOpcode() == ISD::MSCATTER
```

<a id="sym-1921847"></a>

## llvm::MachineSDNode::MachineSDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2155 · function

```
llvm::MachineSDNode::MachineSDNode(unsigned Opc,unsigned Order,const DebugLoc DL,SDVTList VTs)
```

AST · строки 2155–2156

```
2156 Инициализирует — : SDNode(Opc, Order, DL, VTs), MemRefs(nullptr), MemRefsEnd(nullptr)
2156 Пустое тело функции.
```

<a id="sym-1921848"></a>

## llvm::MachineSDNode::memoperands_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2167 · function

```
mmo_iterator llvm::MachineSDNode::memoperands_begin() const
```

AST · строки 2167–2167

```
2167 Возвращает MemRefs
```

<a id="sym-1921849"></a>

## llvm::MachineSDNode::memoperands_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2168 · function

```
mmo_iterator llvm::MachineSDNode::memoperands_end() const
```

AST · строки 2168–2168

```
2168 Возвращает MemRefsEnd
```

<a id="sym-1921850"></a>

## llvm::MachineSDNode::memoperands_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2169 · function

```
bool llvm::MachineSDNode::memoperands_empty() const
```

Результат определяет оператор == для левого операнда MemRefsEnd и правого операнда MemRefs.

AST · строки 2169–2169

```
2169 Возвращает MemRefsEnd == MemRefs
```

<a id="sym-1921851"></a>

## llvm::MachineSDNode::setMemRefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2173 · function

```
void llvm::MachineSDNode::setMemRefs(mmo_iterator NewMemRefs,mmo_iterator NewMemRefsEnd)
```

AST · строки 2173–2178

```
2174 Цикл — for (mmo_iterator MMI = NewMemRefs, MME = NewMemRefsEnd; MMI != MME; ++MMI)
2175   Вызывает assert(*MMI && "Null mem ref detected!")
2176 Записывает в MemRefs значение NewMemRefs
2177 Записывает в MemRefsEnd значение NewMemRefsEnd
```

<a id="sym-1921852"></a>

## llvm::MachineSDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2180 · function

```
bool llvm::MachineSDNode::classof(const SDNode * N)
```

Возвращает результат N->isMachineOpcode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2180–2182

```
2181 Возвращает N->isMachineOpcode()
```

<a id="sym-1921853"></a>

## llvm::SDNodeIterator::SDNodeIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2189 · function

```
llvm::SDNodeIterator::SDNodeIterator(const SDNode * N,unsigned Op)
```

AST · строки 2189–2189

```
2189 Инициализирует — : Node(N), Operand(Op)
2189 Пустое тело функции.
```

<a id="sym-1921854"></a>

## llvm::SDNodeIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2197 · function

```
bool llvm::SDNodeIterator::operator ==(const SDNodeIterator & x) const
```

Результат определяет оператор == для левого операнда Operand и правого операнда x.Operand.

AST · строки 2197–2199

```
2198 Возвращает Operand == x.Operand
```

<a id="sym-1921855"></a>

## llvm::SDNodeIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2200 · function

```
bool llvm::SDNodeIterator::operator !=(const SDNodeIterator & x) const
```

AST · строки 2200–2200

```
2200 Возвращает !operator==(x)
```

<a id="sym-1921856"></a>

## llvm::SDNodeIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2202 · function

```
pointer llvm::SDNodeIterator::operator *() const
```

AST · строки 2202–2204

```
2203 Возвращает Node->getOperand(Operand).getNode()
```

<a id="sym-1921857"></a>

## llvm::SDNodeIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2205 · function

```
pointer llvm::SDNodeIterator::operator ->() const
```

AST с фрагментами · строки 2205–2205

```
2205 Возвращает operator*()
```

<a id="sym-1921858"></a>

## llvm::SDNodeIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2207 · function

```
SDNodeIterator & llvm::SDNodeIterator::operator ++()
```

Границы Ctags · строки 2207–2210

```
2208 Операция — ++Operand
2209 Возвращает *this
```

<a id="sym-1921859"></a>

## llvm::SDNodeIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2211 · function

```
SDNodeIterator llvm::SDNodeIterator::operator ++(int)
```

AST · строки 2211–2213

```
2212 Объявляет — SDNodeIterator tmp = *this;
2212 Операция — ++*this
2212 Возвращает tmp
```

<a id="sym-1921860"></a>

## llvm::SDNodeIterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2214 · function

```
size_t llvm::SDNodeIterator::operator -(SDNodeIterator Other) const
```

AST · строки 2214–2218

```
2215 Вызывает assert(Node == Other.Node && "Cannot compare iterators of two different nodes!")
2217 Возвращает Operand - Other.Operand
```

<a id="sym-1921861"></a>

## llvm::SDNodeIterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2220 · function

```
SDNodeIterator llvm::SDNodeIterator::begin(const SDNode * N)
```

Возвращает результат SDNodeIterator с аргументами N, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2220–2220

```
2220 Возвращает SDNodeIterator(N, 0)
```

<a id="sym-1921862"></a>

## llvm::SDNodeIterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2221 · function

```
SDNodeIterator llvm::SDNodeIterator::end(const SDNode * N)
```

AST · строки 2221–2223

```
2222 Возвращает SDNodeIterator(N, N->getNumOperands())
```

<a id="sym-1921863"></a>

## llvm::SDNodeIterator::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2225 · function

```
unsigned llvm::SDNodeIterator::getOperand() const
```

AST · строки 2225–2225

```
2225 Возвращает Operand
```

<a id="sym-1921864"></a>

## llvm::SDNodeIterator::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2226 · function

```
const SDNode * llvm::SDNodeIterator::getNode() const
```

AST · строки 2226–2226

```
2226 Возвращает Node
```

<a id="sym-1921865"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2232 · function

```
NodeType * llvm::GraphTraits::getEntryNode(SDNode * N)
```

AST · строки 2232–2232

```
2232 Возвращает N
```

<a id="sym-1921866"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2233 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат SDNodeIterator::begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2233–2235

```
2234 Возвращает SDNodeIterator::begin(N)
```

<a id="sym-1921867"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2236 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат SDNodeIterator::end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2236–2238

```
2237 Возвращает SDNodeIterator::end(N)
```

<a id="sym-1921868"></a>

## llvm::ISD::isNormalLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2249 · function

```
bool llvm::ISD::isNormalLoad(const SDNode * N)
```

AST · строки 2249–2253

```
2250 Объявляет — const LoadSDNode *Ld = dyn_cast<LoadSDNode>(N);
2251 Возвращает Ld && Ld->getExtensionType() == ISD::NON_EXTLOAD && Ld->getAddressingMode() == ISD::UNINDEXED
```

<a id="sym-1921869"></a>

## llvm::ISD::isNON_EXTLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2256 · function

```
bool llvm::ISD::isNON_EXTLoad(const SDNode * N)
```

AST · строки 2256–2259

```
2257 Возвращает isa<LoadSDNode>(N) && cast<LoadSDNode>(N)->getExtensionType() == ISD::NON_EXTLOAD
```

<a id="sym-1921870"></a>

## llvm::ISD::isEXTLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2262 · function

```
bool llvm::ISD::isEXTLoad(const SDNode * N)
```

AST · строки 2262–2265

```
2263 Возвращает isa<LoadSDNode>(N) && cast<LoadSDNode>(N)->getExtensionType() == ISD::EXTLOAD
```

<a id="sym-1921871"></a>

## llvm::ISD::isSEXTLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2268 · function

```
bool llvm::ISD::isSEXTLoad(const SDNode * N)
```

AST · строки 2268–2271

```
2269 Возвращает isa<LoadSDNode>(N) && cast<LoadSDNode>(N)->getExtensionType() == ISD::SEXTLOAD
```

<a id="sym-1921872"></a>

## llvm::ISD::isZEXTLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2274 · function

```
bool llvm::ISD::isZEXTLoad(const SDNode * N)
```

AST · строки 2274–2277

```
2275 Возвращает isa<LoadSDNode>(N) && cast<LoadSDNode>(N)->getExtensionType() == ISD::ZEXTLOAD
```

<a id="sym-1921873"></a>

## llvm::ISD::isUNINDEXEDLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2280 · function

```
bool llvm::ISD::isUNINDEXEDLoad(const SDNode * N)
```

AST · строки 2280–2283

```
2281 Возвращает isa<LoadSDNode>(N) && cast<LoadSDNode>(N)->getAddressingMode() == ISD::UNINDEXED
```

<a id="sym-1921874"></a>

## llvm::ISD::isNormalStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2287 · function

```
bool llvm::ISD::isNormalStore(const SDNode * N)
```

AST · строки 2287–2291

```
2288 Объявляет — const StoreSDNode *St = dyn_cast<StoreSDNode>(N);
2289 Возвращает St && !St->isTruncatingStore() && St->getAddressingMode() == ISD::UNINDEXED
```

<a id="sym-1921875"></a>

## llvm::ISD::isNON_TRUNCStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2294 · function

```
bool llvm::ISD::isNON_TRUNCStore(const SDNode * N)
```

AST · строки 2294–2296

```
2295 Возвращает isa<StoreSDNode>(N) && !cast<StoreSDNode>(N)->isTruncatingStore()
```

<a id="sym-1921876"></a>

## llvm::ISD::isTRUNCStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2299 · function

```
bool llvm::ISD::isTRUNCStore(const SDNode * N)
```

AST · строки 2299–2301

```
2300 Возвращает isa<StoreSDNode>(N) && cast<StoreSDNode>(N)->isTruncatingStore()
```

<a id="sym-1921877"></a>

## llvm::ISD::isUNINDEXEDStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SelectionDAGNodes.h, строка 2304 · function

```
bool llvm::ISD::isUNINDEXEDStore(const SDNode * N)
```

AST · строки 2304–2307

```
2305 Возвращает isa<StoreSDNode>(N) && cast<StoreSDNode>(N)->getAddressingMode() == ISD::UNINDEXED
```

<a id="sym-1921878"></a>

## llvm::IndexListEntry::IndexListEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 44 · function

```
llvm::IndexListEntry::IndexListEntry(MachineInstr * mi,unsigned index)
```

AST · строки 44–44

```
44 Инициализирует — : mi(mi), index(index)
44 Пустое тело функции.
```

<a id="sym-1921879"></a>

## llvm::IndexListEntry::getInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 46 · function

```
MachineInstr * llvm::IndexListEntry::getInstr() const
```

AST · строки 46–46

```
46 Возвращает mi
```

<a id="sym-1921880"></a>

## llvm::IndexListEntry::setInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 47 · function

```
void llvm::IndexListEntry::setInstr(MachineInstr * mi)
```

Выполняет присваивание this->mi из mi. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–49

```
48 Записывает в this->mi значение mi
```

<a id="sym-1921881"></a>

## llvm::IndexListEntry::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 51 · function

```
unsigned llvm::IndexListEntry::getIndex() const
```

AST · строки 51–51

```
51 Возвращает index
```

<a id="sym-1921882"></a>

## llvm::IndexListEntry::setIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 52 · function

```
void llvm::IndexListEntry::setIndex(unsigned index)
```

Выполняет присваивание this->index из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–54

```
53 Записывает в this->index значение index
```

<a id="sym-1921883"></a>

## llvm::IndexListEntry::setPoison

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 60 · function

```
void llvm::IndexListEntry::setPoison()
```

AST · строки 60–65

```
61 Объявляет — intptr_t tmp = reinterpret_cast<intptr_t>(mi);
62 Вызывает assert(((tmp & 0x1) == 0x0) && "Pointer already poisoned?")
63 Обновляет tmp операцией |= с 0x1
64 Записывает в mi значение reinterpret_cast<MachineInstr*>(tmp)
```

<a id="sym-1921884"></a>

## llvm::IndexListEntry::isPoisoned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 67 · function

```
bool llvm::IndexListEntry::isPoisoned() const
```

AST · строки 67–67

```
67 Возвращает (reinterpret_cast<intptr_t>(mi) & 0x1) == 0x1
```

<a id="sym-1921885"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 77 · function

```
IndexListEntry * llvm::ilist_traits::createSentinel() const
```

AST · строки 77–79

```
78 Возвращает static_cast<IndexListEntry*>(&Sentinel)
```

<a id="sym-1921886"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 80 · function

```
void llvm::ilist_traits::destroySentinel(IndexListEntry *) const
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1921887"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 82 · function

```
IndexListEntry * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает createSentinel()
```

<a id="sym-1921888"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 83 · function

```
IndexListEntry * llvm::ilist_traits::ensureHead(IndexListEntry *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает createSentinel()
```

<a id="sym-1921889"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 84 · function

```
void llvm::ilist_traits::noteHead(IndexListEntry *,IndexListEntry *)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1921890"></a>

## llvm::ilist_traits::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 85 · function

```
void llvm::ilist_traits::deleteNode(IndexListEntry * N)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1921891"></a>

## llvm::ilist_traits::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 88 · prototype

```
void llvm::ilist_traits::createNode(const IndexListEntry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921892"></a>

## llvm::SlotIndex::SlotIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 121 · function

```
llvm::SlotIndex::SlotIndex(IndexListEntry * entry,unsigned slot)
```

AST · строки 121–122

```
122 Инициализирует — : lie(entry, slot)
122 Пустое тело функции.
```

<a id="sym-1921893"></a>

## llvm::SlotIndex::listEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 124 · function

```
IndexListEntry * llvm::SlotIndex::listEntry() const
```

AST · строки 124–131

```
125 Вызывает assert(isValid() && "Attempt to compare reserved index.")
126 Ветка препроцессора — #ifdef EXPENSIVE_CHECKS
127   Вызывает assert(!lie.getPointer()->isPoisoned() && "Attempt to access deleted list-entry.")
130 Возвращает lie.getPointer()
```

<a id="sym-1921894"></a>

## llvm::SlotIndex::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 133 · function

```
unsigned llvm::SlotIndex::getIndex() const
```

AST · строки 133–135

```
134 Возвращает listEntry()->getIndex() | getSlot()
```

<a id="sym-1921895"></a>

## llvm::SlotIndex::getSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 138 · function

```
Slot llvm::SlotIndex::getSlot() const
```

AST · строки 138–140

```
139 Возвращает static_cast<Slot>(lie.getInt())
```

<a id="sym-1921896"></a>

## llvm::SlotIndex::SlotIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 150 · function

```
llvm::SlotIndex::SlotIndex()
```

AST · строки 150–150

```
150 Инициализирует — : lie(nullptr, 0)
150 Пустое тело функции.
```

<a id="sym-1921897"></a>

## llvm::SlotIndex::SlotIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 153 · function

```
llvm::SlotIndex::SlotIndex(const SlotIndex & li,Slot s)
```

AST · строки 153–156

```
153 Инициализирует — : lie(li.listEntry(), unsigned(s))
154 Вызывает assert(lie.getPointer() != nullptr && "Attempt to construct index with 0 pointer.")
```

<a id="sym-1921898"></a>

## llvm::SlotIndex::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 160 · function

```
bool llvm::SlotIndex::isValid() const
```

Возвращает результат lie.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает lie.getPointer()
```

<a id="sym-1921899"></a>

## llvm::SlotIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 165 · function

```
llvm::SlotIndex::operator bool() const
```

Возвращает результат isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–165

```
165 Возвращает isValid()
```

<a id="sym-1921900"></a>

## llvm::SlotIndex::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 168 · prototype

```
void llvm::SlotIndex::print(raw_ostream & os) const
```

Комментарий исходника

```
Print this index to the given raw_ostream.
```

<a id="sym-1921901"></a>

## llvm::SlotIndex::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 171 · prototype

```
void llvm::SlotIndex::dump() const
```

Комментарий исходника

```
Dump this index to stderr.
```

<a id="sym-1921902"></a>

## llvm::SlotIndex::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 174 · function

```
bool llvm::SlotIndex::operator ==(SlotIndex other) const
```

Результат определяет оператор == для левого операнда lie и правого операнда other.lie.

AST · строки 174–176

```
175 Возвращает lie == other.lie
```

<a id="sym-1921903"></a>

## llvm::SlotIndex::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 178 · function

```
bool llvm::SlotIndex::operator !=(SlotIndex other) const
```

Результат определяет оператор != для левого операнда lie и правого операнда other.lie.

AST · строки 178–180

```
179 Возвращает lie != other.lie
```

<a id="sym-1921904"></a>

## llvm::SlotIndex::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 184 · function

```
bool llvm::SlotIndex::operator <(SlotIndex other) const
```

AST · строки 184–186

```
185 Возвращает getIndex() < other.getIndex()
```

<a id="sym-1921905"></a>

## llvm::SlotIndex::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 189 · function

```
bool llvm::SlotIndex::operator <=(SlotIndex other) const
```

AST · строки 189–191

```
190 Возвращает getIndex() <= other.getIndex()
```

<a id="sym-1921906"></a>

## llvm::SlotIndex::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 195 · function

```
bool llvm::SlotIndex::operator >(SlotIndex other) const
```

AST · строки 195–197

```
196 Возвращает getIndex() > other.getIndex()
```

<a id="sym-1921907"></a>

## llvm::SlotIndex::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 201 · function

```
bool llvm::SlotIndex::operator >=(SlotIndex other) const
```

AST · строки 201–203

```
202 Возвращает getIndex() >= other.getIndex()
```

<a id="sym-1921908"></a>

## llvm::SlotIndex::isSameInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 206 · function

```
bool llvm::SlotIndex::isSameInstr(SlotIndex A,SlotIndex B)
```

AST · строки 206–208

```
207 Возвращает A.lie.getPointer() == B.lie.getPointer()
```

<a id="sym-1921909"></a>

## llvm::SlotIndex::isEarlierInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 212 · function

```
bool llvm::SlotIndex::isEarlierInstr(SlotIndex A,SlotIndex B)
```

AST · строки 212–214

```
213 Возвращает A.listEntry()->getIndex() < B.listEntry()->getIndex()
```

<a id="sym-1921910"></a>

## llvm::SlotIndex::distance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 217 · function

```
int llvm::SlotIndex::distance(SlotIndex other) const
```

AST · строки 217–219

```
218 Возвращает other.getIndex() - getIndex()
```

<a id="sym-1921911"></a>

## llvm::SlotIndex::getInstrDistance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 223 · function

```
int llvm::SlotIndex::getInstrDistance(SlotIndex other) const
```

AST · строки 223–226

```
224 Возвращает (other.listEntry()->getIndex() - listEntry()->getIndex()) / Slot_Count
```

<a id="sym-1921912"></a>

## llvm::SlotIndex::isBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 229 · function

```
bool llvm::SlotIndex::isBlock() const
```

AST · строки 229–229

```
229 Возвращает getSlot() == Slot_Block
```

<a id="sym-1921913"></a>

## llvm::SlotIndex::isEarlyClobber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 232 · function

```
bool llvm::SlotIndex::isEarlyClobber() const
```

AST · строки 232–232

```
232 Возвращает getSlot() == Slot_EarlyClobber
```

<a id="sym-1921914"></a>

## llvm::SlotIndex::isRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 236 · function

```
bool llvm::SlotIndex::isRegister() const
```

AST · строки 236–236

```
236 Возвращает getSlot() == Slot_Register
```

<a id="sym-1921915"></a>

## llvm::SlotIndex::isDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 239 · function

```
bool llvm::SlotIndex::isDead() const
```

AST · строки 239–239

```
239 Возвращает getSlot() == Slot_Dead
```

<a id="sym-1921916"></a>

## llvm::SlotIndex::getBaseIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 244 · function

```
SlotIndex llvm::SlotIndex::getBaseIndex() const
```

AST · строки 244–246

```
245 Возвращает SlotIndex(listEntry(), Slot_Block)
```

<a id="sym-1921917"></a>

## llvm::SlotIndex::getBoundaryIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 251 · function

```
SlotIndex llvm::SlotIndex::getBoundaryIndex() const
```

AST · строки 251–253

```
252 Возвращает SlotIndex(listEntry(), Slot_Dead)
```

<a id="sym-1921918"></a>

## llvm::SlotIndex::getRegSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 257 · function

```
SlotIndex llvm::SlotIndex::getRegSlot(bool EC=false) const
```

AST · строки 257–259

```
258 Возвращает SlotIndex(listEntry(), EC ? Slot_EarlyClobber : Slot_Register)
```

<a id="sym-1921919"></a>

## llvm::SlotIndex::getDeadSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 262 · function

```
SlotIndex llvm::SlotIndex::getDeadSlot() const
```

AST · строки 262–264

```
263 Возвращает SlotIndex(listEntry(), Slot_Dead)
```

<a id="sym-1921920"></a>

## llvm::SlotIndex::getNextSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 272 · function

```
SlotIndex llvm::SlotIndex::getNextSlot() const
```

AST · строки 272–278

```
273 Объявляет — Slot s = getSlot();
274 Если (s == Slot_Dead)
275   Возвращает SlotIndex(listEntry()->getNextNode(), Slot_Block)
277 Возвращает SlotIndex(listEntry(), s + 1)
```

<a id="sym-1921921"></a>

## llvm::SlotIndex::getNextIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 282 · function

```
SlotIndex llvm::SlotIndex::getNextIndex() const
```

AST · строки 282–284

```
283 Возвращает SlotIndex(listEntry()->getNextNode(), getSlot())
```

<a id="sym-1921922"></a>

## llvm::SlotIndex::getPrevSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 292 · function

```
SlotIndex llvm::SlotIndex::getPrevSlot() const
```

AST · строки 292–298

```
293 Объявляет — Slot s = getSlot();
294 Если (s == Slot_Block)
295   Возвращает SlotIndex(listEntry()->getPrevNode(), Slot_Dead)
297 Возвращает SlotIndex(listEntry(), s - 1)
```

<a id="sym-1921923"></a>

## llvm::SlotIndex::getPrevIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 302 · function

```
SlotIndex llvm::SlotIndex::getPrevIndex() const
```

AST · строки 302–304

```
303 Возвращает SlotIndex(listEntry()->getPrevNode(), getSlot())
```

<a id="sym-1921924"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 310 · function

```
raw_ostream & llvm::operator <<(raw_ostream & os,SlotIndex li)
```

Границы Ctags · строки 310–313

```
311 Вызывает li.print(os)
312 Возвращает os
```

<a id="sym-1921925"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 317 · function

```
bool llvm::operator <(SlotIndex V,const IdxMBBPair & IM)
```

Результат определяет оператор < для левого операнда V и правого операнда IM.first.

AST · строки 317–319

```
318 Возвращает V < IM.first
```

<a id="sym-1921926"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 321 · function

```
bool llvm::operator <(const IdxMBBPair & IM,SlotIndex V)
```

Результат определяет оператор < для левого операнда IM.first и правого операнда V.

AST · строки 321–323

```
322 Возвращает IM.first < V
```

<a id="sym-1921927"></a>

## llvm::Idx2MBBCompare::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 326 · function

```
bool llvm::Idx2MBBCompare::operator ()(const IdxMBBPair & LHS,const IdxMBBPair & RHS) const
```

Результат определяет оператор < для левого операнда LHS.first и правого операнда RHS.first.

AST · строки 326–328

```
327 Возвращает LHS.first < RHS.first
```

<a id="sym-1921928"></a>

## llvm::SlotIndexes::createEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 359 · function

```
IndexListEntry * llvm::SlotIndexes::createEntry(MachineInstr * mi,unsigned index)
```

AST · строки 359–368

```
360 Объявляет — IndexListEntry *entry = static_cast<IndexListEntry*>( ileAllocator.Allocate(sizeof(IndexListEntry), alignOf<IndexListEntry>()));
365 Операция — new (entry) IndexListEntry(mi, index)
367 Возвращает entry
```

<a id="sym-1921929"></a>

## llvm::SlotIndexes::renumberIndexes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 371 · prototype

```
void llvm::SlotIndexes::renumberIndexes(IndexList::iterator curItr)
```

Комментарий исходника

```
Renumber locally after inserting curItr.
```

<a id="sym-1921930"></a>

## llvm::SlotIndexes::SlotIndexes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 376 · function

```
llvm::SlotIndexes::SlotIndexes()
```

AST · строки 376–378

```
376 Инициализирует — : MachineFunctionPass(ID)
377 Вызывает initializeSlotIndexesPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1921931"></a>

## llvm::SlotIndexes::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 380 · prototype

```
void llvm::SlotIndexes::getAnalysisUsage(AnalysisUsage & au) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921932"></a>

## llvm::SlotIndexes::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 381 · prototype

```
void llvm::SlotIndexes::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1921933"></a>

## llvm::SlotIndexes::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 383 · prototype

```
bool llvm::SlotIndexes::runOnMachineFunction(MachineFunction & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921934"></a>

## llvm::SlotIndexes::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 386 · prototype

```
void llvm::SlotIndexes::dump() const
```

Комментарий исходника

```
Dump the indexes.
```

<a id="sym-1921935"></a>

## llvm::SlotIndexes::renumberIndexes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 389 · prototype

```
void llvm::SlotIndexes::renumberIndexes()
```

Комментарий исходника

```
Renumber the index list, providing space for new instructions.
```

<a id="sym-1921936"></a>

## llvm::SlotIndexes::repairIndexesInRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 392 · prototype

```
void llvm::SlotIndexes::repairIndexesInRange(MachineBasicBlock * MBB,MachineBasicBlock::iterator Begin,MachineBasicBlock::iterator End)
```

Комментарий исходника

```
Repair indexes after adding and removing instructions.
```

<a id="sym-1921937"></a>

## llvm::SlotIndexes::getZeroIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 397 · function

```
SlotIndex llvm::SlotIndexes::getZeroIndex()
```

AST · строки 397–400

```
398 Вызывает assert(indexList.front().getIndex() == 0 && "First index is not 0?")
399 Возвращает SlotIndex(&indexList.front(), 0)
```

<a id="sym-1921938"></a>

## llvm::SlotIndexes::getLastIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 403 · function

```
SlotIndex llvm::SlotIndexes::getLastIndex()
```

AST · строки 403–405

```
404 Возвращает SlotIndex(&indexList.back(), 0)
```

<a id="sym-1921939"></a>

## llvm::SlotIndexes::hasIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 409 · function

```
bool llvm::SlotIndexes::hasIndex(const MachineInstr * instr) const
```

Возвращает результат mi2iMap.count с аргументами instr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–411

```
410 Возвращает mi2iMap.count(instr)
```

<a id="sym-1921940"></a>

## llvm::SlotIndexes::getInstructionIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 414 · function

```
SlotIndex llvm::SlotIndexes::getInstructionIndex(const MachineInstr * MI) const
```

AST · строки 414–419

```
416 Объявляет — Mi2IndexMap::const_iterator itr = mi2iMap.find(getBundleStart(MI));
417 Вызывает assert(itr != mi2iMap.end() && "Instruction not found in maps.")
418 Возвращает itr->second
```

<a id="sym-1921941"></a>

## llvm::SlotIndexes::getInstructionFromIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 423 · function

```
MachineInstr * llvm::SlotIndexes::getInstructionFromIndex(SlotIndex index) const
```

AST · строки 423–425

```
424 Возвращает index.isValid() ? index.listEntry()->getInstr() : nullptr
```

<a id="sym-1921942"></a>

## llvm::SlotIndexes::getNextNonNullIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 429 · function

```
SlotIndex llvm::SlotIndexes::getNextNonNullIndex(SlotIndex Index)
```

AST · строки 429–437

```
430 Объявляет — IndexList::iterator I = Index.listEntry();
431 Объявляет — IndexList::iterator E = indexList.end();
432 Цикл с условием — while (++I != E)
433   Если (I->getInstr())
434     Возвращает SlotIndex(I, Index.getSlot())
436 Возвращает getLastIndex()
```

<a id="sym-1921943"></a>

## llvm::SlotIndexes::getIndexBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 442 · function

```
SlotIndex llvm::SlotIndexes::getIndexBefore(const MachineInstr * MI) const
```

AST · строки 442–454

```
443 Объявляет — const MachineBasicBlock *MBB = MI->getParent();
444 Вызывает assert(MBB && "MI must be inserted inna basic block")
445 Объявляет — MachineBasicBlock::const_iterator I = MI, B = MBB->begin();
446 Цикл — for (;;)
447   Если (I == B)
448     Возвращает getMBBStartIdx(MBB)
449   Операция — --I
450   Объявляет — Mi2IndexMap::const_iterator MapItr = mi2iMap.find(I);
451   Если (MapItr != mi2iMap.end())
452     Возвращает MapItr->second
```

<a id="sym-1921944"></a>

## llvm::SlotIndexes::getIndexAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 459 · function

```
SlotIndex llvm::SlotIndexes::getIndexAfter(const MachineInstr * MI) const
```

AST · строки 459–471

```
460 Объявляет — const MachineBasicBlock *MBB = MI->getParent();
461 Вызывает assert(MBB && "MI must be inserted inna basic block")
462 Объявляет — MachineBasicBlock::const_iterator I = MI, E = MBB->end();
463 Цикл — for (;;)
464   Операция — ++I
465   Если (I == E)
466     Возвращает getMBBEndIdx(MBB)
467   Объявляет — Mi2IndexMap::const_iterator MapItr = mi2iMap.find(I);
468   Если (MapItr != mi2iMap.end())
469     Возвращает MapItr->second
```

<a id="sym-1921945"></a>

## llvm::SlotIndexes::getMBBRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 475 · function

```
const std::pair<SlotIndex,SlotIndex> & llvm::SlotIndexes::getMBBRange(unsigned Num) const
```

Возвращает результат индексирования MBBRanges значением Num. Проверка допустимости индекса внутри оператора [] зависит от типа MBBRanges.

AST · строки 475–477

```
476 Возвращает MBBRanges[Num]
```

<a id="sym-1921946"></a>

## llvm::SlotIndexes::getMBBRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 481 · function

```
const std::pair<SlotIndex,SlotIndex> & llvm::SlotIndexes::getMBBRange(const MachineBasicBlock * MBB) const
```

AST · строки 481–483

```
482 Возвращает getMBBRange(MBB->getNumber())
```

<a id="sym-1921947"></a>

## llvm::SlotIndexes::getMBBStartIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 486 · function

```
SlotIndex llvm::SlotIndexes::getMBBStartIdx(unsigned Num) const
```

AST · строки 486–488

```
487 Возвращает getMBBRange(Num).first
```

<a id="sym-1921948"></a>

## llvm::SlotIndexes::getMBBStartIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 491 · function

```
SlotIndex llvm::SlotIndexes::getMBBStartIdx(const MachineBasicBlock * mbb) const
```

AST · строки 491–493

```
492 Возвращает getMBBRange(mbb).first
```

<a id="sym-1921949"></a>

## llvm::SlotIndexes::getMBBEndIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 496 · function

```
SlotIndex llvm::SlotIndexes::getMBBEndIdx(unsigned Num) const
```

AST · строки 496–498

```
497 Возвращает getMBBRange(Num).second
```

<a id="sym-1921950"></a>

## llvm::SlotIndexes::getMBBEndIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 501 · function

```
SlotIndex llvm::SlotIndexes::getMBBEndIdx(const MachineBasicBlock * mbb) const
```

AST · строки 501–503

```
502 Возвращает getMBBRange(mbb).second
```

<a id="sym-1921951"></a>

## llvm::SlotIndexes::getMBBFromIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 506 · function

```
MachineBasicBlock * llvm::SlotIndexes::getMBBFromIndex(SlotIndex index) const
```

AST · строки 506–520

```
507 Если (MachineInstr *MI = getInstructionFromIndex(index))
508   Возвращает MI->getParent()
509 Объявляет — SmallVectorImpl<IdxMBBPair>::const_iterator I = std::lower_bound(idx2MBBMap.begin(), idx2MBBMap.end(), index);
512 Объявляет — SmallVectorImpl<IdxMBBPair>::const_iterator J = ((I != idx2MBBMap.end() && I->first > index) || (I == idx2MBBMap.end() && idx2MBBMap.size()>0)) ? (I-1): I;
516 Вызывает assert(J != idx2MBBMap.end() && J->first <= index && index < getMBBEndIdx(J->second) && "index does not correspond to an MBB")
519 Возвращает J->second
```

<a id="sym-1921952"></a>

## llvm::SlotIndexes::findLiveInMBBs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 522 · function

```
bool llvm::SlotIndexes::findLiveInMBBs(SlotIndex start,SlotIndex end,SmallVectorImpl<MachineBasicBlock * > & mbbs) const
```

AST · строки 522–536

```
524 Объявляет — SmallVectorImpl<IdxMBBPair>::const_iterator itr = std::lower_bound(idx2MBBMap.begin(), idx2MBBMap.end(), start);
526 Объявляет — bool resVal = false;
528 Цикл с условием — while (itr != idx2MBBMap.end())
529   Если (itr->first >= end)
530     Выходит из ближайшего цикла или switch — break;
531   Вызывает mbbs.push_back(itr->second)
532   Записывает в resVal значение true
533   Операция — ++itr
535 Возвращает resVal
```

<a id="sym-1921953"></a>

## llvm::SlotIndexes::getMBBCoveringRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 540 · function

```
MachineBasicBlock * llvm::SlotIndexes::getMBBCoveringRange(SlotIndex start,SlotIndex end) const
```

AST · строки 540–562

```
542 Вызывает assert(start < end && "Backwards ranges not allowed.")
544 Объявляет — SmallVectorImpl<IdxMBBPair>::const_iterator itr = std::lower_bound(idx2MBBMap.begin(), idx2MBBMap.end(), start);
547 Если (itr == idx2MBBMap.end())
548   Записывает в itr значение std::prev(itr)
549   Возвращает itr->second
553 Если (itr->first < end)
554   Возвращает nullptr
556 Записывает в itr значение std::prev(itr)
558 Если (itr->first <= start)
559   Возвращает itr->second
561 Возвращает nullptr
```

<a id="sym-1921954"></a>

## llvm::SlotIndexes::insertMachineInstrInMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 569 · function

```
SlotIndex llvm::SlotIndexes::insertMachineInstrInMaps(MachineInstr * mi,bool Late=false)
```

AST · строки 569–607

```
570 Вызывает assert(!mi->isInsideBundle() && "Instructions inside bundles should use bundle start's slot.")
572 Вызывает assert(mi2iMap.find(mi) == mi2iMap.end() && "Instr already indexed.")
575 Вызывает assert(!mi->isDebugValue() && "Cannot number DBG_VALUE instructions.")
577 Вызывает assert(mi->getParent() != nullptr && "Instr must be added to function.")
580 Объявляет — IndexList::iterator prevItr, nextItr;
581 Если (Late)
583   Записывает в nextItr значение getIndexAfter(mi).listEntry()
584   Записывает в prevItr значение std::prev(nextItr)
585 Иначе
587   Записывает в prevItr значение getIndexBefore(mi).listEntry()
588   Записывает в nextItr значение std::next(prevItr)
593 Объявляет — unsigned dist = ((nextItr->getIndex() - prevItr->getIndex())/2) & ~3u;
594 Объявляет — unsigned newNumber = prevItr->getIndex() + dist;
597 Объявляет — IndexList::iterator newItr = indexList.insert(nextItr, createEntry(mi, newNumber));
601 Если (dist == 0)
602   Вызывает renumberIndexes(newItr)
604 Объявляет — SlotIndex newIndex(&*newItr, SlotIndex::Slot_Block);
605 Вызывает mi2iMap.insert(std::make_pair(mi, newIndex))
606 Возвращает newIndex
```

<a id="sym-1921955"></a>

## llvm::SlotIndexes::removeMachineInstrFromMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 610 · function

```
void llvm::SlotIndexes::removeMachineInstrFromMaps(MachineInstr * mi)
```

AST · строки 610–621

```
613 Объявляет — Mi2IndexMap::iterator mi2iItr = mi2iMap.find(mi);
614 Если (mi2iItr != mi2iMap.end())
615   Операция — IndexListEntry *miEntry(mi2iItr->second.listEntry())
616   Вызывает assert(miEntry->getInstr() == mi && "Instruction indexes broken.")
618   Вызывает miEntry->setInstr(nullptr)
619   Вызывает mi2iMap.erase(mi2iItr)
```

<a id="sym-1921956"></a>

## llvm::SlotIndexes::replaceMachineInstrInMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 625 · function

```
void llvm::SlotIndexes::replaceMachineInstrInMaps(MachineInstr * mi,MachineInstr * newMI)
```

AST · строки 625–636

```
626 Объявляет — Mi2IndexMap::iterator mi2iItr = mi2iMap.find(mi);
627 Если (mi2iItr == mi2iMap.end())
628   Завершает вызов без значения
629 Объявляет — SlotIndex replaceBaseIndex = mi2iItr->second;
630 Операция — IndexListEntry *miEntry(replaceBaseIndex.listEntry())
631 Вызывает assert(miEntry->getInstr() == mi && "Mismatched instruction in index tables.")
633 Вызывает miEntry->setInstr(newMI)
634 Вызывает mi2iMap.erase(mi2iItr)
635 Вызывает mi2iMap.insert(std::make_pair(newMI, replaceBaseIndex))
```

<a id="sym-1921957"></a>

## llvm::SlotIndexes::insertMBBInMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 639 · function

```
void llvm::SlotIndexes::insertMBBInMaps(MachineBasicBlock * mbb)
```

AST · строки 639–672

```
640 Объявляет — MachineFunction::iterator nextMBB = std::next(MachineFunction::iterator(mbb));
643 Объявляет — IndexListEntry *startEntry = nullptr;
644 Объявляет — IndexListEntry *endEntry = nullptr;
645 Объявляет — IndexList::iterator newItr;
646 Если (nextMBB == mbb->getParent()->end())
647   Записывает в startEntry значение &indexList.back()
648   Записывает в endEntry значение createEntry(nullptr, 0)
649   Записывает в newItr значение indexList.insertAfter(startEntry, endEntry)
650 Иначе
651   Записывает в startEntry значение createEntry(nullptr, 0)
652   Записывает в endEntry значение getMBBStartIdx(nextMBB).listEntry()
653   Записывает в newItr значение indexList.insert(endEntry, startEntry)
656 Объявляет — SlotIndex startIdx(startEntry, SlotIndex::Slot_Block);
657 Объявляет — SlotIndex endIdx(endEntry, SlotIndex::Slot_Block);
659 Объявляет — MachineFunction::iterator prevMBB(mbb);
660 Вызывает assert(prevMBB != mbb->getParent()->end() && "Can't insert a new block at the beginning of a function.")
662 Операция — --prevMBB
663 Записывает в MBBRanges[prevMBB->getNumber()].second значение startIdx
665 Вызывает assert(unsigned(mbb->getNumber()) == MBBRanges.size() && "Blocks must be added in order")
667 Вызывает MBBRanges.push_back(std::make_pair(startIdx, endIdx))
668 Вызывает idx2MBBMap.push_back(IdxMBBPair(startIdx, mbb))
670 Вызывает renumberIndexes(newItr)
671 Вызывает std::sort(idx2MBBMap.begin(), idx2MBBMap.end(), Idx2MBBCompare())
```

<a id="sym-1921958"></a>

## llvm::SlotIndexes::eraseIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/SlotIndexes.h, строка 689 · function

```
void llvm::SlotIndexes::eraseIndex(SlotIndex index)
```

AST · строки 689–698

```
690 Объявляет — IndexListEntry *entry = index.listEntry();
691 Ветка препроцессора — #ifdef EXPENSIVE_CHECKS
692   Вызывает indexList.remove(entry)
693   Вызывает graveyardList.push_back(entry)
694   Вызывает entry->setPoison()
695   Ветка препроцессора — #else
696     Вызывает indexList.erase(entry)
```

<a id="sym-1921959"></a>

## llvm::PatchPointOpers::PatchPointOpers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 51 · prototype

```
llvm::PatchPointOpers::PatchPointOpers(const MachineInstr * MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921960"></a>

## llvm::PatchPointOpers::isAnyReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 53 · function

```
bool llvm::PatchPointOpers::isAnyReg() const
```

AST · строки 53–53

```
53 Возвращает IsAnyReg
```

<a id="sym-1921961"></a>

## llvm::PatchPointOpers::hasDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 54 · function

```
bool llvm::PatchPointOpers::hasDef() const
```

AST · строки 54–54

```
54 Возвращает HasDef
```

<a id="sym-1921962"></a>

## llvm::PatchPointOpers::getMetaIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 56 · function

```
unsigned llvm::PatchPointOpers::getMetaIdx(unsigned Pos=0) const
```

AST · строки 56–59

```
57 Вызывает assert(Pos < MetaEnd && "Meta operand index out of range.")
58 Возвращает (HasDef ? 1 : 0) + Pos
```

<a id="sym-1921963"></a>

## llvm::PatchPointOpers::getMetaOper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 61 · function

```
const MachineOperand & llvm::PatchPointOpers::getMetaOper(unsigned Pos)
```

Границы Ctags · строки 61–63

```
62 Возвращает MI->getOperand(getMetaIdx(Pos))
```

<a id="sym-1921964"></a>

## llvm::PatchPointOpers::getArgIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 65 · function

```
unsigned llvm::PatchPointOpers::getArgIdx() const
```

AST · строки 65–65

```
65 Возвращает getMetaIdx() + MetaEnd
```

<a id="sym-1921965"></a>

## llvm::PatchPointOpers::getVarIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 69 · function

```
unsigned llvm::PatchPointOpers::getVarIdx() const
```

AST · строки 69–72

```
70 Возвращает getMetaIdx() + MetaEnd + MI->getOperand(getMetaIdx(NArgPos)).getImm()
```

<a id="sym-1921966"></a>

## llvm::PatchPointOpers::getStackMapStartIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 76 · function

```
unsigned llvm::PatchPointOpers::getStackMapStartIdx() const
```

AST · строки 76–80

```
77 Если (IsAnyReg)
78   Возвращает getArgIdx()
79 Возвращает getVarIdx()
```

<a id="sym-1921967"></a>

## llvm::PatchPointOpers::getNextScratchIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 83 · prototype

```
unsigned llvm::PatchPointOpers::getNextScratchIdx(unsigned StartIdx=0) const
```

Комментарий исходника

```
\brief Get the next scratch register operand index.
```

<a id="sym-1921968"></a>

## llvm::StatepointOpers::StatepointOpers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 105 · function

```
llvm::StatepointOpers::StatepointOpers(const MachineInstr * MI)
```

AST · строки 105–105

```
105 Инициализирует — : MI(MI)
105 Пустое тело функции.
```

<a id="sym-1921969"></a>

## llvm::StatepointOpers::getVarIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 109 · function

```
unsigned llvm::StatepointOpers::getVarIdx() const
```

AST · строки 109–111

```
110 Возвращает MI->getOperand(NCallArgsPos).getImm() + MetaEnd
```

<a id="sym-1921970"></a>

## llvm::StatepointOpers::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 114 · function

```
uint64_t llvm::StatepointOpers::getID() const
```

AST · строки 114–114

```
114 Возвращает MI->getOperand(IDPos).getImm()
```

<a id="sym-1921971"></a>

## llvm::StatepointOpers::getNumPatchBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 117 · function

```
uint32_t llvm::StatepointOpers::getNumPatchBytes() const
```

AST · строки 117–119

```
118 Возвращает MI->getOperand(NBytesPos).getImm()
```

<a id="sym-1921972"></a>

## llvm::StatepointOpers::getCallTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 122 · function

```
const MachineOperand & llvm::StatepointOpers::getCallTarget() const
```

Возвращает результат MI->getOperand с аргументами CallTargetPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–124

```
123 Возвращает MI->getOperand(CallTargetPos)
```

<a id="sym-1921973"></a>

## llvm::StackMaps::Location::Location

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 145 · function

```
llvm::StackMaps::Location::Location()
```

AST · строки 145–145

```
145 Инициализирует — : Type(Unprocessed), Size(0), Reg(0), Offset(0)
145 Пустое тело функции.
```

<a id="sym-1921974"></a>

## llvm::StackMaps::Location::Location

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 146 · function

```
llvm::StackMaps::Location::Location(LocationType Type,unsigned Size,unsigned Reg,int64_t Offset)
```

AST · строки 146–147

```
147 Инициализирует — : Type(Type), Size(Size), Reg(Reg), Offset(Offset)
147 Пустое тело функции.
```

<a id="sym-1921975"></a>

## llvm::StackMaps::LiveOutReg::LiveOutReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 155 · function

```
llvm::StackMaps::LiveOutReg::LiveOutReg()
```

AST · строки 155–155

```
155 Инициализирует — : Reg(0), DwarfRegNum(0), Size(0)
155 Пустое тело функции.
```

<a id="sym-1921976"></a>

## llvm::StackMaps::LiveOutReg::LiveOutReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 156 · function

```
llvm::StackMaps::LiveOutReg::LiveOutReg(unsigned short Reg,unsigned short DwarfRegNum,unsigned short Size)
```

AST · строки 156–158

```
158 Инициализирует — : Reg(Reg), DwarfRegNum(DwarfRegNum), Size(Size)
158 Пустое тело функции.
```

<a id="sym-1921977"></a>

## llvm::StackMaps::StackMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 166 · prototype

```
llvm::StackMaps::StackMaps(AsmPrinter & AP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1921978"></a>

## llvm::StackMaps::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 168 · function

```
void llvm::StackMaps::reset()
```

AST · строки 168–172

```
169 Вызывает CSInfos.clear()
170 Вызывает ConstPool.clear()
171 Вызывает FnStackSize.clear()
```

<a id="sym-1921979"></a>

## llvm::StackMaps::recordStackMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 177 · prototype

```
void llvm::StackMaps::recordStackMap(const MachineInstr & MI)
```

Комментарий исходника

```
\brief Generate a stackmap record for a stackmap instruction.

MI must be a raw STACKMAP, not a PATCHPOINT.
```

<a id="sym-1921980"></a>

## llvm::StackMaps::recordPatchPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 180 · prototype

```
void llvm::StackMaps::recordPatchPoint(const MachineInstr & MI)
```

Комментарий исходника

```
\brief Generate a stackmap record for a patchpoint instruction.
```

<a id="sym-1921981"></a>

## llvm::StackMaps::recordStatepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 183 · prototype

```
void llvm::StackMaps::recordStatepoint(const MachineInstr & MI)
```

Комментарий исходника

```
\brief Generate a stackmap record for a statepoint instruction.
```

<a id="sym-1921982"></a>

## llvm::StackMaps::serializeToStackMapSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 188 · prototype

```
void llvm::StackMaps::serializeToStackMapSection()
```

Комментарий исходника

```
If there is any stack map data, create a stack map section and serialize
the map info into it. This clears the stack map data structures
afterwards.
```

<a id="sym-1921983"></a>

## llvm::StackMaps::CallsiteInfo::CallsiteInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 202 · function

```
llvm::StackMaps::CallsiteInfo::CallsiteInfo()
```

AST · строки 202–202

```
202 Инициализирует — : CSOffsetExpr(nullptr), ID(0)
202 Пустое тело функции.
```

<a id="sym-1921984"></a>

## llvm::StackMaps::CallsiteInfo::CallsiteInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 203 · function

```
llvm::StackMaps::CallsiteInfo::CallsiteInfo(const MCExpr * CSOffsetExpr,uint64_t ID,LocationVec && Locations,LiveOutVec && LiveOuts)
```

AST · строки 203–206

```
205 Инициализирует — : CSOffsetExpr(CSOffsetExpr), ID(ID), Locations(std::move(Locations)), LiveOuts(std::move(LiveOuts))
206 Пустое тело функции.
```

<a id="sym-1921985"></a>

## llvm::StackMaps::parseOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 217 · prototype

```
MachineInstr::const_mop_iterator llvm::StackMaps::parseOperand(MachineInstr::const_mop_iterator MOI,MachineInstr::const_mop_iterator MOE,LocationVec & Locs,LiveOutVec & LiveOuts) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1921986"></a>

## llvm::StackMaps::createLiveOutReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 222 · prototype

```
LiveOutReg llvm::StackMaps::createLiveOutReg(unsigned Reg,const TargetRegisterInfo * TRI) const
```

Комментарий исходника

```
\brief Create a live-out register record for the given register @p Reg.
```

<a id="sym-1921987"></a>

## llvm::StackMaps::parseRegisterLiveOutMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 227 · prototype

```
LiveOutVec llvm::StackMaps::parseRegisterLiveOutMask(const uint32_t * Mask) const
```

Комментарий исходника

```
\brief Parse the register live-out mask and return a vector of live-out
registers that need to be recorded in the stackmap.
```

<a id="sym-1921988"></a>

## llvm::StackMaps::recordStackMapOpers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 234 · prototype

```
void llvm::StackMaps::recordStackMapOpers(const MachineInstr & MI,uint64_t ID,MachineInstr::const_mop_iterator MOI,MachineInstr::const_mop_iterator MOE,bool recordResult=false)
```

Комментарий исходника

```
This should be called by the MC lowering code _immediately_ before
lowering the MI to an MCInst. It records where the operands for the
instruction are stored, and outputs a label to record the offset of
the call from the start of the text section. In special cases (e.g. AnyReg
calling convention) the return register is also recorded if requested.
```

<a id="sym-1921989"></a>

## llvm::StackMaps::emitStackmapHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 240 · prototype

```
void llvm::StackMaps::emitStackmapHeader(MCStreamer & OS)
```

Комментарий исходника

```
\brief Emit the stackmap header.
```

<a id="sym-1921990"></a>

## llvm::StackMaps::emitFunctionFrameRecords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 243 · prototype

```
void llvm::StackMaps::emitFunctionFrameRecords(MCStreamer & OS)
```

Комментарий исходника

```
\brief Emit the function frame record for each function.
```

<a id="sym-1921991"></a>

## llvm::StackMaps::emitConstantPoolEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 246 · prototype

```
void llvm::StackMaps::emitConstantPoolEntries(MCStreamer & OS)
```

Комментарий исходника

```
\brief Emit the constant pool.
```

<a id="sym-1921992"></a>

## llvm::StackMaps::emitCallsiteEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 249 · prototype

```
void llvm::StackMaps::emitCallsiteEntries(MCStreamer & OS)
```

Комментарий исходника

```
\brief Emit the callsite info for each stackmap/patchpoint intrinsic call.
```

<a id="sym-1921993"></a>

## llvm::StackMaps::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 251 · prototype

```
void llvm::StackMaps::print(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 252](symbols-1922.md#sym-1921994)

<a id="sym-1921994"></a>

## llvm::StackMaps::debug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackMaps.h, строка 252 · function

```
void llvm::StackMaps::debug()
```

AST · строки 252–252

```
252 Вызывает print(dbgs())
```

<a id="sym-1921995"></a>

## llvm::StackProtector::InsertStackProtectors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 84 · prototype

```
bool llvm::StackProtector::InsertStackProtectors()
```

Комментарий исходника

```
InsertStackProtectors - Insert code into the prologue and epilogue of
the function.

- The prologue code loads and stores the stack guard onto the stack.
- The epilogue checks the value stored in the prologue against the
original value. It calls __stack_chk_fail if they differ.
```

<a id="sym-1921996"></a>

## llvm::StackProtector::CreateFailBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 88 · prototype

```
BasicBlock * llvm::StackProtector::CreateFailBB()
```

Комментарий исходника

```
CreateFailBB - Create a basic block to jump to when the stack protector
check fails.
```

<a id="sym-1921997"></a>

## llvm::StackProtector::ContainsProtectableArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 96 · prototype

```
bool llvm::StackProtector::ContainsProtectableArray(Type * Ty,bool & IsLarge,bool Strong=false,bool InStruct=false) const
```

Комментарий исходника

```
ContainsProtectableArray - Check whether the type either is an array or
contains an array of sufficient size so that we need stack protectors
for it.
\param [out] IsLarge is set to true if a protectable array is found and
it is "large" ( >= ssp-buffer-size).  In the case of a structure with
multiple arrays, this gets set if any of them is large.
```

<a id="sym-1921998"></a>

## llvm::StackProtector::HasAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 100 · prototype

```
bool llvm::StackProtector::HasAddressTaken(const Instruction * AI)
```

Комментарий исходника

```
\brief Check whether a stack allocation has its address taken.
```

<a id="sym-1921999"></a>

## llvm::StackProtector::RequiresStackProtector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 104 · prototype

```
bool llvm::StackProtector::RequiresStackProtector()
```

Комментарий исходника

```
RequiresStackProtector - Check whether or not this function needs a
stack protector based upon the stack protector level.
```

<a id="sym-1922000"></a>

## llvm::StackProtector::StackProtector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 108 · function

```
llvm::StackProtector::StackProtector()
```

AST · строки 108–111

```
109 Инициализирует — : FunctionPass(ID), TM(nullptr), TLI(nullptr), SSPBufferSize(0)
110 Вызывает initializeStackProtectorPass(*PassRegistry::getPassRegistry())
```

