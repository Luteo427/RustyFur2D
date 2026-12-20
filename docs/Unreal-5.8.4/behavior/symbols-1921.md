# Записи 1920001–1921000

[По модулям](README.md) · [Предыдущий том](symbols-1920.md) · [Следующий том](symbols-1922.md)

<a id="sym-1920001"></a>

## llvm::MachineRegionInfoPass::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 116 · prototype

```
void llvm::MachineRegionInfoPass::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920002"></a>

## llvm::RegionNodeBase::getNodeAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 123 · function

```
MachineBasicBlock * llvm::RegionNodeBase::getNodeAs() const
```

Границы Ctags · строки 123–126

```
124 Вызывает assert(!isSubRegion() && "This is not a MachineBasicBlock RegionNode!")
125 Возвращает getEntry()
```

<a id="sym-1920003"></a>

## llvm::RegionNodeBase::getNodeAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 130 · function

```
MachineRegion * llvm::RegionNodeBase::getNodeAs() const
```

Границы Ctags · строки 130–134

```
131 Вызывает assert(isSubRegion() && "This is not a subregion RegionNode!")
132 Объявляет — auto Unconst = const_cast<RegionNodeBase<RegionTraits<MachineFunction>>*>(this);
133 Возвращает reinterpret_cast<MachineRegion*>(Unconst)
```

<a id="sym-1920004"></a>

## llvm::RegionNodeGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 137 · prototype

```
llvm::RegionNodeGraphTraits(MachineRegionNode,MachineBasicBlock,MachineRegion)
```

[Одноимённые определения макроса](macros.md#macro-1758)

<a id="sym-1920005"></a>

## llvm::RegionNodeGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 138 · prototype

```
llvm::RegionNodeGraphTraits(const MachineRegionNode,MachineBasicBlock,MachineRegion)
```

[Одноимённые определения макроса](macros.md#macro-1758)

<a id="sym-1920006"></a>

## llvm::RegionGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 140 · prototype

```
llvm::RegionGraphTraits(MachineRegion,MachineRegionNode)
```

[Одноимённые определения макроса](macros.md#macro-1757)

<a id="sym-1920007"></a>

## llvm::RegionGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 141 · prototype

```
llvm::RegionGraphTraits(const MachineRegion,const MachineRegionNode)
```

[Одноимённые определения макроса](macros.md#macro-1757)

<a id="sym-1920008"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 148 · function

```
NodeType * llvm::GraphTraits::getEntryNode(MachineRegionInfo * RI)
```

AST · строки 148–150

```
149 Возвращает GraphTraits<FlatIt<MachineRegion*> >::getEntryNode(RI->getTopLevelRegion())
```

<a id="sym-1920009"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 151 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(MachineRegionInfo * RI)
```

AST · строки 151–153

```
152 Возвращает nodes_iterator::begin(getEntryNode(RI))
```

<a id="sym-1920010"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 154 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(MachineRegionInfo * RI)
```

AST · строки 154–156

```
155 Возвращает nodes_iterator::end(getEntryNode(RI))
```

<a id="sym-1920011"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 164 · function

```
NodeType * llvm::GraphTraits::getEntryNode(MachineRegionInfoPass * RI)
```

AST · строки 164–166

```
165 Возвращает GraphTraits<MachineRegionInfo*>::getEntryNode(&RI->getRegionInfo())
```

<a id="sym-1920012"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 167 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(MachineRegionInfoPass * RI)
```

AST · строки 167–169

```
168 Возвращает GraphTraits<MachineRegionInfo*>::nodes_begin(&RI->getRegionInfo())
```

<a id="sym-1920013"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 170 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(MachineRegionInfoPass * RI)
```

AST · строки 170–172

```
171 Возвращает GraphTraits<MachineRegionInfo*>::nodes_end(&RI->getRegionInfo())
```

<a id="sym-1920014"></a>

## llvm::MachineRegisterInfo::Delegate::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 35 · prototype

```
void llvm::MachineRegisterInfo::Delegate::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920015"></a>

## llvm::MachineRegisterInfo::Delegate::MRI_NoteNewVirtualRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 37 · prototype

```
void llvm::MachineRegisterInfo::Delegate::MRI_NoteNewVirtualRegister(unsigned Reg)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920016"></a>

## llvm::MachineRegisterInfo::Delegate::~Delegate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 39 · function

```
llvm::MachineRegisterInfo::Delegate::~Delegate()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1920017"></a>

## llvm::MachineRegisterInfo::getRegUseDefListHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 80 · function

```
MachineOperand * & llvm::MachineRegisterInfo::getRegUseDefListHead(unsigned RegNo)
```

Границы Ctags · строки 80–84

```
81 Если (TargetRegisterInfo::isVirtualRegister(RegNo))
82   Возвращает VRegInfo[RegNo].second
83 Возвращает PhysRegUseDefLists[RegNo]
```

<a id="sym-1920018"></a>

## llvm::MachineRegisterInfo::getRegUseDefListHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 86 · function

```
MachineOperand * llvm::MachineRegisterInfo::getRegUseDefListHead(unsigned RegNo) const
```

AST · строки 86–90

```
87 Если (TargetRegisterInfo::isVirtualRegister(RegNo))
88   Возвращает VRegInfo[RegNo].second
89 Возвращает PhysRegUseDefLists[RegNo]
```

<a id="sym-1920019"></a>

## llvm::MachineRegisterInfo::getNextOperandForReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 93 · function

```
MachineOperand * llvm::MachineRegisterInfo::getNextOperandForReg(const MachineOperand * MO)
```

AST · строки 93–96

```
94 Вызывает assert(MO && MO->isReg() && "This is not a register operand!")
95 Возвращает MO->Contents.Reg.Next
```

<a id="sym-1920020"></a>

## llvm::MachineRegisterInfo::MachineRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 126 · prototype

```
llvm::MachineRegisterInfo::MachineRegisterInfo(const MachineRegisterInfo &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1920021"></a>

## llvm::MachineRegisterInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 127 · prototype

```
void llvm::MachineRegisterInfo::operator =(const MachineRegisterInfo &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1920022"></a>

## llvm::MachineRegisterInfo::MachineRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 129 · prototype

```
llvm::MachineRegisterInfo::MachineRegisterInfo(const MachineFunction * MF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920023"></a>

## llvm::MachineRegisterInfo::getTargetRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 131 · function

```
const TargetRegisterInfo * llvm::MachineRegisterInfo::getTargetRegisterInfo() const
```

AST · строки 131–133

```
132 Возвращает MF->getSubtarget().getRegisterInfo()
```

<a id="sym-1920024"></a>

## llvm::MachineRegisterInfo::resetDelegate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 135 · function

```
void llvm::MachineRegisterInfo::resetDelegate(Delegate * delegate)
```

AST · строки 135–142

```
139 Вызывает assert(TheDelegate == delegate && "Only the current delegate can perform reset!")
141 Записывает в TheDelegate значение nullptr
```

<a id="sym-1920025"></a>

## llvm::MachineRegisterInfo::setDelegate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 144 · function

```
void llvm::MachineRegisterInfo::setDelegate(Delegate * delegate)
```

AST · строки 144–150

```
145 Вызывает assert(delegate && !TheDelegate && "Attempted to set delegate to null, or to change it without " "first resetting it!")
149 Записывает в TheDelegate значение delegate
```

<a id="sym-1920026"></a>

## llvm::MachineRegisterInfo::isSSA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 163 · function

```
bool llvm::MachineRegisterInfo::isSSA() const
```

AST · строки 163–163

```
163 Возвращает IsSSA
```

<a id="sym-1920027"></a>

## llvm::MachineRegisterInfo::leaveSSA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 166 · function

```
void llvm::MachineRegisterInfo::leaveSSA()
```

Выполняет присваивание IsSSA из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в IsSSA значение false
```

<a id="sym-1920028"></a>

## llvm::MachineRegisterInfo::tracksLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 176 · function

```
bool llvm::MachineRegisterInfo::tracksLiveness() const
```

AST · строки 176–176

```
176 Возвращает TracksLiveness
```

<a id="sym-1920029"></a>

## llvm::MachineRegisterInfo::invalidateLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 183 · function

```
void llvm::MachineRegisterInfo::invalidateLiveness()
```

Выполняет присваивание TracksLiveness из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в TracksLiveness значение false
```

<a id="sym-1920030"></a>

## llvm::MachineRegisterInfo::shouldTrackSubRegLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 187 · function

```
bool llvm::MachineRegisterInfo::shouldTrackSubRegLiveness(const TargetRegisterClass & RC) const
```

AST · строки 187–189

```
188 Возвращает subRegLivenessEnabled() && RC.HasDisjunctSubRegs
```

<a id="sym-1920031"></a>

## llvm::MachineRegisterInfo::shouldTrackSubRegLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 190 · function

```
bool llvm::MachineRegisterInfo::shouldTrackSubRegLiveness(unsigned VReg) const
```

AST · строки 190–193

```
191 Вызывает assert(TargetRegisterInfo::isVirtualRegister(VReg) && "Must pass a VReg")
192 Возвращает shouldTrackSubRegLiveness(*getRegClass(VReg))
```

<a id="sym-1920032"></a>

## llvm::MachineRegisterInfo::subRegLivenessEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 194 · function

```
bool llvm::MachineRegisterInfo::subRegLivenessEnabled() const
```

AST · строки 194–196

```
195 Возвращает TracksSubRegLiveness
```

<a id="sym-1920033"></a>

## llvm::MachineRegisterInfo::enableSubRegLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 198 · function

```
void llvm::MachineRegisterInfo::enableSubRegLiveness(bool Enable=true)
```

Выполняет присваивание TracksSubRegLiveness из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–200

```
199 Записывает в TracksSubRegLiveness значение Enable
```

<a id="sym-1920034"></a>

## llvm::MachineRegisterInfo::addRegOperandToUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 207 · prototype

```
void llvm::MachineRegisterInfo::addRegOperandToUseList(MachineOperand * MO)
```

Комментарий исходника

```
Strictly for use by MachineInstr.cpp.
```

<a id="sym-1920035"></a>

## llvm::MachineRegisterInfo::removeRegOperandFromUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 210 · prototype

```
void llvm::MachineRegisterInfo::removeRegOperandFromUseList(MachineOperand * MO)
```

Комментарий исходника

```
Strictly for use by MachineInstr.cpp.
```

<a id="sym-1920036"></a>

## llvm::MachineRegisterInfo::moveOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 213 · prototype

```
void llvm::MachineRegisterInfo::moveOperands(MachineOperand * Dst,MachineOperand * Src,unsigned NumOps)
```

Комментарий исходника

```
Strictly for use by MachineInstr.cpp.
```

<a id="sym-1920037"></a>

## llvm::MachineRegisterInfo::verifyUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 216 · prototype

```
void llvm::MachineRegisterInfo::verifyUseList(unsigned Reg) const
```

Комментарий исходника

```
Verify the sanity of the use list for Reg.
```

<a id="sym-1920038"></a>

## llvm::MachineRegisterInfo::verifyUseLists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 219 · prototype

```
void llvm::MachineRegisterInfo::verifyUseLists() const
```

Комментарий исходника

```
Verify the use list of all registers.
```

<a id="sym-1920039"></a>

## llvm::MachineRegisterInfo::reg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 243 · function

```
reg_iterator llvm::MachineRegisterInfo::reg_begin(unsigned RegNo) const
```

AST · строки 243–245

```
244 Возвращает reg_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920040"></a>

## llvm::MachineRegisterInfo::reg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 246 · function

```
reg_iterator llvm::MachineRegisterInfo::reg_end()
```

Возвращает результат reg_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает reg_iterator(nullptr)
```

<a id="sym-1920041"></a>

## llvm::MachineRegisterInfo::reg_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 248 · function

```
iterator_range<reg_iterator> llvm::MachineRegisterInfo::reg_operands(unsigned Reg) const
```

AST · строки 248–250

```
249 Возвращает iterator_range<reg_iterator>(reg_begin(Reg), reg_end())
```

<a id="sym-1920042"></a>

## llvm::MachineRegisterInfo::reg_instr_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 256 · function

```
reg_instr_iterator llvm::MachineRegisterInfo::reg_instr_begin(unsigned RegNo) const
```

AST · строки 256–258

```
257 Возвращает reg_instr_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920043"></a>

## llvm::MachineRegisterInfo::reg_instr_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 259 · function

```
reg_instr_iterator llvm::MachineRegisterInfo::reg_instr_end()
```

Возвращает результат reg_instr_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–261

```
260 Возвращает reg_instr_iterator(nullptr)
```

<a id="sym-1920044"></a>

## llvm::MachineRegisterInfo::reg_instructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 264 · function

```
iterator_range<reg_instr_iterator> llvm::MachineRegisterInfo::reg_instructions(unsigned Reg) const
```

AST · строки 264–267

```
265 Возвращает iterator_range<reg_instr_iterator>(reg_instr_begin(Reg), reg_instr_end())
```

<a id="sym-1920045"></a>

## llvm::MachineRegisterInfo::reg_bundle_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 273 · function

```
reg_bundle_iterator llvm::MachineRegisterInfo::reg_bundle_begin(unsigned RegNo) const
```

AST · строки 273–275

```
274 Возвращает reg_bundle_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920046"></a>

## llvm::MachineRegisterInfo::reg_bundle_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 276 · function

```
reg_bundle_iterator llvm::MachineRegisterInfo::reg_bundle_end()
```

Возвращает результат reg_bundle_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–278

```
277 Возвращает reg_bundle_iterator(nullptr)
```

<a id="sym-1920047"></a>

## llvm::MachineRegisterInfo::reg_bundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 280 · function

```
iterator_range<reg_bundle_iterator> llvm::MachineRegisterInfo::reg_bundles(unsigned Reg) const
```

AST · строки 280–283

```
281 Возвращает iterator_range<reg_bundle_iterator>(reg_bundle_begin(Reg), reg_bundle_end())
```

<a id="sym-1920048"></a>

## llvm::MachineRegisterInfo::reg_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 287 · function

```
bool llvm::MachineRegisterInfo::reg_empty(unsigned RegNo) const
```

AST · строки 287–287

```
287 Возвращает reg_begin(RegNo) == reg_end()
```

<a id="sym-1920049"></a>

## llvm::MachineRegisterInfo::reg_nodbg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 293 · function

```
reg_nodbg_iterator llvm::MachineRegisterInfo::reg_nodbg_begin(unsigned RegNo) const
```

AST · строки 293–295

```
294 Возвращает reg_nodbg_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920050"></a>

## llvm::MachineRegisterInfo::reg_nodbg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 296 · function

```
reg_nodbg_iterator llvm::MachineRegisterInfo::reg_nodbg_end()
```

Возвращает результат reg_nodbg_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–298

```
297 Возвращает reg_nodbg_iterator(nullptr)
```

<a id="sym-1920051"></a>

## llvm::MachineRegisterInfo::reg_nodbg_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 301 · function

```
iterator_range<reg_nodbg_iterator> llvm::MachineRegisterInfo::reg_nodbg_operands(unsigned Reg) const
```

AST · строки 301–304

```
302 Возвращает iterator_range<reg_nodbg_iterator>(reg_nodbg_begin(Reg), reg_nodbg_end())
```

<a id="sym-1920052"></a>

## llvm::MachineRegisterInfo::reg_instr_nodbg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 311 · function

```
reg_instr_nodbg_iterator llvm::MachineRegisterInfo::reg_instr_nodbg_begin(unsigned RegNo) const
```

AST · строки 311–313

```
312 Возвращает reg_instr_nodbg_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920053"></a>

## llvm::MachineRegisterInfo::reg_instr_nodbg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 314 · function

```
reg_instr_nodbg_iterator llvm::MachineRegisterInfo::reg_instr_nodbg_end()
```

Возвращает результат reg_instr_nodbg_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–316

```
315 Возвращает reg_instr_nodbg_iterator(nullptr)
```

<a id="sym-1920054"></a>

## llvm::MachineRegisterInfo::reg_nodbg_instructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 319 · function

```
iterator_range<reg_instr_nodbg_iterator> llvm::MachineRegisterInfo::reg_nodbg_instructions(unsigned Reg) const
```

AST · строки 319–322

```
320 Возвращает iterator_range<reg_instr_nodbg_iterator>(reg_instr_nodbg_begin(Reg), reg_instr_nodbg_end())
```

<a id="sym-1920055"></a>

## llvm::MachineRegisterInfo::reg_bundle_nodbg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 329 · function

```
reg_bundle_nodbg_iterator llvm::MachineRegisterInfo::reg_bundle_nodbg_begin(unsigned RegNo) const
```

AST · строки 329–331

```
330 Возвращает reg_bundle_nodbg_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920056"></a>

## llvm::MachineRegisterInfo::reg_bundle_nodbg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 332 · function

```
reg_bundle_nodbg_iterator llvm::MachineRegisterInfo::reg_bundle_nodbg_end()
```

Возвращает результат reg_bundle_nodbg_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–334

```
333 Возвращает reg_bundle_nodbg_iterator(nullptr)
```

<a id="sym-1920057"></a>

## llvm::MachineRegisterInfo::reg_nodbg_bundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 337 · function

```
iterator_range<reg_bundle_nodbg_iterator> llvm::MachineRegisterInfo::reg_nodbg_bundles(unsigned Reg) const
```

AST · строки 337–340

```
338 Возвращает iterator_range<reg_bundle_nodbg_iterator>(reg_bundle_nodbg_begin(Reg), reg_bundle_nodbg_end())
```

<a id="sym-1920058"></a>

## llvm::MachineRegisterInfo::reg_nodbg_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 344 · function

```
bool llvm::MachineRegisterInfo::reg_nodbg_empty(unsigned RegNo) const
```

AST · строки 344–346

```
345 Возвращает reg_nodbg_begin(RegNo) == reg_nodbg_end()
```

<a id="sym-1920059"></a>

## llvm::MachineRegisterInfo::def_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 351 · function

```
def_iterator llvm::MachineRegisterInfo::def_begin(unsigned RegNo) const
```

AST · строки 351–353

```
352 Возвращает def_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920060"></a>

## llvm::MachineRegisterInfo::def_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 354 · function

```
def_iterator llvm::MachineRegisterInfo::def_end()
```

Возвращает результат def_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает def_iterator(nullptr)
```

<a id="sym-1920061"></a>

## llvm::MachineRegisterInfo::def_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 356 · function

```
iterator_range<def_iterator> llvm::MachineRegisterInfo::def_operands(unsigned Reg) const
```

AST · строки 356–358

```
357 Возвращает iterator_range<def_iterator>(def_begin(Reg), def_end())
```

<a id="sym-1920062"></a>

## llvm::MachineRegisterInfo::def_instr_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 364 · function

```
def_instr_iterator llvm::MachineRegisterInfo::def_instr_begin(unsigned RegNo) const
```

AST · строки 364–366

```
365 Возвращает def_instr_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920063"></a>

## llvm::MachineRegisterInfo::def_instr_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 367 · function

```
def_instr_iterator llvm::MachineRegisterInfo::def_instr_end()
```

Возвращает результат def_instr_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–369

```
368 Возвращает def_instr_iterator(nullptr)
```

<a id="sym-1920064"></a>

## llvm::MachineRegisterInfo::def_instructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 372 · function

```
iterator_range<def_instr_iterator> llvm::MachineRegisterInfo::def_instructions(unsigned Reg) const
```

AST · строки 372–375

```
373 Возвращает iterator_range<def_instr_iterator>(def_instr_begin(Reg), def_instr_end())
```

<a id="sym-1920065"></a>

## llvm::MachineRegisterInfo::def_bundle_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 381 · function

```
def_bundle_iterator llvm::MachineRegisterInfo::def_bundle_begin(unsigned RegNo) const
```

AST · строки 381–383

```
382 Возвращает def_bundle_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920066"></a>

## llvm::MachineRegisterInfo::def_bundle_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 384 · function

```
def_bundle_iterator llvm::MachineRegisterInfo::def_bundle_end()
```

Возвращает результат def_bundle_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–386

```
385 Возвращает def_bundle_iterator(nullptr)
```

<a id="sym-1920067"></a>

## llvm::MachineRegisterInfo::def_bundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 388 · function

```
iterator_range<def_bundle_iterator> llvm::MachineRegisterInfo::def_bundles(unsigned Reg) const
```

AST · строки 388–391

```
389 Возвращает iterator_range<def_bundle_iterator>(def_bundle_begin(Reg), def_bundle_end())
```

<a id="sym-1920068"></a>

## llvm::MachineRegisterInfo::def_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 395 · function

```
bool llvm::MachineRegisterInfo::def_empty(unsigned RegNo) const
```

AST · строки 395–395

```
395 Возвращает def_begin(RegNo) == def_end()
```

<a id="sym-1920069"></a>

## llvm::MachineRegisterInfo::hasOneDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 399 · function

```
bool llvm::MachineRegisterInfo::hasOneDef(unsigned RegNo) const
```

AST · строки 399–404

```
400 Объявляет — def_iterator DI = def_begin(RegNo);
401 Если (DI == def_end())
402   Возвращает false
403 Возвращает ++DI == def_end()
```

<a id="sym-1920070"></a>

## llvm::MachineRegisterInfo::use_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 409 · function

```
use_iterator llvm::MachineRegisterInfo::use_begin(unsigned RegNo) const
```

AST · строки 409–411

```
410 Возвращает use_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920071"></a>

## llvm::MachineRegisterInfo::use_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 412 · function

```
use_iterator llvm::MachineRegisterInfo::use_end()
```

Возвращает результат use_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает use_iterator(nullptr)
```

<a id="sym-1920072"></a>

## llvm::MachineRegisterInfo::use_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 414 · function

```
iterator_range<use_iterator> llvm::MachineRegisterInfo::use_operands(unsigned Reg) const
```

AST · строки 414–416

```
415 Возвращает iterator_range<use_iterator>(use_begin(Reg), use_end())
```

<a id="sym-1920073"></a>

## llvm::MachineRegisterInfo::use_instr_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 422 · function

```
use_instr_iterator llvm::MachineRegisterInfo::use_instr_begin(unsigned RegNo) const
```

AST · строки 422–424

```
423 Возвращает use_instr_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920074"></a>

## llvm::MachineRegisterInfo::use_instr_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 425 · function

```
use_instr_iterator llvm::MachineRegisterInfo::use_instr_end()
```

Возвращает результат use_instr_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–427

```
426 Возвращает use_instr_iterator(nullptr)
```

<a id="sym-1920075"></a>

## llvm::MachineRegisterInfo::use_instructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 430 · function

```
iterator_range<use_instr_iterator> llvm::MachineRegisterInfo::use_instructions(unsigned Reg) const
```

AST · строки 430–433

```
431 Возвращает iterator_range<use_instr_iterator>(use_instr_begin(Reg), use_instr_end())
```

<a id="sym-1920076"></a>

## llvm::MachineRegisterInfo::use_bundle_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 439 · function

```
use_bundle_iterator llvm::MachineRegisterInfo::use_bundle_begin(unsigned RegNo) const
```

AST · строки 439–441

```
440 Возвращает use_bundle_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920077"></a>

## llvm::MachineRegisterInfo::use_bundle_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 442 · function

```
use_bundle_iterator llvm::MachineRegisterInfo::use_bundle_end()
```

Возвращает результат use_bundle_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–444

```
443 Возвращает use_bundle_iterator(nullptr)
```

<a id="sym-1920078"></a>

## llvm::MachineRegisterInfo::use_bundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 446 · function

```
iterator_range<use_bundle_iterator> llvm::MachineRegisterInfo::use_bundles(unsigned Reg) const
```

AST · строки 446–449

```
447 Возвращает iterator_range<use_bundle_iterator>(use_bundle_begin(Reg), use_bundle_end())
```

<a id="sym-1920079"></a>

## llvm::MachineRegisterInfo::use_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 453 · function

```
bool llvm::MachineRegisterInfo::use_empty(unsigned RegNo) const
```

AST · строки 453–453

```
453 Возвращает use_begin(RegNo) == use_end()
```

<a id="sym-1920080"></a>

## llvm::MachineRegisterInfo::hasOneUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 457 · function

```
bool llvm::MachineRegisterInfo::hasOneUse(unsigned RegNo) const
```

AST · строки 457–462

```
458 Объявляет — use_iterator UI = use_begin(RegNo);
459 Если (UI == use_end())
460   Возвращает false
461 Возвращает ++UI == use_end()
```

<a id="sym-1920081"></a>

## llvm::MachineRegisterInfo::use_nodbg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 468 · function

```
use_nodbg_iterator llvm::MachineRegisterInfo::use_nodbg_begin(unsigned RegNo) const
```

AST · строки 468–470

```
469 Возвращает use_nodbg_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920082"></a>

## llvm::MachineRegisterInfo::use_nodbg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 471 · function

```
use_nodbg_iterator llvm::MachineRegisterInfo::use_nodbg_end()
```

Возвращает результат use_nodbg_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–473

```
472 Возвращает use_nodbg_iterator(nullptr)
```

<a id="sym-1920083"></a>

## llvm::MachineRegisterInfo::use_nodbg_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 476 · function

```
iterator_range<use_nodbg_iterator> llvm::MachineRegisterInfo::use_nodbg_operands(unsigned Reg) const
```

AST · строки 476–479

```
477 Возвращает iterator_range<use_nodbg_iterator>(use_nodbg_begin(Reg), use_nodbg_end())
```

<a id="sym-1920084"></a>

## llvm::MachineRegisterInfo::use_instr_nodbg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 486 · function

```
use_instr_nodbg_iterator llvm::MachineRegisterInfo::use_instr_nodbg_begin(unsigned RegNo) const
```

AST · строки 486–488

```
487 Возвращает use_instr_nodbg_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920085"></a>

## llvm::MachineRegisterInfo::use_instr_nodbg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 489 · function

```
use_instr_nodbg_iterator llvm::MachineRegisterInfo::use_instr_nodbg_end()
```

Возвращает результат use_instr_nodbg_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–491

```
490 Возвращает use_instr_nodbg_iterator(nullptr)
```

<a id="sym-1920086"></a>

## llvm::MachineRegisterInfo::use_nodbg_instructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 494 · function

```
iterator_range<use_instr_nodbg_iterator> llvm::MachineRegisterInfo::use_nodbg_instructions(unsigned Reg) const
```

AST · строки 494–497

```
495 Возвращает iterator_range<use_instr_nodbg_iterator>(use_instr_nodbg_begin(Reg), use_instr_nodbg_end())
```

<a id="sym-1920087"></a>

## llvm::MachineRegisterInfo::use_bundle_nodbg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 504 · function

```
use_bundle_nodbg_iterator llvm::MachineRegisterInfo::use_bundle_nodbg_begin(unsigned RegNo) const
```

AST · строки 504–506

```
505 Возвращает use_bundle_nodbg_iterator(getRegUseDefListHead(RegNo))
```

<a id="sym-1920088"></a>

## llvm::MachineRegisterInfo::use_bundle_nodbg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 507 · function

```
use_bundle_nodbg_iterator llvm::MachineRegisterInfo::use_bundle_nodbg_end()
```

Возвращает результат use_bundle_nodbg_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–509

```
508 Возвращает use_bundle_nodbg_iterator(nullptr)
```

<a id="sym-1920089"></a>

## llvm::MachineRegisterInfo::use_nodbg_bundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 512 · function

```
iterator_range<use_bundle_nodbg_iterator> llvm::MachineRegisterInfo::use_nodbg_bundles(unsigned Reg) const
```

AST · строки 512–515

```
513 Возвращает iterator_range<use_bundle_nodbg_iterator>(use_bundle_nodbg_begin(Reg), use_bundle_nodbg_end())
```

<a id="sym-1920090"></a>

## llvm::MachineRegisterInfo::use_nodbg_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 519 · function

```
bool llvm::MachineRegisterInfo::use_nodbg_empty(unsigned RegNo) const
```

AST · строки 519–521

```
520 Возвращает use_nodbg_begin(RegNo) == use_nodbg_end()
```

<a id="sym-1920091"></a>

## llvm::MachineRegisterInfo::hasOneNonDBGUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 525 · prototype

```
bool llvm::MachineRegisterInfo::hasOneNonDBGUse(unsigned RegNo) const
```

Комментарий исходника

```
hasOneNonDBGUse - Return true if there is exactly one non-Debug
instruction using the specified register.
```

<a id="sym-1920092"></a>

## llvm::MachineRegisterInfo::replaceRegWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 542 · prototype

```
void llvm::MachineRegisterInfo::replaceRegWith(unsigned FromReg,unsigned ToReg)
```

Комментарий исходника

```
replaceRegWith - Replace all instances of FromReg with ToReg in the
machine function.  This is like llvm-level X->replaceAllUsesWith(Y),
except that it also changes any definitions of the register as well.

Note that it is usually necessary to first constrain ToReg's register
class to match the FromReg constraints using:

constrainRegClass(ToReg, getRegClass(FromReg))

That function will return NULL if the virtual registers have incompatible
constraints.

Note that if ToReg is a physical register the function will replace and
apply sub registers to ToReg in order to obtain a final/proper physical
register.
```

<a id="sym-1920093"></a>

## llvm::MachineRegisterInfo::getVRegDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 547 · prototype

```
MachineInstr * llvm::MachineRegisterInfo::getVRegDef(unsigned Reg) const
```

Комментарий исходника

```
getVRegDef - Return the machine instr that defines the specified virtual
register or null if none is found.  This assumes that the code is in SSA
form, so there should only be one definition.
```

<a id="sym-1920094"></a>

## llvm::MachineRegisterInfo::getUniqueVRegDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 552 · prototype

```
MachineInstr * llvm::MachineRegisterInfo::getUniqueVRegDef(unsigned Reg) const
```

Комментарий исходника

```
getUniqueVRegDef - Return the unique machine instr that defines the
specified virtual register or null if none is found.  If there are
multiple definitions or no definition, return null.
```

<a id="sym-1920095"></a>

## llvm::MachineRegisterInfo::clearKillFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 558 · prototype

```
void llvm::MachineRegisterInfo::clearKillFlags(unsigned Reg) const
```

Комментарий исходника

```
clearKillFlags - Iterate over all the uses of the given register and
clear the kill flag from the MachineOperand. This function is used by
optimization passes which extend register lifetimes and need only
preserve conservative kill flag information.
```

<a id="sym-1920096"></a>

## llvm::MachineRegisterInfo::dumpUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 561 · prototype

```
void llvm::MachineRegisterInfo::dumpUses(unsigned RegNo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920097"></a>

## llvm::MachineRegisterInfo::isConstantPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 567 · prototype

```
bool llvm::MachineRegisterInfo::isConstantPhysReg(unsigned PhysReg,const MachineFunction & MF) const
```

Комментарий исходника

```
isConstantPhysReg - Returns true if PhysReg is unallocatable and constant
throughout the function.  It is safe to move instructions that read such
a physreg.
```

<a id="sym-1920098"></a>

## llvm::MachineRegisterInfo::getPressureSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 572 · prototype

```
PSetIterator llvm::MachineRegisterInfo::getPressureSets(unsigned RegUnit) const
```

[Разбор связанной реализации](symbols-1921.md#sym-1920158)

Комментарий исходника

```
Get an iterator over the pressure sets affected by the given physical or
virtual register. If RegUnit is physical, it must be a register unit (from
MCRegUnitIterator).
```

<a id="sym-1920099"></a>

## llvm::MachineRegisterInfo::getRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 580 · function

```
const TargetRegisterClass * llvm::MachineRegisterInfo::getRegClass(unsigned Reg) const
```

AST · строки 580–582

```
581 Возвращает VRegInfo[Reg].first
```

<a id="sym-1920100"></a>

## llvm::MachineRegisterInfo::setRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 586 · prototype

```
void llvm::MachineRegisterInfo::setRegClass(unsigned Reg,const TargetRegisterClass * RC)
```

Комментарий исходника

```
setRegClass - Set the register class of the specified virtual register.
```

<a id="sym-1920101"></a>

## llvm::MachineRegisterInfo::constrainRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 595 · prototype

```
const TargetRegisterClass * llvm::MachineRegisterInfo::constrainRegClass(unsigned Reg,const TargetRegisterClass * RC,unsigned MinNumRegs=0)
```

Комментарий исходника

```
constrainRegClass - Constrain the register class of the specified virtual
register to be a common subclass of RC and the current register class,
but only if the new class has at least MinNumRegs registers.  Return the
new register class, or NULL if no such class exists.
This should only be used when the constraint is known to be trivial, like
GR32 -> GR32_NOSP. Beware of increasing register pressure.
```

<a id="sym-1920102"></a>

## llvm::MachineRegisterInfo::recomputeRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 607 · prototype

```
bool llvm::MachineRegisterInfo::recomputeRegClass(unsigned Reg)
```

Комментарий исходника

```
recomputeRegClass - Try to find a legal super-class of Reg's register
class that still satisfies the constraints from the instructions using
Reg.  Returns true if Reg was upgraded.

This method can be used after constraints have been removed from a
virtual register, for example after removing instructions or splitting
the live range.
```

<a id="sym-1920103"></a>

## llvm::MachineRegisterInfo::createVirtualRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 612 · prototype

```
unsigned llvm::MachineRegisterInfo::createVirtualRegister(const TargetRegisterClass * RegClass)
```

Комментарий исходника

```
createVirtualRegister - Create and return a new virtual register in the
function with the specified register class.
```

<a id="sym-1920104"></a>

## llvm::MachineRegisterInfo::getNumVirtRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 616 · function

```
unsigned llvm::MachineRegisterInfo::getNumVirtRegs() const
```

Возвращает результат VRegInfo.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–616

```
616 Возвращает VRegInfo.size()
```

<a id="sym-1920105"></a>

## llvm::MachineRegisterInfo::clearVirtRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 619 · prototype

```
void llvm::MachineRegisterInfo::clearVirtRegs()
```

Комментарий исходника

```
clearVirtRegs - Remove all virtual registers (after physreg assignment).
```

<a id="sym-1920106"></a>

## llvm::MachineRegisterInfo::setRegAllocationHint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 623 · function

```
void llvm::MachineRegisterInfo::setRegAllocationHint(unsigned VReg,unsigned Type,unsigned PrefReg)
```

AST · строки 623–627

```
624 Вызывает assert(TargetRegisterInfo::isVirtualRegister(VReg))
625 Записывает в RegAllocHints[VReg].first значение Type
626 Записывает в RegAllocHints[VReg].second значение PrefReg
```

<a id="sym-1920107"></a>

## llvm::MachineRegisterInfo::getRegAllocationHint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 632 · function

```
std::pair<unsigned,unsigned> llvm::MachineRegisterInfo::getRegAllocationHint(unsigned VReg) const
```

AST · строки 632–635

```
633 Вызывает assert(TargetRegisterInfo::isVirtualRegister(VReg))
634 Возвращает RegAllocHints[VReg]
```

<a id="sym-1920108"></a>

## llvm::MachineRegisterInfo::getSimpleHint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 639 · function

```
unsigned llvm::MachineRegisterInfo::getSimpleHint(unsigned VReg) const
```

AST · строки 639–643

```
640 Вызывает assert(TargetRegisterInfo::isVirtualRegister(VReg))
641 Объявляет — std::pair<unsigned, unsigned> Hint = getRegAllocationHint(VReg);
642 Возвращает Hint.first ? 0 : Hint.second
```

<a id="sym-1920109"></a>

## llvm::MachineRegisterInfo::markUsesInDebugValueAsUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 648 · prototype

```
void llvm::MachineRegisterInfo::markUsesInDebugValueAsUndef(unsigned Reg) const
```

Комментарий исходника

```
markUsesInDebugValueAsUndef - Mark every DBG_VALUE referencing the
specified register as undefined which causes the DBG_VALUE to be
deleted during LiveDebugVariables analysis.
```

<a id="sym-1920110"></a>

## llvm::MachineRegisterInfo::isPhysRegModified

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 654 · prototype

```
bool llvm::MachineRegisterInfo::isPhysRegModified(unsigned PhysReg) const
```

Комментарий исходника

```
Return true if the specified register is modified in this function.
This checks that no defining machine operands exist for the register or
any of its aliases. Definitions found on functions marked noreturn are
ignored.
```

<a id="sym-1920111"></a>

## llvm::MachineRegisterInfo::isPhysRegUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 665 · function

```
bool llvm::MachineRegisterInfo::isPhysRegUsed(unsigned Reg) const
```

AST · строки 665–673

```
666 Если (UsedPhysRegMask.test(Reg))
667   Возвращает true
668 Цикл — for (MCRegUnitIterator Units(Reg, getTargetRegisterInfo()); Units.isValid(); ++Units)
670   Если (UsedRegUnits.test(*Units))
671     Возвращает true
672 Возвращает false
```

<a id="sym-1920112"></a>

## llvm::MachineRegisterInfo::setRegUnitUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 677 · function

```
void llvm::MachineRegisterInfo::setRegUnitUsed(unsigned RegUnit)
```

Передаёт управление UsedRegUnits.set с аргументами RegUnit. Сам вызов записан как отдельная инструкция.

AST · строки 677–679

```
678 Вызывает UsedRegUnits.set(RegUnit)
```

<a id="sym-1920113"></a>

## llvm::MachineRegisterInfo::setPhysRegUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 683 · function

```
void llvm::MachineRegisterInfo::setPhysRegUsed(unsigned Reg)
```

AST · строки 683–687

```
684 Цикл — for (MCRegUnitIterator Units(Reg, getTargetRegisterInfo()); Units.isValid(); ++Units)
686   Вызывает UsedRegUnits.set(*Units)
```

<a id="sym-1920114"></a>

## llvm::MachineRegisterInfo::addPhysRegsUsedFromRegMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 691 · function

```
void llvm::MachineRegisterInfo::addPhysRegsUsedFromRegMask(const uint32_t * RegMask)
```

Передаёт управление UsedPhysRegMask.setBitsNotInMask с аргументами RegMask. Сам вызов записан как отдельная инструкция.

AST · строки 691–693

```
692 Вызывает UsedPhysRegMask.setBitsNotInMask(RegMask)
```

<a id="sym-1920115"></a>

## llvm::MachineRegisterInfo::setPhysRegUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 697 · function

```
void llvm::MachineRegisterInfo::setPhysRegUnused(unsigned Reg)
```

AST · строки 697–702

```
698 Вызывает UsedPhysRegMask.reset(Reg)
699 Цикл — for (MCRegUnitIterator Units(Reg, getTargetRegisterInfo()); Units.isValid(); ++Units)
701   Вызывает UsedRegUnits.reset(*Units)
```

<a id="sym-1920116"></a>

## llvm::MachineRegisterInfo::freezeReservedRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 719 · prototype

```
void llvm::MachineRegisterInfo::freezeReservedRegs(const MachineFunction &)
```

Комментарий исходника

```
freezeReservedRegs - Called by the register allocator to freeze the set
of reserved registers before allocation begins.
```

<a id="sym-1920117"></a>

## llvm::MachineRegisterInfo::reservedRegsFrozen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 723 · function

```
bool llvm::MachineRegisterInfo::reservedRegsFrozen() const
```

AST · строки 723–725

```
724 Возвращает !ReservedRegs.empty()
```

<a id="sym-1920118"></a>

## llvm::MachineRegisterInfo::canReserveReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 730 · function

```
bool llvm::MachineRegisterInfo::canReserveReg(unsigned PhysReg) const
```

AST · строки 730–732

```
731 Возвращает !reservedRegsFrozen() || ReservedRegs.test(PhysReg)
```

<a id="sym-1920119"></a>

## llvm::MachineRegisterInfo::getReservedRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 737 · function

```
const BitVector & llvm::MachineRegisterInfo::getReservedRegs() const
```

Границы Ctags · строки 737–742

```
738 Вызывает assert(reservedRegsFrozen() && "Reserved registers haven't been frozen yet. " "Use TRI::getReservedRegs().")
741 Возвращает ReservedRegs
```

<a id="sym-1920120"></a>

## llvm::MachineRegisterInfo::isReserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 749 · function

```
bool llvm::MachineRegisterInfo::isReserved(unsigned PhysReg) const
```

AST · строки 749–751

```
750 Возвращает getReservedRegs().test(PhysReg)
```

<a id="sym-1920121"></a>

## llvm::MachineRegisterInfo::isAllocatable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 759 · function

```
bool llvm::MachineRegisterInfo::isAllocatable(unsigned PhysReg) const
```

AST · строки 759–762

```
760 Возвращает getTargetRegisterInfo()->isInAllocatableClass(PhysReg) && !isReserved(PhysReg)
```

<a id="sym-1920122"></a>

## llvm::MachineRegisterInfo::addLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 770 · function

```
void llvm::MachineRegisterInfo::addLiveIn(unsigned Reg,unsigned vreg=0)
```

AST · строки 770–772

```
771 Вызывает LiveIns.push_back(std::make_pair(Reg, vreg))
```

<a id="sym-1920123"></a>

## llvm::MachineRegisterInfo::livein_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 778 · function

```
livein_iterator llvm::MachineRegisterInfo::livein_begin() const
```

Возвращает результат LiveIns.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–778

```
778 Возвращает LiveIns.begin()
```

<a id="sym-1920124"></a>

## llvm::MachineRegisterInfo::livein_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 779 · function

```
livein_iterator llvm::MachineRegisterInfo::livein_end() const
```

Возвращает результат LiveIns.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–779

```
779 Возвращает LiveIns.end()
```

<a id="sym-1920125"></a>

## llvm::MachineRegisterInfo::livein_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 780 · function

```
bool llvm::MachineRegisterInfo::livein_empty() const
```

Возвращает результат LiveIns.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–780

```
780 Возвращает LiveIns.empty()
```

<a id="sym-1920126"></a>

## llvm::MachineRegisterInfo::isLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 782 · prototype

```
bool llvm::MachineRegisterInfo::isLiveIn(unsigned Reg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920127"></a>

## llvm::MachineRegisterInfo::getLiveInPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 786 · prototype

```
unsigned llvm::MachineRegisterInfo::getLiveInPhysReg(unsigned VReg) const
```

Комментарий исходника

```
getLiveInPhysReg - If VReg is a live-in virtual register, return the
corresponding live-in physical register.
```

<a id="sym-1920128"></a>

## llvm::MachineRegisterInfo::getLiveInVirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 790 · prototype

```
unsigned llvm::MachineRegisterInfo::getLiveInVirtReg(unsigned PReg) const
```

Комментарий исходника

```
getLiveInVirtReg - If PReg is a live-in physical register, return the
corresponding live-in physical register.
```

<a id="sym-1920129"></a>

## llvm::MachineRegisterInfo::EmitLiveInCopies

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 794 · prototype

```
void llvm::MachineRegisterInfo::EmitLiveInCopies(MachineBasicBlock * EntryMBB,const TargetRegisterInfo & TRI,const TargetInstrInfo & TII)
```

Комментарий исходника

```
EmitLiveInCopies - Emit copies to initialize livein virtual registers
into the given entry block.
```

<a id="sym-1920130"></a>

## llvm::MachineRegisterInfo::getMaxLaneMaskForVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 800 · prototype

```
unsigned llvm::MachineRegisterInfo::getMaxLaneMaskForVReg(unsigned Reg) const
```

Комментарий исходника

```
Returns a mask covering all bits that can appear in lane masks of
subregisters of the virtual register @p Reg.
```

<a id="sym-1920131"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::defusechain_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 821 · function

```
llvm::MachineRegisterInfo::defusechain_iterator::defusechain_iterator(MachineOperand * op)
```

AST · строки 821–830

```
821 Инициализирует — : Op(op)
824 Если (op)
825   Если ((!ReturnUses && op->isUse()) || (!ReturnDefs && op->isDef()) || (SkipDebug && op->isDebug()))
828     Вызывает advance()
```

<a id="sym-1920132"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 833 · function

```
void llvm::MachineRegisterInfo::defusechain_iterator::advance()
```

AST · строки 833–851

```
834 Вызывает assert(Op && "Cannot increment end iterator!")
835 Записывает в Op значение getNextOperandForReg(Op)
838 Если (!ReturnUses)
839   Если (Op)
840     Если (Op->isUse())
841       Записывает в Op значение nullptr
842     Иначе
843       Вызывает assert(!Op->isDebug() && "Can't have debug defs")
845 Иначе
847   Цикл с условием — while (Op && ((!ReturnDefs && Op->isDef()) || (SkipDebug && Op->isDebug())))
849     Записывает в Op значение getNextOperandForReg(Op)
```

<a id="sym-1920133"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::defusechain_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 853 · function

```
llvm::MachineRegisterInfo::defusechain_iterator::defusechain_iterator()
```

AST · строки 853–853

```
853 Инициализирует — : Op(nullptr)
853 Пустое тело функции.
```

<a id="sym-1920134"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 855 · function

```
bool llvm::MachineRegisterInfo::defusechain_iterator::operator ==(const defusechain_iterator & x) const
```

Результат определяет оператор == для левого операнда Op и правого операнда x.Op.

AST · строки 855–857

```
856 Возвращает Op == x.Op
```

<a id="sym-1920135"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 858 · function

```
bool llvm::MachineRegisterInfo::defusechain_iterator::operator !=(const defusechain_iterator & x) const
```

AST · строки 858–860

```
859 Возвращает !operator==(x)
```

<a id="sym-1920136"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::atEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 863 · function

```
bool llvm::MachineRegisterInfo::defusechain_iterator::atEnd() const
```

Результат определяет оператор == для левого операнда Op и правого операнда nullptr.

AST · строки 863–863

```
863 Возвращает Op == nullptr
```

<a id="sym-1920137"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 866 · function

```
defusechain_iterator & llvm::MachineRegisterInfo::defusechain_iterator::operator ++()
```

Границы Ctags · строки 866–883

```
867 Вызывает assert(Op && "Cannot increment end iterator!")
868 Если (ByOperand)
869   Вызывает advance()
870 Иначе
870   Если (ByInstr)
871     Объявляет — MachineInstr *P = Op->getParent();
872     Тело цикла — do
873       Вызывает advance()
872     Условие продолжения — (Op && Op->getParent() == P)
875   Иначе
875     Если (ByBundle)
876       Объявляет — MachineInstr *P = getBundleStart(Op->getParent());
877       Тело цикла — do
878         Вызывает advance()
877       Условие продолжения — (Op && getBundleStart(Op->getParent()) == P)
882 Возвращает *this
```

<a id="sym-1920138"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 884 · function

```
defusechain_iterator llvm::MachineRegisterInfo::defusechain_iterator::operator ++(int)
```

AST · строки 884–886

```
885 Объявляет — defusechain_iterator tmp = *this;
885 Операция — ++*this
885 Возвращает tmp
```

<a id="sym-1920139"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::getOperandNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 890 · function

```
unsigned llvm::MachineRegisterInfo::defusechain_iterator::getOperandNo() const
```

AST · строки 890–893

```
891 Вызывает assert(Op && "Cannot dereference end iterator!")
892 Возвращает Op - &Op->getParent()->getOperand(0)
```

<a id="sym-1920140"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 896 · function

```
MachineOperand & llvm::MachineRegisterInfo::defusechain_iterator::operator *() const
```

Границы Ctags · строки 896–899

```
897 Вызывает assert(Op && "Cannot dereference end iterator!")
898 Возвращает *Op
```

<a id="sym-1920141"></a>

## llvm::MachineRegisterInfo::defusechain_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 901 · function

```
MachineOperand * llvm::MachineRegisterInfo::defusechain_iterator::operator ->() const
```

AST · строки 901–904

```
902 Вызывает assert(Op && "Cannot dereference end iterator!")
903 Возвращает Op
```

<a id="sym-1920142"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::defusechain_instr_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 926 · function

```
llvm::MachineRegisterInfo::defusechain_instr_iterator::defusechain_instr_iterator(MachineOperand * op)
```

AST · строки 926–935

```
926 Инициализирует — : Op(op)
929 Если (op)
930   Если ((!ReturnUses && op->isUse()) || (!ReturnDefs && op->isDef()) || (SkipDebug && op->isDebug()))
933     Вызывает advance()
```

<a id="sym-1920143"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 938 · function

```
void llvm::MachineRegisterInfo::defusechain_instr_iterator::advance()
```

AST · строки 938–956

```
939 Вызывает assert(Op && "Cannot increment end iterator!")
940 Записывает в Op значение getNextOperandForReg(Op)
943 Если (!ReturnUses)
944   Если (Op)
945     Если (Op->isUse())
946       Записывает в Op значение nullptr
947     Иначе
948       Вызывает assert(!Op->isDebug() && "Can't have debug defs")
950 Иначе
952   Цикл с условием — while (Op && ((!ReturnDefs && Op->isDef()) || (SkipDebug && Op->isDebug())))
954     Записывает в Op значение getNextOperandForReg(Op)
```

<a id="sym-1920144"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::defusechain_instr_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 958 · function

```
llvm::MachineRegisterInfo::defusechain_instr_iterator::defusechain_instr_iterator()
```

AST · строки 958–958

```
958 Инициализирует — : Op(nullptr)
958 Пустое тело функции.
```

<a id="sym-1920145"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 960 · function

```
bool llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ==(const defusechain_instr_iterator & x) const
```

Результат определяет оператор == для левого операнда Op и правого операнда x.Op.

AST · строки 960–962

```
961 Возвращает Op == x.Op
```

<a id="sym-1920146"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 963 · function

```
bool llvm::MachineRegisterInfo::defusechain_instr_iterator::operator !=(const defusechain_instr_iterator & x) const
```

AST · строки 963–965

```
964 Возвращает !operator==(x)
```

<a id="sym-1920147"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::atEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 968 · function

```
bool llvm::MachineRegisterInfo::defusechain_instr_iterator::atEnd() const
```

Результат определяет оператор == для левого операнда Op и правого операнда nullptr.

AST · строки 968–968

```
968 Возвращает Op == nullptr
```

<a id="sym-1920148"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 971 · function

```
defusechain_instr_iterator & llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ++()
```

Границы Ctags · строки 971–988

```
972 Вызывает assert(Op && "Cannot increment end iterator!")
973 Если (ByOperand)
974   Вызывает advance()
975 Иначе
975   Если (ByInstr)
976     Объявляет — MachineInstr *P = Op->getParent();
977     Тело цикла — do
978       Вызывает advance()
977     Условие продолжения — (Op && Op->getParent() == P)
980   Иначе
980     Если (ByBundle)
981       Объявляет — MachineInstr *P = getBundleStart(Op->getParent());
982       Тело цикла — do
983         Вызывает advance()
982       Условие продолжения — (Op && getBundleStart(Op->getParent()) == P)
987 Возвращает *this
```

<a id="sym-1920149"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 989 · function

```
defusechain_instr_iterator llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ++(int)
```

AST · строки 989–991

```
990 Объявляет — defusechain_instr_iterator tmp = *this;
990 Операция — ++*this
990 Возвращает tmp
```

<a id="sym-1920150"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 994 · function

```
MachineInstr & llvm::MachineRegisterInfo::defusechain_instr_iterator::operator *() const
```

Границы Ctags · строки 994–998

```
995 Вызывает assert(Op && "Cannot dereference end iterator!")
996 Если (ByBundle)
996   Возвращает *(getBundleStart(Op->getParent()))
997 Возвращает *Op->getParent()
```

<a id="sym-1920151"></a>

## llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1000 · function

```
MachineInstr * llvm::MachineRegisterInfo::defusechain_instr_iterator::operator ->() const
```

AST · строки 1000–1004

```
1001 Вызывает assert(Op && "Cannot dereference end iterator!")
1002 Если (ByBundle)
1002   Возвращает getBundleStart(Op->getParent())
1003 Возвращает Op->getParent()
```

<a id="sym-1920152"></a>

## llvm::PSetIterator::PSetIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1015 · function

```
llvm::PSetIterator::PSetIterator()
```

AST · строки 1015–1015

```
1015 Инициализирует — : PSet(nullptr), Weight(0)
1015 Пустое тело функции.
```

<a id="sym-1920153"></a>

## llvm::PSetIterator::PSetIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1016 · function

```
llvm::PSetIterator::PSetIterator(unsigned RegUnit,const MachineRegisterInfo * MRI)
```

AST · строки 1016–1029

```
1017 Объявляет — const TargetRegisterInfo *TRI = MRI->getTargetRegisterInfo();
1018 Если (TargetRegisterInfo::isVirtualRegister(RegUnit))
1019   Объявляет — const TargetRegisterClass *RC = MRI->getRegClass(RegUnit);
1020   Записывает в PSet значение TRI->getRegClassPressureSets(RC)
1021   Записывает в Weight значение TRI->getRegClassWeight(RC).RegWeight
1023 Иначе
1024   Записывает в PSet значение TRI->getRegUnitPressureSets(RegUnit)
1025   Записывает в Weight значение TRI->getRegUnitWeight(RegUnit)
1027 Если (*PSet == -1)
1028   Записывает в PSet значение nullptr
```

<a id="sym-1920154"></a>

## llvm::PSetIterator::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1030 · function

```
bool llvm::PSetIterator::isValid() const
```

AST · строки 1030–1030

```
1030 Возвращает PSet
```

<a id="sym-1920155"></a>

## llvm::PSetIterator::getWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1032 · function

```
unsigned llvm::PSetIterator::getWeight() const
```

AST · строки 1032–1032

```
1032 Возвращает Weight
```

<a id="sym-1920156"></a>

## llvm::PSetIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1034 · function

```
unsigned llvm::PSetIterator::operator *() const
```

AST · строки 1034–1034

```
1034 Возвращает *PSet
```

<a id="sym-1920157"></a>

## llvm::PSetIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1036 · function

```
void llvm::PSetIterator::operator ++()
```

AST · строки 1036–1041

```
1037 Вызывает assert(isValid() && "Invalid PSetIterator.")
1038 Операция — ++PSet
1039 Если (*PSet == -1)
1040   Записывает в PSet значение nullptr
```

<a id="sym-1920158"></a>

## llvm::MachineRegisterInfo::getPressureSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegisterInfo.h, строка 1045 · function

```
PSetIterator llvm::MachineRegisterInfo::getPressureSets(unsigned RegUnit) const
```

Возвращает результат PSetIterator с аргументами RegUnit, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1047

```
1046 Возвращает PSetIterator(RegUnit, this)
```

<a id="sym-1920159"></a>

## llvm::MachineSSAUpdater::MachineSSAUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 59 · prototype

```
llvm::MachineSSAUpdater::MachineSSAUpdater(MachineFunction & MF,SmallVectorImpl<MachineInstr * > * InsertedPHIs=nullptr)
```

Комментарий исходника

```
MachineSSAUpdater constructor.  If InsertedPHIs is specified, it will be
filled in with all PHI Nodes created by rewriting.
```

<a id="sym-1920160"></a>

## llvm::MachineSSAUpdater::~MachineSSAUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 61 · prototype

```
llvm::MachineSSAUpdater::~MachineSSAUpdater()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920161"></a>

## llvm::MachineSSAUpdater::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 65 · prototype

```
void llvm::MachineSSAUpdater::Initialize(unsigned V)
```

Комментарий исходника

```
Initialize - Reset this object to get ready for a new set of SSA
updates.
```

<a id="sym-1920162"></a>

## llvm::MachineSSAUpdater::AddAvailableValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 69 · prototype

```
void llvm::MachineSSAUpdater::AddAvailableValue(MachineBasicBlock * BB,unsigned V)
```

Комментарий исходника

```
AddAvailableValue - Indicate that a rewritten value is available at the
end of the specified block with the specified value.
```

<a id="sym-1920163"></a>

## llvm::MachineSSAUpdater::HasValueForBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 73 · prototype

```
bool llvm::MachineSSAUpdater::HasValueForBlock(MachineBasicBlock * BB) const
```

Комментарий исходника

```
HasValueForBlock - Return true if the MachineSSAUpdater already has a
value for the specified block.
```

<a id="sym-1920164"></a>

## llvm::MachineSSAUpdater::GetValueAtEndOfBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 77 · prototype

```
unsigned llvm::MachineSSAUpdater::GetValueAtEndOfBlock(MachineBasicBlock * BB)
```

Комментарий исходника

```
GetValueAtEndOfBlock - Construct SSA form, materializing a value that is
live at the end of the specified block.
```

<a id="sym-1920165"></a>

## llvm::MachineSSAUpdater::GetValueInMiddleOfBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 98 · prototype

```
unsigned llvm::MachineSSAUpdater::GetValueInMiddleOfBlock(MachineBasicBlock * BB)
```

Комментарий исходника

```
GetValueInMiddleOfBlock - Construct SSA form, materializing a value that
is live in the middle of the specified block.

GetValueInMiddleOfBlock is the same as GetValueAtEndOfBlock except in one
important case: if there is a definition of the rewritten value after the
'use' in BB.  Consider code like this:

X1 = ...
SomeBB:
use(X)
X2 = ...
br Cond, SomeBB, OutBB

In this case, there are two values (X1 and X2) added to the AvailableVals
set by the client of the rewriter, and those values are both live out of
their respective blocks.  However, the use of X happens in the *middle* of
a block.  Because of this, we need to insert a new PHI node in SomeBB to
merge the appropriate values, and this value isn't live out of the block.
```

<a id="sym-1920166"></a>

## llvm::MachineSSAUpdater::RewriteUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 105 · prototype

```
void llvm::MachineSSAUpdater::RewriteUse(MachineOperand & U)
```

Комментарий исходника

```
RewriteUse - Rewrite a use of the symbolic value.  This handles PHI nodes,
which use their value in the corresponding predecessor.  Note that this
will not work if the use is supposed to be rewritten to a value defined in
the same block as the use, but above it.  Any 'AddAvailableValue's added
for the use's block will be considered to be below it.
```

<a id="sym-1920167"></a>

## llvm::MachineSSAUpdater::GetValueAtEndOfBlockInternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 108 · prototype

```
unsigned llvm::MachineSSAUpdater::GetValueAtEndOfBlockInternal(MachineBasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920168"></a>

## llvm::MachineSSAUpdater::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 110 · prototype

```
void llvm::MachineSSAUpdater::operator =(const MachineSSAUpdater &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1920169"></a>

## llvm::MachineSSAUpdater::MachineSSAUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineSSAUpdater.h, строка 111 · prototype

```
llvm::MachineSSAUpdater::MachineSSAUpdater(const MachineSSAUpdater &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1920170"></a>

## llvm::MachineSchedContext::MachineSchedContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 111 · prototype

```
llvm::MachineSchedContext::MachineSchedContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920171"></a>

## llvm::MachineSchedContext::~MachineSchedContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 112 · prototype

```
llvm::MachineSchedContext::~MachineSchedContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920172"></a>

## llvm::MachineSchedRegistry::MachineSchedRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 126 · function

```
llvm::MachineSchedRegistry::MachineSchedRegistry(const char * N,const char * D,ScheduleDAGCtor C)
```

AST · строки 126–129

```
127 Инициализирует — : MachinePassRegistryNode(N, D, (MachinePassCtor)C)
128 Вызывает Registry.Add(this)
```

<a id="sym-1920173"></a>

## llvm::MachineSchedRegistry::~MachineSchedRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 130 · function

```
llvm::MachineSchedRegistry::~MachineSchedRegistry()
```

Передаёт управление Registry.Remove с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает Registry.Remove(this)
```

<a id="sym-1920174"></a>

## llvm::MachineSchedRegistry::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 134 · function

```
MachineSchedRegistry * llvm::MachineSchedRegistry::getNext() const
```

AST · строки 134–136

```
135 Возвращает (MachineSchedRegistry *)MachinePassRegistryNode::getNext()
```

<a id="sym-1920175"></a>

## llvm::MachineSchedRegistry::getList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 137 · function

```
MachineSchedRegistry * llvm::MachineSchedRegistry::getList()
```

AST · строки 137–139

```
138 Возвращает (MachineSchedRegistry *)Registry.getList()
```

<a id="sym-1920176"></a>

## llvm::MachineSchedRegistry::setListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 140 · function

```
void llvm::MachineSchedRegistry::setListener(MachinePassRegistryListener * L)
```

Передаёт управление Registry.setListener с аргументами L. Сам вызов записан как отдельная инструкция.

AST · строки 140–142

```
141 Вызывает Registry.setListener(L)
```

<a id="sym-1920177"></a>

## llvm::MachineSchedPolicy::MachineSchedPolicy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 159 · function

```
llvm::MachineSchedPolicy::MachineSchedPolicy()
```

AST · строки 159–160

```
159 Инициализирует — : ShouldTrackPressure(false), OnlyTopDown(false), OnlyBottomUp(false)
160 Пустое тело функции.
```

<a id="sym-1920178"></a>

## llvm::MachineSchedStrategy::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 169 · prototype

```
void llvm::MachineSchedStrategy::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920179"></a>

## llvm::MachineSchedStrategy::~MachineSchedStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 171 · function

```
llvm::MachineSchedStrategy::~MachineSchedStrategy()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1920180"></a>

## llvm::MachineSchedStrategy::initPolicy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 174 · function

```
void llvm::MachineSchedStrategy::initPolicy(MachineBasicBlock::iterator Begin,MachineBasicBlock::iterator End,unsigned NumRegionInstrs)
```

AST · строки 174–176

```
176 Пустое тело функции.
```

<a id="sym-1920181"></a>

## llvm::MachineSchedStrategy::shouldTrackPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 180 · function

```
bool llvm::MachineSchedStrategy::shouldTrackPressure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-1920182"></a>

## llvm::MachineSchedStrategy::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 183 · prototype

```
void llvm::MachineSchedStrategy::initialize(ScheduleDAGMI * DAG)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920183"></a>

## llvm::MachineSchedStrategy::registerRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 187 · function

```
void llvm::MachineSchedStrategy::registerRoots()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1920184"></a>

## llvm::MachineSchedStrategy::pickNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 192 · prototype

```
SUnit * llvm::MachineSchedStrategy::pickNode(bool & IsTopNode)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920185"></a>

## llvm::MachineSchedStrategy::scheduleTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 195 · function

```
void llvm::MachineSchedStrategy::scheduleTree(unsigned SubtreeID)
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1920186"></a>

## llvm::MachineSchedStrategy::schedNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 199 · prototype

```
void llvm::MachineSchedStrategy::schedNode(SUnit * SU,bool IsTopNode)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920187"></a>

## llvm::MachineSchedStrategy::releaseTopNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 203 · prototype

```
void llvm::MachineSchedStrategy::releaseTopNode(SUnit * SU)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920188"></a>

## llvm::MachineSchedStrategy::releaseBottomNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 206 · prototype

```
void llvm::MachineSchedStrategy::releaseBottomNode(SUnit * SU)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920189"></a>

## llvm::ScheduleDAGMutation::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 211 · prototype

```
void llvm::ScheduleDAGMutation::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920190"></a>

## llvm::ScheduleDAGMutation::~ScheduleDAGMutation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 213 · function

```
llvm::ScheduleDAGMutation::~ScheduleDAGMutation()
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1920191"></a>

## llvm::ScheduleDAGMutation::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 215 · prototype

```
void llvm::ScheduleDAGMutation::apply(ScheduleDAGMI * DAG)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920192"></a>

## llvm::ScheduleDAGMI::ScheduleDAGMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 250 · function

```
llvm::ScheduleDAGMI::ScheduleDAGMI(MachineSchedContext * C,std::unique_ptr<MachineSchedStrategy> S,bool IsPostRA)
```

AST · строки 250–259

```
252 Инициализирует — : ScheduleDAGInstrs(*C->MF, C->MLI, IsPostRA, /*RemoveKillFlags=*/IsPostRA, C->LIS), AA(C->AA), SchedImpl(std::move(S)), Topo(SUnits, &ExitSU), CurrentTop(), CurrentBottom(), NextClusterPred(nullptr), NextClusterSucc(nullptr)
256 Ветка препроцессора — #ifndef NDEBUG
257   Записывает в NumInstrsScheduled значение 0
```

<a id="sym-1920193"></a>

## llvm::ScheduleDAGMI::hasVRegLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 265 · function

```
bool llvm::ScheduleDAGMI::hasVRegLiveness() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 265–265

```
265 Возвращает false
```

<a id="sym-1920194"></a>

## llvm::ScheduleDAGMI::addMutation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 272 · function

```
void llvm::ScheduleDAGMI::addMutation(std::unique_ptr<ScheduleDAGMutation> Mutation)
```

AST · строки 272–274

```
273 Вызывает Mutations.push_back(std::move(Mutation))
```

<a id="sym-1920195"></a>

## llvm::ScheduleDAGMI::canAddEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 278 · prototype

```
bool llvm::ScheduleDAGMI::canAddEdge(SUnit * SuccSU,SUnit * PredSU)
```

Комментарий исходника

```
\brief True if an edge can be added from PredSU to SuccSU without creating
a cycle.
```

<a id="sym-1920196"></a>

## llvm::ScheduleDAGMI::addEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 285 · prototype

```
bool llvm::ScheduleDAGMI::addEdge(SUnit * SuccSU,const SDep & PredDep)
```

Комментарий исходника

```
\brief Add a DAG edge to the given SU with the given predecessor
dependence data.

\returns true if the edge may be added without creating a cycle OR if an
equivalent edge already existed (false indicates failure).
```

<a id="sym-1920197"></a>

## llvm::ScheduleDAGMI::top

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 287 · function

```
MachineBasicBlock::iterator llvm::ScheduleDAGMI::top() const
```

AST · строки 287–287

```
287 Возвращает CurrentTop
```

<a id="sym-1920198"></a>

## llvm::ScheduleDAGMI::bottom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 288 · function

```
MachineBasicBlock::iterator llvm::ScheduleDAGMI::bottom() const
```

AST · строки 288–288

```
288 Возвращает CurrentBottom
```

<a id="sym-1920199"></a>

## llvm::ScheduleDAGMI::enterRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 293 · prototype

```
void llvm::ScheduleDAGMI::enterRegion(MachineBasicBlock * bb,MachineBasicBlock::iterator begin,MachineBasicBlock::iterator end,unsigned regioninstrs)
```

Комментарий исходника

```
Implement the ScheduleDAGInstrs interface for handling the next scheduling
region. This covers all instructions in a block, while schedule() may only
cover a subset.
```

<a id="sym-1920200"></a>

## llvm::ScheduleDAGMI::schedule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 300 · prototype

```
void llvm::ScheduleDAGMI::schedule()
```

Комментарий исходника

```
Implement ScheduleDAGInstrs interface for scheduling a sequence of
reorderable instructions.
```

<a id="sym-1920201"></a>

## llvm::ScheduleDAGMI::moveInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 304 · prototype

```
void llvm::ScheduleDAGMI::moveInstruction(MachineInstr * MI,MachineBasicBlock::iterator InsertPos)
```

Комментарий исходника

```
Change the position of an instruction within the basic block and update
live ranges and region boundary iterators.
```

<a id="sym-1920202"></a>

## llvm::ScheduleDAGMI::getNextClusterPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 306 · function

```
const SUnit * llvm::ScheduleDAGMI::getNextClusterPred() const
```

AST · строки 306–306

```
306 Возвращает NextClusterPred
```

<a id="sym-1920203"></a>

## llvm::ScheduleDAGMI::getNextClusterSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 308 · function

```
const SUnit * llvm::ScheduleDAGMI::getNextClusterSucc() const
```

AST · строки 308–308

```
308 Возвращает NextClusterSucc
```

<a id="sym-1920204"></a>

## llvm::ScheduleDAGMI::viewGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 310 · prototype

```
void llvm::ScheduleDAGMI::viewGraph(const Twine & Name,const Twine & Title)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920205"></a>

## llvm::ScheduleDAGMI::viewGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 311 · prototype

```
void llvm::ScheduleDAGMI::viewGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920206"></a>

## llvm::ScheduleDAGMI::postprocessDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 318 · prototype

```
void llvm::ScheduleDAGMI::postprocessDAG()
```

Комментарий исходника

```
Apply each ScheduleDAGMutation step in order. This allows different
instances of ScheduleDAGMI to perform custom DAG postprocessing.
```

<a id="sym-1920207"></a>

## llvm::ScheduleDAGMI::initQueues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 321 · prototype

```
void llvm::ScheduleDAGMI::initQueues(ArrayRef<SUnit * > TopRoots,ArrayRef<SUnit * > BotRoots)
```

Комментарий исходника

```
Release ExitSU predecessors and setup scheduler queues.
```

<a id="sym-1920208"></a>

## llvm::ScheduleDAGMI::updateQueues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 324 · prototype

```
void llvm::ScheduleDAGMI::updateQueues(SUnit * SU,bool IsTopNode)
```

Комментарий исходника

```
Update scheduler DAG and queues after scheduling an instruction.
```

<a id="sym-1920209"></a>

## llvm::ScheduleDAGMI::placeDebugValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 327 · prototype

```
void llvm::ScheduleDAGMI::placeDebugValues()
```

Комментарий исходника

```
Reinsert debug_values recorded in ScheduleDAGInstrs::DbgValues.
```

<a id="sym-1920210"></a>

## llvm::ScheduleDAGMI::dumpSchedule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 330 · prototype

```
void llvm::ScheduleDAGMI::dumpSchedule() const
```

Комментарий исходника

```
\brief dump the scheduled Sequence.
```

<a id="sym-1920211"></a>

## llvm::ScheduleDAGMI::checkSchedLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 333 · prototype

```
bool llvm::ScheduleDAGMI::checkSchedLimit()
```

Комментарий исходника

```
Lesser helpers...
```

<a id="sym-1920212"></a>

## llvm::ScheduleDAGMI::findRootsAndBiasEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 335 · prototype

```
void llvm::ScheduleDAGMI::findRootsAndBiasEdges(SmallVectorImpl<SUnit * > & TopRoots,SmallVectorImpl<SUnit * > & BotRoots)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920213"></a>

## llvm::ScheduleDAGMI::releaseSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 338 · prototype

```
void llvm::ScheduleDAGMI::releaseSucc(SUnit * SU,SDep * SuccEdge)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920214"></a>

## llvm::ScheduleDAGMI::releaseSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 339 · prototype

```
void llvm::ScheduleDAGMI::releaseSuccessors(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920215"></a>

## llvm::ScheduleDAGMI::releasePred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 340 · prototype

```
void llvm::ScheduleDAGMI::releasePred(SUnit * SU,SDep * PredEdge)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920216"></a>

## llvm::ScheduleDAGMI::releasePredecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 341 · prototype

```
void llvm::ScheduleDAGMI::releasePredecessors(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920217"></a>

## llvm::ScheduleDAGMILive::ScheduleDAGMILive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 381 · function

```
llvm::ScheduleDAGMILive::ScheduleDAGMILive(MachineSchedContext * C,std::unique_ptr<MachineSchedStrategy> S)
```

AST · строки 381–386

```
383 Инициализирует — : ScheduleDAGMI(C, std::move(S), /*IsPostRA=*/false), RegClassInfo(C->RegClassInfo), DFSResult(nullptr), ShouldTrackPressure(false), RPTracker(RegPressure), TopRPTracker(TopPressure), BotRPTracker(BotPressure)
386 Пустое тело функции.
```

<a id="sym-1920218"></a>

## llvm::ScheduleDAGMILive::hasVRegLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 391 · function

```
bool llvm::ScheduleDAGMILive::hasVRegLiveness() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 391–391

```
391 Возвращает true
```

<a id="sym-1920219"></a>

## llvm::ScheduleDAGMILive::isTrackingPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 394 · function

```
bool llvm::ScheduleDAGMILive::isTrackingPressure() const
```

AST · строки 394–394

```
394 Возвращает ShouldTrackPressure
```

<a id="sym-1920220"></a>

## llvm::ScheduleDAGMILive::getTopPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 397 · function

```
const IntervalPressure & llvm::ScheduleDAGMILive::getTopPressure() const
```

Границы Ctags · строки 397–397

```
397 Возвращает TopPressure
```

<a id="sym-1920221"></a>

## llvm::ScheduleDAGMILive::getTopRPTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 398 · function

```
const RegPressureTracker & llvm::ScheduleDAGMILive::getTopRPTracker() const
```

Границы Ctags · строки 398–398

```
398 Возвращает TopRPTracker
```

<a id="sym-1920222"></a>

## llvm::ScheduleDAGMILive::getBotPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 401 · function

```
const IntervalPressure & llvm::ScheduleDAGMILive::getBotPressure() const
```

Границы Ctags · строки 401–401

```
401 Возвращает BotPressure
```

<a id="sym-1920223"></a>

## llvm::ScheduleDAGMILive::getBotRPTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 402 · function

```
const RegPressureTracker & llvm::ScheduleDAGMILive::getBotRPTracker() const
```

Границы Ctags · строки 402–402

```
402 Возвращает BotRPTracker
```

<a id="sym-1920224"></a>

## llvm::ScheduleDAGMILive::getRegPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 405 · function

```
const IntervalPressure & llvm::ScheduleDAGMILive::getRegPressure() const
```

Границы Ctags · строки 405–405

```
405 Возвращает RegPressure
```

<a id="sym-1920225"></a>

## llvm::ScheduleDAGMILive::getRegionCriticalPSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 407 · function

```
const std::vector<PressureChange> & llvm::ScheduleDAGMILive::getRegionCriticalPSets() const
```

Границы Ctags · строки 407–409

```
408 Возвращает RegionCriticalPSets
```

<a id="sym-1920226"></a>

## llvm::ScheduleDAGMILive::getPressureDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 411 · function

```
PressureDiff & llvm::ScheduleDAGMILive::getPressureDiff(const SUnit * SU)
```

Возвращает результат индексирования SUPressureDiffs значением SU->NodeNum. Проверка допустимости индекса внутри оператора [] зависит от типа SUPressureDiffs.

Границы Ctags · строки 411–413

```
412 Возвращает SUPressureDiffs[SU->NodeNum]
```

<a id="sym-1920227"></a>

## llvm::ScheduleDAGMILive::computeDFSResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 417 · prototype

```
void llvm::ScheduleDAGMILive::computeDFSResult()
```

Комментарий исходника

```
Compute a DFSResult after DAG building is complete, and before any
queue comparisons.
```

<a id="sym-1920228"></a>

## llvm::ScheduleDAGMILive::getDFSResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 420 · function

```
const SchedDFSResult * llvm::ScheduleDAGMILive::getDFSResult() const
```

AST · строки 420–420

```
420 Возвращает DFSResult
```

<a id="sym-1920229"></a>

## llvm::ScheduleDAGMILive::getScheduledTrees

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 422 · function

```
BitVector & llvm::ScheduleDAGMILive::getScheduledTrees()
```

Границы Ctags · строки 422–422

```
422 Возвращает ScheduledTrees
```

<a id="sym-1920230"></a>

## llvm::ScheduleDAGMILive::enterRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 427 · prototype

```
void llvm::ScheduleDAGMILive::enterRegion(MachineBasicBlock * bb,MachineBasicBlock::iterator begin,MachineBasicBlock::iterator end,unsigned regioninstrs)
```

Комментарий исходника

```
Implement the ScheduleDAGInstrs interface for handling the next scheduling
region. This covers all instructions in a block, while schedule() may only
cover a subset.
```

<a id="sym-1920231"></a>

## llvm::ScheduleDAGMILive::schedule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 434 · prototype

```
void llvm::ScheduleDAGMILive::schedule()
```

Комментарий исходника

```
Implement ScheduleDAGInstrs interface for scheduling a sequence of
reorderable instructions.
```

<a id="sym-1920232"></a>

## llvm::ScheduleDAGMILive::computeCyclicCriticalPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 437 · prototype

```
unsigned llvm::ScheduleDAGMILive::computeCyclicCriticalPath()
```

Комментарий исходника

```
Compute the cyclic critical path through the DAG.
```

<a id="sym-1920233"></a>

## llvm::ScheduleDAGMILive::buildDAGWithRegPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 446 · prototype

```
void llvm::ScheduleDAGMILive::buildDAGWithRegPressure()
```

Комментарий исходника

```
Call ScheduleDAGInstrs::buildSchedGraph with register pressure tracking
enabled. This sets up three trackers. RPTracker will cover the entire DAG
region, TopTracker and BottomTracker will be initialized to the top and
bottom of the DAG region without covereing any unscheduled instruction.
```

<a id="sym-1920234"></a>

## llvm::ScheduleDAGMILive::scheduleMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 449 · prototype

```
void llvm::ScheduleDAGMILive::scheduleMI(SUnit * SU,bool IsTopNode)
```

Комментарий исходника

```
Move an instruction and update register pressure.
```

<a id="sym-1920235"></a>

## llvm::ScheduleDAGMILive::initRegPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 453 · prototype

```
void llvm::ScheduleDAGMILive::initRegPressure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920236"></a>

## llvm::ScheduleDAGMILive::updatePressureDiffs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 455 · prototype

```
void llvm::ScheduleDAGMILive::updatePressureDiffs(ArrayRef<unsigned> LiveUses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920237"></a>

## llvm::ScheduleDAGMILive::updateScheduledPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 457 · prototype

```
void llvm::ScheduleDAGMILive::updateScheduledPressure(const SUnit * SU,const std::vector<unsigned> & NewMaxPressure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920238"></a>

## llvm::ReadyQueue::ReadyQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 481 · function

```
llvm::ReadyQueue::ReadyQueue(unsigned id,const Twine & name)
```

AST · строки 481–481

```
481 Инициализирует — : ID(id), Name(name.str())
481 Пустое тело функции.
```

<a id="sym-1920239"></a>

## llvm::ReadyQueue::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 483 · function

```
unsigned llvm::ReadyQueue::getID() const
```

AST · строки 483–483

```
483 Возвращает ID
```

<a id="sym-1920240"></a>

## llvm::ReadyQueue::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 485 · function

```
StringRef llvm::ReadyQueue::getName() const
```

AST · строки 485–485

```
485 Возвращает Name
```

<a id="sym-1920241"></a>

## llvm::ReadyQueue::isInQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 488 · function

```
bool llvm::ReadyQueue::isInQueue(SUnit * SU) const
```

AST · строки 488–488

```
488 Возвращает (SU->NodeQueueId & ID)
```

<a id="sym-1920242"></a>

## llvm::ReadyQueue::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 490 · function

```
bool llvm::ReadyQueue::empty() const
```

Возвращает результат Queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает Queue.empty()
```

<a id="sym-1920243"></a>

## llvm::ReadyQueue::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 492 · function

```
void llvm::ReadyQueue::clear()
```

Передаёт управление Queue.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 492–492

```
492 Вызывает Queue.clear()
```

<a id="sym-1920244"></a>

## llvm::ReadyQueue::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 494 · function

```
unsigned llvm::ReadyQueue::size() const
```

Возвращает результат Queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает Queue.size()
```

<a id="sym-1920245"></a>

## llvm::ReadyQueue::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 498 · function

```
iterator llvm::ReadyQueue::begin()
```

Возвращает результат Queue.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает Queue.begin()
```

<a id="sym-1920246"></a>

## llvm::ReadyQueue::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 500 · function

```
iterator llvm::ReadyQueue::end()
```

Возвращает результат Queue.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–500

```
500 Возвращает Queue.end()
```

<a id="sym-1920247"></a>

## llvm::ReadyQueue::elements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 502 · function

```
ArrayRef<SUnit * > llvm::ReadyQueue::elements()
```

AST · строки 502–502

```
502 Возвращает Queue
```

<a id="sym-1920248"></a>

## llvm::ReadyQueue::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 504 · function

```
iterator llvm::ReadyQueue::find(SUnit * SU)
```

AST · строки 504–506

```
505 Возвращает std::find(Queue.begin(), Queue.end(), SU)
```

<a id="sym-1920249"></a>

## llvm::ReadyQueue::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 508 · function

```
void llvm::ReadyQueue::push(SUnit * SU)
```

AST · строки 508–511

```
509 Вызывает Queue.push_back(SU)
510 Обновляет SU->NodeQueueId операцией |= с ID
```

<a id="sym-1920250"></a>

## llvm::ReadyQueue::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 513 · function

```
iterator llvm::ReadyQueue::remove(iterator I)
```

AST · строки 513–519

```
514 Обновляет (*I)->NodeQueueId операцией &= с ~ID
515 Записывает в *I значение Queue.back()
516 Объявляет — unsigned idx = I - Queue.begin();
517 Вызывает Queue.pop_back()
518 Возвращает Queue.begin() + idx
```

<a id="sym-1920251"></a>

## llvm::ReadyQueue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 521 · prototype

```
void llvm::ReadyQueue::dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920252"></a>

## llvm::SchedRemainder::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 538 · function

```
void llvm::SchedRemainder::reset()
```

AST · строки 538–544

```
539 Записывает в CriticalPath значение 0
540 Записывает в CyclicCritPath значение 0
541 Записывает в RemIssueCount значение 0
542 Записывает в IsAcyclicLatencyLimited значение false
543 Вызывает RemainingCounts.clear()
```

<a id="sym-1920253"></a>

## llvm::SchedRemainder::SchedRemainder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 546 · function

```
llvm::SchedRemainder::SchedRemainder()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 546–546

```
546 Вызывает reset()
```

<a id="sym-1920254"></a>

## llvm::SchedRemainder::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 548 · prototype

```
void llvm::SchedRemainder::init(ScheduleDAGMI * DAG,const TargetSchedModel * SchedModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920255"></a>

## llvm::SchedBoundary::SchedBoundary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 633 · function

```
llvm::SchedBoundary::SchedBoundary(unsigned ID,const Twine & Name)
```

AST · строки 633–638

```
633 Инициализирует — : DAG(nullptr), SchedModel(nullptr), Rem(nullptr), Available(ID, Name+".A"), Pending(ID << LogMaxQID, Name+".P"), HazardRec(nullptr)
637 Вызывает reset()
```

<a id="sym-1920256"></a>

## llvm::SchedBoundary::~SchedBoundary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 640 · prototype

```
llvm::SchedBoundary::~SchedBoundary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920257"></a>

## llvm::SchedBoundary::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 642 · prototype

```
void llvm::SchedBoundary::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 637](symbols-1921.md#sym-1920255)

<a id="sym-1920258"></a>

## llvm::SchedBoundary::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 644 · prototype

```
void llvm::SchedBoundary::init(ScheduleDAGMI * dag,const TargetSchedModel * smodel,SchedRemainder * rem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920259"></a>

## llvm::SchedBoundary::isTop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 647 · function

```
bool llvm::SchedBoundary::isTop() const
```

AST · строки 647–649

```
648 Возвращает Available.getID() == TopQID
```

<a id="sym-1920260"></a>

## llvm::SchedBoundary::getCurrCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 652 · function

```
unsigned llvm::SchedBoundary::getCurrCycle() const
```

AST · строки 652–652

```
652 Возвращает CurrCycle
```

<a id="sym-1920261"></a>

## llvm::SchedBoundary::getCurrMOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 655 · function

```
unsigned llvm::SchedBoundary::getCurrMOps() const
```

AST · строки 655–655

```
655 Возвращает CurrMOps
```

<a id="sym-1920262"></a>

## llvm::SchedBoundary::isNextSU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 659 · function

```
bool llvm::SchedBoundary::isNextSU(const SUnit * SU) const
```

Возвращает результат NextSUs.count с аргументами SU. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–659

```
659 Возвращает NextSUs.count(SU)
```

<a id="sym-1920263"></a>

## llvm::SchedBoundary::getDependentLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 662 · function

```
unsigned llvm::SchedBoundary::getDependentLatency() const
```

AST · строки 662–662

```
662 Возвращает DependentLatency
```

<a id="sym-1920264"></a>

## llvm::SchedBoundary::getScheduledLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 667 · function

```
unsigned llvm::SchedBoundary::getScheduledLatency() const
```

Возвращает результат std::max с аргументами ExpectedLatency, CurrCycle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–669

```
668 Возвращает std::max(ExpectedLatency, CurrCycle)
```

<a id="sym-1920265"></a>

## llvm::SchedBoundary::getUnscheduledLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 671 · function

```
unsigned llvm::SchedBoundary::getUnscheduledLatency(SUnit * SU) const
```

AST · строки 671–673

```
672 Возвращает isTop() ? SU->getHeight() : SU->getDepth()
```

<a id="sym-1920266"></a>

## llvm::SchedBoundary::getResourceCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 675 · function

```
unsigned llvm::SchedBoundary::getResourceCount(unsigned ResIdx) const
```

Возвращает результат индексирования ExecutedResCounts значением ResIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ExecutedResCounts.

AST · строки 675–677

```
676 Возвращает ExecutedResCounts[ResIdx]
```

<a id="sym-1920267"></a>

## llvm::SchedBoundary::getCriticalCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 681 · function

```
unsigned llvm::SchedBoundary::getCriticalCount() const
```

AST · строки 681–685

```
682 Если (!ZoneCritResIdx)
683   Возвращает RetiredMOps * SchedModel->getMicroOpFactor()
684 Возвращает getResourceCount(ZoneCritResIdx)
```

<a id="sym-1920268"></a>

## llvm::SchedBoundary::getExecutedCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 690 · function

```
unsigned llvm::SchedBoundary::getExecutedCount() const
```

AST · строки 690–693

```
691 Возвращает std::max(CurrCycle * SchedModel->getLatencyFactor(), MaxExecutedResCount)
```

<a id="sym-1920269"></a>

## llvm::SchedBoundary::getZoneCritResIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 695 · function

```
unsigned llvm::SchedBoundary::getZoneCritResIdx() const
```

AST · строки 695–695

```
695 Возвращает ZoneCritResIdx
```

<a id="sym-1920270"></a>

## llvm::SchedBoundary::isResourceLimited

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 698 · function

```
bool llvm::SchedBoundary::isResourceLimited() const
```

AST · строки 698–698

```
698 Возвращает IsResourceLimited
```

<a id="sym-1920271"></a>

## llvm::SchedBoundary::getLatencyStallCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 702 · prototype

```
unsigned llvm::SchedBoundary::getLatencyStallCycles(SUnit * SU)
```

Комментарий исходника

```
Get the difference between the given SUnit's ready time and the current
cycle.
```

<a id="sym-1920272"></a>

## llvm::SchedBoundary::getNextResourceCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 704 · prototype

```
unsigned llvm::SchedBoundary::getNextResourceCycle(unsigned PIdx,unsigned Cycles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920273"></a>

## llvm::SchedBoundary::checkHazard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 706 · prototype

```
bool llvm::SchedBoundary::checkHazard(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920274"></a>

## llvm::SchedBoundary::findMaxLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 708 · prototype

```
unsigned llvm::SchedBoundary::findMaxLatency(ArrayRef<SUnit * > ReadySUs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920275"></a>

## llvm::SchedBoundary::getOtherResourceCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 710 · prototype

```
unsigned llvm::SchedBoundary::getOtherResourceCount(unsigned & OtherCritIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920276"></a>

## llvm::SchedBoundary::releaseNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 712 · prototype

```
void llvm::SchedBoundary::releaseNode(SUnit * SU,unsigned ReadyCycle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920277"></a>

## llvm::SchedBoundary::releaseTopNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 714 · prototype

```
void llvm::SchedBoundary::releaseTopNode(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920278"></a>

## llvm::SchedBoundary::releaseBottomNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 716 · prototype

```
void llvm::SchedBoundary::releaseBottomNode(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920279"></a>

## llvm::SchedBoundary::bumpCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 718 · prototype

```
void llvm::SchedBoundary::bumpCycle(unsigned NextCycle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920280"></a>

## llvm::SchedBoundary::incExecutedResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 720 · prototype

```
void llvm::SchedBoundary::incExecutedResources(unsigned PIdx,unsigned Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920281"></a>

## llvm::SchedBoundary::countResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 722 · prototype

```
unsigned llvm::SchedBoundary::countResource(unsigned PIdx,unsigned Cycles,unsigned ReadyCycle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920282"></a>

## llvm::SchedBoundary::bumpNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 724 · prototype

```
void llvm::SchedBoundary::bumpNode(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920283"></a>

## llvm::SchedBoundary::releasePending

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 726 · prototype

```
void llvm::SchedBoundary::releasePending()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920284"></a>

## llvm::SchedBoundary::removeReady

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 728 · prototype

```
void llvm::SchedBoundary::removeReady(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920285"></a>

## llvm::SchedBoundary::pickOnlyChoice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 733 · prototype

```
SUnit * llvm::SchedBoundary::pickOnlyChoice()
```

Комментарий исходника

```
Call this before applying any other heuristics to the Available queue.
Updates the Available/Pending Q's if necessary and returns the single
available instruction, or NULL if there are multiple candidates.
```

<a id="sym-1920286"></a>

## llvm::SchedBoundary::dumpScheduledState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 736 · prototype

```
void llvm::SchedBoundary::dumpScheduledState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920287"></a>

## llvm::GenericSchedulerBase::getReasonStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 753 · prototype

```
const char * llvm::GenericSchedulerBase::getReasonStr(GenericSchedulerBase::CandReason Reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920288"></a>

## llvm::GenericSchedulerBase::CandPolicy::CandPolicy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 762 · function

```
llvm::GenericSchedulerBase::CandPolicy::CandPolicy()
```

AST · строки 762–762

```
762 Инициализирует — : ReduceLatency(false), ReduceResIdx(0), DemandResIdx(0)
762 Пустое тело функции.
```

<a id="sym-1920289"></a>

## llvm::GenericSchedulerBase::SchedResourceDelta::SchedResourceDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 773 · function

```
llvm::GenericSchedulerBase::SchedResourceDelta::SchedResourceDelta()
```

AST · строки 773–773

```
773 Инициализирует — : CritResources(0), DemandedResources(0)
773 Пустое тело функции.
```

<a id="sym-1920290"></a>

## llvm::GenericSchedulerBase::SchedResourceDelta::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 775 · function

```
bool llvm::GenericSchedulerBase::SchedResourceDelta::operator ==(const SchedResourceDelta & RHS) const
```

AST · строки 775–778

```
776 Возвращает CritResources == RHS.CritResources && DemandedResources == RHS.DemandedResources
```

<a id="sym-1920291"></a>

## llvm::GenericSchedulerBase::SchedResourceDelta::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 779 · function

```
bool llvm::GenericSchedulerBase::SchedResourceDelta::operator !=(const SchedResourceDelta & RHS) const
```

AST · строки 779–781

```
780 Возвращает !operator==(RHS)
```

<a id="sym-1920292"></a>

## llvm::GenericSchedulerBase::SchedCandidate::SchedCandidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 804 · function

```
llvm::GenericSchedulerBase::SchedCandidate::SchedCandidate(const CandPolicy & policy)
```

AST · строки 804–805

```
805 Инициализирует — : Policy(policy), SU(nullptr), Reason(NoCand), RepeatReasonSet(0)
805 Пустое тело функции.
```

<a id="sym-1920293"></a>

## llvm::GenericSchedulerBase::SchedCandidate::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 807 · function

```
bool llvm::GenericSchedulerBase::SchedCandidate::isValid() const
```

AST · строки 807–807

```
807 Возвращает SU
```

<a id="sym-1920294"></a>

## llvm::GenericSchedulerBase::SchedCandidate::setBest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 810 · function

```
void llvm::GenericSchedulerBase::SchedCandidate::setBest(SchedCandidate & Best)
```

AST · строки 810–816

```
811 Вызывает assert(Best.Reason != NoCand && "uninitialized Sched candidate")
812 Записывает в SU значение Best.SU
813 Записывает в Reason значение Best.Reason
814 Записывает в RPDelta значение Best.RPDelta
815 Записывает в ResDelta значение Best.ResDelta
```

<a id="sym-1920295"></a>

## llvm::GenericSchedulerBase::SchedCandidate::isRepeat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 818 · function

```
bool llvm::GenericSchedulerBase::SchedCandidate::isRepeat(CandReason R)
```

AST · строки 818–818

```
818 Возвращает RepeatReasonSet & (1 << R)
```

<a id="sym-1920296"></a>

## llvm::GenericSchedulerBase::SchedCandidate::setRepeat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 819 · function

```
void llvm::GenericSchedulerBase::SchedCandidate::setRepeat(CandReason R)
```

AST · строки 819–819

```
819 Обновляет RepeatReasonSet операцией |= с (1 << R)
```

<a id="sym-1920297"></a>

## llvm::GenericSchedulerBase::SchedCandidate::initResourceDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 821 · prototype

```
void llvm::GenericSchedulerBase::SchedCandidate::initResourceDelta(const ScheduleDAGMI * DAG,const TargetSchedModel * SchedModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920298"></a>

## llvm::GenericSchedulerBase::GenericSchedulerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 832 · function

```
llvm::GenericSchedulerBase::GenericSchedulerBase(const MachineSchedContext * C)
```

AST · строки 832–833

```
832 Инициализирует — : Context(C), SchedModel(nullptr), TRI(nullptr)
833 Пустое тело функции.
```

<a id="sym-1920299"></a>

## llvm::GenericSchedulerBase::setPolicy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 835 · prototype

```
void llvm::GenericSchedulerBase::setPolicy(CandPolicy & Policy,bool IsPostRA,SchedBoundary & CurrZone,SchedBoundary * OtherZone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920300"></a>

## llvm::GenericSchedulerBase::traceCandidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 839 · prototype

```
void llvm::GenericSchedulerBase::traceCandidate(const SchedCandidate & Cand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920301"></a>

## llvm::GenericScheduler::GenericScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 854 · function

```
llvm::GenericScheduler::GenericScheduler(const MachineSchedContext * C)
```

AST · строки 854–856

```
854 Инициализирует — : GenericSchedulerBase(C), DAG(nullptr), Top(SchedBoundary::TopQID, "TopQ"), Bot(SchedBoundary::BotQID, "BotQ")
856 Пустое тело функции.
```

<a id="sym-1920302"></a>

## llvm::GenericScheduler::initPolicy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 858 · prototype

```
void llvm::GenericScheduler::initPolicy(MachineBasicBlock::iterator Begin,MachineBasicBlock::iterator End,unsigned NumRegionInstrs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920303"></a>

## llvm::GenericScheduler::shouldTrackPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 862 · function

```
bool llvm::GenericScheduler::shouldTrackPressure() const
```

AST · строки 862–864

```
863 Возвращает RegionPolicy.ShouldTrackPressure
```

<a id="sym-1920304"></a>

## llvm::GenericScheduler::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 866 · prototype

```
void llvm::GenericScheduler::initialize(ScheduleDAGMI * dag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920305"></a>

## llvm::GenericScheduler::pickNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 868 · prototype

```
SUnit * llvm::GenericScheduler::pickNode(bool & IsTopNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920306"></a>

## llvm::GenericScheduler::schedNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 870 · prototype

```
void llvm::GenericScheduler::schedNode(SUnit * SU,bool IsTopNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920307"></a>

## llvm::GenericScheduler::releaseTopNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 872 · function

```
void llvm::GenericScheduler::releaseTopNode(SUnit * SU)
```

Передаёт управление Top.releaseTopNode с аргументами SU. Сам вызов записан как отдельная инструкция.

AST · строки 872–874

```
873 Вызывает Top.releaseTopNode(SU)
```

<a id="sym-1920308"></a>

## llvm::GenericScheduler::releaseBottomNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 876 · function

```
void llvm::GenericScheduler::releaseBottomNode(SUnit * SU)
```

Передаёт управление Bot.releaseBottomNode с аргументами SU. Сам вызов записан как отдельная инструкция.

AST · строки 876–878

```
877 Вызывает Bot.releaseBottomNode(SU)
```

<a id="sym-1920309"></a>

## llvm::GenericScheduler::registerRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 880 · prototype

```
void llvm::GenericScheduler::registerRoots()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920310"></a>

## llvm::GenericScheduler::checkAcyclicLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 883 · prototype

```
void llvm::GenericScheduler::checkAcyclicLatency()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920311"></a>

## llvm::GenericScheduler::tryCandidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 885 · prototype

```
void llvm::GenericScheduler::tryCandidate(SchedCandidate & Cand,SchedCandidate & TryCand,SchedBoundary & Zone,const RegPressureTracker & RPTracker,RegPressureTracker & TempTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920312"></a>

## llvm::GenericScheduler::pickNodeBidirectional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 891 · prototype

```
SUnit * llvm::GenericScheduler::pickNodeBidirectional(bool & IsTopNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920313"></a>

## llvm::GenericScheduler::pickNodeFromQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 893 · prototype

```
void llvm::GenericScheduler::pickNodeFromQueue(SchedBoundary & Zone,const RegPressureTracker & RPTracker,SchedCandidate & Candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920314"></a>

## llvm::GenericScheduler::reschedulePhysRegCopies

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 897 · prototype

```
void llvm::GenericScheduler::reschedulePhysRegCopies(SUnit * SU,bool isTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920315"></a>

## llvm::PostGenericScheduler::PostGenericScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 910 · function

```
llvm::PostGenericScheduler::PostGenericScheduler(const MachineSchedContext * C)
```

AST · строки 910–911

```
910 Инициализирует — : GenericSchedulerBase(C), Top(SchedBoundary::TopQID, "TopQ")
911 Пустое тело функции.
```

<a id="sym-1920316"></a>

## llvm::PostGenericScheduler::~PostGenericScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 913 · function

```
llvm::PostGenericScheduler::~PostGenericScheduler()
```

AST · строки 913–913

```
913 Пустое тело функции.
```

<a id="sym-1920317"></a>

## llvm::PostGenericScheduler::initPolicy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 915 · function

```
void llvm::PostGenericScheduler::initPolicy(MachineBasicBlock::iterator Begin,MachineBasicBlock::iterator End,unsigned NumRegionInstrs)
```

Границы Ctags · строки 915–919

```
917 Пустое тело функции.
```

<a id="sym-1920318"></a>

## llvm::PostGenericScheduler::shouldTrackPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 922 · function

```
bool llvm::PostGenericScheduler::shouldTrackPressure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 922–922

```
922 Возвращает false
```

<a id="sym-1920319"></a>

## llvm::PostGenericScheduler::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 924 · prototype

```
void llvm::PostGenericScheduler::initialize(ScheduleDAGMI * Dag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920320"></a>

## llvm::PostGenericScheduler::registerRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 926 · prototype

```
void llvm::PostGenericScheduler::registerRoots()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920321"></a>

## llvm::PostGenericScheduler::pickNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 928 · prototype

```
SUnit * llvm::PostGenericScheduler::pickNode(bool & IsTopNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920322"></a>

## llvm::PostGenericScheduler::scheduleTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 930 · function

```
void llvm::PostGenericScheduler::scheduleTree(unsigned SubtreeID)
```

Передаёт управление llvm_unreachable с аргументами "PostRA scheduler does not support subtree analysis.". Сам вызов записан как отдельная инструкция.

AST · строки 930–932

```
931 Вызывает llvm_unreachable("PostRA scheduler does not support subtree analysis.")
```

<a id="sym-1920323"></a>

## llvm::PostGenericScheduler::schedNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 934 · prototype

```
void llvm::PostGenericScheduler::schedNode(SUnit * SU,bool IsTopNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920324"></a>

## llvm::PostGenericScheduler::releaseTopNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 936 · function

```
void llvm::PostGenericScheduler::releaseTopNode(SUnit * SU)
```

Передаёт управление Top.releaseTopNode с аргументами SU. Сам вызов записан как отдельная инструкция.

AST · строки 936–938

```
937 Вызывает Top.releaseTopNode(SU)
```

<a id="sym-1920325"></a>

## llvm::PostGenericScheduler::releaseBottomNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 941 · function

```
void llvm::PostGenericScheduler::releaseBottomNode(SUnit * SU)
```

Передаёт управление BotRoots.push_back с аргументами SU. Сам вызов записан как отдельная инструкция.

AST · строки 941–943

```
942 Вызывает BotRoots.push_back(SU)
```

<a id="sym-1920326"></a>

## llvm::PostGenericScheduler::tryCandidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 946 · prototype

```
void llvm::PostGenericScheduler::tryCandidate(SchedCandidate & Cand,SchedCandidate & TryCand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920327"></a>

## llvm::PostGenericScheduler::pickNodeFromQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineScheduler.h, строка 948 · prototype

```
void llvm::PostGenericScheduler::pickNodeFromQueue(SchedCandidate & Cand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920328"></a>

## llvm::MachineTraceMetrics::MachineTraceMetrics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 79 · prototype

```
llvm::MachineTraceMetrics::MachineTraceMetrics()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920329"></a>

## llvm::MachineTraceMetrics::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 80 · prototype

```
void llvm::MachineTraceMetrics::getAnalysisUsage(AnalysisUsage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920330"></a>

## llvm::MachineTraceMetrics::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 81 · prototype

```
bool llvm::MachineTraceMetrics::runOnMachineFunction(MachineFunction &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920331"></a>

## llvm::MachineTraceMetrics::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 82 · prototype

```
void llvm::MachineTraceMetrics::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920332"></a>

## llvm::MachineTraceMetrics::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 83 · prototype

```
void llvm::MachineTraceMetrics::verifyAnalysis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920333"></a>

## llvm::MachineTraceMetrics::FixedBlockInfo::FixedBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 98 · function

```
llvm::MachineTraceMetrics::FixedBlockInfo::FixedBlockInfo()
```

AST · строки 98–98

```
98 Инициализирует — : InstrCount(~0u), HasCalls(false)
98 Пустое тело функции.
```

<a id="sym-1920334"></a>

## llvm::MachineTraceMetrics::FixedBlockInfo::hasResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 101 · function

```
bool llvm::MachineTraceMetrics::FixedBlockInfo::hasResources() const
```

AST · строки 101–101

```
101 Возвращает InstrCount != ~0u
```

<a id="sym-1920335"></a>

## llvm::MachineTraceMetrics::FixedBlockInfo::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 104 · function

```
void llvm::MachineTraceMetrics::FixedBlockInfo::invalidate()
```

AST · строки 104–104

```
104 Записывает в InstrCount значение ~0u
```

<a id="sym-1920336"></a>

## llvm::MachineTraceMetrics::getResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 108 · prototype

```
const FixedBlockInfo * llvm::MachineTraceMetrics::getResources(const MachineBasicBlock *)
```

Комментарий исходника

```
Get the fixed resource information about MBB. Compute it on demand.
```

<a id="sym-1920337"></a>

## llvm::MachineTraceMetrics::getProcResourceCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 115 · prototype

```
ArrayRef<unsigned> llvm::MachineTraceMetrics::getProcResourceCycles(unsigned MBBNum) const
```

Комментарий исходника

```
Get the scaled number of cycles used per processor resource in MBB.
This is an array with SchedModel.getNumProcResourceKinds() entries.
The getResources() function above must have been called first.

These numbers have already been scaled by SchedModel.getResourceFactor().
```

<a id="sym-1920338"></a>

## llvm::MachineTraceMetrics::LiveInReg::LiveInReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 127 · function

```
llvm::MachineTraceMetrics::LiveInReg::LiveInReg(unsigned Reg,unsigned Height=0)
```

AST · строки 127–127

```
127 Инициализирует — : Reg(Reg), Height(Height)
127 Пустое тело функции.
```

<a id="sym-1920339"></a>

## llvm::MachineTraceMetrics::TraceBlockInfo::TraceBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 156 · function

```
llvm::MachineTraceMetrics::TraceBlockInfo::TraceBlockInfo()
```

AST · строки 156–159

```
156 Инициализирует — : Pred(nullptr), Succ(nullptr), InstrDepth(~0u), InstrHeight(~0u), HasValidInstrDepths(false), HasValidInstrHeights(false)
159 Пустое тело функции.
```

<a id="sym-1920340"></a>

## llvm::MachineTraceMetrics::TraceBlockInfo::hasValidDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 163 · function

```
bool llvm::MachineTraceMetrics::TraceBlockInfo::hasValidDepth() const
```

AST · строки 163–163

```
163 Возвращает InstrDepth != ~0u
```

<a id="sym-1920341"></a>

## llvm::MachineTraceMetrics::TraceBlockInfo::hasValidHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 167 · function

```
bool llvm::MachineTraceMetrics::TraceBlockInfo::hasValidHeight() const
```

AST · строки 167–167

```
167 Возвращает InstrHeight != ~0u
```

<a id="sym-1920342"></a>

## llvm::MachineTraceMetrics::TraceBlockInfo::invalidateDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 170 · function

```
void llvm::MachineTraceMetrics::TraceBlockInfo::invalidateDepth()
```

AST · строки 170–170

```
170 Записывает в InstrDepth значение ~0u
170 Записывает в HasValidInstrDepths значение false
```

<a id="sym-1920343"></a>

## llvm::MachineTraceMetrics::TraceBlockInfo::invalidateHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 173 · function

```
void llvm::MachineTraceMetrics::TraceBlockInfo::invalidateHeight()
```

AST · строки 173–173

```
173 Записывает в InstrHeight значение ~0u
173 Записывает в HasValidInstrHeights значение false
```

<a id="sym-1920344"></a>

## llvm::MachineTraceMetrics::TraceBlockInfo::isUsefulDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 181 · function

```
bool llvm::MachineTraceMetrics::TraceBlockInfo::isUsefulDominator(const TraceBlockInfo & TBI) const
```

AST · строки 181–194

```
183 Если (!hasValidDepth() || !TBI.hasValidDepth())
184   Возвращает false
186 Если (Head != TBI.Head)
187   Возвращает false
193 Возвращает HasValidInstrDepths && InstrDepth <= TBI.InstrDepth
```

<a id="sym-1920345"></a>

## llvm::MachineTraceMetrics::TraceBlockInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 217 · prototype

```
void llvm::MachineTraceMetrics::TraceBlockInfo::print(raw_ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920346"></a>

## llvm::MachineTraceMetrics::Trace::getBlockNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 240 · function

```
unsigned llvm::MachineTraceMetrics::Trace::getBlockNum() const
```

AST · строки 240–240

```
240 Возвращает &TBI - &TE.BlockInfo[0]
```

<a id="sym-1920347"></a>

## llvm::MachineTraceMetrics::Trace::Trace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 243 · function

```
llvm::MachineTraceMetrics::Trace::Trace(Ensemble & te,TraceBlockInfo & tbi)
```

AST · строки 243–243

```
243 Инициализирует — : TE(te), TBI(tbi)
243 Пустое тело функции.
```

<a id="sym-1920348"></a>

## llvm::MachineTraceMetrics::Trace::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 244 · prototype

```
void llvm::MachineTraceMetrics::Trace::print(raw_ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920349"></a>

## llvm::MachineTraceMetrics::Trace::getInstrCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 247 · function

```
unsigned llvm::MachineTraceMetrics::Trace::getInstrCount() const
```

AST · строки 247–249

```
248 Возвращает TBI.InstrDepth + TBI.InstrHeight
```

<a id="sym-1920350"></a>

## llvm::MachineTraceMetrics::Trace::getResourceDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 256 · prototype

```
unsigned llvm::MachineTraceMetrics::Trace::getResourceDepth(bool Bottom) const
```

Комментарий исходника

```
Return the resource depth of the top/bottom of the trace center block.
This is the number of cycles required to execute all instructions from
the trace head to the trace center block. The resource depth only
considers execution resources, it ignores data dependencies.
When Bottom is set, instructions in the trace center block are included.
```

<a id="sym-1920351"></a>

## llvm::MachineTraceMetrics::Trace::getResourceLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 266 · prototype

```
unsigned llvm::MachineTraceMetrics::Trace::getResourceLength(ArrayRef<const MachineBasicBlock * > Extrablocks=None,ArrayRef<const MCSchedClassDesc * > ExtraInstrs=None,ArrayRef<const MCSchedClassDesc * > RemoveInstrs=None) const
```

Комментарий исходника

```
Return the resource length of the trace. This is the number of cycles
required to execute the instructions in the trace if they were all
independent, exposing the maximum instruction-level parallelism.

Any blocks in Extrablocks are included as if they were part of the
trace. Likewise, extra resources required by the specified scheduling
classes are included. For the caller to account for extra machine
instructions, it must first resolve each instruction's scheduling class.
```

<a id="sym-1920352"></a>

## llvm::MachineTraceMetrics::Trace::getCriticalPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 273 · function

```
unsigned llvm::MachineTraceMetrics::Trace::getCriticalPath() const
```

AST · строки 273–273

```
273 Возвращает TBI.CriticalPath
```

<a id="sym-1920353"></a>

## llvm::MachineTraceMetrics::Trace::getInstrCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 278 · function

```
InstrCycles llvm::MachineTraceMetrics::Trace::getInstrCycles(const MachineInstr * MI) const
```

Возвращает результат TE.Cycles.lookup с аргументами MI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–280

```
279 Возвращает TE.Cycles.lookup(MI)
```

<a id="sym-1920354"></a>

## llvm::MachineTraceMetrics::Trace::getInstrSlack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 285 · prototype

```
unsigned llvm::MachineTraceMetrics::Trace::getInstrSlack(const MachineInstr * MI) const
```

Комментарий исходника

```
Return the slack of MI. This is the number of cycles MI can be delayed
before the critical path becomes longer.
MI must be an instruction in the trace center block.
```

<a id="sym-1920355"></a>

## llvm::MachineTraceMetrics::Trace::getPHIDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 289 · prototype

```
unsigned llvm::MachineTraceMetrics::Trace::getPHIDepth(const MachineInstr * PHI) const
```

Комментарий исходника

```
Return the Depth of a PHI instruction in a trace center block successor.
The PHI does not have to be part of the trace.
```

<a id="sym-1920356"></a>

## llvm::MachineTraceMetrics::Trace::isDepInTrace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 294 · prototype

```
bool llvm::MachineTraceMetrics::Trace::isDepInTrace(const MachineInstr * DefMI,const MachineInstr * UseMI) const
```

Комментарий исходника

```
A dependence is useful if the basic block of the defining instruction
is part of the trace of the user instruction. It is assumed that DefMI
dominates UseMI (see also isUsefulDominator).
```

<a id="sym-1920357"></a>

## llvm::MachineTraceMetrics::Ensemble::computeTrace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 308 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::computeTrace(const MachineBasicBlock *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920358"></a>

## llvm::MachineTraceMetrics::Ensemble::computeDepthResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 309 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::computeDepthResources(const MachineBasicBlock *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920359"></a>

## llvm::MachineTraceMetrics::Ensemble::computeHeightResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 310 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::computeHeightResources(const MachineBasicBlock *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920360"></a>

## llvm::MachineTraceMetrics::Ensemble::computeCrossBlockCriticalPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 311 · prototype

```
unsigned llvm::MachineTraceMetrics::Ensemble::computeCrossBlockCriticalPath(const TraceBlockInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920361"></a>

## llvm::MachineTraceMetrics::Ensemble::computeInstrDepths

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 312 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::computeInstrDepths(const MachineBasicBlock *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920362"></a>

## llvm::MachineTraceMetrics::Ensemble::computeInstrHeights

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 313 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::computeInstrHeights(const MachineBasicBlock *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920363"></a>

## llvm::MachineTraceMetrics::Ensemble::addLiveIns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 314 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::addLiveIns(const MachineInstr * DefMI,unsigned DefOp,ArrayRef<const MachineBasicBlock * > Trace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920364"></a>

## llvm::MachineTraceMetrics::Ensemble::pickTracePred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 319 · prototype

```
const MachineBasicBlock * llvm::MachineTraceMetrics::Ensemble::pickTracePred(const MachineBasicBlock *)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920365"></a>

## llvm::MachineTraceMetrics::Ensemble::pickTraceSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 320 · prototype

```
const MachineBasicBlock * llvm::MachineTraceMetrics::Ensemble::pickTraceSucc(const MachineBasicBlock *)
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920366"></a>

## llvm::MachineTraceMetrics::Ensemble::Ensemble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 321 · prototype

```
llvm::MachineTraceMetrics::Ensemble::Ensemble(MachineTraceMetrics *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920367"></a>

## llvm::MachineTraceMetrics::Ensemble::getLoopFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 322 · prototype

```
const MachineLoop * llvm::MachineTraceMetrics::Ensemble::getLoopFor(const MachineBasicBlock *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920368"></a>

## llvm::MachineTraceMetrics::Ensemble::getDepthResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 323 · prototype

```
const TraceBlockInfo * llvm::MachineTraceMetrics::Ensemble::getDepthResources(const MachineBasicBlock *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920369"></a>

## llvm::MachineTraceMetrics::Ensemble::getHeightResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 324 · prototype

```
const TraceBlockInfo * llvm::MachineTraceMetrics::Ensemble::getHeightResources(const MachineBasicBlock *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920370"></a>

## llvm::MachineTraceMetrics::Ensemble::getProcResourceDepths

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 325 · prototype

```
ArrayRef<unsigned> llvm::MachineTraceMetrics::Ensemble::getProcResourceDepths(unsigned MBBNum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920371"></a>

## llvm::MachineTraceMetrics::Ensemble::getProcResourceHeights

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 326 · prototype

```
ArrayRef<unsigned> llvm::MachineTraceMetrics::Ensemble::getProcResourceHeights(unsigned MBBNum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920372"></a>

## llvm::MachineTraceMetrics::Ensemble::~Ensemble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 329 · prototype

```
llvm::MachineTraceMetrics::Ensemble::~Ensemble()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920373"></a>

## llvm::MachineTraceMetrics::Ensemble::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 330 · prototype

```
const char * llvm::MachineTraceMetrics::Ensemble::getName() const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920374"></a>

## llvm::MachineTraceMetrics::Ensemble::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 331 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::print(raw_ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920375"></a>

## llvm::MachineTraceMetrics::Ensemble::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 332 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::invalidate(const MachineBasicBlock * MBB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920376"></a>

## llvm::MachineTraceMetrics::Ensemble::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 333 · prototype

```
void llvm::MachineTraceMetrics::Ensemble::verify() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920377"></a>

## llvm::MachineTraceMetrics::Ensemble::getTrace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 337 · prototype

```
Trace llvm::MachineTraceMetrics::Ensemble::getTrace(const MachineBasicBlock * MBB)
```

Комментарий исходника

```
Get the trace that passes through MBB.
The trace is computed on demand.
```

<a id="sym-1920378"></a>

## llvm::MachineTraceMetrics::getEnsemble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 351 · prototype

```
Ensemble * llvm::MachineTraceMetrics::getEnsemble(Strategy)
```

Комментарий исходника

```
Get the trace ensemble representing the given trace selection strategy.
The returned Ensemble object is owned by the MachineTraceMetrics analysis,
and valid for the lifetime of the analysis pass.
```

<a id="sym-1920379"></a>

## llvm::MachineTraceMetrics::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 361 · prototype

```
void llvm::MachineTraceMetrics::invalidate(const MachineBasicBlock * MBB)
```

Комментарий исходника

```
Invalidate cached information about MBB. This must be called *before* MBB
is erased, or the CFG is otherwise changed.

This invalidates per-block information about resource usage for MBB only,
and it invalidates per-trace information for any trace that passes
through MBB.

Call Ensemble::getTrace() again to update any trace handles.
```

<a id="sym-1920380"></a>

## llvm::MachineTraceMetrics::getCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 379 · function

```
unsigned llvm::MachineTraceMetrics::getCycles(unsigned Scaled)
```

AST · строки 379–382

```
380 Объявляет — unsigned Factor = SchedModel.getLatencyFactor();
381 Возвращает (Scaled + Factor - 1) / Factor
```

<a id="sym-1920381"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 385 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineTraceMetrics::Trace & Tr)
```

Границы Ctags · строки 385–389

```
387 Вызывает Tr.print(OS)
388 Возвращает OS
```

<a id="sym-1920382"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineTraceMetrics.h, строка 391 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineTraceMetrics::Ensemble & En)
```

Границы Ctags · строки 391–395

```
393 Вызывает En.print(OS)
394 Возвращает OS
```

<a id="sym-1920383"></a>

## llvm::MVT::MVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 165 · function

```
LLVM_CONSTEXPR llvm::MVT::MVT()
```

Границы Ctags · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1920384"></a>

## llvm::MVT::MVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 166 · function

```
LLVM_CONSTEXPR llvm::MVT::MVT(SimpleValueType SVT)
```

Границы Ctags · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1920385"></a>

## llvm::MVT::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 168 · function

```
bool llvm::MVT::operator >(const MVT & S) const
```

Результат определяет оператор > для левого операнда SimpleTy и правого операнда S.SimpleTy.

AST · строки 168–168

```
168 Возвращает SimpleTy > S.SimpleTy
```

<a id="sym-1920386"></a>

## llvm::MVT::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 169 · function

```
bool llvm::MVT::operator <(const MVT & S) const
```

Результат определяет оператор < для левого операнда SimpleTy и правого операнда S.SimpleTy.

AST · строки 169–169

```
169 Возвращает SimpleTy < S.SimpleTy
```

<a id="sym-1920387"></a>

## llvm::MVT::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 170 · function

```
bool llvm::MVT::operator ==(const MVT & S) const
```

Результат определяет оператор == для левого операнда SimpleTy и правого операнда S.SimpleTy.

AST · строки 170–170

```
170 Возвращает SimpleTy == S.SimpleTy
```

<a id="sym-1920388"></a>

## llvm::MVT::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 171 · function

```
bool llvm::MVT::operator !=(const MVT & S) const
```

Результат определяет оператор != для левого операнда SimpleTy и правого операнда S.SimpleTy.

AST · строки 171–171

```
171 Возвращает SimpleTy != S.SimpleTy
```

<a id="sym-1920389"></a>

## llvm::MVT::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 172 · function

```
bool llvm::MVT::operator >=(const MVT & S) const
```

Результат определяет оператор >= для левого операнда SimpleTy и правого операнда S.SimpleTy.

AST · строки 172–172

```
172 Возвращает SimpleTy >= S.SimpleTy
```

<a id="sym-1920390"></a>

## llvm::MVT::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 173 · function

```
bool llvm::MVT::operator <=(const MVT & S) const
```

Результат определяет оператор <= для левого операнда SimpleTy и правого операнда S.SimpleTy.

AST · строки 173–173

```
173 Возвращает SimpleTy <= S.SimpleTy
```

<a id="sym-1920391"></a>

## llvm::MVT::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 176 · function

```
bool llvm::MVT::isValid() const
```

AST · строки 176–179

```
177 Возвращает (SimpleTy >= MVT::FIRST_VALUETYPE && SimpleTy < MVT::LAST_VALUETYPE)
```

<a id="sym-1920392"></a>

## llvm::MVT::isFloatingPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 182 · function

```
bool llvm::MVT::isFloatingPoint() const
```

AST · строки 182–187

```
183 Возвращает ((SimpleTy >= MVT::FIRST_FP_VALUETYPE && SimpleTy <= MVT::LAST_FP_VALUETYPE) || (SimpleTy >= MVT::FIRST_FP_VECTOR_VALUETYPE && SimpleTy <= MVT::LAST_FP_VECTOR_VALUETYPE))
```

<a id="sym-1920393"></a>

## llvm::MVT::isInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 190 · function

```
bool llvm::MVT::isInteger() const
```

AST · строки 190–195

```
191 Возвращает ((SimpleTy >= MVT::FIRST_INTEGER_VALUETYPE && SimpleTy <= MVT::LAST_INTEGER_VALUETYPE) || (SimpleTy >= MVT::FIRST_INTEGER_VECTOR_VALUETYPE && SimpleTy <= MVT::LAST_INTEGER_VECTOR_VALUETYPE))
```

<a id="sym-1920394"></a>

## llvm::MVT::isVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 198 · function

```
bool llvm::MVT::isVector() const
```

AST · строки 198–201

```
199 Возвращает (SimpleTy >= MVT::FIRST_VECTOR_VALUETYPE && SimpleTy <= MVT::LAST_VECTOR_VALUETYPE)
```

<a id="sym-1920395"></a>

## llvm::MVT::is16BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 204 · function

```
bool llvm::MVT::is16BitVector() const
```

AST · строки 204–207

```
205 Возвращает (SimpleTy == MVT::v2i8 || SimpleTy == MVT::v1i16 || SimpleTy == MVT::v16i1)
```

<a id="sym-1920396"></a>

## llvm::MVT::is32BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 210 · function

```
bool llvm::MVT::is32BitVector() const
```

AST · строки 210–214

```
211 Возвращает (SimpleTy == MVT::v4i8 || SimpleTy == MVT::v2i16 || SimpleTy == MVT::v1i32 || SimpleTy == MVT::v2f16 || SimpleTy == MVT::v1f32)
```

<a id="sym-1920397"></a>

## llvm::MVT::is64BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 217 · function

```
bool llvm::MVT::is64BitVector() const
```

AST · строки 217–222

```
218 Возвращает (SimpleTy == MVT::v8i8 || SimpleTy == MVT::v4i16 || SimpleTy == MVT::v2i32 || SimpleTy == MVT::v1i64 || SimpleTy == MVT::v4f16 || SimpleTy == MVT::v2f32 || SimpleTy == MVT::v1f64)
```

<a id="sym-1920398"></a>

## llvm::MVT::is128BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 225 · function

```
bool llvm::MVT::is128BitVector() const
```

AST · строки 225–230

```
226 Возвращает (SimpleTy == MVT::v16i8 || SimpleTy == MVT::v8i16 || SimpleTy == MVT::v4i32 || SimpleTy == MVT::v2i64 || SimpleTy == MVT::v1i128 || SimpleTy == MVT::v8f16 || SimpleTy == MVT::v4f32 || SimpleTy == MVT::v2f64)
```

<a id="sym-1920399"></a>

## llvm::MVT::is256BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 233 · function

```
bool llvm::MVT::is256BitVector() const
```

AST · строки 233–237

```
234 Возвращает (SimpleTy == MVT::v8f32 || SimpleTy == MVT::v4f64 || SimpleTy == MVT::v32i8 || SimpleTy == MVT::v16i16 || SimpleTy == MVT::v8i32 || SimpleTy == MVT::v4i64)
```

<a id="sym-1920400"></a>

## llvm::MVT::is512BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 240 · function

```
bool llvm::MVT::is512BitVector() const
```

AST · строки 240–244

```
241 Возвращает (SimpleTy == MVT::v8f64 || SimpleTy == MVT::v16f32 || SimpleTy == MVT::v64i8 || SimpleTy == MVT::v32i16 || SimpleTy == MVT::v8i64 || SimpleTy == MVT::v16i32)
```

<a id="sym-1920401"></a>

## llvm::MVT::is1024BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 247 · function

```
bool llvm::MVT::is1024BitVector() const
```

AST · строки 247–249

```
248 Возвращает (SimpleTy == MVT::v16i64)
```

<a id="sym-1920402"></a>

## llvm::MVT::isOverloaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 252 · function

```
bool llvm::MVT::isOverloaded() const
```

AST · строки 252–256

```
253 Возвращает (SimpleTy==MVT::Any || SimpleTy==MVT::iAny || SimpleTy==MVT::fAny || SimpleTy==MVT::vAny || SimpleTy==MVT::iPTRAny)
```

<a id="sym-1920403"></a>

## llvm::MVT::isPow2VectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 259 · function

```
bool llvm::MVT::isPow2VectorType() const
```

AST · строки 259–262

```
260 Объявляет — unsigned NElts = getVectorNumElements();
261 Возвращает !(NElts & (NElts - 1))
```

<a id="sym-1920404"></a>

## llvm::MVT::getPow2VectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 266 · function

```
MVT llvm::MVT::getPow2VectorType() const
```

AST · строки 266–273

```
267 Если (isPow2VectorType())
268   Возвращает *this
270 Объявляет — unsigned NElts = getVectorNumElements();
271 Объявляет — unsigned Pow2NElts = 1 << Log2_32_Ceil(NElts);
272 Возвращает MVT::getVectorVT(getVectorElementType(), Pow2NElts)
```

<a id="sym-1920405"></a>

## llvm::MVT::getScalarType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 277 · function

```
MVT llvm::MVT::getScalarType() const
```

AST · строки 277–279

```
278 Возвращает isVector() ? getVectorElementType() : *this
```

<a id="sym-1920406"></a>

## llvm::MVT::getVectorElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 281 · function

```
MVT llvm::MVT::getVectorElementType() const
```

AST · строки 281–328

```
282 Выбор ветви — switch (SimpleTy)
283   Ветка default
284     Вызывает llvm_unreachable("Not a vector MVT!")
285   Ветка v2i1
286   Ветка v4i1
287   Ветка v8i1
288   Ветка v16i1
289   Ветка v32i1
290   Ветка v64i1
290     Возвращает i1
291   Ветка v1i8
292   Ветка v2i8
293   Ветка v4i8
294   Ветка v8i8
295   Ветка v16i8
296   Ветка v32i8
297   Ветка v64i8
297     Возвращает i8
298   Ветка v1i16
299   Ветка v2i16
300   Ветка v4i16
301   Ветка v8i16
302   Ветка v16i16
303   Ветка v32i16
303     Возвращает i16
304   Ветка v1i32
305   Ветка v2i32
306   Ветка v4i32
307   Ветка v8i32
308   Ветка v16i32
308     Возвращает i32
309   Ветка v1i64
310   Ветка v2i64
311   Ветка v4i64
312   Ветка v8i64
313   Ветка v16i64
313     Возвращает i64
314   Ветка v1i128
314     Возвращает i128
315   Ветка v2f16
316   Ветка v4f16
317   Ветка v8f16
317     Возвращает f16
318   Ветка v1f32
319   Ветка v2f32
320   Ветка v4f32
321   Ветка v8f32
322   Ветка v16f32
322     Возвращает f32
323   Ветка v1f64
324   Ветка v2f64
325   Ветка v4f64
326   Ветка v8f64
326     Возвращает f64
```

<a id="sym-1920407"></a>

## llvm::MVT::getVectorNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 330 · function

```
unsigned llvm::MVT::getVectorNumElements() const
```

AST · строки 330–377

```
331 Выбор ветви — switch (SimpleTy)
332   Ветка default
333     Вызывает llvm_unreachable("Not a vector MVT!")
334   Ветка v32i1
335   Ветка v32i8
336   Ветка v32i16
336     Возвращает 32
337   Ветка v64i1
338   Ветка v64i8
338     Возвращает 64
339   Ветка v16i1
340   Ветка v16i8
341   Ветка v16i16
342   Ветка v16i32
343   Ветка v16i64
344   Ветка v16f32
344     Возвращает 16
345   Ветка v8i1
346   Ветка v8i8
347   Ветка v8i16
348   Ветка v8i32
349   Ветка v8i64
350   Ветка v8f16
351   Ветка v8f32
352   Ветка v8f64
352     Возвращает 8
353   Ветка v4i1
354   Ветка v4i8
355   Ветка v4i16
356   Ветка v4i32
357   Ветка v4i64
358   Ветка v4f16
359   Ветка v4f32
360   Ветка v4f64
360     Возвращает 4
361   Ветка v2i1
362   Ветка v2i8
363   Ветка v2i16
364   Ветка v2i32
365   Ветка v2i64
366   Ветка v2f16
367   Ветка v2f32
368   Ветка v2f64
368     Возвращает 2
369   Ветка v1i8
370   Ветка v1i16
371   Ветка v1i32
372   Ветка v1i64
373   Ветка v1i128
374   Ветка v1f32
375   Ветка v1f64
375     Возвращает 1
```

<a id="sym-1920408"></a>

## llvm::MVT::getSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 379 · function

```
unsigned llvm::MVT::getSizeInBits() const
```

AST · строки 379–451

```
380 Выбор ветви — switch (SimpleTy)
381   Ветка default
382     Вызывает llvm_unreachable("getSizeInBits called on extended MVT.")
383   Ветка Other
384     Вызывает llvm_unreachable("Value type is non-standard value, Other.")
385   Ветка iPTR
386     Вызывает llvm_unreachable("Value type size is target-dependent. Ask TLI.")
387   Ветка iPTRAny
388   Ветка iAny
389   Ветка fAny
390   Ветка vAny
391   Ветка Any
392     Вызывает llvm_unreachable("Value type is overloaded.")
393   Ветка Metadata
394     Вызывает llvm_unreachable("Value type is metadata.")
395   Ветка i1
395     Возвращает 1
396   Ветка v2i1
396     Возвращает 2
397   Ветка v4i1
397     Возвращает 4
398   Ветка i8
399   Ветка v1i8
400   Ветка v8i1
400     Возвращает 8
401   Ветка i16
402   Ветка f16
403   Ветка v16i1
404   Ветка v2i8
405   Ветка v1i16
405     Возвращает 16
406   Ветка f32
407   Ветка i32
408   Ветка v32i1
409   Ветка v4i8
410   Ветка v2i16
411   Ветка v2f16
412   Ветка v1f32
413   Ветка v1i32
413     Возвращает 32
414   Ветка x86mmx
415   Ветка f64
416   Ветка i64
417   Ветка v64i1
418   Ветка v8i8
419   Ветка v4i16
420   Ветка v2i32
421   Ветка v1i64
422   Ветка v4f16
423   Ветка v2f32
424   Ветка v1f64
424     Возвращает 64
425   Ветка f80
425     Возвращает 80
426   Ветка f128
427   Ветка ppcf128
428   Ветка i128
429   Ветка v16i8
430   Ветка v8i16
431   Ветка v4i32
432   Ветка v2i64
433   Ветка v1i128
434   Ветка v8f16
435   Ветка v4f32
436   Ветка v2f64
436     Возвращает 128
437   Ветка v32i8
438   Ветка v16i16
439   Ветка v8i32
440   Ветка v4i64
441   Ветка v8f32
442   Ветка v4f64
442     Возвращает 256
443   Ветка v64i8
444   Ветка v32i16
445   Ветка v16i32
446   Ветка v8i64
447   Ветка v16f32
448   Ветка v8f64
448     Возвращает 512
449   Ветка v16i64
449     Возвращает 1024
```

<a id="sym-1920409"></a>

## llvm::MVT::getScalarSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 453 · function

```
unsigned llvm::MVT::getScalarSizeInBits() const
```

AST · строки 453–455

```
454 Возвращает getScalarType().getSizeInBits()
```

<a id="sym-1920410"></a>

## llvm::MVT::getStoreSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 459 · function

```
unsigned llvm::MVT::getStoreSize() const
```

AST · строки 459–461

```
460 Возвращает (getSizeInBits() + 7) / 8
```

<a id="sym-1920411"></a>

## llvm::MVT::getStoreSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 465 · function

```
unsigned llvm::MVT::getStoreSizeInBits() const
```

AST · строки 465–467

```
466 Возвращает getStoreSize() * 8
```

<a id="sym-1920412"></a>

## llvm::MVT::bitsGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 470 · function

```
bool llvm::MVT::bitsGT(MVT VT) const
```

AST · строки 470–472

```
471 Возвращает getSizeInBits() > VT.getSizeInBits()
```

<a id="sym-1920413"></a>

## llvm::MVT::bitsGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 475 · function

```
bool llvm::MVT::bitsGE(MVT VT) const
```

AST · строки 475–477

```
476 Возвращает getSizeInBits() >= VT.getSizeInBits()
```

<a id="sym-1920414"></a>

## llvm::MVT::bitsLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 480 · function

```
bool llvm::MVT::bitsLT(MVT VT) const
```

AST · строки 480–482

```
481 Возвращает getSizeInBits() < VT.getSizeInBits()
```

<a id="sym-1920415"></a>

## llvm::MVT::bitsLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 485 · function

```
bool llvm::MVT::bitsLE(MVT VT) const
```

AST · строки 485–487

```
486 Возвращает getSizeInBits() <= VT.getSizeInBits()
```

<a id="sym-1920416"></a>

## llvm::MVT::getFloatingPointVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 490 · function

```
MVT llvm::MVT::getFloatingPointVT(unsigned BitWidth)
```

AST · строки 490–505

```
491 Выбор ветви — switch (BitWidth)
492   Ветка default
493     Вызывает llvm_unreachable("Bad bit width!")
494   Ветка 16
495     Возвращает MVT::f16
496   Ветка 32
497     Возвращает MVT::f32
498   Ветка 64
499     Возвращает MVT::f64
500   Ветка 80
501     Возвращает MVT::f80
502   Ветка 128
503     Возвращает MVT::f128
```

<a id="sym-1920417"></a>

## llvm::MVT::getIntegerVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 507 · function

```
MVT llvm::MVT::getIntegerVT(unsigned BitWidth)
```

AST · строки 507–524

```
508 Выбор ветви — switch (BitWidth)
509   Ветка default
510     Возвращает (MVT::SimpleValueType)(MVT::INVALID_SIMPLE_VALUE_TYPE)
511   Ветка 1
512     Возвращает MVT::i1
513   Ветка 8
514     Возвращает MVT::i8
515   Ветка 16
516     Возвращает MVT::i16
517   Ветка 32
518     Возвращает MVT::i32
519   Ветка 64
520     Возвращает MVT::i64
521   Ветка 128
522     Возвращает MVT::i128
```

<a id="sym-1920418"></a>

## llvm::MVT::getVectorVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 526 · function

```
MVT llvm::MVT::getVectorVT(MVT VT,unsigned NumElements)
```

AST · строки 526–592

```
527 Выбор ветви — switch (VT.SimpleTy)
528   Ветка default
529     Выходит из ближайшего цикла или switch — break;
530   Ветка MVT::i1
531     Если (NumElements == 2)
531       Возвращает MVT::v2i1
532     Если (NumElements == 4)
532       Возвращает MVT::v4i1
533     Если (NumElements == 8)
533       Возвращает MVT::v8i1
534     Если (NumElements == 16)
534       Возвращает MVT::v16i1
535     Если (NumElements == 32)
535       Возвращает MVT::v32i1
536     Если (NumElements == 64)
536       Возвращает MVT::v64i1
537     Выходит из ближайшего цикла или switch — break;
538   Ветка MVT::i8
539     Если (NumElements == 1)
539       Возвращает MVT::v1i8
540     Если (NumElements == 2)
540       Возвращает MVT::v2i8
541     Если (NumElements == 4)
541       Возвращает MVT::v4i8
542     Если (NumElements == 8)
542       Возвращает MVT::v8i8
543     Если (NumElements == 16)
543       Возвращает MVT::v16i8
544     Если (NumElements == 32)
544       Возвращает MVT::v32i8
545     Если (NumElements == 64)
545       Возвращает MVT::v64i8
546     Выходит из ближайшего цикла или switch — break;
547   Ветка MVT::i16
548     Если (NumElements == 1)
548       Возвращает MVT::v1i16
549     Если (NumElements == 2)
549       Возвращает MVT::v2i16
550     Если (NumElements == 4)
550       Возвращает MVT::v4i16
551     Если (NumElements == 8)
551       Возвращает MVT::v8i16
552     Если (NumElements == 16)
552       Возвращает MVT::v16i16
553     Если (NumElements == 32)
553       Возвращает MVT::v32i16
554     Выходит из ближайшего цикла или switch — break;
555   Ветка MVT::i32
556     Если (NumElements == 1)
556       Возвращает MVT::v1i32
557     Если (NumElements == 2)
557       Возвращает MVT::v2i32
558     Если (NumElements == 4)
558       Возвращает MVT::v4i32
559     Если (NumElements == 8)
559       Возвращает MVT::v8i32
560     Если (NumElements == 16)
560       Возвращает MVT::v16i32
561     Выходит из ближайшего цикла или switch — break;
562   Ветка MVT::i64
563     Если (NumElements == 1)
563       Возвращает MVT::v1i64
564     Если (NumElements == 2)
564       Возвращает MVT::v2i64
565     Если (NumElements == 4)
565       Возвращает MVT::v4i64
566     Если (NumElements == 8)
566       Возвращает MVT::v8i64
567     Если (NumElements == 16)
567       Возвращает MVT::v16i64
568     Выходит из ближайшего цикла или switch — break;
569   Ветка MVT::i128
570     Если (NumElements == 1)
570       Возвращает MVT::v1i128
571     Выходит из ближайшего цикла или switch — break;
572   Ветка MVT::f16
573     Если (NumElements == 2)
573       Возвращает MVT::v2f16
574     Если (NumElements == 4)
574       Возвращает MVT::v4f16
575     Если (NumElements == 8)
575       Возвращает MVT::v8f16
576     Выходит из ближайшего цикла или switch — break;
577   Ветка MVT::f32
578     Если (NumElements == 1)
578       Возвращает MVT::v1f32
579     Если (NumElements == 2)
579       Возвращает MVT::v2f32
580     Если (NumElements == 4)
580       Возвращает MVT::v4f32
581     Если (NumElements == 8)
581       Возвращает MVT::v8f32
582     Если (NumElements == 16)
582       Возвращает MVT::v16f32
583     Выходит из ближайшего цикла или switch — break;
584   Ветка MVT::f64
585     Если (NumElements == 1)
585       Возвращает MVT::v1f64
586     Если (NumElements == 2)
586       Возвращает MVT::v2f64
587     Если (NumElements == 4)
587       Возвращает MVT::v4f64
588     Если (NumElements == 8)
588       Возвращает MVT::v8f64
589     Выходит из ближайшего цикла или switch — break;
591 Возвращает (MVT::SimpleValueType)(MVT::INVALID_SIMPLE_VALUE_TYPE)
```

<a id="sym-1920419"></a>

## llvm::MVT::getVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 597 · prototype

```
MVT llvm::MVT::getVT(Type * Ty,bool HandleUnknown=false)
```

Комментарий исходника

```
Return the value type corresponding to the specified type.  This returns
all pointers as iPTR.  If HandleUnknown is true, unknown types are
returned as Other, otherwise they are invalid.
```

<a id="sym-1920420"></a>

## llvm::MVT::mvt_iterator::mvt_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 603 · function

```
llvm::MVT::mvt_iterator::mvt_iterator(SimpleValueType VT)
```

AST · строки 603–603

```
603 Инициализирует — : VT(VT)
603 Пустое тело функции.
```

<a id="sym-1920421"></a>

## llvm::MVT::mvt_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 604 · function

```
MVT llvm::MVT::mvt_iterator::operator *() const
```

AST · строки 604–604

```
604 Возвращает VT
```

<a id="sym-1920422"></a>

## llvm::MVT::mvt_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 605 · function

```
bool llvm::MVT::mvt_iterator::operator !=(const mvt_iterator & LHS) const
```

Результат определяет оператор != для левого операнда VT и правого операнда LHS.VT.

AST · строки 605–605

```
605 Возвращает VT != LHS.VT
```

<a id="sym-1920423"></a>

## llvm::MVT::mvt_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 606 · function

```
mvt_iterator & llvm::MVT::mvt_iterator::operator ++()
```

Границы Ctags · строки 606–611

```
607 Записывает в VT значение (MVT::SimpleValueType)((int)VT + 1)
608 Вызывает assert((int)VT <= MVT::MAX_ALLOWED_VALUETYPE && "MVT iterator overflowed.")
610 Возвращает *this
```

<a id="sym-1920424"></a>

## llvm::MVT::all_valuetypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 619 · function

```
mvt_range llvm::MVT::all_valuetypes()
```

Возвращает результат mvt_range с аргументами MVT::FIRST_VALUETYPE, MVT::LAST_VALUETYPE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–621

```
620 Возвращает mvt_range(MVT::FIRST_VALUETYPE, MVT::LAST_VALUETYPE)
```

<a id="sym-1920425"></a>

## llvm::MVT::integer_valuetypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 622 · function

```
mvt_range llvm::MVT::integer_valuetypes()
```

AST · строки 622–625

```
623 Возвращает mvt_range(MVT::FIRST_INTEGER_VALUETYPE, (MVT::SimpleValueType)(MVT::LAST_INTEGER_VALUETYPE + 1))
```

<a id="sym-1920426"></a>

## llvm::MVT::fp_valuetypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 626 · function

```
mvt_range llvm::MVT::fp_valuetypes()
```

AST · строки 626–629

```
627 Возвращает mvt_range(MVT::FIRST_FP_VALUETYPE, (MVT::SimpleValueType)(MVT::LAST_FP_VALUETYPE + 1))
```

<a id="sym-1920427"></a>

## llvm::MVT::vector_valuetypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 630 · function

```
mvt_range llvm::MVT::vector_valuetypes()
```

AST · строки 630–633

```
631 Возвращает mvt_range(MVT::FIRST_VECTOR_VALUETYPE, (MVT::SimpleValueType)(MVT::LAST_VECTOR_VALUETYPE + 1))
```

<a id="sym-1920428"></a>

## llvm::MVT::integer_vector_valuetypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 634 · function

```
mvt_range llvm::MVT::integer_vector_valuetypes()
```

AST · строки 634–638

```
635 Возвращает mvt_range( MVT::FIRST_INTEGER_VECTOR_VALUETYPE, (MVT::SimpleValueType)(MVT::LAST_INTEGER_VECTOR_VALUETYPE + 1))
```

<a id="sym-1920429"></a>

## llvm::MVT::fp_vector_valuetypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineValueType.h, строка 639 · function

```
mvt_range llvm::MVT::fp_vector_valuetypes()
```

AST · строки 639–643

```
640 Возвращает mvt_range( MVT::FIRST_FP_VECTOR_VALUETYPE, (MVT::SimpleValueType)(MVT::LAST_FP_VECTOR_VALUETYPE + 1))
```

<a id="sym-1920430"></a>

## llvm::PBQP::ValuePool::PoolEntry::PoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 38 · function

```
llvm::PBQP::ValuePool::PoolEntry::PoolEntry(ValuePool & Pool,ValueKeyT Value)
```

AST · строки 38–39

```
39 Инициализирует — : Pool(Pool), Value(std::move(Value))
39 Пустое тело функции.
```

<a id="sym-1920431"></a>

## llvm::PBQP::ValuePool::PoolEntry::~PoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 40 · function

```
llvm::PBQP::ValuePool::PoolEntry::~PoolEntry()
```

Передаёт управление Pool.removeEntry с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает Pool.removeEntry(this)
```

<a id="sym-1920432"></a>

## llvm::PBQP::ValuePool::PoolEntry::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 41 · function

```
const ValueT & llvm::PBQP::ValuePool::PoolEntry::getValue() const
```

Границы Ctags · строки 41–41

```
41 Возвращает Value
```

<a id="sym-1920433"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 49 · function

```
PoolEntry * llvm::PBQP::ValuePool::PoolEntryDSInfo::getEmptyKey()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–49

```
49 Возвращает nullptr
```

<a id="sym-1920434"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 51 · function

```
PoolEntry * llvm::PBQP::ValuePool::PoolEntryDSInfo::getTombstoneKey()
```

AST · строки 51–53

```
52 Возвращает reinterpret_cast<PoolEntry*>(static_cast<uintptr_t>(1))
```

<a id="sym-1920435"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 56 · function

```
unsigned llvm::PBQP::ValuePool::PoolEntryDSInfo::getHashValue(const ValueKeyT & C)
```

Возвращает результат hash_value с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает hash_value(C)
```

<a id="sym-1920436"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 60 · function

```
unsigned llvm::PBQP::ValuePool::PoolEntryDSInfo::getHashValue(PoolEntry * P)
```

AST · строки 60–62

```
61 Возвращает getHashValue(P->getValue())
```

<a id="sym-1920437"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 64 · function

```
unsigned llvm::PBQP::ValuePool::PoolEntryDSInfo::getHashValue(const PoolEntry * P)
```

AST · строки 64–66

```
65 Возвращает getHashValue(P->getValue())
```

<a id="sym-1920438"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 70 · function

```
bool llvm::PBQP::ValuePool::PoolEntryDSInfo::isEqual(const ValueKeyT1 & C1,const ValueKeyT2 & C2)
```

Результат определяет оператор == для левого операнда C1 и правого операнда C2.

AST · строки 70–72

```
71 Возвращает C1 == C2
```

<a id="sym-1920439"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 75 · function

```
bool llvm::PBQP::ValuePool::PoolEntryDSInfo::isEqual(const ValueKeyT & C,PoolEntry * P)
```

AST · строки 75–79

```
76 Если (P == getEmptyKey() || P == getTombstoneKey())
77   Возвращает false
78 Возвращает isEqual(C, P->getValue())
```

<a id="sym-1920440"></a>

## llvm::PBQP::ValuePool::PoolEntryDSInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 81 · function

```
bool llvm::PBQP::ValuePool::PoolEntryDSInfo::isEqual(PoolEntry * P1,PoolEntry * P2)
```

AST · строки 81–85

```
82 Если (P1 == getEmptyKey() || P1 == getTombstoneKey())
83   Возвращает P1 == P2
84 Возвращает isEqual(P1->getValue(), P2)
```

<a id="sym-1920441"></a>

## llvm::PBQP::ValuePool::removeEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 93 · function

```
void llvm::PBQP::ValuePool::removeEntry(PoolEntry * P)
```

Передаёт управление EntrySet.erase с аргументами P. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает EntrySet.erase(P)
```

<a id="sym-1920442"></a>

## llvm::PBQP::ValuePool::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 96 · function

```
PoolRef llvm::PBQP::ValuePool::getValue(ValueKeyT ValueKey)
```

AST · строки 96–105

```
97 Объявляет — typename EntrySetT::iterator I = EntrySet.find_as(ValueKey);
99 Если (I != EntrySet.end())
100   Возвращает PoolRef((*I)->shared_from_this(), &(*I)->getValue())
102 Объявляет — auto P = std::make_shared<PoolEntry>(*this, std::move(ValueKey));
103 Вызывает EntrySet.insert(P.get())
104 Возвращает PoolRef(std::move(P), &P->getValue())
```

<a id="sym-1920443"></a>

## llvm::PBQP::PoolCostAllocator::getVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 120 · function

```
VectorPtr llvm::PBQP::PoolCostAllocator::getVector(VectorKeyT v)
```

AST · строки 120–120

```
120 Возвращает VectorPool.getValue(std::move(v))
```

<a id="sym-1920444"></a>

## llvm::PBQP::PoolCostAllocator::getMatrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/CostAllocator.h, строка 123 · function

```
MatrixPtr llvm::PBQP::PoolCostAllocator::getMatrix(MatrixKeyT m)
```

AST · строки 123–123

```
123 Возвращает MatrixPool.getValue(std::move(m))
```

<a id="sym-1920445"></a>

## llvm::PBQP::GraphBase::invalidNodeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 35 · function

```
NodeId llvm::PBQP::GraphBase::invalidNodeId()
```

AST · строки 35–37

```
36 Возвращает std::numeric_limits<NodeId>::max()
```

<a id="sym-1920446"></a>

## llvm::PBQP::GraphBase::invalidEdgeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 40 · function

```
EdgeId llvm::PBQP::GraphBase::invalidEdgeId()
```

AST · строки 40–42

```
41 Возвращает std::numeric_limits<EdgeId>::max()
```

<a id="sym-1920447"></a>

## llvm::PBQP::Graph::NodeEntry::getInvalidAdjEdgeIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 71 · function

```
AdjEdgeIdx llvm::PBQP::Graph::NodeEntry::getInvalidAdjEdgeIdx()
```

AST · строки 71–73

```
72 Возвращает std::numeric_limits<AdjEdgeIdx>::max()
```

<a id="sym-1920448"></a>

## llvm::PBQP::Graph::NodeEntry::NodeEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 75 · function

```
llvm::PBQP::Graph::NodeEntry::NodeEntry(VectorPtr Costs)
```

AST · строки 75–75

```
75 Инициализирует — : Costs(Costs)
75 Пустое тело функции.
```

<a id="sym-1920449"></a>

## llvm::PBQP::Graph::NodeEntry::addAdjEdgeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 77 · function

```
AdjEdgeIdx llvm::PBQP::Graph::NodeEntry::addAdjEdgeId(EdgeId EId)
```

AST · строки 77–81

```
78 Объявляет — AdjEdgeIdx Idx = AdjEdgeIds.size();
79 Вызывает AdjEdgeIds.push_back(EId)
80 Возвращает Idx
```

<a id="sym-1920450"></a>

## llvm::PBQP::Graph::NodeEntry::removeAdjEdgeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 83 · function

```
void llvm::PBQP::Graph::NodeEntry::removeAdjEdgeId(Graph & G,NodeId ThisNId,AdjEdgeIdx Idx)
```

AST · строки 83–93

```
90 Вызывает G.getEdge(AdjEdgeIds.back()).setAdjEdgeIdx(ThisNId, Idx)
91 Записывает в AdjEdgeIds[Idx] значение AdjEdgeIds.back()
92 Вызывает AdjEdgeIds.pop_back()
```

<a id="sym-1920451"></a>

## llvm::PBQP::Graph::NodeEntry::getAdjEdgeIds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 95 · function

```
const AdjEdgeList & llvm::PBQP::Graph::NodeEntry::getAdjEdgeIds() const
```

Границы Ctags · строки 95–95

```
95 Возвращает AdjEdgeIds
```

<a id="sym-1920452"></a>

## llvm::PBQP::Graph::EdgeEntry::EdgeEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 105 · function

```
llvm::PBQP::Graph::EdgeEntry::EdgeEntry(NodeId N1Id,NodeId N2Id,MatrixPtr Costs)
```

AST · строки 105–111

```
106 Инициализирует — : Costs(Costs)
107 Записывает в NIds[0] значение N1Id
108 Записывает в NIds[1] значение N2Id
109 Записывает в ThisEdgeAdjIdxs[0] значение NodeEntry::getInvalidAdjEdgeIdx()
110 Записывает в ThisEdgeAdjIdxs[1] значение NodeEntry::getInvalidAdjEdgeIdx()
```

<a id="sym-1920453"></a>

## llvm::PBQP::Graph::EdgeEntry::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 113 · function

```
void llvm::PBQP::Graph::EdgeEntry::invalidate()
```

AST · строки 113–118

```
114 Записывает в NIds[0] значение NIds[1] = Graph::invalidNodeId()
115 Записывает в ThisEdgeAdjIdxs[0] значение ThisEdgeAdjIdxs[1] = NodeEntry::getInvalidAdjEdgeIdx()
117 Записывает в Costs значение nullptr
```

<a id="sym-1920454"></a>

## llvm::PBQP::Graph::EdgeEntry::connectToN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 120 · function

```
void llvm::PBQP::Graph::EdgeEntry::connectToN(Graph & G,EdgeId ThisEdgeId,unsigned NIdx)
```

AST · строки 120–125

```
121 Вызывает assert(ThisEdgeAdjIdxs[NIdx] == NodeEntry::getInvalidAdjEdgeIdx() && "Edge already connected to NIds[NIdx].")
123 Объявляет — NodeEntry &N = G.getNode(NIds[NIdx]);
124 Записывает в ThisEdgeAdjIdxs[NIdx] значение N.addAdjEdgeId(ThisEdgeId)
```

<a id="sym-1920455"></a>

## llvm::PBQP::Graph::EdgeEntry::connectTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 127 · function

```
void llvm::PBQP::Graph::EdgeEntry::connectTo(Graph & G,EdgeId ThisEdgeId,NodeId NId)
```

AST · строки 127–134

```
128 Если (NId == NIds[0])
129   Вызывает connectToN(G, ThisEdgeId, 0)
130 Иначе
131   Вызывает assert(NId == NIds[1] && "Edge does not connect NId.")
132   Вызывает connectToN(G, ThisEdgeId, 1)
```

<a id="sym-1920456"></a>

## llvm::PBQP::Graph::EdgeEntry::connect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 136 · function

```
void llvm::PBQP::Graph::EdgeEntry::connect(Graph & G,EdgeId ThisEdgeId)
```

AST · строки 136–139

```
137 Вызывает connectToN(G, ThisEdgeId, 0)
138 Вызывает connectToN(G, ThisEdgeId, 1)
```

<a id="sym-1920457"></a>

## llvm::PBQP::Graph::EdgeEntry::setAdjEdgeIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 141 · function

```
void llvm::PBQP::Graph::EdgeEntry::setAdjEdgeIdx(NodeId NId,typename NodeEntry::AdjEdgeIdx NewIdx)
```

AST · строки 141–148

```
142 Если (NId == NIds[0])
143   Записывает в ThisEdgeAdjIdxs[0] значение NewIdx
144 Иначе
145   Вызывает assert(NId == NIds[1] && "Edge not connected to NId")
146   Записывает в ThisEdgeAdjIdxs[1] значение NewIdx
```

<a id="sym-1920458"></a>

## llvm::PBQP::Graph::EdgeEntry::disconnectFromN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 150 · function

```
void llvm::PBQP::Graph::EdgeEntry::disconnectFromN(Graph & G,unsigned NIdx)
```

AST · строки 150–156

```
151 Вызывает assert(ThisEdgeAdjIdxs[NIdx] != NodeEntry::getInvalidAdjEdgeIdx() && "Edge not connected to NIds[NIdx].")
153 Объявляет — NodeEntry &N = G.getNode(NIds[NIdx]);
154 Вызывает N.removeAdjEdgeId(G, NIds[NIdx], ThisEdgeAdjIdxs[NIdx])
155 Записывает в ThisEdgeAdjIdxs[NIdx] значение NodeEntry::getInvalidAdjEdgeIdx()
```

<a id="sym-1920459"></a>

## llvm::PBQP::Graph::EdgeEntry::disconnectFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 158 · function

```
void llvm::PBQP::Graph::EdgeEntry::disconnectFrom(Graph & G,NodeId NId)
```

AST · строки 158–165

```
159 Если (NId == NIds[0])
160   Вызывает disconnectFromN(G, 0)
161 Иначе
162   Вызывает assert(NId == NIds[1] && "Edge does not connect NId")
163   Вызывает disconnectFromN(G, 1)
```

<a id="sym-1920460"></a>

## llvm::PBQP::Graph::EdgeEntry::getN1Id

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 167 · function

```
NodeId llvm::PBQP::Graph::EdgeEntry::getN1Id() const
```

Возвращает результат индексирования NIds значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа NIds.

AST · строки 167–167

```
167 Возвращает NIds[0]
```

<a id="sym-1920461"></a>

## llvm::PBQP::Graph::EdgeEntry::getN2Id

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 168 · function

```
NodeId llvm::PBQP::Graph::EdgeEntry::getN2Id() const
```

Возвращает результат индексирования NIds значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа NIds.

AST · строки 168–168

```
168 Возвращает NIds[1]
```

<a id="sym-1920462"></a>

## llvm::PBQP::Graph::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 194 · function

```
NodeEntry & llvm::PBQP::Graph::getNode(NodeId NId)
```

Границы Ctags · строки 194–197

```
195 Вызывает assert(NId < Nodes.size() && "Out of bound NodeId")
196 Возвращает Nodes[NId]
```

<a id="sym-1920463"></a>

## llvm::PBQP::Graph::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 198 · function

```
const NodeEntry & llvm::PBQP::Graph::getNode(NodeId NId) const
```

Границы Ctags · строки 198–201

```
199 Вызывает assert(NId < Nodes.size() && "Out of bound NodeId")
200 Возвращает Nodes[NId]
```

<a id="sym-1920464"></a>

## llvm::PBQP::Graph::getEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 203 · function

```
EdgeEntry & llvm::PBQP::Graph::getEdge(EdgeId EId)
```

Возвращает результат индексирования Edges значением EId. Проверка допустимости индекса внутри оператора [] зависит от типа Edges.

Границы Ctags · строки 203–203

```
203 Возвращает Edges[EId]
```

<a id="sym-1920465"></a>

## llvm::PBQP::Graph::getEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 204 · function

```
const EdgeEntry & llvm::PBQP::Graph::getEdge(EdgeId EId) const
```

Возвращает результат индексирования Edges значением EId. Проверка допустимости индекса внутри оператора [] зависит от типа Edges.

Границы Ctags · строки 204–204

```
204 Возвращает Edges[EId]
```

<a id="sym-1920466"></a>

## llvm::PBQP::Graph::addConstructedNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 206 · function

```
NodeId llvm::PBQP::Graph::addConstructedNode(NodeEntry N)
```

AST · строки 206–217

```
207 Объявляет — NodeId NId = 0;
208 Если (!FreeNodeIds.empty())
209   Записывает в NId значение FreeNodeIds.back()
210   Вызывает FreeNodeIds.pop_back()
211   Записывает в Nodes[NId] значение std::move(N)
212 Иначе
213   Записывает в NId значение Nodes.size()
214   Вызывает Nodes.push_back(std::move(N))
216 Возвращает NId
```

<a id="sym-1920467"></a>

## llvm::PBQP::Graph::addConstructedEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 219 · function

```
EdgeId llvm::PBQP::Graph::addConstructedEdge(EdgeEntry E)
```

AST · строки 219–237

```
220 Вызывает assert(findEdge(E.getN1Id(), E.getN2Id()) == invalidEdgeId() && "Attempt to add duplicate edge.")
222 Объявляет — EdgeId EId = 0;
223 Если (!FreeEdgeIds.empty())
224   Записывает в EId значение FreeEdgeIds.back()
225   Вызывает FreeEdgeIds.pop_back()
226   Записывает в Edges[EId] значение std::move(E)
227 Иначе
228   Записывает в EId значение Edges.size()
229   Вызывает Edges.push_back(std::move(E))
232 Объявляет — EdgeEntry &NE = getEdge(EId);
235 Вызывает NE.connect(*this, EId)
236 Возвращает EId
```

<a id="sym-1920468"></a>

## llvm::PBQP::Graph::Graph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 239 · function

```
llvm::PBQP::Graph::Graph(const Graph & Other)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1920469"></a>

## llvm::PBQP::Graph::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 240 · function

```
void llvm::PBQP::Graph::operator =(const Graph & Other)
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-1920470"></a>

## llvm::PBQP::Graph::NodeItr::NodeItr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 254 · function

```
llvm::PBQP::Graph::NodeItr::NodeItr(NodeId CurNId,const Graph & G)
```

AST · строки 254–257

```
255 Инициализирует — : CurNId(CurNId), EndNId(G.Nodes.size()), FreeNodeIds(G.FreeNodeIds)
256 Записывает в this->CurNId значение findNextInUse(CurNId)
```

<a id="sym-1920471"></a>

## llvm::PBQP::Graph::NodeItr::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 259 · function

```
bool llvm::PBQP::Graph::NodeItr::operator ==(const NodeItr & O) const
```

Результат определяет оператор == для левого операнда CurNId и правого операнда O.CurNId.

AST · строки 259–259

```
259 Возвращает CurNId == O.CurNId
```

<a id="sym-1920472"></a>

## llvm::PBQP::Graph::NodeItr::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 260 · function

```
bool llvm::PBQP::Graph::NodeItr::operator !=(const NodeItr & O) const
```

AST · строки 260–260

```
260 Возвращает !(*this == O)
```

<a id="sym-1920473"></a>

## llvm::PBQP::Graph::NodeItr::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 261 · function

```
NodeItr & llvm::PBQP::Graph::NodeItr::operator ++()
```

Границы Ctags · строки 261–261

```
261 Записывает в CurNId значение findNextInUse(++CurNId)
261 Возвращает *this
```

<a id="sym-1920474"></a>

## llvm::PBQP::Graph::NodeItr::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 262 · function

```
NodeId llvm::PBQP::Graph::NodeItr::operator *() const
```

AST · строки 262–262

```
262 Возвращает CurNId
```

<a id="sym-1920475"></a>

## llvm::PBQP::Graph::NodeItr::findNextInUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 265 · function

```
NodeId llvm::PBQP::Graph::NodeItr::findNextInUse(NodeId NId) const
```

AST · строки 265–272

```
266 Цикл с условием — while (NId < EndNId && std::find(FreeNodeIds.begin(), FreeNodeIds.end(), NId) != FreeNodeIds.end())
269   Операция — ++NId
271 Возвращает NId
```

<a id="sym-1920476"></a>

## llvm::PBQP::Graph::EdgeItr::EdgeItr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 280 · function

```
llvm::PBQP::Graph::EdgeItr::EdgeItr(EdgeId CurEId,const Graph & G)
```

AST · строки 280–283

```
281 Инициализирует — : CurEId(CurEId), EndEId(G.Edges.size()), FreeEdgeIds(G.FreeEdgeIds)
282 Записывает в this->CurEId значение findNextInUse(CurEId)
```

<a id="sym-1920477"></a>

## llvm::PBQP::Graph::EdgeItr::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 285 · function

```
bool llvm::PBQP::Graph::EdgeItr::operator ==(const EdgeItr & O) const
```

Результат определяет оператор == для левого операнда CurEId и правого операнда O.CurEId.

AST · строки 285–285

```
285 Возвращает CurEId == O.CurEId
```

<a id="sym-1920478"></a>

## llvm::PBQP::Graph::EdgeItr::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 286 · function

```
bool llvm::PBQP::Graph::EdgeItr::operator !=(const EdgeItr & O) const
```

AST · строки 286–286

```
286 Возвращает !(*this == O)
```

<a id="sym-1920479"></a>

## llvm::PBQP::Graph::EdgeItr::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 287 · function

```
EdgeItr & llvm::PBQP::Graph::EdgeItr::operator ++()
```

Границы Ctags · строки 287–287

```
287 Записывает в CurEId значение findNextInUse(++CurEId)
287 Возвращает *this
```

<a id="sym-1920480"></a>

## llvm::PBQP::Graph::EdgeItr::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 288 · function

```
EdgeId llvm::PBQP::Graph::EdgeItr::operator *() const
```

AST · строки 288–288

```
288 Возвращает CurEId
```

<a id="sym-1920481"></a>

## llvm::PBQP::Graph::EdgeItr::findNextInUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 291 · function

```
EdgeId llvm::PBQP::Graph::EdgeItr::findNextInUse(EdgeId EId) const
```

AST · строки 291–298

```
292 Цикл с условием — while (EId < EndEId && std::find(FreeEdgeIds.begin(), FreeEdgeIds.end(), EId) != FreeEdgeIds.end())
295   Операция — ++EId
297 Возвращает EId
```

<a id="sym-1920482"></a>

## llvm::PBQP::Graph::NodeIdSet::NodeIdSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 306 · function

```
llvm::PBQP::Graph::NodeIdSet::NodeIdSet(const Graph & G)
```

AST · строки 306–306

```
306 Инициализирует — : G(G)
306 Пустое тело функции.
```

<a id="sym-1920483"></a>

## llvm::PBQP::Graph::NodeIdSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 307 · function

```
NodeItr llvm::PBQP::Graph::NodeIdSet::begin() const
```

Возвращает результат NodeItr с аргументами 0, G. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает NodeItr(0, G)
```

<a id="sym-1920484"></a>

## llvm::PBQP::Graph::NodeIdSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 308 · function

```
NodeItr llvm::PBQP::Graph::NodeIdSet::end() const
```

AST · строки 308–308

```
308 Возвращает NodeItr(G.Nodes.size(), G)
```

<a id="sym-1920485"></a>

## llvm::PBQP::Graph::NodeIdSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 309 · function

```
bool llvm::PBQP::Graph::NodeIdSet::empty() const
```

Возвращает результат G.Nodes.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает G.Nodes.empty()
```

<a id="sym-1920486"></a>

## llvm::PBQP::Graph::NodeIdSet::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 310 · function

```
NodeVector::size_type llvm::PBQP::Graph::NodeIdSet::size() const
```

AST · строки 310–312

```
311 Возвращает G.Nodes.size() - G.FreeNodeIds.size()
```

<a id="sym-1920487"></a>

## llvm::PBQP::Graph::EdgeIdSet::EdgeIdSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 319 · function

```
llvm::PBQP::Graph::EdgeIdSet::EdgeIdSet(const Graph & G)
```

AST · строки 319–319

```
319 Инициализирует — : G(G)
319 Пустое тело функции.
```

<a id="sym-1920488"></a>

## llvm::PBQP::Graph::EdgeIdSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 320 · function

```
EdgeItr llvm::PBQP::Graph::EdgeIdSet::begin() const
```

Возвращает результат EdgeItr с аргументами 0, G. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает EdgeItr(0, G)
```

<a id="sym-1920489"></a>

## llvm::PBQP::Graph::EdgeIdSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 321 · function

```
EdgeItr llvm::PBQP::Graph::EdgeIdSet::end() const
```

AST · строки 321–321

```
321 Возвращает EdgeItr(G.Edges.size(), G)
```

<a id="sym-1920490"></a>

## llvm::PBQP::Graph::EdgeIdSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 322 · function

```
bool llvm::PBQP::Graph::EdgeIdSet::empty() const
```

Возвращает результат G.Edges.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает G.Edges.empty()
```

<a id="sym-1920491"></a>

## llvm::PBQP::Graph::EdgeIdSet::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 323 · function

```
NodeVector::size_type llvm::PBQP::Graph::EdgeIdSet::size() const
```

AST · строки 323–325

```
324 Возвращает G.Edges.size() - G.FreeEdgeIds.size()
```

<a id="sym-1920492"></a>

## llvm::PBQP::Graph::AdjEdgeIdSet::AdjEdgeIdSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 332 · function

```
llvm::PBQP::Graph::AdjEdgeIdSet::AdjEdgeIdSet(const NodeEntry & NE)
```

AST · строки 332–332

```
332 Инициализирует — : NE(NE)
332 Пустое тело функции.
```

<a id="sym-1920493"></a>

## llvm::PBQP::Graph::AdjEdgeIdSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 333 · function

```
NodeEntry::AdjEdgeItr llvm::PBQP::Graph::AdjEdgeIdSet::begin() const
```

AST · строки 333–335

```
334 Возвращает NE.getAdjEdgeIds().begin()
```

<a id="sym-1920494"></a>

## llvm::PBQP::Graph::AdjEdgeIdSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 336 · function

```
NodeEntry::AdjEdgeItr llvm::PBQP::Graph::AdjEdgeIdSet::end() const
```

AST · строки 336–338

```
337 Возвращает NE.getAdjEdgeIds().end()
```

<a id="sym-1920495"></a>

## llvm::PBQP::Graph::AdjEdgeIdSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 339 · function

```
bool llvm::PBQP::Graph::AdjEdgeIdSet::empty() const
```

AST · строки 339–339

```
339 Возвращает NE.getAdjEdgeIds().empty()
```

<a id="sym-1920496"></a>

## llvm::PBQP::Graph::AdjEdgeIdSet::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 340 · function

```
NodeEntry::AdjEdgeList::size_type llvm::PBQP::Graph::AdjEdgeIdSet::size() const
```

AST · строки 340–342

```
341 Возвращает NE.getAdjEdgeIds().size()
```

<a id="sym-1920497"></a>

## llvm::PBQP::Graph::Graph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 348 · function

```
llvm::PBQP::Graph::Graph()
```

AST · строки 348–348

```
348 Инициализирует — : Solver(nullptr)
348 Пустое тело функции.
```

<a id="sym-1920498"></a>

## llvm::PBQP::Graph::Graph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 351 · function

```
llvm::PBQP::Graph::Graph(GraphMetadata Metadata)
```

AST · строки 351–351

```
351 Инициализирует — : Metadata(Metadata), Solver(nullptr)
351 Пустое тело функции.
```

<a id="sym-1920499"></a>

## llvm::PBQP::Graph::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 354 · function

```
GraphMetadata & llvm::PBQP::Graph::getMetadata()
```

Границы Ctags · строки 354–354

```
354 Возвращает Metadata
```

<a id="sym-1920500"></a>

## llvm::PBQP::Graph::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 357 · function

```
const GraphMetadata & llvm::PBQP::Graph::getMetadata() const
```

Границы Ctags · строки 357–357

```
357 Возвращает Metadata
```

<a id="sym-1920501"></a>

## llvm::PBQP::Graph::setSolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 363 · function

```
void llvm::PBQP::Graph::setSolver(SolverT & S)
```

AST · строки 363–370

```
364 Вызывает assert(!Solver && "Solver already set. Call unsetSolver().")
365 Записывает в Solver значение &S
366 Перебор — for (auto NId : nodeIds())
367   Вызывает Solver->handleAddNode(NId)
368 Перебор — for (auto EId : edgeIds())
369   Вызывает Solver->handleAddEdge(EId)
```

<a id="sym-1920502"></a>

## llvm::PBQP::Graph::unsetSolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 373 · function

```
void llvm::PBQP::Graph::unsetSolver()
```

AST · строки 373–376

```
374 Вызывает assert(Solver && "Solver not set.")
375 Записывает в Solver значение nullptr
```

<a id="sym-1920503"></a>

## llvm::PBQP::Graph::addNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 382 · function

```
NodeId llvm::PBQP::Graph::addNode(OtherVectorT Costs)
```

AST · строки 382–389

```
384 Объявляет — VectorPtr AllocatedCosts = CostAlloc.getVector(std::move(Costs));
385 Объявляет — NodeId NId = addConstructedNode(NodeEntry(AllocatedCosts));
386 Если (Solver)
387   Вызывает Solver->handleAddNode(NId)
388 Возвращает NId
```

<a id="sym-1920504"></a>

## llvm::PBQP::Graph::addNodeBypassingCostAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 403 · function

```
NodeId llvm::PBQP::Graph::addNodeBypassingCostAllocator(OtherVectorPtrT Costs)
```

AST · строки 403–408

```
404 Объявляет — NodeId NId = addConstructedNode(NodeEntry(Costs));
405 Если (Solver)
406   Вызывает Solver->handleAddNode(NId)
407 Возвращает NId
```

<a id="sym-1920505"></a>

## llvm::PBQP::Graph::addEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 416 · function

```
EdgeId llvm::PBQP::Graph::addEdge(NodeId N1Id,NodeId N2Id,OtherVectorT Costs)
```

AST · строки 416–426

```
417 Вызывает assert(getNodeCosts(N1Id).getLength() == Costs.getRows() && getNodeCosts(N2Id).getLength() == Costs.getCols() && "Matrix dimensions mismatch.")
421 Объявляет — MatrixPtr AllocatedCosts = CostAlloc.getMatrix(std::move(Costs));
422 Объявляет — EdgeId EId = addConstructedEdge(EdgeEntry(N1Id, N2Id, AllocatedCosts));
423 Если (Solver)
424   Вызывает Solver->handleAddEdge(EId)
425 Возвращает EId
```

<a id="sym-1920506"></a>

## llvm::PBQP::Graph::addEdgeBypassingCostAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 441 · function

```
NodeId llvm::PBQP::Graph::addEdgeBypassingCostAllocator(NodeId N1Id,NodeId N2Id,OtherMatrixPtrT Costs)
```

AST · строки 441–451

```
443 Вызывает assert(getNodeCosts(N1Id).getLength() == Costs->getRows() && getNodeCosts(N2Id).getLength() == Costs->getCols() && "Matrix dimensions mismatch.")
447 Объявляет — EdgeId EId = addConstructedEdge(EdgeEntry(N1Id, N2Id, Costs));
448 Если (Solver)
449   Вызывает Solver->handleAddEdge(EId)
450 Возвращает EId
```

<a id="sym-1920507"></a>

## llvm::PBQP::Graph::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 454 · function

```
bool llvm::PBQP::Graph::empty() const
```

AST · строки 454–454

```
454 Возвращает NodeIdSet(*this).empty()
```

<a id="sym-1920508"></a>

## llvm::PBQP::Graph::nodeIds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 456 · function

```
NodeIdSet llvm::PBQP::Graph::nodeIds() const
```

Возвращает результат NodeIdSet с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–456

```
456 Возвращает NodeIdSet(*this)
```

<a id="sym-1920509"></a>

## llvm::PBQP::Graph::edgeIds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 457 · function

```
EdgeIdSet llvm::PBQP::Graph::edgeIds() const
```

Возвращает результат EdgeIdSet с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–457

```
457 Возвращает EdgeIdSet(*this)
```

<a id="sym-1920510"></a>

## llvm::PBQP::Graph::adjEdgeIds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 459 · function

```
AdjEdgeIdSet llvm::PBQP::Graph::adjEdgeIds(NodeId NId)
```

AST · строки 459–459

```
459 Возвращает AdjEdgeIdSet(getNode(NId))
```

<a id="sym-1920511"></a>

## llvm::PBQP::Graph::getNumNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 463 · function

```
unsigned llvm::PBQP::Graph::getNumNodes() const
```

AST · строки 463–463

```
463 Возвращает NodeIdSet(*this).size()
```

<a id="sym-1920512"></a>

## llvm::PBQP::Graph::getNumEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 467 · function

```
unsigned llvm::PBQP::Graph::getNumEdges() const
```

AST · строки 467–467

```
467 Возвращает EdgeIdSet(*this).size()
```

<a id="sym-1920513"></a>

## llvm::PBQP::Graph::setNodeCosts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 473 · function

```
void llvm::PBQP::Graph::setNodeCosts(NodeId NId,OtherVectorT Costs)
```

AST · строки 473–478

```
474 Объявляет — VectorPtr AllocatedCosts = CostAlloc.getVector(std::move(Costs));
475 Если (Solver)
476   Вызывает Solver->handleSetNodeCosts(NId, *AllocatedCosts)
477 Записывает в getNode(NId).Costs значение AllocatedCosts
```

<a id="sym-1920514"></a>

## llvm::PBQP::Graph::getNodeCostsPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 488 · function

```
const VectorPtr & llvm::PBQP::Graph::getNodeCostsPtr(NodeId NId) const
```

Границы Ctags · строки 488–490

```
489 Возвращает getNode(NId).Costs
```

<a id="sym-1920515"></a>

## llvm::PBQP::Graph::getNodeCosts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 495 · function

```
const Vector & llvm::PBQP::Graph::getNodeCosts(NodeId NId) const
```

Границы Ctags · строки 495–497

```
496 Возвращает *getNodeCostsPtr(NId)
```

<a id="sym-1920516"></a>

## llvm::PBQP::Graph::getNodeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 499 · function

```
NodeMetadata & llvm::PBQP::Graph::getNodeMetadata(NodeId NId)
```

Границы Ctags · строки 499–501

```
500 Возвращает getNode(NId).Metadata
```

<a id="sym-1920517"></a>

## llvm::PBQP::Graph::getNodeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 503 · function

```
const NodeMetadata & llvm::PBQP::Graph::getNodeMetadata(NodeId NId) const
```

Границы Ctags · строки 503–505

```
504 Возвращает getNode(NId).Metadata
```

<a id="sym-1920518"></a>

## llvm::PBQP::Graph::getNodeDegree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 507 · function

```
NodeEntry::AdjEdgeList::size_type llvm::PBQP::Graph::getNodeDegree(NodeId NId) const
```

AST · строки 507–509

```
508 Возвращает getNode(NId).getAdjEdgeIds().size()
```

<a id="sym-1920519"></a>

## llvm::PBQP::Graph::updateEdgeCosts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 515 · function

```
void llvm::PBQP::Graph::updateEdgeCosts(EdgeId EId,OtherMatrixT Costs)
```

AST · строки 515–520

```
516 Объявляет — MatrixPtr AllocatedCosts = CostAlloc.getMatrix(std::move(Costs));
517 Если (Solver)
518   Вызывает Solver->handleUpdateCosts(EId, *AllocatedCosts)
519 Записывает в getEdge(EId).Costs значение AllocatedCosts
```

<a id="sym-1920520"></a>

## llvm::PBQP::Graph::getEdgeCostsPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 530 · function

```
const MatrixPtr & llvm::PBQP::Graph::getEdgeCostsPtr(EdgeId EId) const
```

Границы Ctags · строки 530–532

```
531 Возвращает getEdge(EId).Costs
```

<a id="sym-1920521"></a>

## llvm::PBQP::Graph::getEdgeCosts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 537 · function

```
const Matrix & llvm::PBQP::Graph::getEdgeCosts(EdgeId EId) const
```

Границы Ctags · строки 537–539

```
538 Возвращает *getEdge(EId).Costs
```

<a id="sym-1920522"></a>

## llvm::PBQP::Graph::getEdgeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 541 · function

```
EdgeMetadata & llvm::PBQP::Graph::getEdgeMetadata(EdgeId EId)
```

Границы Ctags · строки 541–543

```
542 Возвращает getEdge(EId).Metadata
```

<a id="sym-1920523"></a>

## llvm::PBQP::Graph::getEdgeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 545 · function

```
const EdgeMetadata & llvm::PBQP::Graph::getEdgeMetadata(EdgeId EId) const
```

Границы Ctags · строки 545–547

```
546 Возвращает getEdge(EId).Metadata
```

<a id="sym-1920524"></a>

## llvm::PBQP::Graph::getEdgeNode1Id

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 552 · function

```
NodeId llvm::PBQP::Graph::getEdgeNode1Id(EdgeId EId) const
```

AST · строки 552–554

```
553 Возвращает getEdge(EId).getN1Id()
```

<a id="sym-1920525"></a>

## llvm::PBQP::Graph::getEdgeNode2Id

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 559 · function

```
NodeId llvm::PBQP::Graph::getEdgeNode2Id(EdgeId EId) const
```

AST · строки 559–561

```
560 Возвращает getEdge(EId).getN2Id()
```

<a id="sym-1920526"></a>

## llvm::PBQP::Graph::getEdgeOtherNodeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 567 · function

```
NodeId llvm::PBQP::Graph::getEdgeOtherNodeId(EdgeId EId,NodeId NId)
```

AST · строки 567–573

```
568 Объявляет — EdgeEntry &E = getEdge(EId);
569 Если (E.getN1Id() == NId)
570   Возвращает E.getN2Id()
572 Возвращает E.getN1Id()
```

<a id="sym-1920527"></a>

## llvm::PBQP::Graph::findEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 580 · function

```
EdgeId llvm::PBQP::Graph::findEdge(NodeId N1Id,NodeId N2Id)
```

AST · строки 580–588

```
581 Перебор — for (auto AEId : adjEdgeIds(N1Id))
582   Если ((getEdgeNode1Id(AEId) == N2Id) || (getEdgeNode2Id(AEId) == N2Id))
584     Возвращает AEId
587 Возвращает invalidEdgeId()
```

<a id="sym-1920528"></a>

## llvm::PBQP::Graph::removeNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 592 · function

```
void llvm::PBQP::Graph::removeNode(NodeId NId)
```

AST · строки 592–605

```
593 Если (Solver)
594   Вызывает Solver->handleRemoveNode(NId)
595 Объявляет — NodeEntry &N = getNode(NId);
597 Цикл — for (AdjEdgeItr AEItr = N.adjEdgesBegin(), AEEnd = N.adjEdgesEnd(); AEItr != AEEnd;)
600   Объявляет — EdgeId EId = *AEItr;
601   Операция — ++AEItr
602   Вызывает removeEdge(EId)
604 Вызывает FreeNodeIds.push_back(NId)
```

<a id="sym-1920529"></a>

## llvm::PBQP::Graph::disconnectEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 632 · function

```
void llvm::PBQP::Graph::disconnectEdge(EdgeId EId,NodeId NId)
```

AST · строки 632–638

```
633 Если (Solver)
634   Вызывает Solver->handleDisconnectEdge(EId, NId)
636 Объявляет — EdgeEntry &E = getEdge(EId);
637 Вызывает E.disconnectFrom(*this, NId)
```

<a id="sym-1920530"></a>

## llvm::PBQP::Graph::disconnectAllNeighborsFromNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 642 · function

```
void llvm::PBQP::Graph::disconnectAllNeighborsFromNode(NodeId NId)
```

AST · строки 642–645

```
643 Перебор — for (auto AEId : adjEdgeIds(NId))
644   Вызывает disconnectEdge(AEId, getEdgeOtherNodeId(AEId, NId))
```

<a id="sym-1920531"></a>

## llvm::PBQP::Graph::reconnectEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 651 · function

```
void llvm::PBQP::Graph::reconnectEdge(EdgeId EId,NodeId NId)
```

AST · строки 651–656

```
652 Объявляет — EdgeEntry &E = getEdge(EId);
653 Вызывает E.connectTo(*this, EId, NId)
654 Если (Solver)
655   Вызывает Solver->handleReconnectEdge(EId, NId)
```

<a id="sym-1920532"></a>

## llvm::PBQP::Graph::removeEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 660 · function

```
void llvm::PBQP::Graph::removeEdge(EdgeId EId)
```

AST · строки 660–667

```
661 Если (Solver)
662   Вызывает Solver->handleRemoveEdge(EId)
663 Объявляет — EdgeEntry &E = getEdge(EId);
664 Вызывает E.disconnect()
665 Вызывает FreeEdgeIds.push_back(EId)
666 Вызывает Edges[EId].invalidate()
```

<a id="sym-1920533"></a>

## llvm::PBQP::Graph::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Graph.h, строка 670 · function

```
void llvm::PBQP::Graph::clear()
```

AST · строки 670–675

```
671 Вызывает Nodes.clear()
672 Вызывает FreeNodeIds.clear()
673 Вызывает Edges.clear()
674 Вызывает FreeEdgeIds.clear()
```

<a id="sym-1920534"></a>

## llvm::PBQP::Vector::Vector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 29 · function

```
llvm::PBQP::Vector::Vector(unsigned Length)
```

AST · строки 29–33

```
30 Инициализирует — : Length(Length), Data(new PBQPNum[Length])
30 Пустое тело функции.
```

<a id="sym-1920535"></a>

## llvm::PBQP::Vector::Vector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 36 · function

```
llvm::PBQP::Vector::Vector(unsigned Length,PBQPNum InitVal)
```

AST · строки 36–42

```
37 Инициализирует — : Length(Length), Data(new PBQPNum[Length])
41 Вызывает std::fill(Data, Data + Length, InitVal)
```

<a id="sym-1920536"></a>

## llvm::PBQP::Vector::Vector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 45 · function

```
llvm::PBQP::Vector::Vector(const Vector & V)
```

AST · строки 45–50

```
46 Инициализирует — : Length(V.Length), Data(new PBQPNum[Length])
49 Вызывает std::copy(V.Data, V.Data + Length, Data)
```

<a id="sym-1920537"></a>

## llvm::PBQP::Vector::Vector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 53 · function

```
llvm::PBQP::Vector::Vector(Vector && V)
```

AST · строки 53–57

```
54 Инициализирует — : Length(V.Length), Data(V.Data)
55 Записывает в V.Length значение 0
56 Записывает в V.Data значение nullptr
```

<a id="sym-1920538"></a>

## llvm::PBQP::Vector::~Vector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 60 · function

```
llvm::PBQP::Vector::~Vector()
```

AST · строки 60–63

```
62 Операция — delete[] Data
```

<a id="sym-1920539"></a>

## llvm::PBQP::Vector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 66 · function

```
Vector & llvm::PBQP::Vector::operator =(const Vector & V)
```

Границы Ctags · строки 66–74

```
69 Операция — delete[] Data
70 Записывает в Length значение V.Length
71 Записывает в Data значение new PBQPNum[Length]
72 Вызывает std::copy(V.Data, V.Data + Length, Data)
73 Возвращает *this
```

<a id="sym-1920540"></a>

## llvm::PBQP::Vector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 77 · function

```
Vector & llvm::PBQP::Vector::operator =(Vector && V)
```

Границы Ctags · строки 77–84

```
78 Операция — delete[] Data
79 Записывает в Length значение V.Length
80 Записывает в Data значение V.Data
81 Записывает в V.Length значение 0
82 Записывает в V.Data значение nullptr
83 Возвращает *this
```

<a id="sym-1920541"></a>

## llvm::PBQP::Vector::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 87 · function

```
bool llvm::PBQP::Vector::operator ==(const Vector & V) const
```

AST · строки 87–92

```
88 Вызывает assert(Length != 0 && Data != nullptr && "Invalid vector")
89 Если (Length != V.Length)
90   Возвращает false
91 Возвращает std::equal(Data, Data + Length, V.Data)
```

<a id="sym-1920542"></a>

## llvm::PBQP::Vector::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 95 · function

```
unsigned llvm::PBQP::Vector::getLength() const
```

AST · строки 95–98

```
96 Вызывает assert(Length != 0 && Data != nullptr && "Invalid vector")
97 Возвращает Length
```

<a id="sym-1920543"></a>

## llvm::PBQP::Vector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 101 · function

```
PBQPNum & llvm::PBQP::Vector::operator [](unsigned Index)
```

Границы Ctags · строки 101–105

```
102 Вызывает assert(Length != 0 && Data != nullptr && "Invalid vector")
103 Вызывает assert(Index < Length && "Vector element access out of bounds.")
104 Возвращает Data[Index]
```

<a id="sym-1920544"></a>

## llvm::PBQP::Vector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 108 · function

```
const PBQPNum & llvm::PBQP::Vector::operator [](unsigned Index) const
```

Границы Ctags · строки 108–112

```
109 Вызывает assert(Length != 0 && Data != nullptr && "Invalid vector")
110 Вызывает assert(Index < Length && "Vector element access out of bounds.")
111 Возвращает Data[Index]
```

<a id="sym-1920545"></a>

## llvm::PBQP::Vector::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 115 · function

```
Vector & llvm::PBQP::Vector::operator +=(const Vector & V)
```

Границы Ctags · строки 115–120

```
116 Вызывает assert(Length != 0 && Data != nullptr && "Invalid vector")
117 Вызывает assert(Length == V.Length && "Vector length mismatch.")
118 Вызывает std::transform(Data, Data + Length, V.Data, Data, std::plus<PBQPNum>())
119 Возвращает *this
```

<a id="sym-1920546"></a>

## llvm::PBQP::Vector::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 123 · function

```
Vector & llvm::PBQP::Vector::operator -=(const Vector & V)
```

Границы Ctags · строки 123–128

```
124 Вызывает assert(Length != 0 && Data != nullptr && "Invalid vector")
125 Вызывает assert(Length == V.Length && "Vector length mismatch.")
126 Вызывает std::transform(Data, Data + Length, V.Data, Data, std::minus<PBQPNum>())
127 Возвращает *this
```

<a id="sym-1920547"></a>

## llvm::PBQP::Vector::minIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 131 · function

```
unsigned llvm::PBQP::Vector::minIndex() const
```

AST · строки 131–134

```
132 Вызывает assert(Length != 0 && Data != nullptr && "Invalid vector")
133 Возвращает std::min_element(Data, Data + Length) - Data
```

<a id="sym-1920548"></a>

## llvm::PBQP::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 142 · function

```
hash_code llvm::PBQP::hash_value(const Vector & V)
```

AST · строки 142–146

```
143 Объявляет — unsigned *VBegin = reinterpret_cast<unsigned*>(V.Data);
144 Объявляет — unsigned *VEnd = reinterpret_cast<unsigned*>(V.Data + V.Length);
145 Возвращает hash_combine(V.Length, hash_combine_range(VBegin, VEnd))
```

<a id="sym-1920549"></a>

## llvm::PBQP::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 151 · function

```
OStream & llvm::PBQP::operator <<(OStream & OS,const Vector & V)
```

Границы Ctags · строки 151–160

```
152 Вызывает assert((V.getLength() != 0) && "Zero-length vector badness.")
154 Операция — OS << "[ " << V[0]
155 Цикл — for (unsigned i = 1; i < V.getLength(); ++i)
156   Операция — OS << ", " << V[i]
157 Операция — OS << " ]"
159 Возвращает OS
```

<a id="sym-1920550"></a>

## llvm::PBQP::Matrix::Matrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 169 · function

```
llvm::PBQP::Matrix::Matrix(unsigned Rows,unsigned Cols)
```

AST · строки 169–171

```
169 Инициализирует — : Rows(Rows), Cols(Cols), Data(new PBQPNum[Rows * Cols])
170 Пустое тело функции.
```

<a id="sym-1920551"></a>

## llvm::PBQP::Matrix::Matrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 175 · function

```
llvm::PBQP::Matrix::Matrix(unsigned Rows,unsigned Cols,PBQPNum InitVal)
```

AST · строки 175–178

```
176 Инициализирует — : Rows(Rows), Cols(Cols), Data(new PBQPNum[Rows * Cols])
177 Вызывает std::fill(Data, Data + (Rows * Cols), InitVal)
```

<a id="sym-1920552"></a>

## llvm::PBQP::Matrix::Matrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 181 · function

```
llvm::PBQP::Matrix::Matrix(const Matrix & M)
```

AST · строки 181–184

```
182 Инициализирует — : Rows(M.Rows), Cols(M.Cols), Data(new PBQPNum[Rows * Cols])
183 Вызывает std::copy(M.Data, M.Data + (Rows * Cols), Data)
```

<a id="sym-1920553"></a>

## llvm::PBQP::Matrix::Matrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 187 · function

```
llvm::PBQP::Matrix::Matrix(Matrix && M)
```

AST · строки 187–191

```
188 Инициализирует — : Rows(M.Rows), Cols(M.Cols), Data(M.Data)
189 Записывает в M.Rows значение M.Cols = 0
190 Записывает в M.Data значение nullptr
```

<a id="sym-1920554"></a>

## llvm::PBQP::Matrix::~Matrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 194 · function

```
llvm::PBQP::Matrix::~Matrix()
```

AST · строки 194–194

```
194 Операция — delete[] Data
```

<a id="sym-1920555"></a>

## llvm::PBQP::Matrix::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 197 · function

```
Matrix & llvm::PBQP::Matrix::operator =(const Matrix & M)
```

Границы Ctags · строки 197–203

```
198 Операция — delete[] Data
199 Записывает в Rows значение M.Rows
199 Записывает в Cols значение M.Cols
200 Записывает в Data значение new PBQPNum[Rows * Cols]
201 Вызывает std::copy(M.Data, M.Data + (Rows * Cols), Data)
202 Возвращает *this
```

<a id="sym-1920556"></a>

## llvm::PBQP::Matrix::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 206 · function

```
Matrix & llvm::PBQP::Matrix::operator =(Matrix && M)
```

Границы Ctags · строки 206–214

```
207 Операция — delete[] Data
208 Записывает в Rows значение M.Rows
209 Записывает в Cols значение M.Cols
210 Записывает в Data значение M.Data
211 Записывает в M.Rows значение M.Cols = 0
212 Записывает в M.Data значение nullptr
213 Возвращает *this
```

<a id="sym-1920557"></a>

## llvm::PBQP::Matrix::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 217 · function

```
bool llvm::PBQP::Matrix::operator ==(const Matrix & M) const
```

AST · строки 217–222

```
218 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
219 Если (Rows != M.Rows || Cols != M.Cols)
220   Возвращает false
221 Возвращает std::equal(Data, Data + (Rows * Cols), M.Data)
```

<a id="sym-1920558"></a>

## llvm::PBQP::Matrix::getRows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 225 · function

```
unsigned llvm::PBQP::Matrix::getRows() const
```

AST · строки 225–228

```
226 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
227 Возвращает Rows
```

<a id="sym-1920559"></a>

## llvm::PBQP::Matrix::getCols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 231 · function

```
unsigned llvm::PBQP::Matrix::getCols() const
```

AST · строки 231–234

```
232 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
233 Возвращает Cols
```

<a id="sym-1920560"></a>

## llvm::PBQP::Matrix::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 237 · function

```
PBQPNum * llvm::PBQP::Matrix::operator [](unsigned R)
```

AST · строки 237–241

```
238 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
239 Вызывает assert(R < Rows && "Row out of bounds.")
240 Возвращает Data + (R * Cols)
```

<a id="sym-1920561"></a>

## llvm::PBQP::Matrix::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 244 · function

```
const PBQPNum * llvm::PBQP::Matrix::operator [](unsigned R) const
```

AST · строки 244–248

```
245 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
246 Вызывает assert(R < Rows && "Row out of bounds.")
247 Возвращает Data + (R * Cols)
```

<a id="sym-1920562"></a>

## llvm::PBQP::Matrix::getRowAsVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 251 · function

```
Vector llvm::PBQP::Matrix::getRowAsVector(unsigned R) const
```

AST · строки 251–257

```
252 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
253 Объявляет — Vector V(Cols);
254 Цикл — for (unsigned C = 0; C < Cols; ++C)
255   Записывает в V[C] значение (*this)[R][C]
256 Возвращает V
```

<a id="sym-1920563"></a>

## llvm::PBQP::Matrix::getColAsVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 260 · function

```
Vector llvm::PBQP::Matrix::getColAsVector(unsigned C) const
```

AST · строки 260–266

```
261 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
262 Объявляет — Vector V(Rows);
263 Цикл — for (unsigned R = 0; R < Rows; ++R)
264   Записывает в V[R] значение (*this)[R][C]
265 Возвращает V
```

<a id="sym-1920564"></a>

## llvm::PBQP::Matrix::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 269 · function

```
Matrix & llvm::PBQP::Matrix::reset(PBQPNum Val=0)
```

Границы Ctags · строки 269–273

```
270 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
271 Вызывает std::fill(Data, Data + (Rows * Cols), Val)
272 Возвращает *this
```

<a id="sym-1920565"></a>

## llvm::PBQP::Matrix::setRow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 276 · function

```
Matrix & llvm::PBQP::Matrix::setRow(unsigned R,PBQPNum Val)
```

Границы Ctags · строки 276–281

```
277 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
278 Вызывает assert(R < Rows && "Row out of bounds.")
279 Вызывает std::fill(Data + (R * Cols), Data + ((R + 1) * Cols), Val)
280 Возвращает *this
```

<a id="sym-1920566"></a>

## llvm::PBQP::Matrix::setCol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 284 · function

```
Matrix & llvm::PBQP::Matrix::setCol(unsigned C,PBQPNum Val)
```

Границы Ctags · строки 284–290

```
285 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
286 Вызывает assert(C < Cols && "Column out of bounds.")
287 Цикл — for (unsigned R = 0; R < Rows; ++R)
288   Записывает в (*this)[R][C] значение Val
289 Возвращает *this
```

<a id="sym-1920567"></a>

## llvm::PBQP::Matrix::transpose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 293 · function

```
Matrix llvm::PBQP::Matrix::transpose() const
```

AST · строки 293–300

```
294 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
295 Объявляет — Matrix M(Cols, Rows);
296 Цикл — for (unsigned r = 0; r < Rows; ++r)
297   Цикл — for (unsigned c = 0; c < Cols; ++c)
298     Записывает в M[c][r] значение (*this)[r][c]
299 Возвращает M
```

<a id="sym-1920568"></a>

## llvm::PBQP::Matrix::diagonalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 305 · function

```
Vector llvm::PBQP::Matrix::diagonalize() const
```

AST · строки 305–312

```
306 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
307 Вызывает assert(Rows == Cols && "Attempt to diagonalize non-square matrix.")
308 Объявляет — Vector V(Rows);
309 Цикл — for (unsigned r = 0; r < Rows; ++r)
310   Записывает в V[r] значение (*this)[r][r]
311 Возвращает V
```

<a id="sym-1920569"></a>

## llvm::PBQP::Matrix::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 315 · function

```
Matrix & llvm::PBQP::Matrix::operator +=(const Matrix & M)
```

Границы Ctags · строки 315–322

```
316 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
317 Вызывает assert(Rows == M.Rows && Cols == M.Cols && "Matrix dimensions mismatch.")
319 Вызывает std::transform(Data, Data + (Rows * Cols), M.Data, Data, std::plus<PBQPNum>())
321 Возвращает *this
```

<a id="sym-1920570"></a>

## llvm::PBQP::Matrix::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 324 · function

```
Matrix llvm::PBQP::Matrix::operator +(const Matrix & M)
```

AST · строки 324–329

```
325 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
326 Объявляет — Matrix Tmp(*this);
327 Обновляет Tmp операцией += с M
328 Возвращает Tmp
```

<a id="sym-1920571"></a>

## llvm::PBQP::Matrix::getRowMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 332 · function

```
PBQPNum llvm::PBQP::Matrix::getRowMin(unsigned R) const
```

AST · строки 332–336

```
333 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
334 Вызывает assert(R < Rows && "Row out of bounds")
335 Возвращает *std::min_element(Data + (R * Cols), Data + ((R + 1) * Cols))
```

<a id="sym-1920572"></a>

## llvm::PBQP::Matrix::getColMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 339 · function

```
PBQPNum llvm::PBQP::Matrix::getColMin(unsigned C) const
```

AST · строки 339–346

```
340 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
341 Объявляет — PBQPNum MinElem = (*this)[0][C];
342 Цикл — for (unsigned R = 1; R < Rows; ++R)
343   Если ((*this)[R][C] < MinElem)
344     Записывает в MinElem значение (*this)[R][C]
345 Возвращает MinElem
```

<a id="sym-1920573"></a>

## llvm::PBQP::Matrix::subFromRow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 349 · function

```
Matrix & llvm::PBQP::Matrix::subFromRow(unsigned R,PBQPNum Val)
```

Границы Ctags · строки 349–356

```
350 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
351 Вызывает assert(R < Rows && "Row out of bounds")
352 Вызывает std::transform(Data + (R * Cols), Data + ((R + 1) * Cols), Data + (R * Cols), std::bind2nd(std::minus<PBQPNum>(), Val))
355 Возвращает *this
```

<a id="sym-1920574"></a>

## llvm::PBQP::Matrix::subFromCol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 359 · function

```
Matrix & llvm::PBQP::Matrix::subFromCol(unsigned C,PBQPNum Val)
```

Границы Ctags · строки 359–364

```
360 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
361 Цикл — for (unsigned R = 0; R < Rows; ++R)
362   Обновляет (*this)[R][C] операцией -= с Val
363 Возвращает *this
```

<a id="sym-1920575"></a>

## llvm::PBQP::Matrix::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 367 · function

```
bool llvm::PBQP::Matrix::isZero() const
```

AST · строки 367–372

```
368 Вызывает assert(Rows != 0 && Cols != 0 && Data != nullptr && "Invalid matrix")
369 Возвращает find_if(Data, Data + (Rows * Cols), std::bind2nd(std::not_equal_to<PBQPNum>(), 0)) == Data + (Rows * Cols)
```

<a id="sym-1920576"></a>

## llvm::PBQP::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 380 · function

```
hash_code llvm::PBQP::hash_value(const Matrix & M)
```

AST · строки 380–384

```
381 Объявляет — unsigned *MBegin = reinterpret_cast<unsigned*>(M.Data);
382 Объявляет — unsigned *MEnd = reinterpret_cast<unsigned*>(M.Data + (M.Rows * M.Cols));
383 Возвращает hash_combine(M.Rows, M.Cols, hash_combine_range(MBegin, MEnd))
```

<a id="sym-1920577"></a>

## llvm::PBQP::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 389 · function

```
OStream & llvm::PBQP::operator <<(OStream & OS,const Matrix & M)
```

Границы Ctags · строки 389–394

```
390 Вызывает assert((M.getRows() != 0) && "Zero-row matrix badness.")
391 Цикл — for (unsigned i = 0; i < M.getRows(); ++i)
392   Операция — OS << M.getRowAsVector(i) << "\n"
393 Возвращает OS
```

<a id="sym-1920578"></a>

## llvm::PBQP::MDVector::MDVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 399 · function

```
llvm::PBQP::MDVector::MDVector(const Vector & v)
```

AST · строки 399–399

```
399 Инициализирует — : Vector(v), md(*this)
399 Пустое тело функции.
```

<a id="sym-1920579"></a>

## llvm::PBQP::MDVector::MDVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 400 · function

```
llvm::PBQP::MDVector::MDVector(Vector && v)
```

AST · строки 400–400

```
400 Инициализирует — : Vector(std::move(v)), md(*this)
400 Пустое тело функции.
```

<a id="sym-1920580"></a>

## llvm::PBQP::MDVector::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 401 · function

```
const Metadata & llvm::PBQP::MDVector::getMetadata() const
```

Границы Ctags · строки 401–401

```
401 Возвращает md
```

<a id="sym-1920581"></a>

## llvm::PBQP::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 407 · function

```
hash_code llvm::PBQP::hash_value(const MDVector<Metadata> & V)
```

AST · строки 407–409

```
408 Возвращает hash_value(static_cast<const Vector&>(V))
```

<a id="sym-1920582"></a>

## llvm::PBQP::MDMatrix::MDMatrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 414 · function

```
llvm::PBQP::MDMatrix::MDMatrix(const Matrix & m)
```

AST · строки 414–414

```
414 Инициализирует — : Matrix(m), md(*this)
414 Пустое тело функции.
```

<a id="sym-1920583"></a>

## llvm::PBQP::MDMatrix::MDMatrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 415 · function

```
llvm::PBQP::MDMatrix::MDMatrix(Matrix && m)
```

AST · строки 415–415

```
415 Инициализирует — : Matrix(std::move(m)), md(*this)
415 Пустое тело функции.
```

<a id="sym-1920584"></a>

## llvm::PBQP::MDMatrix::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 416 · function

```
const Metadata & llvm::PBQP::MDMatrix::getMetadata() const
```

Границы Ctags · строки 416–416

```
416 Возвращает md
```

<a id="sym-1920585"></a>

## llvm::PBQP::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Math.h, строка 422 · function

```
hash_code llvm::PBQP::hash_value(const MDMatrix<Metadata> & M)
```

AST · строки 422–424

```
423 Возвращает hash_value(static_cast<const Matrix&>(M))
```

<a id="sym-1920586"></a>

## llvm::PBQP::applyR1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/ReductionRules.h, строка 29 · function

```
void llvm::PBQP::applyR1(GraphT & G,typename GraphT::NodeId NId)
```

AST · строки 29–70

```
30 Операция — typedef typename GraphT::NodeId NodeId;
31 Операция — typedef typename GraphT::EdgeId EdgeId;
32 Операция — typedef typename GraphT::Vector Vector;
33 Операция — typedef typename GraphT::Matrix Matrix;
34 Операция — typedef typename GraphT::RawVector RawVector;
36 Вызывает assert(G.getNodeDegree(NId) == 1 && "R1 applied to node with degree != 1.")
39 Объявляет — EdgeId EId = *G.adjEdgeIds(NId).begin();
40 Объявляет — NodeId MId = G.getEdgeOtherNodeId(EId, NId);
42 Объявляет — const Matrix &ECosts = G.getEdgeCosts(EId);
43 Объявляет — const Vector &XCosts = G.getNodeCosts(NId);
44 Объявляет — RawVector YCosts = G.getNodeCosts(MId);
47 Если (NId == G.getEdgeNode1Id(EId))
48   Цикл — for (unsigned j = 0; j < YCosts.getLength(); ++j)
49     Объявляет — PBQPNum Min = ECosts[0][j] + XCosts[0];
50     Цикл — for (unsigned i = 1; i < XCosts.getLength(); ++i)
51       Объявляет — PBQPNum C = ECosts[i][j] + XCosts[i];
52       Если (C < Min)
53         Записывает в Min значение C
55     Обновляет YCosts[j] операцией += с Min
57 Иначе
58   Цикл — for (unsigned i = 0; i < YCosts.getLength(); ++i)
59     Объявляет — PBQPNum Min = ECosts[i][0] + XCosts[0];
60     Цикл — for (unsigned j = 1; j < XCosts.getLength(); ++j)
61       Объявляет — PBQPNum C = ECosts[i][j] + XCosts[j];
62       Если (C < Min)
63         Записывает в Min значение C
65     Обновляет YCosts[i] операцией += с Min
68 Вызывает G.setNodeCosts(MId, YCosts)
69 Вызывает G.disconnectEdge(EId, MId)
```

<a id="sym-1920587"></a>

## llvm::PBQP::applyR2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/ReductionRules.h, строка 73 · function

```
void llvm::PBQP::applyR2(GraphT & G,typename GraphT::NodeId NId)
```

AST · строки 73–145

```
74 Операция — typedef typename GraphT::NodeId NodeId;
75 Операция — typedef typename GraphT::EdgeId EdgeId;
76 Операция — typedef typename GraphT::Vector Vector;
77 Операция — typedef typename GraphT::Matrix Matrix;
78 Операция — typedef typename GraphT::RawMatrix RawMatrix;
80 Вызывает assert(G.getNodeDegree(NId) == 2 && "R2 applied to node with degree != 2.")
83 Объявляет — const Vector &XCosts = G.getNodeCosts(NId);
85 Объявляет — typename GraphT::AdjEdgeItr AEItr = G.adjEdgeIds(NId).begin();
86 Объявляет — EdgeId YXEId = *AEItr, ZXEId = *(++AEItr);
89 Объявляет — NodeId YNId = G.getEdgeOtherNodeId(YXEId, NId), ZNId = G.getEdgeOtherNodeId(ZXEId, NId);
92 Объявляет — bool FlipEdge1 = (G.getEdgeNode1Id(YXEId) == NId), FlipEdge2 = (G.getEdgeNode1Id(ZXEId) == NId);
95 Объявляет — const Matrix *YXECosts = FlipEdge1 ? new Matrix(G.getEdgeCosts(YXEId).transpose()) : &G.getEdgeCosts(YXEId);
99 Объявляет — const Matrix *ZXECosts = FlipEdge2 ? new Matrix(G.getEdgeCosts(ZXEId).transpose()) : &G.getEdgeCosts(ZXEId);
103 Объявляет — unsigned XLen = XCosts.getLength(), YLen = YXECosts->getRows(), ZLen = ZXECosts->getRows();
107 Объявляет — RawMatrix Delta(YLen, ZLen);
109 Цикл — for (unsigned i = 0; i < YLen; ++i)
110   Цикл — for (unsigned j = 0; j < ZLen; ++j)
111     Объявляет — PBQPNum Min = (*YXECosts)[i][0] + (*ZXECosts)[j][0] + XCosts[0];
112     Цикл — for (unsigned k = 1; k < XLen; ++k)
113       Объявляет — PBQPNum C = (*YXECosts)[i][k] + (*ZXECosts)[j][k] + XCosts[k];
114       Если (C < Min)
115         Записывает в Min значение C
118     Записывает в Delta[i][j] значение Min
122 Если (FlipEdge1)
123   Операция — delete YXECosts
125 Если (FlipEdge2)
126   Операция — delete ZXECosts
128 Объявляет — EdgeId YZEId = G.findEdge(YNId, ZNId);
130 Если (YZEId == G.invalidEdgeId())
131   Записывает в YZEId значение G.addEdge(YNId, ZNId, Delta)
132 Иначе
133   Объявляет — const Matrix &YZECosts = G.getEdgeCosts(YZEId);
134   Если (YNId == G.getEdgeNode1Id(YZEId))
135     Вызывает G.updateEdgeCosts(YZEId, Delta + YZECosts)
136   Иначе
137     Вызывает G.updateEdgeCosts(YZEId, Delta.transpose() + YZECosts)
141 Вызывает G.disconnectEdge(YXEId, YNId)
142 Вызывает G.disconnectEdge(ZXEId, ZNId)
```

<a id="sym-1920588"></a>

## llvm::PBQP::hasRegisterOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/ReductionRules.h, строка 150 · function

```
bool llvm::PBQP::hasRegisterOptions(const VectorT & V)
```

AST · строки 150–164

```
151 Объявляет — unsigned VL = V.getLength();
154 Если (VL <= 1)
155   Возвращает false
159 Цикл — for (unsigned i = 1; i < VL; ++i)
160   Если (V[i] != std::numeric_limits<PBQP::PBQPNum>::infinity())
161     Возвращает true
163 Возвращает false
```

<a id="sym-1920589"></a>

## llvm::PBQP::backpropagate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/ReductionRules.h, строка 179 · function

```
Solution llvm::PBQP::backpropagate(GraphT & G,StackT stack)
```

AST · строки 179–216

```
180 Операция — typedef GraphBase::NodeId NodeId;
181 Операция — typedef typename GraphT::Matrix Matrix;
182 Операция — typedef typename GraphT::RawVector RawVector;
184 Объявляет — Solution s;
186 Цикл с условием — while (!stack.empty())
187   Объявляет — NodeId NId = stack.back();
188   Вызывает stack.pop_back()
190   Объявляет — RawVector v = G.getNodeCosts(NId);
192   Ветка препроцессора — #ifndef NDEBUG
196     Если (G.getNodeMetadata(NId).wasConservativelyAllocatable())
197       Вызывает assert(hasRegisterOptions(v) && "A conservatively allocatable node " "must have available register options")
201   Перебор — for (auto EId : G.adjEdgeIds(NId))
202     Объявляет — const Matrix& edgeCosts = G.getEdgeCosts(EId);
203     Если (NId == G.getEdgeNode1Id(EId))
204       Объявляет — NodeId mId = G.getEdgeNode2Id(EId);
205       Обновляет v операцией += с edgeCosts.getColAsVector(s.getSelection(mId))
206     Иначе
207       Объявляет — NodeId mId = G.getEdgeNode1Id(EId);
208       Обновляет v операцией += с edgeCosts.getRowAsVector(s.getSelection(mId))
212   Вызывает s.setSelection(NId, v.minIndex())
215 Возвращает s
```

<a id="sym-1920590"></a>

## llvm::PBQP::Solution::Solution

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 38 · function

```
llvm::PBQP::Solution::Solution()
```

AST · строки 38–39

```
39 Инициализирует — : r0Reductions(0), r1Reductions(0), r2Reductions(0), rNReductions(0)
39 Пустое тело функции.
```

<a id="sym-1920591"></a>

## llvm::PBQP::Solution::numNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 43 · function

```
unsigned llvm::PBQP::Solution::numNodes() const
```

Возвращает результат selections.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает selections.size()
```

<a id="sym-1920592"></a>

## llvm::PBQP::Solution::recordR0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 47 · function

```
void llvm::PBQP::Solution::recordR0()
```

AST · строки 47–47

```
47 Операция — ++r0Reductions
```

<a id="sym-1920593"></a>

## llvm::PBQP::Solution::numR0Reductions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 50 · function

```
unsigned llvm::PBQP::Solution::numR0Reductions() const
```

AST · строки 50–50

```
50 Возвращает r0Reductions
```

<a id="sym-1920594"></a>

## llvm::PBQP::Solution::recordR1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 54 · function

```
void llvm::PBQP::Solution::recordR1()
```

AST · строки 54–54

```
54 Операция — ++r1Reductions
```

<a id="sym-1920595"></a>

## llvm::PBQP::Solution::numR1Reductions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 57 · function

```
unsigned llvm::PBQP::Solution::numR1Reductions() const
```

AST · строки 57–57

```
57 Возвращает r1Reductions
```

<a id="sym-1920596"></a>

## llvm::PBQP::Solution::recordR2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 61 · function

```
void llvm::PBQP::Solution::recordR2()
```

AST · строки 61–61

```
61 Операция — ++r2Reductions
```

<a id="sym-1920597"></a>

## llvm::PBQP::Solution::numR2Reductions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 64 · function

```
unsigned llvm::PBQP::Solution::numR2Reductions() const
```

AST · строки 64–64

```
64 Возвращает r2Reductions
```

<a id="sym-1920598"></a>

## llvm::PBQP::Solution::recordRN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 68 · function

```
void llvm::PBQP::Solution::recordRN()
```

AST · строки 68–68

```
68 Операция — ++ rNReductions
```

<a id="sym-1920599"></a>

## llvm::PBQP::Solution::numRNReductions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 71 · function

```
unsigned llvm::PBQP::Solution::numRNReductions() const
```

AST · строки 71–71

```
71 Возвращает rNReductions
```

<a id="sym-1920600"></a>

## llvm::PBQP::Solution::setSelection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 76 · function

```
void llvm::PBQP::Solution::setSelection(GraphBase::NodeId nodeId,unsigned selection)
```

AST · строки 76–78

```
77 Записывает в selections[nodeId] значение selection
```

<a id="sym-1920601"></a>

## llvm::PBQP::Solution::getSelection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQP/Solution.h, строка 83 · function

```
unsigned llvm::PBQP::Solution::getSelection(GraphBase::NodeId nodeId) const
```

AST · строки 83–87

```
84 Объявляет — SelectionsMap::const_iterator sItr = selections.find(nodeId);
85 Вызывает assert(sItr != selections.end() && "No selection for node.")
86 Возвращает sItr->second
```

<a id="sym-1920602"></a>

## llvm::PBQPRAConstraint::~PBQPRAConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQPRAConstraint.h, строка 41 · prototype

```
llvm::PBQPRAConstraint::~PBQPRAConstraint()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920603"></a>

## llvm::PBQPRAConstraint::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQPRAConstraint.h, строка 42 · prototype

```
void llvm::PBQPRAConstraint::apply(PBQPRAGraph & G)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920604"></a>

## llvm::PBQPRAConstraint::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQPRAConstraint.h, строка 44 · prototype

```
void llvm::PBQPRAConstraint::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920605"></a>

## llvm::PBQPRAConstraintList::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQPRAConstraint.h, строка 53 · function

```
void llvm::PBQPRAConstraintList::apply(PBQPRAGraph & G)
```

AST · строки 53–56

```
54 Перебор — for (auto &C : Constraints)
55   Вызывает C->apply(G)
```

<a id="sym-1920606"></a>

## llvm::PBQPRAConstraintList::addConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQPRAConstraint.h, строка 58 · function

```
void llvm::PBQPRAConstraintList::addConstraint(std::unique_ptr<PBQPRAConstraint> C)
```

AST · строки 58–61

```
59 Если (C)
60   Вызывает Constraints.push_back(std::move(C))
```

<a id="sym-1920607"></a>

## llvm::PBQPRAConstraintList::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PBQPRAConstraint.h, строка 64 · prototype

```
void llvm::PBQPRAConstraintList::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920608"></a>

## llvm::IdentifyingPassPtr::IdentifyingPassPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 62 · function

```
llvm::IdentifyingPassPtr::IdentifyingPassPtr()
```

AST · строки 62–62

```
62 Инициализирует — : P(nullptr), IsInstance(false)
62 Пустое тело функции.
```

<a id="sym-1920609"></a>

## llvm::IdentifyingPassPtr::IdentifyingPassPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 63 · function

```
llvm::IdentifyingPassPtr::IdentifyingPassPtr(AnalysisID IDPtr)
```

AST · строки 63–63

```
63 Инициализирует — : ID(IDPtr), IsInstance(false)
63 Пустое тело функции.
```

<a id="sym-1920610"></a>

## llvm::IdentifyingPassPtr::IdentifyingPassPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 64 · function

```
llvm::IdentifyingPassPtr::IdentifyingPassPtr(Pass * InstancePtr)
```

AST · строки 64–64

```
64 Инициализирует — : P(InstancePtr), IsInstance(true)
64 Пустое тело функции.
```

<a id="sym-1920611"></a>

## llvm::IdentifyingPassPtr::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 66 · function

```
bool llvm::IdentifyingPassPtr::isValid() const
```

AST · строки 66–66

```
66 Возвращает P
```

<a id="sym-1920612"></a>

## llvm::IdentifyingPassPtr::isInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 67 · function

```
bool llvm::IdentifyingPassPtr::isInstance() const
```

AST · строки 67–67

```
67 Возвращает IsInstance
```

<a id="sym-1920613"></a>

## llvm::IdentifyingPassPtr::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 69 · function

```
AnalysisID llvm::IdentifyingPassPtr::getID() const
```

AST · строки 69–72

```
70 Вызывает assert(!IsInstance && "Not a Pass ID")
71 Возвращает ID
```

<a id="sym-1920614"></a>

## llvm::IdentifyingPassPtr::getInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 73 · function

```
Pass * llvm::IdentifyingPassPtr::getInstance() const
```

AST · строки 73–76

```
74 Вызывает assert(IsInstance && "Not a Pass Instance")
75 Возвращает P
```

<a id="sym-1920615"></a>

## llvm::TargetPassConfig::TargetPassConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 127 · prototype

```
llvm::TargetPassConfig::TargetPassConfig(TargetMachine * tm,PassManagerBase & pm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920616"></a>

## llvm::TargetPassConfig::TargetPassConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 129 · prototype

```
llvm::TargetPassConfig::TargetPassConfig()
```

Комментарий исходника

```
Dummy constructor.
```

<a id="sym-1920617"></a>

## llvm::TargetPassConfig::getTM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 136 · function

```
TMC & llvm::TargetPassConfig::getTM() const
```

Границы Ctags · строки 136–138

```
137 Возвращает *static_cast<TMC*>(TM)
```

<a id="sym-1920618"></a>

## llvm::TargetPassConfig::setInitialized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 141 · function

```
void llvm::TargetPassConfig::setInitialized()
```

Выполняет присваивание Initialized из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в Initialized значение true
```

<a id="sym-1920619"></a>

## llvm::TargetPassConfig::getOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 143 · function

```
CodeGenOpt::Level llvm::TargetPassConfig::getOptLevel() const
```

Возвращает результат TM->getOptLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает TM->getOptLevel()
```

<a id="sym-1920620"></a>

## llvm::TargetPassConfig::setStartStopPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 155 · function

```
void llvm::TargetPassConfig::setStartStopPasses(AnalysisID StartBefore,AnalysisID StartAfter,AnalysisID StopAfter)
```

AST · строки 155–163

```
157 Если (StartAfter)
158   Вызывает assert(!StartBefore && "Start after and start before passes are given")
159 Записывает в this->StartBefore значение StartBefore
160 Записывает в this->StartAfter значение StartAfter
161 Записывает в this->StopAfter значение StopAfter
162 Записывает в Started значение (StartAfter == nullptr) && (StartBefore == nullptr)
```

<a id="sym-1920621"></a>

## llvm::TargetPassConfig::setDisableVerify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 165 · function

```
void llvm::TargetPassConfig::setDisableVerify(bool Disable)
```

Передаёт управление setOpt с аргументами DisableVerify, Disable. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает setOpt(DisableVerify, Disable)
```

<a id="sym-1920622"></a>

## llvm::TargetPassConfig::getEnableTailMerge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 167 · function

```
bool llvm::TargetPassConfig::getEnableTailMerge() const
```

AST · строки 167–167

```
167 Возвращает EnableTailMerge
```

<a id="sym-1920623"></a>

## llvm::TargetPassConfig::setEnableTailMerge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 168 · function

```
void llvm::TargetPassConfig::setEnableTailMerge(bool Enable)
```

Передаёт управление setOpt с аргументами EnableTailMerge, Enable. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает setOpt(EnableTailMerge, Enable)
```

<a id="sym-1920624"></a>

## llvm::TargetPassConfig::substitutePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 173 · prototype

```
void llvm::TargetPassConfig::substitutePass(AnalysisID StandardID,IdentifyingPassPtr TargetID)
```

Комментарий исходника

```
Allow the target to override a specific pass without overriding the pass
pipeline. When passes are added to the standard pipeline at the
point where StandardID is expected, add TargetID in its place.
```

<a id="sym-1920625"></a>

## llvm::TargetPassConfig::insertPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 176 · prototype

```
void llvm::TargetPassConfig::insertPass(AnalysisID TargetPassID,IdentifyingPassPtr InsertedPassID)
```

Комментарий исходника

```
Insert InsertedPassID pass after TargetPassID pass.
```

<a id="sym-1920626"></a>

## llvm::TargetPassConfig::enablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 179 · function

```
void llvm::TargetPassConfig::enablePass(AnalysisID PassID)
```

Передаёт управление substitutePass с аргументами PassID, PassID. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает substitutePass(PassID, PassID)
```

<a id="sym-1920627"></a>

## llvm::TargetPassConfig::disablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 182 · function

```
void llvm::TargetPassConfig::disablePass(AnalysisID PassID)
```

AST · строки 182–184

```
183 Вызывает substitutePass(PassID, IdentifyingPassPtr())
```

<a id="sym-1920628"></a>

## llvm::TargetPassConfig::getPassSubstitution

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 188 · prototype

```
IdentifyingPassPtr llvm::TargetPassConfig::getPassSubstitution(AnalysisID StandardID) const
```

Комментарий исходника

```
Return the pass substituted for StandardID by the target.
If no substitution exists, return StandardID.
```

<a id="sym-1920629"></a>

## llvm::TargetPassConfig::getOptimizeRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 191 · prototype

```
bool llvm::TargetPassConfig::getOptimizeRegAlloc() const
```

Комментарий исходника

```
Return true if the optimized regalloc pipeline is enabled.
```

<a id="sym-1920630"></a>

## llvm::TargetPassConfig::getEnableShrinkWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 194 · prototype

```
bool llvm::TargetPassConfig::getEnableShrinkWrap() const
```

Комментарий исходника

```
Return true if shrink wrapping is enabled.
```

<a id="sym-1920631"></a>

## llvm::TargetPassConfig::usingDefaultRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 198 · prototype

```
bool llvm::TargetPassConfig::usingDefaultRegAlloc() const
```

Комментарий исходника

```
Return true if the default global register allocator is in use and
has not be overriden on the command line with '-regalloc=...'
```

<a id="sym-1920632"></a>

## llvm::TargetPassConfig::addIRPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 202 · prototype

```
void llvm::TargetPassConfig::addIRPasses()
```

Комментарий исходника

```
Add common target configurable passes that perform LLVM IR to IR
transforms following machine independent optimization.
```

<a id="sym-1920633"></a>

## llvm::TargetPassConfig::addPassesToHandleExceptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 205 · prototype

```
void llvm::TargetPassConfig::addPassesToHandleExceptions()
```

Комментарий исходника

```
Add passes to lower exception handling for the code generator.
```

<a id="sym-1920634"></a>

## llvm::TargetPassConfig::addCodeGenPrepare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 209 · prototype

```
void llvm::TargetPassConfig::addCodeGenPrepare()
```

Комментарий исходника

```
Add pass to prepare the LLVM IR for code generation. This should be done
before exception handling preparation passes.
```

<a id="sym-1920635"></a>

## llvm::TargetPassConfig::addISelPrepare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 213 · prototype

```
void llvm::TargetPassConfig::addISelPrepare()
```

Комментарий исходника

```
Add common passes that perform LLVM IR to IR transforms in preparation for
instruction selection.
```

<a id="sym-1920636"></a>

## llvm::TargetPassConfig::addInstSelector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 217 · function

```
bool llvm::TargetPassConfig::addInstSelector()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–219

```
218 Возвращает true
```

<a id="sym-1920637"></a>

## llvm::TargetPassConfig::addMachinePasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 223 · prototype

```
void llvm::TargetPassConfig::addMachinePasses()
```

Комментарий исходника

```
Add the complete, standard set of LLVM CodeGen passes.
Fully developed targets will not generally override this.
```

<a id="sym-1920638"></a>

## llvm::TargetPassConfig::createMachineScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 235 · function

```
ScheduleDAGInstrs * llvm::TargetPassConfig::createMachineScheduler(MachineSchedContext * C) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 235–237

```
236 Возвращает nullptr
```

<a id="sym-1920639"></a>

## llvm::TargetPassConfig::createPostMachineScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 242 · function

```
ScheduleDAGInstrs * llvm::TargetPassConfig::createPostMachineScheduler(MachineSchedContext * C) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–244

```
243 Возвращает nullptr
```

<a id="sym-1920640"></a>

## llvm::TargetPassConfig::setOpt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 248 · prototype

```
void llvm::TargetPassConfig::setOpt(bool & Opt,bool Val)
```

Комментарий исходника

```
Helper to verify the analysis is really immutable.
```

<a id="sym-1920641"></a>

## llvm::TargetPassConfig::addPreISel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 259 · function

```
bool llvm::TargetPassConfig::addPreISel()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 259–261

```
260 Возвращает true
```

<a id="sym-1920642"></a>

## llvm::TargetPassConfig::addMachineSSAOptimization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 265 · prototype

```
void llvm::TargetPassConfig::addMachineSSAOptimization()
```

Комментарий исходника

```
addMachineSSAOptimization - Add standard passes that optimize machine
instructions in SSA form.
```

<a id="sym-1920643"></a>

## llvm::TargetPassConfig::addILPOpts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 273 · function

```
bool llvm::TargetPassConfig::addILPOpts()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–275

```
274 Возвращает false
```

<a id="sym-1920644"></a>

## llvm::TargetPassConfig::addPreRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 279 · function

```
void llvm::TargetPassConfig::addPreRegAlloc()
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1920645"></a>

## llvm::TargetPassConfig::createTargetRegisterAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 283 · prototype

```
FunctionPass * llvm::TargetPassConfig::createTargetRegisterAllocator(bool Optimized)
```

Комментарий исходника

```
createTargetRegisterAllocator - Create the register allocator pass for
this target at the current optimization level.
```

<a id="sym-1920646"></a>

## llvm::TargetPassConfig::addFastRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 287 · prototype

```
void llvm::TargetPassConfig::addFastRegAlloc(FunctionPass * RegAllocPass)
```

Комментарий исходника

```
addFastRegAlloc - Add the minimum set of target-independent passes that
are required for fast register allocation.
```

<a id="sym-1920647"></a>

## llvm::TargetPassConfig::addOptimizedRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 291 · prototype

```
void llvm::TargetPassConfig::addOptimizedRegAlloc(FunctionPass * RegAllocPass)
```

Комментарий исходника

```
addOptimizedRegAlloc - Add passes related to register allocation.
LLVMTargetMachine provides standard regalloc passes for most targets.
```

<a id="sym-1920648"></a>

## llvm::TargetPassConfig::addPreRewrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 301 · function

```
bool llvm::TargetPassConfig::addPreRewrite()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 301–303

```
302 Возвращает false
```

<a id="sym-1920649"></a>

## llvm::TargetPassConfig::addPostRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 307 · function

```
void llvm::TargetPassConfig::addPostRegAlloc()
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-1920650"></a>

## llvm::TargetPassConfig::addMachineLateOptimization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 310 · prototype

```
void llvm::TargetPassConfig::addMachineLateOptimization()
```

Комментарий исходника

```
Add passes that optimize machine instructions after register allocation.
```

<a id="sym-1920651"></a>

## llvm::TargetPassConfig::addPreSched2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 314 · function

```
void llvm::TargetPassConfig::addPreSched2()
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1920652"></a>

## llvm::TargetPassConfig::addGCPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 319 · prototype

```
bool llvm::TargetPassConfig::addGCPasses()
```

Комментарий исходника

```
addGCPasses - Add late codegen passes that analyze code for garbage
collection. This should return true if GC info should be printed after
these passes.
```

<a id="sym-1920653"></a>

## llvm::TargetPassConfig::addBlockPlacement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 322 · prototype

```
void llvm::TargetPassConfig::addBlockPlacement()
```

Комментарий исходника

```
Add standard basic block placement passes.
```

<a id="sym-1920654"></a>

## llvm::TargetPassConfig::addPreEmitPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 326 · function

```
void llvm::TargetPassConfig::addPreEmitPass()
```

AST · строки 326–326

```
326 Пустое тело функции.
```

<a id="sym-1920655"></a>

## llvm::TargetPassConfig::addPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 337 · prototype

```
AnalysisID llvm::TargetPassConfig::addPass(AnalysisID PassID,bool verifyAfter=true,bool printAfter=true)
```

Комментарий исходника

```
Add a CodeGen pass at this point in the pipeline after checking overrides.
Return the pass that was added, or zero if no pass was added.
@p printAfter    if true and adding a machine function pass add an extra
machine printer pass afterwards
@p verifyAfter   if true and adding a machine function pass add an extra
machine verification pass afterwards.
```

<a id="sym-1920656"></a>

## llvm::TargetPassConfig::addPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 347 · prototype

```
void llvm::TargetPassConfig::addPass(Pass * P,bool verifyAfter=true,bool printAfter=true)
```

Комментарий исходника

```
Add a pass to the PassManager if that pass is supposed to be run, as
determined by the StartAfter and StopAfter options. Takes ownership of the
pass.
@p printAfter    if true and adding a machine function pass add an extra
machine printer pass afterwards
@p verifyAfter   if true and adding a machine function pass add an extra
machine verification pass afterwards.
```

<a id="sym-1920657"></a>

## llvm::TargetPassConfig::createRegAllocPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 351 · prototype

```
FunctionPass * llvm::TargetPassConfig::createRegAllocPass(bool Optimized)
```

Комментарий исходника

```
addMachinePasses helper to create the target-selected or overriden
regalloc pass.
```

<a id="sym-1920658"></a>

## llvm::TargetPassConfig::printAndVerify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 356 · prototype

```
void llvm::TargetPassConfig::printAndVerify(const std::string & Banner)
```

Комментарий исходника

```
printAndVerify - Add a pass to dump then verify the machine function, if
those steps are enabled.
```

<a id="sym-1920659"></a>

## llvm::TargetPassConfig::addPrintPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 359 · prototype

```
void llvm::TargetPassConfig::addPrintPass(const std::string & Banner)
```

Комментарий исходника

```
Add a pass to print the machine function if printing is enabled.
```

<a id="sym-1920660"></a>

## llvm::TargetPassConfig::addVerifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 363 · prototype

```
void llvm::TargetPassConfig::addVerifyPass(const std::string & Banner)
```

Комментарий исходника

```
Add a pass to perform basic verification of the machine function if
verification is enabled.
```

<a id="sym-1920661"></a>

## llvm::createAtomicExpandPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 369 · prototype

```
FunctionPass * llvm::createAtomicExpandPass(const TargetMachine * TM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920662"></a>

## llvm::createUnreachableBlockEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 377 · prototype

```
FunctionPass * llvm::createUnreachableBlockEliminationPass()
```

Комментарий исходника

```
createUnreachableBlockEliminationPass - The LLVM code generator does not
work well with unreachable basic blocks (what live ranges make sense for a
block that cannot be reached?).  As such, a code generator should either
not instruction select unreachable blocks, or run this pass as its
last LLVM modifying pass to clean up blocks that are not reachable from
the entry block.
```

<a id="sym-1920663"></a>

## llvm::createMachineFunctionPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 382 · prototype

```
MachineFunctionPass * llvm::createMachineFunctionPrinterPass(raw_ostream & OS,const std::string & Banner="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1920664"></a>

## llvm::createPrintMIRPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 387 · prototype

```
MachineFunctionPass * llvm::createPrintMIRPass(raw_ostream & OS)
```

Комментарий исходника

```
MIRPrinting pass - this pass prints out the LLVM IR into the given stream
using the MIR serialization format.
```

<a id="sym-1920665"></a>

## llvm::createCodeGenPreparePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 391 · prototype

```
FunctionPass * llvm::createCodeGenPreparePass(const TargetMachine * TM=nullptr)
```

Комментарий исходника

```
createCodeGenPreparePass - Transform the code to expose more pattern
matching during instruction selection.
```

<a id="sym-1920666"></a>

## llvm::createFastRegisterAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 465 · prototype

```
FunctionPass * llvm::createFastRegisterAllocator()
```

Комментарий исходника

```
FastRegisterAllocation Pass - This pass register allocates as fast as
possible. It is best suited for debug code where live ranges are short.
```

<a id="sym-1920667"></a>

## llvm::createBasicRegisterAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 470 · prototype

```
FunctionPass * llvm::createBasicRegisterAllocator()
```

Комментарий исходника

```
BasicRegisterAllocation Pass - This pass implements a degenerate global
register allocator using the basic regalloc framework.
```

<a id="sym-1920668"></a>

## llvm::createGreedyRegisterAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 475 · prototype

```
FunctionPass * llvm::createGreedyRegisterAllocator()
```

Комментарий исходника

```
Greedy register allocation pass - This pass implements a global register
allocator for optimized builds.
```

<a id="sym-1920669"></a>

## llvm::createDefaultPBQPRegisterAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 480 · prototype

```
FunctionPass * llvm::createDefaultPBQPRegisterAllocator()
```

Комментарий исходника

```
PBQPRegisterAllocation Pass - This pass implements the Partitioned Boolean
Quadratic Prograaming (PBQP) based register allocator.
```

<a id="sym-1920670"></a>

## llvm::createIfConverter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 530 · prototype

```
FunctionPass * llvm::createIfConverter(std::function<bool (const Function &)> Ftor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920671"></a>

## llvm::createGCLoweringPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 543 · prototype

```
FunctionPass * llvm::createGCLoweringPass()
```

Комментарий исходника

```
GCLowering Pass - Used by gc.root to perform its default lowering
operations.
```

<a id="sym-1920672"></a>

## llvm::createShadowStackGCLoweringPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 548 · prototype

```
FunctionPass * llvm::createShadowStackGCLoweringPass()
```

Комментарий исходника

```
ShadowStackGCLowering - Implements the custom lowering mechanism
used by the shadow stack GC.  Only runs on functions which opt in to
the shadow stack collector.
```

<a id="sym-1920673"></a>

## llvm::createGCInfoPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 558 · prototype

```
FunctionPass * llvm::createGCInfoPrinter(raw_ostream & OS)
```

Комментарий исходника

```
Creates a pass to print GC metadata.
```

<a id="sym-1920674"></a>

## llvm::createStackProtectorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 590 · prototype

```
FunctionPass * llvm::createStackProtectorPass(const TargetMachine * TM)
```

Комментарий исходника

```
createStackProtectorPass - This pass adds stack protectors to functions.
```

<a id="sym-1920675"></a>

## llvm::createMachineVerifierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 595 · prototype

```
FunctionPass * llvm::createMachineVerifierPass(const std::string & Banner)
```

Комментарий исходника

```
createMachineVerifierPass - This pass verifies cenerated machine code
instructions for correctness.
```

<a id="sym-1920676"></a>

## llvm::createDwarfEHPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 599 · prototype

```
FunctionPass * llvm::createDwarfEHPass(const TargetMachine * TM)
```

Комментарий исходника

```
createDwarfEHPass - This pass mulches exception handling code into a form
adapted to code generation.  Required if using dwarf exception handling.
```

<a id="sym-1920677"></a>

## llvm::createWinEHPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 603 · prototype

```
FunctionPass * llvm::createWinEHPass(const TargetMachine * TM)
```

Комментарий исходника

```
createWinEHPass - Prepares personality functions used by MSVC on Windows,
in addition to the Itanium LSDA based personalities.
```

<a id="sym-1920678"></a>

## llvm::createSjLjEHPreparePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 608 · prototype

```
FunctionPass * llvm::createSjLjEHPreparePass()
```

Комментарий исходника

```
createSjLjEHPreparePass - This pass adapts exception handling code to use
the GCC-style builtin setjmp/longjmp (sjlj) to handling EH control flow.
```

<a id="sym-1920679"></a>

## llvm::createExecutionDependencyFixPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 625 · prototype

```
FunctionPass * llvm::createExecutionDependencyFixPass(const TargetRegisterClass * RC)
```

Комментарий исходника

```
createExecutionDependencyFixPass - This pass fixes execution time
problems with dependent instructions, such as switching execution
domains to match.

The pass will examine instructions using and defining registers in RC.
```

<a id="sym-1920680"></a>

## llvm::createUnpackMachineBundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 631 · prototype

```
FunctionPass * llvm::createUnpackMachineBundles(std::function<bool (const Function &)> Ftor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920681"></a>

## llvm::createJumpInstrTablesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 643 · prototype

```
ModulePass * llvm::createJumpInstrTablesPass()
```

Комментарий исходника

```
createJumpInstrTables - This pass creates jump-instruction tables.
```

<a id="sym-1920682"></a>

## llvm::createForwardControlFlowIntegrityPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 647 · prototype

```
ModulePass * llvm::createForwardControlFlowIntegrityPass()
```

Комментарий исходника

```
createForwardControlFlowIntegrityPass - This pass adds control-flow
integrity.
```

<a id="sym-1920683"></a>

## llvm::createInterleavedAccessPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/Passes.h, строка 652 · prototype

```
FunctionPass * llvm::createInterleavedAccessPass(const TargetMachine * TM)
```

Комментарий исходника

```
InterleavedAccess Pass - This pass identifies and matches interleaved
memory accesses to target specific intrinsics.
```

<a id="sym-1920684"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 24 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineMemOperand & MMO)
```

[Разбор связанной реализации](symbols-1920.md#sym-1919768)

<a id="sym-1920685"></a>

## llvm::PseudoSourceValue::printCustom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 37 · prototype

```
void llvm::PseudoSourceValue::printCustom(raw_ostream & O) const
```

Комментарий исходника

```
printCustom - Implement printing for PseudoSourceValue. This is called
from Value::print or Value's operator<<.
```

<a id="sym-1920686"></a>

## llvm::PseudoSourceValue::PseudoSourceValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 43 · prototype

```
llvm::PseudoSourceValue::PseudoSourceValue(bool isFixed=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920687"></a>

## llvm::PseudoSourceValue::~PseudoSourceValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 45 · prototype

```
llvm::PseudoSourceValue::~PseudoSourceValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920688"></a>

## llvm::PseudoSourceValue::isConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 50 · prototype

```
bool llvm::PseudoSourceValue::isConstant(const MachineFrameInfo *) const
```

Комментарий исходника

```
isConstant - Test whether the memory pointed to by this
PseudoSourceValue has a constant value.
```

<a id="sym-1920689"></a>

## llvm::PseudoSourceValue::isAliased

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 54 · prototype

```
bool llvm::PseudoSourceValue::isAliased(const MachineFrameInfo *) const
```

Комментарий исходника

```
isAliased - Test whether the memory pointed to by this
PseudoSourceValue may also be pointed to by an LLVM IR Value.
```

<a id="sym-1920690"></a>

## llvm::PseudoSourceValue::mayAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 58 · prototype

```
bool llvm::PseudoSourceValue::mayAlias(const MachineFrameInfo *) const
```

Комментарий исходника

```
mayAlias - Return true if the memory pointed to by this
PseudoSourceValue can ever alias an LLVM IR Value.
```

<a id="sym-1920691"></a>

## llvm::PseudoSourceValue::getFixedStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 62 · prototype

```
const PseudoSourceValue * llvm::PseudoSourceValue::getFixedStack(int FI)
```

Комментарий исходника

```
A pseudo source value referencing a fixed stack frame entry,
e.g., a spill slot.
```

<a id="sym-1920692"></a>

## llvm::PseudoSourceValue::getStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 66 · prototype

```
const PseudoSourceValue * llvm::PseudoSourceValue::getStack()
```

Комментарий исходника

```
A pseudo source value referencing the area below the stack frame of
a function, e.g., the argument space.
```

<a id="sym-1920693"></a>

## llvm::PseudoSourceValue::getGOT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 70 · prototype

```
const PseudoSourceValue * llvm::PseudoSourceValue::getGOT()
```

Комментарий исходника

```
A pseudo source value referencing the global offset table
(or something the like).
```

<a id="sym-1920694"></a>

## llvm::PseudoSourceValue::getConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 75 · prototype

```
const PseudoSourceValue * llvm::PseudoSourceValue::getConstantPool()
```

Комментарий исходника

```
A pseudo source value referencing the constant pool. Since constant
pools are constant, this doesn't need to identify a specific constant
pool entry.
```

<a id="sym-1920695"></a>

## llvm::PseudoSourceValue::getJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 79 · prototype

```
const PseudoSourceValue * llvm::PseudoSourceValue::getJumpTable()
```

Комментарий исходника

```
A pseudo source value referencing a jump table. Since jump tables are
constant, this doesn't need to identify a specific jump table.
```

<a id="sym-1920696"></a>

## llvm::FixedStackPseudoSourceValue::FixedStackPseudoSourceValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 88 · function

```
llvm::FixedStackPseudoSourceValue::FixedStackPseudoSourceValue(int fi)
```

AST · строки 88–89

```
88 Инициализирует — : PseudoSourceValue(true), FI(fi)
89 Пустое тело функции.
```

<a id="sym-1920697"></a>

## llvm::FixedStackPseudoSourceValue::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 94 · function

```
bool llvm::FixedStackPseudoSourceValue::classof(const PseudoSourceValue * V)
```

Результат определяет оператор == для левого операнда V->isFixed и правого операнда true.

AST · строки 94–96

```
95 Возвращает V->isFixed == true
```

<a id="sym-1920698"></a>

## llvm::FixedStackPseudoSourceValue::isConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 98 · prototype

```
bool llvm::FixedStackPseudoSourceValue::isConstant(const MachineFrameInfo * MFI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920699"></a>

## llvm::FixedStackPseudoSourceValue::isAliased

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 100 · prototype

```
bool llvm::FixedStackPseudoSourceValue::isAliased(const MachineFrameInfo * MFI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920700"></a>

## llvm::FixedStackPseudoSourceValue::mayAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 102 · prototype

```
bool llvm::FixedStackPseudoSourceValue::mayAlias(const MachineFrameInfo *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920701"></a>

## llvm::FixedStackPseudoSourceValue::printCustom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 104 · prototype

```
void llvm::FixedStackPseudoSourceValue::printCustom(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920702"></a>

## llvm::FixedStackPseudoSourceValue::getFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/PseudoSourceValue.h, строка 106 · function

```
int llvm::FixedStackPseudoSourceValue::getFrameIndex() const
```

AST · строки 106–106

```
106 Возвращает FI
```

<a id="sym-1920703"></a>

## llvm::PBQP::RegAlloc::getSpillOptionIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 33 · function

```
unsigned llvm::PBQP::RegAlloc::getSpillOptionIdx()
```

AST · строки 33–33

```
33 Возвращает 0
```

<a id="sym-1920704"></a>

## llvm::PBQP::RegAlloc::MatrixMetadata::MatrixMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 40 · prototype

```
llvm::PBQP::RegAlloc::MatrixMetadata::MatrixMetadata(const MatrixMetadata &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920705"></a>

## llvm::PBQP::RegAlloc::MatrixMetadata::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 41 · prototype

```
void llvm::PBQP::RegAlloc::MatrixMetadata::operator =(const MatrixMetadata &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920706"></a>

## llvm::PBQP::RegAlloc::MatrixMetadata::MatrixMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 43 · function

```
llvm::PBQP::RegAlloc::MatrixMetadata::MatrixMetadata(const Matrix & M)
```

AST · строки 43–66

```
44 Инициализирует — : WorstRow(0), WorstCol(0), UnsafeRows(new bool[M.getRows() - 1]()), UnsafeCols(new bool[M.getCols() - 1]())
48 Объявляет — unsigned* ColCounts = new unsigned[M.getCols() - 1]();
50 Цикл — for (unsigned i = 1; i < M.getRows(); ++i)
51   Объявляет — unsigned RowCount = 0;
52   Цикл — for (unsigned j = 1; j < M.getCols(); ++j)
53     Если (M[i][j] == std::numeric_limits<PBQPNum>::infinity())
54       Операция — ++RowCount
55       Операция — ++ColCounts[j - 1]
56       Записывает в UnsafeRows[i - 1] значение true
57       Записывает в UnsafeCols[j - 1] значение true
60   Записывает в WorstRow значение std::max(WorstRow, RowCount)
62 Объявляет — unsigned WorstColCountForCurRow = *std::max_element(ColCounts, ColCounts + M.getCols() - 1);
64 Записывает в WorstCol значение std::max(WorstCol, WorstColCountForCurRow)
65 Операция — delete[] ColCounts
```

<a id="sym-1920707"></a>

## llvm::PBQP::RegAlloc::MatrixMetadata::getWorstRow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 68 · function

```
unsigned llvm::PBQP::RegAlloc::MatrixMetadata::getWorstRow() const
```

AST · строки 68–68

```
68 Возвращает WorstRow
```

<a id="sym-1920708"></a>

## llvm::PBQP::RegAlloc::MatrixMetadata::getWorstCol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 69 · function

```
unsigned llvm::PBQP::RegAlloc::MatrixMetadata::getWorstCol() const
```

AST · строки 69–69

```
69 Возвращает WorstCol
```

<a id="sym-1920709"></a>

## llvm::PBQP::RegAlloc::MatrixMetadata::getUnsafeRows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 70 · function

```
const bool * llvm::PBQP::RegAlloc::MatrixMetadata::getUnsafeRows() const
```

Возвращает результат UnsafeRows.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает UnsafeRows.get()
```

<a id="sym-1920710"></a>

## llvm::PBQP::RegAlloc::MatrixMetadata::getUnsafeCols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 71 · function

```
const bool * llvm::PBQP::RegAlloc::MatrixMetadata::getUnsafeCols() const
```

Возвращает результат UnsafeCols.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает UnsafeCols.get()
```

<a id="sym-1920711"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 84 · function

```
llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector()
```

AST · строки 84–84

```
84 Инициализирует — : NumOpts(0), Opts(nullptr)
84 Пустое тело функции.
```

<a id="sym-1920712"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 86 · function

```
llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector(const std::vector<unsigned> & OptVec)
```

AST · строки 86–89

```
87 Инициализирует — : NumOpts(OptVec.size()), Opts(new unsigned[NumOpts])
88 Вызывает std::copy(OptVec.begin(), OptVec.end(), Opts.get())
```

<a id="sym-1920713"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 91 · function

```
llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector(const AllowedRegVector & Other)
```

AST · строки 91–94

```
92 Инициализирует — : NumOpts(Other.NumOpts), Opts(new unsigned[NumOpts])
93 Вызывает std::copy(Other.Opts.get(), Other.Opts.get() + NumOpts, Opts.get())
```

<a id="sym-1920714"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 96 · function

```
llvm::PBQP::RegAlloc::AllowedRegVector::AllowedRegVector(AllowedRegVector && Other)
```

AST · строки 96–97

```
97 Инициализирует — : NumOpts(std::move(Other.NumOpts)), Opts(std::move(Other.Opts))
97 Пустое тело функции.
```

<a id="sym-1920715"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 99 · function

```
AllowedRegVector & llvm::PBQP::RegAlloc::AllowedRegVector::operator =(const AllowedRegVector & Other)
```

Границы Ctags · строки 99–104

```
100 Записывает в NumOpts значение Other.NumOpts
101 Вызывает Opts.reset(new unsigned[NumOpts])
102 Вызывает std::copy(Other.Opts.get(), Other.Opts.get() + NumOpts, Opts.get())
103 Возвращает *this
```

<a id="sym-1920716"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 106 · function

```
AllowedRegVector & llvm::PBQP::RegAlloc::AllowedRegVector::operator =(AllowedRegVector && Other)
```

Границы Ctags · строки 106–110

```
107 Записывает в NumOpts значение std::move(Other.NumOpts)
108 Записывает в Opts значение std::move(Other.Opts)
109 Возвращает *this
```

<a id="sym-1920717"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 112 · function

```
unsigned llvm::PBQP::RegAlloc::AllowedRegVector::size() const
```

AST · строки 112–112

```
112 Возвращает NumOpts
```

<a id="sym-1920718"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 113 · function

```
unsigned llvm::PBQP::RegAlloc::AllowedRegVector::operator [](size_t I) const
```

Возвращает результат индексирования Opts значением I. Проверка допустимости индекса внутри оператора [] зависит от типа Opts.

AST · строки 113–113

```
113 Возвращает Opts[I]
```

<a id="sym-1920719"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 115 · function

```
bool llvm::PBQP::RegAlloc::AllowedRegVector::operator ==(const AllowedRegVector & Other) const
```

AST · строки 115–119

```
116 Если (NumOpts != Other.NumOpts)
117   Возвращает false
118 Возвращает std::equal(Opts.get(), Opts.get() + NumOpts, Other.Opts.get())
```

<a id="sym-1920720"></a>

## llvm::PBQP::RegAlloc::AllowedRegVector::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 121 · function

```
bool llvm::PBQP::RegAlloc::AllowedRegVector::operator !=(const AllowedRegVector & Other) const
```

AST · строки 121–123

```
122 Возвращает !(*this == Other)
```

<a id="sym-1920721"></a>

## llvm::PBQP::RegAlloc::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 130 · function

```
hash_code llvm::PBQP::RegAlloc::hash_value(const AllowedRegVector & OptRegs)
```

AST · строки 130–135

```
131 Объявляет — unsigned *OStart = OptRegs.Opts.get();
132 Объявляет — unsigned *OEnd = OptRegs.Opts.get() + OptRegs.NumOpts;
133 Возвращает hash_combine(OptRegs.NumOpts, hash_combine_range(OStart, OEnd))
```

<a id="sym-1920722"></a>

## llvm::PBQP::RegAlloc::GraphMetadata::GraphMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 145 · function

```
llvm::PBQP::RegAlloc::GraphMetadata::GraphMetadata(MachineFunction & MF,LiveIntervals & LIS,MachineBlockFrequencyInfo & MBFI)
```

AST · строки 145–148

```
148 Инициализирует — : MF(MF), LIS(LIS), MBFI(MBFI)
148 Пустое тело функции.
```

<a id="sym-1920723"></a>

## llvm::PBQP::RegAlloc::GraphMetadata::setNodeIdForVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 154 · function

```
void llvm::PBQP::RegAlloc::GraphMetadata::setNodeIdForVReg(unsigned VReg,GraphBase::NodeId NId)
```

AST · строки 154–156

```
155 Записывает в VRegToNodeId[VReg] значение NId
```

<a id="sym-1920724"></a>

## llvm::PBQP::RegAlloc::GraphMetadata::getNodeIdForVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 158 · function

```
GraphBase::NodeId llvm::PBQP::RegAlloc::GraphMetadata::getNodeIdForVReg(unsigned VReg) const
```

AST · строки 158–163

```
159 Объявляет — auto VRegItr = VRegToNodeId.find(VReg);
160 Если (VRegItr == VRegToNodeId.end())
161   Возвращает GraphBase::invalidNodeId()
162 Возвращает VRegItr->second
```

<a id="sym-1920725"></a>

## llvm::PBQP::RegAlloc::GraphMetadata::eraseNodeIdForVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 165 · function

```
void llvm::PBQP::RegAlloc::GraphMetadata::eraseNodeIdForVReg(unsigned VReg)
```

Передаёт управление VRegToNodeId.erase с аргументами VReg. Сам вызов записан как отдельная инструкция.

AST · строки 165–167

```
166 Вызывает VRegToNodeId.erase(VReg)
```

<a id="sym-1920726"></a>

## llvm::PBQP::RegAlloc::GraphMetadata::getAllowedRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 169 · function

```
AllowedRegVecRef llvm::PBQP::RegAlloc::GraphMetadata::getAllowedRegs(AllowedRegVector Allowed)
```

AST · строки 169–171

```
170 Возвращает AllowedRegVecs.getValue(std::move(Allowed))
```

<a id="sym-1920727"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::NodeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 193 · function

```
llvm::PBQP::RegAlloc::NodeMetadata::NodeMetadata()
```

AST · строки 193–199

```
194 Инициализирует — : RS(Unprocessed), NumOpts(0), DeniedOpts(0), OptUnsafeEdges(nullptr), VReg(0) #ifndef NDEBUG , everConservativelyAllocatable(false)
199 Пустое тело функции.
```

<a id="sym-1920728"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::NodeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 203 · function

```
llvm::PBQP::RegAlloc::NodeMetadata::NodeMetadata(const NodeMetadata & Other)
```

AST · строки 203–215

```
204 Инициализирует — : RS(Other.RS), NumOpts(Other.NumOpts), DeniedOpts(Other.DeniedOpts), OptUnsafeEdges(new unsigned[NumOpts]), VReg(Other.VReg), AllowedRegs(Other.AllowedRegs) #ifndef NDEBUG , everConservativelyAllocatable(Other.everConservativelyAllocatable)
211 Если (NumOpts > 0)
212   Вызывает std::copy(&Other.OptUnsafeEdges[0], &Other.OptUnsafeEdges[NumOpts], &OptUnsafeEdges[0])
```

<a id="sym-1920729"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::NodeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 219 · function

```
llvm::PBQP::RegAlloc::NodeMetadata::NodeMetadata(NodeMetadata && Other)
```

AST · строки 219–226

```
220 Инициализирует — : RS(Other.RS), NumOpts(Other.NumOpts), DeniedOpts(Other.DeniedOpts), OptUnsafeEdges(std::move(Other.OptUnsafeEdges)), VReg(Other.VReg), AllowedRegs(std::move(Other.AllowedRegs)) #ifndef NDEBUG , everConservativelyAllocatable(Other.everConservativelyAllocatable)
226 Пустое тело функции.
```

<a id="sym-1920730"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 230 · function

```
NodeMetadata & llvm::PBQP::RegAlloc::NodeMetadata::operator =(const NodeMetadata & Other)
```

Границы Ctags · строки 230–243

```
231 Записывает в RS значение Other.RS
232 Записывает в NumOpts значение Other.NumOpts
233 Записывает в DeniedOpts значение Other.DeniedOpts
234 Вызывает OptUnsafeEdges.reset(new unsigned[NumOpts])
235 Вызывает std::copy(Other.OptUnsafeEdges.get(), Other.OptUnsafeEdges.get() + NumOpts, OptUnsafeEdges.get())
237 Записывает в VReg значение Other.VReg
238 Записывает в AllowedRegs значение Other.AllowedRegs
239 Ветка препроцессора — #ifndef NDEBUG
240   Записывает в everConservativelyAllocatable значение Other.everConservativelyAllocatable
242 Возвращает *this
```

<a id="sym-1920731"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 247 · function

```
NodeMetadata & llvm::PBQP::RegAlloc::NodeMetadata::operator =(NodeMetadata && Other)
```

Границы Ctags · строки 247–258

```
248 Записывает в RS значение Other.RS
249 Записывает в NumOpts значение Other.NumOpts
250 Записывает в DeniedOpts значение Other.DeniedOpts
251 Записывает в OptUnsafeEdges значение std::move(Other.OptUnsafeEdges)
252 Записывает в VReg значение Other.VReg
253 Записывает в AllowedRegs значение std::move(Other.AllowedRegs)
254 Ветка препроцессора — #ifndef NDEBUG
255   Записывает в everConservativelyAllocatable значение Other.everConservativelyAllocatable
257 Возвращает *this
```

<a id="sym-1920732"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::setVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 260 · function

```
void llvm::PBQP::RegAlloc::NodeMetadata::setVReg(unsigned VReg)
```

Выполняет присваивание this->VReg из VReg. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–260

```
260 Записывает в this->VReg значение VReg
```

<a id="sym-1920733"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::getVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 261 · function

```
unsigned llvm::PBQP::RegAlloc::NodeMetadata::getVReg() const
```

AST · строки 261–261

```
261 Возвращает VReg
```

<a id="sym-1920734"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::setAllowedRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 263 · function

```
void llvm::PBQP::RegAlloc::NodeMetadata::setAllowedRegs(GraphMetadata::AllowedRegVecRef AllowedRegs)
```

AST · строки 263–265

```
264 Записывает в this->AllowedRegs значение std::move(AllowedRegs)
```

<a id="sym-1920735"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::getAllowedRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 266 · function

```
const AllowedRegVector & llvm::PBQP::RegAlloc::NodeMetadata::getAllowedRegs() const
```

Границы Ctags · строки 266–266

```
266 Возвращает *AllowedRegs
```

<a id="sym-1920736"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::setup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 268 · function

```
void llvm::PBQP::RegAlloc::NodeMetadata::setup(const Vector & Costs)
```

AST · строки 268–271

```
269 Записывает в NumOpts значение Costs.getLength() - 1
270 Записывает в OptUnsafeEdges значение std::unique_ptr<unsigned[]>(new unsigned[NumOpts]())
```

<a id="sym-1920737"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::getReductionState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 273 · function

```
ReductionState llvm::PBQP::RegAlloc::NodeMetadata::getReductionState() const
```

AST · строки 273–273

```
273 Возвращает RS
```

<a id="sym-1920738"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::setReductionState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 274 · function

```
void llvm::PBQP::RegAlloc::NodeMetadata::setReductionState(ReductionState RS)
```

AST · строки 274–284

```
275 Вызывает assert(RS >= this->RS && "A node's reduction state can not be downgraded")
276 Записывает в this->RS значение RS
278 Ветка препроцессора — #ifndef NDEBUG
281   Если (RS == ConservativelyAllocatable)
282     Записывает в everConservativelyAllocatable значение true
```

<a id="sym-1920739"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::handleAddEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 287 · function

```
void llvm::PBQP::RegAlloc::NodeMetadata::handleAddEdge(const MatrixMetadata & MD,bool Transpose)
```

AST · строки 287–293

```
288 Обновляет DeniedOpts операцией += с Transpose ? MD.getWorstRow() : MD.getWorstCol()
289 Объявляет — const bool* UnsafeOpts = Transpose ? MD.getUnsafeCols() : MD.getUnsafeRows();
291 Цикл — for (unsigned i = 0; i < NumOpts; ++i)
292   Обновляет OptUnsafeEdges[i] операцией += с UnsafeOpts[i]
```

<a id="sym-1920740"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::handleRemoveEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 295 · function

```
void llvm::PBQP::RegAlloc::NodeMetadata::handleRemoveEdge(const MatrixMetadata & MD,bool Transpose)
```

AST · строки 295–301

```
296 Обновляет DeniedOpts операцией -= с Transpose ? MD.getWorstRow() : MD.getWorstCol()
297 Объявляет — const bool* UnsafeOpts = Transpose ? MD.getUnsafeCols() : MD.getUnsafeRows();
299 Цикл — for (unsigned i = 0; i < NumOpts; ++i)
300   Обновляет OptUnsafeEdges[i] операцией -= с UnsafeOpts[i]
```

<a id="sym-1920741"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::isConservativelyAllocatable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 303 · function

```
bool llvm::PBQP::RegAlloc::NodeMetadata::isConservativelyAllocatable() const
```

AST · строки 303–307

```
304 Возвращает (DeniedOpts < NumOpts) || (std::find(&OptUnsafeEdges[0], &OptUnsafeEdges[NumOpts], 0) != &OptUnsafeEdges[NumOpts])
```

<a id="sym-1920742"></a>

## llvm::PBQP::RegAlloc::NodeMetadata::wasConservativelyAllocatable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 310 · function

```
bool llvm::PBQP::RegAlloc::NodeMetadata::wasConservativelyAllocatable() const
```

AST · строки 310–312

```
311 Возвращает everConservativelyAllocatable
```

<a id="sym-1920743"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::RegAllocSolverImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 347 · function

```
llvm::PBQP::RegAlloc::RegAllocSolverImpl::RegAllocSolverImpl(Graph & G)
```

AST · строки 347–347

```
347 Инициализирует — : G(G)
347 Пустое тело функции.
```

<a id="sym-1920744"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::solve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 349 · function

```
Solution llvm::PBQP::RegAlloc::RegAllocSolverImpl::solve()
```

AST · строки 349–356

```
350 Вызывает G.setSolver(*this)
351 Объявляет — Solution S;
352 Вызывает setup()
353 Записывает в S значение backpropagate(G, reduce())
354 Вызывает G.unsetSolver()
355 Возвращает S
```

<a id="sym-1920745"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleAddNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 358 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleAddNode(NodeId NId)
```

AST · строки 358–362

```
359 Вызывает assert(G.getNodeCosts(NId).getLength() > 1 && "PBQP Graph should not contain single or zero-option nodes")
361 Вызывает G.getNodeMetadata(NId).setup(G.getNodeCosts(NId))
```

<a id="sym-1920746"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleRemoveNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 363 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleRemoveNode(NodeId NId)
```

AST · строки 363–363

```
363 Пустое тело функции.
```

<a id="sym-1920747"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleSetNodeCosts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 364 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleSetNodeCosts(NodeId NId,const Vector & newCosts)
```

AST · строки 364–364

```
364 Пустое тело функции.
```

<a id="sym-1920748"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleAddEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 366 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleAddEdge(EdgeId EId)
```

AST · строки 366–369

```
367 Вызывает handleReconnectEdge(EId, G.getEdgeNode1Id(EId))
368 Вызывает handleReconnectEdge(EId, G.getEdgeNode2Id(EId))
```

<a id="sym-1920749"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleRemoveEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 371 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleRemoveEdge(EdgeId EId)
```

AST · строки 371–374

```
372 Вызывает handleDisconnectEdge(EId, G.getEdgeNode1Id(EId))
373 Вызывает handleDisconnectEdge(EId, G.getEdgeNode2Id(EId))
```

<a id="sym-1920750"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleDisconnectEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 376 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleDisconnectEdge(EdgeId EId,NodeId NId)
```

AST · строки 376–381

```
377 Объявляет — NodeMetadata& NMd = G.getNodeMetadata(NId);
378 Объявляет — const MatrixMetadata& MMd = G.getEdgeCosts(EId).getMetadata();
379 Вызывает NMd.handleRemoveEdge(MMd, NId == G.getEdgeNode2Id(EId))
380 Вызывает promote(NId, NMd)
```

<a id="sym-1920751"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleReconnectEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 383 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleReconnectEdge(EdgeId EId,NodeId NId)
```

AST · строки 383–387

```
384 Объявляет — NodeMetadata& NMd = G.getNodeMetadata(NId);
385 Объявляет — const MatrixMetadata& MMd = G.getEdgeCosts(EId).getMetadata();
386 Вызывает NMd.handleAddEdge(MMd, NId == G.getEdgeNode2Id(EId))
```

<a id="sym-1920752"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleUpdateCosts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 389 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::handleUpdateCosts(EdgeId EId,const Matrix & NewCosts)
```

AST · строки 389–411

```
390 Объявляет — NodeId N1Id = G.getEdgeNode1Id(EId);
391 Объявляет — NodeId N2Id = G.getEdgeNode2Id(EId);
392 Объявляет — NodeMetadata& N1Md = G.getNodeMetadata(N1Id);
393 Объявляет — NodeMetadata& N2Md = G.getNodeMetadata(N2Id);
394 Объявляет — bool Transpose = N1Id != G.getEdgeNode1Id(EId);
398 Объявляет — const MatrixMetadata& OldMMd = G.getEdgeCosts(EId).getMetadata();
399 Вызывает N1Md.handleRemoveEdge(OldMMd, Transpose)
400 Вызывает N2Md.handleRemoveEdge(OldMMd, !Transpose)
403 Объявляет — const MatrixMetadata& MMd = NewCosts.getMetadata();
404 Вызывает N1Md.handleAddEdge(MMd, Transpose)
405 Вызывает N2Md.handleAddEdge(MMd, !Transpose)
409 Вызывает promote(N1Id, N1Md)
410 Вызывает promote(N2Id, N2Md)
```

<a id="sym-1920753"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::promote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 415 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::promote(NodeId NId,NodeMetadata & NMd)
```

AST · строки 415–425

```
416 Если (G.getNodeDegree(NId) == 3)
418   Вызывает moveToOptimallyReducibleNodes(NId)
419 Иначе
419   Если (NMd.getReductionState() == NodeMetadata::NotProvablyAllocatable && NMd.isConservativelyAllocatable())
423     Вызывает moveToConservativelyAllocatableNodes(NId)
```

<a id="sym-1920754"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::removeFromCurrentSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 427 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::removeFromCurrentSet(NodeId NId)
```

AST · строки 427–449

```
428 Выбор ветви — switch (G.getNodeMetadata(NId).getReductionState())
429   Ветка NodeMetadata::Unprocessed
429     Выходит из ближайшего цикла или switch — break;
430   Ветка NodeMetadata::OptimallyReducible
431     Вызывает assert(OptimallyReducibleNodes.find(NId) != OptimallyReducibleNodes.end() && "Node not in optimally reducible set.")
434     Вызывает OptimallyReducibleNodes.erase(NId)
435     Выходит из ближайшего цикла или switch — break;
436   Ветка NodeMetadata::ConservativelyAllocatable
437     Вызывает assert(ConservativelyAllocatableNodes.find(NId) != ConservativelyAllocatableNodes.end() && "Node not in conservatively allocatable set.")
440     Вызывает ConservativelyAllocatableNodes.erase(NId)
441     Выходит из ближайшего цикла или switch — break;
442   Ветка NodeMetadata::NotProvablyAllocatable
443     Вызывает assert(NotProvablyAllocatableNodes.find(NId) != NotProvablyAllocatableNodes.end() && "Node not in not-provably-allocatable set.")
446     Вызывает NotProvablyAllocatableNodes.erase(NId)
447     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1920755"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::moveToOptimallyReducibleNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 451 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::moveToOptimallyReducibleNodes(NodeId NId)
```

AST · строки 451–456

```
452 Вызывает removeFromCurrentSet(NId)
453 Вызывает OptimallyReducibleNodes.insert(NId)
454 Вызывает G.getNodeMetadata(NId).setReductionState( NodeMetadata::OptimallyReducible)
```

<a id="sym-1920756"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::moveToConservativelyAllocatableNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 458 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::moveToConservativelyAllocatableNodes(NodeId NId)
```

AST · строки 458–463

```
459 Вызывает removeFromCurrentSet(NId)
460 Вызывает ConservativelyAllocatableNodes.insert(NId)
461 Вызывает G.getNodeMetadata(NId).setReductionState( NodeMetadata::ConservativelyAllocatable)
```

<a id="sym-1920757"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::moveToNotProvablyAllocatableNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 465 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::moveToNotProvablyAllocatableNodes(NodeId NId)
```

AST · строки 465–470

```
466 Вызывает removeFromCurrentSet(NId)
467 Вызывает NotProvablyAllocatableNodes.insert(NId)
468 Вызывает G.getNodeMetadata(NId).setReductionState( NodeMetadata::NotProvablyAllocatable)
```

<a id="sym-1920758"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::setup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 472 · function

```
void llvm::PBQP::RegAlloc::RegAllocSolverImpl::setup()
```

AST · строки 472–482

```
474 Перебор — for (auto NId : G.nodeIds())
475   Если (G.getNodeDegree(NId) < 3)
476     Вызывает moveToOptimallyReducibleNodes(NId)
477   Иначе
477     Если (G.getNodeMetadata(NId).isConservativelyAllocatable())
478       Вызывает moveToConservativelyAllocatableNodes(NId)
479     Иначе
480       Вызывает moveToNotProvablyAllocatableNodes(NId)
```

<a id="sym-1920759"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::reduce

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 490 · function

```
std::vector<GraphBase::NodeId> llvm::PBQP::RegAlloc::RegAllocSolverImpl::reduce()
```

AST · строки 490–541

```
491 Вызывает assert(!G.empty() && "Cannot reduce empty graph.")
493 Операция — typedef GraphBase::NodeId NodeId;
494 Объявляет — std::vector<NodeId> NodeStack;
497 Цикл с условием — while (true)
498   Если (!OptimallyReducibleNodes.empty())
499     Объявляет — NodeSet::iterator NItr = OptimallyReducibleNodes.begin();
500     Объявляет — NodeId NId = *NItr;
501     Вызывает OptimallyReducibleNodes.erase(NItr)
502     Вызывает NodeStack.push_back(NId)
503     Выбор ветви — switch (G.getNodeDegree(NId))
504       Ветка 0
505         Выходит из ближайшего цикла или switch — break;
506       Ветка 1
507         Вызывает applyR1(G, NId)
508         Выходит из ближайшего цикла или switch — break;
509       Ветка 2
510         Вызывает applyR2(G, NId)
511         Выходит из ближайшего цикла или switch — break;
512       Ветка default
512         Вызывает llvm_unreachable("Not an optimally reducible node.")
514   Иначе
514     Если (!ConservativelyAllocatableNodes.empty())
521       Объявляет — NodeSet::iterator NItr = ConservativelyAllocatableNodes.begin();
522       Объявляет — NodeId NId = *NItr;
523       Вызывает ConservativelyAllocatableNodes.erase(NItr)
524       Вызывает NodeStack.push_back(NId)
525       Вызывает G.disconnectAllNeighborsFromNode(NId)
527     Иначе
527       Если (!NotProvablyAllocatableNodes.empty())
528         Объявляет — NodeSet::iterator NItr = std::min_element(NotProvablyAllocatableNodes.begin(), NotProvablyAllocatableNodes.end(), SpillCostComparator(G));
532         Объявляет — NodeId NId = *NItr;
533         Вызывает NotProvablyAllocatableNodes.erase(NItr)
534         Вызывает NodeStack.push_back(NId)
535         Вызывает G.disconnectAllNeighborsFromNode(NId)
536       Иначе
537         Выходит из ближайшего цикла или switch — break;
540 Возвращает NodeStack
```

<a id="sym-1920760"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::SpillCostComparator::SpillCostComparator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 545 · function

```
llvm::PBQP::RegAlloc::RegAllocSolverImpl::SpillCostComparator::SpillCostComparator(const Graph & G)
```

AST · строки 545–545

```
545 Инициализирует — : G(G)
545 Пустое тело функции.
```

<a id="sym-1920761"></a>

## llvm::PBQP::RegAlloc::RegAllocSolverImpl::SpillCostComparator::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 546 · function

```
bool llvm::PBQP::RegAlloc::RegAllocSolverImpl::SpillCostComparator::operator ()(NodeId N1Id,NodeId N2Id)
```

AST · строки 546–552

```
547 Объявляет — PBQPNum N1SC = G.getNodeCosts(N1Id)[0];
548 Объявляет — PBQPNum N2SC = G.getNodeCosts(N2Id)[0];
549 Если (N1SC == N2SC)
550   Возвращает G.getNodeDegree(N1Id) < G.getNodeDegree(N2Id)
551 Возвращает N1SC < N2SC
```

<a id="sym-1920762"></a>

## llvm::PBQP::RegAlloc::PBQPRAGraph::PBQPRAGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 568 · function

```
llvm::PBQP::RegAlloc::PBQPRAGraph::PBQPRAGraph(GraphMetadata Metadata)
```

AST · строки 568–568

```
568 Инициализирует — : BaseT(Metadata)
568 Пустое тело функции.
```

<a id="sym-1920763"></a>

## llvm::PBQP::RegAlloc::PBQPRAGraph::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 571 · prototype

```
void llvm::PBQP::RegAlloc::PBQPRAGraph::dump() const
```

Комментарий исходника

```
@brief Dump this graph to dbgs().
```

<a id="sym-1920764"></a>

## llvm::PBQP::RegAlloc::PBQPRAGraph::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 575 · prototype

```
void llvm::PBQP::RegAlloc::PBQPRAGraph::dump(raw_ostream & OS) const
```

Комментарий исходника

```
@brief Dump this graph to an output stream.
@param OS Output stream to print on.
```

<a id="sym-1920765"></a>

## llvm::PBQP::RegAlloc::PBQPRAGraph::printDot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 579 · prototype

```
void llvm::PBQP::RegAlloc::PBQPRAGraph::printDot(raw_ostream & OS) const
```

Комментарий исходника

```
@brief Print a representation of this graph in DOT format.
@param OS Output stream to print on.
```

<a id="sym-1920766"></a>

## llvm::PBQP::RegAlloc::solve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 582 · function

```
Solution llvm::PBQP::RegAlloc::solve(PBQPRAGraph & G)
```

AST · строки 582–587

```
583 Если (G.empty())
584   Возвращает Solution()
585 Объявляет — RegAllocSolverImpl RegAllocSolver(G);
586 Возвращает RegAllocSolver.solve()
```

<a id="sym-1920767"></a>

## llvm::createPBQPRegisterAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocPBQP.h, строка 594 · prototype

```
FunctionPass * llvm::createPBQPRegisterAllocator(char * customPassID=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920768"></a>

## llvm::RegisterRegAlloc::RegisterRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocRegistry.h, строка 36 · function

```
llvm::RegisterRegAlloc::RegisterRegAlloc(const char * N,const char * D,FunctionPassCtor C)
```

AST · строки 36–40

```
37 Инициализирует — : MachinePassRegistryNode(N, D, (MachinePassCtor)C)
39 Вызывает Registry.Add(this)
```

<a id="sym-1920769"></a>

## llvm::RegisterRegAlloc::~RegisterRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocRegistry.h, строка 41 · function

```
llvm::RegisterRegAlloc::~RegisterRegAlloc()
```

Передаёт управление Registry.Remove с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает Registry.Remove(this)
```

<a id="sym-1920770"></a>

## llvm::RegisterRegAlloc::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocRegistry.h, строка 46 · function

```
RegisterRegAlloc * llvm::RegisterRegAlloc::getNext() const
```

AST · строки 46–48

```
47 Возвращает (RegisterRegAlloc *)MachinePassRegistryNode::getNext()
```

<a id="sym-1920771"></a>

## llvm::RegisterRegAlloc::getList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocRegistry.h, строка 49 · function

```
RegisterRegAlloc * llvm::RegisterRegAlloc::getList()
```

AST · строки 49–51

```
50 Возвращает (RegisterRegAlloc *)Registry.getList()
```

<a id="sym-1920772"></a>

## llvm::RegisterRegAlloc::getDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocRegistry.h, строка 52 · function

```
FunctionPassCtor llvm::RegisterRegAlloc::getDefault()
```

AST · строки 52–54

```
53 Возвращает (FunctionPassCtor)Registry.getDefault()
```

<a id="sym-1920773"></a>

## llvm::RegisterRegAlloc::setDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocRegistry.h, строка 55 · function

```
void llvm::RegisterRegAlloc::setDefault(FunctionPassCtor C)
```

AST · строки 55–57

```
56 Вызывает Registry.setDefault((MachinePassCtor)C)
```

<a id="sym-1920774"></a>

## llvm::RegisterRegAlloc::setListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegAllocRegistry.h, строка 58 · function

```
void llvm::RegisterRegAlloc::setListener(MachinePassRegistryListener * L)
```

Передаёт управление Registry.setListener с аргументами L. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает Registry.setListener(L)
```

<a id="sym-1920775"></a>

## llvm::RegisterClassInfo::RCInfo::RCInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 35 · function

```
llvm::RegisterClassInfo::RCInfo::RCInfo()
```

AST · строки 35–37

```
36 Инициализирует — : Tag(0), NumRegs(0), ProperSubClass(false), MinCost(0), LastCostChange(0)
37 Пустое тело функции.
```

<a id="sym-1920776"></a>

## llvm::RegisterClassInfo::RCInfo::operator ArrayRef<MCPhysReg>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 39 · function

```
llvm::RegisterClassInfo::RCInfo::operator ArrayRef<MCPhysReg>() const
```

Границы Ctags · строки 39–41

```
40 Возвращает makeArrayRef(Order.get(), NumRegs)
```

<a id="sym-1920777"></a>

## llvm::RegisterClassInfo::compute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 67 · prototype

```
void llvm::RegisterClassInfo::compute(const TargetRegisterClass * RC) const
```

Комментарий исходника

```
Compute all information about RC.
```

<a id="sym-1920778"></a>

## llvm::RegisterClassInfo::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 70 · function

```
const RCInfo & llvm::RegisterClassInfo::get(const TargetRegisterClass * RC) const
```

Границы Ctags · строки 70–75

```
71 Объявляет — const RCInfo &RCI = RegClass[RC->getID()];
72 Если (Tag != RCI.Tag)
73   Вызывает compute(RC)
74 Возвращает RCI
```

<a id="sym-1920779"></a>

## llvm::RegisterClassInfo::RegisterClassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 78 · prototype

```
llvm::RegisterClassInfo::RegisterClassInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920780"></a>

## llvm::RegisterClassInfo::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 82 · prototype

```
void llvm::RegisterClassInfo::runOnMachineFunction(const MachineFunction & MF)
```

Комментарий исходника

```
runOnFunction - Prepare to answer questions about MF. This must be called
before any other methods are used.
```

<a id="sym-1920781"></a>

## llvm::RegisterClassInfo::getNumAllocatableRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 86 · function

```
unsigned llvm::RegisterClassInfo::getNumAllocatableRegs(const TargetRegisterClass * RC) const
```

AST · строки 86–88

```
87 Возвращает get(RC).NumRegs
```

<a id="sym-1920782"></a>

## llvm::RegisterClassInfo::getOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 93 · function

```
ArrayRef<MCPhysReg> llvm::RegisterClassInfo::getOrder(const TargetRegisterClass * RC) const
```

Возвращает результат get с аргументами RC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает get(RC)
```

<a id="sym-1920783"></a>

## llvm::RegisterClassInfo::isProperSubClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 103 · function

```
bool llvm::RegisterClassInfo::isProperSubClass(const TargetRegisterClass * RC) const
```

AST · строки 103–105

```
104 Возвращает get(RC).ProperSubClass
```

<a id="sym-1920784"></a>

## llvm::RegisterClassInfo::getLastCalleeSavedAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 109 · function

```
unsigned llvm::RegisterClassInfo::getLastCalleeSavedAlias(unsigned PhysReg) const
```

AST · строки 109–114

```
110 Вызывает assert(TargetRegisterInfo::isPhysicalRegister(PhysReg))
111 Если (unsigned N = CSRNum[PhysReg])
112   Возвращает CalleeSaved[N-1]
113 Возвращает 0
```

<a id="sym-1920785"></a>

## llvm::RegisterClassInfo::getMinCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 119 · function

```
unsigned llvm::RegisterClassInfo::getMinCost(const TargetRegisterClass * RC)
```

AST · строки 119–121

```
120 Возвращает get(RC).MinCost
```

<a id="sym-1920786"></a>

## llvm::RegisterClassInfo::getLastCostChange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 127 · function

```
unsigned llvm::RegisterClassInfo::getLastCostChange(const TargetRegisterClass * RC)
```

AST · строки 127–129

```
128 Возвращает get(RC).LastCostChange
```

<a id="sym-1920787"></a>

## llvm::RegisterClassInfo::getRegPressureSetLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 134 · function

```
unsigned llvm::RegisterClassInfo::getRegPressureSetLimit(unsigned Idx) const
```

AST · строки 134–138

```
135 Если (!PSetLimits[Idx])
136   Записывает в PSetLimits[Idx] значение computePSetLimit(Idx)
137 Возвращает PSetLimits[Idx]
```

<a id="sym-1920788"></a>

## llvm::RegisterClassInfo::computePSetLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterClassInfo.h, строка 141 · prototype

```
unsigned llvm::RegisterClassInfo::computePSetLimit(unsigned Idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920789"></a>

## llvm::RegisterPressure::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 38 · prototype

```
void llvm::RegisterPressure::dump(const TargetRegisterInfo * TRI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920790"></a>

## llvm::IntervalPressure::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 55 · prototype

```
void llvm::IntervalPressure::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920791"></a>

## llvm::IntervalPressure::openTop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 57 · prototype

```
void llvm::IntervalPressure::openTop(SlotIndex NextTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920792"></a>

## llvm::IntervalPressure::openBottom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 59 · prototype

```
void llvm::IntervalPressure::openBottom(SlotIndex PrevBottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920793"></a>

## llvm::RegionPressure::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 70 · prototype

```
void llvm::RegionPressure::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920794"></a>

## llvm::RegionPressure::openTop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 72 · prototype

```
void llvm::RegionPressure::openTop(MachineBasicBlock::const_iterator PrevTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920795"></a>

## llvm::RegionPressure::openBottom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 74 · prototype

```
void llvm::RegionPressure::openBottom(MachineBasicBlock::const_iterator PrevBottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920796"></a>

## llvm::PressureChange::PressureChange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 89 · function

```
llvm::PressureChange::PressureChange()
```

AST · строки 89–89

```
89 Инициализирует — : PSetID(0), UnitInc(0)
89 Пустое тело функции.
```

<a id="sym-1920797"></a>

## llvm::PressureChange::PressureChange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 90 · function

```
llvm::PressureChange::PressureChange(unsigned id)
```

AST · строки 90–92

```
90 Инициализирует — : PSetID(id+1), UnitInc(0)
91 Вызывает assert(id < UINT16_MAX && "PSetID overflow.")
```

<a id="sym-1920798"></a>

## llvm::PressureChange::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 94 · function

```
bool llvm::PressureChange::isValid() const
```

Результат определяет оператор > для левого операнда PSetID и правого операнда 0.

AST · строки 94–94

```
94 Возвращает PSetID > 0
```

<a id="sym-1920799"></a>

## llvm::PressureChange::getPSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 96 · function

```
unsigned llvm::PressureChange::getPSet() const
```

AST · строки 96–99

```
97 Вызывает assert(isValid() && "invalid PressureChange")
98 Возвращает PSetID - 1
```

<a id="sym-1920800"></a>

## llvm::PressureChange::getPSetOrMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 101 · function

```
unsigned llvm::PressureChange::getPSetOrMax() const
```

AST · строки 101–101

```
101 Возвращает (PSetID - 1) & UINT16_MAX
```

<a id="sym-1920801"></a>

## llvm::PressureChange::getUnitInc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 103 · function

```
int llvm::PressureChange::getUnitInc() const
```

AST · строки 103–103

```
103 Возвращает UnitInc
```

<a id="sym-1920802"></a>

## llvm::PressureChange::setUnitInc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 105 · function

```
void llvm::PressureChange::setUnitInc(int Inc)
```

Выполняет присваивание UnitInc из Inc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в UnitInc значение Inc
```

<a id="sym-1920803"></a>

## llvm::PressureChange::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 107 · function

```
bool llvm::PressureChange::operator ==(const PressureChange & RHS) const
```

AST · строки 107–109

```
108 Возвращает PSetID == RHS.PSetID && UnitInc == RHS.UnitInc
```

<a id="sym-1920804"></a>

## llvm::PressureDiff::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 131 · function

```
iterator llvm::PressureDiff::begin()
```

AST · строки 131–131

```
131 Возвращает &PressureChanges[0]
```

<a id="sym-1920805"></a>

## llvm::PressureDiff::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 132 · function

```
iterator llvm::PressureDiff::end()
```

AST · строки 132–132

```
132 Возвращает &PressureChanges[MaxPSets]
```

<a id="sym-1920806"></a>

## llvm::PressureDiff::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 133 · function

```
const_iterator llvm::PressureDiff::begin() const
```

AST · строки 133–133

```
133 Возвращает &PressureChanges[0]
```

<a id="sym-1920807"></a>

## llvm::PressureDiff::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 134 · function

```
const_iterator llvm::PressureDiff::end() const
```

AST · строки 134–134

```
134 Возвращает &PressureChanges[MaxPSets]
```

<a id="sym-1920808"></a>

## llvm::PressureDiff::addPressureChange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 136 · prototype

```
void llvm::PressureDiff::addPressureChange(unsigned RegUnit,bool IsDec,const MachineRegisterInfo * MRI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920809"></a>

## llvm::PressureDiff::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 139 · prototype

```
LLVM_DUMP_METHOD void llvm::PressureDiff::dump(const TargetRegisterInfo & TRI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920810"></a>

## llvm::PressureDiffs::PressureDiffs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 148 · function

```
llvm::PressureDiffs::PressureDiffs()
```

AST · строки 148–148

```
148 Инициализирует — : PDiffArray(nullptr), Size(0), Max(0)
148 Пустое тело функции.
```

<a id="sym-1920811"></a>

## llvm::PressureDiffs::~PressureDiffs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 149 · function

```
llvm::PressureDiffs::~PressureDiffs()
```

AST · строки 149–149

```
149 Операция — delete[] PDiffArray
```

<a id="sym-1920812"></a>

## llvm::PressureDiffs::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 151 · function

```
void llvm::PressureDiffs::clear()
```

Выполняет присваивание Size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в Size значение 0
```

<a id="sym-1920813"></a>

## llvm::PressureDiffs::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 153 · prototype

```
void llvm::PressureDiffs::init(unsigned N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920814"></a>

## llvm::PressureDiffs::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 155 · function

```
PressureDiff & llvm::PressureDiffs::operator [](unsigned Idx)
```

Границы Ctags · строки 155–158

```
156 Вызывает assert(Idx < Size && "PressureDiff index out of bounds")
157 Возвращает PDiffArray[Idx]
```

<a id="sym-1920815"></a>

## llvm::PressureDiffs::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 159 · function

```
const PressureDiff & llvm::PressureDiffs::operator [](unsigned Idx) const
```

Границы Ctags с фрагментами · строки 159–161

```
160 Возвращает const_cast<PressureDiffs*>(this)->operator[](Idx)
```

<a id="sym-1920816"></a>

## llvm::RegPressureDelta::RegPressureDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 183 · function

```
llvm::RegPressureDelta::RegPressureDelta()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1920817"></a>

## llvm::RegPressureDelta::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 185 · function

```
bool llvm::RegPressureDelta::operator ==(const RegPressureDelta & RHS) const
```

AST · строки 185–188

```
186 Возвращает Excess == RHS.Excess && CriticalMax == RHS.CriticalMax && CurrentMax == RHS.CurrentMax
```

<a id="sym-1920818"></a>

## llvm::RegPressureDelta::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 189 · function

```
bool llvm::RegPressureDelta::operator !=(const RegPressureDelta & RHS) const
```

AST · строки 189–191

```
190 Возвращает !operator==(RHS)
```

<a id="sym-1920819"></a>

## llvm::LiveRegSet::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 202 · function

```
bool llvm::LiveRegSet::contains(unsigned Reg) const
```

AST · строки 202–206

```
203 Если (TargetRegisterInfo::isVirtualRegister(Reg))
204   Возвращает VirtRegs.count(Reg)
205 Возвращает PhysRegs.count(Reg)
```

<a id="sym-1920820"></a>

## llvm::LiveRegSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 208 · function

```
bool llvm::LiveRegSet::insert(unsigned Reg)
```

AST · строки 208–212

```
209 Если (TargetRegisterInfo::isVirtualRegister(Reg))
210   Возвращает VirtRegs.insert(Reg).second
211 Возвращает PhysRegs.insert(Reg).second
```

<a id="sym-1920821"></a>

## llvm::LiveRegSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 214 · function

```
bool llvm::LiveRegSet::erase(unsigned Reg)
```

AST · строки 214–218

```
215 Если (TargetRegisterInfo::isVirtualRegister(Reg))
216   Возвращает VirtRegs.erase(Reg)
217 Возвращает PhysRegs.erase(Reg)
```

<a id="sym-1920822"></a>

## llvm::RegPressureTracker::RegPressureTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 274 · function

```
llvm::RegPressureTracker::RegPressureTracker(IntervalPressure & rp)
```

AST · строки 274–276

```
274 Инициализирует — : MF(nullptr), TRI(nullptr), RCI(nullptr), LIS(nullptr), MBB(nullptr), P(rp), RequireIntervals(true), TrackUntiedDefs(false)
276 Пустое тело функции.
```

<a id="sym-1920823"></a>

## llvm::RegPressureTracker::RegPressureTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 278 · function

```
llvm::RegPressureTracker::RegPressureTracker(RegionPressure & rp)
```

AST · строки 278–280

```
278 Инициализирует — : MF(nullptr), TRI(nullptr), RCI(nullptr), LIS(nullptr), MBB(nullptr), P(rp), RequireIntervals(false), TrackUntiedDefs(false)
280 Пустое тело функции.
```

<a id="sym-1920824"></a>

## llvm::RegPressureTracker::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 282 · prototype

```
void llvm::RegPressureTracker::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920825"></a>

## llvm::RegPressureTracker::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 284 · prototype

```
void llvm::RegPressureTracker::init(const MachineFunction * mf,const RegisterClassInfo * rci,const LiveIntervals * lis,const MachineBasicBlock * mbb,MachineBasicBlock::const_iterator pos,bool ShouldTrackUntiedDefs=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920826"></a>

## llvm::RegPressureTracker::addLiveRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 292 · prototype

```
void llvm::RegPressureTracker::addLiveRegs(ArrayRef<unsigned> Regs)
```

Комментарий исходника

```
Force liveness of virtual registers or physical register
units. Particularly useful to initialize the livein/out state of the
tracker before the first call to advance/recede.
```

<a id="sym-1920827"></a>

## llvm::RegPressureTracker::getPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 295 · function

```
MachineBasicBlock::const_iterator llvm::RegPressureTracker::getPos() const
```

AST · строки 295–295

```
295 Возвращает CurrPos
```

<a id="sym-1920828"></a>

## llvm::RegPressureTracker::setPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 301 · function

```
void llvm::RegPressureTracker::setPos(MachineBasicBlock::const_iterator Pos)
```

Выполняет присваивание CurrPos из Pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в CurrPos значение Pos
```

<a id="sym-1920829"></a>

## llvm::RegPressureTracker::getCurrSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 305 · prototype

```
SlotIndex llvm::RegPressureTracker::getCurrSlot() const
```

Комментарий исходника

```
\brief Get the SlotIndex for the first nondebug instruction including or
after the current position.
```

<a id="sym-1920830"></a>

## llvm::RegPressureTracker::recede

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 308 · prototype

```
bool llvm::RegPressureTracker::recede(SmallVectorImpl<unsigned> * LiveUses=nullptr,PressureDiff * PDiff=nullptr)
```

Комментарий исходника

```
Recede across the previous instruction.
```

<a id="sym-1920831"></a>

## llvm::RegPressureTracker::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 312 · prototype

```
bool llvm::RegPressureTracker::advance()
```

Комментарий исходника

```
Advance across the current instruction.
```

<a id="sym-1920832"></a>

## llvm::RegPressureTracker::closeRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 315 · prototype

```
void llvm::RegPressureTracker::closeRegion()
```

Комментарий исходника

```
Finalize the region boundaries and recored live ins and live outs.
```

<a id="sym-1920833"></a>

## llvm::RegPressureTracker::initLiveThru

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 319 · prototype

```
void llvm::RegPressureTracker::initLiveThru(const RegPressureTracker & RPTracker)
```

Комментарий исходника

```
Initialize the LiveThru pressure set based on the untied defs found in
RPTracker.
```

<a id="sym-1920834"></a>

## llvm::RegPressureTracker::initLiveThru

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 322 · function

```
void llvm::RegPressureTracker::initLiveThru(ArrayRef<unsigned> PressureSet)
```

AST · строки 322–324

```
323 Вызывает LiveThruPressure.assign(PressureSet.begin(), PressureSet.end())
```

<a id="sym-1920835"></a>

## llvm::RegPressureTracker::getLiveThru

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 326 · function

```
ArrayRef<unsigned> llvm::RegPressureTracker::getLiveThru() const
```

AST · строки 326–326

```
326 Возвращает LiveThruPressure
```

<a id="sym-1920836"></a>

## llvm::RegPressureTracker::getPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 331 · function

```
RegisterPressure & llvm::RegPressureTracker::getPressure()
```

Границы Ctags · строки 331–331

```
331 Возвращает P
```

<a id="sym-1920837"></a>

## llvm::RegPressureTracker::getPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 332 · function

```
const RegisterPressure & llvm::RegPressureTracker::getPressure() const
```

Границы Ctags · строки 332–332

```
332 Возвращает P
```

<a id="sym-1920838"></a>

## llvm::RegPressureTracker::getRegSetPressureAtPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 336 · function

```
std::vector<unsigned> & llvm::RegPressureTracker::getRegSetPressureAtPos()
```

Границы Ctags · строки 336–336

```
336 Возвращает CurrSetPressure
```

<a id="sym-1920839"></a>

## llvm::RegPressureTracker::discoverLiveOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 338 · prototype

```
void llvm::RegPressureTracker::discoverLiveOut(unsigned Reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920840"></a>

## llvm::RegPressureTracker::discoverLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 339 · prototype

```
void llvm::RegPressureTracker::discoverLiveIn(unsigned Reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920841"></a>

## llvm::RegPressureTracker::isTopClosed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 341 · prototype

```
bool llvm::RegPressureTracker::isTopClosed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920842"></a>

## llvm::RegPressureTracker::isBottomClosed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 342 · prototype

```
bool llvm::RegPressureTracker::isBottomClosed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920843"></a>

## llvm::RegPressureTracker::closeTop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 344 · prototype

```
void llvm::RegPressureTracker::closeTop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920844"></a>

## llvm::RegPressureTracker::closeBottom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 345 · prototype

```
void llvm::RegPressureTracker::closeBottom()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920845"></a>

## llvm::RegPressureTracker::getMaxUpwardPressureDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 351 · prototype

```
void llvm::RegPressureTracker::getMaxUpwardPressureDelta(const MachineInstr * MI,PressureDiff * PDiff,RegPressureDelta & Delta,ArrayRef<PressureChange> CriticalPSets,ArrayRef<unsigned> MaxPressureLimit)
```

Комментарий исходника

```
Consider the pressure increase caused by traversing this instruction
bottom-up. Find the pressure set with the most change beyond its pressure
limit based on the tracker's current pressure, and record the number of
excess register units of that pressure set introduced by this instruction.
```

<a id="sym-1920846"></a>

## llvm::RegPressureTracker::getUpwardPressureDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 357 · prototype

```
void llvm::RegPressureTracker::getUpwardPressureDelta(const MachineInstr * MI,PressureDiff & PDiff,RegPressureDelta & Delta,ArrayRef<PressureChange> CriticalPSets,ArrayRef<unsigned> MaxPressureLimit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920847"></a>

## llvm::RegPressureTracker::getMaxDownwardPressureDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 367 · prototype

```
void llvm::RegPressureTracker::getMaxDownwardPressureDelta(const MachineInstr * MI,RegPressureDelta & Delta,ArrayRef<PressureChange> CriticalPSets,ArrayRef<unsigned> MaxPressureLimit)
```

Комментарий исходника

```
Consider the pressure increase caused by traversing this instruction
top-down. Find the pressure set with the most change beyond its pressure
limit based on the tracker's current pressure, and record the number of
excess register units of that pressure set introduced by this instruction.
```

<a id="sym-1920848"></a>

## llvm::RegPressureTracker::getMaxPressureDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 375 · function

```
void llvm::RegPressureTracker::getMaxPressureDelta(const MachineInstr * MI,RegPressureDelta & Delta,ArrayRef<PressureChange> CriticalPSets,ArrayRef<unsigned> MaxPressureLimit)
```

AST · строки 375–386

```
379 Если (isTopClosed())
380   Возвращает getMaxDownwardPressureDelta(MI, Delta, CriticalPSets, MaxPressureLimit)
383 Вызывает assert(isBottomClosed() && "Uninitialized pressure tracker")
384 Возвращает getMaxUpwardPressureDelta(MI, nullptr, Delta, CriticalPSets, MaxPressureLimit)
```

<a id="sym-1920849"></a>

## llvm::RegPressureTracker::getUpwardPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 389 · prototype

```
void llvm::RegPressureTracker::getUpwardPressure(const MachineInstr * MI,std::vector<unsigned> & PressureResult,std::vector<unsigned> & MaxPressureResult)
```

Комментарий исходника

```
Get the pressure of each PSet after traversing this instruction bottom-up.
```

<a id="sym-1920850"></a>

## llvm::RegPressureTracker::getDownwardPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 394 · prototype

```
void llvm::RegPressureTracker::getDownwardPressure(const MachineInstr * MI,std::vector<unsigned> & PressureResult,std::vector<unsigned> & MaxPressureResult)
```

Комментарий исходника

```
Get the pressure of each PSet after traversing this instruction top-down.
```

<a id="sym-1920851"></a>

## llvm::RegPressureTracker::getPressureAfterInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 398 · function

```
void llvm::RegPressureTracker::getPressureAfterInst(const MachineInstr * MI,std::vector<unsigned> & PressureResult,std::vector<unsigned> & MaxPressureResult)
```

AST · строки 398–406

```
401 Если (isTopClosed())
402   Возвращает getUpwardPressure(MI, PressureResult, MaxPressureResult)
404 Вызывает assert(isBottomClosed() && "Uninitialized pressure tracker")
405 Возвращает getDownwardPressure(MI, PressureResult, MaxPressureResult)
```

<a id="sym-1920852"></a>

## llvm::RegPressureTracker::hasUntiedDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 408 · function

```
bool llvm::RegPressureTracker::hasUntiedDef(unsigned VirtReg) const
```

Возвращает результат UntiedDefs.count с аргументами VirtReg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–410

```
409 Возвращает UntiedDefs.count(VirtReg)
```

<a id="sym-1920853"></a>

## llvm::RegPressureTracker::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 412 · prototype

```
void llvm::RegPressureTracker::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920854"></a>

## llvm::RegPressureTracker::getLiveRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 415 · prototype

```
const LiveRange * llvm::RegPressureTracker::getLiveRange(unsigned Reg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920855"></a>

## llvm::RegPressureTracker::increaseRegPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 417 · prototype

```
void llvm::RegPressureTracker::increaseRegPressure(ArrayRef<unsigned> Regs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920856"></a>

## llvm::RegPressureTracker::decreaseRegPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 418 · prototype

```
void llvm::RegPressureTracker::decreaseRegPressure(ArrayRef<unsigned> Regs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920857"></a>

## llvm::RegPressureTracker::bumpUpwardPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 420 · prototype

```
void llvm::RegPressureTracker::bumpUpwardPressure(const MachineInstr * MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920858"></a>

## llvm::RegPressureTracker::bumpDownwardPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 421 · prototype

```
void llvm::RegPressureTracker::bumpDownwardPressure(const MachineInstr * MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920859"></a>

## llvm::dumpRegSetPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterPressure.h, строка 424 · prototype

```
void llvm::dumpRegSetPressure(ArrayRef<unsigned> SetPressure,const TargetRegisterInfo * TRI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920860"></a>

## llvm::RegScavenger::ScavengedInfo::ScavengedInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 44 · function

```
llvm::RegScavenger::ScavengedInfo::ScavengedInfo(int FI=-1)
```

AST · строки 44–44

```
44 Инициализирует — : FrameIndex(FI), Reg(0), Restore(nullptr)
44 Пустое тело функции.
```

<a id="sym-1920861"></a>

## llvm::RegScavenger::RegScavenger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 71 · function

```
llvm::RegScavenger::RegScavenger()
```

AST · строки 71–72

```
72 Инициализирует — : MBB(nullptr), NumRegUnits(0), Tracking(false)
72 Пустое тело функции.
```

<a id="sym-1920862"></a>

## llvm::RegScavenger::enterBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 75 · prototype

```
void llvm::RegScavenger::enterBasicBlock(MachineBasicBlock * mbb)
```

Комментарий исходника

```
Start tracking liveness from the begin of the specific basic block.
```

<a id="sym-1920863"></a>

## llvm::RegScavenger::initRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 79 · prototype

```
void llvm::RegScavenger::initRegState()
```

Комментарий исходника

```
Allow resetting register state info for multiple
passes over/within the same function.
```

<a id="sym-1920864"></a>

## llvm::RegScavenger::forward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 82 · prototype

```
void llvm::RegScavenger::forward()
```

Комментарий исходника

```
Move the internal MBB iterator and update register states.
```

<a id="sym-1920865"></a>

## llvm::RegScavenger::forward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 86 · function

```
void llvm::RegScavenger::forward(MachineBasicBlock::iterator I)
```

AST · строки 86–89

```
87 Если (!Tracking && MBB->begin() != I)
87   Вызывает forward()
88 Цикл с условием — while (MBBI != I)
88   Вызывает forward()
```

<a id="sym-1920866"></a>

## llvm::RegScavenger::unprocess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 93 · prototype

```
void llvm::RegScavenger::unprocess()
```

Комментарий исходника

```
Invert the behavior of forward() on the current instruction (undo the
changes to the available registers made by forward()).
```

<a id="sym-1920867"></a>

## llvm::RegScavenger::unprocess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 96 · function

```
void llvm::RegScavenger::unprocess(MachineBasicBlock::iterator I)
```

AST · строки 96–98

```
97 Цикл с условием — while (MBBI != I)
97   Вызывает unprocess()
```

<a id="sym-1920868"></a>

## llvm::RegScavenger::skipTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 101 · function

```
void llvm::RegScavenger::skipTo(MachineBasicBlock::iterator I)
```

AST · строки 101–105

```
102 Если (I == MachineBasicBlock::iterator(nullptr))
103   Записывает в Tracking значение false
104 Записывает в MBBI значение I
```

<a id="sym-1920869"></a>

## llvm::RegScavenger::getCurrentPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 107 · function

```
MachineBasicBlock::iterator llvm::RegScavenger::getCurrentPosition() const
```

AST · строки 107–109

```
108 Возвращает MBBI
```

<a id="sym-1920870"></a>

## llvm::RegScavenger::isRegUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 112 · prototype

```
bool llvm::RegScavenger::isRegUsed(unsigned Reg,bool includeReserved=true) const
```

Комментарий исходника

```
Return if a specific register is currently used.
```

<a id="sym-1920871"></a>

## llvm::RegScavenger::getRegsAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 115 · prototype

```
BitVector llvm::RegScavenger::getRegsAvailable(const TargetRegisterClass * RC)
```

Комментарий исходника

```
Return all available registers in the register class in Mask.
```

<a id="sym-1920872"></a>

## llvm::RegScavenger::FindUnusedReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 119 · prototype

```
unsigned llvm::RegScavenger::FindUnusedReg(const TargetRegisterClass * RegClass) const
```

Комментарий исходника

```
Find an unused register of the specified register class.
Return 0 if none is found.
```

<a id="sym-1920873"></a>

## llvm::RegScavenger::addScavengingFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 122 · function

```
void llvm::RegScavenger::addScavengingFrameIndex(int FI)
```

AST · строки 122–124

```
123 Вызывает Scavenged.push_back(ScavengedInfo(FI))
```

<a id="sym-1920874"></a>

## llvm::RegScavenger::isScavengingFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 127 · function

```
bool llvm::RegScavenger::isScavengingFrameIndex(int FI) const
```

AST · строки 127–134

```
128 Цикл — for (SmallVectorImpl<ScavengedInfo>::const_iterator I = Scavenged.begin(), IE = Scavenged.end(); I != IE; ++I)
130   Если (I->FrameIndex == FI)
131     Возвращает true
133 Возвращает false
```

<a id="sym-1920875"></a>

## llvm::RegScavenger::getScavengingFrameIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 137 · function

```
void llvm::RegScavenger::getScavengingFrameIndices(SmallVectorImpl<int> & A) const
```

AST · строки 137–142

```
138 Цикл — for (SmallVectorImpl<ScavengedInfo>::const_iterator I = Scavenged.begin(), IE = Scavenged.end(); I != IE; ++I)
140   Если (I->FrameIndex >= 0)
141     Вызывает A.push_back(I->FrameIndex)
```

<a id="sym-1920876"></a>

## llvm::RegScavenger::scavengeRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 148 · prototype

```
unsigned llvm::RegScavenger::scavengeRegister(const TargetRegisterClass * RegClass,MachineBasicBlock::iterator I,int SPAdj)
```

Комментарий исходника

```
Make a register of the specific register class
available and do the appropriate bookkeeping. SPAdj is the stack
adjustment due to call frame, it's passed along to eliminateFrameIndex().
Returns the scavenged register.
```

<a id="sym-1920877"></a>

## llvm::RegScavenger::scavengeRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 150 · function

```
unsigned llvm::RegScavenger::scavengeRegister(const TargetRegisterClass * RegClass,int SPAdj)
```

Возвращает результат scavengeRegister с аргументами RegClass, MBBI, SPAdj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–152

```
151 Возвращает scavengeRegister(RegClass, MBBI, SPAdj)
```

<a id="sym-1920878"></a>

## llvm::RegScavenger::setRegUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 155 · prototype

```
void llvm::RegScavenger::setRegUsed(unsigned Reg)
```

Комментарий исходника

```
Tell the scavenger a register is used.
```

<a id="sym-1920879"></a>

## llvm::RegScavenger::isReserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 158 · function

```
bool llvm::RegScavenger::isReserved(unsigned Reg) const
```

Возвращает результат MRI->isReserved с аргументами Reg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает MRI->isReserved(Reg)
```

<a id="sym-1920880"></a>

## llvm::RegScavenger::setUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 162 · function

```
void llvm::RegScavenger::setUsed(BitVector & RegUnits)
```

Передаёт управление RegUnitsAvailable.reset с аргументами RegUnits. Сам вызов записан как отдельная инструкция.

AST · строки 162–164

```
163 Вызывает RegUnitsAvailable.reset(RegUnits)
```

<a id="sym-1920881"></a>

## llvm::RegScavenger::setUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 165 · function

```
void llvm::RegScavenger::setUnused(BitVector & RegUnits)
```

AST · строки 165–167

```
166 Обновляет RegUnitsAvailable операцией |= с RegUnits
```

<a id="sym-1920882"></a>

## llvm::RegScavenger::determineKillsAndDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 171 · prototype

```
void llvm::RegScavenger::determineKillsAndDefs()
```

Комментарий исходника

```
Processes the current instruction and fill the KillRegUnits and
DefRegUnits bit vectors.
```

<a id="sym-1920883"></a>

## llvm::RegScavenger::addRegUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 174 · prototype

```
void llvm::RegScavenger::addRegUnits(BitVector & BV,unsigned Reg)
```

Комментарий исходника

```
Add all Reg Units that Reg contains to BV.
```

<a id="sym-1920884"></a>

## llvm::RegScavenger::findSurvivorReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RegisterScavenging.h, строка 180 · prototype

```
unsigned llvm::RegScavenger::findSurvivorReg(MachineBasicBlock::iterator StartMI,BitVector & Candidates,unsigned InstrLimit,MachineBasicBlock::iterator & UseMI)
```

Комментарий исходника

```
Return the candidate register that is unused for the longest after
StartMI. UseMI is set to the instruction where the search stopped.

No more than InstrLimit instructions are inspected.
```

<a id="sym-1920885"></a>

## llvm::resource_sort::resource_sort

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 33 · function

```
llvm::resource_sort::resource_sort(ResourcePriorityQueue * pq)
```

AST · строки 33–33

```
33 Инициализирует — : PQ(pq)
33 Пустое тело функции.
```

<a id="sym-1920886"></a>

## llvm::resource_sort::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 35 · prototype

```
bool llvm::resource_sort::operator ()(const SUnit * left,const SUnit * right) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920887"></a>

## llvm::ResourcePriorityQueue::ResourcePriorityQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 78 · prototype

```
llvm::ResourcePriorityQueue::ResourcePriorityQueue(SelectionDAGISel * IS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920888"></a>

## llvm::ResourcePriorityQueue::isBottomUp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 80 · function

```
bool llvm::ResourcePriorityQueue::isBottomUp() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1920889"></a>

## llvm::ResourcePriorityQueue::initNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 82 · prototype

```
void llvm::ResourcePriorityQueue::initNodes(std::vector<SUnit> & sunits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920890"></a>

## llvm::ResourcePriorityQueue::addNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 84 · function

```
void llvm::ResourcePriorityQueue::addNode(const SUnit * SU)
```

AST · строки 84–86

```
85 Вызывает NumNodesSolelyBlocking.resize(SUnits->size(), 0)
```

<a id="sym-1920891"></a>

## llvm::ResourcePriorityQueue::updateNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 88 · function

```
void llvm::ResourcePriorityQueue::updateNode(const SUnit * SU)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1920892"></a>

## llvm::ResourcePriorityQueue::releaseState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 90 · function

```
void llvm::ResourcePriorityQueue::releaseState()
```

Выполняет присваивание SUnits из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–92

```
91 Записывает в SUnits значение nullptr
```

<a id="sym-1920893"></a>

## llvm::ResourcePriorityQueue::getLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 94 · function

```
unsigned llvm::ResourcePriorityQueue::getLatency(unsigned NodeNum) const
```

AST · строки 94–97

```
95 Вызывает assert(NodeNum < (*SUnits).size())
96 Возвращает (*SUnits)[NodeNum].getHeight()
```

<a id="sym-1920894"></a>

## llvm::ResourcePriorityQueue::getNumSolelyBlockNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 99 · function

```
unsigned llvm::ResourcePriorityQueue::getNumSolelyBlockNodes(unsigned NodeNum) const
```

AST · строки 99–102

```
100 Вызывает assert(NodeNum < NumNodesSolelyBlocking.size())
101 Возвращает NumNodesSolelyBlocking[NodeNum]
```

<a id="sym-1920895"></a>

## llvm::ResourcePriorityQueue::SUSchedulingCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 106 · prototype

```
signed llvm::ResourcePriorityQueue::SUSchedulingCost(SUnit * SU)
```

Комментарий исходника

```
Single cost function reflecting benefit of scheduling SU
in the current cycle.
```

<a id="sym-1920896"></a>

## llvm::ResourcePriorityQueue::initNumRegDefsLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 110 · prototype

```
void llvm::ResourcePriorityQueue::initNumRegDefsLeft(SUnit * SU)
```

Комментарий исходника

```
InitNumRegDefsLeft - Determine the # of regs defined by this node.
```

<a id="sym-1920897"></a>

## llvm::ResourcePriorityQueue::updateNumRegDefsLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 111 · prototype

```
void llvm::ResourcePriorityQueue::updateNumRegDefsLeft(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920898"></a>

## llvm::ResourcePriorityQueue::regPressureDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 112 · prototype

```
signed llvm::ResourcePriorityQueue::regPressureDelta(SUnit * SU,bool RawPressure=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920899"></a>

## llvm::ResourcePriorityQueue::rawRegPressureDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 113 · prototype

```
signed llvm::ResourcePriorityQueue::rawRegPressureDelta(SUnit * SU,unsigned RCId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920900"></a>

## llvm::ResourcePriorityQueue::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 115 · function

```
bool llvm::ResourcePriorityQueue::empty() const
```

Возвращает результат Queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Queue.empty()
```

<a id="sym-1920901"></a>

## llvm::ResourcePriorityQueue::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 117 · prototype

```
void llvm::ResourcePriorityQueue::push(SUnit * U)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1920902"></a>

## llvm::ResourcePriorityQueue::pop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 119 · prototype

```
SUnit * llvm::ResourcePriorityQueue::pop()
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-1920903"></a>

## llvm::ResourcePriorityQueue::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 121 · prototype

```
void llvm::ResourcePriorityQueue::remove(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920904"></a>

## llvm::ResourcePriorityQueue::scheduledNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 124 · prototype

```
void llvm::ResourcePriorityQueue::scheduledNode(SUnit * Node)
```

Комментарий исходника

```
scheduledNode - Main resource tracking point.
```

<a id="sym-1920905"></a>

## llvm::ResourcePriorityQueue::isResourceAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 125 · prototype

```
bool llvm::ResourcePriorityQueue::isResourceAvailable(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920906"></a>

## llvm::ResourcePriorityQueue::reserveResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 126 · prototype

```
void llvm::ResourcePriorityQueue::reserveResources(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920907"></a>

## llvm::ResourcePriorityQueue::adjustPriorityOfUnscheduledPreds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 129 · prototype

```
void llvm::ResourcePriorityQueue::adjustPriorityOfUnscheduledPreds(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920908"></a>

## llvm::ResourcePriorityQueue::getSingleUnscheduledPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 130 · prototype

```
SUnit * llvm::ResourcePriorityQueue::getSingleUnscheduledPred(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920909"></a>

## llvm::ResourcePriorityQueue::numberRCValPredInSU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 131 · prototype

```
unsigned llvm::ResourcePriorityQueue::numberRCValPredInSU(SUnit * SU,unsigned RCId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920910"></a>

## llvm::ResourcePriorityQueue::numberRCValSuccInSU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ResourcePriorityQueue.h, строка 132 · prototype

```
unsigned llvm::ResourcePriorityQueue::numberRCValSuccInSU(SUnit * SU,unsigned RCId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920911"></a>

## llvm::RTLIB::getFPEXT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RuntimeLibcalls.h, строка 407 · prototype

```
Libcall llvm::RTLIB::getFPEXT(EVT OpVT,EVT RetVT)
```

Комментарий исходника

```
getFPEXT - Return the FPEXT_*_* value for the given types, or
UNKNOWN_LIBCALL if there is none.
```

<a id="sym-1920912"></a>

## llvm::RTLIB::getFPROUND

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RuntimeLibcalls.h, строка 411 · prototype

```
Libcall llvm::RTLIB::getFPROUND(EVT OpVT,EVT RetVT)
```

Комментарий исходника

```
getFPROUND - Return the FPROUND_*_* value for the given types, or
UNKNOWN_LIBCALL if there is none.
```

<a id="sym-1920913"></a>

## llvm::RTLIB::getFPTOSINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RuntimeLibcalls.h, строка 415 · prototype

```
Libcall llvm::RTLIB::getFPTOSINT(EVT OpVT,EVT RetVT)
```

Комментарий исходника

```
getFPTOSINT - Return the FPTOSINT_*_* value for the given types, or
UNKNOWN_LIBCALL if there is none.
```

<a id="sym-1920914"></a>

## llvm::RTLIB::getFPTOUINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RuntimeLibcalls.h, строка 419 · prototype

```
Libcall llvm::RTLIB::getFPTOUINT(EVT OpVT,EVT RetVT)
```

Комментарий исходника

```
getFPTOUINT - Return the FPTOUINT_*_* value for the given types, or
UNKNOWN_LIBCALL if there is none.
```

<a id="sym-1920915"></a>

## llvm::RTLIB::getSINTTOFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RuntimeLibcalls.h, строка 423 · prototype

```
Libcall llvm::RTLIB::getSINTTOFP(EVT OpVT,EVT RetVT)
```

Комментарий исходника

```
getSINTTOFP - Return the SINTTOFP_*_* value for the given types, or
UNKNOWN_LIBCALL if there is none.
```

<a id="sym-1920916"></a>

## llvm::RTLIB::getUINTTOFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RuntimeLibcalls.h, строка 427 · prototype

```
Libcall llvm::RTLIB::getUINTTOFP(EVT OpVT,EVT RetVT)
```

Комментарий исходника

```
getUINTTOFP - Return the UINTTOFP_*_* value for the given types, or
UNKNOWN_LIBCALL if there is none.
```

<a id="sym-1920917"></a>

## llvm::RTLIB::getATOMIC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/RuntimeLibcalls.h, строка 431 · prototype

```
Libcall llvm::RTLIB::getATOMIC(unsigned Opc,MVT VT)
```

Комментарий исходника

```
Return the SYNC_FETCH_AND_* value for the given opcode and type, or
UNKNOWN_LIBCALL if there is none.
```

<a id="sym-1920918"></a>

## llvm::SDep::SDep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 98 · function

```
llvm::SDep::SDep()
```

AST · строки 98–98

```
98 Инициализирует — : Dep(nullptr, Data)
98 Пустое тело функции.
```

<a id="sym-1920919"></a>

## llvm::SDep::SDep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 101 · function

```
llvm::SDep::SDep(SUnit * S,Kind kind,unsigned Reg)
```

AST · строки 101–118

```
102 Инициализирует — : Dep(S, kind), Contents()
103 Выбор ветви — switch (kind)
104   Ветка default
105     Вызывает llvm_unreachable("Reg given for non-register dependence!")
106   Ветка Anti
107   Ветка Output
108     Вызывает assert(Reg != 0 && "SDep::Anti and SDep::Output must use a non-zero Reg!")
110     Записывает в Contents.Reg значение Reg
111     Записывает в Latency значение 0
112     Выходит из ближайшего цикла или switch — break;
113   Ветка Data
114     Записывает в Contents.Reg значение Reg
115     Записывает в Latency значение 1
116     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1920920"></a>

## llvm::SDep::SDep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 119 · function

```
llvm::SDep::SDep(SUnit * S,OrderKind kind)
```

AST · строки 119–122

```
120 Инициализирует — : Dep(S, Order), Contents(), Latency(0)
121 Записывает в Contents.OrdKind значение kind
```

<a id="sym-1920921"></a>

## llvm::SDep::overlaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 125 · function

```
bool llvm::SDep::overlaps(const SDep & Other) const
```

AST · строки 125–136

```
126 Если (Dep != Other.Dep)
126   Возвращает false
127 Выбор ветви — switch (Dep.getInt())
128   Ветка Data
129   Ветка Anti
130   Ветка Output
131     Возвращает Contents.Reg == Other.Contents.Reg
132   Ветка Order
133     Возвращает Contents.OrdKind == Other.Contents.OrdKind
135 Вызывает llvm_unreachable("Invalid dependency kind!")
```

<a id="sym-1920922"></a>

## llvm::SDep::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 138 · function

```
bool llvm::SDep::operator ==(const SDep & Other) const
```

AST · строки 138–140

```
139 Возвращает overlaps(Other) && Latency == Other.Latency
```

<a id="sym-1920923"></a>

## llvm::SDep::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 142 · function

```
bool llvm::SDep::operator !=(const SDep & Other) const
```

AST · строки 142–144

```
143 Возвращает !operator==(Other)
```

<a id="sym-1920924"></a>

## llvm::SDep::getLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 150 · function

```
unsigned llvm::SDep::getLatency() const
```

AST · строки 150–152

```
151 Возвращает Latency
```

<a id="sym-1920925"></a>

## llvm::SDep::setLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 155 · function

```
void llvm::SDep::setLatency(unsigned Lat)
```

Выполняет присваивание Latency из Lat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–157

```
156 Записывает в Latency значение Lat
```

<a id="sym-1920926"></a>

## llvm::SDep::getSUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 160 · function

```
SUnit * llvm::SDep::getSUnit() const
```

Возвращает результат Dep.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает Dep.getPointer()
```

<a id="sym-1920927"></a>

## llvm::SDep::setSUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 165 · function

```
void llvm::SDep::setSUnit(SUnit * SU)
```

Передаёт управление Dep.setPointer с аргументами SU. Сам вызов записан как отдельная инструкция.

AST · строки 165–167

```
166 Вызывает Dep.setPointer(SU)
```

<a id="sym-1920928"></a>

## llvm::SDep::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 170 · function

```
Kind llvm::SDep::getKind() const
```

Возвращает результат Dep.getInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает Dep.getInt()
```

<a id="sym-1920929"></a>

## llvm::SDep::isCtrl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 175 · function

```
bool llvm::SDep::isCtrl() const
```

AST · строки 175–177

```
176 Возвращает getKind() != Data
```

<a id="sym-1920930"></a>

## llvm::SDep::isNormalMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 182 · function

```
bool llvm::SDep::isNormalMemory() const
```

AST · строки 182–185

```
183 Возвращает getKind() == Order && (Contents.OrdKind == MayAliasMem || Contents.OrdKind == MustAliasMem)
```

<a id="sym-1920931"></a>

## llvm::SDep::isBarrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 189 · function

```
bool llvm::SDep::isBarrier() const
```

AST · строки 189–191

```
190 Возвращает getKind() == Order && Contents.OrdKind == Barrier
```

<a id="sym-1920932"></a>

## llvm::SDep::isNormalMemoryOrBarrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 195 · function

```
bool llvm::SDep::isNormalMemoryOrBarrier() const
```

AST · строки 195–197

```
196 Возвращает (isNormalMemory() || isBarrier())
```

<a id="sym-1920933"></a>

## llvm::SDep::isMustAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 202 · function

```
bool llvm::SDep::isMustAlias() const
```

AST · строки 202–204

```
203 Возвращает getKind() == Order && Contents.OrdKind == MustAliasMem
```

<a id="sym-1920934"></a>

## llvm::SDep::isWeak

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 210 · function

```
bool llvm::SDep::isWeak() const
```

AST · строки 210–212

```
211 Возвращает getKind() == Order && Contents.OrdKind >= Weak
```

<a id="sym-1920935"></a>

## llvm::SDep::isArtificial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 216 · function

```
bool llvm::SDep::isArtificial() const
```

AST · строки 216–218

```
217 Возвращает getKind() == Order && Contents.OrdKind == Artificial
```

<a id="sym-1920936"></a>

## llvm::SDep::isCluster

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 222 · function

```
bool llvm::SDep::isCluster() const
```

AST · строки 222–224

```
223 Возвращает getKind() == Order && Contents.OrdKind == Cluster
```

<a id="sym-1920937"></a>

## llvm::SDep::isAssignedRegDep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 228 · function

```
bool llvm::SDep::isAssignedRegDep() const
```

AST · строки 228–230

```
229 Возвращает getKind() == Data && Contents.Reg != 0
```

<a id="sym-1920938"></a>

## llvm::SDep::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 235 · function

```
unsigned llvm::SDep::getReg() const
```

AST · строки 235–239

```
236 Вызывает assert((getKind() == Data || getKind() == Anti || getKind() == Output) && "getReg called on non-register dependence edge!")
238 Возвращает Contents.Reg
```

<a id="sym-1920939"></a>

## llvm::SDep::setReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 246 · function

```
void llvm::SDep::setReg(unsigned Reg)
```

AST · строки 246–254

```
247 Вызывает assert((getKind() == Data || getKind() == Anti || getKind() == Output) && "setReg called on non-register dependence edge!")
249 Вызывает assert((getKind() != Anti || Reg != 0) && "SDep::Anti edge cannot use the zero register!")
251 Вызывает assert((getKind() != Output || Reg != 0) && "SDep::Output edge cannot use the zero register!")
253 Записывает в Contents.Reg значение Reg
```

<a id="sym-1920940"></a>

## llvm::SUnit::SUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 325 · function

```
llvm::SUnit::SUnit(SDNode * node,unsigned nodenum)
```

AST · строки 325–337

```
326 Инициализирует — : Node(node), Instr(nullptr), OrigNode(nullptr), SchedClass(nullptr), NodeNum(nodenum), NodeQueueId(0), NumPreds(0), NumSuccs(0), NumPredsLeft(0), NumSuccsLeft(0), WeakPredsLeft(0), WeakSuccsLeft(0), NumRegDefsLeft(0), Latency(0), isVRegCycle(false), isCall(false), isCallOp(false), isTwoAddress(false), isCommutable(false), hasPhysRegUses(false), hasPhysRegDefs(false), hasPhysRegClobbers(false), isPending(false), isAvailable(false), isScheduled(false), isScheduleHigh(false), isScheduleLow(false), isCloned(false), isUnbuffered(false), hasReservedResource(false), SchedulingPref(Sched::None), isDepthCurrent(false), isHeightCurrent(false), Depth(0), Height(0), TopReadyCycle(0), BotReadyCycle(0), CopyDstRC(nullptr), CopySrcRC(nullptr)
337 Пустое тело функции.
```

<a id="sym-1920941"></a>

## llvm::SUnit::SUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 341 · function

```
llvm::SUnit::SUnit(MachineInstr * instr,unsigned nodenum)
```

AST · строки 341–353

```
342 Инициализирует — : Node(nullptr), Instr(instr), OrigNode(nullptr), SchedClass(nullptr), NodeNum(nodenum), NodeQueueId(0), NumPreds(0), NumSuccs(0), NumPredsLeft(0), NumSuccsLeft(0), WeakPredsLeft(0), WeakSuccsLeft(0), NumRegDefsLeft(0), Latency(0), isVRegCycle(false), isCall(false), isCallOp(false), isTwoAddress(false), isCommutable(false), hasPhysRegUses(false), hasPhysRegDefs(false), hasPhysRegClobbers(false), isPending(false), isAvailable(false), isScheduled(false), isScheduleHigh(false), isScheduleLow(false), isCloned(false), isUnbuffered(false), hasReservedResource(false), SchedulingPref(Sched::None), isDepthCurrent(false), isHeightCurrent(false), Depth(0), Height(0), TopReadyCycle(0), BotReadyCycle(0), CopyDstRC(nullptr), CopySrcRC(nullptr)
353 Пустое тело функции.
```

<a id="sym-1920942"></a>

## llvm::SUnit::SUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 356 · function

```
llvm::SUnit::SUnit()
```

AST · строки 356–368

```
357 Инициализирует — : Node(nullptr), Instr(nullptr), OrigNode(nullptr), SchedClass(nullptr), NodeNum(BoundaryID), NodeQueueId(0), NumPreds(0), NumSuccs(0), NumPredsLeft(0), NumSuccsLeft(0), WeakPredsLeft(0), WeakSuccsLeft(0), NumRegDefsLeft(0), Latency(0), isVRegCycle(false), isCall(false), isCallOp(false), isTwoAddress(false), isCommutable(false), hasPhysRegUses(false), hasPhysRegDefs(false), hasPhysRegClobbers(false), isPending(false), isAvailable(false), isScheduled(false), isScheduleHigh(false), isScheduleLow(false), isCloned(false), isUnbuffered(false), hasReservedResource(false), SchedulingPref(Sched::None), isDepthCurrent(false), isHeightCurrent(false), Depth(0), Height(0), TopReadyCycle(0), BotReadyCycle(0), CopyDstRC(nullptr), CopySrcRC(nullptr)
368 Пустое тело функции.
```

<a id="sym-1920943"></a>

## llvm::SUnit::isBoundaryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 377 · function

```
bool llvm::SUnit::isBoundaryNode() const
```

Результат определяет оператор == для левого операнда NodeNum и правого операнда BoundaryID.

AST · строки 377–377

```
377 Возвращает NodeNum == BoundaryID
```

<a id="sym-1920944"></a>

## llvm::SUnit::setNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 381 · function

```
void llvm::SUnit::setNode(SDNode * N)
```

AST · строки 381–384

```
382 Вызывает assert(!Instr && "Setting SDNode of SUnit with MachineInstr!")
383 Записывает в Node значение N
```

<a id="sym-1920945"></a>

## llvm::SUnit::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 388 · function

```
SDNode * llvm::SUnit::getNode() const
```

AST · строки 388–391

```
389 Вызывает assert(!Instr && "Reading SDNode of SUnit with MachineInstr!")
390 Возвращает Node
```

<a id="sym-1920946"></a>

## llvm::SUnit::isInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 395 · function

```
bool llvm::SUnit::isInstr() const
```

AST · строки 395–395

```
395 Возвращает Instr
```

<a id="sym-1920947"></a>

## llvm::SUnit::setInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 399 · function

```
void llvm::SUnit::setInstr(MachineInstr * MI)
```

AST · строки 399–402

```
400 Вызывает assert(!Node && "Setting MachineInstr of SUnit with SDNode!")
401 Записывает в Instr значение MI
```

<a id="sym-1920948"></a>

## llvm::SUnit::getInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 406 · function

```
MachineInstr * llvm::SUnit::getInstr() const
```

AST · строки 406–409

```
407 Вызывает assert(!Node && "Reading MachineInstr of SUnit with SDNode!")
408 Возвращает Instr
```

<a id="sym-1920949"></a>

## llvm::SUnit::addPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 414 · prototype

```
bool llvm::SUnit::addPred(const SDep & D,bool Required=true)
```

Комментарий исходника

```
addPred - This adds the specified edge as a pred of the current node if
not already.  It also adds the current node as a successor of the
specified node.
```

<a id="sym-1920950"></a>

## llvm::SUnit::removePred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 419 · prototype

```
void llvm::SUnit::removePred(const SDep & D)
```

Комментарий исходника

```
removePred - This removes the specified edge as a pred of the current
node if it exists.  It also removes the current node as a successor of
the specified node.
```

<a id="sym-1920951"></a>

## llvm::SUnit::getDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 423 · function

```
unsigned llvm::SUnit::getDepth() const
```

AST · строки 423–427

```
424 Если (!isDepthCurrent)
425   Вызывает const_cast<SUnit *>(this)->ComputeDepth()
426 Возвращает Depth
```

<a id="sym-1920952"></a>

## llvm::SUnit::getHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 431 · function

```
unsigned llvm::SUnit::getHeight() const
```

AST · строки 431–435

```
432 Если (!isHeightCurrent)
433   Вызывает const_cast<SUnit *>(this)->ComputeHeight()
434 Возвращает Height
```

<a id="sym-1920953"></a>

## llvm::SUnit::setDepthToAtLeast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 440 · prototype

```
void llvm::SUnit::setDepthToAtLeast(unsigned NewDepth)
```

Комментарий исходника

```
setDepthToAtLeast - If NewDepth is greater than this node's
depth value, set it to be the new depth value. This also
recursively marks successor nodes dirty.
```

<a id="sym-1920954"></a>

## llvm::SUnit::setHeightToAtLeast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 445 · prototype

```
void llvm::SUnit::setHeightToAtLeast(unsigned NewHeight)
```

Комментарий исходника

```
setDepthToAtLeast - If NewDepth is greater than this node's
depth value, set it to be the new height value. This also
recursively marks predecessor nodes dirty.
```

<a id="sym-1920955"></a>

## llvm::SUnit::setDepthDirty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 450 · prototype

```
void llvm::SUnit::setDepthDirty()
```

Комментарий исходника

```
setDepthDirty - Set a flag in this node to indicate that its
stored Depth value will require recomputation the next time
getDepth() is called.
```

<a id="sym-1920956"></a>

## llvm::SUnit::setHeightDirty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 455 · prototype

```
void llvm::SUnit::setHeightDirty()
```

Комментарий исходника

```
setHeightDirty - Set a flag in this node to indicate that its
stored Height value will require recomputation the next time
getHeight() is called.
```

<a id="sym-1920957"></a>

## llvm::SUnit::isPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 458 · function

```
bool llvm::SUnit::isPred(SUnit * N)
```

AST · строки 458–463

```
459 Цикл — for (unsigned i = 0, e = (unsigned)Preds.size(); i != e; ++i)
460   Если (Preds[i].getSUnit() == N)
461     Возвращает true
462 Возвращает false
```

<a id="sym-1920958"></a>

## llvm::SUnit::isSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 466 · function

```
bool llvm::SUnit::isSucc(SUnit * N)
```

AST · строки 466–471

```
467 Цикл — for (unsigned i = 0, e = (unsigned)Succs.size(); i != e; ++i)
468   Если (Succs[i].getSUnit() == N)
469     Возвращает true
470 Возвращает false
```

<a id="sym-1920959"></a>

## llvm::SUnit::isTopReady

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 473 · function

```
bool llvm::SUnit::isTopReady() const
```

Результат определяет оператор == для левого операнда NumPredsLeft и правого операнда 0.

AST · строки 473–475

```
474 Возвращает NumPredsLeft == 0
```

<a id="sym-1920960"></a>

## llvm::SUnit::isBottomReady

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 476 · function

```
bool llvm::SUnit::isBottomReady() const
```

Результат определяет оператор == для левого операнда NumSuccsLeft и правого операнда 0.

AST · строки 476–478

```
477 Возвращает NumSuccsLeft == 0
```

<a id="sym-1920961"></a>

## llvm::SUnit::biasCriticalPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 482 · prototype

```
void llvm::SUnit::biasCriticalPath()
```

Комментарий исходника

```
\brief Order this node's predecessor edges such that the critical path
edge occurs first.
```

<a id="sym-1920962"></a>

## llvm::SUnit::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 484 · prototype

```
void llvm::SUnit::dump(const ScheduleDAG * G) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920963"></a>

## llvm::SUnit::dumpAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 485 · prototype

```
void llvm::SUnit::dumpAll(const ScheduleDAG * G) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920964"></a>

## llvm::SUnit::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 486 · prototype

```
void llvm::SUnit::print(raw_ostream & O,const ScheduleDAG * G) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920965"></a>

## llvm::SUnit::ComputeDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 489 · prototype

```
void llvm::SUnit::ComputeDepth()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920966"></a>

## llvm::SUnit::ComputeHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 490 · prototype

```
void llvm::SUnit::ComputeHeight()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920967"></a>

## llvm::SchedulingPriorityQueue::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 502 · prototype

```
void llvm::SchedulingPriorityQueue::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920968"></a>

## llvm::SchedulingPriorityQueue::SchedulingPriorityQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 506 · function

```
llvm::SchedulingPriorityQueue::SchedulingPriorityQueue(bool rf=false)
```

AST · строки 506–507

```
506 Инициализирует — : CurCycle(0), HasReadyFilter(rf)
507 Пустое тело функции.
```

<a id="sym-1920969"></a>

## llvm::SchedulingPriorityQueue::~SchedulingPriorityQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 508 · function

```
llvm::SchedulingPriorityQueue::~SchedulingPriorityQueue()
```

AST · строки 508–508

```
508 Пустое тело функции.
```

<a id="sym-1920970"></a>

## llvm::SchedulingPriorityQueue::isBottomUp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 510 · prototype

```
bool llvm::SchedulingPriorityQueue::isBottomUp() const
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920971"></a>

## llvm::SchedulingPriorityQueue::initNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 512 · prototype

```
void llvm::SchedulingPriorityQueue::initNodes(std::vector<SUnit> & SUnits)
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920972"></a>

## llvm::SchedulingPriorityQueue::addNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 513 · prototype

```
void llvm::SchedulingPriorityQueue::addNode(const SUnit * SU)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920973"></a>

## llvm::SchedulingPriorityQueue::updateNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 514 · prototype

```
void llvm::SchedulingPriorityQueue::updateNode(const SUnit * SU)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920974"></a>

## llvm::SchedulingPriorityQueue::releaseState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 515 · prototype

```
void llvm::SchedulingPriorityQueue::releaseState()
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920975"></a>

## llvm::SchedulingPriorityQueue::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 517 · prototype

```
bool llvm::SchedulingPriorityQueue::empty() const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920976"></a>

## llvm::SchedulingPriorityQueue::hasReadyFilter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 519 · function

```
bool llvm::SchedulingPriorityQueue::hasReadyFilter() const
```

AST · строки 519–519

```
519 Возвращает HasReadyFilter
```

<a id="sym-1920977"></a>

## llvm::SchedulingPriorityQueue::tracksRegPressure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 521 · function

```
bool llvm::SchedulingPriorityQueue::tracksRegPressure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 521–521

```
521 Возвращает false
```

<a id="sym-1920978"></a>

## llvm::SchedulingPriorityQueue::isReady

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 523 · function

```
bool llvm::SchedulingPriorityQueue::isReady(SUnit *) const
```

AST · строки 523–526

```
524 Вызывает assert(!HasReadyFilter && "The ready filter must override isReady()")
525 Возвращает true
```

<a id="sym-1920979"></a>

## llvm::SchedulingPriorityQueue::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 527 · prototype

```
void llvm::SchedulingPriorityQueue::push(SUnit * U)
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920980"></a>

## llvm::SchedulingPriorityQueue::push_all

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 529 · function

```
void llvm::SchedulingPriorityQueue::push_all(const std::vector<SUnit * > & Nodes)
```

AST · строки 529–533

```
530 Цикл — for (std::vector<SUnit *>::const_iterator I = Nodes.begin(), E = Nodes.end(); I != E; ++I)
532   Вызывает push(*I)
```

<a id="sym-1920981"></a>

## llvm::SchedulingPriorityQueue::pop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 535 · prototype

```
SUnit * llvm::SchedulingPriorityQueue::pop()
```

Явное объявление · строки 535–535

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920982"></a>

## llvm::SchedulingPriorityQueue::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 537 · prototype

```
void llvm::SchedulingPriorityQueue::remove(SUnit * SU)
```

Явное объявление · строки 537–537

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920983"></a>

## llvm::SchedulingPriorityQueue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 539 · function

```
void llvm::SchedulingPriorityQueue::dump(ScheduleDAG *) const
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-1920984"></a>

## llvm::SchedulingPriorityQueue::scheduledNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 545 · function

```
void llvm::SchedulingPriorityQueue::scheduledNode(SUnit *)
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1920985"></a>

## llvm::SchedulingPriorityQueue::unscheduledNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 547 · function

```
void llvm::SchedulingPriorityQueue::unscheduledNode(SUnit *)
```

AST · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-1920986"></a>

## llvm::SchedulingPriorityQueue::setCurCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 549 · function

```
void llvm::SchedulingPriorityQueue::setCurCycle(unsigned Cycle)
```

Выполняет присваивание CurCycle из Cycle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–551

```
550 Записывает в CurCycle значение Cycle
```

<a id="sym-1920987"></a>

## llvm::SchedulingPriorityQueue::getCurCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 553 · function

```
unsigned llvm::SchedulingPriorityQueue::getCurCycle() const
```

AST · строки 553–555

```
554 Возвращает CurCycle
```

<a id="sym-1920988"></a>

## llvm::ScheduleDAG::ScheduleDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 575 · prototype

```
llvm::ScheduleDAG::ScheduleDAG(MachineFunction & mf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1920989"></a>

## llvm::ScheduleDAG::~ScheduleDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 577 · prototype

```
llvm::ScheduleDAG::~ScheduleDAG()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920990"></a>

## llvm::ScheduleDAG::clearDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 580 · prototype

```
void llvm::ScheduleDAG::clearDAG()
```

Комментарий исходника

```
clearDAG - clear the DAG state (between regions).
```

<a id="sym-1920991"></a>

## llvm::ScheduleDAG::getInstrDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 584 · function

```
const MCInstrDesc * llvm::ScheduleDAG::getInstrDesc(const SUnit * SU) const
```

AST · строки 584–587

```
585 Если (SU->isInstr())
585   Возвращает &SU->getInstr()->getDesc()
586 Возвращает getNodeDesc(SU->getNode())
```

<a id="sym-1920992"></a>

## llvm::ScheduleDAG::viewGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 592 · prototype

```
void llvm::ScheduleDAG::viewGraph(const Twine & Name,const Twine & Title)
```

Комментарий исходника

```
viewGraph - Pop up a GraphViz/gv window with the ScheduleDAG rendered
using 'dot'.
```

<a id="sym-1920993"></a>

## llvm::ScheduleDAG::viewGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 593 · prototype

```
void llvm::ScheduleDAG::viewGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-1920994"></a>

## llvm::ScheduleDAG::dumpNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 595 · prototype

```
void llvm::ScheduleDAG::dumpNode(const SUnit * SU) const
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920995"></a>

## llvm::ScheduleDAG::getGraphNodeLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 599 · prototype

```
std::string llvm::ScheduleDAG::getGraphNodeLabel(const SUnit * SU) const
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920996"></a>

## llvm::ScheduleDAG::getDAGName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 602 · prototype

```
std::string llvm::ScheduleDAG::getDAGName() const
```

Явное объявление · строки 602–602

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1920997"></a>

## llvm::ScheduleDAG::addCustomGraphFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 606 · function

```
void llvm::ScheduleDAG::addCustomGraphFeatures(GraphWriter<ScheduleDAG * > &) const
```

AST · строки 606–606

```
606 Пустое тело функции.
```

<a id="sym-1920998"></a>

## llvm::ScheduleDAG::VerifyScheduledDAG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 611 · prototype

```
unsigned llvm::ScheduleDAG::VerifyScheduledDAG(bool isBottomUp)
```

Комментарий исходника

```
VerifyScheduledDAG - Verify that all SUnits were scheduled and that
their state is consistent. Return the number of scheduled SUnits.
```

<a id="sym-1920999"></a>

## llvm::ScheduleDAG::getNodeDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 616 · prototype

```
const MCInstrDesc * llvm::ScheduleDAG::getNodeDesc(const SDNode * Node) const
```

Комментарий исходника

```
Return the MCInstrDesc of this SDNode or NULL.
```

<a id="sym-1921000"></a>

## llvm::SUnitIterator::SUnitIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ScheduleDAG.h, строка 623 · function

```
llvm::SUnitIterator::SUnitIterator(SUnit * N,unsigned Op)
```

AST · строки 623–623

```
623 Инициализирует — : Node(N), Operand(Op)
623 Пустое тело функции.
```

