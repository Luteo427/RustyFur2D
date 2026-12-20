# Записи 1919001–1920000

[По модулям](README.md) · [Предыдущий том](symbols-1919.md) · [Следующий том](symbols-1921.md)

<a id="sym-1919001"></a>

## llvm::MachineBasicBlock::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 252 · function

```
reverse_iterator llvm::MachineBasicBlock::rend()
```

Возвращает результат instr_rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает instr_rend()
```

<a id="sym-1919002"></a>

## llvm::MachineBasicBlock::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 253 · function

```
const_reverse_iterator llvm::MachineBasicBlock::rend() const
```

Возвращает результат instr_rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает instr_rend()
```

<a id="sym-1919003"></a>

## llvm::MachineBasicBlock::terminators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 255 · function

```
iterator_range<iterator> llvm::MachineBasicBlock::terminators()
```

AST · строки 255–257

```
256 Возвращает iterator_range<iterator>(getFirstTerminator(), end())
```

<a id="sym-1919004"></a>

## llvm::MachineBasicBlock::terminators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 258 · function

```
iterator_range<const_iterator> llvm::MachineBasicBlock::terminators() const
```

AST · строки 258–260

```
259 Возвращает iterator_range<const_iterator>(getFirstTerminator(), end())
```

<a id="sym-1919005"></a>

## llvm::MachineBasicBlock::pred_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 275 · function

```
pred_iterator llvm::MachineBasicBlock::pred_begin()
```

Возвращает результат Predecessors.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает Predecessors.begin()
```

<a id="sym-1919006"></a>

## llvm::MachineBasicBlock::pred_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 276 · function

```
const_pred_iterator llvm::MachineBasicBlock::pred_begin() const
```

Возвращает результат Predecessors.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает Predecessors.begin()
```

<a id="sym-1919007"></a>

## llvm::MachineBasicBlock::pred_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 277 · function

```
pred_iterator llvm::MachineBasicBlock::pred_end()
```

Возвращает результат Predecessors.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает Predecessors.end()
```

<a id="sym-1919008"></a>

## llvm::MachineBasicBlock::pred_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 278 · function

```
const_pred_iterator llvm::MachineBasicBlock::pred_end() const
```

Возвращает результат Predecessors.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает Predecessors.end()
```

<a id="sym-1919009"></a>

## llvm::MachineBasicBlock::pred_rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 279 · function

```
pred_reverse_iterator llvm::MachineBasicBlock::pred_rbegin()
```

Возвращает результат Predecessors.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–280

```
280 Возвращает Predecessors.rbegin()
```

<a id="sym-1919010"></a>

## llvm::MachineBasicBlock::pred_rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 281 · function

```
const_pred_reverse_iterator llvm::MachineBasicBlock::pred_rbegin() const
```

Возвращает результат Predecessors.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–282

```
282 Возвращает Predecessors.rbegin()
```

<a id="sym-1919011"></a>

## llvm::MachineBasicBlock::pred_rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 283 · function

```
pred_reverse_iterator llvm::MachineBasicBlock::pred_rend()
```

Возвращает результат Predecessors.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–284

```
284 Возвращает Predecessors.rend()
```

<a id="sym-1919012"></a>

## llvm::MachineBasicBlock::pred_rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 285 · function

```
const_pred_reverse_iterator llvm::MachineBasicBlock::pred_rend() const
```

Возвращает результат Predecessors.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–286

```
286 Возвращает Predecessors.rend()
```

<a id="sym-1919013"></a>

## llvm::MachineBasicBlock::pred_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 287 · function

```
unsigned llvm::MachineBasicBlock::pred_size() const
```

AST · строки 287–289

```
288 Возвращает (unsigned)Predecessors.size()
```

<a id="sym-1919014"></a>

## llvm::MachineBasicBlock::pred_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 290 · function

```
bool llvm::MachineBasicBlock::pred_empty() const
```

Возвращает результат Predecessors.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает Predecessors.empty()
```

<a id="sym-1919015"></a>

## llvm::MachineBasicBlock::succ_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 291 · function

```
succ_iterator llvm::MachineBasicBlock::succ_begin()
```

Возвращает результат Successors.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает Successors.begin()
```

<a id="sym-1919016"></a>

## llvm::MachineBasicBlock::succ_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 292 · function

```
const_succ_iterator llvm::MachineBasicBlock::succ_begin() const
```

Возвращает результат Successors.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает Successors.begin()
```

<a id="sym-1919017"></a>

## llvm::MachineBasicBlock::succ_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 293 · function

```
succ_iterator llvm::MachineBasicBlock::succ_end()
```

Возвращает результат Successors.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает Successors.end()
```

<a id="sym-1919018"></a>

## llvm::MachineBasicBlock::succ_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 294 · function

```
const_succ_iterator llvm::MachineBasicBlock::succ_end() const
```

Возвращает результат Successors.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает Successors.end()
```

<a id="sym-1919019"></a>

## llvm::MachineBasicBlock::succ_rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 295 · function

```
succ_reverse_iterator llvm::MachineBasicBlock::succ_rbegin()
```

Возвращает результат Successors.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–296

```
296 Возвращает Successors.rbegin()
```

<a id="sym-1919020"></a>

## llvm::MachineBasicBlock::succ_rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 297 · function

```
const_succ_reverse_iterator llvm::MachineBasicBlock::succ_rbegin() const
```

Возвращает результат Successors.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–298

```
298 Возвращает Successors.rbegin()
```

<a id="sym-1919021"></a>

## llvm::MachineBasicBlock::succ_rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 299 · function

```
succ_reverse_iterator llvm::MachineBasicBlock::succ_rend()
```

Возвращает результат Successors.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–300

```
300 Возвращает Successors.rend()
```

<a id="sym-1919022"></a>

## llvm::MachineBasicBlock::succ_rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 301 · function

```
const_succ_reverse_iterator llvm::MachineBasicBlock::succ_rend() const
```

Возвращает результат Successors.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–302

```
302 Возвращает Successors.rend()
```

<a id="sym-1919023"></a>

## llvm::MachineBasicBlock::succ_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 303 · function

```
unsigned llvm::MachineBasicBlock::succ_size() const
```

AST · строки 303–305

```
304 Возвращает (unsigned)Successors.size()
```

<a id="sym-1919024"></a>

## llvm::MachineBasicBlock::succ_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 306 · function

```
bool llvm::MachineBasicBlock::succ_empty() const
```

Возвращает результат Successors.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает Successors.empty()
```

<a id="sym-1919025"></a>

## llvm::MachineBasicBlock::predecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 308 · function

```
iterator_range<pred_iterator> llvm::MachineBasicBlock::predecessors()
```

AST · строки 308–310

```
309 Возвращает iterator_range<pred_iterator>(pred_begin(), pred_end())
```

<a id="sym-1919026"></a>

## llvm::MachineBasicBlock::predecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 311 · function

```
iterator_range<const_pred_iterator> llvm::MachineBasicBlock::predecessors() const
```

AST · строки 311–313

```
312 Возвращает iterator_range<const_pred_iterator>(pred_begin(), pred_end())
```

<a id="sym-1919027"></a>

## llvm::MachineBasicBlock::successors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 314 · function

```
iterator_range<succ_iterator> llvm::MachineBasicBlock::successors()
```

AST · строки 314–316

```
315 Возвращает iterator_range<succ_iterator>(succ_begin(), succ_end())
```

<a id="sym-1919028"></a>

## llvm::MachineBasicBlock::successors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 317 · function

```
iterator_range<const_succ_iterator> llvm::MachineBasicBlock::successors() const
```

AST · строки 317–319

```
318 Возвращает iterator_range<const_succ_iterator>(succ_begin(), succ_end())
```

<a id="sym-1919029"></a>

## llvm::MachineBasicBlock::addLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 326 · function

```
void llvm::MachineBasicBlock::addLiveIn(unsigned Reg)
```

Передаёт управление LiveIns.push_back с аргументами Reg. Сам вызов записан как отдельная инструкция.

AST · строки 326–326

```
326 Вызывает LiveIns.push_back(Reg)
```

<a id="sym-1919030"></a>

## llvm::MachineBasicBlock::sortUniqueLiveIns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 331 · function

```
void llvm::MachineBasicBlock::sortUniqueLiveIns()
```

AST · строки 331–334

```
332 Вызывает std::sort(LiveIns.begin(), LiveIns.end())
333 Вызывает LiveIns.erase(std::unique(LiveIns.begin(), LiveIns.end()), LiveIns.end())
```

<a id="sym-1919031"></a>

## llvm::MachineBasicBlock::addLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 339 · prototype

```
unsigned llvm::MachineBasicBlock::addLiveIn(unsigned PhysReg,const TargetRegisterClass * RC)
```

Комментарий исходника

```
Add PhysReg as live in to this block, and ensure that there is a copy of
PhysReg to a virtual register of class RC. Return the virtual register
that is a copy of the live in PhysReg.
```

<a id="sym-1919032"></a>

## llvm::MachineBasicBlock::removeLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 343 · prototype

```
void llvm::MachineBasicBlock::removeLiveIn(unsigned Reg)
```

Комментарий исходника

```
removeLiveIn - Remove the specified register from the live in set.
```

<a id="sym-1919033"></a>

## llvm::MachineBasicBlock::isLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 347 · prototype

```
bool llvm::MachineBasicBlock::isLiveIn(unsigned Reg) const
```

Комментарий исходника

```
isLiveIn - Return true if the specified register is in the live in set.
```

<a id="sym-1919034"></a>

## llvm::MachineBasicBlock::livein_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 352 · function

```
livein_iterator llvm::MachineBasicBlock::livein_begin() const
```

Возвращает результат LiveIns.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает LiveIns.begin()
```

<a id="sym-1919035"></a>

## llvm::MachineBasicBlock::livein_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 353 · function

```
livein_iterator llvm::MachineBasicBlock::livein_end() const
```

Возвращает результат LiveIns.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает LiveIns.end()
```

<a id="sym-1919036"></a>

## llvm::MachineBasicBlock::livein_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 354 · function

```
bool llvm::MachineBasicBlock::livein_empty() const
```

Возвращает результат LiveIns.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает LiveIns.empty()
```

<a id="sym-1919037"></a>

## llvm::MachineBasicBlock::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 359 · function

```
unsigned llvm::MachineBasicBlock::getAlignment() const
```

AST · строки 359–359

```
359 Возвращает Alignment
```

<a id="sym-1919038"></a>

## llvm::MachineBasicBlock::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 364 · function

```
void llvm::MachineBasicBlock::setAlignment(unsigned Align)
```

Выполняет присваивание Alignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–364

```
364 Записывает в Alignment значение Align
```

<a id="sym-1919039"></a>

## llvm::MachineBasicBlock::isLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 368 · function

```
bool llvm::MachineBasicBlock::isLandingPad() const
```

AST · строки 368–368

```
368 Возвращает IsLandingPad
```

<a id="sym-1919040"></a>

## llvm::MachineBasicBlock::setIsLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 372 · function

```
void llvm::MachineBasicBlock::setIsLandingPad(bool V=true)
```

Выполняет присваивание IsLandingPad из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–372

```
372 Записывает в IsLandingPad значение V
```

<a id="sym-1919041"></a>

## llvm::MachineBasicBlock::getLandingPadSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 376 · prototype

```
const MachineBasicBlock * llvm::MachineBasicBlock::getLandingPadSuccessor() const
```

Комментарий исходника

```
getLandingPadSuccessor - If this block has a successor that is a landing
pad, return it. Otherwise return NULL.
```

<a id="sym-1919042"></a>

## llvm::MachineBasicBlock::moveBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 383 · prototype

```
void llvm::MachineBasicBlock::moveBefore(MachineBasicBlock * NewAfter)
```

Комментарий исходника

```
moveBefore/moveAfter - move 'this' block before or after the specified
block.  This only moves the block, it does not modify the CFG or adjust
potential fall-throughs at the end of the block.
```

<a id="sym-1919043"></a>

## llvm::MachineBasicBlock::moveAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 384 · prototype

```
void llvm::MachineBasicBlock::moveAfter(MachineBasicBlock * NewBefore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919044"></a>

## llvm::MachineBasicBlock::updateTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 390 · prototype

```
void llvm::MachineBasicBlock::updateTerminator()
```

Комментарий исходника

```
updateTerminator - Update the terminator instructions in block to account
for changes to the layout. If the block previously used a fallthrough,
it may now need a branch, and if it previously used branching it may now
be able to use a fallthrough.
```

<a id="sym-1919045"></a>

## llvm::MachineBasicBlock::addSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 401 · prototype

```
void llvm::MachineBasicBlock::addSuccessor(MachineBasicBlock * succ,uint32_t weight=0)
```

Комментарий исходника

```
addSuccessor - Add succ as a successor of this MachineBasicBlock.
The Predecessors list of succ is automatically updated. WEIGHT
parameter is stored in Weights list and it may be used by
MachineBranchProbabilityInfo analysis to calculate branch probability.

Note that duplicate Machine CFG edges are not allowed.
```

<a id="sym-1919046"></a>

## llvm::MachineBasicBlock::setSuccWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 404 · prototype

```
void llvm::MachineBasicBlock::setSuccWeight(succ_iterator I,uint32_t weight)
```

Комментарий исходника

```
Set successor weight of a given iterator.
```

<a id="sym-1919047"></a>

## llvm::MachineBasicBlock::removeSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 409 · prototype

```
void llvm::MachineBasicBlock::removeSuccessor(MachineBasicBlock * succ)
```

Комментарий исходника

```
removeSuccessor - Remove successor from the successors list of this
MachineBasicBlock. The Predecessors list of succ is automatically updated.
```

<a id="sym-1919048"></a>

## llvm::MachineBasicBlock::removeSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 415 · prototype

```
succ_iterator llvm::MachineBasicBlock::removeSuccessor(succ_iterator I)
```

Комментарий исходника

```
removeSuccessor - Remove specified successor from the successors list of
this MachineBasicBlock. The Predecessors list of succ is automatically
updated.  Return the iterator to the element after the one removed.
```

<a id="sym-1919049"></a>

## llvm::MachineBasicBlock::replaceSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 419 · prototype

```
void llvm::MachineBasicBlock::replaceSuccessor(MachineBasicBlock * Old,MachineBasicBlock * New)
```

Комментарий исходника

```
replaceSuccessor - Replace successor OLD with NEW and update weight info.
```

<a id="sym-1919050"></a>

## llvm::MachineBasicBlock::transferSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 425 · prototype

```
void llvm::MachineBasicBlock::transferSuccessors(MachineBasicBlock * fromMBB)
```

Комментарий исходника

```
transferSuccessors - Transfers all the successors from MBB to this
machine basic block (i.e., copies all the successors fromMBB and
remove all the successors from fromMBB).
```

<a id="sym-1919051"></a>

## llvm::MachineBasicBlock::transferSuccessorsAndUpdatePHIs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 430 · prototype

```
void llvm::MachineBasicBlock::transferSuccessorsAndUpdatePHIs(MachineBasicBlock * fromMBB)
```

Комментарий исходника

```
transferSuccessorsAndUpdatePHIs - Transfers all the successors, as
in transferSuccessors, and update PHI operands in the successor blocks
which refer to fromMBB to refer to this.
```

<a id="sym-1919052"></a>

## llvm::MachineBasicBlock::isPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 434 · prototype

```
bool llvm::MachineBasicBlock::isPredecessor(const MachineBasicBlock * MBB) const
```

Комментарий исходника

```
isPredecessor - Return true if the specified MBB is a predecessor of this
block.
```

<a id="sym-1919053"></a>

## llvm::MachineBasicBlock::isSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 438 · prototype

```
bool llvm::MachineBasicBlock::isSuccessor(const MachineBasicBlock * MBB) const
```

Комментарий исходника

```
isSuccessor - Return true if the specified MBB is a successor of this
block.
```

<a id="sym-1919054"></a>

## llvm::MachineBasicBlock::isLayoutSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 445 · prototype

```
bool llvm::MachineBasicBlock::isLayoutSuccessor(const MachineBasicBlock * MBB) const
```

Комментарий исходника

```
isLayoutSuccessor - Return true if the specified MBB will be emitted
immediately after this block, such that if this block exits by
falling through, control will transfer to the specified MBB. Note
that MBB need not be a successor at all, for example if this block
ends with an unconditional branch to some other block.
```

<a id="sym-1919055"></a>

## llvm::MachineBasicBlock::canFallThrough

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 451 · prototype

```
bool llvm::MachineBasicBlock::canFallThrough()
```

Комментарий исходника

```
canFallThrough - Return true if the block can implicitly transfer
control to the block after it by falling off the end of it.  This should
return false if it can reach the block after it, but it uses an explicit
branch to do so (e.g., a table jump).  True is a conservative answer.
```

<a id="sym-1919056"></a>

## llvm::MachineBasicBlock::getFirstNonPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 458 · prototype

```
iterator llvm::MachineBasicBlock::getFirstNonPHI()
```

Комментарий исходника

```
Returns a pointer to the first instruction in this block that is not a
PHINode instruction. When adding instructions to the beginning of the
basic block, they should be added before the returned value, not before
the first instruction, which might be PHI.
Returns end() is there's no non-PHI instruction.
```

<a id="sym-1919057"></a>

## llvm::MachineBasicBlock::SkipPHIsAndLabels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 463 · prototype

```
iterator llvm::MachineBasicBlock::SkipPHIsAndLabels(iterator I)
```

Комментарий исходника

```
SkipPHIsAndLabels - Return the first instruction in MBB after I that is
not a PHI or a label. This is the correct point to insert copies at the
beginning of a basic block.
```

<a id="sym-1919058"></a>

## llvm::MachineBasicBlock::getFirstTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 468 · prototype

```
iterator llvm::MachineBasicBlock::getFirstTerminator()
```

Комментарий исходника

```
getFirstTerminator - returns an iterator to the first terminator
instruction of this basic block. If a terminator does not exist,
it returns end()
```

<a id="sym-1919059"></a>

## llvm::MachineBasicBlock::getFirstTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 469 · function

```
const_iterator llvm::MachineBasicBlock::getFirstTerminator() const
```

AST · строки 469–471

```
470 Возвращает const_cast<MachineBasicBlock *>(this)->getFirstTerminator()
```

<a id="sym-1919060"></a>

## llvm::MachineBasicBlock::getFirstInstrTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 475 · prototype

```
instr_iterator llvm::MachineBasicBlock::getFirstInstrTerminator()
```

Комментарий исходника

```
getFirstInstrTerminator - Same getFirstTerminator but it ignores bundles
and return an instr_iterator instead.
```

<a id="sym-1919061"></a>

## llvm::MachineBasicBlock::getFirstNonDebugInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 479 · prototype

```
iterator llvm::MachineBasicBlock::getFirstNonDebugInstr()
```

Комментарий исходника

```
getFirstNonDebugInstr - returns an iterator to the first non-debug
instruction in the basic block, or end()
```

<a id="sym-1919062"></a>

## llvm::MachineBasicBlock::getFirstNonDebugInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 480 · function

```
const_iterator llvm::MachineBasicBlock::getFirstNonDebugInstr() const
```

AST · строки 480–482

```
481 Возвращает const_cast<MachineBasicBlock *>(this)->getFirstNonDebugInstr()
```

<a id="sym-1919063"></a>

## llvm::MachineBasicBlock::getLastNonDebugInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 486 · prototype

```
iterator llvm::MachineBasicBlock::getLastNonDebugInstr()
```

Комментарий исходника

```
getLastNonDebugInstr - returns an iterator to the last non-debug
instruction in the basic block, or end()
```

<a id="sym-1919064"></a>

## llvm::MachineBasicBlock::getLastNonDebugInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 487 · function

```
const_iterator llvm::MachineBasicBlock::getLastNonDebugInstr() const
```

AST · строки 487–489

```
488 Возвращает const_cast<MachineBasicBlock *>(this)->getLastNonDebugInstr()
```

<a id="sym-1919065"></a>

## llvm::MachineBasicBlock::SplitCriticalEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 497 · prototype

```
MachineBasicBlock * llvm::MachineBasicBlock::SplitCriticalEdge(MachineBasicBlock * Succ,Pass * P)
```

Комментарий исходника

```
SplitCriticalEdge - Split the critical edge from this block to the
given successor block, and return the newly created block, or null
if splitting is not possible.

This function updates LiveVariables, MachineDominatorTree, and
MachineLoopInfo, as applicable.
```

<a id="sym-1919066"></a>

## llvm::MachineBasicBlock::pop_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 499 · function

```
void llvm::MachineBasicBlock::pop_front()
```

Передаёт управление Insts.pop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 499–499

```
499 Вызывает Insts.pop_front()
```

<a id="sym-1919067"></a>

## llvm::MachineBasicBlock::pop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 500 · function

```
void llvm::MachineBasicBlock::pop_back()
```

Передаёт управление Insts.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 500–500

```
500 Вызывает Insts.pop_back()
```

<a id="sym-1919068"></a>

## llvm::MachineBasicBlock::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 501 · function

```
void llvm::MachineBasicBlock::push_back(MachineInstr * MI)
```

Передаёт управление Insts.push_back с аргументами MI. Сам вызов записан как отдельная инструкция.

AST · строки 501–501

```
501 Вызывает Insts.push_back(MI)
```

<a id="sym-1919069"></a>

## llvm::MachineBasicBlock::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 509 · prototype

```
instr_iterator llvm::MachineBasicBlock::insert(instr_iterator I,MachineInstr * M)
```

Комментарий исходника

```
Insert MI into the instruction list before I, possibly inside a bundle.

If the insertion point is inside a bundle, MI will be added to the bundle,
otherwise MI will not be added to any bundle. That means this function
alone can't be used to prepend or append instructions to bundles. See
MIBundleBuilder::insert() for a more reliable way of doing that.
```

<a id="sym-1919070"></a>

## llvm::MachineBasicBlock::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 513 · function

```
void llvm::MachineBasicBlock::insert(iterator I,IT S,IT E)
```

AST · строки 513–517

```
514 Вызывает assert((I == end() || I->getParent() == this) && "iterator points outside of basic block")
516 Вызывает Insts.insert(I.getInstrIterator(), S, E)
```

<a id="sym-1919071"></a>

## llvm::MachineBasicBlock::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 520 · function

```
iterator llvm::MachineBasicBlock::insert(iterator I,MachineInstr * MI)
```

AST · строки 520–526

```
521 Вызывает assert((I == end() || I->getParent() == this) && "iterator points outside of basic block")
523 Вызывает assert(!MI->isBundledWithPred() && !MI->isBundledWithSucc() && "Cannot insert instruction with bundle flags")
525 Возвращает Insts.insert(I.getInstrIterator(), MI)
```

<a id="sym-1919072"></a>

## llvm::MachineBasicBlock::insertAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 529 · function

```
iterator llvm::MachineBasicBlock::insertAfter(iterator I,MachineInstr * MI)
```

AST · строки 529–535

```
530 Вызывает assert((I == end() || I->getParent() == this) && "iterator points outside of basic block")
532 Вызывает assert(!MI->isBundledWithPred() && !MI->isBundledWithSucc() && "Cannot insert instruction with bundle flags")
534 Возвращает Insts.insertAfter(I.getInstrIterator(), MI)
```

<a id="sym-1919073"></a>

## llvm::MachineBasicBlock::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 541 · prototype

```
instr_iterator llvm::MachineBasicBlock::erase(instr_iterator I)
```

Комментарий исходника

```
Remove an instruction from the instruction list and delete it.

If the instruction is part of a bundle, the other instructions in the
bundle will still be bundled after removing the single instruction.
```

<a id="sym-1919074"></a>

## llvm::MachineBasicBlock::erase_instr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 547 · function

```
instr_iterator llvm::MachineBasicBlock::erase_instr(MachineInstr * I)
```

AST · строки 547–549

```
548 Возвращает erase(instr_iterator(I))
```

<a id="sym-1919075"></a>

## llvm::MachineBasicBlock::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 552 · function

```
iterator llvm::MachineBasicBlock::erase(iterator I,iterator E)
```

AST · строки 552–554

```
553 Возвращает Insts.erase(I.getInstrIterator(), E.getInstrIterator())
```

<a id="sym-1919076"></a>

## llvm::MachineBasicBlock::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 559 · function

```
iterator llvm::MachineBasicBlock::erase(iterator I)
```

AST · строки 559–561

```
560 Возвращает erase(I, std::next(I))
```

<a id="sym-1919077"></a>

## llvm::MachineBasicBlock::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 567 · function

```
iterator llvm::MachineBasicBlock::erase(MachineInstr * I)
```

AST · строки 567–569

```
568 Возвращает erase(iterator(I))
```

<a id="sym-1919078"></a>

## llvm::MachineBasicBlock::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 576 · function

```
MachineInstr * llvm::MachineBasicBlock::remove(MachineInstr * I)
```

AST · строки 576–579

```
577 Вызывает assert(!I->isBundled() && "Cannot remove bundled instructions")
578 Возвращает Insts.remove(I)
```

<a id="sym-1919079"></a>

## llvm::MachineBasicBlock::remove_instr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 586 · prototype

```
MachineInstr * llvm::MachineBasicBlock::remove_instr(MachineInstr * I)
```

Комментарий исходника

```
Remove the possibly bundled instruction from the instruction list
without deleting it.

If the instruction is part of a bundle, the other instructions in the
bundle will still be bundled after removing the single instruction.
```

<a id="sym-1919080"></a>

## llvm::MachineBasicBlock::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 588 · function

```
void llvm::MachineBasicBlock::clear()
```

Передаёт управление Insts.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 588–590

```
589 Вызывает Insts.clear()
```

<a id="sym-1919081"></a>

## llvm::MachineBasicBlock::splice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 596 · function

```
void llvm::MachineBasicBlock::splice(iterator Where,MachineBasicBlock * Other,iterator From)
```

AST · строки 596–600

```
598 Если (Where != From)
599   Вызывает splice(Where, Other, From, std::next(From))
```

<a id="sym-1919082"></a>

## llvm::MachineBasicBlock::splice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 607 · function

```
void llvm::MachineBasicBlock::splice(iterator Where,MachineBasicBlock * Other,iterator From,iterator To)
```

AST · строки 607–611

```
609 Вызывает Insts.splice(Where.getInstrIterator(), Other->Insts, From.getInstrIterator(), To.getInstrIterator())
```

<a id="sym-1919083"></a>

## llvm::MachineBasicBlock::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 615 · prototype

```
MachineBasicBlock * llvm::MachineBasicBlock::removeFromParent()
```

Комментарий исходника

```
removeFromParent - This method unlinks 'this' from the containing
function, and returns it, but does not delete it.
```

<a id="sym-1919084"></a>

## llvm::MachineBasicBlock::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 619 · prototype

```
void llvm::MachineBasicBlock::eraseFromParent()
```

Комментарий исходника

```
eraseFromParent - This method unlinks 'this' from the containing
function and deletes it.
```

<a id="sym-1919085"></a>

## llvm::MachineBasicBlock::ReplaceUsesOfBlockWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 623 · prototype

```
void llvm::MachineBasicBlock::ReplaceUsesOfBlockWith(MachineBasicBlock * Old,MachineBasicBlock * New)
```

Комментарий исходника

```
ReplaceUsesOfBlockWith - Given a machine basic block that branched to
'Old', change the code and CFG so that it branches to 'New' instead.
```

<a id="sym-1919086"></a>

## llvm::MachineBasicBlock::CorrectExtraCFGEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 631 · prototype

```
bool llvm::MachineBasicBlock::CorrectExtraCFGEdges(MachineBasicBlock * DestA,MachineBasicBlock * DestB,bool isCond)
```

Комментарий исходника

```
CorrectExtraCFGEdges - Various pieces of code can cause excess edges in
the CFG to be inserted.  If we have proven that MBB can only branch to
DestA and DestB, remove any other MBB successors from the CFG. DestA and
DestB can be null. Besides DestA and DestB, retain other edges leading
to LandingPads (currently there can be only one; we don't check or require
that here). Note it is possible that DestA and/or DestB are LandingPads.
```

<a id="sym-1919087"></a>

## llvm::MachineBasicBlock::findDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 637 · prototype

```
DebugLoc llvm::MachineBasicBlock::findDebugLoc(instr_iterator MBBI)
```

Комментарий исходника

```
findDebugLoc - find the next valid DebugLoc starting at MBBI, skipping
any DBG_VALUE instructions.  Return UnknownLoc if there is none.
```

<a id="sym-1919088"></a>

## llvm::MachineBasicBlock::findDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 638 · function

```
DebugLoc llvm::MachineBasicBlock::findDebugLoc(iterator MBBI)
```

AST · строки 638–640

```
639 Возвращает findDebugLoc(MBBI.getInstrIterator())
```

<a id="sym-1919089"></a>

## llvm::MachineBasicBlock::computeRegisterLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 660 · prototype

```
LivenessQueryResult llvm::MachineBasicBlock::computeRegisterLiveness(const TargetRegisterInfo * TRI,unsigned Reg,const_iterator Before,unsigned Neighborhood=10) const
```

Комментарий исходника

```
Return whether (physical) register \p Reg has been <def>ined and not
<kill>ed as of just before \p Before.

Search is localised to a neighborhood of \p Neighborhood instructions
before (searching for defs or kills) and \p Neighborhood instructions
after (searching just for defs) \p Before.

\p Reg must be a physical register.
```

<a id="sym-1919090"></a>

## llvm::MachineBasicBlock::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 666 · prototype

```
void llvm::MachineBasicBlock::dump() const
```

Комментарий исходника

```
Debugging methods.
```

<a id="sym-1919091"></a>

## llvm::MachineBasicBlock::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 667 · prototype

```
void llvm::MachineBasicBlock::print(raw_ostream & OS,SlotIndexes * =nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919092"></a>

## llvm::MachineBasicBlock::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 668 · prototype

```
void llvm::MachineBasicBlock::print(raw_ostream & OS,ModuleSlotTracker & MST,SlotIndexes * =nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919093"></a>

## llvm::MachineBasicBlock::printAsOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 672 · prototype

```
void llvm::MachineBasicBlock::printAsOperand(raw_ostream & OS,bool PrintType=true) const
```

Комментарий исходника

```
Printing method used by LoopInfo.
```

<a id="sym-1919094"></a>

## llvm::MachineBasicBlock::getNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 678 · function

```
int llvm::MachineBasicBlock::getNumber() const
```

AST · строки 678–678

```
678 Возвращает Number
```

<a id="sym-1919095"></a>

## llvm::MachineBasicBlock::setNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 679 · function

```
void llvm::MachineBasicBlock::setNumber(int N)
```

Выполняет присваивание Number из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 679–679

```
679 Записывает в Number значение N
```

<a id="sym-1919096"></a>

## llvm::MachineBasicBlock::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 683 · prototype

```
MCSymbol * llvm::MachineBasicBlock::getSymbol() const
```

Комментарий исходника

```
getSymbol - Return the MCSymbol for this basic block.
```

<a id="sym-1919097"></a>

## llvm::MachineBasicBlock::getWeightIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 689 · prototype

```
weight_iterator llvm::MachineBasicBlock::getWeightIterator(succ_iterator I)
```

Комментарий исходника

```
getWeightIterator - Return weight iterator corresponding to the I
successor iterator.
```

<a id="sym-1919098"></a>

## llvm::MachineBasicBlock::getWeightIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 690 · prototype

```
const_weight_iterator llvm::MachineBasicBlock::getWeightIterator(const_succ_iterator I) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919099"></a>

## llvm::MachineBasicBlock::getSuccWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 697 · prototype

```
uint32_t llvm::MachineBasicBlock::getSuccWeight(const_succ_iterator Succ) const
```

Комментарий исходника

```
getSuccWeight - Return weight of the edge from this block to MBB. This
method should NOT be called directly, but by using getEdgeWeight method
from MachineBranchProbabilityInfo class.
```

<a id="sym-1919100"></a>

## llvm::MachineBasicBlock::addPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 709 · prototype

```
void llvm::MachineBasicBlock::addPredecessor(MachineBasicBlock * pred)
```

Комментарий исходника

```
addPredecessor - Remove pred as a predecessor of this MachineBasicBlock.
Don't do this unless you know what you're doing, because it doesn't
update pred's successors list. Use pred->addSuccessor instead.
```

<a id="sym-1919101"></a>

## llvm::MachineBasicBlock::removePredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 716 · prototype

```
void llvm::MachineBasicBlock::removePredecessor(MachineBasicBlock * pred)
```

Комментарий исходника

```
removePredecessor - Remove pred as a predecessor of this
MachineBasicBlock. Don't do this unless you know what you're
doing, because it doesn't update pred's successors list. Use
pred->removeSuccessor instead.
```

<a id="sym-1919102"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 719 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineBasicBlock & MBB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919103"></a>

## llvm::MBB2NumberFunctor::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 723 · function

```
unsigned llvm::MBB2NumberFunctor::operator ()(const MachineBasicBlock * MBB) const
```

Возвращает результат MBB->getNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–725

```
724 Возвращает MBB->getNumber()
```

<a id="sym-1919104"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 740 · function

```
NodeType * llvm::GraphTraits::getEntryNode(MachineBasicBlock * BB)
```

AST · строки 740–740

```
740 Возвращает BB
```

<a id="sym-1919105"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 741 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->succ_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–743

```
742 Возвращает N->succ_begin()
```

<a id="sym-1919106"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 744 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->succ_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–746

```
745 Возвращает N->succ_end()
```

<a id="sym-1919107"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 753 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const MachineBasicBlock * BB)
```

AST · строки 753–753

```
753 Возвращает BB
```

<a id="sym-1919108"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 754 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->succ_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–756

```
755 Возвращает N->succ_begin()
```

<a id="sym-1919109"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 757 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->succ_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–759

```
758 Возвращает N->succ_end()
```

<a id="sym-1919110"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 771 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<MachineBasicBlock * > G)
```

AST · строки 771–773

```
772 Возвращает G.Graph
```

<a id="sym-1919111"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 774 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->pred_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–776

```
775 Возвращает N->pred_begin()
```

<a id="sym-1919112"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 777 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->pred_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–779

```
778 Возвращает N->pred_end()
```

<a id="sym-1919113"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 785 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<const MachineBasicBlock * > G)
```

AST · строки 785–787

```
786 Возвращает G.Graph
```

<a id="sym-1919114"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 788 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->pred_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–790

```
789 Возвращает N->pred_begin()
```

<a id="sym-1919115"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 791 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->pred_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–793

```
792 Возвращает N->pred_end()
```

<a id="sym-1919116"></a>

## llvm::MachineInstrSpan::MachineInstrSpan

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 806 · function

```
llvm::MachineInstrSpan::MachineInstrSpan(MachineBasicBlock::iterator I)
```

AST · строки 806–810

```
807 Инициализирует — : MBB(*I->getParent()), I(I), B(I == MBB.begin() ? MBB.end() : std::prev(I)), E(std::next(I))
810 Пустое тело функции.
```

<a id="sym-1919117"></a>

## llvm::MachineInstrSpan::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 812 · function

```
MachineBasicBlock::iterator llvm::MachineInstrSpan::begin()
```

AST · строки 812–814

```
813 Возвращает B == MBB.end() ? MBB.begin() : std::next(B)
```

<a id="sym-1919118"></a>

## llvm::MachineInstrSpan::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 815 · function

```
MachineBasicBlock::iterator llvm::MachineInstrSpan::end()
```

AST · строки 815–815

```
815 Возвращает E
```

<a id="sym-1919119"></a>

## llvm::MachineInstrSpan::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 816 · function

```
bool llvm::MachineInstrSpan::empty()
```

AST · строки 816–816

```
816 Возвращает begin() == end()
```

<a id="sym-1919120"></a>

## llvm::MachineInstrSpan::getInitial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 818 · function

```
MachineBasicBlock::iterator llvm::MachineInstrSpan::getInitial()
```

AST · строки 818–818

```
818 Возвращает I
```

<a id="sym-1919121"></a>

## llvm::MachineBlockFrequencyInfo::MachineBlockFrequencyInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 36 · prototype

```
llvm::MachineBlockFrequencyInfo::MachineBlockFrequencyInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919122"></a>

## llvm::MachineBlockFrequencyInfo::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 40 · prototype

```
void llvm::MachineBlockFrequencyInfo::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919123"></a>

## llvm::MachineBlockFrequencyInfo::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 42 · prototype

```
bool llvm::MachineBlockFrequencyInfo::runOnMachineFunction(MachineFunction & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919124"></a>

## llvm::MachineBlockFrequencyInfo::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 44 · prototype

```
void llvm::MachineBlockFrequencyInfo::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919125"></a>

## llvm::MachineBlockFrequencyInfo::getBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 51 · prototype

```
BlockFrequency llvm::MachineBlockFrequencyInfo::getBlockFreq(const MachineBasicBlock * MBB) const
```

Комментарий исходника

```
getblockFreq - Return block frequency. Return 0 if we don't have the
information. Please note that initial frequency is equal to 1024. It means
that we should not rely on the value itself, but only on the comparison to
the other block frequencies. We do this to avoid using of floating points.
```

<a id="sym-1919126"></a>

## llvm::MachineBlockFrequencyInfo::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 53 · prototype

```
const MachineFunction * llvm::MachineBlockFrequencyInfo::getFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919127"></a>

## llvm::MachineBlockFrequencyInfo::view

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 54 · prototype

```
void llvm::MachineBlockFrequencyInfo::view() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919128"></a>

## llvm::MachineBlockFrequencyInfo::printBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 58 · prototype

```
raw_ostream & llvm::MachineBlockFrequencyInfo::printBlockFreq(raw_ostream & OS,const BlockFrequency Freq) const
```

Комментарий исходника

```
Print the block frequency Freq to OS using the current functions entry
frequency to convert freq into a relative decimal form.
```

<a id="sym-1919129"></a>

## llvm::MachineBlockFrequencyInfo::printBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 62 · prototype

```
raw_ostream & llvm::MachineBlockFrequencyInfo::printBlockFreq(raw_ostream & OS,const MachineBasicBlock * MBB) const
```

Комментарий исходника

```
Convenience method that attempts to look up the frequency associated with
BB and print it to OS.
```

<a id="sym-1919130"></a>

## llvm::MachineBlockFrequencyInfo::getEntryFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBlockFrequencyInfo.h, строка 65 · prototype

```
uint64_t llvm::MachineBlockFrequencyInfo::getEntryFreq() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919131"></a>

## llvm::MachineBranchProbabilityInfo::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 25 · prototype

```
void llvm::MachineBranchProbabilityInfo::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919132"></a>

## llvm::MachineBranchProbabilityInfo::MachineBranchProbabilityInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 38 · function

```
llvm::MachineBranchProbabilityInfo::MachineBranchProbabilityInfo()
```

AST · строки 38–41

```
38 Инициализирует — : ImmutablePass(ID)
39 Объявляет — PassRegistry &Registry = *PassRegistry::getPassRegistry();
40 Вызывает initializeMachineBranchProbabilityInfoPass(Registry)
```

<a id="sym-1919133"></a>

## llvm::MachineBranchProbabilityInfo::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 43 · function

```
void llvm::MachineBranchProbabilityInfo::getAnalysisUsage(AnalysisUsage & AU) const
```

Передаёт управление AU.setPreservesAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
44 Вызывает AU.setPreservesAll()
```

<a id="sym-1919134"></a>

## llvm::MachineBranchProbabilityInfo::getEdgeWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 49 · prototype

```
uint32_t llvm::MachineBranchProbabilityInfo::getEdgeWeight(const MachineBasicBlock * Src,const MachineBasicBlock * Dst) const
```

Комментарий исходника

```
Return edge weight. If we don't have any informations about it - return
DEFAULT_WEIGHT.
```

<a id="sym-1919135"></a>

## llvm::MachineBranchProbabilityInfo::getEdgeWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 54 · prototype

```
uint32_t llvm::MachineBranchProbabilityInfo::getEdgeWeight(const MachineBasicBlock * Src,MachineBasicBlock::const_succ_iterator Dst) const
```

Комментарий исходника

```
Same thing, but using a const_succ_iterator from Src. This is faster when
the iterator is already available.
```

<a id="sym-1919136"></a>

## llvm::MachineBranchProbabilityInfo::getSumForBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 60 · prototype

```
uint32_t llvm::MachineBranchProbabilityInfo::getSumForBlock(const MachineBasicBlock * MBB,uint32_t & Scale) const
```

Комментарий исходника

```
Get sum of the block successors' weights, potentially scaling them to fit
within 32-bits. If scaling is required, sets Scale based on the necessary
adjustment. Any edge weights used with the sum should be divided by Scale.
```

<a id="sym-1919137"></a>

## llvm::MachineBranchProbabilityInfo::isEdgeHot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 63 · prototype

```
bool llvm::MachineBranchProbabilityInfo::isEdgeHot(const MachineBasicBlock * Src,const MachineBasicBlock * Dst) const
```

Комментарий исходника

```
A 'Hot' edge is an edge which probability is >= 80%.
```

<a id="sym-1919138"></a>

## llvm::MachineBranchProbabilityInfo::getHotSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 68 · prototype

```
MachineBasicBlock * llvm::MachineBranchProbabilityInfo::getHotSucc(MachineBasicBlock * MBB) const
```

Комментарий исходника

```
Return a hot successor for the block BB or null if there isn't one.
NB: This routine's complexity is linear on the number of successors.
```

<a id="sym-1919139"></a>

## llvm::MachineBranchProbabilityInfo::getEdgeProbability

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 76 · prototype

```
BranchProbability llvm::MachineBranchProbabilityInfo::getEdgeProbability(const MachineBasicBlock * Src,const MachineBasicBlock * Dst) const
```

Комментарий исходника

```
Return a probability as a fraction between 0 (0% probability) and
1 (100% probability), however the value is never equal to 0, and can be 1
only iff SRC block has only one successor.
NB: This routine's complexity is linear on the number of successors of
Src. Querying sequentially for each successor's probability is a quadratic
query pattern.
```

<a id="sym-1919140"></a>

## llvm::MachineBranchProbabilityInfo::printEdgeProbability

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBranchProbabilityInfo.h, строка 82 · prototype

```
raw_ostream & llvm::MachineBranchProbabilityInfo::printEdgeProbability(raw_ostream & OS,const MachineBasicBlock * Src,const MachineBasicBlock * Dst) const
```

Комментарий исходника

```
Print value between 0 (0% probability) and 1 (100% probability),
however the value is never equal to 0, and can be 1 only iff SRC block
has only one successor.
```

<a id="sym-1919141"></a>

## llvm::MachineConstantPoolValue::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 38 · prototype

```
void llvm::MachineConstantPoolValue::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919142"></a>

## llvm::MachineConstantPoolValue::MachineConstantPoolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 42 · function

```
llvm::MachineConstantPoolValue::MachineConstantPoolValue(Type * ty)
```

AST · строки 42–42

```
42 Инициализирует — : Ty(ty)
42 Пустое тело функции.
```

<a id="sym-1919143"></a>

## llvm::MachineConstantPoolValue::~MachineConstantPoolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 43 · function

```
llvm::MachineConstantPoolValue::~MachineConstantPoolValue()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1919144"></a>

## llvm::MachineConstantPoolValue::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 47 · function

```
Type * llvm::MachineConstantPoolValue::getType() const
```

AST · строки 47–47

```
47 Возвращает Ty
```

<a id="sym-1919145"></a>

## llvm::MachineConstantPoolValue::getRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 54 · prototype

```
unsigned llvm::MachineConstantPoolValue::getRelocationInfo() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919146"></a>

## llvm::MachineConstantPoolValue::getExistingMachineCPValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 56 · prototype

```
int llvm::MachineConstantPoolValue::getExistingMachineCPValue(MachineConstantPool * CP,unsigned Alignment)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919147"></a>

## llvm::MachineConstantPoolValue::addSelectionDAGCSEId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 59 · prototype

```
void llvm::MachineConstantPoolValue::addSelectionDAGCSEId(FoldingSetNodeID & ID)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919148"></a>

## llvm::MachineConstantPoolValue::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 62 · prototype

```
void llvm::MachineConstantPoolValue::print(raw_ostream & O) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919149"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 65 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineConstantPoolValue & V)
```

Границы Ctags · строки 65–69

```
67 Вызывает V.print(OS)
68 Возвращает OS
```

<a id="sym-1919150"></a>

## llvm::MachineConstantPoolEntry::MachineConstantPoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 88 · function

```
llvm::MachineConstantPoolEntry::MachineConstantPoolEntry(const Constant * V,unsigned A)
```

AST · строки 88–91

```
89 Инициализирует — : Alignment(A)
90 Записывает в Val.ConstVal значение V
```

<a id="sym-1919151"></a>

## llvm::MachineConstantPoolEntry::MachineConstantPoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 92 · function

```
llvm::MachineConstantPoolEntry::MachineConstantPoolEntry(MachineConstantPoolValue * V,unsigned A)
```

AST · строки 92–96

```
93 Инициализирует — : Alignment(A)
94 Записывает в Val.MachineCPVal значение V
95 Обновляет Alignment операцией |= с 1U << (sizeof(unsigned)*CHAR_BIT-1)
```

<a id="sym-1919152"></a>

## llvm::MachineConstantPoolEntry::isMachineConstantPoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 101 · function

```
bool llvm::MachineConstantPoolEntry::isMachineConstantPoolEntry() const
```

AST · строки 101–103

```
102 Возвращает (int)Alignment < 0
```

<a id="sym-1919153"></a>

## llvm::MachineConstantPoolEntry::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 105 · function

```
int llvm::MachineConstantPoolEntry::getAlignment() const
```

AST · строки 105–107

```
106 Возвращает Alignment & ~(1 << (sizeof(unsigned)*CHAR_BIT-1))
```

<a id="sym-1919154"></a>

## llvm::MachineConstantPoolEntry::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 109 · prototype

```
Type * llvm::MachineConstantPoolEntry::getType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919155"></a>

## llvm::MachineConstantPoolEntry::getRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 122 · prototype

```
unsigned llvm::MachineConstantPoolEntry::getRelocationInfo() const
```

Комментарий исходника

```
getRelocationInfo - This method classifies the entry according to
whether or not it may generate a relocation entry.  This must be
conservative, so if it might codegen to a relocatable entry, it should say
so.  The return values are:

0: This constant pool entry is guaranteed to never have a relocation
applied to it (because it holds a simple constant like '4').
1: This entry has relocations, but the entries are guaranteed to be
resolvable by the static linker, so the dynamic linker will never see
them.
2: This entry may have arbitrary relocations.
```

<a id="sym-1919156"></a>

## llvm::MachineConstantPoolEntry::getSectionKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 124 · prototype

```
SectionKind llvm::MachineConstantPoolEntry::getSectionKind(const DataLayout * DL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919157"></a>

## llvm::MachineConstantPool::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 144 · function

```
const DataLayout & llvm::MachineConstantPool::getDataLayout() const
```

Границы Ctags · строки 144–144

```
144 Возвращает DL
```

<a id="sym-1919158"></a>

## llvm::MachineConstantPool::MachineConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 148 · function

```
llvm::MachineConstantPool::MachineConstantPool(const DataLayout & DL)
```

AST · строки 148–149

```
149 Инициализирует — : PoolAlignment(1), DL(DL)
149 Пустое тело функции.
```

<a id="sym-1919159"></a>

## llvm::MachineConstantPool::~MachineConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 150 · prototype

```
llvm::MachineConstantPool::~MachineConstantPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919160"></a>

## llvm::MachineConstantPool::getConstantPoolAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 154 · function

```
unsigned llvm::MachineConstantPool::getConstantPoolAlignment() const
```

AST · строки 154–154

```
154 Возвращает PoolAlignment
```

<a id="sym-1919161"></a>

## llvm::MachineConstantPool::getConstantPoolIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 159 · prototype

```
unsigned llvm::MachineConstantPool::getConstantPoolIndex(const Constant * C,unsigned Alignment)
```

Комментарий исходника

```
getConstantPoolIndex - Create a new entry in the constant pool or return
an existing one.  User must specify the minimum required alignment for
the object.
```

<a id="sym-1919162"></a>

## llvm::MachineConstantPool::getConstantPoolIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 160 · prototype

```
unsigned llvm::MachineConstantPool::getConstantPoolIndex(MachineConstantPoolValue * V,unsigned Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919163"></a>

## llvm::MachineConstantPool::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 163 · function

```
bool llvm::MachineConstantPool::isEmpty() const
```

Возвращает результат Constants.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает Constants.empty()
```

<a id="sym-1919164"></a>

## llvm::MachineConstantPool::getConstants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 165 · function

```
const std::vector<MachineConstantPoolEntry> & llvm::MachineConstantPool::getConstants() const
```

Границы Ctags · строки 165–167

```
166 Возвращает Constants
```

<a id="sym-1919165"></a>

## llvm::MachineConstantPool::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 172 · prototype

```
void llvm::MachineConstantPool::print(raw_ostream & OS) const
```

Комментарий исходника

```
print - Used by the MachineFunction printer to print information about
constant pool objects.  Implemented in MachineFunction.cpp
```

<a id="sym-1919166"></a>

## llvm::MachineConstantPool::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineConstantPool.h, строка 175 · prototype

```
void llvm::MachineConstantPool::dump() const
```

Комментарий исходника

```
dump - Call print(cerr) to be called from the debugger.
```

<a id="sym-1919167"></a>

## llvm::MachineDominanceFrontier::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 29 · prototype

```
void llvm::MachineDominanceFrontier::operator =(const MachineDominanceFrontier &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1919168"></a>

## llvm::MachineDominanceFrontier::MachineDominanceFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 30 · prototype

```
llvm::MachineDominanceFrontier::MachineDominanceFrontier(const MachineDominanceFrontier &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1919169"></a>

## llvm::MachineDominanceFrontier::MachineDominanceFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 34 · prototype

```
llvm::MachineDominanceFrontier::MachineDominanceFrontier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919170"></a>

## llvm::MachineDominanceFrontier::getBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 36 · function

```
DominanceFrontierBase<MachineBasicBlock> & llvm::MachineDominanceFrontier::getBase()
```

Границы Ctags · строки 36–38

```
37 Возвращает Base
```

<a id="sym-1919171"></a>

## llvm::MachineDominanceFrontier::getRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 40 · function

```
const std::vector<MachineBasicBlock * > & llvm::MachineDominanceFrontier::getRoots() const
```

Возвращает результат Base.getRoots без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–42

```
41 Возвращает Base.getRoots()
```

<a id="sym-1919172"></a>

## llvm::MachineDominanceFrontier::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 44 · function

```
MachineBasicBlock * llvm::MachineDominanceFrontier::getRoot() const
```

Возвращает результат Base.getRoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает Base.getRoot()
```

<a id="sym-1919173"></a>

## llvm::MachineDominanceFrontier::isPostDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 48 · function

```
bool llvm::MachineDominanceFrontier::isPostDominator() const
```

Возвращает результат Base.isPostDominator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает Base.isPostDominator()
```

<a id="sym-1919174"></a>

## llvm::MachineDominanceFrontier::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 52 · function

```
iterator llvm::MachineDominanceFrontier::begin()
```

Возвращает результат Base.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает Base.begin()
```

<a id="sym-1919175"></a>

## llvm::MachineDominanceFrontier::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 56 · function

```
const_iterator llvm::MachineDominanceFrontier::begin() const
```

Возвращает результат Base.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает Base.begin()
```

<a id="sym-1919176"></a>

## llvm::MachineDominanceFrontier::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 60 · function

```
iterator llvm::MachineDominanceFrontier::end()
```

Возвращает результат Base.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает Base.end()
```

<a id="sym-1919177"></a>

## llvm::MachineDominanceFrontier::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 64 · function

```
const_iterator llvm::MachineDominanceFrontier::end() const
```

Возвращает результат Base.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает Base.end()
```

<a id="sym-1919178"></a>

## llvm::MachineDominanceFrontier::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 68 · function

```
iterator llvm::MachineDominanceFrontier::find(MachineBasicBlock * B)
```

Возвращает результат Base.find с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает Base.find(B)
```

<a id="sym-1919179"></a>

## llvm::MachineDominanceFrontier::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 72 · function

```
const_iterator llvm::MachineDominanceFrontier::find(MachineBasicBlock * B) const
```

Возвращает результат Base.find с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает Base.find(B)
```

<a id="sym-1919180"></a>

## llvm::MachineDominanceFrontier::addBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 76 · function

```
iterator llvm::MachineDominanceFrontier::addBasicBlock(MachineBasicBlock * BB,const DomSetType & frontier)
```

Возвращает результат Base.addBasicBlock с аргументами BB, frontier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает Base.addBasicBlock(BB, frontier)
```

<a id="sym-1919181"></a>

## llvm::MachineDominanceFrontier::removeBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 80 · function

```
void llvm::MachineDominanceFrontier::removeBlock(MachineBasicBlock * BB)
```

Возвращает результат Base.removeBlock с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает Base.removeBlock(BB)
```

<a id="sym-1919182"></a>

## llvm::MachineDominanceFrontier::addToFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 84 · function

```
void llvm::MachineDominanceFrontier::addToFrontier(iterator I,MachineBasicBlock * Node)
```

Возвращает результат Base.addToFrontier с аргументами I, Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает Base.addToFrontier(I, Node)
```

<a id="sym-1919183"></a>

## llvm::MachineDominanceFrontier::removeFromFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 88 · function

```
void llvm::MachineDominanceFrontier::removeFromFrontier(iterator I,MachineBasicBlock * Node)
```

Возвращает результат Base.removeFromFrontier с аргументами I, Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает Base.removeFromFrontier(I, Node)
```

<a id="sym-1919184"></a>

## llvm::MachineDominanceFrontier::compareDomSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 92 · function

```
bool llvm::MachineDominanceFrontier::compareDomSet(DomSetType & DS1,const DomSetType & DS2) const
```

Возвращает результат Base.compareDomSet с аргументами DS1, DS2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает Base.compareDomSet(DS1, DS2)
```

<a id="sym-1919185"></a>

## llvm::MachineDominanceFrontier::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 96 · function

```
bool llvm::MachineDominanceFrontier::compare(DominanceFrontierBase<MachineBasicBlock> & Other) const
```

Возвращает результат Base.compare с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает Base.compare(Other)
```

<a id="sym-1919186"></a>

## llvm::MachineDominanceFrontier::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 100 · prototype

```
bool llvm::MachineDominanceFrontier::runOnMachineFunction(MachineFunction & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919187"></a>

## llvm::MachineDominanceFrontier::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 102 · prototype

```
void llvm::MachineDominanceFrontier::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919188"></a>

## llvm::MachineDominanceFrontier::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominanceFrontier.h, строка 104 · prototype

```
void llvm::MachineDominanceFrontier::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919189"></a>

## llvm::DominatorTreeBase::addRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 28 · function

```
void llvm::DominatorTreeBase::addRoot(MachineBasicBlock * MBB)
```

Передаёт управление this->Roots.push_back с аргументами MBB. Сам вызов записан как отдельная инструкция.

AST · строки 28–30

```
29 Вызывает this->Roots.push_back(MBB)
```

<a id="sym-1919190"></a>

## llvm::MachineDominatorTree::applySplitCriticalEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 67 · prototype

```
void llvm::MachineDominatorTree::applySplitCriticalEdges() const
```

Комментарий исходника

```
\brief Apply all the recorded critical edges to the DT.
This updates the underlying DT information in a way that uses
the fast query path of DT as much as possible.

\post CriticalEdgesToSplit.empty().
```

<a id="sym-1919191"></a>

## llvm::MachineDominatorTree::MachineDominatorTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 73 · prototype

```
llvm::MachineDominatorTree::MachineDominatorTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919192"></a>

## llvm::MachineDominatorTree::getBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 77 · function

```
DominatorTreeBase<MachineBasicBlock> & llvm::MachineDominatorTree::getBase()
```

Границы Ctags · строки 77–80

```
78 Вызывает applySplitCriticalEdges()
79 Возвращает *DT
```

<a id="sym-1919193"></a>

## llvm::MachineDominatorTree::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 82 · prototype

```
void llvm::MachineDominatorTree::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919194"></a>

## llvm::MachineDominatorTree::getRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 88 · function

```
const std::vector<MachineBasicBlock * > & llvm::MachineDominatorTree::getRoots() const
```

Границы Ctags · строки 88–91

```
89 Вызывает applySplitCriticalEdges()
90 Возвращает DT->getRoots()
```

<a id="sym-1919195"></a>

## llvm::MachineDominatorTree::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 93 · function

```
MachineBasicBlock * llvm::MachineDominatorTree::getRoot() const
```

AST · строки 93–96

```
94 Вызывает applySplitCriticalEdges()
95 Возвращает DT->getRoot()
```

<a id="sym-1919196"></a>

## llvm::MachineDominatorTree::getRootNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 98 · function

```
MachineDomTreeNode * llvm::MachineDominatorTree::getRootNode() const
```

AST · строки 98–101

```
99 Вызывает applySplitCriticalEdges()
100 Возвращает DT->getRootNode()
```

<a id="sym-1919197"></a>

## llvm::MachineDominatorTree::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 103 · prototype

```
bool llvm::MachineDominatorTree::runOnMachineFunction(MachineFunction & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919198"></a>

## llvm::MachineDominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 105 · function

```
bool llvm::MachineDominatorTree::dominates(const MachineDomTreeNode * A,const MachineDomTreeNode * B) const
```

AST · строки 105–109

```
107 Вызывает applySplitCriticalEdges()
108 Возвращает DT->dominates(A, B)
```

<a id="sym-1919199"></a>

## llvm::MachineDominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 111 · function

```
bool llvm::MachineDominatorTree::dominates(const MachineBasicBlock * A,const MachineBasicBlock * B) const
```

AST · строки 111–115

```
113 Вызывает applySplitCriticalEdges()
114 Возвращает DT->dominates(A, B)
```

<a id="sym-1919200"></a>

## llvm::MachineDominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 119 · function

```
bool llvm::MachineDominatorTree::dominates(const MachineInstr * A,const MachineInstr * B) const
```

AST · строки 119–136

```
120 Вызывает applySplitCriticalEdges()
121 Объявляет — const MachineBasicBlock *BBA = A->getParent(), *BBB = B->getParent();
122 Если (BBA != BBB)
122   Возвращает DT->dominates(BBA, BBB)
125 Объявляет — MachineBasicBlock::const_iterator I = BBA->begin();
126 Цикл — for (; &*I != A && &*I != B; ++I) /*empty*/
127   Операция — ;
131 Возвращает &*I == A
```

<a id="sym-1919201"></a>

## llvm::MachineDominatorTree::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 138 · function

```
bool llvm::MachineDominatorTree::properlyDominates(const MachineDomTreeNode * A,const MachineDomTreeNode * B) const
```

AST · строки 138–142

```
140 Вызывает applySplitCriticalEdges()
141 Возвращает DT->properlyDominates(A, B)
```

<a id="sym-1919202"></a>

## llvm::MachineDominatorTree::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 144 · function

```
bool llvm::MachineDominatorTree::properlyDominates(const MachineBasicBlock * A,const MachineBasicBlock * B) const
```

AST · строки 144–148

```
146 Вызывает applySplitCriticalEdges()
147 Возвращает DT->properlyDominates(A, B)
```

<a id="sym-1919203"></a>

## llvm::MachineDominatorTree::findNearestCommonDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 152 · function

```
MachineBasicBlock * llvm::MachineDominatorTree::findNearestCommonDominator(MachineBasicBlock * A,MachineBasicBlock * B)
```

AST · строки 152–156

```
154 Вызывает applySplitCriticalEdges()
155 Возвращает DT->findNearestCommonDominator(A, B)
```

<a id="sym-1919204"></a>

## llvm::MachineDominatorTree::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 158 · function

```
MachineDomTreeNode * llvm::MachineDominatorTree::operator [](MachineBasicBlock * BB) const
```

AST · строки 158–161

```
159 Вызывает applySplitCriticalEdges()
160 Возвращает DT->getNode(BB)
```

<a id="sym-1919205"></a>

## llvm::MachineDominatorTree::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 166 · function

```
MachineDomTreeNode * llvm::MachineDominatorTree::getNode(MachineBasicBlock * BB) const
```

AST · строки 166–169

```
167 Вызывает applySplitCriticalEdges()
168 Возвращает DT->getNode(BB)
```

<a id="sym-1919206"></a>

## llvm::MachineDominatorTree::addNewBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 174 · function

```
MachineDomTreeNode * llvm::MachineDominatorTree::addNewBlock(MachineBasicBlock * BB,MachineBasicBlock * DomBB)
```

AST · строки 174–178

```
176 Вызывает applySplitCriticalEdges()
177 Возвращает DT->addNewBlock(BB, DomBB)
```

<a id="sym-1919207"></a>

## llvm::MachineDominatorTree::changeImmediateDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 183 · function

```
void llvm::MachineDominatorTree::changeImmediateDominator(MachineBasicBlock * N,MachineBasicBlock * NewIDom)
```

AST · строки 183–187

```
185 Вызывает applySplitCriticalEdges()
186 Вызывает DT->changeImmediateDominator(N, NewIDom)
```

<a id="sym-1919208"></a>

## llvm::MachineDominatorTree::changeImmediateDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 189 · function

```
void llvm::MachineDominatorTree::changeImmediateDominator(MachineDomTreeNode * N,MachineDomTreeNode * NewIDom)
```

AST · строки 189–193

```
191 Вызывает applySplitCriticalEdges()
192 Вызывает DT->changeImmediateDominator(N, NewIDom)
```

<a id="sym-1919209"></a>

## llvm::MachineDominatorTree::eraseNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 198 · function

```
void llvm::MachineDominatorTree::eraseNode(MachineBasicBlock * BB)
```

AST · строки 198–201

```
199 Вызывает applySplitCriticalEdges()
200 Вызывает DT->eraseNode(BB)
```

<a id="sym-1919210"></a>

## llvm::MachineDominatorTree::splitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 205 · function

```
void llvm::MachineDominatorTree::splitBlock(MachineBasicBlock * NewBB)
```

AST · строки 205–208

```
206 Вызывает applySplitCriticalEdges()
207 Вызывает DT->splitBlock(NewBB)
```

<a id="sym-1919211"></a>

## llvm::MachineDominatorTree::isReachableFromEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 212 · function

```
bool llvm::MachineDominatorTree::isReachableFromEntry(const MachineBasicBlock * A)
```

AST · строки 212–215

```
213 Вызывает applySplitCriticalEdges()
214 Возвращает DT->isReachableFromEntry(A)
```

<a id="sym-1919212"></a>

## llvm::MachineDominatorTree::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 217 · prototype

```
void llvm::MachineDominatorTree::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919213"></a>

## llvm::MachineDominatorTree::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 219 · prototype

```
void llvm::MachineDominatorTree::print(raw_ostream & OS,const Module *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919214"></a>

## llvm::MachineDominatorTree::recordSplitCriticalEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 233 · function

```
void llvm::MachineDominatorTree::recordSplitCriticalEdge(MachineBasicBlock * FromBB,MachineBasicBlock * ToBB,MachineBasicBlock * NewBB)
```

AST · строки 233–241

```
236 Объявляет — bool Inserted = NewBBs.insert(NewBB).second;
237 Операция — (void)Inserted
238 Вызывает assert(Inserted && "A basic block inserted via edge splitting cannot appear twice")
240 Вызывает CriticalEdgesToSplit.push_back({FromBB, ToBB, NewBB})
```

<a id="sym-1919215"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 255 · function

```
NodeType * llvm::GraphTraits::getEntryNode(NodeType * N)
```

AST · строки 255–257

```
256 Возвращает N
```

<a id="sym-1919216"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 258 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает N->begin()
```

<a id="sym-1919217"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 261 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–263

```
262 Возвращает N->end()
```

<a id="sym-1919218"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineDominators.h, строка 268 · function

```
NodeType * llvm::GraphTraits::getEntryNode(MachineDominatorTree * DT)
```

Возвращает результат DT->getRootNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает DT->getRootNode()
```

<a id="sym-1919219"></a>

## llvm::CalleeSavedInfo::CalleeSavedInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 42 · function

```
llvm::CalleeSavedInfo::CalleeSavedInfo(unsigned R,int FI=0)
```

AST · строки 42–43

```
43 Инициализирует — : Reg(R), FrameIdx(FI)
43 Пустое тело функции.
```

<a id="sym-1919220"></a>

## llvm::CalleeSavedInfo::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 46 · function

```
unsigned llvm::CalleeSavedInfo::getReg() const
```

AST · строки 46–46

```
46 Возвращает Reg
```

<a id="sym-1919221"></a>

## llvm::CalleeSavedInfo::getFrameIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 47 · function

```
int llvm::CalleeSavedInfo::getFrameIdx() const
```

AST · строки 47–47

```
47 Возвращает FrameIdx
```

<a id="sym-1919222"></a>

## llvm::CalleeSavedInfo::setFrameIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 48 · function

```
void llvm::CalleeSavedInfo::setFrameIdx(int FI)
```

Выполняет присваивание FrameIdx из FI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в FrameIdx значение FI
```

<a id="sym-1919223"></a>

## llvm::MachineFrameInfo::StackObject::StackObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 118 · function

```
llvm::MachineFrameInfo::StackObject::StackObject(uint64_t Sz,unsigned Al,int64_t SP,bool IM,bool isSS,const AllocaInst * Val,bool A)
```

AST · строки 118–121

```
120 Инициализирует — : SPOffset(SP), Size(Sz), Alignment(Al), isImmutable(IM), isSpillSlot(isSS), Alloca(Val), PreAllocated(false), isAliased(A)
121 Пустое тело функции.
```

<a id="sym-1919224"></a>

## llvm::MachineFrameInfo::MachineFrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 253 · function

```
llvm::MachineFrameInfo::MachineFrameInfo(unsigned StackAlign,bool isStackRealign,bool RealignOpt)
```

AST · строки 253–278

```
255 Инициализирует — : StackAlignment(StackAlign), StackRealignable(isStackRealign), RealignOption(RealignOpt)
257 Записывает в StackSize значение NumFixedObjects = OffsetAdjustment = MaxAlignment = 0
258 Записывает в HasVarSizedObjects значение false
259 Записывает в FrameAddressTaken значение false
260 Записывает в ReturnAddressTaken значение false
261 Записывает в HasStackMap значение false
262 Записывает в HasPatchPoint значение false
263 Записывает в AdjustsStack значение false
264 Записывает в HasCalls значение false
265 Записывает в StackProtectorIdx значение -1
266 Записывает в FunctionContextIdx значение -1
267 Записывает в MaxCallFrameSize значение 0
268 Записывает в CSIValid значение false
269 Записывает в LocalFrameSize значение 0
270 Записывает в LocalFrameMaxAlign значение 0
271 Записывает в UseLocalStackAllocationBlock значение false
272 Записывает в HasOpaqueSPAdjustment значение false
273 Записывает в HasVAStart значение false
274 Записывает в HasMustTailInVarArgFunc значение false
275 Записывает в Save значение nullptr
276 Записывает в Restore значение nullptr
277 Записывает в HasTailCall значение false
```

<a id="sym-1919225"></a>

## llvm::MachineFrameInfo::hasStackObjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 281 · function

```
bool llvm::MachineFrameInfo::hasStackObjects() const
```

AST · строки 281–281

```
281 Возвращает !Objects.empty()
```

<a id="sym-1919226"></a>

## llvm::MachineFrameInfo::hasVarSizedObjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 286 · function

```
bool llvm::MachineFrameInfo::hasVarSizedObjects() const
```

AST · строки 286–286

```
286 Возвращает HasVarSizedObjects
```

<a id="sym-1919227"></a>

## llvm::MachineFrameInfo::getStackProtectorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 289 · function

```
int llvm::MachineFrameInfo::getStackProtectorIndex() const
```

AST · строки 289–289

```
289 Возвращает StackProtectorIdx
```

<a id="sym-1919228"></a>

## llvm::MachineFrameInfo::setStackProtectorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 290 · function

```
void llvm::MachineFrameInfo::setStackProtectorIndex(int I)
```

Выполняет присваивание StackProtectorIdx из I. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–290

```
290 Записывает в StackProtectorIdx значение I
```

<a id="sym-1919229"></a>

## llvm::MachineFrameInfo::getFunctionContextIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 294 · function

```
int llvm::MachineFrameInfo::getFunctionContextIndex() const
```

AST · строки 294–294

```
294 Возвращает FunctionContextIdx
```

<a id="sym-1919230"></a>

## llvm::MachineFrameInfo::setFunctionContextIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 295 · function

```
void llvm::MachineFrameInfo::setFunctionContextIndex(int I)
```

Выполняет присваивание FunctionContextIdx из I. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–295

```
295 Записывает в FunctionContextIdx значение I
```

<a id="sym-1919231"></a>

## llvm::MachineFrameInfo::isFrameAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 300 · function

```
bool llvm::MachineFrameInfo::isFrameAddressTaken() const
```

AST · строки 300–300

```
300 Возвращает FrameAddressTaken
```

<a id="sym-1919232"></a>

## llvm::MachineFrameInfo::setFrameAddressIsTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 301 · function

```
void llvm::MachineFrameInfo::setFrameAddressIsTaken(bool T)
```

Выполняет присваивание FrameAddressTaken из T. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в FrameAddressTaken значение T
```

<a id="sym-1919233"></a>

## llvm::MachineFrameInfo::isReturnAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 306 · function

```
bool llvm::MachineFrameInfo::isReturnAddressTaken() const
```

AST · строки 306–306

```
306 Возвращает ReturnAddressTaken
```

<a id="sym-1919234"></a>

## llvm::MachineFrameInfo::setReturnAddressIsTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 307 · function

```
void llvm::MachineFrameInfo::setReturnAddressIsTaken(bool s)
```

Выполняет присваивание ReturnAddressTaken из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–307

```
307 Записывает в ReturnAddressTaken значение s
```

<a id="sym-1919235"></a>

## llvm::MachineFrameInfo::hasStackMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 312 · function

```
bool llvm::MachineFrameInfo::hasStackMap() const
```

AST · строки 312–312

```
312 Возвращает HasStackMap
```

<a id="sym-1919236"></a>

## llvm::MachineFrameInfo::setHasStackMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 313 · function

```
void llvm::MachineFrameInfo::setHasStackMap(bool s=true)
```

Выполняет присваивание HasStackMap из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–313

```
313 Записывает в HasStackMap значение s
```

<a id="sym-1919237"></a>

## llvm::MachineFrameInfo::hasPatchPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 318 · function

```
bool llvm::MachineFrameInfo::hasPatchPoint() const
```

AST · строки 318–318

```
318 Возвращает HasPatchPoint
```

<a id="sym-1919238"></a>

## llvm::MachineFrameInfo::setHasPatchPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 319 · function

```
void llvm::MachineFrameInfo::setHasPatchPoint(bool s=true)
```

Выполняет присваивание HasPatchPoint из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–319

```
319 Записывает в HasPatchPoint значение s
```

<a id="sym-1919239"></a>

## llvm::MachineFrameInfo::getObjectIndexBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 322 · function

```
int llvm::MachineFrameInfo::getObjectIndexBegin() const
```

AST · строки 322–322

```
322 Возвращает -NumFixedObjects
```

<a id="sym-1919240"></a>

## llvm::MachineFrameInfo::getObjectIndexEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 325 · function

```
int llvm::MachineFrameInfo::getObjectIndexEnd() const
```

AST · строки 325–325

```
325 Возвращает (int)Objects.size()-NumFixedObjects
```

<a id="sym-1919241"></a>

## llvm::MachineFrameInfo::getNumFixedObjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 328 · function

```
unsigned llvm::MachineFrameInfo::getNumFixedObjects() const
```

AST · строки 328–328

```
328 Возвращает NumFixedObjects
```

<a id="sym-1919242"></a>

## llvm::MachineFrameInfo::getNumObjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 331 · function

```
unsigned llvm::MachineFrameInfo::getNumObjects() const
```

Возвращает результат Objects.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает Objects.size()
```

<a id="sym-1919243"></a>

## llvm::MachineFrameInfo::mapLocalFrameObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 334 · function

```
void llvm::MachineFrameInfo::mapLocalFrameObject(int ObjectIndex,int64_t Offset)
```

AST · строки 334–337

```
335 Вызывает LocalFrameObjects.push_back(std::pair<int, int64_t>(ObjectIndex, Offset))
336 Записывает в Objects[ObjectIndex + NumFixedObjects].PreAllocated значение true
```

<a id="sym-1919244"></a>

## llvm::MachineFrameInfo::getLocalFrameObjectMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 340 · function

```
std::pair<int,int64_t> llvm::MachineFrameInfo::getLocalFrameObjectMap(int i)
```

AST · строки 340–344

```
341 Вызывает assert (i >= 0 && (unsigned)i < LocalFrameObjects.size() && "Invalid local object reference!")
343 Возвращает LocalFrameObjects[i]
```

<a id="sym-1919245"></a>

## llvm::MachineFrameInfo::getLocalFrameObjectCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 347 · function

```
int64_t llvm::MachineFrameInfo::getLocalFrameObjectCount()
```

Возвращает результат LocalFrameObjects.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает LocalFrameObjects.size()
```

<a id="sym-1919246"></a>

## llvm::MachineFrameInfo::setLocalFrameSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 350 · function

```
void llvm::MachineFrameInfo::setLocalFrameSize(int64_t sz)
```

Выполняет присваивание LocalFrameSize из sz. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 350–350

```
350 Записывает в LocalFrameSize значение sz
```

<a id="sym-1919247"></a>

## llvm::MachineFrameInfo::getLocalFrameSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 353 · function

```
int64_t llvm::MachineFrameInfo::getLocalFrameSize() const
```

AST · строки 353–353

```
353 Возвращает LocalFrameSize
```

<a id="sym-1919248"></a>

## llvm::MachineFrameInfo::setLocalFrameMaxAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 357 · function

```
void llvm::MachineFrameInfo::setLocalFrameMaxAlign(unsigned Align)
```

Выполняет присваивание LocalFrameMaxAlign из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–357

```
357 Записывает в LocalFrameMaxAlign значение Align
```

<a id="sym-1919249"></a>

## llvm::MachineFrameInfo::getLocalFrameMaxAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 360 · function

```
unsigned llvm::MachineFrameInfo::getLocalFrameMaxAlign() const
```

AST · строки 360–360

```
360 Возвращает LocalFrameMaxAlign
```

<a id="sym-1919250"></a>

## llvm::MachineFrameInfo::getUseLocalStackAllocationBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 364 · function

```
bool llvm::MachineFrameInfo::getUseLocalStackAllocationBlock()
```

AST · строки 364–364

```
364 Возвращает UseLocalStackAllocationBlock
```

<a id="sym-1919251"></a>

## llvm::MachineFrameInfo::setUseLocalStackAllocationBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 369 · function

```
void llvm::MachineFrameInfo::setUseLocalStackAllocationBlock(bool v)
```

Выполняет присваивание UseLocalStackAllocationBlock из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–371

```
370 Записывает в UseLocalStackAllocationBlock значение v
```

<a id="sym-1919252"></a>

## llvm::MachineFrameInfo::isObjectPreAllocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 374 · function

```
bool llvm::MachineFrameInfo::isObjectPreAllocated(int ObjectIdx) const
```

AST · строки 374–378

```
375 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
377 Возвращает Objects[ObjectIdx+NumFixedObjects].PreAllocated
```

<a id="sym-1919253"></a>

## llvm::MachineFrameInfo::getObjectSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 381 · function

```
int64_t llvm::MachineFrameInfo::getObjectSize(int ObjectIdx) const
```

AST · строки 381–385

```
382 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
384 Возвращает Objects[ObjectIdx+NumFixedObjects].Size
```

<a id="sym-1919254"></a>

## llvm::MachineFrameInfo::setObjectSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 388 · function

```
void llvm::MachineFrameInfo::setObjectSize(int ObjectIdx,int64_t Size)
```

AST · строки 388–392

```
389 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
391 Записывает в Objects[ObjectIdx+NumFixedObjects].Size значение Size
```

<a id="sym-1919255"></a>

## llvm::MachineFrameInfo::getObjectAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 395 · function

```
unsigned llvm::MachineFrameInfo::getObjectAlignment(int ObjectIdx) const
```

AST · строки 395–399

```
396 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
398 Возвращает Objects[ObjectIdx+NumFixedObjects].Alignment
```

<a id="sym-1919256"></a>

## llvm::MachineFrameInfo::setObjectAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 402 · function

```
void llvm::MachineFrameInfo::setObjectAlignment(int ObjectIdx,unsigned Align)
```

AST · строки 402–407

```
403 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
405 Записывает в Objects[ObjectIdx+NumFixedObjects].Alignment значение Align
406 Вызывает ensureMaxAlignment(Align)
```

<a id="sym-1919257"></a>

## llvm::MachineFrameInfo::getObjectAllocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 411 · function

```
const AllocaInst * llvm::MachineFrameInfo::getObjectAllocation(int ObjectIdx) const
```

AST · строки 411–415

```
412 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
414 Возвращает Objects[ObjectIdx+NumFixedObjects].Alloca
```

<a id="sym-1919258"></a>

## llvm::MachineFrameInfo::getObjectOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 419 · function

```
int64_t llvm::MachineFrameInfo::getObjectOffset(int ObjectIdx) const
```

AST · строки 419–425

```
420 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
422 Вызывает assert(!isDeadObjectIndex(ObjectIdx) && "Getting frame offset for a dead object?")
424 Возвращает Objects[ObjectIdx+NumFixedObjects].SPOffset
```

<a id="sym-1919259"></a>

## llvm::MachineFrameInfo::setObjectOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 429 · function

```
void llvm::MachineFrameInfo::setObjectOffset(int ObjectIdx,int64_t SPOffset)
```

AST · строки 429–435

```
430 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
432 Вызывает assert(!isDeadObjectIndex(ObjectIdx) && "Setting frame offset for a dead object?")
434 Записывает в Objects[ObjectIdx+NumFixedObjects].SPOffset значение SPOffset
```

<a id="sym-1919260"></a>

## llvm::MachineFrameInfo::getStackSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 440 · function

```
uint64_t llvm::MachineFrameInfo::getStackSize() const
```

AST · строки 440–440

```
440 Возвращает StackSize
```

<a id="sym-1919261"></a>

## llvm::MachineFrameInfo::setStackSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 443 · function

```
void llvm::MachineFrameInfo::setStackSize(uint64_t Size)
```

Выполняет присваивание StackSize из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 443–443

```
443 Записывает в StackSize значение Size
```

<a id="sym-1919262"></a>

## llvm::MachineFrameInfo::estimateStackSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 446 · prototype

```
unsigned llvm::MachineFrameInfo::estimateStackSize(const MachineFunction & MF) const
```

Комментарий исходника

```
Estimate and return the size of the stack frame.
```

<a id="sym-1919263"></a>

## llvm::MachineFrameInfo::getOffsetAdjustment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 449 · function

```
int llvm::MachineFrameInfo::getOffsetAdjustment() const
```

AST · строки 449–449

```
449 Возвращает OffsetAdjustment
```

<a id="sym-1919264"></a>

## llvm::MachineFrameInfo::setOffsetAdjustment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 452 · function

```
void llvm::MachineFrameInfo::setOffsetAdjustment(int Adj)
```

Выполняет присваивание OffsetAdjustment из Adj. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–452

```
452 Записывает в OffsetAdjustment значение Adj
```

<a id="sym-1919265"></a>

## llvm::MachineFrameInfo::getMaxAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 456 · function

```
unsigned llvm::MachineFrameInfo::getMaxAlignment() const
```

AST · строки 456–456

```
456 Возвращает MaxAlignment
```

<a id="sym-1919266"></a>

## llvm::MachineFrameInfo::ensureMaxAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 459 · prototype

```
void llvm::MachineFrameInfo::ensureMaxAlignment(unsigned Align)
```

Комментарий исходника

```
Make sure the function is at least Align bytes aligned.
```

<a id="sym-1919267"></a>

## llvm::MachineFrameInfo::adjustsStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 464 · function

```
bool llvm::MachineFrameInfo::adjustsStack() const
```

AST · строки 464–464

```
464 Возвращает AdjustsStack
```

<a id="sym-1919268"></a>

## llvm::MachineFrameInfo::setAdjustsStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 465 · function

```
void llvm::MachineFrameInfo::setAdjustsStack(bool V)
```

Выполняет присваивание AdjustsStack из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–465

```
465 Записывает в AdjustsStack значение V
```

<a id="sym-1919269"></a>

## llvm::MachineFrameInfo::hasCalls

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 468 · function

```
bool llvm::MachineFrameInfo::hasCalls() const
```

AST · строки 468–468

```
468 Возвращает HasCalls
```

<a id="sym-1919270"></a>

## llvm::MachineFrameInfo::setHasCalls

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 469 · function

```
void llvm::MachineFrameInfo::setHasCalls(bool V)
```

Выполняет присваивание HasCalls из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–469

```
469 Записывает в HasCalls значение V
```

<a id="sym-1919271"></a>

## llvm::MachineFrameInfo::hasOpaqueSPAdjustment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 472 · function

```
bool llvm::MachineFrameInfo::hasOpaqueSPAdjustment() const
```

AST · строки 472–472

```
472 Возвращает HasOpaqueSPAdjustment
```

<a id="sym-1919272"></a>

## llvm::MachineFrameInfo::setHasOpaqueSPAdjustment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 473 · function

```
void llvm::MachineFrameInfo::setHasOpaqueSPAdjustment(bool B)
```

Выполняет присваивание HasOpaqueSPAdjustment из B. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–473

```
473 Записывает в HasOpaqueSPAdjustment значение B
```

<a id="sym-1919273"></a>

## llvm::MachineFrameInfo::hasVAStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 476 · function

```
bool llvm::MachineFrameInfo::hasVAStart() const
```

AST · строки 476–476

```
476 Возвращает HasVAStart
```

<a id="sym-1919274"></a>

## llvm::MachineFrameInfo::setHasVAStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 477 · function

```
void llvm::MachineFrameInfo::setHasVAStart(bool B)
```

Выполняет присваивание HasVAStart из B. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 477–477

```
477 Записывает в HasVAStart значение B
```

<a id="sym-1919275"></a>

## llvm::MachineFrameInfo::hasMustTailInVarArgFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 480 · function

```
bool llvm::MachineFrameInfo::hasMustTailInVarArgFunc() const
```

AST · строки 480–480

```
480 Возвращает HasMustTailInVarArgFunc
```

<a id="sym-1919276"></a>

## llvm::MachineFrameInfo::setHasMustTailInVarArgFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 481 · function

```
void llvm::MachineFrameInfo::setHasMustTailInVarArgFunc(bool B)
```

Выполняет присваивание HasMustTailInVarArgFunc из B. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 481–481

```
481 Записывает в HasMustTailInVarArgFunc значение B
```

<a id="sym-1919277"></a>

## llvm::MachineFrameInfo::hasTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 484 · function

```
bool llvm::MachineFrameInfo::hasTailCall() const
```

AST · строки 484–484

```
484 Возвращает HasTailCall
```

<a id="sym-1919278"></a>

## llvm::MachineFrameInfo::setHasTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 485 · function

```
void llvm::MachineFrameInfo::setHasTailCall()
```

Выполняет присваивание HasTailCall из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 485–485

```
485 Записывает в HasTailCall значение true
```

<a id="sym-1919279"></a>

## llvm::MachineFrameInfo::getMaxCallFrameSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 492 · function

```
unsigned llvm::MachineFrameInfo::getMaxCallFrameSize() const
```

AST · строки 492–492

```
492 Возвращает MaxCallFrameSize
```

<a id="sym-1919280"></a>

## llvm::MachineFrameInfo::setMaxCallFrameSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 493 · function

```
void llvm::MachineFrameInfo::setMaxCallFrameSize(unsigned S)
```

Выполняет присваивание MaxCallFrameSize из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 493–493

```
493 Записывает в MaxCallFrameSize значение S
```

<a id="sym-1919281"></a>

## llvm::MachineFrameInfo::CreateFixedObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 499 · prototype

```
int llvm::MachineFrameInfo::CreateFixedObject(uint64_t Size,int64_t SPOffset,bool Immutable,bool isAliased=false)
```

Комментарий исходника

```
Create a new object at a fixed location on the stack.
All fixed objects should be created before other objects are created for
efficiency. By default, fixed objects are not pointed to by LLVM IR
values. This returns an index with a negative value.
```

<a id="sym-1919282"></a>

## llvm::MachineFrameInfo::CreateFixedSpillStackObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 504 · prototype

```
int llvm::MachineFrameInfo::CreateFixedSpillStackObject(uint64_t Size,int64_t SPOffset)
```

Комментарий исходника

```
Create a spill slot at a fixed location on the stack.
Returns an index with a negative value.
```

<a id="sym-1919283"></a>

## llvm::MachineFrameInfo::isFixedObjectIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 507 · function

```
bool llvm::MachineFrameInfo::isFixedObjectIndex(int ObjectIdx) const
```

AST · строки 507–509

```
508 Возвращает ObjectIdx < 0 && (ObjectIdx >= -(int)NumFixedObjects)
```

<a id="sym-1919284"></a>

## llvm::MachineFrameInfo::isAliasedObjectIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 513 · function

```
bool llvm::MachineFrameInfo::isAliasedObjectIndex(int ObjectIdx) const
```

AST · строки 513–517

```
514 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
516 Возвращает Objects[ObjectIdx+NumFixedObjects].isAliased
```

<a id="sym-1919285"></a>

## llvm::MachineFrameInfo::isImmutableObjectIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 521 · function

```
bool llvm::MachineFrameInfo::isImmutableObjectIndex(int ObjectIdx) const
```

AST · строки 521–528

```
523 Если (HasTailCall)
524   Возвращает false
525 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
527 Возвращает Objects[ObjectIdx+NumFixedObjects].isImmutable
```

<a id="sym-1919286"></a>

## llvm::MachineFrameInfo::isSpillSlotObjectIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 531 · function

```
bool llvm::MachineFrameInfo::isSpillSlotObjectIndex(int ObjectIdx) const
```

AST · строки 531–535

```
532 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
534 Возвращает Objects[ObjectIdx+NumFixedObjects].isSpillSlot
```

<a id="sym-1919287"></a>

## llvm::MachineFrameInfo::isDeadObjectIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 538 · function

```
bool llvm::MachineFrameInfo::isDeadObjectIndex(int ObjectIdx) const
```

AST · строки 538–542

```
539 Вызывает assert(unsigned(ObjectIdx+NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
541 Возвращает Objects[ObjectIdx+NumFixedObjects].Size == ~0ULL
```

<a id="sym-1919288"></a>

## llvm::MachineFrameInfo::isVariableSizedObjectIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 546 · function

```
bool llvm::MachineFrameInfo::isVariableSizedObjectIndex(int ObjectIdx) const
```

AST · строки 546–550

```
547 Вызывает assert(unsigned(ObjectIdx + NumFixedObjects) < Objects.size() && "Invalid Object Idx!")
549 Возвращает Objects[ObjectIdx + NumFixedObjects].Size == 0
```

<a id="sym-1919289"></a>

## llvm::MachineFrameInfo::CreateStackObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 554 · prototype

```
int llvm::MachineFrameInfo::CreateStackObject(uint64_t Size,unsigned Alignment,bool isSS,const AllocaInst * Alloca=nullptr)
```

Комментарий исходника

```
Create a new statically sized stack object, returning
a nonnegative identifier to represent it.
```

<a id="sym-1919290"></a>

## llvm::MachineFrameInfo::CreateSpillStackObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 559 · prototype

```
int llvm::MachineFrameInfo::CreateSpillStackObject(uint64_t Size,unsigned Alignment)
```

Комментарий исходника

```
Create a new statically sized stack object that represents a spill slot,
returning a nonnegative identifier to represent it.
```

<a id="sym-1919291"></a>

## llvm::MachineFrameInfo::RemoveStackObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 562 · function

```
void llvm::MachineFrameInfo::RemoveStackObject(int ObjectIdx)
```

AST · строки 562–565

```
564 Записывает в Objects[ObjectIdx+NumFixedObjects].Size значение ~0ULL
```

<a id="sym-1919292"></a>

## llvm::MachineFrameInfo::CreateVariableSizedObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 570 · prototype

```
int llvm::MachineFrameInfo::CreateVariableSizedObject(unsigned Alignment,const AllocaInst * Alloca)
```

Комментарий исходника

```
Notify the MachineFrameInfo object that a variable sized object has been
created.  This must be created whenever a variable sized object is
created, whether or not the index returned is actually used.
```

<a id="sym-1919293"></a>

## llvm::MachineFrameInfo::getCalleeSavedInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 573 · function

```
const std::vector<CalleeSavedInfo> & llvm::MachineFrameInfo::getCalleeSavedInfo() const
```

Границы Ctags · строки 573–575

```
574 Возвращает CSInfo
```

<a id="sym-1919294"></a>

## llvm::MachineFrameInfo::setCalleeSavedInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 579 · function

```
void llvm::MachineFrameInfo::setCalleeSavedInfo(const std::vector<CalleeSavedInfo> & CSI)
```

Выполняет присваивание CSInfo из CSI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 579–581

```
580 Записывает в CSInfo значение CSI
```

<a id="sym-1919295"></a>

## llvm::MachineFrameInfo::isCalleeSavedInfoValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 584 · function

```
bool llvm::MachineFrameInfo::isCalleeSavedInfoValid() const
```

AST · строки 584–584

```
584 Возвращает CSIValid
```

<a id="sym-1919296"></a>

## llvm::MachineFrameInfo::setCalleeSavedInfoValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 586 · function

```
void llvm::MachineFrameInfo::setCalleeSavedInfoValid(bool v)
```

Выполняет присваивание CSIValid из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 586–586

```
586 Записывает в CSIValid значение v
```

<a id="sym-1919297"></a>

## llvm::MachineFrameInfo::getSavePoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 588 · function

```
MachineBasicBlock * llvm::MachineFrameInfo::getSavePoint() const
```

AST · строки 588–588

```
588 Возвращает Save
```

<a id="sym-1919298"></a>

## llvm::MachineFrameInfo::setSavePoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 589 · function

```
void llvm::MachineFrameInfo::setSavePoint(MachineBasicBlock * NewSave)
```

Выполняет присваивание Save из NewSave. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 589–589

```
589 Записывает в Save значение NewSave
```

<a id="sym-1919299"></a>

## llvm::MachineFrameInfo::getRestorePoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 590 · function

```
MachineBasicBlock * llvm::MachineFrameInfo::getRestorePoint() const
```

AST · строки 590–590

```
590 Возвращает Restore
```

<a id="sym-1919300"></a>

## llvm::MachineFrameInfo::setRestorePoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 591 · function

```
void llvm::MachineFrameInfo::setRestorePoint(MachineBasicBlock * NewRestore)
```

Выполняет присваивание Restore из NewRestore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 591–591

```
591 Записывает в Restore значение NewRestore
```

<a id="sym-1919301"></a>

## llvm::MachineFrameInfo::getPristineRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 601 · prototype

```
BitVector llvm::MachineFrameInfo::getPristineRegs(const MachineFunction & MF) const
```

Комментарий исходника

```
Return a set of physical registers that are pristine.

Pristine registers hold a value that is useless to the current function,
but that must be preserved - they are callee saved registers that are not
saved.

Before the PrologueEpilogueInserter has placed the CSR spill code, this
method always returns an empty set.
```

<a id="sym-1919302"></a>

## llvm::MachineFrameInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 605 · prototype

```
void llvm::MachineFrameInfo::print(const MachineFunction & MF,raw_ostream & OS) const
```

Комментарий исходника

```
Used by the MachineFunction printer to print information about
stack objects. Implemented in MachineFunction.cpp.
```

<a id="sym-1919303"></a>

## llvm::MachineFrameInfo::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFrameInfo.h, строка 608 · prototype

```
void llvm::MachineFrameInfo::dump(const MachineFunction & MF) const
```

Комментарий исходника

```
dump - Print the function to stderr.
```

<a id="sym-1919304"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 51 · function

```
MachineBasicBlock * llvm::ilist_traits::createSentinel() const
```

AST · строки 51–53

```
52 Возвращает static_cast<MachineBasicBlock*>(&Sentinel)
```

<a id="sym-1919305"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 54 · function

```
void llvm::ilist_traits::destroySentinel(MachineBasicBlock *) const
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1919306"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 56 · function

```
MachineBasicBlock * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает createSentinel()
```

<a id="sym-1919307"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 57 · function

```
MachineBasicBlock * llvm::ilist_traits::ensureHead(MachineBasicBlock *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает createSentinel()
```

<a id="sym-1919308"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 60 · function

```
void llvm::ilist_traits::noteHead(MachineBasicBlock *,MachineBasicBlock *)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1919309"></a>

## llvm::ilist_traits::addNodeToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 62 · prototype

```
void llvm::ilist_traits::addNodeToList(MachineBasicBlock * MBB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919310"></a>

## llvm::ilist_traits::removeNodeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 63 · prototype

```
void llvm::ilist_traits::removeNodeFromList(MachineBasicBlock * MBB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919311"></a>

## llvm::ilist_traits::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 64 · prototype

```
void llvm::ilist_traits::deleteNode(MachineBasicBlock * MBB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919312"></a>

## llvm::ilist_traits::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 66 · prototype

```
void llvm::ilist_traits::createNode(const MachineBasicBlock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919313"></a>

## llvm::MachineFunctionInfo::~MachineFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 74 · prototype

```
llvm::MachineFunctionInfo::~MachineFunctionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919314"></a>

## llvm::MachineFunctionInfo::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 81 · function

```
Ty * llvm::MachineFunctionInfo::create(BumpPtrAllocator & Allocator,MachineFunction & MF)
```

AST · строки 81–83

```
82 Возвращает new (Allocator.Allocate<Ty>()) Ty(MF)
```

<a id="sym-1919315"></a>

## llvm::MachineFunction::MachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 148 · prototype

```
llvm::MachineFunction::MachineFunction(const MachineFunction &)
```

Явное объявление · строки 148–148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1919316"></a>

## llvm::MachineFunction::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 149 · prototype

```
void llvm::MachineFunction::operator =(const MachineFunction &)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1919317"></a>

## llvm::MachineFunction::MachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 151 · prototype

```
llvm::MachineFunction::MachineFunction(const Function * Fn,const TargetMachine & TM,unsigned FunctionNum,MachineModuleInfo & MMI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919318"></a>

## llvm::MachineFunction::~MachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 153 · prototype

```
llvm::MachineFunction::~MachineFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919319"></a>

## llvm::MachineFunction::getMMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 155 · function

```
MachineModuleInfo & llvm::MachineFunction::getMMI() const
```

Границы Ctags · строки 155–155

```
155 Возвращает MMI
```

<a id="sym-1919320"></a>

## llvm::MachineFunction::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 156 · function

```
MCContext & llvm::MachineFunction::getContext() const
```

Границы Ctags · строки 156–156

```
156 Возвращает Ctx
```

<a id="sym-1919321"></a>

## llvm::MachineFunction::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 159 · prototype

```
const DataLayout & llvm::MachineFunction::getDataLayout() const
```

Комментарий исходника

```
Return the DataLayout attached to the Module associated to this MF.
```

<a id="sym-1919322"></a>

## llvm::MachineFunction::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 163 · function

```
const Function * llvm::MachineFunction::getFunction() const
```

AST · строки 163–163

```
163 Возвращает Fn
```

<a id="sym-1919323"></a>

## llvm::MachineFunction::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 167 · prototype

```
StringRef llvm::MachineFunction::getName() const
```

Комментарий исходника

```
getName - Return the name of the corresponding LLVM function.
```

<a id="sym-1919324"></a>

## llvm::MachineFunction::getFunctionNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 171 · function

```
unsigned llvm::MachineFunction::getFunctionNumber() const
```

AST · строки 171–171

```
171 Возвращает FunctionNumber
```

<a id="sym-1919325"></a>

## llvm::MachineFunction::getTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 175 · function

```
const TargetMachine & llvm::MachineFunction::getTarget() const
```

Границы Ctags · строки 175–175

```
175 Возвращает Target
```

<a id="sym-1919326"></a>

## llvm::MachineFunction::getSubtarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 179 · function

```
const TargetSubtargetInfo & llvm::MachineFunction::getSubtarget() const
```

Границы Ctags · строки 179–179

```
179 Возвращает *STI
```

<a id="sym-1919327"></a>

## llvm::MachineFunction::setSubtarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 180 · function

```
void llvm::MachineFunction::setSubtarget(const TargetSubtargetInfo * ST)
```

Выполняет присваивание STI из ST. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в STI значение ST
```

<a id="sym-1919328"></a>

## llvm::MachineFunction::getSubtarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 185 · function

```
const STC & llvm::MachineFunction::getSubtarget() const
```

Границы Ctags · строки 185–187

```
186 Возвращает *static_cast<const STC *>(STI)
```

<a id="sym-1919329"></a>

## llvm::MachineFunction::getRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 191 · function

```
MachineRegisterInfo & llvm::MachineFunction::getRegInfo()
```

Границы Ctags · строки 191–191

```
191 Возвращает *RegInfo
```

<a id="sym-1919330"></a>

## llvm::MachineFunction::getRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 192 · function

```
const MachineRegisterInfo & llvm::MachineFunction::getRegInfo() const
```

Границы Ctags · строки 192–192

```
192 Возвращает *RegInfo
```

<a id="sym-1919331"></a>

## llvm::MachineFunction::getFrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 198 · function

```
MachineFrameInfo * llvm::MachineFunction::getFrameInfo()
```

AST · строки 198–198

```
198 Возвращает FrameInfo
```

<a id="sym-1919332"></a>

## llvm::MachineFunction::getFrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 199 · function

```
const MachineFrameInfo * llvm::MachineFunction::getFrameInfo() const
```

AST · строки 199–199

```
199 Возвращает FrameInfo
```

<a id="sym-1919333"></a>

## llvm::MachineFunction::getJumpTableInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 205 · function

```
const MachineJumpTableInfo * llvm::MachineFunction::getJumpTableInfo() const
```

AST · строки 205–205

```
205 Возвращает JumpTableInfo
```

<a id="sym-1919334"></a>

## llvm::MachineFunction::getJumpTableInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 206 · function

```
MachineJumpTableInfo * llvm::MachineFunction::getJumpTableInfo()
```

AST · строки 206–206

```
206 Возвращает JumpTableInfo
```

<a id="sym-1919335"></a>

## llvm::MachineFunction::getOrCreateJumpTableInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 210 · prototype

```
MachineJumpTableInfo * llvm::MachineFunction::getOrCreateJumpTableInfo(unsigned JTEntryKind)
```

Комментарий исходника

```
getOrCreateJumpTableInfo - Get the JumpTableInfo for this function, if it
does already exist, allocate one.
```

<a id="sym-1919336"></a>

## llvm::MachineFunction::getConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 216 · function

```
MachineConstantPool * llvm::MachineFunction::getConstantPool()
```

AST · строки 216–216

```
216 Возвращает ConstantPool
```

<a id="sym-1919337"></a>

## llvm::MachineFunction::getConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 217 · function

```
const MachineConstantPool * llvm::MachineFunction::getConstantPool() const
```

AST · строки 217–217

```
217 Возвращает ConstantPool
```

<a id="sym-1919338"></a>

## llvm::MachineFunction::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 221 · function

```
unsigned llvm::MachineFunction::getAlignment() const
```

AST · строки 221–221

```
221 Возвращает Alignment
```

<a id="sym-1919339"></a>

## llvm::MachineFunction::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 225 · function

```
void llvm::MachineFunction::setAlignment(unsigned A)
```

Выполняет присваивание Alignment из A. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–225

```
225 Записывает в Alignment значение A
```

<a id="sym-1919340"></a>

## llvm::MachineFunction::ensureAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 228 · function

```
void llvm::MachineFunction::ensureAlignment(unsigned A)
```

AST · строки 228–230

```
229 Если (Alignment < A)
229   Записывает в Alignment значение A
```

<a id="sym-1919341"></a>

## llvm::MachineFunction::exposesReturnsTwice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 235 · function

```
bool llvm::MachineFunction::exposesReturnsTwice() const
```

AST · строки 235–237

```
236 Возвращает ExposesReturnsTwice
```

<a id="sym-1919342"></a>

## llvm::MachineFunction::setExposesReturnsTwice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 241 · function

```
void llvm::MachineFunction::setExposesReturnsTwice(bool B)
```

Выполняет присваивание ExposesReturnsTwice из B. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 241–243

```
242 Записывает в ExposesReturnsTwice значение B
```

<a id="sym-1919343"></a>

## llvm::MachineFunction::hasInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 246 · function

```
bool llvm::MachineFunction::hasInlineAsm() const
```

AST · строки 246–248

```
247 Возвращает HasInlineAsm
```

<a id="sym-1919344"></a>

## llvm::MachineFunction::setHasInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 251 · function

```
void llvm::MachineFunction::setHasInlineAsm(bool B)
```

Выполняет присваивание HasInlineAsm из B. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–253

```
252 Записывает в HasInlineAsm значение B
```

<a id="sym-1919345"></a>

## llvm::MachineFunction::getInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 259 · function

```
Ty * llvm::MachineFunction::getInfo()
```

AST · строки 259–263

```
260 Если (!MFInfo)
261   Записывает в MFInfo значение Ty::template create<Ty>(Allocator, *this)
262 Возвращает static_cast<Ty*>(MFInfo)
```

<a id="sym-1919346"></a>

## llvm::MachineFunction::getInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 266 · function

```
const Ty * llvm::MachineFunction::getInfo() const
```

AST · строки 266–268

```
267 Возвращает const_cast<MachineFunction*>(this)->getInfo<Ty>()
```

<a id="sym-1919347"></a>

## llvm::MachineFunction::getBlockNumbered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 275 · function

```
MachineBasicBlock * llvm::MachineFunction::getBlockNumbered(unsigned N) const
```

AST · строки 275–279

```
276 Вызывает assert(N < MBBNumbering.size() && "Illegal block number")
277 Вызывает assert(MBBNumbering[N] && "Block was removed from the machine function!")
278 Возвращает MBBNumbering[N]
```

<a id="sym-1919348"></a>

## llvm::MachineFunction::shouldSplitStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 282 · prototype

```
bool llvm::MachineFunction::shouldSplitStack()
```

Комментарий исходника

```
Should we be emitting segmented stack stuff for the function
```

<a id="sym-1919349"></a>

## llvm::MachineFunction::getNumBlockIDs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 286 · function

```
unsigned llvm::MachineFunction::getNumBlockIDs() const
```

AST · строки 286–286

```
286 Возвращает (unsigned)MBBNumbering.size()
```

<a id="sym-1919350"></a>

## llvm::MachineFunction::RenumberBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 293 · prototype

```
void llvm::MachineFunction::RenumberBlocks(MachineBasicBlock * MBBFrom=nullptr)
```

Комментарий исходника

```
RenumberBlocks - This discards all of the MachineBasicBlock numbers and
recomputes them.  This guarantees that the MBB numbers are sequential,
dense, and match the ordering of the blocks within the function.  If a
specific MachineBasicBlock is specified, only that block and those after
it are renumbered.
```

<a id="sym-1919351"></a>

## llvm::MachineFunction::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 298 · prototype

```
void llvm::MachineFunction::print(raw_ostream & OS,SlotIndexes * =nullptr) const
```

Комментарий исходника

```
print - Print out the MachineFunction in a format suitable for debugging
to the specified stream.
```

<a id="sym-1919352"></a>

## llvm::MachineFunction::viewCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 306 · prototype

```
void llvm::MachineFunction::viewCFG() const
```

Комментарий исходника

```
viewCFG - This function is meant for use from the debugger.  You can just
say 'call F->viewCFG()' and a ghostview window should pop up from the
program, displaying the CFG of the current function with the code for each
basic block inside.  This depends on there being a 'dot' and 'gv' program
in your path.
```

<a id="sym-1919353"></a>

## llvm::MachineFunction::viewCFGOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 313 · prototype

```
void llvm::MachineFunction::viewCFGOnly() const
```

Комментарий исходника

```
viewCFGOnly - This function is meant for use from the debugger.  It works
just like viewCFG, but it does not include the contents of basic blocks
into the nodes, just the label.  If you are only interested in the CFG
this can make the graph smaller.
```

<a id="sym-1919354"></a>

## llvm::MachineFunction::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 317 · prototype

```
void llvm::MachineFunction::dump() const
```

Комментарий исходника

```
dump - Print the current MachineFunction to cerr, useful for debugger use.
```

<a id="sym-1919355"></a>

## llvm::MachineFunction::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 321 · prototype

```
void llvm::MachineFunction::verify(Pass * p=nullptr,const char * Banner=nullptr) const
```

Комментарий исходника

```
verify - Run the current MachineFunction through the machine code
verifier, useful for debugger use.
```

<a id="sym-1919356"></a>

## llvm::MachineFunction::addLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 331 · prototype

```
unsigned llvm::MachineFunction::addLiveIn(unsigned PReg,const TargetRegisterClass * RC)
```

Комментарий исходника

```
addLiveIn - Add the specified physical register as a live-in value and
create a corresponding virtual register for it.
```

<a id="sym-1919357"></a>

## llvm::MachineFunction::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 336 · function

```
iterator llvm::MachineFunction::begin()
```

Возвращает результат BasicBlocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает BasicBlocks.begin()
```

<a id="sym-1919358"></a>

## llvm::MachineFunction::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 337 · function

```
const_iterator llvm::MachineFunction::begin() const
```

Возвращает результат BasicBlocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает BasicBlocks.begin()
```

<a id="sym-1919359"></a>

## llvm::MachineFunction::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 338 · function

```
iterator llvm::MachineFunction::end()
```

Возвращает результат BasicBlocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–338

```
338 Возвращает BasicBlocks.end()
```

<a id="sym-1919360"></a>

## llvm::MachineFunction::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 339 · function

```
const_iterator llvm::MachineFunction::end() const
```

Возвращает результат BasicBlocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает BasicBlocks.end()
```

<a id="sym-1919361"></a>

## llvm::MachineFunction::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 341 · function

```
reverse_iterator llvm::MachineFunction::rbegin()
```

Возвращает результат BasicBlocks.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает BasicBlocks.rbegin()
```

<a id="sym-1919362"></a>

## llvm::MachineFunction::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 342 · function

```
const_reverse_iterator llvm::MachineFunction::rbegin() const
```

Возвращает результат BasicBlocks.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает BasicBlocks.rbegin()
```

<a id="sym-1919363"></a>

## llvm::MachineFunction::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 343 · function

```
reverse_iterator llvm::MachineFunction::rend()
```

Возвращает результат BasicBlocks.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает BasicBlocks.rend()
```

<a id="sym-1919364"></a>

## llvm::MachineFunction::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 344 · function

```
const_reverse_iterator llvm::MachineFunction::rend() const
```

Возвращает результат BasicBlocks.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает BasicBlocks.rend()
```

<a id="sym-1919365"></a>

## llvm::MachineFunction::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 346 · function

```
unsigned llvm::MachineFunction::size() const
```

AST · строки 346–346

```
346 Возвращает (unsigned)BasicBlocks.size()
```

<a id="sym-1919366"></a>

## llvm::MachineFunction::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 347 · function

```
bool llvm::MachineFunction::empty() const
```

Возвращает результат BasicBlocks.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает BasicBlocks.empty()
```

<a id="sym-1919367"></a>

## llvm::MachineFunction::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 348 · function

```
const MachineBasicBlock & llvm::MachineFunction::front() const
```

Возвращает результат BasicBlocks.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 348–348

```
348 Возвращает BasicBlocks.front()
```

<a id="sym-1919368"></a>

## llvm::MachineFunction::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 349 · function

```
MachineBasicBlock & llvm::MachineFunction::front()
```

Возвращает результат BasicBlocks.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 349–349

```
349 Возвращает BasicBlocks.front()
```

<a id="sym-1919369"></a>

## llvm::MachineFunction::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 350 · function

```
const MachineBasicBlock & llvm::MachineFunction::back() const
```

Возвращает результат BasicBlocks.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 350–350

```
350 Возвращает BasicBlocks.back()
```

<a id="sym-1919370"></a>

## llvm::MachineFunction::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 351 · function

```
MachineBasicBlock & llvm::MachineFunction::back()
```

Возвращает результат BasicBlocks.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–351

```
351 Возвращает BasicBlocks.back()
```

<a id="sym-1919371"></a>

## llvm::MachineFunction::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 353 · function

```
void llvm::MachineFunction::push_back(MachineBasicBlock * MBB)
```

AST · строки 353–353

```
353 Вызывает BasicBlocks.push_back (MBB)
```

<a id="sym-1919372"></a>

## llvm::MachineFunction::push_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 354 · function

```
void llvm::MachineFunction::push_front(MachineBasicBlock * MBB)
```

Передаёт управление BasicBlocks.push_front с аргументами MBB. Сам вызов записан как отдельная инструкция.

AST · строки 354–354

```
354 Вызывает BasicBlocks.push_front(MBB)
```

<a id="sym-1919373"></a>

## llvm::MachineFunction::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 355 · function

```
void llvm::MachineFunction::insert(iterator MBBI,MachineBasicBlock * MBB)
```

Передаёт управление BasicBlocks.insert с аргументами MBBI, MBB. Сам вызов записан как отдельная инструкция.

AST · строки 355–357

```
356 Вызывает BasicBlocks.insert(MBBI, MBB)
```

<a id="sym-1919374"></a>

## llvm::MachineFunction::splice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 358 · function

```
void llvm::MachineFunction::splice(iterator InsertPt,iterator MBBI)
```

Передаёт управление BasicBlocks.splice с аргументами InsertPt, BasicBlocks, MBBI. Сам вызов записан как отдельная инструкция.

AST · строки 358–360

```
359 Вызывает BasicBlocks.splice(InsertPt, BasicBlocks, MBBI)
```

<a id="sym-1919375"></a>

## llvm::MachineFunction::splice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 361 · function

```
void llvm::MachineFunction::splice(iterator InsertPt,iterator MBBI,iterator MBBE)
```

Передаёт управление BasicBlocks.splice с аргументами InsertPt, BasicBlocks, MBBI, MBBE. Сам вызов записан как отдельная инструкция.

AST · строки 361–363

```
362 Вызывает BasicBlocks.splice(InsertPt, BasicBlocks, MBBI, MBBE)
```

<a id="sym-1919376"></a>

## llvm::MachineFunction::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 365 · function

```
void llvm::MachineFunction::remove(iterator MBBI)
```

Передаёт управление BasicBlocks.remove с аргументами MBBI. Сам вызов записан как отдельная инструкция.

AST · строки 365–367

```
366 Вызывает BasicBlocks.remove(MBBI)
```

<a id="sym-1919377"></a>

## llvm::MachineFunction::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 368 · function

```
void llvm::MachineFunction::erase(iterator MBBI)
```

Передаёт управление BasicBlocks.erase с аргументами MBBI. Сам вызов записан как отдельная инструкция.

AST · строки 368–370

```
369 Вызывает BasicBlocks.erase(MBBI)
```

<a id="sym-1919378"></a>

## llvm::MachineFunction::addToMBBNumbering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 379 · function

```
unsigned llvm::MachineFunction::addToMBBNumbering(MachineBasicBlock * MBB)
```

AST · строки 379–382

```
380 Вызывает MBBNumbering.push_back(MBB)
381 Возвращает (unsigned)MBBNumbering.size()-1
```

<a id="sym-1919379"></a>

## llvm::MachineFunction::removeFromMBBNumbering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 387 · function

```
void llvm::MachineFunction::removeFromMBBNumbering(unsigned N)
```

AST · строки 387–390

```
388 Вызывает assert(N < MBBNumbering.size() && "Illegal basic block #")
389 Записывает в MBBNumbering[N] значение nullptr
```

<a id="sym-1919380"></a>

## llvm::MachineFunction::CreateMachineInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 395 · prototype

```
MachineInstr * llvm::MachineFunction::CreateMachineInstr(const MCInstrDesc & MCID,DebugLoc DL,bool NoImp=false)
```

Комментарий исходника

```
CreateMachineInstr - Allocate a new MachineInstr. Use this instead
of `new MachineInstr'.
```

<a id="sym-1919381"></a>

## llvm::MachineFunction::CloneMachineInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 405 · prototype

```
MachineInstr * llvm::MachineFunction::CloneMachineInstr(const MachineInstr * Orig)
```

Комментарий исходника

```
CloneMachineInstr - Create a new MachineInstr which is a copy of the
'Orig' instruction, identical in all ways except the instruction
has no parent, prev, or next.

See also TargetInstrInfo::duplicate() for target-specific fixes to cloned
instructions.
```

<a id="sym-1919382"></a>

## llvm::MachineFunction::DeleteMachineInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 409 · prototype

```
void llvm::MachineFunction::DeleteMachineInstr(MachineInstr * MI)
```

Комментарий исходника

```
DeleteMachineInstr - Delete the given MachineInstr.
```

<a id="sym-1919383"></a>

## llvm::MachineFunction::CreateMachineBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 414 · prototype

```
MachineBasicBlock * llvm::MachineFunction::CreateMachineBasicBlock(const BasicBlock * bb=nullptr)
```

Комментарий исходника

```
CreateMachineBasicBlock - Allocate a new MachineBasicBlock. Use this
instead of `new MachineBasicBlock'.
```

<a id="sym-1919384"></a>

## llvm::MachineFunction::DeleteMachineBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 418 · prototype

```
void llvm::MachineFunction::DeleteMachineBasicBlock(MachineBasicBlock * MBB)
```

Комментарий исходника

```
DeleteMachineBasicBlock - Delete the given MachineBasicBlock.
```

<a id="sym-1919385"></a>

## llvm::MachineFunction::getMachineMemOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 423 · prototype

```
MachineMemOperand * llvm::MachineFunction::getMachineMemOperand(MachinePointerInfo PtrInfo,unsigned f,uint64_t s,unsigned base_alignment,const AAMDNodes & AAInfo=AAMDNodes (),const MDNode * Ranges=nullptr)
```

Комментарий исходника

```
getMachineMemOperand - Allocate a new MachineMemOperand.
MachineMemOperands are owned by the MachineFunction and need not be
explicitly deallocated.
```

<a id="sym-1919386"></a>

## llvm::MachineFunction::getMachineMemOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 433 · prototype

```
MachineMemOperand * llvm::MachineFunction::getMachineMemOperand(const MachineMemOperand * MMO,int64_t Offset,uint64_t Size)
```

Комментарий исходника

```
getMachineMemOperand - Allocate a new MachineMemOperand by copying
an existing one, adjusting by an offset and using the given size.
MachineMemOperands are owned by the MachineFunction and need not be
explicitly deallocated.
```

<a id="sym-1919387"></a>

## llvm::MachineFunction::allocateOperandArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 440 · function

```
MachineOperand * llvm::MachineFunction::allocateOperandArray(OperandCapacity Cap)
```

Возвращает результат OperandRecycler.allocate с аргументами Cap, Allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–442

```
441 Возвращает OperandRecycler.allocate(Cap, Allocator)
```

<a id="sym-1919388"></a>

## llvm::MachineFunction::deallocateOperandArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 447 · function

```
void llvm::MachineFunction::deallocateOperandArray(OperandCapacity Cap,MachineOperand * Array)
```

Передаёт управление OperandRecycler.deallocate с аргументами Cap, Array. Сам вызов записан как отдельная инструкция.

AST · строки 447–449

```
448 Вызывает OperandRecycler.deallocate(Cap, Array)
```

<a id="sym-1919389"></a>

## llvm::MachineFunction::allocateRegisterMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 452 · function

```
uint32_t * llvm::MachineFunction::allocateRegisterMask(unsigned NumRegister)
```

AST · строки 452–458

```
453 Объявляет — unsigned Size = (NumRegister + 31) / 32;
454 Объявляет — uint32_t *Mask = Allocator.Allocate<uint32_t>(Size);
455 Цикл — for (unsigned i = 0; i != Size; ++i)
456   Записывает в Mask[i] значение 0
457 Возвращает Mask
```

<a id="sym-1919390"></a>

## llvm::MachineFunction::allocateMemRefsArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 462 · prototype

```
MachineInstr::mmo_iterator llvm::MachineFunction::allocateMemRefsArray(unsigned long Num)
```

Комментарий исходника

```
allocateMemRefsArray - Allocate an array to hold MachineMemOperand
pointers.  This array is owned by the MachineFunction.
```

<a id="sym-1919391"></a>

## llvm::MachineFunction::extractLoadMemRefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 468 · prototype

```
std::pair<MachineInstr::mmo_iterator,MachineInstr::mmo_iterator> llvm::MachineFunction::extractLoadMemRefs(MachineInstr::mmo_iterator Begin,MachineInstr::mmo_iterator End)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919392"></a>

## llvm::MachineFunction::extractStoreMemRefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 475 · prototype

```
std::pair<MachineInstr::mmo_iterator,MachineInstr::mmo_iterator> llvm::MachineFunction::extractStoreMemRefs(MachineInstr::mmo_iterator Begin,MachineInstr::mmo_iterator End)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919393"></a>

## llvm::MachineFunction::getJTISymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 485 · prototype

```
MCSymbol * llvm::MachineFunction::getJTISymbol(unsigned JTI,MCContext & Ctx,bool isLinkerPrivate=false) const
```

Комментарий исходника

```
getJTISymbol - Return the MCSymbol for the specified non-empty jump table.
If isLinkerPrivate is specified, an 'l' label is returned, otherwise a
normal 'L' label is returned.
```

<a id="sym-1919394"></a>

## llvm::MachineFunction::getPICBaseSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 490 · prototype

```
MCSymbol * llvm::MachineFunction::getPICBaseSymbol() const
```

Комментарий исходника

```
getPICBaseSymbol - Return a function-local symbol to represent the PIC
base.
```

<a id="sym-1919395"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 504 · function

```
NodeType * llvm::GraphTraits::getEntryNode(MachineFunction * F)
```

AST · строки 504–506

```
505 Возвращает &F->front()
```

<a id="sym-1919396"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 510 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(MachineFunction * F)
```

Возвращает результат F->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–510

```
510 Возвращает F->begin()
```

<a id="sym-1919397"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 511 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(MachineFunction * F)
```

Возвращает результат F->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–511

```
511 Возвращает F->end()
```

<a id="sym-1919398"></a>

## llvm::GraphTraits::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 512 · function

```
unsigned llvm::GraphTraits::size(MachineFunction * F)
```

Возвращает результат F->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–512

```
512 Возвращает F->size()
```

<a id="sym-1919399"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 516 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const MachineFunction * F)
```

AST · строки 516–518

```
517 Возвращает &F->front()
```

<a id="sym-1919400"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 522 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(const MachineFunction * F)
```

Возвращает результат F->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–524

```
523 Возвращает F->begin()
```

<a id="sym-1919401"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 525 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(const MachineFunction * F)
```

Возвращает результат F->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–527

```
526 Возвращает F->end()
```

<a id="sym-1919402"></a>

## llvm::GraphTraits::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 528 · function

```
unsigned llvm::GraphTraits::size(const MachineFunction * F)
```

Возвращает результат F->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–530

```
529 Возвращает F->size()
```

<a id="sym-1919403"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 541 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<MachineFunction * > G)
```

AST · строки 541–543

```
542 Возвращает &G.Graph->front()
```

<a id="sym-1919404"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunction.h, строка 547 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<const MachineFunction * > G)
```

AST · строки 547–549

```
548 Возвращает &G.Graph->front()
```

<a id="sym-1919405"></a>

## llvm::MachineFunctionAnalysis::MachineFunctionAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionAnalysis.h, строка 36 · prototype

```
llvm::MachineFunctionAnalysis::MachineFunctionAnalysis(const TargetMachine & tm,MachineFunctionInitializer * MFInitializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919406"></a>

## llvm::MachineFunctionAnalysis::getMF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionAnalysis.h, строка 40 · function

```
MachineFunction & llvm::MachineFunctionAnalysis::getMF() const
```

Границы Ctags · строки 40–40

```
40 Возвращает *MF
```

<a id="sym-1919407"></a>

## llvm::MachineFunctionAnalysis::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionAnalysis.h, строка 42 · function

```
const char * llvm::MachineFunctionAnalysis::getPassName() const
```

AST · строки 42–44

```
43 Возвращает "Machine Function Analysis"
```

<a id="sym-1919408"></a>

## llvm::MachineFunctionAnalysis::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionAnalysis.h, строка 47 · prototype

```
bool llvm::MachineFunctionAnalysis::doInitialization(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919409"></a>

## llvm::MachineFunctionAnalysis::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionAnalysis.h, строка 48 · prototype

```
bool llvm::MachineFunctionAnalysis::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919410"></a>

## llvm::MachineFunctionAnalysis::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionAnalysis.h, строка 49 · prototype

```
void llvm::MachineFunctionAnalysis::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919411"></a>

## llvm::MachineFunctionAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionAnalysis.h, строка 50 · prototype

```
void llvm::MachineFunctionAnalysis::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919412"></a>

## llvm::MachineFunctionInitializer::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionInitializer.h, строка 25 · prototype

```
void llvm::MachineFunctionInitializer::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919413"></a>

## llvm::MachineFunctionInitializer::~MachineFunctionInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionInitializer.h, строка 28 · function

```
llvm::MachineFunctionInitializer::~MachineFunctionInitializer()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1919414"></a>

## llvm::MachineFunctionInitializer::initializeMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionInitializer.h, строка 33 · prototype

```
bool llvm::MachineFunctionInitializer::initializeMachineFunction(MachineFunction & MF)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919415"></a>

## llvm::MachineFunctionPass::MachineFunctionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionPass.h, строка 34 · function

```
llvm::MachineFunctionPass::MachineFunctionPass(char & ID)
```

AST · строки 34–34

```
34 Инициализирует — : FunctionPass(ID)
34 Пустое тело функции.
```

<a id="sym-1919416"></a>

## llvm::MachineFunctionPass::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionPass.h, строка 39 · prototype

```
bool llvm::MachineFunctionPass::runOnMachineFunction(MachineFunction & MF)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919417"></a>

## llvm::MachineFunctionPass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionPass.h, строка 47 · prototype

```
void llvm::MachineFunctionPass::getAnalysisUsage(AnalysisUsage & AU) const
```

Комментарий исходника

```
getAnalysisUsage - Subclasses that override getAnalysisUsage
must call this.

For MachineFunctionPasses, calling AU.preservesCFG() indicates that
the pass does not modify the MachineBasicBlock CFG.
```

<a id="sym-1919418"></a>

## llvm::MachineFunctionPass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionPass.h, строка 51 · prototype

```
Pass * llvm::MachineFunctionPass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Комментарий исходника

```
createPrinterPass - Get a machine function printer pass.
```

<a id="sym-1919419"></a>

## llvm::MachineFunctionPass::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineFunctionPass.h, строка 54 · prototype

```
bool llvm::MachineFunctionPass::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919420"></a>

## llvm::MachineInstr::MachineInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 96 · prototype

```
llvm::MachineInstr::MachineInstr(const MachineInstr &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1919421"></a>

## llvm::MachineInstr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 97 · prototype

```
void llvm::MachineInstr::operator =(const MachineInstr &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1919422"></a>

## llvm::MachineInstr::~MachineInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 99 · prototype

```
llvm::MachineInstr::~MachineInstr()
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1919423"></a>

## llvm::MachineInstr::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 104 · function

```
void llvm::MachineInstr::setParent(MachineBasicBlock * P)
```

Выполняет присваивание Parent из P. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в Parent значение P
```

<a id="sym-1919424"></a>

## llvm::MachineInstr::MachineInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 108 · prototype

```
llvm::MachineInstr::MachineInstr(MachineFunction &,const MachineInstr &)
```

Комментарий исходника

```
This constructor creates a copy of the given
MachineInstr in the given MachineFunction.
```

<a id="sym-1919425"></a>

## llvm::MachineInstr::MachineInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 113 · prototype

```
llvm::MachineInstr::MachineInstr(MachineFunction &,const MCInstrDesc & MCID,DebugLoc dl,bool NoImp=false)
```

Комментарий исходника

```
This constructor create a MachineInstr and add the implicit operands.
It reserves space for number of operands specified by
MCInstrDesc.  An explicit DebugLoc is supplied.
```

<a id="sym-1919426"></a>

## llvm::MachineInstr::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 120 · function

```
const MachineBasicBlock * llvm::MachineInstr::getParent() const
```

AST · строки 120–120

```
120 Возвращает Parent
```

<a id="sym-1919427"></a>

## llvm::MachineInstr::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 121 · function

```
MachineBasicBlock * llvm::MachineInstr::getParent()
```

AST · строки 121–121

```
121 Возвращает Parent
```

<a id="sym-1919428"></a>

## llvm::MachineInstr::getAsmPrinterFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 124 · function

```
uint8_t llvm::MachineInstr::getAsmPrinterFlags() const
```

AST · строки 124–124

```
124 Возвращает AsmPrinterFlags
```

<a id="sym-1919429"></a>

## llvm::MachineInstr::clearAsmPrinterFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 127 · function

```
void llvm::MachineInstr::clearAsmPrinterFlags()
```

Выполняет присваивание AsmPrinterFlags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в AsmPrinterFlags значение 0
```

<a id="sym-1919430"></a>

## llvm::MachineInstr::getAsmPrinterFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 130 · function

```
bool llvm::MachineInstr::getAsmPrinterFlag(CommentFlag Flag) const
```

AST · строки 130–132

```
131 Возвращает AsmPrinterFlags & Flag
```

<a id="sym-1919431"></a>

## llvm::MachineInstr::setAsmPrinterFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 135 · function

```
void llvm::MachineInstr::setAsmPrinterFlag(CommentFlag Flag)
```

AST · строки 135–137

```
136 Обновляет AsmPrinterFlags операцией |= с (uint8_t)Flag
```

<a id="sym-1919432"></a>

## llvm::MachineInstr::clearAsmPrinterFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 140 · function

```
void llvm::MachineInstr::clearAsmPrinterFlag(CommentFlag Flag)
```

AST · строки 140–142

```
141 Обновляет AsmPrinterFlags операцией &= с ~Flag
```

<a id="sym-1919433"></a>

## llvm::MachineInstr::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 145 · function

```
uint8_t llvm::MachineInstr::getFlags() const
```

AST · строки 145–147

```
146 Возвращает Flags
```

<a id="sym-1919434"></a>

## llvm::MachineInstr::getFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 150 · function

```
bool llvm::MachineInstr::getFlag(MIFlag Flag) const
```

AST · строки 150–152

```
151 Возвращает Flags & Flag
```

<a id="sym-1919435"></a>

## llvm::MachineInstr::setFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 155 · function

```
void llvm::MachineInstr::setFlag(MIFlag Flag)
```

AST · строки 155–157

```
156 Обновляет Flags операцией |= с (uint8_t)Flag
```

<a id="sym-1919436"></a>

## llvm::MachineInstr::setFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 159 · function

```
void llvm::MachineInstr::setFlags(unsigned flags)
```

AST · строки 159–163

```
161 Объявляет — unsigned Mask = BundledPred | BundledSucc;
162 Записывает в Flags значение (Flags & Mask) | (flags & ~Mask)
```

<a id="sym-1919437"></a>

## llvm::MachineInstr::clearFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 166 · function

```
void llvm::MachineInstr::clearFlag(MIFlag Flag)
```

AST · строки 166–168

```
167 Обновляет Flags операцией &= с ~((uint8_t)Flag)
```

<a id="sym-1919438"></a>

## llvm::MachineInstr::isInsideBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 205 · function

```
bool llvm::MachineInstr::isInsideBundle() const
```

Возвращает результат getFlag с аргументами BundledPred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает getFlag(BundledPred)
```

<a id="sym-1919439"></a>

## llvm::MachineInstr::isBundled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 211 · function

```
bool llvm::MachineInstr::isBundled() const
```

AST · строки 211–213

```
212 Возвращает isBundledWithPred() || isBundledWithSucc()
```

<a id="sym-1919440"></a>

## llvm::MachineInstr::isBundledWithPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 217 · function

```
bool llvm::MachineInstr::isBundledWithPred() const
```

Возвращает результат getFlag с аргументами BundledPred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает getFlag(BundledPred)
```

<a id="sym-1919441"></a>

## llvm::MachineInstr::isBundledWithSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 221 · function

```
bool llvm::MachineInstr::isBundledWithSucc() const
```

Возвращает результат getFlag с аргументами BundledSucc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает getFlag(BundledSucc)
```

<a id="sym-1919442"></a>

## llvm::MachineInstr::bundleWithPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 225 · prototype

```
void llvm::MachineInstr::bundleWithPred()
```

Комментарий исходника

```
Bundle this instruction with its predecessor. This can be an unbundled
instruction, or it can be the first instruction in a bundle.
```

<a id="sym-1919443"></a>

## llvm::MachineInstr::bundleWithSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 229 · prototype

```
void llvm::MachineInstr::bundleWithSucc()
```

Комментарий исходника

```
Bundle this instruction with its successor. This can be an unbundled
instruction, or it can be the last instruction in a bundle.
```

<a id="sym-1919444"></a>

## llvm::MachineInstr::unbundleFromPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 232 · prototype

```
void llvm::MachineInstr::unbundleFromPred()
```

Комментарий исходника

```
Break bundle above this instruction.
```

<a id="sym-1919445"></a>

## llvm::MachineInstr::unbundleFromSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 235 · prototype

```
void llvm::MachineInstr::unbundleFromSucc()
```

Комментарий исходника

```
Break bundle below this instruction.
```

<a id="sym-1919446"></a>

## llvm::MachineInstr::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 238 · function

```
const DebugLoc & llvm::MachineInstr::getDebugLoc() const
```

Границы Ctags · строки 238–238

```
238 Возвращает debugLoc
```

<a id="sym-1919447"></a>

## llvm::MachineInstr::getDebugVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 242 · function

```
const DILocalVariable * llvm::MachineInstr::getDebugVariable() const
```

AST · строки 242–245

```
243 Вызывает assert(isDebugValue() && "not a DBG_VALUE")
244 Возвращает cast<DILocalVariable>(getOperand(2).getMetadata())
```

<a id="sym-1919448"></a>

## llvm::MachineInstr::getDebugExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 249 · function

```
const DIExpression * llvm::MachineInstr::getDebugExpression() const
```

AST · строки 249–252

```
250 Вызывает assert(isDebugValue() && "not a DBG_VALUE")
251 Возвращает cast<DIExpression>(getOperand(3).getMetadata())
```

<a id="sym-1919449"></a>

## llvm::MachineInstr::emitError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 261 · prototype

```
void llvm::MachineInstr::emitError(StringRef Msg) const
```

Комментарий исходника

```
Emit an error referring to the source location of this instruction.
This should only be used for inline assembly that is somehow
impossible to compile. Other errors should have been handled much
earlier.

If this method returns, the caller should try to recover from the error.
```

<a id="sym-1919450"></a>

## llvm::MachineInstr::getDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 264 · function

```
const MCInstrDesc & llvm::MachineInstr::getDesc() const
```

Границы Ctags · строки 264–264

```
264 Возвращает *MCID
```

<a id="sym-1919451"></a>

## llvm::MachineInstr::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 267 · function

```
unsigned llvm::MachineInstr::getOpcode() const
```

AST · строки 267–267

```
267 Возвращает MCID->Opcode
```

<a id="sym-1919452"></a>

## llvm::MachineInstr::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 271 · function

```
unsigned llvm::MachineInstr::getNumOperands() const
```

AST · строки 271–271

```
271 Возвращает NumOperands
```

<a id="sym-1919453"></a>

## llvm::MachineInstr::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 273 · function

```
const MachineOperand & llvm::MachineInstr::getOperand(unsigned i) const
```

Границы Ctags · строки 273–276

```
274 Вызывает assert(i < getNumOperands() && "getOperand() out of range!")
275 Возвращает Operands[i]
```

<a id="sym-1919454"></a>

## llvm::MachineInstr::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 277 · function

```
MachineOperand & llvm::MachineInstr::getOperand(unsigned i)
```

Границы Ctags · строки 277–280

```
278 Вызывает assert(i < getNumOperands() && "getOperand() out of range!")
279 Возвращает Operands[i]
```

<a id="sym-1919455"></a>

## llvm::MachineInstr::getNumExplicitOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 283 · prototype

```
unsigned llvm::MachineInstr::getNumExplicitOperands() const
```

Комментарий исходника

```
Returns the number of non-implicit operands.
```

<a id="sym-1919456"></a>

## llvm::MachineInstr::operands_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 289 · function

```
mop_iterator llvm::MachineInstr::operands_begin()
```

AST · строки 289–289

```
289 Возвращает Operands
```

<a id="sym-1919457"></a>

## llvm::MachineInstr::operands_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 290 · function

```
mop_iterator llvm::MachineInstr::operands_end()
```

AST · строки 290–290

```
290 Возвращает Operands + NumOperands
```

<a id="sym-1919458"></a>

## llvm::MachineInstr::operands_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 292 · function

```
const_mop_iterator llvm::MachineInstr::operands_begin() const
```

AST · строки 292–292

```
292 Возвращает Operands
```

<a id="sym-1919459"></a>

## llvm::MachineInstr::operands_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 293 · function

```
const_mop_iterator llvm::MachineInstr::operands_end() const
```

AST · строки 293–293

```
293 Возвращает Operands + NumOperands
```

<a id="sym-1919460"></a>

## llvm::MachineInstr::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 295 · function

```
iterator_range<mop_iterator> llvm::MachineInstr::operands()
```

AST · строки 295–297

```
296 Возвращает iterator_range<mop_iterator>(operands_begin(), operands_end())
```

<a id="sym-1919461"></a>

## llvm::MachineInstr::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 298 · function

```
iterator_range<const_mop_iterator> llvm::MachineInstr::operands() const
```

AST · строки 298–300

```
299 Возвращает iterator_range<const_mop_iterator>(operands_begin(), operands_end())
```

<a id="sym-1919462"></a>

## llvm::MachineInstr::explicit_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 301 · function

```
iterator_range<mop_iterator> llvm::MachineInstr::explicit_operands()
```

AST · строки 301–304

```
302 Возвращает iterator_range<mop_iterator>( operands_begin(), operands_begin() + getNumExplicitOperands())
```

<a id="sym-1919463"></a>

## llvm::MachineInstr::explicit_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 305 · function

```
iterator_range<const_mop_iterator> llvm::MachineInstr::explicit_operands() const
```

AST · строки 305–308

```
306 Возвращает iterator_range<const_mop_iterator>( operands_begin(), operands_begin() + getNumExplicitOperands())
```

<a id="sym-1919464"></a>

## llvm::MachineInstr::implicit_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 309 · function

```
iterator_range<mop_iterator> llvm::MachineInstr::implicit_operands()
```

AST · строки 309–312

```
310 Возвращает iterator_range<mop_iterator>(explicit_operands().end(), operands_end())
```

<a id="sym-1919465"></a>

## llvm::MachineInstr::implicit_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 313 · function

```
iterator_range<const_mop_iterator> llvm::MachineInstr::implicit_operands() const
```

AST · строки 313–316

```
314 Возвращает iterator_range<const_mop_iterator>(explicit_operands().end(), operands_end())
```

<a id="sym-1919466"></a>

## llvm::MachineInstr::defs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 317 · function

```
iterator_range<mop_iterator> llvm::MachineInstr::defs()
```

AST · строки 317–320

```
318 Возвращает iterator_range<mop_iterator>( operands_begin(), operands_begin() + getDesc().getNumDefs())
```

<a id="sym-1919467"></a>

## llvm::MachineInstr::defs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 321 · function

```
iterator_range<const_mop_iterator> llvm::MachineInstr::defs() const
```

AST · строки 321–324

```
322 Возвращает iterator_range<const_mop_iterator>( operands_begin(), operands_begin() + getDesc().getNumDefs())
```

<a id="sym-1919468"></a>

## llvm::MachineInstr::uses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 325 · function

```
iterator_range<mop_iterator> llvm::MachineInstr::uses()
```

AST · строки 325–328

```
326 Возвращает iterator_range<mop_iterator>( operands_begin() + getDesc().getNumDefs(), operands_end())
```

<a id="sym-1919469"></a>

## llvm::MachineInstr::uses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 329 · function

```
iterator_range<const_mop_iterator> llvm::MachineInstr::uses() const
```

AST · строки 329–332

```
330 Возвращает iterator_range<const_mop_iterator>( operands_begin() + getDesc().getNumDefs(), operands_end())
```

<a id="sym-1919470"></a>

## llvm::MachineInstr::getOperandNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 335 · function

```
unsigned llvm::MachineInstr::getOperandNo(const_mop_iterator I) const
```

AST · строки 335–337

```
336 Возвращает I - operands_begin()
```

<a id="sym-1919471"></a>

## llvm::MachineInstr::memoperands_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 340 · function

```
mmo_iterator llvm::MachineInstr::memoperands_begin() const
```

AST · строки 340–340

```
340 Возвращает MemRefs
```

<a id="sym-1919472"></a>

## llvm::MachineInstr::memoperands_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 341 · function

```
mmo_iterator llvm::MachineInstr::memoperands_end() const
```

AST · строки 341–341

```
341 Возвращает MemRefs + NumMemRefs
```

<a id="sym-1919473"></a>

## llvm::MachineInstr::memoperands_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 342 · function

```
bool llvm::MachineInstr::memoperands_empty() const
```

Результат определяет оператор == для левого операнда NumMemRefs и правого операнда 0.

AST · строки 342–342

```
342 Возвращает NumMemRefs == 0
```

<a id="sym-1919474"></a>

## llvm::MachineInstr::memoperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 344 · function

```
iterator_range<mmo_iterator> llvm::MachineInstr::memoperands()
```

AST · строки 344–346

```
345 Возвращает iterator_range<mmo_iterator>(memoperands_begin(), memoperands_end())
```

<a id="sym-1919475"></a>

## llvm::MachineInstr::memoperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 347 · function

```
iterator_range<mmo_iterator> llvm::MachineInstr::memoperands() const
```

AST · строки 347–349

```
348 Возвращает iterator_range<mmo_iterator>(memoperands_begin(), memoperands_end())
```

<a id="sym-1919476"></a>

## llvm::MachineInstr::hasOneMemOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 352 · function

```
bool llvm::MachineInstr::hasOneMemOperand() const
```

Результат определяет оператор == для левого операнда NumMemRefs и правого операнда 1.

AST · строки 352–354

```
353 Возвращает NumMemRefs == 1
```

<a id="sym-1919477"></a>

## llvm::MachineInstr::hasProperty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 370 · function

```
bool llvm::MachineInstr::hasProperty(unsigned MCFlag,QueryType Type=AnyInBundle) const
```

AST · строки 370–377

```
372 Если (Type == IgnoreBundle || !isBundled() || isBundledWithPred())
373   Возвращает getDesc().getFlags() & (1 << MCFlag)
376 Возвращает hasPropertyInBundle(1 << MCFlag, Type)
```

<a id="sym-1919478"></a>

## llvm::MachineInstr::isVariadic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 383 · function

```
bool llvm::MachineInstr::isVariadic(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Variadic, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–385

```
384 Возвращает hasProperty(MCID::Variadic, Type)
```

<a id="sym-1919479"></a>

## llvm::MachineInstr::hasOptionalDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 389 · function

```
bool llvm::MachineInstr::hasOptionalDef(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::HasOptionalDef, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–391

```
390 Возвращает hasProperty(MCID::HasOptionalDef, Type)
```

<a id="sym-1919480"></a>

## llvm::MachineInstr::isPseudo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 395 · function

```
bool llvm::MachineInstr::isPseudo(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Pseudo, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–397

```
396 Возвращает hasProperty(MCID::Pseudo, Type)
```

<a id="sym-1919481"></a>

## llvm::MachineInstr::isReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 399 · function

```
bool llvm::MachineInstr::isReturn(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Return, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–401

```
400 Возвращает hasProperty(MCID::Return, Type)
```

<a id="sym-1919482"></a>

## llvm::MachineInstr::isCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 403 · function

```
bool llvm::MachineInstr::isCall(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Call, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–405

```
404 Возвращает hasProperty(MCID::Call, Type)
```

<a id="sym-1919483"></a>

## llvm::MachineInstr::isBarrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 410 · function

```
bool llvm::MachineInstr::isBarrier(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Barrier, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–412

```
411 Возвращает hasProperty(MCID::Barrier, Type)
```

<a id="sym-1919484"></a>

## llvm::MachineInstr::isTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 419 · function

```
bool llvm::MachineInstr::isTerminator(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Terminator, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–421

```
420 Возвращает hasProperty(MCID::Terminator, Type)
```

<a id="sym-1919485"></a>

## llvm::MachineInstr::isBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 427 · function

```
bool llvm::MachineInstr::isBranch(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Branch, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–429

```
428 Возвращает hasProperty(MCID::Branch, Type)
```

<a id="sym-1919486"></a>

## llvm::MachineInstr::isIndirectBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 433 · function

```
bool llvm::MachineInstr::isIndirectBranch(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::IndirectBranch, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–435

```
434 Возвращает hasProperty(MCID::IndirectBranch, Type)
```

<a id="sym-1919487"></a>

## llvm::MachineInstr::isConditionalBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 441 · function

```
bool llvm::MachineInstr::isConditionalBranch(QueryType Type=AnyInBundle) const
```

AST · строки 441–443

```
442 Возвращает isBranch(Type) && !isBarrier(Type) && !isIndirectBranch(Type)
```

<a id="sym-1919488"></a>

## llvm::MachineInstr::isUnconditionalBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 449 · function

```
bool llvm::MachineInstr::isUnconditionalBranch(QueryType Type=AnyInBundle) const
```

AST · строки 449–451

```
450 Возвращает isBranch(Type) && isBarrier(Type) && !isIndirectBranch(Type)
```

<a id="sym-1919489"></a>

## llvm::MachineInstr::isPredicable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 457 · function

```
bool llvm::MachineInstr::isPredicable(QueryType Type=AllInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Predicable, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–461

```
460 Возвращает hasProperty(MCID::Predicable, Type)
```

<a id="sym-1919490"></a>

## llvm::MachineInstr::isCompare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 464 · function

```
bool llvm::MachineInstr::isCompare(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Compare, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–466

```
465 Возвращает hasProperty(MCID::Compare, Type)
```

<a id="sym-1919491"></a>

## llvm::MachineInstr::isMoveImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 470 · function

```
bool llvm::MachineInstr::isMoveImmediate(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::MoveImm, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–472

```
471 Возвращает hasProperty(MCID::MoveImm, Type)
```

<a id="sym-1919492"></a>

## llvm::MachineInstr::isBitcast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 475 · function

```
bool llvm::MachineInstr::isBitcast(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Bitcast, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–477

```
476 Возвращает hasProperty(MCID::Bitcast, Type)
```

<a id="sym-1919493"></a>

## llvm::MachineInstr::isSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 480 · function

```
bool llvm::MachineInstr::isSelect(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Select, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–482

```
481 Возвращает hasProperty(MCID::Select, Type)
```

<a id="sym-1919494"></a>

## llvm::MachineInstr::isNotDuplicable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 487 · function

```
bool llvm::MachineInstr::isNotDuplicable(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::NotDuplicable, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–489

```
488 Возвращает hasProperty(MCID::NotDuplicable, Type)
```

<a id="sym-1919495"></a>

## llvm::MachineInstr::isConvergent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 494 · function

```
bool llvm::MachineInstr::isConvergent(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Convergent, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–496

```
495 Возвращает hasProperty(MCID::Convergent, Type)
```

<a id="sym-1919496"></a>

## llvm::MachineInstr::hasDelaySlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 500 · function

```
bool llvm::MachineInstr::hasDelaySlot(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::DelaySlot, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–502

```
501 Возвращает hasProperty(MCID::DelaySlot, Type)
```

<a id="sym-1919497"></a>

## llvm::MachineInstr::canFoldAsLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 512 · function

```
bool llvm::MachineInstr::canFoldAsLoad(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::FoldableAsLoad, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–514

```
513 Возвращает hasProperty(MCID::FoldableAsLoad, Type)
```

<a id="sym-1919498"></a>

## llvm::MachineInstr::isRegSequenceLike

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 526 · function

```
bool llvm::MachineInstr::isRegSequenceLike(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::RegSequence, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–528

```
527 Возвращает hasProperty(MCID::RegSequence, Type)
```

<a id="sym-1919499"></a>

## llvm::MachineInstr::isExtractSubregLike

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 541 · function

```
bool llvm::MachineInstr::isExtractSubregLike(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::ExtractSubreg, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–543

```
542 Возвращает hasProperty(MCID::ExtractSubreg, Type)
```

<a id="sym-1919500"></a>

## llvm::MachineInstr::isInsertSubregLike

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 555 · function

```
bool llvm::MachineInstr::isInsertSubregLike(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::InsertSubreg, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–557

```
556 Возвращает hasProperty(MCID::InsertSubreg, Type)
```

<a id="sym-1919501"></a>

## llvm::MachineInstr::mayLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 566 · function

```
bool llvm::MachineInstr::mayLoad(QueryType Type=AnyInBundle) const
```

AST · строки 566–573

```
567 Если (isInlineAsm())
568   Объявляет — unsigned ExtraInfo = getOperand(InlineAsm::MIOp_ExtraInfo).getImm();
569   Если (ExtraInfo & InlineAsm::Extra_MayLoad)
570     Возвращает true
572 Возвращает hasProperty(MCID::MayLoad, Type)
```

<a id="sym-1919502"></a>

## llvm::MachineInstr::mayStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 579 · function

```
bool llvm::MachineInstr::mayStore(QueryType Type=AnyInBundle) const
```

AST · строки 579–586

```
580 Если (isInlineAsm())
581   Объявляет — unsigned ExtraInfo = getOperand(InlineAsm::MIOp_ExtraInfo).getImm();
582   Если (ExtraInfo & InlineAsm::Extra_MayStore)
583     Возвращает true
585 Возвращает hasProperty(MCID::MayStore, Type)
```

<a id="sym-1919503"></a>

## llvm::MachineInstr::mayLoadOrStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 589 · function

```
bool llvm::MachineInstr::mayLoadOrStore(QueryType Type=AnyInBundle) const
```

AST · строки 589–591

```
590 Возвращает mayLoad(Type) || mayStore(Type)
```

<a id="sym-1919504"></a>

## llvm::MachineInstr::isCommutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 607 · function

```
bool llvm::MachineInstr::isCommutable(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Commutable, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–609

```
608 Возвращает hasProperty(MCID::Commutable, Type)
```

<a id="sym-1919505"></a>

## llvm::MachineInstr::isConvertibleTo3Addr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 625 · function

```
bool llvm::MachineInstr::isConvertibleTo3Addr(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::ConvertibleTo3Addr, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–627

```
626 Возвращает hasProperty(MCID::ConvertibleTo3Addr, Type)
```

<a id="sym-1919506"></a>

## llvm::MachineInstr::usesCustomInsertionHook

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 637 · function

```
bool llvm::MachineInstr::usesCustomInsertionHook(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::UsesCustomInserter, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–639

```
638 Возвращает hasProperty(MCID::UsesCustomInserter, Type)
```

<a id="sym-1919507"></a>

## llvm::MachineInstr::hasPostISelHook

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 645 · function

```
bool llvm::MachineInstr::hasPostISelHook(QueryType Type=IgnoreBundle) const
```

Возвращает результат hasProperty с аргументами MCID::HasPostISelHook, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–647

```
646 Возвращает hasProperty(MCID::HasPostISelHook, Type)
```

<a id="sym-1919508"></a>

## llvm::MachineInstr::isRematerializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 653 · function

```
bool llvm::MachineInstr::isRematerializable(QueryType Type=AllInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::Rematerializable, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–657

```
656 Возвращает hasProperty(MCID::Rematerializable, Type)
```

<a id="sym-1919509"></a>

## llvm::MachineInstr::isAsCheapAsAMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 665 · function

```
bool llvm::MachineInstr::isAsCheapAsAMove(QueryType Type=AllInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::CheapAsAMove, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает hasProperty(MCID::CheapAsAMove, Type)
```

<a id="sym-1919510"></a>

## llvm::MachineInstr::hasExtraSrcRegAllocReq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 676 · function

```
bool llvm::MachineInstr::hasExtraSrcRegAllocReq(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::ExtraSrcRegAllocReq, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–678

```
677 Возвращает hasProperty(MCID::ExtraSrcRegAllocReq, Type)
```

<a id="sym-1919511"></a>

## llvm::MachineInstr::hasExtraDefRegAllocReq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 686 · function

```
bool llvm::MachineInstr::hasExtraDefRegAllocReq(QueryType Type=AnyInBundle) const
```

Возвращает результат hasProperty с аргументами MCID::ExtraDefRegAllocReq, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–688

```
687 Возвращает hasProperty(MCID::ExtraDefRegAllocReq, Type)
```

<a id="sym-1919512"></a>

## llvm::MachineInstr::isIdenticalTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 700 · prototype

```
bool llvm::MachineInstr::isIdenticalTo(const MachineInstr * Other,MICheckType Check=CheckDefs) const
```

Комментарий исходника

```
Return true if this instruction is identical to (same
opcode and same operands as) the specified instruction.
```

<a id="sym-1919513"></a>

## llvm::MachineInstr::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 708 · prototype

```
MachineInstr * llvm::MachineInstr::removeFromParent()
```

Комментарий исходника

```
Unlink 'this' from the containing basic block, and return it without
deleting it.

This function can not be used on bundled instructions, use
removeFromBundle() to remove individual instructions from a bundle.
```

<a id="sym-1919514"></a>

## llvm::MachineInstr::removeFromBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 715 · prototype

```
MachineInstr * llvm::MachineInstr::removeFromBundle()
```

Комментарий исходника

```
Unlink this instruction from its basic block and return it without
deleting it.

If the instruction is part of a bundle, the other instructions in the
bundle remain bundled.
```

<a id="sym-1919515"></a>

## llvm::MachineInstr::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 722 · prototype

```
void llvm::MachineInstr::eraseFromParent()
```

Комментарий исходника

```
Unlink 'this' from the containing basic block and delete it.

If this instruction is the header of a bundle, the whole bundle is erased.
This function can not be used for instructions inside a bundle, use
eraseFromBundle() to erase individual bundled instructions.
```

<a id="sym-1919516"></a>

## llvm::MachineInstr::eraseFromParentAndMarkDBGValuesForRemoval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 728 · prototype

```
void llvm::MachineInstr::eraseFromParentAndMarkDBGValuesForRemoval()
```

Комментарий исходника

```
Unlink 'this' from the containing basic block and delete it.

For all definitions mark their uses in DBG_VALUE nodes
as undefined. Otherwise like eraseFromParent().
```

<a id="sym-1919517"></a>

## llvm::MachineInstr::eraseFromBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 734 · prototype

```
void llvm::MachineInstr::eraseFromBundle()
```

Комментарий исходника

```
Unlink 'this' form its basic block and delete it.

If the instruction is part of a bundle, the other instructions in the
bundle remain bundled.
```

<a id="sym-1919518"></a>

## llvm::MachineInstr::isEHLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 736 · function

```
bool llvm::MachineInstr::isEHLabel() const
```

AST · строки 736–736

```
736 Возвращает getOpcode() == TargetOpcode::EH_LABEL
```

<a id="sym-1919519"></a>

## llvm::MachineInstr::isGCLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 737 · function

```
bool llvm::MachineInstr::isGCLabel() const
```

AST · строки 737–737

```
737 Возвращает getOpcode() == TargetOpcode::GC_LABEL
```

<a id="sym-1919520"></a>

## llvm::MachineInstr::isLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 740 · function

```
bool llvm::MachineInstr::isLabel() const
```

AST · строки 740–740

```
740 Возвращает isEHLabel() || isGCLabel()
```

<a id="sym-1919521"></a>

## llvm::MachineInstr::isCFIInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 741 · function

```
bool llvm::MachineInstr::isCFIInstruction() const
```

AST · строки 741–743

```
742 Возвращает getOpcode() == TargetOpcode::CFI_INSTRUCTION
```

<a id="sym-1919522"></a>

## llvm::MachineInstr::isPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 746 · function

```
bool llvm::MachineInstr::isPosition() const
```

AST · строки 746–746

```
746 Возвращает isLabel() || isCFIInstruction()
```

<a id="sym-1919523"></a>

## llvm::MachineInstr::isDebugValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 748 · function

```
bool llvm::MachineInstr::isDebugValue() const
```

AST · строки 748–748

```
748 Возвращает getOpcode() == TargetOpcode::DBG_VALUE
```

<a id="sym-1919524"></a>

## llvm::MachineInstr::isIndirectDebugValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 751 · function

```
bool llvm::MachineInstr::isIndirectDebugValue() const
```

AST · строки 751–755

```
752 Возвращает isDebugValue() && getOperand(0).isReg() && getOperand(1).isImm()
```

<a id="sym-1919525"></a>

## llvm::MachineInstr::isPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 757 · function

```
bool llvm::MachineInstr::isPHI() const
```

AST · строки 757–757

```
757 Возвращает getOpcode() == TargetOpcode::PHI
```

<a id="sym-1919526"></a>

## llvm::MachineInstr::isKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 758 · function

```
bool llvm::MachineInstr::isKill() const
```

AST · строки 758–758

```
758 Возвращает getOpcode() == TargetOpcode::KILL
```

<a id="sym-1919527"></a>

## llvm::MachineInstr::isImplicitDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 759 · function

```
bool llvm::MachineInstr::isImplicitDef() const
```

AST · строки 759–759

```
759 Возвращает getOpcode()==TargetOpcode::IMPLICIT_DEF
```

<a id="sym-1919528"></a>

## llvm::MachineInstr::isInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 760 · function

```
bool llvm::MachineInstr::isInlineAsm() const
```

AST · строки 760–760

```
760 Возвращает getOpcode() == TargetOpcode::INLINEASM
```

<a id="sym-1919529"></a>

## llvm::MachineInstr::isMSInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 761 · function

```
bool llvm::MachineInstr::isMSInlineAsm() const
```

AST · строки 761–763

```
762 Возвращает getOpcode() == TargetOpcode::INLINEASM && getInlineAsmDialect()
```

<a id="sym-1919530"></a>

## llvm::MachineInstr::isStackAligningInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 764 · prototype

```
bool llvm::MachineInstr::isStackAligningInlineAsm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919531"></a>

## llvm::MachineInstr::getInlineAsmDialect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 765 · prototype

```
InlineAsm::AsmDialect llvm::MachineInstr::getInlineAsmDialect() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919532"></a>

## llvm::MachineInstr::isInsertSubreg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 766 · function

```
bool llvm::MachineInstr::isInsertSubreg() const
```

AST · строки 766–768

```
767 Возвращает getOpcode() == TargetOpcode::INSERT_SUBREG
```

<a id="sym-1919533"></a>

## llvm::MachineInstr::isSubregToReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 769 · function

```
bool llvm::MachineInstr::isSubregToReg() const
```

AST · строки 769–771

```
770 Возвращает getOpcode() == TargetOpcode::SUBREG_TO_REG
```

<a id="sym-1919534"></a>

## llvm::MachineInstr::isRegSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 772 · function

```
bool llvm::MachineInstr::isRegSequence() const
```

AST · строки 772–774

```
773 Возвращает getOpcode() == TargetOpcode::REG_SEQUENCE
```

<a id="sym-1919535"></a>

## llvm::MachineInstr::isBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 775 · function

```
bool llvm::MachineInstr::isBundle() const
```

AST · строки 775–777

```
776 Возвращает getOpcode() == TargetOpcode::BUNDLE
```

<a id="sym-1919536"></a>

## llvm::MachineInstr::isCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 778 · function

```
bool llvm::MachineInstr::isCopy() const
```

AST · строки 778–780

```
779 Возвращает getOpcode() == TargetOpcode::COPY
```

<a id="sym-1919537"></a>

## llvm::MachineInstr::isFullCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 781 · function

```
bool llvm::MachineInstr::isFullCopy() const
```

AST · строки 781–783

```
782 Возвращает isCopy() && !getOperand(0).getSubReg() && !getOperand(1).getSubReg()
```

<a id="sym-1919538"></a>

## llvm::MachineInstr::isExtractSubreg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 784 · function

```
bool llvm::MachineInstr::isExtractSubreg() const
```

AST · строки 784–786

```
785 Возвращает getOpcode() == TargetOpcode::EXTRACT_SUBREG
```

<a id="sym-1919539"></a>

## llvm::MachineInstr::isCopyLike

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 790 · function

```
bool llvm::MachineInstr::isCopyLike() const
```

AST · строки 790–792

```
791 Возвращает isCopy() || isSubregToReg()
```

<a id="sym-1919540"></a>

## llvm::MachineInstr::isIdentityCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 795 · function

```
bool llvm::MachineInstr::isIdentityCopy() const
```

AST · строки 795–798

```
796 Возвращает isCopy() && getOperand(0).getReg() == getOperand(1).getReg() && getOperand(0).getSubReg() == getOperand(1).getSubReg()
```

<a id="sym-1919541"></a>

## llvm::MachineInstr::isTransient

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 804 · function

```
bool llvm::MachineInstr::isTransient() const
```

AST · строки 804–822

```
805 Выбор ветви — switch(getOpcode())
806   Ветка default
806     Возвращает false
808   Ветка TargetOpcode::PHI
809   Ветка TargetOpcode::COPY
810   Ветка TargetOpcode::INSERT_SUBREG
811   Ветка TargetOpcode::SUBREG_TO_REG
812   Ветка TargetOpcode::REG_SEQUENCE
814   Ветка TargetOpcode::IMPLICIT_DEF
815   Ветка TargetOpcode::KILL
816   Ветка TargetOpcode::CFI_INSTRUCTION
817   Ветка TargetOpcode::EH_LABEL
818   Ветка TargetOpcode::GC_LABEL
819   Ветка TargetOpcode::DBG_VALUE
820     Возвращает true
```

<a id="sym-1919542"></a>

## llvm::MachineInstr::getBundleSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 829 · prototype

```
unsigned llvm::MachineInstr::getBundleSize() const
```

Комментарий исходника

```
Return the number of instructions inside the MI bundle, excluding the
bundle header.

This is the number of instructions that MachineBasicBlock::iterator
skips, 0 for unbundled instructions.
```

<a id="sym-1919543"></a>

## llvm::MachineInstr::readsRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 836 · function

```
bool llvm::MachineInstr::readsRegister(unsigned Reg,const TargetRegisterInfo * TRI=nullptr) const
```

AST · строки 836–839

```
838 Возвращает findRegisterUseOperandIdx(Reg, false, TRI) != -1
```

<a id="sym-1919544"></a>

## llvm::MachineInstr::readsVirtualRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 844 · function

```
bool llvm::MachineInstr::readsVirtualRegister(unsigned Reg) const
```

AST · строки 844–846

```
845 Возвращает readsWritesVirtualRegister(Reg).first
```

<a id="sym-1919545"></a>

## llvm::MachineInstr::readsWritesVirtualRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 851 · prototype

```
std::pair<bool,bool> llvm::MachineInstr::readsWritesVirtualRegister(unsigned Reg,SmallVectorImpl<unsigned> * Ops=nullptr) const
```

Комментарий исходника

```
Return a pair of bools (reads, writes) indicating if this instruction
reads or writes Reg. This also considers partial defines.
If Ops is not null, all operand indices for Reg are added.
```

<a id="sym-1919546"></a>

## llvm::MachineInstr::killsRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 857 · function

```
bool llvm::MachineInstr::killsRegister(unsigned Reg,const TargetRegisterInfo * TRI=nullptr) const
```

AST · строки 857–860

```
859 Возвращает findRegisterUseOperandIdx(Reg, true, TRI) != -1
```

<a id="sym-1919547"></a>

## llvm::MachineInstr::definesRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 866 · function

```
bool llvm::MachineInstr::definesRegister(unsigned Reg,const TargetRegisterInfo * TRI=nullptr) const
```

AST · строки 866–869

```
868 Возвращает findRegisterDefOperandIdx(Reg, false, false, TRI) != -1
```

<a id="sym-1919548"></a>

## llvm::MachineInstr::modifiesRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 874 · function

```
bool llvm::MachineInstr::modifiesRegister(unsigned Reg,const TargetRegisterInfo * TRI) const
```

AST · строки 874–876

```
875 Возвращает findRegisterDefOperandIdx(Reg, false, true, TRI) != -1
```

<a id="sym-1919549"></a>

## llvm::MachineInstr::registerDefIsDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 881 · function

```
bool llvm::MachineInstr::registerDefIsDead(unsigned Reg,const TargetRegisterInfo * TRI=nullptr) const
```

AST · строки 881–884

```
883 Возвращает findRegisterDefOperandIdx(Reg, true, false, TRI) != -1
```

<a id="sym-1919550"></a>

## llvm::MachineInstr::findRegisterUseOperandIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 889 · prototype

```
int llvm::MachineInstr::findRegisterUseOperandIdx(unsigned Reg,bool isKill=false,const TargetRegisterInfo * TRI=nullptr) const
```

Комментарий исходника

```
Returns the operand index that is a use of the specific register or -1
if it is not found. It further tightens the search criteria to a use
that kills the register if isKill is true.
```

<a id="sym-1919551"></a>

## llvm::MachineInstr::findRegisterUseOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 894 · function

```
MachineOperand * llvm::MachineInstr::findRegisterUseOperand(unsigned Reg,bool isKill=false,const TargetRegisterInfo * TRI=nullptr)
```

AST · строки 894–898

```
896 Объявляет — int Idx = findRegisterUseOperandIdx(Reg, isKill, TRI);
897 Возвращает (Idx == -1) ? nullptr : &getOperand(Idx)
```

<a id="sym-1919552"></a>

## llvm::MachineInstr::findRegisterDefOperandIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 906 · prototype

```
int llvm::MachineInstr::findRegisterDefOperandIdx(unsigned Reg,bool isDead=false,bool Overlap=false,const TargetRegisterInfo * TRI=nullptr) const
```

Комментарий исходника

```
Returns the operand index that is a def of the specified register or
-1 if it is not found. If isDead is true, defs that are not dead are
skipped. If Overlap is true, then it also looks for defs that merely
overlap the specified register. If TargetRegisterInfo is non-null,
then it also checks if there is a def of a super-register.
This may also return a register mask operand when Overlap is true.
```

<a id="sym-1919553"></a>

## llvm::MachineInstr::findRegisterDefOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 912 · function

```
MachineOperand * llvm::MachineInstr::findRegisterDefOperand(unsigned Reg,bool isDead=false,const TargetRegisterInfo * TRI=nullptr)
```

AST · строки 912–916

```
914 Объявляет — int Idx = findRegisterDefOperandIdx(Reg, isDead, false, TRI);
915 Возвращает (Idx == -1) ? nullptr : &getOperand(Idx)
```

<a id="sym-1919554"></a>

## llvm::MachineInstr::findFirstPredOperandIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 921 · prototype

```
int llvm::MachineInstr::findFirstPredOperandIdx() const
```

Комментарий исходника

```
Find the index of the first operand in the
operand list that is used to represent the predicate. It returns -1 if
none is found.
```

<a id="sym-1919555"></a>

## llvm::MachineInstr::findInlineAsmFlagIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 933 · prototype

```
int llvm::MachineInstr::findInlineAsmFlagIdx(unsigned OpIdx,unsigned * GroupNo=nullptr) const
```

Комментарий исходника

```
Find the index of the flag word operand that
corresponds to operand OpIdx on an inline asm instruction.  Returns -1 if
getOperand(OpIdx) does not belong to an inline asm operand group.

If GroupNo is not NULL, it will receive the number of the operand group
containing OpIdx.

The flag operand is an immediate that can be decoded with methods like
InlineAsm::hasRegClassConstraint().
```

<a id="sym-1919556"></a>

## llvm::MachineInstr::getRegClassConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 943 · prototype

```
const TargetRegisterClass * llvm::MachineInstr::getRegClassConstraint(unsigned OpIdx,const TargetInstrInfo * TII,const TargetRegisterInfo * TRI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919557"></a>

## llvm::MachineInstr::getRegClassConstraintEffectForVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 959 · prototype

```
const TargetRegisterClass * llvm::MachineInstr::getRegClassConstraintEffectForVReg(unsigned Reg,const TargetRegisterClass * CurRC,const TargetInstrInfo * TII,const TargetRegisterInfo * TRI,bool ExploreBundle=false) const
```

Комментарий исходника

```
\brief Applies the constraints (def/use) implied by this MI on \p Reg to
the given \p CurRC.
If \p ExploreBundle is set and MI is part of a bundle, all the
instructions inside the bundle will be taken into account. In other words,
this method accumulates all the constraints of the operand of this MI and
the related bundle if MI is a bundle or inside a bundle.

Returns the register class that satisfies both \p CurRC and the
constraints set by MI. Returns NULL if such a register class does not
exist.

\pre CurRC must not be NULL.
```

<a id="sym-1919558"></a>

## llvm::MachineInstr::getRegClassConstraintEffect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 974 · prototype

```
const TargetRegisterClass * llvm::MachineInstr::getRegClassConstraintEffect(unsigned OpIdx,const TargetRegisterClass * CurRC,const TargetInstrInfo * TII,const TargetRegisterInfo * TRI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919559"></a>

## llvm::MachineInstr::tieOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 984 · prototype

```
void llvm::MachineInstr::tieOperands(unsigned DefIdx,unsigned UseIdx)
```

Комментарий исходника

```
Add a tie between the register operands at DefIdx and UseIdx.
The tie will cause the register allocator to ensure that the two
operands are assigned the same physical register.

Tied operands are managed automatically for explicit operands in the
MCInstrDesc. This method is for exceptional cases like inline asm.
```

<a id="sym-1919560"></a>

## llvm::MachineInstr::findTiedOperandIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 989 · prototype

```
unsigned llvm::MachineInstr::findTiedOperandIdx(unsigned OpIdx) const
```

Комментарий исходника

```
Given the index of a tied register operand, find the
operand it is tied to. Defs are tied to uses and vice versa. Returns the
index of the tied operand which must exist.
```

<a id="sym-1919561"></a>

## llvm::MachineInstr::isRegTiedToUseOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 995 · function

```
bool llvm::MachineInstr::isRegTiedToUseOperand(unsigned DefOpIdx,unsigned * UseOpIdx=nullptr) const
```

AST · строки 995–1003

```
997 Объявляет — const MachineOperand &MO = getOperand(DefOpIdx);
998 Если (!MO.isReg() || !MO.isDef() || !MO.isTied())
999   Возвращает false
1000 Если (UseOpIdx)
1001   Записывает в *UseOpIdx значение findTiedOperandIdx(DefOpIdx)
1002 Возвращает true
```

<a id="sym-1919562"></a>

## llvm::MachineInstr::isRegTiedToDefOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1008 · function

```
bool llvm::MachineInstr::isRegTiedToDefOperand(unsigned UseOpIdx,unsigned * DefOpIdx=nullptr) const
```

AST · строки 1008–1016

```
1010 Объявляет — const MachineOperand &MO = getOperand(UseOpIdx);
1011 Если (!MO.isReg() || !MO.isUse() || !MO.isTied())
1012   Возвращает false
1013 Если (DefOpIdx)
1014   Записывает в *DefOpIdx значение findTiedOperandIdx(UseOpIdx)
1015 Возвращает true
```

<a id="sym-1919563"></a>

## llvm::MachineInstr::clearKillInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1019 · prototype

```
void llvm::MachineInstr::clearKillInfo()
```

Комментарий исходника

```
Clears kill flags on all operands.
```

<a id="sym-1919564"></a>

## llvm::MachineInstr::substituteRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1023 · prototype

```
void llvm::MachineInstr::substituteRegister(unsigned FromReg,unsigned ToReg,unsigned SubIdx,const TargetRegisterInfo & RegInfo)
```

Комментарий исходника

```
Replace all occurrences of FromReg with ToReg:SubIdx,
properly composing subreg indices where necessary.
```

<a id="sym-1919565"></a>

## llvm::MachineInstr::addRegisterKilled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1030 · prototype

```
bool llvm::MachineInstr::addRegisterKilled(unsigned IncomingReg,const TargetRegisterInfo * RegInfo,bool AddIfNotFound=false)
```

Комментарий исходника

```
We have determined MI kills a register. Look for the
operand that uses it and mark it as IsKill. If AddIfNotFound is true,
add a implicit operand if it's not found. Returns true if the operand
exists / is added.
```

<a id="sym-1919566"></a>

## llvm::MachineInstr::clearRegisterKills

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1036 · prototype

```
void llvm::MachineInstr::clearRegisterKills(unsigned Reg,const TargetRegisterInfo * RegInfo)
```

Комментарий исходника

```
Clear all kill flags affecting Reg.  If RegInfo is
provided, this includes super-register kills.
```

<a id="sym-1919567"></a>

## llvm::MachineInstr::addRegisterDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1042 · prototype

```
bool llvm::MachineInstr::addRegisterDead(unsigned Reg,const TargetRegisterInfo * RegInfo,bool AddIfNotFound=false)
```

Комментарий исходника

```
We have determined MI defined a register without a use.
Look for the operand that defines it and mark it as IsDead. If
AddIfNotFound is true, add a implicit operand if it's not found. Returns
true if the operand exists / is added.
```

<a id="sym-1919568"></a>

## llvm::MachineInstr::clearRegisterDeads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1046 · prototype

```
void llvm::MachineInstr::clearRegisterDeads(unsigned Reg)
```

Комментарий исходника

```
Clear all dead flags on operands defining register @p Reg.
```

<a id="sym-1919569"></a>

## llvm::MachineInstr::addRegisterDefReadUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1051 · prototype

```
void llvm::MachineInstr::addRegisterDefReadUndef(unsigned Reg)
```

Комментарий исходника

```
Mark all subregister defs of register @p Reg with the undef flag.
This function is used when we determined to have a subregister def in an
otherwise undefined super register.
```

<a id="sym-1919570"></a>

## llvm::MachineInstr::addRegisterDefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1055 · prototype

```
void llvm::MachineInstr::addRegisterDefined(unsigned Reg,const TargetRegisterInfo * RegInfo=nullptr)
```

Комментарий исходника

```
We have determined MI defines a register. Make sure there is an operand
defining Reg.
```

<a id="sym-1919571"></a>

## llvm::MachineInstr::setPhysRegsDeadExcept

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1063 · prototype

```
void llvm::MachineInstr::setPhysRegsDeadExcept(ArrayRef<unsigned> UsedRegs,const TargetRegisterInfo & TRI)
```

Комментарий исходника

```
Mark every physreg used by this instruction as
dead except those in the UsedRegs list.

On instructions with register mask operands, also add implicit-def
operands for all registers in UsedRegs.
```

<a id="sym-1919572"></a>

## llvm::MachineInstr::isSafeToMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1069 · prototype

```
bool llvm::MachineInstr::isSafeToMove(AliasAnalysis * AA,bool & SawStore) const
```

Комментарий исходника

```
Return true if it is safe to move this instruction. If
SawStore is set to true, it means that there is a store (or call) between
the instruction's location and its intended destination.
```

<a id="sym-1919573"></a>

## llvm::MachineInstr::hasOrderedMemoryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1075 · prototype

```
bool llvm::MachineInstr::hasOrderedMemoryRef() const
```

Комментарий исходника

```
Return true if this instruction may have an ordered
or volatile memory reference, or if the information describing the memory
reference is not available. Return false if it is known to have no
ordered or volatile memory references.
```

<a id="sym-1919574"></a>

## llvm::MachineInstr::isInvariantLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1082 · prototype

```
bool llvm::MachineInstr::isInvariantLoad(AliasAnalysis * AA) const
```

Комментарий исходника

```
Return true if this instruction is loading from a
location whose value is invariant across the function.  For example,
loading a value from the constant pool or from the argument area of
a function if it does not change.  This should only return true of *all*
loads the instruction does are invariant (if it does multiple loads).
```

<a id="sym-1919575"></a>

## llvm::MachineInstr::isConstantValuePHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1086 · prototype

```
unsigned llvm::MachineInstr::isConstantValuePHI() const
```

Комментарий исходника

```
If the specified instruction is a PHI that always merges together the
same virtual register, return the register, otherwise return 0.
```

<a id="sym-1919576"></a>

## llvm::MachineInstr::hasUnmodeledSideEffects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1095 · prototype

```
bool llvm::MachineInstr::hasUnmodeledSideEffects() const
```

Комментарий исходника

```
Return true if this instruction has side effects that are not modeled
by mayLoad / mayStore, etc.
For all instructions, the property is encoded in MCInstrDesc::Flags
(see MCInstrDesc::hasUnmodeledSideEffects(). The only exception is
INLINEASM instruction, in which case the side effect property is encoded
in one of its operands (see InlineAsm::Extra_HasSideEffect).
```

<a id="sym-1919577"></a>

## llvm::MachineInstr::allDefsAreDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1098 · prototype

```
bool llvm::MachineInstr::allDefsAreDead() const
```

Комментарий исходника

```
Return true if all the defs of this instruction are dead.
```

<a id="sym-1919578"></a>

## llvm::MachineInstr::copyImplicitOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1102 · prototype

```
void llvm::MachineInstr::copyImplicitOps(MachineFunction & MF,const MachineInstr * MI)
```

Комментарий исходника

```
Copy implicit register operands from specified
instruction to this instruction.
```

<a id="sym-1919579"></a>

## llvm::MachineInstr::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1107 · prototype

```
void llvm::MachineInstr::print(raw_ostream & OS,bool SkipOpers=false) const
```

Комментарий исходника

```

Debugging support
```

<a id="sym-1919580"></a>

## llvm::MachineInstr::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1108 · prototype

```
void llvm::MachineInstr::print(raw_ostream & OS,ModuleSlotTracker & MST,bool SkipOpers=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919581"></a>

## llvm::MachineInstr::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1110 · prototype

```
void llvm::MachineInstr::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919582"></a>

## llvm::MachineInstr::addOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1125 · prototype

```
void llvm::MachineInstr::addOperand(MachineFunction & MF,const MachineOperand & Op)
```

Комментарий исходника

```
Add the specified operand to the instruction.  If it is an implicit
operand, it is added to the end of the operand list.  If it is an
explicit operand it is added at the end of the explicit operand list
(before the first implicit operand).

MF must be the machine function that was used to allocate this
instruction.

MachineInstrBuilder provides a more convenient interface for creating
instructions and adding operands.
```

<a id="sym-1919583"></a>

## llvm::MachineInstr::addOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1132 · prototype

```
void llvm::MachineInstr::addOperand(const MachineOperand & Op)
```

Комментарий исходника

```
Add an operand without providing an MF reference. This only works for
instructions that are inserted in a basic block.

MachineInstrBuilder and the two-argument addOperand(MF, MO) should be
preferred.
```

<a id="sym-1919584"></a>

## llvm::MachineInstr::setDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1136 · function

```
void llvm::MachineInstr::setDesc(const MCInstrDesc & tid)
```

AST · строки 1136–1136

```
1136 Записывает в MCID значение &tid
```

<a id="sym-1919585"></a>

## llvm::MachineInstr::setDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1140 · function

```
void llvm::MachineInstr::setDebugLoc(DebugLoc dl)
```

AST · строки 1140–1143

```
1141 Записывает в debugLoc значение std::move(dl)
1142 Вызывает assert(debugLoc.hasTrivialDestructor() && "Expected trivial destructor")
```

<a id="sym-1919586"></a>

## llvm::MachineInstr::RemoveOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1147 · prototype

```
void llvm::MachineInstr::RemoveOperand(unsigned i)
```

Комментарий исходника

```
Erase an operand  from an instruction, leaving it with one
fewer operand than it started with.
```

<a id="sym-1919587"></a>

## llvm::MachineInstr::addMemOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1152 · prototype

```
void llvm::MachineInstr::addMemOperand(MachineFunction & MF,MachineMemOperand * MO)
```

Комментарий исходника

```
Add a MachineMemOperand to the machine instruction.
This function should be used only occasionally. The setMemRefs function
is the primary method for setting up a MachineInstr's MemRefs list.
```

<a id="sym-1919588"></a>

## llvm::MachineInstr::setMemRefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1156 · function

```
void llvm::MachineInstr::setMemRefs(mmo_iterator NewMemRefs,mmo_iterator NewMemRefsEnd)
```

AST · строки 1156–1160

```
1157 Записывает в MemRefs значение NewMemRefs
1158 Записывает в NumMemRefs значение uint8_t(NewMemRefsEnd - NewMemRefs)
1159 Вызывает assert(NumMemRefs == NewMemRefsEnd - NewMemRefs && "Too many memrefs")
```

<a id="sym-1919589"></a>

## llvm::MachineInstr::clearMemRefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1163 · function

```
void llvm::MachineInstr::clearMemRefs()
```

AST · строки 1163–1166

```
1164 Записывает в MemRefs значение nullptr
1165 Записывает в NumMemRefs значение 0
```

<a id="sym-1919590"></a>

## llvm::MachineInstr::untieRegOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1169 · function

```
void llvm::MachineInstr::untieRegOperand(unsigned OpIdx)
```

AST · строки 1169–1175

```
1170 Объявляет — MachineOperand &MO = getOperand(OpIdx);
1171 Если (MO.isReg() && MO.isTied())
1172   Записывает в getOperand(findTiedOperandIdx(OpIdx)).TiedTo значение 0
1173   Записывает в MO.TiedTo значение 0
```

<a id="sym-1919591"></a>

## llvm::MachineInstr::getRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1182 · prototype

```
MachineRegisterInfo * llvm::MachineInstr::getRegInfo()
```

Комментарий исходника

```
If this instruction is embedded into a MachineFunction, return the
MachineRegisterInfo object for the current function, otherwise
return null.
```

<a id="sym-1919592"></a>

## llvm::MachineInstr::addImplicitDefUseOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1185 · prototype

```
void llvm::MachineInstr::addImplicitDefUseOperands(MachineFunction & MF)
```

Комментарий исходника

```
Add all implicit def and use operands to this instruction.
```

<a id="sym-1919593"></a>

## llvm::MachineInstr::RemoveRegOperandsFromUseLists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1190 · prototype

```
void llvm::MachineInstr::RemoveRegOperandsFromUseLists(MachineRegisterInfo &)
```

Комментарий исходника

```
Unlink all of the register operands in this instruction from their
respective use lists.  This requires that the operands already be on their
use lists.
```

<a id="sym-1919594"></a>

## llvm::MachineInstr::AddRegOperandsToUseLists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1195 · prototype

```
void llvm::MachineInstr::AddRegOperandsToUseLists(MachineRegisterInfo &)
```

Комментарий исходника

```
Add all of the register operands in this instruction from their
respective use lists.  This requires that the operands not be on their
use lists yet.
```

<a id="sym-1919595"></a>

## llvm::MachineInstr::hasPropertyInBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1198 · prototype

```
bool llvm::MachineInstr::hasPropertyInBundle(unsigned Mask,QueryType Type) const
```

Комментарий исходника

```
Slow path for hasProperty when we're dealing with a bundle.
```

<a id="sym-1919596"></a>

## llvm::MachineInstr::getRegClassConstraintEffectForVRegImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1203 · prototype

```
const TargetRegisterClass * llvm::MachineInstr::getRegClassConstraintEffectForVRegImpl(unsigned OpIdx,unsigned Reg,const TargetRegisterClass * CurRC,const TargetInstrInfo * TII,const TargetRegisterInfo * TRI) const
```

Комментарий исходника

```
\brief Implements the logic of getRegClassConstraintEffectForVReg for the
this MI and the given operand index \p OpIdx.
If the related operand does not constrained Reg, this returns CurRC.
```

<a id="sym-1919597"></a>

## llvm::MachineInstrExpressionTrait::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1213 · function

```
MachineInstr * llvm::MachineInstrExpressionTrait::getEmptyKey()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1213–1215

```
1214 Возвращает nullptr
```

<a id="sym-1919598"></a>

## llvm::MachineInstrExpressionTrait::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1217 · function

```
MachineInstr * llvm::MachineInstrExpressionTrait::getTombstoneKey()
```

AST · строки 1217–1219

```
1218 Возвращает reinterpret_cast<MachineInstr*>(-1)
```

<a id="sym-1919599"></a>

## llvm::MachineInstrExpressionTrait::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1221 · prototype

```
unsigned llvm::MachineInstrExpressionTrait::getHashValue(const MachineInstr * const & MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919600"></a>

## llvm::MachineInstrExpressionTrait::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1223 · function

```
bool llvm::MachineInstrExpressionTrait::isEqual(const MachineInstr * const & LHS,const MachineInstr * const & RHS)
```

AST · строки 1223–1229

```
1225 Если (RHS == getEmptyKey() || RHS == getTombstoneKey() || LHS == getEmptyKey() || LHS == getTombstoneKey())
1227   Возвращает LHS == RHS
1228 Возвращает LHS->isIdenticalTo(RHS, MachineInstr::IgnoreVRegDefs)
```

<a id="sym-1919601"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstr.h, строка 1235 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineInstr & MI)
```

Границы Ctags · строки 1235–1238

```
1236 Вызывает MI.print(OS)
1237 Возвращает OS
```

<a id="sym-1919602"></a>

## llvm::MachineInstrBuilder::MachineInstrBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 49 · function

```
llvm::MachineInstrBuilder::MachineInstrBuilder()
```

AST · строки 49–49

```
49 Инициализирует — : MF(nullptr), MI(nullptr)
49 Пустое тело функции.
```

<a id="sym-1919603"></a>

## llvm::MachineInstrBuilder::MachineInstrBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 53 · function

```
llvm::MachineInstrBuilder::MachineInstrBuilder(MachineFunction & F,MachineInstr * I)
```

AST · строки 53–53

```
53 Инициализирует — : MF(&F), MI(I)
53 Пустое тело функции.
```

<a id="sym-1919604"></a>

## llvm::MachineInstrBuilder::operator MachineInstr*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 57 · function

```
llvm::MachineInstrBuilder::operator MachineInstr*() const
```

Границы Ctags · строки 57–57

```
57 Возвращает MI
```

<a id="sym-1919605"></a>

## llvm::MachineInstrBuilder::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 58 · function

```
MachineInstr * llvm::MachineInstrBuilder::operator ->() const
```

AST · строки 58–58

```
58 Возвращает MI
```

<a id="sym-1919606"></a>

## llvm::MachineInstrBuilder::operator MachineBasicBlock::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 59 · function

```
llvm::MachineInstrBuilder::operator MachineBasicBlock::iterator() const
```

Границы Ctags · строки 59–59

```
59 Возвращает MI
```

<a id="sym-1919607"></a>

## llvm::MachineInstrBuilder::getInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 63 · function

```
MachineInstr * llvm::MachineInstrBuilder::getInstr() const
```

AST · строки 63–63

```
63 Возвращает MI
```

<a id="sym-1919608"></a>

## llvm::MachineInstrBuilder::addReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 68 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addReg(unsigned RegNo,unsigned flags=0,unsigned SubReg=0) const
```

Границы Ctags · строки 68–83

```
70 Вызывает assert((flags & 0x1) == 0 && "Passing in 'true' to addReg is forbidden! Use enums instead.")
72 Вызывает MI->addOperand(*MF, MachineOperand::CreateReg(RegNo, flags & RegState::Define, flags & RegState::Implicit, flags & RegState::Kill, flags & RegState::Dead, flags & RegState::Undef, flags & RegState::EarlyClobber, SubReg, flags & RegState::Debug, flags & RegState::InternalRead))
82 Возвращает *this
```

<a id="sym-1919609"></a>

## llvm::MachineInstrBuilder::addImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 87 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addImm(int64_t Val) const
```

Границы Ctags · строки 87–90

```
88 Вызывает MI->addOperand(*MF, MachineOperand::CreateImm(Val))
89 Возвращает *this
```

<a id="sym-1919610"></a>

## llvm::MachineInstrBuilder::addCImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 92 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addCImm(const ConstantInt * Val) const
```

Границы Ctags · строки 92–95

```
93 Вызывает MI->addOperand(*MF, MachineOperand::CreateCImm(Val))
94 Возвращает *this
```

<a id="sym-1919611"></a>

## llvm::MachineInstrBuilder::addFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 97 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addFPImm(const ConstantFP * Val) const
```

Границы Ctags · строки 97–100

```
98 Вызывает MI->addOperand(*MF, MachineOperand::CreateFPImm(Val))
99 Возвращает *this
```

<a id="sym-1919612"></a>

## llvm::MachineInstrBuilder::addMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 102 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addMBB(MachineBasicBlock * MBB,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 102–106

```
104 Вызывает MI->addOperand(*MF, MachineOperand::CreateMBB(MBB, TargetFlags))
105 Возвращает *this
```

<a id="sym-1919613"></a>

## llvm::MachineInstrBuilder::addFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 108 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addFrameIndex(int Idx) const
```

Границы Ctags · строки 108–111

```
109 Вызывает MI->addOperand(*MF, MachineOperand::CreateFI(Idx))
110 Возвращает *this
```

<a id="sym-1919614"></a>

## llvm::MachineInstrBuilder::addConstantPoolIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 113 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addConstantPoolIndex(unsigned Idx,int Offset=0,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 113–118

```
116 Вызывает MI->addOperand(*MF, MachineOperand::CreateCPI(Idx, Offset, TargetFlags))
117 Возвращает *this
```

<a id="sym-1919615"></a>

## llvm::MachineInstrBuilder::addTargetIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 120 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addTargetIndex(unsigned Idx,int64_t Offset=0,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 120–125

```
122 Вызывает MI->addOperand(*MF, MachineOperand::CreateTargetIndex(Idx, Offset, TargetFlags))
124 Возвращает *this
```

<a id="sym-1919616"></a>

## llvm::MachineInstrBuilder::addJumpTableIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 127 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addJumpTableIndex(unsigned Idx,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 127–131

```
129 Вызывает MI->addOperand(*MF, MachineOperand::CreateJTI(Idx, TargetFlags))
130 Возвращает *this
```

<a id="sym-1919617"></a>

## llvm::MachineInstrBuilder::addGlobalAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 133 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addGlobalAddress(const GlobalValue * GV,int64_t Offset=0,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 133–138

```
136 Вызывает MI->addOperand(*MF, MachineOperand::CreateGA(GV, Offset, TargetFlags))
137 Возвращает *this
```

<a id="sym-1919618"></a>

## llvm::MachineInstrBuilder::addExternalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 140 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addExternalSymbol(const char * FnName,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 140–144

```
142 Вызывает MI->addOperand(*MF, MachineOperand::CreateES(FnName, TargetFlags))
143 Возвращает *this
```

<a id="sym-1919619"></a>

## llvm::MachineInstrBuilder::addBlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 146 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addBlockAddress(const BlockAddress * BA,int64_t Offset=0,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 146–151

```
149 Вызывает MI->addOperand(*MF, MachineOperand::CreateBA(BA, Offset, TargetFlags))
150 Возвращает *this
```

<a id="sym-1919620"></a>

## llvm::MachineInstrBuilder::addRegMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 153 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addRegMask(const uint32_t * Mask) const
```

Границы Ctags · строки 153–156

```
154 Вызывает MI->addOperand(*MF, MachineOperand::CreateRegMask(Mask))
155 Возвращает *this
```

<a id="sym-1919621"></a>

## llvm::MachineInstrBuilder::addMemOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 158 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addMemOperand(MachineMemOperand * MMO) const
```

Границы Ctags · строки 158–161

```
159 Вызывает MI->addMemOperand(*MF, MMO)
160 Возвращает *this
```

<a id="sym-1919622"></a>

## llvm::MachineInstrBuilder::setMemRefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 163 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::setMemRefs(MachineInstr::mmo_iterator b,MachineInstr::mmo_iterator e) const
```

Границы Ctags · строки 163–167

```
165 Вызывает MI->setMemRefs(b, e)
166 Возвращает *this
```

<a id="sym-1919623"></a>

## llvm::MachineInstrBuilder::addOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 170 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addOperand(const MachineOperand & MO) const
```

Границы Ctags · строки 170–173

```
171 Вызывает MI->addOperand(*MF, MO)
172 Возвращает *this
```

<a id="sym-1919624"></a>

## llvm::MachineInstrBuilder::addMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 175 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addMetadata(const MDNode * MD) const
```

Границы Ctags · строки 175–181

```
176 Вызывает MI->addOperand(*MF, MachineOperand::CreateMetadata(MD))
177 Вызывает assert((MI->isDebugValue() ? static_cast<bool>(MI->getDebugVariable()) : true) && "first MDNode argument of a DBG_VALUE not a variable")
180 Возвращает *this
```

<a id="sym-1919625"></a>

## llvm::MachineInstrBuilder::addCFIIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 183 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addCFIIndex(unsigned CFIIndex) const
```

Границы Ctags · строки 183–186

```
184 Вызывает MI->addOperand(*MF, MachineOperand::CreateCFIIndex(CFIIndex))
185 Возвращает *this
```

<a id="sym-1919626"></a>

## llvm::MachineInstrBuilder::addSym

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 188 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addSym(MCSymbol * Sym,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 188–192

```
190 Вызывает MI->addOperand(*MF, MachineOperand::CreateMCSymbol(Sym, TargetFlags))
191 Возвращает *this
```

<a id="sym-1919627"></a>

## llvm::MachineInstrBuilder::setMIFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 194 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::setMIFlags(unsigned Flags) const
```

Границы Ctags · строки 194–197

```
195 Вызывает MI->setFlags(Flags)
196 Возвращает *this
```

<a id="sym-1919628"></a>

## llvm::MachineInstrBuilder::setMIFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 199 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::setMIFlag(MachineInstr::MIFlag Flag) const
```

Границы Ctags · строки 199–202

```
200 Вызывает MI->setFlag(Flag)
201 Возвращает *this
```

<a id="sym-1919629"></a>

## llvm::MachineInstrBuilder::addDisp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 205 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::addDisp(const MachineOperand & Disp,int64_t off,unsigned char TargetFlags=0) const
```

Границы Ctags · строки 205–224

```
207 Выбор ветви — switch (Disp.getType())
208   Ветка default
209     Вызывает llvm_unreachable("Unhandled operand type in addDisp()")
210   Ветка MachineOperand::MO_Immediate
211     Возвращает addImm(Disp.getImm() + off)
212   Ветка MachineOperand::MO_GlobalAddress
217     Если (TargetFlags)
218       Возвращает addGlobalAddress(Disp.getGlobal(), Disp.getOffset() + off, TargetFlags)
220     Возвращает addGlobalAddress(Disp.getGlobal(), Disp.getOffset() + off, Disp.getTargetFlags())
```

<a id="sym-1919630"></a>

## llvm::MachineInstrBuilder::copyImplicitOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 227 · function

```
const MachineInstrBuilder & llvm::MachineInstrBuilder::copyImplicitOps(const MachineInstr * OtherMI)
```

Границы Ctags · строки 227–230

```
228 Вызывает MI->copyImplicitOps(*MF, OtherMI)
229 Возвращает *this
```

<a id="sym-1919631"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 236 · function

```
MachineInstrBuilder llvm::BuildMI(MachineFunction & MF,DebugLoc DL,const MCInstrDesc & MCID)
```

AST · строки 236–240

```
239 Возвращает MachineInstrBuilder(MF, MF.CreateMachineInstr(MCID, DL))
```

<a id="sym-1919632"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 245 · function

```
MachineInstrBuilder llvm::BuildMI(MachineFunction & MF,DebugLoc DL,const MCInstrDesc & MCID,unsigned DestReg)
```

AST · строки 245–251

```
249 Возвращает MachineInstrBuilder(MF, MF.CreateMachineInstr(MCID, DL)) .addReg(DestReg, RegState::Define)
```

<a id="sym-1919633"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 257 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock & BB,MachineBasicBlock::iterator I,DebugLoc DL,const MCInstrDesc & MCID,unsigned DestReg)
```

AST · строки 257–266

```
262 Объявляет — MachineFunction &MF = *BB.getParent();
263 Объявляет — MachineInstr *MI = MF.CreateMachineInstr(MCID, DL);
264 Вызывает BB.insert(I, MI)
265 Возвращает MachineInstrBuilder(MF, MI).addReg(DestReg, RegState::Define)
```

<a id="sym-1919634"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 268 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock & BB,MachineBasicBlock::instr_iterator I,DebugLoc DL,const MCInstrDesc & MCID,unsigned DestReg)
```

AST · строки 268–277

```
273 Объявляет — MachineFunction &MF = *BB.getParent();
274 Объявляет — MachineInstr *MI = MF.CreateMachineInstr(MCID, DL);
275 Вызывает BB.insert(I, MI)
276 Возвращает MachineInstrBuilder(MF, MI).addReg(DestReg, RegState::Define)
```

<a id="sym-1919635"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 279 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock & BB,MachineInstr * I,DebugLoc DL,const MCInstrDesc & MCID,unsigned DestReg)
```

AST · строки 279–291

```
284 Если (I->isInsideBundle())
285   Объявляет — MachineBasicBlock::instr_iterator MII = I;
286   Возвращает BuildMI(BB, MII, DL, MCID, DestReg)
289 Объявляет — MachineBasicBlock::iterator MII = I;
290 Возвращает BuildMI(BB, MII, DL, MCID, DestReg)
```

<a id="sym-1919636"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 297 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock & BB,MachineBasicBlock::iterator I,DebugLoc DL,const MCInstrDesc & MCID)
```

AST · строки 297–305

```
301 Объявляет — MachineFunction &MF = *BB.getParent();
302 Объявляет — MachineInstr *MI = MF.CreateMachineInstr(MCID, DL);
303 Вызывает BB.insert(I, MI)
304 Возвращает MachineInstrBuilder(MF, MI)
```

<a id="sym-1919637"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 307 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock & BB,MachineBasicBlock::instr_iterator I,DebugLoc DL,const MCInstrDesc & MCID)
```

AST · строки 307–315

```
311 Объявляет — MachineFunction &MF = *BB.getParent();
312 Объявляет — MachineInstr *MI = MF.CreateMachineInstr(MCID, DL);
313 Вызывает BB.insert(I, MI)
314 Возвращает MachineInstrBuilder(MF, MI)
```

<a id="sym-1919638"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 317 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock & BB,MachineInstr * I,DebugLoc DL,const MCInstrDesc & MCID)
```

AST · строки 317–328

```
321 Если (I->isInsideBundle())
322   Объявляет — MachineBasicBlock::instr_iterator MII = I;
323   Возвращает BuildMI(BB, MII, DL, MCID)
326 Объявляет — MachineBasicBlock::iterator MII = I;
327 Возвращает BuildMI(BB, MII, DL, MCID)
```

<a id="sym-1919639"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 334 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock * BB,DebugLoc DL,const MCInstrDesc & MCID)
```

AST · строки 334–338

```
337 Возвращает BuildMI(*BB, BB->end(), DL, MCID)
```

<a id="sym-1919640"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 344 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock * BB,DebugLoc DL,const MCInstrDesc & MCID,unsigned DestReg)
```

AST · строки 344–349

```
348 Возвращает BuildMI(*BB, BB->end(), DL, MCID, DestReg)
```

<a id="sym-1919641"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 356 · function

```
MachineInstrBuilder llvm::BuildMI(MachineFunction & MF,DebugLoc DL,const MCInstrDesc & MCID,bool IsIndirect,unsigned Reg,unsigned Offset,const MDNode * Variable,const MDNode * Expr)
```

AST · строки 356–378

```
360 Вызывает assert(isa<DILocalVariable>(Variable) && "not a variable")
361 Вызывает assert(cast<DIExpression>(Expr)->isValid() && "not an expression")
362 Вызывает assert(cast<DILocalVariable>(Variable)->isValidLocationForIntrinsic(DL) && "Expected inlined-at fields to agree")
364 Если (IsIndirect)
365   Возвращает BuildMI(MF, DL, MCID) .addReg(Reg, RegState::Debug) .addImm(Offset) .addMetadata(Variable) .addMetadata(Expr)
370 Иначе
371   Вызывает assert(Offset == 0 && "A direct address cannot have an offset.")
372   Возвращает BuildMI(MF, DL, MCID) .addReg(Reg, RegState::Debug) .addReg(0U, RegState::Debug) .addMetadata(Variable) .addMetadata(Expr)
```

<a id="sym-1919642"></a>

## llvm::BuildMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 384 · function

```
MachineInstrBuilder llvm::BuildMI(MachineBasicBlock & BB,MachineBasicBlock::iterator I,DebugLoc DL,const MCInstrDesc & MCID,bool IsIndirect,unsigned Reg,unsigned Offset,const MDNode * Variable,const MDNode * Expr)
```

AST · строки 384–396

```
389 Вызывает assert(isa<DILocalVariable>(Variable) && "not a variable")
390 Вызывает assert(cast<DIExpression>(Expr)->isValid() && "not an expression")
391 Объявляет — MachineFunction &MF = *BB.getParent();
392 Объявляет — MachineInstr *MI = BuildMI(MF, DL, MCID, IsIndirect, Reg, Offset, Variable, Expr);
394 Вызывает BB.insert(I, MI)
395 Возвращает MachineInstrBuilder(MF, MI)
```

<a id="sym-1919643"></a>

## llvm::getDefRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 399 · function

```
unsigned llvm::getDefRegState(bool B)
```

Выбирает возвращаемое выражение по условию B. При истинном условии вычисляется RegState::Define, при ложном — 0.

AST · строки 399–401

```
400 Возвращает B ? RegState::Define : 0
```

<a id="sym-1919644"></a>

## llvm::getImplRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 402 · function

```
unsigned llvm::getImplRegState(bool B)
```

Выбирает возвращаемое выражение по условию B. При истинном условии вычисляется RegState::Implicit, при ложном — 0.

AST · строки 402–404

```
403 Возвращает B ? RegState::Implicit : 0
```

<a id="sym-1919645"></a>

## llvm::getKillRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 405 · function

```
unsigned llvm::getKillRegState(bool B)
```

Выбирает возвращаемое выражение по условию B. При истинном условии вычисляется RegState::Kill, при ложном — 0.

AST · строки 405–407

```
406 Возвращает B ? RegState::Kill : 0
```

<a id="sym-1919646"></a>

## llvm::getDeadRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 408 · function

```
unsigned llvm::getDeadRegState(bool B)
```

Выбирает возвращаемое выражение по условию B. При истинном условии вычисляется RegState::Dead, при ложном — 0.

AST · строки 408–410

```
409 Возвращает B ? RegState::Dead : 0
```

<a id="sym-1919647"></a>

## llvm::getUndefRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 411 · function

```
unsigned llvm::getUndefRegState(bool B)
```

Выбирает возвращаемое выражение по условию B. При истинном условии вычисляется RegState::Undef, при ложном — 0.

AST · строки 411–413

```
412 Возвращает B ? RegState::Undef : 0
```

<a id="sym-1919648"></a>

## llvm::getInternalReadRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 414 · function

```
unsigned llvm::getInternalReadRegState(bool B)
```

Выбирает возвращаемое выражение по условию B. При истинном условии вычисляется RegState::InternalRead, при ложном — 0.

AST · строки 414–416

```
415 Возвращает B ? RegState::InternalRead : 0
```

<a id="sym-1919649"></a>

## llvm::getDebugRegState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 417 · function

```
unsigned llvm::getDebugRegState(bool B)
```

Выбирает возвращаемое выражение по условию B. При истинном условии вычисляется RegState::Debug, при ложном — 0.

AST · строки 417–419

```
418 Возвращает B ? RegState::Debug : 0
```

<a id="sym-1919650"></a>

## llvm::MIBundleBuilder::MIBundleBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 435 · function

```
llvm::MIBundleBuilder::MIBundleBuilder(MachineBasicBlock & BB,MachineBasicBlock::iterator Pos)
```

AST · строки 435–437

```
437 Инициализирует — : MBB(BB), Begin(Pos.getInstrIterator()), End(Begin)
437 Пустое тело функции.
```

<a id="sym-1919651"></a>

## llvm::MIBundleBuilder::MIBundleBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 440 · function

```
llvm::MIBundleBuilder::MIBundleBuilder(MachineBasicBlock & BB,MachineBasicBlock::iterator B,MachineBasicBlock::iterator E)
```

AST · строки 440–451

```
443 Инициализирует — : MBB(BB), Begin(B.getInstrIterator()), End(E.getInstrIterator())
444 Вызывает assert(B != E && "No instructions to bundle")
445 Операция — ++B
446 Цикл с условием — while (B != E)
447   Объявляет — MachineInstr *MI = B;
448   Операция — ++B
449   Вызывает MI->bundleWithPred()
```

<a id="sym-1919652"></a>

## llvm::MIBundleBuilder::MIBundleBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 455 · function

```
llvm::MIBundleBuilder::MIBundleBuilder(MachineInstr * MI)
```

AST · строки 455–456

```
456 Инициализирует — : MBB(*MI->getParent()), Begin(MI), End(getBundleEnd(MI))
456 Пустое тело функции.
```

<a id="sym-1919653"></a>

## llvm::MIBundleBuilder::getMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 459 · function

```
MachineBasicBlock & llvm::MIBundleBuilder::getMBB() const
```

Границы Ctags · строки 459–459

```
459 Возвращает MBB
```

<a id="sym-1919654"></a>

## llvm::MIBundleBuilder::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 463 · function

```
bool llvm::MIBundleBuilder::empty() const
```

Результат определяет оператор == для левого операнда Begin и правого операнда End.

AST · строки 463–463

```
463 Возвращает Begin == End
```

<a id="sym-1919655"></a>

## llvm::MIBundleBuilder::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 466 · function

```
MachineBasicBlock::instr_iterator llvm::MIBundleBuilder::begin() const
```

AST · строки 466–466

```
466 Возвращает Begin
```

<a id="sym-1919656"></a>

## llvm::MIBundleBuilder::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 469 · function

```
MachineBasicBlock::instr_iterator llvm::MIBundleBuilder::end() const
```

AST · строки 469–469

```
469 Возвращает End
```

<a id="sym-1919657"></a>

## llvm::MIBundleBuilder::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 473 · function

```
MIBundleBuilder & llvm::MIBundleBuilder::insert(MachineBasicBlock::instr_iterator I,MachineInstr * MI)
```

Границы Ctags · строки 473–491

```
475 Вызывает MBB.insert(I, MI)
476 Если (I == Begin)
477   Если (!empty())
478     Вызывает MI->bundleWithSucc()
479   Записывает в Begin значение MI
480   Возвращает *this
482 Если (I == End)
483   Вызывает MI->bundleWithPred()
484   Возвращает *this
488 Вызывает MI->setFlag(MachineInstr::BundledPred)
489 Вызывает MI->setFlag(MachineInstr::BundledSucc)
490 Возвращает *this
```

<a id="sym-1919658"></a>

## llvm::MIBundleBuilder::prepend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 495 · function

```
MIBundleBuilder & llvm::MIBundleBuilder::prepend(MachineInstr * MI)
```

Границы Ctags · строки 495–497

```
496 Возвращает insert(begin(), MI)
```

<a id="sym-1919659"></a>

## llvm::MIBundleBuilder::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBuilder.h, строка 501 · function

```
MIBundleBuilder & llvm::MIBundleBuilder::append(MachineInstr * MI)
```

Границы Ctags · строки 501–503

```
502 Возвращает insert(end(), MI)
```

<a id="sym-1919660"></a>

## llvm::finalizeBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 28 · prototype

```
void llvm::finalizeBundle(MachineBasicBlock & MBB,MachineBasicBlock::instr_iterator FirstMI,MachineBasicBlock::instr_iterator LastMI)
```

Комментарий исходника

```
finalizeBundle - Finalize a machine instruction bundle which includes
a sequence of instructions starting from FirstMI to LastMI (exclusive).
This routine adds a BUNDLE instruction to represent the bundle, it adds
IsInternalRead markers to MachineOperands which are defined inside the
bundle, and it copies externally visible defs and uses to the BUNDLE
instruction.
```

<a id="sym-1919661"></a>

## llvm::finalizeBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 37 · prototype

```
MachineBasicBlock::instr_iterator llvm::finalizeBundle(MachineBasicBlock & MBB,MachineBasicBlock::instr_iterator FirstMI)
```

Комментарий исходника

```
finalizeBundle - Same functionality as the previous finalizeBundle except
the last instruction in the bundle is not provided as an input. This is
used in cases where bundles are pre-determined by marking instructions
with 'InsideBundle' marker. It returns the MBB instruction iterator that
points to the end of the bundle.
```

<a id="sym-1919662"></a>

## llvm::finalizeBundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 42 · prototype

```
bool llvm::finalizeBundles(MachineFunction & MF)
```

Комментарий исходника

```
finalizeBundles - Finalize instruction bundles in the specified
MachineFunction. Return true if any bundles are finalized.
```

<a id="sym-1919663"></a>

## llvm::getBundleStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 46 · function

```
MachineInstr * llvm::getBundleStart(MachineInstr * MI)
```

AST · строки 46–51

```
47 Объявляет — MachineBasicBlock::instr_iterator I = MI;
48 Цикл с условием — while (I->isBundledWithPred())
49   Операция — --I
50 Возвращает I
```

<a id="sym-1919664"></a>

## llvm::getBundleStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 53 · function

```
const MachineInstr * llvm::getBundleStart(const MachineInstr * MI)
```

AST · строки 53–58

```
54 Объявляет — MachineBasicBlock::const_instr_iterator I = MI;
55 Цикл с условием — while (I->isBundledWithPred())
56   Операция — --I
57 Возвращает I
```

<a id="sym-1919665"></a>

## llvm::getBundleEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 62 · function

```
MachineBasicBlock::instr_iterator llvm::getBundleEnd(MachineInstr * MI)
```

AST · строки 62–67

```
63 Объявляет — MachineBasicBlock::instr_iterator I = MI;
64 Цикл с условием — while (I->isBundledWithSucc())
65   Операция — ++I
66 Возвращает ++I
```

<a id="sym-1919666"></a>

## llvm::getBundleEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 71 · function

```
MachineBasicBlock::const_instr_iterator llvm::getBundleEnd(const MachineInstr * MI)
```

AST · строки 71–76

```
72 Объявляет — MachineBasicBlock::const_instr_iterator I = MI;
73 Цикл с условием — while (I->isBundledWithSucc())
74   Операция — ++I
75 Возвращает ++I
```

<a id="sym-1919667"></a>

## llvm::MachineOperandIteratorBase::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 100 · function

```
void llvm::MachineOperandIteratorBase::advance()
```

AST · строки 100–108

```
101 Цикл с условием — while (OpI == OpE)
103   Если (++InstrI == InstrE || !InstrI->isInsideBundle())
104     Выходит из ближайшего цикла или switch — break;
105   Записывает в OpI значение InstrI->operands_begin()
106   Записывает в OpE значение InstrI->operands_end()
```

<a id="sym-1919668"></a>

## llvm::MachineOperandIteratorBase::MachineOperandIteratorBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 117 · function

```
llvm::MachineOperandIteratorBase::MachineOperandIteratorBase(MachineInstr * MI,bool WholeBundle)
```

AST · строки 117–129

```
118 Если (WholeBundle)
119   Записывает в InstrI значение getBundleStart(MI)
120   Записывает в InstrE значение MI->getParent()->instr_end()
121 Иначе
122   Записывает в InstrI значение InstrE = MI
123   Операция — ++InstrE
125 Записывает в OpI значение InstrI->operands_begin()
126 Записывает в OpE значение InstrI->operands_end()
127 Если (WholeBundle)
128   Вызывает advance()
```

<a id="sym-1919669"></a>

## llvm::MachineOperandIteratorBase::deref

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 131 · function

```
MachineOperand & llvm::MachineOperandIteratorBase::deref() const
```

Границы Ctags · строки 131–131

```
131 Возвращает *OpI
```

<a id="sym-1919670"></a>

## llvm::MachineOperandIteratorBase::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 135 · function

```
bool llvm::MachineOperandIteratorBase::isValid() const
```

Результат определяет оператор != для левого операнда OpI и правого операнда OpE.

AST · строки 135–135

```
135 Возвращает OpI != OpE
```

<a id="sym-1919671"></a>

## llvm::MachineOperandIteratorBase::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 138 · function

```
void llvm::MachineOperandIteratorBase::operator ++()
```

AST · строки 138–142

```
139 Вызывает assert(isValid() && "Cannot advance MIOperands beyond the last operand")
140 Операция — ++OpI
141 Вызывает advance()
```

<a id="sym-1919672"></a>

## llvm::MachineOperandIteratorBase::getOperandNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 147 · function

```
unsigned llvm::MachineOperandIteratorBase::getOperandNo() const
```

AST · строки 147–149

```
148 Возвращает OpI - InstrI->operands_begin()
```

<a id="sym-1919673"></a>

## llvm::MachineOperandIteratorBase::analyzeVirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 198 · prototype

```
VirtRegInfo llvm::MachineOperandIteratorBase::analyzeVirtReg(unsigned Reg,SmallVectorImpl<std::pair<MachineInstr *,unsigned>> * Ops=nullptr)
```

Комментарий исходника

```
analyzeVirtReg - Analyze how the current instruction or bundle uses a
virtual register.  This function should not be called after operator++(),
it expects a fresh iterator.

@param Reg The virtual register to analyze.
@param Ops When set, this vector will receive an (MI, OpNum) entry for
each operand referring to Reg.
@returns A filled-in RegInfo struct.
```

<a id="sym-1919674"></a>

## llvm::MachineOperandIteratorBase::analyzePhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 207 · prototype

```
PhysRegInfo llvm::MachineOperandIteratorBase::analyzePhysReg(unsigned Reg,const TargetRegisterInfo * TRI)
```

Комментарий исходника

```
analyzePhysReg - Analyze how the current instruction or bundle uses a
physical register.  This function should not be called after operator++(),
it expects a fresh iterator.

@param Reg The physical register to analyze.
@returns A filled-in PhysRegInfo struct.
```

<a id="sym-1919675"></a>

## llvm::MIOperands::MIOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 214 · function

```
llvm::MIOperands::MIOperands(MachineInstr * MI)
```

AST · строки 214–214

```
214 Инициализирует — : MachineOperandIteratorBase(MI, false)
214 Пустое тело функции.
```

<a id="sym-1919676"></a>

## llvm::MIOperands::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 215 · function

```
MachineOperand & llvm::MIOperands::operator *() const
```

Возвращает результат deref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 215–215

```
215 Возвращает deref()
```

<a id="sym-1919677"></a>

## llvm::MIOperands::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 216 · function

```
MachineOperand * llvm::MIOperands::operator ->() const
```

AST · строки 216–216

```
216 Возвращает &deref()
```

<a id="sym-1919678"></a>

## llvm::ConstMIOperands::ConstMIOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 223 · function

```
llvm::ConstMIOperands::ConstMIOperands(const MachineInstr * MI)
```

AST · строки 223–224

```
224 Инициализирует — : MachineOperandIteratorBase(const_cast<MachineInstr*>(MI), false)
224 Пустое тело функции.
```

<a id="sym-1919679"></a>

## llvm::ConstMIOperands::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 225 · function

```
const MachineOperand & llvm::ConstMIOperands::operator *() const
```

Возвращает результат deref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 225–225

```
225 Возвращает deref()
```

<a id="sym-1919680"></a>

## llvm::ConstMIOperands::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 226 · function

```
const MachineOperand * llvm::ConstMIOperands::operator ->() const
```

AST · строки 226–226

```
226 Возвращает &deref()
```

<a id="sym-1919681"></a>

## llvm::MIBundleOperands::MIBundleOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 234 · function

```
llvm::MIBundleOperands::MIBundleOperands(MachineInstr * MI)
```

AST · строки 234–234

```
234 Инициализирует — : MachineOperandIteratorBase(MI, true)
234 Пустое тело функции.
```

<a id="sym-1919682"></a>

## llvm::MIBundleOperands::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 235 · function

```
MachineOperand & llvm::MIBundleOperands::operator *() const
```

Возвращает результат deref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 235–235

```
235 Возвращает deref()
```

<a id="sym-1919683"></a>

## llvm::MIBundleOperands::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 236 · function

```
MachineOperand * llvm::MIBundleOperands::operator ->() const
```

AST · строки 236–236

```
236 Возвращает &deref()
```

<a id="sym-1919684"></a>

## llvm::ConstMIBundleOperands::ConstMIBundleOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 244 · function

```
llvm::ConstMIBundleOperands::ConstMIBundleOperands(const MachineInstr * MI)
```

AST · строки 244–245

```
245 Инициализирует — : MachineOperandIteratorBase(const_cast<MachineInstr*>(MI), true)
245 Пустое тело функции.
```

<a id="sym-1919685"></a>

## llvm::ConstMIBundleOperands::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 246 · function

```
const MachineOperand & llvm::ConstMIBundleOperands::operator *() const
```

Возвращает результат deref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 246–246

```
246 Возвращает deref()
```

<a id="sym-1919686"></a>

## llvm::ConstMIBundleOperands::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineInstrBundle.h, строка 247 · function

```
const MachineOperand * llvm::ConstMIBundleOperands::operator ->() const
```

AST · строки 247–247

```
247 Возвращает &deref()
```

<a id="sym-1919687"></a>

## llvm::MachineJumpTableEntry::MachineJumpTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 38 · function

```
llvm::MachineJumpTableEntry::MachineJumpTableEntry(const std::vector<MachineBasicBlock * > & M)
```

AST · строки 38–39

```
39 Инициализирует — : MBBs(M)
39 Пустое тело функции.
```

<a id="sym-1919688"></a>

## llvm::MachineJumpTableInfo::MachineJumpTableInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 82 · function

```
llvm::MachineJumpTableInfo::MachineJumpTableInfo(JTEntryKind Kind)
```

AST · строки 82–82

```
82 Инициализирует — : EntryKind(Kind)
82 Пустое тело функции.
```

<a id="sym-1919689"></a>

## llvm::MachineJumpTableInfo::getEntryKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 84 · function

```
JTEntryKind llvm::MachineJumpTableInfo::getEntryKind() const
```

AST · строки 84–84

```
84 Возвращает EntryKind
```

<a id="sym-1919690"></a>

## llvm::MachineJumpTableInfo::getEntrySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 87 · prototype

```
unsigned llvm::MachineJumpTableInfo::getEntrySize(const DataLayout & TD) const
```

Комментарий исходника

```
getEntrySize - Return the size of each entry in the jump table.
```

<a id="sym-1919691"></a>

## llvm::MachineJumpTableInfo::getEntryAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 89 · prototype

```
unsigned llvm::MachineJumpTableInfo::getEntryAlignment(const DataLayout & TD) const
```

Комментарий исходника

```
getEntryAlignment - Return the alignment of each entry in the jump table.
```

<a id="sym-1919692"></a>

## llvm::MachineJumpTableInfo::createJumpTableIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 93 · prototype

```
unsigned llvm::MachineJumpTableInfo::createJumpTableIndex(const std::vector<MachineBasicBlock * > & DestBBs)
```

Комментарий исходника

```
createJumpTableIndex - Create a new jump table.
```

<a id="sym-1919693"></a>

## llvm::MachineJumpTableInfo::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 97 · function

```
bool llvm::MachineJumpTableInfo::isEmpty() const
```

Возвращает результат JumpTables.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает JumpTables.empty()
```

<a id="sym-1919694"></a>

## llvm::MachineJumpTableInfo::getJumpTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 99 · function

```
const std::vector<MachineJumpTableEntry> & llvm::MachineJumpTableInfo::getJumpTables() const
```

Границы Ctags · строки 99–101

```
100 Возвращает JumpTables
```

<a id="sym-1919695"></a>

## llvm::MachineJumpTableInfo::RemoveJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 105 · function

```
void llvm::MachineJumpTableInfo::RemoveJumpTable(unsigned Idx)
```

AST · строки 105–107

```
106 Вызывает JumpTables[Idx].MBBs.clear()
```

<a id="sym-1919696"></a>

## llvm::MachineJumpTableInfo::ReplaceMBBInJumpTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 111 · prototype

```
bool llvm::MachineJumpTableInfo::ReplaceMBBInJumpTables(MachineBasicBlock * Old,MachineBasicBlock * New)
```

Комментарий исходника

```
ReplaceMBBInJumpTables - If Old is the target of any jump tables, update
the jump tables to branch to New instead.
```

<a id="sym-1919697"></a>

## llvm::MachineJumpTableInfo::ReplaceMBBInJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 115 · prototype

```
bool llvm::MachineJumpTableInfo::ReplaceMBBInJumpTable(unsigned Idx,MachineBasicBlock * Old,MachineBasicBlock * New)
```

Комментарий исходника

```
ReplaceMBBInJumpTable - If Old is a target of the jump tables, update
the jump table to branch to New instead.
```

<a id="sym-1919698"></a>

## llvm::MachineJumpTableInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 121 · prototype

```
void llvm::MachineJumpTableInfo::print(raw_ostream & OS) const
```

Комментарий исходника

```
print - Used by the MachineFunction printer to print information about
jump tables.  Implemented in MachineFunction.cpp
```

<a id="sym-1919699"></a>

## llvm::MachineJumpTableInfo::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineJumpTableInfo.h, строка 125 · prototype

```
void llvm::MachineJumpTableInfo::dump() const
```

Комментарий исходника

```
dump - Call to stderr.
```

<a id="sym-1919700"></a>

## llvm::MachineLoop::MachineLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 45 · prototype

```
llvm::MachineLoop::MachineLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919701"></a>

## llvm::MachineLoop::getTopBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 50 · prototype

```
MachineBasicBlock * llvm::MachineLoop::getTopBlock()
```

Комментарий исходника

```
getTopBlock - Return the "top" block in the loop, which is the first
block in the linear layout, ignoring any parts of the loop not
contiguous with the part the contains the header.
```

<a id="sym-1919702"></a>

## llvm::MachineLoop::getBottomBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 55 · prototype

```
MachineBasicBlock * llvm::MachineLoop::getBottomBlock()
```

Комментарий исходника

```
getBottomBlock - Return the "bottom" block in the loop, which is the last
block in the linear layout, ignoring any parts of the loop not
contiguous with the part the contains the header.
```

<a id="sym-1919703"></a>

## llvm::MachineLoop::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 57 · prototype

```
void llvm::MachineLoop::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919704"></a>

## llvm::MachineLoop::MachineLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 61 · function

```
llvm::MachineLoop::MachineLoop(MachineBasicBlock * MBB)
```

AST · строки 61–62

```
62 Инициализирует — : LoopBase<MachineBasicBlock, MachineLoop>(MBB)
62 Пустое тело функции.
```

<a id="sym-1919705"></a>

## llvm::MachineLoopInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 72 · prototype

```
void llvm::MachineLoopInfo::operator =(const MachineLoopInfo &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1919706"></a>

## llvm::MachineLoopInfo::MachineLoopInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 73 · prototype

```
llvm::MachineLoopInfo::MachineLoopInfo(const MachineLoopInfo &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1919707"></a>

## llvm::MachineLoopInfo::MachineLoopInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 78 · function

```
llvm::MachineLoopInfo::MachineLoopInfo()
```

AST · строки 78–80

```
78 Инициализирует — : MachineFunctionPass(ID)
79 Вызывает initializeMachineLoopInfoPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1919708"></a>

## llvm::MachineLoopInfo::getBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 82 · function

```
LoopInfoBase<MachineBasicBlock,MachineLoop> & llvm::MachineLoopInfo::getBase()
```

Границы Ctags · строки 82–82

```
82 Возвращает LI
```

<a id="sym-1919709"></a>

## llvm::MachineLoopInfo::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 88 · function

```
iterator llvm::MachineLoopInfo::begin() const
```

Возвращает результат LI.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает LI.begin()
```

<a id="sym-1919710"></a>

## llvm::MachineLoopInfo::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 89 · function

```
iterator llvm::MachineLoopInfo::end() const
```

Возвращает результат LI.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает LI.end()
```

<a id="sym-1919711"></a>

## llvm::MachineLoopInfo::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 90 · function

```
bool llvm::MachineLoopInfo::empty() const
```

Возвращает результат LI.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает LI.empty()
```

<a id="sym-1919712"></a>

## llvm::MachineLoopInfo::getLoopFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 95 · function

```
MachineLoop * llvm::MachineLoopInfo::getLoopFor(const MachineBasicBlock * BB) const
```

Возвращает результат LI.getLoopFor с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает LI.getLoopFor(BB)
```

<a id="sym-1919713"></a>

## llvm::MachineLoopInfo::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 101 · function

```
const MachineLoop * llvm::MachineLoopInfo::operator [](const MachineBasicBlock * BB) const
```

Возвращает результат LI.getLoopFor с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает LI.getLoopFor(BB)
```

<a id="sym-1919714"></a>

## llvm::MachineLoopInfo::getLoopDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 107 · function

```
unsigned llvm::MachineLoopInfo::getLoopDepth(const MachineBasicBlock * BB) const
```

Возвращает результат LI.getLoopDepth с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает LI.getLoopDepth(BB)
```

<a id="sym-1919715"></a>

## llvm::MachineLoopInfo::isLoopHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 112 · function

```
bool llvm::MachineLoopInfo::isLoopHeader(const MachineBasicBlock * BB) const
```

Возвращает результат LI.isLoopHeader с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–114

```
113 Возвращает LI.isLoopHeader(BB)
```

<a id="sym-1919716"></a>

## llvm::MachineLoopInfo::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 118 · prototype

```
bool llvm::MachineLoopInfo::runOnMachineFunction(MachineFunction & F)
```

Комментарий исходника

```
runOnFunction - Calculate the natural loop information.
```

<a id="sym-1919717"></a>

## llvm::MachineLoopInfo::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 120 · function

```
void llvm::MachineLoopInfo::releaseMemory()
```

Передаёт управление LI.releaseMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает LI.releaseMemory()
```

<a id="sym-1919718"></a>

## llvm::MachineLoopInfo::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 122 · prototype

```
void llvm::MachineLoopInfo::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919719"></a>

## llvm::MachineLoopInfo::removeLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 127 · function

```
MachineLoop * llvm::MachineLoopInfo::removeLoop(iterator I)
```

Возвращает результат LI.removeLoop с аргументами I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает LI.removeLoop(I)
```

<a id="sym-1919720"></a>

## llvm::MachineLoopInfo::changeLoopFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 132 · function

```
void llvm::MachineLoopInfo::changeLoopFor(MachineBasicBlock * BB,MachineLoop * L)
```

Передаёт управление LI.changeLoopFor с аргументами BB, L. Сам вызов записан как отдельная инструкция.

AST · строки 132–134

```
133 Вызывает LI.changeLoopFor(BB, L)
```

<a id="sym-1919721"></a>

## llvm::MachineLoopInfo::changeTopLevelLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 138 · function

```
void llvm::MachineLoopInfo::changeTopLevelLoop(MachineLoop * OldLoop,MachineLoop * NewLoop)
```

Передаёт управление LI.changeTopLevelLoop с аргументами OldLoop, NewLoop. Сам вызов записан как отдельная инструкция.

AST · строки 138–140

```
139 Вызывает LI.changeTopLevelLoop(OldLoop, NewLoop)
```

<a id="sym-1919722"></a>

## llvm::MachineLoopInfo::addTopLevelLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 144 · function

```
void llvm::MachineLoopInfo::addTopLevelLoop(MachineLoop * New)
```

Передаёт управление LI.addTopLevelLoop с аргументами New. Сам вызов записан как отдельная инструкция.

AST · строки 144–146

```
145 Вызывает LI.addTopLevelLoop(New)
```

<a id="sym-1919723"></a>

## llvm::MachineLoopInfo::removeBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 151 · function

```
void llvm::MachineLoopInfo::removeBlock(MachineBasicBlock * BB)
```

Передаёт управление LI.removeBlock с аргументами BB. Сам вызов записан как отдельная инструкция.

AST · строки 151–153

```
152 Вызывает LI.removeBlock(BB)
```

<a id="sym-1919724"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 162 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const MachineLoop * L)
```

AST · строки 162–162

```
162 Возвращает L
```

<a id="sym-1919725"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 163 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает N->begin()
```

<a id="sym-1919726"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 166 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает N->end()
```

<a id="sym-1919727"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 175 · function

```
NodeType * llvm::GraphTraits::getEntryNode(MachineLoop * L)
```

AST · строки 175–175

```
175 Возвращает L
```

<a id="sym-1919728"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 176 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–178

```
177 Возвращает N->begin()
```

<a id="sym-1919729"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineLoopInfo.h, строка 179 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает N->end()
```

<a id="sym-1919730"></a>

## llvm::MachinePointerInfo::MachinePointerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 45 · function

```
llvm::MachinePointerInfo::MachinePointerInfo(const Value * v=nullptr,int64_t offset=0)
```

AST · строки 45–46

```
46 Инициализирует — : V(v), Offset(offset)
46 Пустое тело функции.
```

<a id="sym-1919731"></a>

## llvm::MachinePointerInfo::MachinePointerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 48 · function

```
llvm::MachinePointerInfo::MachinePointerInfo(const PseudoSourceValue * v,int64_t offset=0)
```

AST · строки 48–50

```
50 Инициализирует — : V(v), Offset(offset)
50 Пустое тело функции.
```

<a id="sym-1919732"></a>

## llvm::MachinePointerInfo::getWithOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 52 · function

```
MachinePointerInfo llvm::MachinePointerInfo::getWithOffset(int64_t O) const
```

AST · строки 52–57

```
53 Если (V.isNull())
53   Возвращает MachinePointerInfo()
54 Если (V.is<const Value*>())
55   Возвращает MachinePointerInfo(V.get<const Value*>(), Offset+O)
56 Возвращает MachinePointerInfo(V.get<const PseudoSourceValue*>(), Offset+O)
```

<a id="sym-1919733"></a>

## llvm::MachinePointerInfo::getAddrSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 61 · prototype

```
unsigned llvm::MachinePointerInfo::getAddrSpace() const
```

Комментарий исходника

```
getAddrSpace - Return the LLVM IR address space number that this pointer
points into.
```

<a id="sym-1919734"></a>

## llvm::MachinePointerInfo::getConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 65 · prototype

```
MachinePointerInfo llvm::MachinePointerInfo::getConstantPool()
```

Комментарий исходника

```
getConstantPool - Return a MachinePointerInfo record that refers to the
constant pool.
```

<a id="sym-1919735"></a>

## llvm::MachinePointerInfo::getFixedStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 69 · prototype

```
MachinePointerInfo llvm::MachinePointerInfo::getFixedStack(int FI,int64_t offset=0)
```

Комментарий исходника

```
getFixedStack - Return a MachinePointerInfo record that refers to the
the specified FrameIndex.
```

<a id="sym-1919736"></a>

## llvm::MachinePointerInfo::getJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 73 · prototype

```
MachinePointerInfo llvm::MachinePointerInfo::getJumpTable()
```

Комментарий исходника

```
getJumpTable - Return a MachinePointerInfo record that refers to a
jump table entry.
```

<a id="sym-1919737"></a>

## llvm::MachinePointerInfo::getGOT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 77 · prototype

```
MachinePointerInfo llvm::MachinePointerInfo::getGOT()
```

Комментарий исходника

```
getGOT - Return a MachinePointerInfo record that refers to a
GOT entry.
```

<a id="sym-1919738"></a>

## llvm::MachinePointerInfo::getStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 80 · prototype

```
MachinePointerInfo llvm::MachinePointerInfo::getStack(int64_t Offset)
```

Комментарий исходника

```
getStack - stack pointer relative access.
```

<a id="sym-1919739"></a>

## llvm::MachineMemOperand::MachineMemOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 120 · prototype

```
llvm::MachineMemOperand::MachineMemOperand(MachinePointerInfo PtrInfo,unsigned flags,uint64_t s,unsigned base_alignment,const AAMDNodes & AAInfo=AAMDNodes (),const MDNode * Ranges=nullptr)
```

Комментарий исходника

```
MachineMemOperand - Construct an MachineMemOperand object with the
specified PtrInfo, flags, size, and base alignment.
```

<a id="sym-1919740"></a>

## llvm::MachineMemOperand::getPointerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 125 · function

```
const MachinePointerInfo & llvm::MachineMemOperand::getPointerInfo() const
```

Границы Ctags · строки 125–125

```
125 Возвращает PtrInfo
```

<a id="sym-1919741"></a>

## llvm::MachineMemOperand::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 134 · function

```
const Value * llvm::MachineMemOperand::getValue() const
```

AST · строки 134–134

```
134 Возвращает PtrInfo.V.dyn_cast<const Value*>()
```

<a id="sym-1919742"></a>

## llvm::MachineMemOperand::getPseudoValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 136 · function

```
const PseudoSourceValue * llvm::MachineMemOperand::getPseudoValue() const
```

AST · строки 136–138

```
137 Возвращает PtrInfo.V.dyn_cast<const PseudoSourceValue*>()
```

<a id="sym-1919743"></a>

## llvm::MachineMemOperand::getOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 140 · function

```
const void * llvm::MachineMemOperand::getOpaqueValue() const
```

Возвращает результат PtrInfo.V.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает PtrInfo.V.getOpaqueValue()
```

<a id="sym-1919744"></a>

## llvm::MachineMemOperand::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 143 · function

```
unsigned int llvm::MachineMemOperand::getFlags() const
```

AST · строки 143–143

```
143 Возвращает Flags & ((1 << MOMaxBits) - 1)
```

<a id="sym-1919745"></a>

## llvm::MachineMemOperand::setFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 146 · function

```
void llvm::MachineMemOperand::setFlags(unsigned f)
```

AST · строки 146–146

```
146 Обновляет Flags операцией |= с (f & ((1 << MOMaxBits) - 1))
```

<a id="sym-1919746"></a>

## llvm::MachineMemOperand::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 151 · function

```
int64_t llvm::MachineMemOperand::getOffset() const
```

AST · строки 151–151

```
151 Возвращает PtrInfo.Offset
```

<a id="sym-1919747"></a>

## llvm::MachineMemOperand::getAddrSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 153 · function

```
unsigned llvm::MachineMemOperand::getAddrSpace() const
```

Возвращает результат PtrInfo.getAddrSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает PtrInfo.getAddrSpace()
```

<a id="sym-1919748"></a>

## llvm::MachineMemOperand::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 156 · function

```
uint64_t llvm::MachineMemOperand::getSize() const
```

AST · строки 156–156

```
156 Возвращает Size
```

<a id="sym-1919749"></a>

## llvm::MachineMemOperand::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 160 · prototype

```
uint64_t llvm::MachineMemOperand::getAlignment() const
```

Комментарий исходника

```
getAlignment - Return the minimum known alignment in bytes of the
actual memory reference.
```

<a id="sym-1919750"></a>

## llvm::MachineMemOperand::getBaseAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 164 · function

```
uint64_t llvm::MachineMemOperand::getBaseAlignment() const
```

AST · строки 164–164

```
164 Возвращает (1u << (Flags >> MOMaxBits)) >> 1
```

<a id="sym-1919751"></a>

## llvm::MachineMemOperand::getAAInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 167 · function

```
AAMDNodes llvm::MachineMemOperand::getAAInfo() const
```

AST · строки 167–167

```
167 Возвращает AAInfo
```

<a id="sym-1919752"></a>

## llvm::MachineMemOperand::getRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 170 · function

```
const MDNode * llvm::MachineMemOperand::getRanges() const
```

AST · строки 170–170

```
170 Возвращает Ranges
```

<a id="sym-1919753"></a>

## llvm::MachineMemOperand::isLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 172 · function

```
bool llvm::MachineMemOperand::isLoad() const
```

AST · строки 172–172

```
172 Возвращает Flags & MOLoad
```

<a id="sym-1919754"></a>

## llvm::MachineMemOperand::isStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 173 · function

```
bool llvm::MachineMemOperand::isStore() const
```

AST · строки 173–173

```
173 Возвращает Flags & MOStore
```

<a id="sym-1919755"></a>

## llvm::MachineMemOperand::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 174 · function

```
bool llvm::MachineMemOperand::isVolatile() const
```

AST · строки 174–174

```
174 Возвращает Flags & MOVolatile
```

<a id="sym-1919756"></a>

## llvm::MachineMemOperand::isNonTemporal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 175 · function

```
bool llvm::MachineMemOperand::isNonTemporal() const
```

AST · строки 175–175

```
175 Возвращает Flags & MONonTemporal
```

<a id="sym-1919757"></a>

## llvm::MachineMemOperand::isInvariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 176 · function

```
bool llvm::MachineMemOperand::isInvariant() const
```

AST · строки 176–176

```
176 Возвращает Flags & MOInvariant
```

<a id="sym-1919758"></a>

## llvm::MachineMemOperand::isUnordered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 185 · function

```
bool llvm::MachineMemOperand::isUnordered() const
```

AST · строки 185–185

```
185 Возвращает !isVolatile()
```

<a id="sym-1919759"></a>

## llvm::MachineMemOperand::refineAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 190 · prototype

```
void llvm::MachineMemOperand::refineAlignment(const MachineMemOperand * MMO)
```

Комментарий исходника

```
refineAlignment - Update this MachineMemOperand to reflect the alignment
of MMO, if it has a greater alignment. This must only be used when the
new alignment applies to all users of this MachineMemOperand.
```

<a id="sym-1919760"></a>

## llvm::MachineMemOperand::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 195 · function

```
void llvm::MachineMemOperand::setValue(const Value * NewSV)
```

Выполняет присваивание PtrInfo.V из NewSV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–195

```
195 Записывает в PtrInfo.V значение NewSV
```

<a id="sym-1919761"></a>

## llvm::MachineMemOperand::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 196 · function

```
void llvm::MachineMemOperand::setValue(const PseudoSourceValue * NewSV)
```

Выполняет присваивание PtrInfo.V из NewSV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в PtrInfo.V значение NewSV
```

<a id="sym-1919762"></a>

## llvm::MachineMemOperand::setOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 197 · function

```
void llvm::MachineMemOperand::setOffset(int64_t NewOffset)
```

Выполняет присваивание PtrInfo.Offset из NewOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–197

```
197 Записывает в PtrInfo.Offset значение NewOffset
```

<a id="sym-1919763"></a>

## llvm::MachineMemOperand::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 201 · prototype

```
void llvm::MachineMemOperand::Profile(FoldingSetNodeID & ID) const
```

Комментарий исходника

```
Profile - Gather unique data for the object.
```

<a id="sym-1919764"></a>

## llvm::MachineMemOperand::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 205 · prototype

```
void llvm::MachineMemOperand::print(raw_ostream & OS) const
```

Комментарий исходника

```
Support for operator<<.
@{
```

<a id="sym-1919765"></a>

## llvm::MachineMemOperand::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 206 · prototype

```
void llvm::MachineMemOperand::print(raw_ostream & OS,ModuleSlotTracker & MST) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919766"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 209 · function

```
bool llvm::operator ==(const MachineMemOperand & LHS,const MachineMemOperand & RHS)
```

AST · строки 209–220

```
211 Возвращает LHS.getValue() == RHS.getValue() && LHS.getPseudoValue() == RHS.getPseudoValue() && LHS.getSize() == RHS.getSize() && LHS.getOffset() == RHS.getOffset() && LHS.getFlags() == RHS.getFlags() && LHS.getAAInfo() == RHS.getAAInfo() && LHS.getRanges() == RHS.getRanges() && LHS.getAlignment() == RHS.getAlignment() && LHS.getAddrSpace() == RHS.getAddrSpace()
```

<a id="sym-1919767"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 222 · function

```
bool llvm::operator !=(const MachineMemOperand & LHS,const MachineMemOperand & RHS)
```

AST · строки 222–225

```
224 Возвращает !(LHS == RHS)
```

<a id="sym-1919768"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineMemOperand.h, строка 228 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineMemOperand & MRO)
```

Границы Ctags · строки 228–231

```
229 Вызывает MRO.print(OS)
230 Возвращает OS
```

<a id="sym-1919769"></a>

## llvm::LandingPadInfo::LandingPadInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 86 · function

```
llvm::LandingPadInfo::LandingPadInfo(MachineBasicBlock * MBB)
```

AST · строки 86–88

```
87 Инициализирует — : LandingPadBlock(MBB), LandingPadLabel(nullptr), Personality(nullptr), WinEHState(-1)
88 Пустое тело функции.
```

<a id="sym-1919770"></a>

## llvm::MachineModuleInfoImpl::~MachineModuleInfoImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 100 · prototype

```
llvm::MachineModuleInfoImpl::~MachineModuleInfoImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919771"></a>

## llvm::MachineModuleInfoImpl::getSortedStubs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 106 · prototype

```
SymbolListTy llvm::MachineModuleInfoImpl::getSortedStubs(DenseMap<MCSymbol *,StubValueTy> &)
```

Комментарий исходника

```
Return the entries from a DenseMap in a deterministic sorted orer.
Clears the map.
```

<a id="sym-1919772"></a>

## llvm::MachineModuleInfo::VariableDbgInfo::VariableDbgInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 196 · function

```
llvm::MachineModuleInfo::VariableDbgInfo::VariableDbgInfo(const DILocalVariable * Var,const DIExpression * Expr,unsigned Slot,const DILocation * Loc)
```

AST · строки 196–198

```
198 Инициализирует — : Var(Var), Expr(Expr), Slot(Slot), Loc(Loc)
198 Пустое тело функции.
```

<a id="sym-1919773"></a>

## llvm::MachineModuleInfo::MachineModuleInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 203 · prototype

```
llvm::MachineModuleInfo::MachineModuleInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919774"></a>

## llvm::MachineModuleInfo::MachineModuleInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 205 · prototype

```
llvm::MachineModuleInfo::MachineModuleInfo(const MCAsmInfo & MAI,const MCRegisterInfo & MRI,const MCObjectFileInfo * MOFI)
```

Комментарий исходника

```
Real constructor.
```

<a id="sym-1919775"></a>

## llvm::MachineModuleInfo::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 210 · prototype

```
bool llvm::MachineModuleInfo::doInitialization(Module &)
```

Комментарий исходника

```
Initialization and Finalization
```

<a id="sym-1919776"></a>

## llvm::MachineModuleInfo::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 211 · prototype

```
bool llvm::MachineModuleInfo::doFinalization(Module &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919777"></a>

## llvm::MachineModuleInfo::EndFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 215 · prototype

```
void llvm::MachineModuleInfo::EndFunction()
```

Комментарий исходника

```
EndFunction - Discard function meta information.
```

<a id="sym-1919778"></a>

## llvm::MachineModuleInfo::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 217 · function

```
const MCContext & llvm::MachineModuleInfo::getContext() const
```

Границы Ctags · строки 217–217

```
217 Возвращает Context
```

<a id="sym-1919779"></a>

## llvm::MachineModuleInfo::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 218 · function

```
MCContext & llvm::MachineModuleInfo::getContext()
```

Границы Ctags · строки 218–218

```
218 Возвращает Context
```

<a id="sym-1919780"></a>

## llvm::MachineModuleInfo::setModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 220 · function

```
void llvm::MachineModuleInfo::setModule(const Module * M)
```

Выполняет присваивание TheModule из M. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в TheModule значение M
```

<a id="sym-1919781"></a>

## llvm::MachineModuleInfo::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 221 · function

```
const Module * llvm::MachineModuleInfo::getModule() const
```

AST · строки 221–221

```
221 Возвращает TheModule
```

<a id="sym-1919782"></a>

## llvm::MachineModuleInfo::getWinEHParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 223 · prototype

```
const Function * llvm::MachineModuleInfo::getWinEHParent(const Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919783"></a>

## llvm::MachineModuleInfo::getWinEHFuncInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 224 · prototype

```
WinEHFuncInfo & llvm::MachineModuleInfo::getWinEHFuncInfo(const Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919784"></a>

## llvm::MachineModuleInfo::hasWinEHFuncInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 225 · function

```
bool llvm::MachineModuleInfo::hasWinEHFuncInfo(const Function * F) const
```

AST · строки 225–227

```
226 Возвращает FuncInfoMap.count(getWinEHParent(F)) > 0
```

<a id="sym-1919785"></a>

## llvm::MachineModuleInfo::getObjFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 233 · function

```
Ty & llvm::MachineModuleInfo::getObjFileInfo()
```

Границы Ctags · строки 233–237

```
234 Если (ObjFileMMI == nullptr)
235   Записывает в ObjFileMMI значение new Ty(*this)
236 Возвращает *static_cast<Ty*>(ObjFileMMI)
```

<a id="sym-1919786"></a>

## llvm::MachineModuleInfo::getObjFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 240 · function

```
const Ty & llvm::MachineModuleInfo::getObjFileInfo() const
```

Границы Ctags · строки 240–242

```
241 Возвращает const_cast<MachineModuleInfo*>(this)->getObjFileInfo<Ty>()
```

<a id="sym-1919787"></a>

## llvm::MachineModuleInfo::hasDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 246 · function

```
bool llvm::MachineModuleInfo::hasDebugInfo() const
```

AST · строки 246–246

```
246 Возвращает DbgInfoAvailable
```

<a id="sym-1919788"></a>

## llvm::MachineModuleInfo::setDebugInfoAvailability

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 247 · function

```
void llvm::MachineModuleInfo::setDebugInfoAvailability(bool avail)
```

Выполняет присваивание DbgInfoAvailable из avail. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–247

```
247 Записывает в DbgInfoAvailable значение avail
```

<a id="sym-1919789"></a>

## llvm::MachineModuleInfo::callsEHReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 249 · function

```
bool llvm::MachineModuleInfo::callsEHReturn() const
```

AST · строки 249–249

```
249 Возвращает CallsEHReturn
```

<a id="sym-1919790"></a>

## llvm::MachineModuleInfo::setCallsEHReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 250 · function

```
void llvm::MachineModuleInfo::setCallsEHReturn(bool b)
```

Выполняет присваивание CallsEHReturn из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–250

```
250 Записывает в CallsEHReturn значение b
```

<a id="sym-1919791"></a>

## llvm::MachineModuleInfo::callsUnwindInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 252 · function

```
bool llvm::MachineModuleInfo::callsUnwindInit() const
```

AST · строки 252–252

```
252 Возвращает CallsUnwindInit
```

<a id="sym-1919792"></a>

## llvm::MachineModuleInfo::setCallsUnwindInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 253 · function

```
void llvm::MachineModuleInfo::setCallsUnwindInit(bool b)
```

Выполняет присваивание CallsUnwindInit из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–253

```
253 Записывает в CallsUnwindInit значение b
```

<a id="sym-1919793"></a>

## llvm::MachineModuleInfo::usesVAFloatArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 255 · function

```
bool llvm::MachineModuleInfo::usesVAFloatArgument() const
```

AST · строки 255–257

```
256 Возвращает UsesVAFloatArgument
```

<a id="sym-1919794"></a>

## llvm::MachineModuleInfo::setUsesVAFloatArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 259 · function

```
void llvm::MachineModuleInfo::setUsesVAFloatArgument(bool b)
```

Выполняет присваивание UsesVAFloatArgument из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–261

```
260 Записывает в UsesVAFloatArgument значение b
```

<a id="sym-1919795"></a>

## llvm::MachineModuleInfo::usesMorestackAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 263 · function

```
bool llvm::MachineModuleInfo::usesMorestackAddr() const
```

AST · строки 263–265

```
264 Возвращает UsesMorestackAddr
```

<a id="sym-1919796"></a>

## llvm::MachineModuleInfo::setUsesMorestackAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 267 · function

```
void llvm::MachineModuleInfo::setUsesMorestackAddr(bool b)
```

Выполняет присваивание UsesMorestackAddr из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–269

```
268 Записывает в UsesMorestackAddr значение b
```

<a id="sym-1919797"></a>

## llvm::MachineModuleInfo::getFrameInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 274 · function

```
const std::vector<MCCFIInstruction> & llvm::MachineModuleInfo::getFrameInstructions() const
```

Границы Ctags · строки 274–276

```
275 Возвращает FrameInstructions
```

<a id="sym-1919798"></a>

## llvm::MachineModuleInfo::addFrameInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 279 · function

```
unsigned LLVM_ATTRIBUTE_UNUSED_RESULT llvm::MachineModuleInfo::addFrameInst(const MCCFIInstruction & Inst)
```

AST · строки 279–282

```
280 Вызывает FrameInstructions.push_back(Inst)
281 Возвращает FrameInstructions.size() - 1
```

<a id="sym-1919799"></a>

## llvm::MachineModuleInfo::getAddrLabelSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 287 · function

```
MCSymbol * llvm::MachineModuleInfo::getAddrLabelSymbol(const BasicBlock * BB)
```

AST · строки 287–289

```
288 Возвращает getAddrLabelSymbolToEmit(BB).front()
```

<a id="sym-1919800"></a>

## llvm::MachineModuleInfo::getAddrLabelSymbolToEmit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 294 · prototype

```
ArrayRef<MCSymbol * > llvm::MachineModuleInfo::getAddrLabelSymbolToEmit(const BasicBlock * BB)
```

Комментарий исходника

```
getAddrLabelSymbolToEmit - Return the symbol to be used for the specified
basic block when its address is taken.  If other blocks were RAUW'd to
this one, we may have to emit them as well, return the whole set.
```

<a id="sym-1919801"></a>

## llvm::MachineModuleInfo::takeDeletedSymbolsForFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 300 · prototype

```
void llvm::MachineModuleInfo::takeDeletedSymbolsForFunction(const Function * F,std::vector<MCSymbol * > & Result)
```

Комментарий исходника

```
takeDeletedSymbolsForFunction - If the specified function has had any
references to address-taken blocks generated, but the block got deleted,
return the symbol now so we can emit it.  This prevents emitting a
reference to a symbol that has no definition.
```

<a id="sym-1919802"></a>

## llvm::MachineModuleInfo::getOrCreateLandingPadInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 308 · prototype

```
LandingPadInfo & llvm::MachineModuleInfo::getOrCreateLandingPadInfo(MachineBasicBlock * LandingPad)
```

Комментарий исходника

```
getOrCreateLandingPadInfo - Find or create an LandingPadInfo for the
specified MachineBasicBlock.
```

<a id="sym-1919803"></a>

## llvm::MachineModuleInfo::addInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 312 · prototype

```
void llvm::MachineModuleInfo::addInvoke(MachineBasicBlock * LandingPad,MCSymbol * BeginLabel,MCSymbol * EndLabel)
```

Комментарий исходника

```
addInvoke - Provide the begin and end labels of an invoke style call and
associate it with a try landing pad block.
```

<a id="sym-1919804"></a>

## llvm::MachineModuleInfo::addLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 317 · prototype

```
MCSymbol * llvm::MachineModuleInfo::addLandingPad(MachineBasicBlock * LandingPad)
```

Комментарий исходника

```
addLandingPad - Add a new panding pad.  Returns the label ID for the
landing pad entry.
```

<a id="sym-1919805"></a>

## llvm::MachineModuleInfo::addPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 321 · prototype

```
void llvm::MachineModuleInfo::addPersonality(MachineBasicBlock * LandingPad,const Function * Personality)
```

Комментарий исходника

```
addPersonality - Provide the personality function for the exception
information.
```

<a id="sym-1919806"></a>

## llvm::MachineModuleInfo::addPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 323 · prototype

```
void llvm::MachineModuleInfo::addPersonality(const Function * Personality)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919807"></a>

## llvm::MachineModuleInfo::addWinEHState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 325 · prototype

```
void llvm::MachineModuleInfo::addWinEHState(MachineBasicBlock * LandingPad,int State)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919808"></a>

## llvm::MachineModuleInfo::getPersonalityIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 329 · prototype

```
unsigned llvm::MachineModuleInfo::getPersonalityIndex() const
```

Комментарий исходника

```
getPersonalityIndex - Get index of the current personality function inside
Personalitites array
```

<a id="sym-1919809"></a>

## llvm::MachineModuleInfo::getPersonalities

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 332 · function

```
const std::vector<const Function * > & llvm::MachineModuleInfo::getPersonalities() const
```

Границы Ctags · строки 332–334

```
333 Возвращает Personalities
```

<a id="sym-1919810"></a>

## llvm::MachineModuleInfo::addCatchTypeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 338 · prototype

```
void llvm::MachineModuleInfo::addCatchTypeInfo(MachineBasicBlock * LandingPad,ArrayRef<const GlobalValue * > TyInfo)
```

Комментарий исходника

```
addCatchTypeInfo - Provide the catch typeinfo for a landing pad.
```

<a id="sym-1919811"></a>

## llvm::MachineModuleInfo::addFilterTypeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 343 · prototype

```
void llvm::MachineModuleInfo::addFilterTypeInfo(MachineBasicBlock * LandingPad,ArrayRef<const GlobalValue * > TyInfo)
```

Комментарий исходника

```
addFilterTypeInfo - Provide the filter typeinfo for a landing pad.
```

<a id="sym-1919812"></a>

## llvm::MachineModuleInfo::addCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 348 · prototype

```
void llvm::MachineModuleInfo::addCleanup(MachineBasicBlock * LandingPad)
```

Комментарий исходника

```
addCleanup - Add a cleanup action for a landing pad.
```

<a id="sym-1919813"></a>

## llvm::MachineModuleInfo::addSEHCatchHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 350 · prototype

```
void llvm::MachineModuleInfo::addSEHCatchHandler(MachineBasicBlock * LandingPad,const Function * Filter,const BlockAddress * RecoverLabel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919814"></a>

## llvm::MachineModuleInfo::addSEHCleanupHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 353 · prototype

```
void llvm::MachineModuleInfo::addSEHCleanupHandler(MachineBasicBlock * LandingPad,const Function * Cleanup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919815"></a>

## llvm::MachineModuleInfo::getTypeIDFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 358 · prototype

```
unsigned llvm::MachineModuleInfo::getTypeIDFor(const GlobalValue * TI)
```

Комментарий исходника

```
getTypeIDFor - Return the type id for the specified typeinfo.  This is
function wide.
```

<a id="sym-1919816"></a>

## llvm::MachineModuleInfo::getFilterIDFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 362 · prototype

```
int llvm::MachineModuleInfo::getFilterIDFor(std::vector<unsigned> & TyIds)
```

Комментарий исходника

```
getFilterIDFor - Return the id of the filter encoded by TyIds.  This is
function wide.
```

<a id="sym-1919817"></a>

## llvm::MachineModuleInfo::TidyLandingPads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 366 · prototype

```
void llvm::MachineModuleInfo::TidyLandingPads(DenseMap<MCSymbol *,uintptr_t> * LPMap=nullptr)
```

Комментарий исходника

```
TidyLandingPads - Remap landing pad labels and remove any deleted landing
pads.
```

<a id="sym-1919818"></a>

## llvm::MachineModuleInfo::getLandingPads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 370 · function

```
const std::vector<LandingPadInfo> & llvm::MachineModuleInfo::getLandingPads() const
```

Границы Ctags · строки 370–372

```
371 Возвращает LandingPads
```

<a id="sym-1919819"></a>

## llvm::MachineModuleInfo::setCallSiteLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 376 · prototype

```
void llvm::MachineModuleInfo::setCallSiteLandingPad(MCSymbol * Sym,ArrayRef<unsigned> Sites)
```

Комментарий исходника

```
setCallSiteLandingPad - Map the landing pad's EH symbol to the call
site indexes.
```

<a id="sym-1919820"></a>

## llvm::MachineModuleInfo::getCallSiteLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 380 · function

```
SmallVectorImpl<unsigned> & llvm::MachineModuleInfo::getCallSiteLandingPad(MCSymbol * Sym)
```

Границы Ctags · строки 380–384

```
381 Вызывает assert(hasCallSiteLandingPad(Sym) && "missing call site number for landing pad!")
383 Возвращает LPadToCallSiteMap[Sym]
```

<a id="sym-1919821"></a>

## llvm::MachineModuleInfo::hasCallSiteLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 388 · function

```
bool llvm::MachineModuleInfo::hasCallSiteLandingPad(MCSymbol * Sym)
```

AST · строки 388–390

```
389 Возвращает !LPadToCallSiteMap[Sym].empty()
```

<a id="sym-1919822"></a>

## llvm::MachineModuleInfo::setCallSiteBeginLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 393 · function

```
void llvm::MachineModuleInfo::setCallSiteBeginLabel(MCSymbol * BeginLabel,unsigned Site)
```

AST · строки 393–395

```
394 Записывает в CallSiteMap[BeginLabel] значение Site
```

<a id="sym-1919823"></a>

## llvm::MachineModuleInfo::getCallSiteBeginLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 398 · function

```
unsigned llvm::MachineModuleInfo::getCallSiteBeginLabel(MCSymbol * BeginLabel)
```

AST · строки 398–402

```
399 Вызывает assert(hasCallSiteBeginLabel(BeginLabel) && "Missing call site number for EH_LABEL!")
401 Возвращает CallSiteMap[BeginLabel]
```

<a id="sym-1919824"></a>

## llvm::MachineModuleInfo::hasCallSiteBeginLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 406 · function

```
bool llvm::MachineModuleInfo::hasCallSiteBeginLabel(MCSymbol * BeginLabel)
```

AST · строки 406–408

```
407 Возвращает CallSiteMap[BeginLabel] != 0
```

<a id="sym-1919825"></a>

## llvm::MachineModuleInfo::setCurrentCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 411 · function

```
void llvm::MachineModuleInfo::setCurrentCallSite(unsigned Site)
```

Выполняет присваивание CurCallSite из Site. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 411–411

```
411 Записывает в CurCallSite значение Site
```

<a id="sym-1919826"></a>

## llvm::MachineModuleInfo::getCurrentCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 415 · function

```
unsigned llvm::MachineModuleInfo::getCurrentCallSite()
```

AST · строки 415–415

```
415 Возвращает CurCallSite
```

<a id="sym-1919827"></a>

## llvm::MachineModuleInfo::getTypeInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 419 · function

```
const std::vector<const GlobalValue * > & llvm::MachineModuleInfo::getTypeInfos() const
```

Границы Ctags · строки 419–421

```
420 Возвращает TypeInfos
```

<a id="sym-1919828"></a>

## llvm::MachineModuleInfo::getFilterIds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 425 · function

```
const std::vector<unsigned> & llvm::MachineModuleInfo::getFilterIds() const
```

Границы Ctags · строки 425–427

```
426 Возвращает FilterIds
```

<a id="sym-1919829"></a>

## llvm::MachineModuleInfo::getPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 431 · prototype

```
const Function * llvm::MachineModuleInfo::getPersonality() const
```

Комментарий исходника

```
getPersonality - Return a personality function if available.  The presence
of one is required to emit exception handling info.
```

<a id="sym-1919830"></a>

## llvm::MachineModuleInfo::getPersonalityType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 434 · prototype

```
EHPersonality llvm::MachineModuleInfo::getPersonalityType()
```

Комментарий исходника

```
Classify the personality function amongst known EH styles.
```

<a id="sym-1919831"></a>

## llvm::MachineModuleInfo::setVariableDbgInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 438 · function

```
void llvm::MachineModuleInfo::setVariableDbgInfo(const DILocalVariable * Var,const DIExpression * Expr,unsigned Slot,const DILocation * Loc)
```

Передаёт управление VariableDbgInfos.emplace_back с аргументами Var, Expr, Slot, Loc. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает VariableDbgInfos.emplace_back(Var, Expr, Slot, Loc)
```

<a id="sym-1919832"></a>

## llvm::MachineModuleInfo::getVariableDbgInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfo.h, строка 443 · function

```
VariableDbgInfoMapTy & llvm::MachineModuleInfo::getVariableDbgInfo()
```

Границы Ctags · строки 443–443

```
443 Возвращает VariableDbgInfos
```

<a id="sym-1919833"></a>

## llvm::MachineModuleInfoMachO::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 41 · prototype

```
void llvm::MachineModuleInfoMachO::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919834"></a>

## llvm::MachineModuleInfoMachO::MachineModuleInfoMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 43 · function

```
llvm::MachineModuleInfoMachO::MachineModuleInfoMachO(const MachineModuleInfo &)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1919835"></a>

## llvm::MachineModuleInfoMachO::getFnStubEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 45 · function

```
StubValueTy & llvm::MachineModuleInfoMachO::getFnStubEntry(MCSymbol * Sym)
```

Границы Ctags · строки 45–48

```
46 Вызывает assert(Sym && "Key cannot be null")
47 Возвращает FnStubs[Sym]
```

<a id="sym-1919836"></a>

## llvm::MachineModuleInfoMachO::getGVStubEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 50 · function

```
StubValueTy & llvm::MachineModuleInfoMachO::getGVStubEntry(MCSymbol * Sym)
```

Границы Ctags · строки 50–53

```
51 Вызывает assert(Sym && "Key cannot be null")
52 Возвращает GVStubs[Sym]
```

<a id="sym-1919837"></a>

## llvm::MachineModuleInfoMachO::getHiddenGVStubEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 55 · function

```
StubValueTy & llvm::MachineModuleInfoMachO::getHiddenGVStubEntry(MCSymbol * Sym)
```

Границы Ctags · строки 55–58

```
56 Вызывает assert(Sym && "Key cannot be null")
57 Возвращает HiddenGVStubs[Sym]
```

<a id="sym-1919838"></a>

## llvm::MachineModuleInfoMachO::GetFnStubList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 61 · function

```
SymbolListTy llvm::MachineModuleInfoMachO::GetFnStubList()
```

Возвращает результат getSortedStubs с аргументами FnStubs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает getSortedStubs(FnStubs)
```

<a id="sym-1919839"></a>

## llvm::MachineModuleInfoMachO::GetGVStubList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 64 · function

```
SymbolListTy llvm::MachineModuleInfoMachO::GetGVStubList()
```

Возвращает результат getSortedStubs с аргументами GVStubs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает getSortedStubs(GVStubs)
```

<a id="sym-1919840"></a>

## llvm::MachineModuleInfoMachO::GetHiddenGVStubList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 67 · function

```
SymbolListTy llvm::MachineModuleInfoMachO::GetHiddenGVStubList()
```

Возвращает результат getSortedStubs с аргументами HiddenGVStubs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает getSortedStubs(HiddenGVStubs)
```

<a id="sym-1919841"></a>

## llvm::MachineModuleInfoELF::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 79 · prototype

```
void llvm::MachineModuleInfoELF::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919842"></a>

## llvm::MachineModuleInfoELF::MachineModuleInfoELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 81 · function

```
llvm::MachineModuleInfoELF::MachineModuleInfoELF(const MachineModuleInfo &)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1919843"></a>

## llvm::MachineModuleInfoELF::getGVStubEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 83 · function

```
StubValueTy & llvm::MachineModuleInfoELF::getGVStubEntry(MCSymbol * Sym)
```

Границы Ctags · строки 83–86

```
84 Вызывает assert(Sym && "Key cannot be null")
85 Возвращает GVStubs[Sym]
```

<a id="sym-1919844"></a>

## llvm::MachineModuleInfoELF::GetGVStubList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineModuleInfoImpls.h, строка 90 · function

```
SymbolListTy llvm::MachineModuleInfoELF::GetGVStubList()
```

Возвращает результат getSortedStubs с аргументами GVStubs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает getSortedStubs(GVStubs)
```

<a id="sym-1919845"></a>

## llvm::MachineOperand::MachineOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 184 · function

```
llvm::MachineOperand::MachineOperand(MachineOperandType K)
```

AST · строки 184–185

```
185 Инициализирует — : OpKind(K), SubReg_TargetFlags(0), ParentMI(nullptr)
185 Пустое тело функции.
```

<a id="sym-1919846"></a>

## llvm::MachineOperand::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 189 · function

```
MachineOperandType llvm::MachineOperand::getType() const
```

AST · строки 189–189

```
189 Возвращает (MachineOperandType)OpKind
```

<a id="sym-1919847"></a>

## llvm::MachineOperand::getTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 191 · function

```
unsigned llvm::MachineOperand::getTargetFlags() const
```

AST · строки 191–193

```
192 Возвращает isReg() ? 0 : SubReg_TargetFlags
```

<a id="sym-1919848"></a>

## llvm::MachineOperand::setTargetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 194 · function

```
void llvm::MachineOperand::setTargetFlags(unsigned F)
```

AST · строки 194–198

```
195 Вызывает assert(!isReg() && "Register operands can't have target flags")
196 Записывает в SubReg_TargetFlags значение F
197 Вызывает assert(SubReg_TargetFlags == F && "Target flags out of range")
```

<a id="sym-1919849"></a>

## llvm::MachineOperand::addTargetFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 199 · function

```
void llvm::MachineOperand::addTargetFlag(unsigned F)
```

AST · строки 199–203

```
200 Вызывает assert(!isReg() && "Register operands can't have target flags")
201 Обновляет SubReg_TargetFlags операцией |= с F
202 Вызывает assert((SubReg_TargetFlags & F) && "Target flags out of range")
```

<a id="sym-1919850"></a>

## llvm::MachineOperand::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 208 · function

```
MachineInstr * llvm::MachineOperand::getParent()
```

AST · строки 208–208

```
208 Возвращает ParentMI
```

<a id="sym-1919851"></a>

## llvm::MachineOperand::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 209 · function

```
const MachineInstr * llvm::MachineOperand::getParent() const
```

AST · строки 209–209

```
209 Возвращает ParentMI
```

<a id="sym-1919852"></a>

## llvm::MachineOperand::clearParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 219 · function

```
void llvm::MachineOperand::clearParent()
```

Выполняет присваивание ParentMI из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–219

```
219 Записывает в ParentMI значение nullptr
```

<a id="sym-1919853"></a>

## llvm::MachineOperand::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 221 · prototype

```
void llvm::MachineOperand::print(raw_ostream & os,const TargetRegisterInfo * TRI=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919854"></a>

## llvm::MachineOperand::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 222 · prototype

```
void llvm::MachineOperand::print(raw_ostream & os,ModuleSlotTracker & MST,const TargetRegisterInfo * TRI=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919855"></a>

## llvm::MachineOperand::isReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 230 · function

```
bool llvm::MachineOperand::isReg() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_Register.

AST · строки 230–230

```
230 Возвращает OpKind == MO_Register
```

<a id="sym-1919856"></a>

## llvm::MachineOperand::isImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 232 · function

```
bool llvm::MachineOperand::isImm() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_Immediate.

AST · строки 232–232

```
232 Возвращает OpKind == MO_Immediate
```

<a id="sym-1919857"></a>

## llvm::MachineOperand::isCImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 234 · function

```
bool llvm::MachineOperand::isCImm() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_CImmediate.

AST · строки 234–234

```
234 Возвращает OpKind == MO_CImmediate
```

<a id="sym-1919858"></a>

## llvm::MachineOperand::isFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 236 · function

```
bool llvm::MachineOperand::isFPImm() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_FPImmediate.

AST · строки 236–236

```
236 Возвращает OpKind == MO_FPImmediate
```

<a id="sym-1919859"></a>

## llvm::MachineOperand::isMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 238 · function

```
bool llvm::MachineOperand::isMBB() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_MachineBasicBlock.

AST · строки 238–238

```
238 Возвращает OpKind == MO_MachineBasicBlock
```

<a id="sym-1919860"></a>

## llvm::MachineOperand::isFI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 240 · function

```
bool llvm::MachineOperand::isFI() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_FrameIndex.

AST · строки 240–240

```
240 Возвращает OpKind == MO_FrameIndex
```

<a id="sym-1919861"></a>

## llvm::MachineOperand::isCPI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 242 · function

```
bool llvm::MachineOperand::isCPI() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_ConstantPoolIndex.

AST · строки 242–242

```
242 Возвращает OpKind == MO_ConstantPoolIndex
```

<a id="sym-1919862"></a>

## llvm::MachineOperand::isTargetIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 244 · function

```
bool llvm::MachineOperand::isTargetIndex() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_TargetIndex.

AST · строки 244–244

```
244 Возвращает OpKind == MO_TargetIndex
```

<a id="sym-1919863"></a>

## llvm::MachineOperand::isJTI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 246 · function

```
bool llvm::MachineOperand::isJTI() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_JumpTableIndex.

AST · строки 246–246

```
246 Возвращает OpKind == MO_JumpTableIndex
```

<a id="sym-1919864"></a>

## llvm::MachineOperand::isGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 248 · function

```
bool llvm::MachineOperand::isGlobal() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_GlobalAddress.

AST · строки 248–248

```
248 Возвращает OpKind == MO_GlobalAddress
```

<a id="sym-1919865"></a>

## llvm::MachineOperand::isSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 250 · function

```
bool llvm::MachineOperand::isSymbol() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_ExternalSymbol.

AST · строки 250–250

```
250 Возвращает OpKind == MO_ExternalSymbol
```

<a id="sym-1919866"></a>

## llvm::MachineOperand::isBlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 252 · function

```
bool llvm::MachineOperand::isBlockAddress() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_BlockAddress.

AST · строки 252–252

```
252 Возвращает OpKind == MO_BlockAddress
```

<a id="sym-1919867"></a>

## llvm::MachineOperand::isRegMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 254 · function

```
bool llvm::MachineOperand::isRegMask() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_RegisterMask.

AST · строки 254–254

```
254 Возвращает OpKind == MO_RegisterMask
```

<a id="sym-1919868"></a>

## llvm::MachineOperand::isRegLiveOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 256 · function

```
bool llvm::MachineOperand::isRegLiveOut() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_RegisterLiveOut.

AST · строки 256–256

```
256 Возвращает OpKind == MO_RegisterLiveOut
```

<a id="sym-1919869"></a>

## llvm::MachineOperand::isMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 258 · function

```
bool llvm::MachineOperand::isMetadata() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_Metadata.

AST · строки 258–258

```
258 Возвращает OpKind == MO_Metadata
```

<a id="sym-1919870"></a>

## llvm::MachineOperand::isMCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 259 · function

```
bool llvm::MachineOperand::isMCSymbol() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_MCSymbol.

AST · строки 259–259

```
259 Возвращает OpKind == MO_MCSymbol
```

<a id="sym-1919871"></a>

## llvm::MachineOperand::isCFIIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 260 · function

```
bool llvm::MachineOperand::isCFIIndex() const
```

Результат определяет оператор == для левого операнда OpKind и правого операнда MO_CFIIndex.

AST · строки 260–260

```
260 Возвращает OpKind == MO_CFIIndex
```

<a id="sym-1919872"></a>

## llvm::MachineOperand::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 267 · function

```
unsigned llvm::MachineOperand::getReg() const
```

AST · строки 267–270

```
268 Вызывает assert(isReg() && "This is not a register operand!")
269 Возвращает SmallContents.RegNo
```

<a id="sym-1919873"></a>

## llvm::MachineOperand::getSubReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 272 · function

```
unsigned llvm::MachineOperand::getSubReg() const
```

AST · строки 272–275

```
273 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
274 Возвращает SubReg_TargetFlags
```

<a id="sym-1919874"></a>

## llvm::MachineOperand::isUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 277 · function

```
bool llvm::MachineOperand::isUse() const
```

AST · строки 277–280

```
278 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
279 Возвращает !IsDef
```

<a id="sym-1919875"></a>

## llvm::MachineOperand::isDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 282 · function

```
bool llvm::MachineOperand::isDef() const
```

AST · строки 282–285

```
283 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
284 Возвращает IsDef
```

<a id="sym-1919876"></a>

## llvm::MachineOperand::isImplicit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 287 · function

```
bool llvm::MachineOperand::isImplicit() const
```

AST · строки 287–290

```
288 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
289 Возвращает IsImp
```

<a id="sym-1919877"></a>

## llvm::MachineOperand::isDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 292 · function

```
bool llvm::MachineOperand::isDead() const
```

AST · строки 292–295

```
293 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
294 Возвращает IsDead
```

<a id="sym-1919878"></a>

## llvm::MachineOperand::isKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 297 · function

```
bool llvm::MachineOperand::isKill() const
```

AST · строки 297–300

```
298 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
299 Возвращает IsKill
```

<a id="sym-1919879"></a>

## llvm::MachineOperand::isUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 302 · function

```
bool llvm::MachineOperand::isUndef() const
```

AST · строки 302–305

```
303 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
304 Возвращает IsUndef
```

<a id="sym-1919880"></a>

## llvm::MachineOperand::isInternalRead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 307 · function

```
bool llvm::MachineOperand::isInternalRead() const
```

AST · строки 307–310

```
308 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
309 Возвращает IsInternalRead
```

<a id="sym-1919881"></a>

## llvm::MachineOperand::isEarlyClobber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 312 · function

```
bool llvm::MachineOperand::isEarlyClobber() const
```

AST · строки 312–315

```
313 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
314 Возвращает IsEarlyClobber
```

<a id="sym-1919882"></a>

## llvm::MachineOperand::isTied

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 317 · function

```
bool llvm::MachineOperand::isTied() const
```

AST · строки 317–320

```
318 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
319 Возвращает TiedTo
```

<a id="sym-1919883"></a>

## llvm::MachineOperand::isDebug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 322 · function

```
bool llvm::MachineOperand::isDebug() const
```

AST · строки 322–325

```
323 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
324 Возвращает IsDebug
```

<a id="sym-1919884"></a>

## llvm::MachineOperand::readsReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 334 · function

```
bool llvm::MachineOperand::readsReg() const
```

AST · строки 334–337

```
335 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
336 Возвращает !isUndef() && !isInternalRead() && (isUse() || getSubReg())
```

<a id="sym-1919885"></a>

## llvm::MachineOperand::setReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 345 · prototype

```
void llvm::MachineOperand::setReg(unsigned Reg)
```

Комментарий исходника

```
Change the register this operand corresponds to.
```

<a id="sym-1919886"></a>

## llvm::MachineOperand::setSubReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 347 · function

```
void llvm::MachineOperand::setSubReg(unsigned subReg)
```

AST · строки 347–351

```
348 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
349 Записывает в SubReg_TargetFlags значение subReg
350 Вызывает assert(SubReg_TargetFlags == subReg && "SubReg out of range")
```

<a id="sym-1919887"></a>

## llvm::MachineOperand::substVirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 358 · prototype

```
void llvm::MachineOperand::substVirtReg(unsigned Reg,unsigned SubIdx,const TargetRegisterInfo &)
```

Комментарий исходника

```
substVirtReg - Substitute the current register with the virtual
subregister Reg:SubReg. Take any existing SubReg index into account,
using TargetRegisterInfo to compose the subreg indices if necessary.
Reg must be a virtual register, SubIdx can be 0.
```

<a id="sym-1919888"></a>

## llvm::MachineOperand::substPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 364 · prototype

```
void llvm::MachineOperand::substPhysReg(unsigned Reg,const TargetRegisterInfo &)
```

Комментарий исходника

```
substPhysReg - Substitute the current register with the physical register
Reg, taking any existing SubReg into account. For instance,
substPhysReg(%EAX) will change %reg1024:sub_8bit to %AL.
```

<a id="sym-1919889"></a>

## llvm::MachineOperand::setIsUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 366 · function

```
void llvm::MachineOperand::setIsUse(bool Val=true)
```

Передаёт управление setIsDef с аргументами !Val. Сам вызов записан как отдельная инструкция.

AST · строки 366–366

```
366 Вызывает setIsDef(!Val)
```

<a id="sym-1919890"></a>

## llvm::MachineOperand::setIsDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 368 · prototype

```
void llvm::MachineOperand::setIsDef(bool Val=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 366](symbols-1920.md#sym-1919889)

<a id="sym-1919891"></a>

## llvm::MachineOperand::setImplicit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 370 · function

```
void llvm::MachineOperand::setImplicit(bool Val=true)
```

AST · строки 370–373

```
371 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
372 Записывает в IsImp значение Val
```

<a id="sym-1919892"></a>

## llvm::MachineOperand::setIsKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 375 · function

```
void llvm::MachineOperand::setIsKill(bool Val=true)
```

AST · строки 375–379

```
376 Вызывает assert(isReg() && !IsDef && "Wrong MachineOperand accessor")
377 Вызывает assert((!Val || !isDebug()) && "Marking a debug operation as kill")
378 Записывает в IsKill значение Val
```

<a id="sym-1919893"></a>

## llvm::MachineOperand::setIsDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 381 · function

```
void llvm::MachineOperand::setIsDead(bool Val=true)
```

AST · строки 381–384

```
382 Вызывает assert(isReg() && IsDef && "Wrong MachineOperand accessor")
383 Записывает в IsDead значение Val
```

<a id="sym-1919894"></a>

## llvm::MachineOperand::setIsUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 386 · function

```
void llvm::MachineOperand::setIsUndef(bool Val=true)
```

AST · строки 386–389

```
387 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
388 Записывает в IsUndef значение Val
```

<a id="sym-1919895"></a>

## llvm::MachineOperand::setIsInternalRead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 391 · function

```
void llvm::MachineOperand::setIsInternalRead(bool Val=true)
```

AST · строки 391–394

```
392 Вызывает assert(isReg() && "Wrong MachineOperand accessor")
393 Записывает в IsInternalRead значение Val
```

<a id="sym-1919896"></a>

## llvm::MachineOperand::setIsEarlyClobber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 396 · function

```
void llvm::MachineOperand::setIsEarlyClobber(bool Val=true)
```

AST · строки 396–399

```
397 Вызывает assert(isReg() && IsDef && "Wrong MachineOperand accessor")
398 Записывает в IsEarlyClobber значение Val
```

<a id="sym-1919897"></a>

## llvm::MachineOperand::setIsDebug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 401 · function

```
void llvm::MachineOperand::setIsDebug(bool Val=true)
```

AST · строки 401–404

```
402 Вызывает assert(isReg() && !IsDef && "Wrong MachineOperand accessor")
403 Записывает в IsDebug значение Val
```

<a id="sym-1919898"></a>

## llvm::MachineOperand::getImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 410 · function

```
int64_t llvm::MachineOperand::getImm() const
```

AST · строки 410–413

```
411 Вызывает assert(isImm() && "Wrong MachineOperand accessor")
412 Возвращает Contents.ImmVal
```

<a id="sym-1919899"></a>

## llvm::MachineOperand::getCImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 415 · function

```
const ConstantInt * llvm::MachineOperand::getCImm() const
```

AST · строки 415–418

```
416 Вызывает assert(isCImm() && "Wrong MachineOperand accessor")
417 Возвращает Contents.CI
```

<a id="sym-1919900"></a>

## llvm::MachineOperand::getFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 420 · function

```
const ConstantFP * llvm::MachineOperand::getFPImm() const
```

AST · строки 420–423

```
421 Вызывает assert(isFPImm() && "Wrong MachineOperand accessor")
422 Возвращает Contents.CFP
```

<a id="sym-1919901"></a>

## llvm::MachineOperand::getMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 425 · function

```
MachineBasicBlock * llvm::MachineOperand::getMBB() const
```

AST · строки 425–428

```
426 Вызывает assert(isMBB() && "Wrong MachineOperand accessor")
427 Возвращает Contents.MBB
```

<a id="sym-1919902"></a>

## llvm::MachineOperand::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 430 · function

```
int llvm::MachineOperand::getIndex() const
```

AST · строки 430–434

```
431 Вызывает assert((isFI() || isCPI() || isTargetIndex() || isJTI()) && "Wrong MachineOperand accessor")
433 Возвращает Contents.OffsetedInfo.Val.Index
```

<a id="sym-1919903"></a>

## llvm::MachineOperand::getGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 436 · function

```
const GlobalValue * llvm::MachineOperand::getGlobal() const
```

AST · строки 436–439

```
437 Вызывает assert(isGlobal() && "Wrong MachineOperand accessor")
438 Возвращает Contents.OffsetedInfo.Val.GV
```

<a id="sym-1919904"></a>

## llvm::MachineOperand::getBlockAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 441 · function

```
const BlockAddress * llvm::MachineOperand::getBlockAddress() const
```

AST · строки 441–444

```
442 Вызывает assert(isBlockAddress() && "Wrong MachineOperand accessor")
443 Возвращает Contents.OffsetedInfo.Val.BA
```

<a id="sym-1919905"></a>

## llvm::MachineOperand::getMCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 446 · function

```
MCSymbol * llvm::MachineOperand::getMCSymbol() const
```

AST · строки 446–449

```
447 Вызывает assert(isMCSymbol() && "Wrong MachineOperand accessor")
448 Возвращает Contents.Sym
```

<a id="sym-1919906"></a>

## llvm::MachineOperand::getCFIIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 451 · function

```
unsigned llvm::MachineOperand::getCFIIndex() const
```

AST · строки 451–454

```
452 Вызывает assert(isCFIIndex() && "Wrong MachineOperand accessor")
453 Возвращает Contents.CFIIndex
```

<a id="sym-1919907"></a>

## llvm::MachineOperand::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 458 · function

```
int64_t llvm::MachineOperand::getOffset() const
```

AST · строки 458–464

```
459 Вызывает assert((isGlobal() || isSymbol() || isMCSymbol() || isCPI() || isTargetIndex() || isBlockAddress()) && "Wrong MachineOperand accessor")
462 Возвращает int64_t(uint64_t(Contents.OffsetedInfo.OffsetHi) << 32) | SmallContents.OffsetLo
```

<a id="sym-1919908"></a>

## llvm::MachineOperand::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 466 · function

```
const char * llvm::MachineOperand::getSymbolName() const
```

AST · строки 466–469

```
467 Вызывает assert(isSymbol() && "Wrong MachineOperand accessor")
468 Возвращает Contents.OffsetedInfo.Val.SymbolName
```

<a id="sym-1919909"></a>

## llvm::MachineOperand::clobbersPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 475 · function

```
bool llvm::MachineOperand::clobbersPhysReg(const uint32_t * RegMask,unsigned PhysReg)
```

AST · строки 475–479

```
477 Вызывает assert(PhysReg < (1u << 30) && "Not a physical register")
478 Возвращает !(RegMask[PhysReg / 32] & (1u << PhysReg % 32))
```

<a id="sym-1919910"></a>

## llvm::MachineOperand::clobbersPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 482 · function

```
bool llvm::MachineOperand::clobbersPhysReg(unsigned PhysReg) const
```

AST · строки 482–484

```
483 Возвращает clobbersPhysReg(getRegMask(), PhysReg)
```

<a id="sym-1919911"></a>

## llvm::MachineOperand::getRegMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 488 · function

```
const uint32_t * llvm::MachineOperand::getRegMask() const
```

AST · строки 488–491

```
489 Вызывает assert(isRegMask() && "Wrong MachineOperand accessor")
490 Возвращает Contents.RegMask
```

<a id="sym-1919912"></a>

## llvm::MachineOperand::getRegLiveOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 494 · function

```
const uint32_t * llvm::MachineOperand::getRegLiveOut() const
```

AST · строки 494–497

```
495 Вызывает assert(isRegLiveOut() && "Wrong MachineOperand accessor")
496 Возвращает Contents.RegMask
```

<a id="sym-1919913"></a>

## llvm::MachineOperand::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 499 · function

```
const MDNode * llvm::MachineOperand::getMetadata() const
```

AST · строки 499–502

```
500 Вызывает assert(isMetadata() && "Wrong MachineOperand accessor")
501 Возвращает Contents.MD
```

<a id="sym-1919914"></a>

## llvm::MachineOperand::setImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 508 · function

```
void llvm::MachineOperand::setImm(int64_t immVal)
```

AST · строки 508–511

```
509 Вызывает assert(isImm() && "Wrong MachineOperand mutator")
510 Записывает в Contents.ImmVal значение immVal
```

<a id="sym-1919915"></a>

## llvm::MachineOperand::setFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 513 · function

```
void llvm::MachineOperand::setFPImm(const ConstantFP * CFP)
```

AST · строки 513–516

```
514 Вызывает assert(isFPImm() && "Wrong MachineOperand mutator")
515 Записывает в Contents.CFP значение CFP
```

<a id="sym-1919916"></a>

## llvm::MachineOperand::setOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 518 · function

```
void llvm::MachineOperand::setOffset(int64_t Offset)
```

AST · строки 518–524

```
519 Вызывает assert((isGlobal() || isSymbol() || isMCSymbol() || isCPI() || isTargetIndex() || isBlockAddress()) && "Wrong MachineOperand accessor")
522 Записывает в SmallContents.OffsetLo значение unsigned(Offset)
523 Записывает в Contents.OffsetedInfo.OffsetHi значение int(Offset >> 32)
```

<a id="sym-1919917"></a>

## llvm::MachineOperand::setIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 526 · function

```
void llvm::MachineOperand::setIndex(int Idx)
```

AST · строки 526–530

```
527 Вызывает assert((isFI() || isCPI() || isTargetIndex() || isJTI()) && "Wrong MachineOperand accessor")
529 Записывает в Contents.OffsetedInfo.Val.Index значение Idx
```

<a id="sym-1919918"></a>

## llvm::MachineOperand::setMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 532 · function

```
void llvm::MachineOperand::setMBB(MachineBasicBlock * MBB)
```

AST · строки 532–535

```
533 Вызывает assert(isMBB() && "Wrong MachineOperand accessor")
534 Записывает в Contents.MBB значение MBB
```

<a id="sym-1919919"></a>

## llvm::MachineOperand::isIdenticalTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 543 · prototype

```
bool llvm::MachineOperand::isIdenticalTo(const MachineOperand & Other) const
```

Комментарий исходника

```
isIdenticalTo - Return true if this operand is identical to the specified
operand. Note: This method ignores isKill and isDead properties.
```

<a id="sym-1919920"></a>

## llvm::MachineOperand::ChangeToImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 555 · prototype

```
void llvm::MachineOperand::ChangeToImmediate(int64_t ImmVal)
```

Комментарий исходника

```
ChangeToImmediate - Replace this operand with a new immediate operand of
the specified value.  If an operand is known to be an immediate already,
the setImm method should be used.
```

<a id="sym-1919921"></a>

## llvm::MachineOperand::ChangeToFPImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 560 · prototype

```
void llvm::MachineOperand::ChangeToFPImmediate(const ConstantFP * FPImm)
```

Комментарий исходника

```
ChangeToFPImmediate - Replace this operand with a new FP immediate operand
of the specified value.  If an operand is known to be an FP immediate
already, the setFPImm method should be used.
```

<a id="sym-1919922"></a>

## llvm::MachineOperand::ChangeToES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 563 · prototype

```
void llvm::MachineOperand::ChangeToES(const char * SymName,unsigned char TargetFlags=0)
```

Комментарий исходника

```
ChangeToES - Replace this operand with a new external symbol operand.
```

<a id="sym-1919923"></a>

## llvm::MachineOperand::ChangeToMCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 566 · prototype

```
void llvm::MachineOperand::ChangeToMCSymbol(MCSymbol * Sym)
```

Комментарий исходника

```
ChangeToMCSymbol - Replace this operand with a new MC symbol operand.
```

<a id="sym-1919924"></a>

## llvm::MachineOperand::ChangeToRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 571 · prototype

```
void llvm::MachineOperand::ChangeToRegister(unsigned Reg,bool isDef,bool isImp=false,bool isKill=false,bool isDead=false,bool isUndef=false,bool isDebug=false)
```

Комментарий исходника

```
ChangeToRegister - Replace this operand with a new register operand of
the specified value.  If an operand is known to be an register already,
the setReg method should be used.
```

<a id="sym-1919925"></a>

## llvm::MachineOperand::CreateImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 579 · function

```
MachineOperand llvm::MachineOperand::CreateImm(int64_t Val)
```

AST · строки 579–583

```
580 Объявляет — MachineOperand Op(MachineOperand::MO_Immediate);
581 Вызывает Op.setImm(Val)
582 Возвращает Op
```

<a id="sym-1919926"></a>

## llvm::MachineOperand::CreateCImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 585 · function

```
MachineOperand llvm::MachineOperand::CreateCImm(const ConstantInt * CI)
```

AST · строки 585–589

```
586 Объявляет — MachineOperand Op(MachineOperand::MO_CImmediate);
587 Записывает в Op.Contents.CI значение CI
588 Возвращает Op
```

<a id="sym-1919927"></a>

## llvm::MachineOperand::CreateFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 591 · function

```
MachineOperand llvm::MachineOperand::CreateFPImm(const ConstantFP * CFP)
```

AST · строки 591–595

```
592 Объявляет — MachineOperand Op(MachineOperand::MO_FPImmediate);
593 Записывает в Op.Contents.CFP значение CFP
594 Возвращает Op
```

<a id="sym-1919928"></a>

## llvm::MachineOperand::CreateReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 597 · function

```
MachineOperand llvm::MachineOperand::CreateReg(unsigned Reg,bool isDef,bool isImp=false,bool isKill=false,bool isDead=false,bool isUndef=false,bool isEarlyClobber=false,unsigned SubReg=0,bool isDebug=false,bool isInternalRead=false)
```

AST · строки 597–621

```
604 Вызывает assert(!(isDead && !isDef) && "Dead flag on non-def")
605 Вызывает assert(!(isKill && isDef) && "Kill flag on def")
606 Объявляет — MachineOperand Op(MachineOperand::MO_Register);
607 Записывает в Op.IsDef значение isDef
608 Записывает в Op.IsImp значение isImp
609 Записывает в Op.IsKill значение isKill
610 Записывает в Op.IsDead значение isDead
611 Записывает в Op.IsUndef значение isUndef
612 Записывает в Op.IsInternalRead значение isInternalRead
613 Записывает в Op.IsEarlyClobber значение isEarlyClobber
614 Записывает в Op.TiedTo значение 0
615 Записывает в Op.IsDebug значение isDebug
616 Записывает в Op.SmallContents.RegNo значение Reg
617 Записывает в Op.Contents.Reg.Prev значение nullptr
618 Записывает в Op.Contents.Reg.Next значение nullptr
619 Вызывает Op.setSubReg(SubReg)
620 Возвращает Op
```

<a id="sym-1919929"></a>

## llvm::MachineOperand::CreateMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 622 · function

```
MachineOperand llvm::MachineOperand::CreateMBB(MachineBasicBlock * MBB,unsigned char TargetFlags=0)
```

AST · строки 622–628

```
624 Объявляет — MachineOperand Op(MachineOperand::MO_MachineBasicBlock);
625 Вызывает Op.setMBB(MBB)
626 Вызывает Op.setTargetFlags(TargetFlags)
627 Возвращает Op
```

<a id="sym-1919930"></a>

## llvm::MachineOperand::CreateFI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 629 · function

```
MachineOperand llvm::MachineOperand::CreateFI(int Idx)
```

AST · строки 629–633

```
630 Объявляет — MachineOperand Op(MachineOperand::MO_FrameIndex);
631 Вызывает Op.setIndex(Idx)
632 Возвращает Op
```

<a id="sym-1919931"></a>

## llvm::MachineOperand::CreateCPI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 634 · function

```
MachineOperand llvm::MachineOperand::CreateCPI(unsigned Idx,int Offset,unsigned char TargetFlags=0)
```

AST · строки 634–641

```
636 Объявляет — MachineOperand Op(MachineOperand::MO_ConstantPoolIndex);
637 Вызывает Op.setIndex(Idx)
638 Вызывает Op.setOffset(Offset)
639 Вызывает Op.setTargetFlags(TargetFlags)
640 Возвращает Op
```

<a id="sym-1919932"></a>

## llvm::MachineOperand::CreateTargetIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 642 · function

```
MachineOperand llvm::MachineOperand::CreateTargetIndex(unsigned Idx,int64_t Offset,unsigned char TargetFlags=0)
```

AST · строки 642–649

```
644 Объявляет — MachineOperand Op(MachineOperand::MO_TargetIndex);
645 Вызывает Op.setIndex(Idx)
646 Вызывает Op.setOffset(Offset)
647 Вызывает Op.setTargetFlags(TargetFlags)
648 Возвращает Op
```

<a id="sym-1919933"></a>

## llvm::MachineOperand::CreateJTI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 650 · function

```
MachineOperand llvm::MachineOperand::CreateJTI(unsigned Idx,unsigned char TargetFlags=0)
```

AST · строки 650–656

```
652 Объявляет — MachineOperand Op(MachineOperand::MO_JumpTableIndex);
653 Вызывает Op.setIndex(Idx)
654 Вызывает Op.setTargetFlags(TargetFlags)
655 Возвращает Op
```

<a id="sym-1919934"></a>

## llvm::MachineOperand::CreateGA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 657 · function

```
MachineOperand llvm::MachineOperand::CreateGA(const GlobalValue * GV,int64_t Offset,unsigned char TargetFlags=0)
```

AST · строки 657–664

```
659 Объявляет — MachineOperand Op(MachineOperand::MO_GlobalAddress);
660 Записывает в Op.Contents.OffsetedInfo.Val.GV значение GV
661 Вызывает Op.setOffset(Offset)
662 Вызывает Op.setTargetFlags(TargetFlags)
663 Возвращает Op
```

<a id="sym-1919935"></a>

## llvm::MachineOperand::CreateES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 665 · function

```
MachineOperand llvm::MachineOperand::CreateES(const char * SymName,unsigned char TargetFlags=0)
```

AST · строки 665–672

```
667 Объявляет — MachineOperand Op(MachineOperand::MO_ExternalSymbol);
668 Записывает в Op.Contents.OffsetedInfo.Val.SymbolName значение SymName
669 Вызывает Op.setOffset(0)
670 Вызывает Op.setTargetFlags(TargetFlags)
671 Возвращает Op
```

<a id="sym-1919936"></a>

## llvm::MachineOperand::CreateBA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 673 · function

```
MachineOperand llvm::MachineOperand::CreateBA(const BlockAddress * BA,int64_t Offset,unsigned char TargetFlags=0)
```

AST · строки 673–680

```
675 Объявляет — MachineOperand Op(MachineOperand::MO_BlockAddress);
676 Записывает в Op.Contents.OffsetedInfo.Val.BA значение BA
677 Вызывает Op.setOffset(Offset)
678 Вызывает Op.setTargetFlags(TargetFlags)
679 Возвращает Op
```

<a id="sym-1919937"></a>

## llvm::MachineOperand::CreateRegMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 693 · function

```
MachineOperand llvm::MachineOperand::CreateRegMask(const uint32_t * Mask)
```

AST · строки 693–698

```
694 Вызывает assert(Mask && "Missing register mask")
695 Объявляет — MachineOperand Op(MachineOperand::MO_RegisterMask);
696 Записывает в Op.Contents.RegMask значение Mask
697 Возвращает Op
```

<a id="sym-1919938"></a>

## llvm::MachineOperand::CreateRegLiveOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 699 · function

```
MachineOperand llvm::MachineOperand::CreateRegLiveOut(const uint32_t * Mask)
```

AST · строки 699–704

```
700 Вызывает assert(Mask && "Missing live-out register mask")
701 Объявляет — MachineOperand Op(MachineOperand::MO_RegisterLiveOut);
702 Записывает в Op.Contents.RegMask значение Mask
703 Возвращает Op
```

<a id="sym-1919939"></a>

## llvm::MachineOperand::CreateMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 705 · function

```
MachineOperand llvm::MachineOperand::CreateMetadata(const MDNode * Meta)
```

AST · строки 705–709

```
706 Объявляет — MachineOperand Op(MachineOperand::MO_Metadata);
707 Записывает в Op.Contents.MD значение Meta
708 Возвращает Op
```

<a id="sym-1919940"></a>

## llvm::MachineOperand::CreateMCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 711 · function

```
MachineOperand llvm::MachineOperand::CreateMCSymbol(MCSymbol * Sym,unsigned char TargetFlags=0)
```

AST · строки 711–718

```
713 Объявляет — MachineOperand Op(MachineOperand::MO_MCSymbol);
714 Записывает в Op.Contents.Sym значение Sym
715 Вызывает Op.setOffset(0)
716 Вызывает Op.setTargetFlags(TargetFlags)
717 Возвращает Op
```

<a id="sym-1919941"></a>

## llvm::MachineOperand::CreateCFIIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 720 · function

```
MachineOperand llvm::MachineOperand::CreateCFIIndex(unsigned CFIIndex)
```

AST · строки 720–724

```
721 Объявляет — MachineOperand Op(MachineOperand::MO_CFIIndex);
722 Записывает в Op.Contents.CFIIndex значение CFIIndex
723 Возвращает Op
```

<a id="sym-1919942"></a>

## llvm::MachineOperand::removeRegFromUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 729 · prototype

```
void llvm::MachineOperand::removeRegFromUses()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919943"></a>

## llvm::MachineOperand::isOnRegUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 738 · function

```
bool llvm::MachineOperand::isOnRegUseList() const
```

AST · строки 738–741

```
739 Вызывает assert(isReg() && "Can only add reg operand to use lists")
740 Возвращает Contents.Reg.Prev != nullptr
```

<a id="sym-1919944"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 744 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MachineOperand & MO)
```

Границы Ctags · строки 744–747

```
745 Вызывает MO.print(OS, nullptr)
746 Возвращает OS
```

<a id="sym-1919945"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineOperand.h, строка 751 · prototype

```
hash_code llvm::hash_value(const MachineOperand & MO)
```

Комментарий исходника

```
See friend declaration above. This additional declaration is required in
order to compile LLVM with IBM xlC compiler.
```

<a id="sym-1919946"></a>

## llvm::MachinePassRegistryListener::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 36 · prototype

```
void llvm::MachinePassRegistryListener::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919947"></a>

## llvm::MachinePassRegistryListener::MachinePassRegistryListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 38 · function

```
llvm::MachinePassRegistryListener::MachinePassRegistryListener()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1919948"></a>

## llvm::MachinePassRegistryListener::~MachinePassRegistryListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 39 · function

```
llvm::MachinePassRegistryListener::~MachinePassRegistryListener()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1919949"></a>

## llvm::MachinePassRegistryListener::NotifyAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 40 · prototype

```
void llvm::MachinePassRegistryListener::NotifyAdd(const char * N,MachinePassCtor C,const char * D)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919950"></a>

## llvm::MachinePassRegistryListener::NotifyRemove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 41 · prototype

```
void llvm::MachinePassRegistryListener::NotifyRemove(const char * N)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1919951"></a>

## llvm::MachinePassRegistryNode::MachinePassRegistryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 61 · function

```
llvm::MachinePassRegistryNode::MachinePassRegistryNode(const char * N,const char * D,MachinePassCtor C)
```

AST · строки 61–66

```
62 Инициализирует — : Next(nullptr) , Name(N) , Description(D) , Ctor(C)
66 Пустое тело функции.
```

<a id="sym-1919952"></a>

## llvm::MachinePassRegistryNode::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 69 · function

```
MachinePassRegistryNode * llvm::MachinePassRegistryNode::getNext() const
```

AST · строки 69–69

```
69 Возвращает Next
```

<a id="sym-1919953"></a>

## llvm::MachinePassRegistryNode::getNextAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 70 · function

```
MachinePassRegistryNode ** llvm::MachinePassRegistryNode::getNextAddress()
```

Применяет унарный оператор & к Next и возвращает результат.

AST · строки 70–70

```
70 Возвращает &Next
```

<a id="sym-1919954"></a>

## llvm::MachinePassRegistryNode::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 71 · function

```
const char * llvm::MachinePassRegistryNode::getName() const
```

AST · строки 71–71

```
71 Возвращает Name
```

<a id="sym-1919955"></a>

## llvm::MachinePassRegistryNode::getDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 72 · function

```
const char * llvm::MachinePassRegistryNode::getDescription() const
```

AST · строки 72–72

```
72 Возвращает Description
```

<a id="sym-1919956"></a>

## llvm::MachinePassRegistryNode::getCtor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 73 · function

```
MachinePassCtor llvm::MachinePassRegistryNode::getCtor() const
```

AST · строки 73–73

```
73 Возвращает Ctor
```

<a id="sym-1919957"></a>

## llvm::MachinePassRegistryNode::setNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 74 · function

```
void llvm::MachinePassRegistryNode::setNext(MachinePassRegistryNode * N)
```

Выполняет присваивание Next из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в Next значение N
```

<a id="sym-1919958"></a>

## llvm::MachinePassRegistry::getList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 99 · function

```
MachinePassRegistryNode * llvm::MachinePassRegistry::getList()
```

AST · строки 99–99

```
99 Возвращает List
```

<a id="sym-1919959"></a>

## llvm::MachinePassRegistry::getDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 100 · function

```
MachinePassCtor llvm::MachinePassRegistry::getDefault()
```

AST · строки 100–100

```
100 Возвращает Default
```

<a id="sym-1919960"></a>

## llvm::MachinePassRegistry::setDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 101 · function

```
void llvm::MachinePassRegistry::setDefault(MachinePassCtor C)
```

Выполняет присваивание Default из C. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в Default значение C
```

<a id="sym-1919961"></a>

## llvm::MachinePassRegistry::setDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 102 · prototype

```
void llvm::MachinePassRegistry::setDefault(StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919962"></a>

## llvm::MachinePassRegistry::setListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 103 · function

```
void llvm::MachinePassRegistry::setListener(MachinePassRegistryListener * L)
```

Выполняет присваивание Listener из L. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в Listener значение L
```

<a id="sym-1919963"></a>

## llvm::MachinePassRegistry::Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 107 · prototype

```
void llvm::MachinePassRegistry::Add(MachinePassRegistryNode * Node)
```

Комментарий исходника

```
Add - Adds a function pass to the registration list.
```

<a id="sym-1919964"></a>

## llvm::MachinePassRegistry::Remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 111 · prototype

```
void llvm::MachinePassRegistry::Remove(MachinePassRegistryNode * Node)
```

Комментарий исходника

```
Remove - Removes a function pass from the registration list.
```

<a id="sym-1919965"></a>

## llvm::RegisterPassParser::RegisterPassParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 126 · function

```
llvm::RegisterPassParser::RegisterPassParser(cl::Option & O)
```

AST · строки 126–127

```
127 Инициализирует — : cl::parser<typename RegistryClass::FunctionPassCtor>(O)
127 Пустое тело функции.
```

<a id="sym-1919966"></a>

## llvm::RegisterPassParser::~RegisterPassParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 128 · function

```
llvm::RegisterPassParser::~RegisterPassParser()
```

Передаёт управление RegistryClass::setListener с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает RegistryClass::setListener(nullptr)
```

<a id="sym-1919967"></a>

## llvm::RegisterPassParser::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 130 · function

```
void llvm::RegisterPassParser::initialize()
```

AST · строки 130–143

```
131 Вызывает cl::parser<typename RegistryClass::FunctionPassCtor>::initialize()
134 Цикл — for (RegistryClass *Node = RegistryClass::getList(); Node; Node = Node->getNext())
136   Вызывает this->addLiteralOption(Node->getName(), (typename RegistryClass::FunctionPassCtor)Node->getCtor(), Node->getDescription())
142 Вызывает RegistryClass::setListener(this)
```

<a id="sym-1919968"></a>

## llvm::RegisterPassParser::NotifyAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 147 · function

```
void llvm::RegisterPassParser::NotifyAdd(const char * N,MachinePassCtor C,const char * D)
```

AST · строки 147–149

```
148 Вызывает this->addLiteralOption(N, (typename RegistryClass::FunctionPassCtor)C, D)
```

<a id="sym-1919969"></a>

## llvm::RegisterPassParser::NotifyRemove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePassRegistry.h, строка 150 · function

```
void llvm::RegisterPassParser::NotifyRemove(const char * N)
```

Передаёт управление this->removeLiteralOption с аргументами N. Сам вызов записан как отдельная инструкция.

AST · строки 150–152

```
151 Вызывает this->removeLiteralOption(N)
```

<a id="sym-1919970"></a>

## llvm::MachinePostDominatorTree::MachinePostDominatorTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 34 · prototype

```
llvm::MachinePostDominatorTree::MachinePostDominatorTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919971"></a>

## llvm::MachinePostDominatorTree::createMachinePostDominatorTreePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 38 · prototype

```
FunctionPass * llvm::MachinePostDominatorTree::createMachinePostDominatorTreePass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919972"></a>

## llvm::MachinePostDominatorTree::getRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 40 · function

```
const std::vector<MachineBasicBlock * > & llvm::MachinePostDominatorTree::getRoots() const
```

Возвращает результат DT->getRoots без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–42

```
41 Возвращает DT->getRoots()
```

<a id="sym-1919973"></a>

## llvm::MachinePostDominatorTree::getRootNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 44 · function

```
MachineDomTreeNode * llvm::MachinePostDominatorTree::getRootNode() const
```

Возвращает результат DT->getRootNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает DT->getRootNode()
```

<a id="sym-1919974"></a>

## llvm::MachinePostDominatorTree::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 48 · function

```
MachineDomTreeNode * llvm::MachinePostDominatorTree::operator [](MachineBasicBlock * BB) const
```

Возвращает результат DT->getNode с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает DT->getNode(BB)
```

<a id="sym-1919975"></a>

## llvm::MachinePostDominatorTree::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 52 · function

```
MachineDomTreeNode * llvm::MachinePostDominatorTree::getNode(MachineBasicBlock * BB) const
```

Возвращает результат DT->getNode с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает DT->getNode(BB)
```

<a id="sym-1919976"></a>

## llvm::MachinePostDominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 56 · function

```
bool llvm::MachinePostDominatorTree::dominates(const MachineDomTreeNode * A,const MachineDomTreeNode * B) const
```

Возвращает результат DT->dominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает DT->dominates(A, B)
```

<a id="sym-1919977"></a>

## llvm::MachinePostDominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 61 · function

```
bool llvm::MachinePostDominatorTree::dominates(const MachineBasicBlock * A,const MachineBasicBlock * B) const
```

Возвращает результат DT->dominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает DT->dominates(A, B)
```

<a id="sym-1919978"></a>

## llvm::MachinePostDominatorTree::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 65 · function

```
bool llvm::MachinePostDominatorTree::properlyDominates(const MachineDomTreeNode * A,const MachineDomTreeNode * B) const
```

Возвращает результат DT->properlyDominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает DT->properlyDominates(A, B)
```

<a id="sym-1919979"></a>

## llvm::MachinePostDominatorTree::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 70 · function

```
bool llvm::MachinePostDominatorTree::properlyDominates(const MachineBasicBlock * A,const MachineBasicBlock * B) const
```

Возвращает результат DT->properlyDominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает DT->properlyDominates(A, B)
```

<a id="sym-1919980"></a>

## llvm::MachinePostDominatorTree::findNearestCommonDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 75 · function

```
MachineBasicBlock * llvm::MachinePostDominatorTree::findNearestCommonDominator(MachineBasicBlock * A,MachineBasicBlock * B)
```

Возвращает результат DT->findNearestCommonDominator с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает DT->findNearestCommonDominator(A, B)
```

<a id="sym-1919981"></a>

## llvm::MachinePostDominatorTree::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 80 · prototype

```
bool llvm::MachinePostDominatorTree::runOnMachineFunction(MachineFunction & MF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919982"></a>

## llvm::MachinePostDominatorTree::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 81 · prototype

```
void llvm::MachinePostDominatorTree::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919983"></a>

## llvm::MachinePostDominatorTree::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachinePostDominators.h, строка 82 · prototype

```
void llvm::MachinePostDominatorTree::print(llvm::raw_ostream & OS,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919984"></a>

## llvm::RegionTraits::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 45 · function

```
unsigned llvm::RegionTraits::getNumSuccessors(MachineBasicBlock * BB)
```

Возвращает результат BB->succ_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает BB->succ_size()
```

<a id="sym-1919985"></a>

## llvm::MachineRegionNode::MachineRegionNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 53 · function

```
llvm::MachineRegionNode::MachineRegionNode(MachineRegion * Parent,MachineBasicBlock * Entry,bool isSubRegion=false)
```

AST · строки 53–58

```
56 Инициализирует — : RegionNodeBase<RegionTraits<MachineFunction>>(Parent, Entry, isSubRegion)
56 Пустое тело функции.
```

<a id="sym-1919986"></a>

## llvm::MachineRegionNode::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 60 · function

```
bool llvm::MachineRegionNode::operator ==(const MachineRegion & RN) const
```

AST · строки 60–62

```
61 Возвращает this == reinterpret_cast<const MachineRegionNode*>(&RN)
```

<a id="sym-1919987"></a>

## llvm::MachineRegion::MachineRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 67 · prototype

```
llvm::MachineRegion::MachineRegion(MachineBasicBlock * Entry,MachineBasicBlock * Exit,MachineRegionInfo * RI,MachineDominatorTree * DT,MachineRegion * Parent=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919988"></a>

## llvm::MachineRegion::~MachineRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 70 · prototype

```
llvm::MachineRegion::~MachineRegion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919989"></a>

## llvm::MachineRegion::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 72 · function

```
bool llvm::MachineRegion::operator ==(const MachineRegionNode & RN) const
```

AST · строки 72–74

```
73 Возвращает &RN == reinterpret_cast<const MachineRegionNode*>(this)
```

<a id="sym-1919990"></a>

## llvm::MachineRegionInfo::MachineRegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 79 · prototype

```
llvm::MachineRegionInfo::MachineRegionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919991"></a>

## llvm::MachineRegionInfo::updateStatistics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 84 · prototype

```
void llvm::MachineRegionInfo::updateStatistics(MachineRegion * R)
```

Комментарий исходника

```
updateStatistics - Update statistic about created regions.
```

<a id="sym-1919992"></a>

## llvm::MachineRegionInfo::recalculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 86 · prototype

```
void llvm::MachineRegionInfo::recalculate(MachineFunction & F,MachineDominatorTree * DT,MachinePostDominatorTree * PDT,MachineDominanceFrontier * DF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1919993"></a>

## llvm::MachineRegionInfoPass::MachineRegionInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 97 · prototype

```
llvm::MachineRegionInfoPass::MachineRegionInfoPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919994"></a>

## llvm::MachineRegionInfoPass::getRegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 101 · function

```
MachineRegionInfo & llvm::MachineRegionInfoPass::getRegionInfo()
```

Границы Ctags · строки 101–103

```
102 Возвращает RI
```

<a id="sym-1919995"></a>

## llvm::MachineRegionInfoPass::getRegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 105 · function

```
const MachineRegionInfo & llvm::MachineRegionInfoPass::getRegionInfo() const
```

Границы Ctags · строки 105–107

```
106 Возвращает RI
```

<a id="sym-1919996"></a>

## llvm::MachineRegionInfoPass::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 111 · prototype

```
bool llvm::MachineRegionInfoPass::runOnMachineFunction(MachineFunction & F)
```

Комментарий исходника

```
@name MachineFunctionPass interface
@{
```

<a id="sym-1919997"></a>

## llvm::MachineRegionInfoPass::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 112 · prototype

```
void llvm::MachineRegionInfoPass::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1919998"></a>

## llvm::MachineRegionInfoPass::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 113 · prototype

```
void llvm::MachineRegionInfoPass::verifyAnalysis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1919999"></a>

## llvm::MachineRegionInfoPass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 114 · prototype

```
void llvm::MachineRegionInfoPass::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1920000"></a>

## llvm::MachineRegionInfoPass::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineRegionInfo.h, строка 115 · prototype

```
void llvm::MachineRegionInfoPass::print(raw_ostream & OS,const Module *) const
```

Реализация для этой записи пока не установлена.

