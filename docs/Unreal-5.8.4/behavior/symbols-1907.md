# Записи 1906001–1907000

[По модулям](README.md) · [Предыдущий том](symbols-1906.md) · [Следующий том](symbols-1908.md)

<a id="sym-1906001"></a>

## hlsl::DxilInst_SampleBias::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2530 · function

```
bool hlsl::DxilInst_SampleBias::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2530–2530

```
2530 Возвращает true
```

<a id="sym-1906002"></a>

## hlsl::DxilInst_SampleBias::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2531 · function

```
bool hlsl::DxilInst_SampleBias::isArgumentListValid() const
```

AST · строки 2531–2535

```
2532 Если (12 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2533   Возвращает false
2534 Возвращает true
```

<a id="sym-1906003"></a>

## hlsl::DxilInst_SampleBias::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2537 · function

```
bool hlsl::DxilInst_SampleBias::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2537–2537

```
2537 Возвращает false
```

<a id="sym-1906004"></a>

## hlsl::DxilInst_SampleBias::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2553 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2553–2553

```
2553 Возвращает Instr->getOperand(1)
```

<a id="sym-1906005"></a>

## hlsl::DxilInst_SampleBias::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2554 · function

```
void hlsl::DxilInst_SampleBias::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2554–2554

```
2554 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906006"></a>

## hlsl::DxilInst_SampleBias::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2555 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2555–2555

```
2555 Возвращает Instr->getOperand(2)
```

<a id="sym-1906007"></a>

## hlsl::DxilInst_SampleBias::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2556 · function

```
void hlsl::DxilInst_SampleBias::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2556–2556

```
2556 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906008"></a>

## hlsl::DxilInst_SampleBias::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2557 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2557–2557

```
2557 Возвращает Instr->getOperand(3)
```

<a id="sym-1906009"></a>

## hlsl::DxilInst_SampleBias::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2558 · function

```
void hlsl::DxilInst_SampleBias::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2558–2558

```
2558 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906010"></a>

## hlsl::DxilInst_SampleBias::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2559 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2559–2559

```
2559 Возвращает Instr->getOperand(4)
```

<a id="sym-1906011"></a>

## hlsl::DxilInst_SampleBias::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2560 · function

```
void hlsl::DxilInst_SampleBias::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2560–2560

```
2560 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906012"></a>

## hlsl::DxilInst_SampleBias::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2561 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2561–2561

```
2561 Возвращает Instr->getOperand(5)
```

<a id="sym-1906013"></a>

## hlsl::DxilInst_SampleBias::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2562 · function

```
void hlsl::DxilInst_SampleBias::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2562–2562

```
2562 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906014"></a>

## hlsl::DxilInst_SampleBias::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2563 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2563–2563

```
2563 Возвращает Instr->getOperand(6)
```

<a id="sym-1906015"></a>

## hlsl::DxilInst_SampleBias::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2564 · function

```
void hlsl::DxilInst_SampleBias::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2564–2564

```
2564 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906016"></a>

## hlsl::DxilInst_SampleBias::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2565 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2565–2565

```
2565 Возвращает Instr->getOperand(7)
```

<a id="sym-1906017"></a>

## hlsl::DxilInst_SampleBias::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2566 · function

```
void hlsl::DxilInst_SampleBias::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2566–2566

```
2566 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906018"></a>

## hlsl::DxilInst_SampleBias::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2567 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2567–2567

```
2567 Возвращает Instr->getOperand(8)
```

<a id="sym-1906019"></a>

## hlsl::DxilInst_SampleBias::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2568 · function

```
void hlsl::DxilInst_SampleBias::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2568–2568

```
2568 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906020"></a>

## hlsl::DxilInst_SampleBias::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2569 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2569–2569

```
2569 Возвращает Instr->getOperand(9)
```

<a id="sym-1906021"></a>

## hlsl::DxilInst_SampleBias::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2570 · function

```
void hlsl::DxilInst_SampleBias::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 2570–2570

```
2570 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906022"></a>

## hlsl::DxilInst_SampleBias::get_bias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2571 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_bias() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2571–2571

```
2571 Возвращает Instr->getOperand(10)
```

<a id="sym-1906023"></a>

## hlsl::DxilInst_SampleBias::set_bias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2572 · function

```
void hlsl::DxilInst_SampleBias::set_bias(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 2572–2572

```
2572 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1906024"></a>

## hlsl::DxilInst_SampleBias::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2573 · function

```
llvm::Value * hlsl::DxilInst_SampleBias::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2573–2573

```
2573 Возвращает Instr->getOperand(11)
```

<a id="sym-1906025"></a>

## hlsl::DxilInst_SampleBias::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2574 · function

```
void hlsl::DxilInst_SampleBias::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 2574–2574

```
2574 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1906026"></a>

## hlsl::DxilInst_SampleLevel::DxilInst_SampleLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2581 · function

```
hlsl::DxilInst_SampleLevel::DxilInst_SampleLevel(llvm::Instruction * pInstr)
```

AST · строки 2581–2581

```
2581 Инициализирует — : Instr(pInstr)
2581 Пустое тело функции.
```

<a id="sym-1906027"></a>

## hlsl::DxilInst_SampleLevel::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2582 · function

```
hlsl::DxilInst_SampleLevel::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2582–2584

```
2583 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleLevel)
```

<a id="sym-1906028"></a>

## hlsl::DxilInst_SampleLevel::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2586 · function

```
bool hlsl::DxilInst_SampleLevel::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2586–2586

```
2586 Возвращает true
```

<a id="sym-1906029"></a>

## hlsl::DxilInst_SampleLevel::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2587 · function

```
bool hlsl::DxilInst_SampleLevel::isArgumentListValid() const
```

AST · строки 2587–2591

```
2588 Если (11 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2589   Возвращает false
2590 Возвращает true
```

<a id="sym-1906030"></a>

## hlsl::DxilInst_SampleLevel::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2593 · function

```
bool hlsl::DxilInst_SampleLevel::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2593–2593

```
2593 Возвращает false
```

<a id="sym-1906031"></a>

## hlsl::DxilInst_SampleLevel::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2608 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2608–2608

```
2608 Возвращает Instr->getOperand(1)
```

<a id="sym-1906032"></a>

## hlsl::DxilInst_SampleLevel::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2609 · function

```
void hlsl::DxilInst_SampleLevel::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2609–2609

```
2609 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906033"></a>

## hlsl::DxilInst_SampleLevel::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2610 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2610–2610

```
2610 Возвращает Instr->getOperand(2)
```

<a id="sym-1906034"></a>

## hlsl::DxilInst_SampleLevel::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2611 · function

```
void hlsl::DxilInst_SampleLevel::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2611–2611

```
2611 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906035"></a>

## hlsl::DxilInst_SampleLevel::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2612 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2612–2612

```
2612 Возвращает Instr->getOperand(3)
```

<a id="sym-1906036"></a>

## hlsl::DxilInst_SampleLevel::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2613 · function

```
void hlsl::DxilInst_SampleLevel::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2613–2613

```
2613 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906037"></a>

## hlsl::DxilInst_SampleLevel::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2614 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2614–2614

```
2614 Возвращает Instr->getOperand(4)
```

<a id="sym-1906038"></a>

## hlsl::DxilInst_SampleLevel::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2615 · function

```
void hlsl::DxilInst_SampleLevel::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2615–2615

```
2615 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906039"></a>

## hlsl::DxilInst_SampleLevel::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2616 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2616–2616

```
2616 Возвращает Instr->getOperand(5)
```

<a id="sym-1906040"></a>

## hlsl::DxilInst_SampleLevel::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2617 · function

```
void hlsl::DxilInst_SampleLevel::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2617–2617

```
2617 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906041"></a>

## hlsl::DxilInst_SampleLevel::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2618 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2618–2618

```
2618 Возвращает Instr->getOperand(6)
```

<a id="sym-1906042"></a>

## hlsl::DxilInst_SampleLevel::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2619 · function

```
void hlsl::DxilInst_SampleLevel::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2619–2619

```
2619 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906043"></a>

## hlsl::DxilInst_SampleLevel::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2620 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2620–2620

```
2620 Возвращает Instr->getOperand(7)
```

<a id="sym-1906044"></a>

## hlsl::DxilInst_SampleLevel::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2621 · function

```
void hlsl::DxilInst_SampleLevel::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2621–2621

```
2621 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906045"></a>

## hlsl::DxilInst_SampleLevel::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2622 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2622–2622

```
2622 Возвращает Instr->getOperand(8)
```

<a id="sym-1906046"></a>

## hlsl::DxilInst_SampleLevel::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2623 · function

```
void hlsl::DxilInst_SampleLevel::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2623–2623

```
2623 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906047"></a>

## hlsl::DxilInst_SampleLevel::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2624 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2624–2624

```
2624 Возвращает Instr->getOperand(9)
```

<a id="sym-1906048"></a>

## hlsl::DxilInst_SampleLevel::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2625 · function

```
void hlsl::DxilInst_SampleLevel::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 2625–2625

```
2625 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906049"></a>

## hlsl::DxilInst_SampleLevel::get_LOD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2626 · function

```
llvm::Value * hlsl::DxilInst_SampleLevel::get_LOD() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2626–2626

```
2626 Возвращает Instr->getOperand(10)
```

<a id="sym-1906050"></a>

## hlsl::DxilInst_SampleLevel::set_LOD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2627 · function

```
void hlsl::DxilInst_SampleLevel::set_LOD(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 2627–2627

```
2627 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1906051"></a>

## hlsl::DxilInst_SampleGrad::DxilInst_SampleGrad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2635 · function

```
hlsl::DxilInst_SampleGrad::DxilInst_SampleGrad(llvm::Instruction * pInstr)
```

AST · строки 2635–2635

```
2635 Инициализирует — : Instr(pInstr)
2635 Пустое тело функции.
```

<a id="sym-1906052"></a>

## hlsl::DxilInst_SampleGrad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2636 · function

```
hlsl::DxilInst_SampleGrad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleGrad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2636–2638

```
2637 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleGrad)
```

<a id="sym-1906053"></a>

## hlsl::DxilInst_SampleGrad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2640 · function

```
bool hlsl::DxilInst_SampleGrad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2640–2640

```
2640 Возвращает true
```

<a id="sym-1906054"></a>

## hlsl::DxilInst_SampleGrad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2641 · function

```
bool hlsl::DxilInst_SampleGrad::isArgumentListValid() const
```

AST · строки 2641–2645

```
2642 Если (17 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2643   Возвращает false
2644 Возвращает true
```

<a id="sym-1906055"></a>

## hlsl::DxilInst_SampleGrad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2647 · function

```
bool hlsl::DxilInst_SampleGrad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2647–2647

```
2647 Возвращает false
```

<a id="sym-1906056"></a>

## hlsl::DxilInst_SampleGrad::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2668 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2668–2668

```
2668 Возвращает Instr->getOperand(1)
```

<a id="sym-1906057"></a>

## hlsl::DxilInst_SampleGrad::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2669 · function

```
void hlsl::DxilInst_SampleGrad::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2669–2669

```
2669 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906058"></a>

## hlsl::DxilInst_SampleGrad::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2670 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2670–2670

```
2670 Возвращает Instr->getOperand(2)
```

<a id="sym-1906059"></a>

## hlsl::DxilInst_SampleGrad::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2671 · function

```
void hlsl::DxilInst_SampleGrad::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2671–2671

```
2671 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906060"></a>

## hlsl::DxilInst_SampleGrad::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2672 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2672–2672

```
2672 Возвращает Instr->getOperand(3)
```

<a id="sym-1906061"></a>

## hlsl::DxilInst_SampleGrad::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2673 · function

```
void hlsl::DxilInst_SampleGrad::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2673–2673

```
2673 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906062"></a>

## hlsl::DxilInst_SampleGrad::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2674 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2674–2674

```
2674 Возвращает Instr->getOperand(4)
```

<a id="sym-1906063"></a>

## hlsl::DxilInst_SampleGrad::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2675 · function

```
void hlsl::DxilInst_SampleGrad::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2675–2675

```
2675 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906064"></a>

## hlsl::DxilInst_SampleGrad::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2676 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2676–2676

```
2676 Возвращает Instr->getOperand(5)
```

<a id="sym-1906065"></a>

## hlsl::DxilInst_SampleGrad::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2677 · function

```
void hlsl::DxilInst_SampleGrad::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2677–2677

```
2677 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906066"></a>

## hlsl::DxilInst_SampleGrad::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2678 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2678–2678

```
2678 Возвращает Instr->getOperand(6)
```

<a id="sym-1906067"></a>

## hlsl::DxilInst_SampleGrad::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2679 · function

```
void hlsl::DxilInst_SampleGrad::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2679–2679

```
2679 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906068"></a>

## hlsl::DxilInst_SampleGrad::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2680 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2680–2680

```
2680 Возвращает Instr->getOperand(7)
```

<a id="sym-1906069"></a>

## hlsl::DxilInst_SampleGrad::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2681 · function

```
void hlsl::DxilInst_SampleGrad::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2681–2681

```
2681 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906070"></a>

## hlsl::DxilInst_SampleGrad::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2682 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2682–2682

```
2682 Возвращает Instr->getOperand(8)
```

<a id="sym-1906071"></a>

## hlsl::DxilInst_SampleGrad::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2683 · function

```
void hlsl::DxilInst_SampleGrad::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2683–2683

```
2683 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906072"></a>

## hlsl::DxilInst_SampleGrad::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2684 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2684–2684

```
2684 Возвращает Instr->getOperand(9)
```

<a id="sym-1906073"></a>

## hlsl::DxilInst_SampleGrad::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2685 · function

```
void hlsl::DxilInst_SampleGrad::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 2685–2685

```
2685 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906074"></a>

## hlsl::DxilInst_SampleGrad::get_ddx0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2686 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_ddx0() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2686–2686

```
2686 Возвращает Instr->getOperand(10)
```

<a id="sym-1906075"></a>

## hlsl::DxilInst_SampleGrad::set_ddx0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2687 · function

```
void hlsl::DxilInst_SampleGrad::set_ddx0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 2687–2687

```
2687 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1906076"></a>

## hlsl::DxilInst_SampleGrad::get_ddx1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2688 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_ddx1() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2688–2688

```
2688 Возвращает Instr->getOperand(11)
```

<a id="sym-1906077"></a>

## hlsl::DxilInst_SampleGrad::set_ddx1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2689 · function

```
void hlsl::DxilInst_SampleGrad::set_ddx1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 2689–2689

```
2689 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1906078"></a>

## hlsl::DxilInst_SampleGrad::get_ddx2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2690 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_ddx2() const
```

Возвращает результат Instr->getOperand с аргументами 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2690–2690

```
2690 Возвращает Instr->getOperand(12)
```

<a id="sym-1906079"></a>

## hlsl::DxilInst_SampleGrad::set_ddx2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2691 · function

```
void hlsl::DxilInst_SampleGrad::set_ddx2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 12, val. Сам вызов записан как отдельная инструкция.

AST · строки 2691–2691

```
2691 Вызывает Instr->setOperand(12, val)
```

<a id="sym-1906080"></a>

## hlsl::DxilInst_SampleGrad::get_ddy0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2692 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_ddy0() const
```

Возвращает результат Instr->getOperand с аргументами 13. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2692–2692

```
2692 Возвращает Instr->getOperand(13)
```

<a id="sym-1906081"></a>

## hlsl::DxilInst_SampleGrad::set_ddy0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2693 · function

```
void hlsl::DxilInst_SampleGrad::set_ddy0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 13, val. Сам вызов записан как отдельная инструкция.

AST · строки 2693–2693

```
2693 Вызывает Instr->setOperand(13, val)
```

<a id="sym-1906082"></a>

## hlsl::DxilInst_SampleGrad::get_ddy1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2694 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_ddy1() const
```

Возвращает результат Instr->getOperand с аргументами 14. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2694–2694

```
2694 Возвращает Instr->getOperand(14)
```

<a id="sym-1906083"></a>

## hlsl::DxilInst_SampleGrad::set_ddy1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2695 · function

```
void hlsl::DxilInst_SampleGrad::set_ddy1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 14, val. Сам вызов записан как отдельная инструкция.

AST · строки 2695–2695

```
2695 Вызывает Instr->setOperand(14, val)
```

<a id="sym-1906084"></a>

## hlsl::DxilInst_SampleGrad::get_ddy2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2696 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_ddy2() const
```

Возвращает результат Instr->getOperand с аргументами 15. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2696–2696

```
2696 Возвращает Instr->getOperand(15)
```

<a id="sym-1906085"></a>

## hlsl::DxilInst_SampleGrad::set_ddy2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2697 · function

```
void hlsl::DxilInst_SampleGrad::set_ddy2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 15, val. Сам вызов записан как отдельная инструкция.

AST · строки 2697–2697

```
2697 Вызывает Instr->setOperand(15, val)
```

<a id="sym-1906086"></a>

## hlsl::DxilInst_SampleGrad::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2698 · function

```
llvm::Value * hlsl::DxilInst_SampleGrad::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2698–2698

```
2698 Возвращает Instr->getOperand(16)
```

<a id="sym-1906087"></a>

## hlsl::DxilInst_SampleGrad::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2699 · function

```
void hlsl::DxilInst_SampleGrad::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 16, val. Сам вызов записан как отдельная инструкция.

AST · строки 2699–2699

```
2699 Вызывает Instr->setOperand(16, val)
```

<a id="sym-1906088"></a>

## hlsl::DxilInst_SampleCmp::DxilInst_SampleCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2707 · function

```
hlsl::DxilInst_SampleCmp::DxilInst_SampleCmp(llvm::Instruction * pInstr)
```

AST · строки 2707–2707

```
2707 Инициализирует — : Instr(pInstr)
2707 Пустое тело функции.
```

<a id="sym-1906089"></a>

## hlsl::DxilInst_SampleCmp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2708 · function

```
hlsl::DxilInst_SampleCmp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleCmp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2708–2710

```
2709 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleCmp)
```

<a id="sym-1906090"></a>

## hlsl::DxilInst_SampleCmp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2712 · function

```
bool hlsl::DxilInst_SampleCmp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2712–2712

```
2712 Возвращает true
```

<a id="sym-1906091"></a>

## hlsl::DxilInst_SampleCmp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2713 · function

```
bool hlsl::DxilInst_SampleCmp::isArgumentListValid() const
```

AST · строки 2713–2717

```
2714 Если (12 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2715   Возвращает false
2716 Возвращает true
```

<a id="sym-1906092"></a>

## hlsl::DxilInst_SampleCmp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2719 · function

```
bool hlsl::DxilInst_SampleCmp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2719–2719

```
2719 Возвращает false
```

<a id="sym-1906093"></a>

## hlsl::DxilInst_SampleCmp::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2735 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2735–2735

```
2735 Возвращает Instr->getOperand(1)
```

<a id="sym-1906094"></a>

## hlsl::DxilInst_SampleCmp::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2736 · function

```
void hlsl::DxilInst_SampleCmp::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2736–2736

```
2736 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906095"></a>

## hlsl::DxilInst_SampleCmp::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2737 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2737–2737

```
2737 Возвращает Instr->getOperand(2)
```

<a id="sym-1906096"></a>

## hlsl::DxilInst_SampleCmp::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2738 · function

```
void hlsl::DxilInst_SampleCmp::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2738–2738

```
2738 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906097"></a>

## hlsl::DxilInst_SampleCmp::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2739 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2739–2739

```
2739 Возвращает Instr->getOperand(3)
```

<a id="sym-1906098"></a>

## hlsl::DxilInst_SampleCmp::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2740 · function

```
void hlsl::DxilInst_SampleCmp::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2740–2740

```
2740 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906099"></a>

## hlsl::DxilInst_SampleCmp::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2741 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2741–2741

```
2741 Возвращает Instr->getOperand(4)
```

<a id="sym-1906100"></a>

## hlsl::DxilInst_SampleCmp::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2742 · function

```
void hlsl::DxilInst_SampleCmp::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2742–2742

```
2742 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906101"></a>

## hlsl::DxilInst_SampleCmp::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2743 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2743–2743

```
2743 Возвращает Instr->getOperand(5)
```

<a id="sym-1906102"></a>

## hlsl::DxilInst_SampleCmp::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2744 · function

```
void hlsl::DxilInst_SampleCmp::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2744–2744

```
2744 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906103"></a>

## hlsl::DxilInst_SampleCmp::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2745 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2745–2745

```
2745 Возвращает Instr->getOperand(6)
```

<a id="sym-1906104"></a>

## hlsl::DxilInst_SampleCmp::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2746 · function

```
void hlsl::DxilInst_SampleCmp::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2746–2746

```
2746 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906105"></a>

## hlsl::DxilInst_SampleCmp::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2747 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2747–2747

```
2747 Возвращает Instr->getOperand(7)
```

<a id="sym-1906106"></a>

## hlsl::DxilInst_SampleCmp::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2748 · function

```
void hlsl::DxilInst_SampleCmp::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2748–2748

```
2748 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906107"></a>

## hlsl::DxilInst_SampleCmp::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2749 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2749–2749

```
2749 Возвращает Instr->getOperand(8)
```

<a id="sym-1906108"></a>

## hlsl::DxilInst_SampleCmp::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2750 · function

```
void hlsl::DxilInst_SampleCmp::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2750–2750

```
2750 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906109"></a>

## hlsl::DxilInst_SampleCmp::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2751 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2751–2751

```
2751 Возвращает Instr->getOperand(9)
```

<a id="sym-1906110"></a>

## hlsl::DxilInst_SampleCmp::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2752 · function

```
void hlsl::DxilInst_SampleCmp::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 2752–2752

```
2752 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906111"></a>

## hlsl::DxilInst_SampleCmp::get_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2753 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_compareValue() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2753–2753

```
2753 Возвращает Instr->getOperand(10)
```

<a id="sym-1906112"></a>

## hlsl::DxilInst_SampleCmp::set_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2754 · function

```
void hlsl::DxilInst_SampleCmp::set_compareValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 2754–2754

```
2754 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1906113"></a>

## hlsl::DxilInst_SampleCmp::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2755 · function

```
llvm::Value * hlsl::DxilInst_SampleCmp::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2755–2755

```
2755 Возвращает Instr->getOperand(11)
```

<a id="sym-1906114"></a>

## hlsl::DxilInst_SampleCmp::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2756 · function

```
void hlsl::DxilInst_SampleCmp::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 2756–2756

```
2756 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1906115"></a>

## hlsl::DxilInst_SampleCmpLevelZero::DxilInst_SampleCmpLevelZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2764 · function

```
hlsl::DxilInst_SampleCmpLevelZero::DxilInst_SampleCmpLevelZero(llvm::Instruction * pInstr)
```

AST · строки 2764–2764

```
2764 Инициализирует — : Instr(pInstr)
2764 Пустое тело функции.
```

<a id="sym-1906116"></a>

## hlsl::DxilInst_SampleCmpLevelZero::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2765 · function

```
hlsl::DxilInst_SampleCmpLevelZero::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleCmpLevelZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2765–2768

```
2766 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleCmpLevelZero)
```

<a id="sym-1906117"></a>

## hlsl::DxilInst_SampleCmpLevelZero::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2770 · function

```
bool hlsl::DxilInst_SampleCmpLevelZero::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2770–2770

```
2770 Возвращает true
```

<a id="sym-1906118"></a>

## hlsl::DxilInst_SampleCmpLevelZero::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2771 · function

```
bool hlsl::DxilInst_SampleCmpLevelZero::isArgumentListValid() const
```

AST · строки 2771–2775

```
2772 Если (11 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2773   Возвращает false
2774 Возвращает true
```

<a id="sym-1906119"></a>

## hlsl::DxilInst_SampleCmpLevelZero::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2777 · function

```
bool hlsl::DxilInst_SampleCmpLevelZero::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2777–2777

```
2777 Возвращает false
```

<a id="sym-1906120"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2792 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2792–2792

```
2792 Возвращает Instr->getOperand(1)
```

<a id="sym-1906121"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2793 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2793–2793

```
2793 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906122"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2794 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2794–2794

```
2794 Возвращает Instr->getOperand(2)
```

<a id="sym-1906123"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2795 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2795–2795

```
2795 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906124"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2796 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2796–2796

```
2796 Возвращает Instr->getOperand(3)
```

<a id="sym-1906125"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2797 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2797–2797

```
2797 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906126"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2798 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2798–2798

```
2798 Возвращает Instr->getOperand(4)
```

<a id="sym-1906127"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2799 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2799–2799

```
2799 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906128"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2800 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2800–2800

```
2800 Возвращает Instr->getOperand(5)
```

<a id="sym-1906129"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2801 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2801–2801

```
2801 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906130"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2802 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2802–2802

```
2802 Возвращает Instr->getOperand(6)
```

<a id="sym-1906131"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2803 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2803–2803

```
2803 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906132"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2804 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2804–2804

```
2804 Возвращает Instr->getOperand(7)
```

<a id="sym-1906133"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2805 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2805–2805

```
2805 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906134"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2806 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2806–2806

```
2806 Возвращает Instr->getOperand(8)
```

<a id="sym-1906135"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2807 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2807–2807

```
2807 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906136"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2808 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2808–2808

```
2808 Возвращает Instr->getOperand(9)
```

<a id="sym-1906137"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2809 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 2809–2809

```
2809 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906138"></a>

## hlsl::DxilInst_SampleCmpLevelZero::get_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2810 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevelZero::get_compareValue() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2810–2810

```
2810 Возвращает Instr->getOperand(10)
```

<a id="sym-1906139"></a>

## hlsl::DxilInst_SampleCmpLevelZero::set_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2811 · function

```
void hlsl::DxilInst_SampleCmpLevelZero::set_compareValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 2811–2811

```
2811 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1906140"></a>

## hlsl::DxilInst_TextureLoad::DxilInst_TextureLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2818 · function

```
hlsl::DxilInst_TextureLoad::DxilInst_TextureLoad(llvm::Instruction * pInstr)
```

AST · строки 2818–2818

```
2818 Инициализирует — : Instr(pInstr)
2818 Пустое тело функции.
```

<a id="sym-1906141"></a>

## hlsl::DxilInst_TextureLoad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2819 · function

```
hlsl::DxilInst_TextureLoad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TextureLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2819–2821

```
2820 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TextureLoad)
```

<a id="sym-1906142"></a>

## hlsl::DxilInst_TextureLoad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2823 · function

```
bool hlsl::DxilInst_TextureLoad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2823–2823

```
2823 Возвращает true
```

<a id="sym-1906143"></a>

## hlsl::DxilInst_TextureLoad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2824 · function

```
bool hlsl::DxilInst_TextureLoad::isArgumentListValid() const
```

AST · строки 2824–2828

```
2825 Если (9 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2826   Возвращает false
2827 Возвращает true
```

<a id="sym-1906144"></a>

## hlsl::DxilInst_TextureLoad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2830 · function

```
bool hlsl::DxilInst_TextureLoad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2830–2830

```
2830 Возвращает false
```

<a id="sym-1906145"></a>

## hlsl::DxilInst_TextureLoad::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2843 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2843–2843

```
2843 Возвращает Instr->getOperand(1)
```

<a id="sym-1906146"></a>

## hlsl::DxilInst_TextureLoad::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2844 · function

```
void hlsl::DxilInst_TextureLoad::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2844–2844

```
2844 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906147"></a>

## hlsl::DxilInst_TextureLoad::get_mipLevelOrSampleCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2845 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_mipLevelOrSampleCount() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2845–2847

```
2846 Возвращает Instr->getOperand(2)
```

<a id="sym-1906148"></a>

## hlsl::DxilInst_TextureLoad::set_mipLevelOrSampleCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2848 · function

```
void hlsl::DxilInst_TextureLoad::set_mipLevelOrSampleCount(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2848–2850

```
2849 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906149"></a>

## hlsl::DxilInst_TextureLoad::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2851 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2851–2851

```
2851 Возвращает Instr->getOperand(3)
```

<a id="sym-1906150"></a>

## hlsl::DxilInst_TextureLoad::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2852 · function

```
void hlsl::DxilInst_TextureLoad::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2852–2852

```
2852 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906151"></a>

## hlsl::DxilInst_TextureLoad::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2853 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2853–2853

```
2853 Возвращает Instr->getOperand(4)
```

<a id="sym-1906152"></a>

## hlsl::DxilInst_TextureLoad::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2854 · function

```
void hlsl::DxilInst_TextureLoad::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2854–2854

```
2854 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906153"></a>

## hlsl::DxilInst_TextureLoad::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2855 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2855–2855

```
2855 Возвращает Instr->getOperand(5)
```

<a id="sym-1906154"></a>

## hlsl::DxilInst_TextureLoad::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2856 · function

```
void hlsl::DxilInst_TextureLoad::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2856–2856

```
2856 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906155"></a>

## hlsl::DxilInst_TextureLoad::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2857 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2857–2857

```
2857 Возвращает Instr->getOperand(6)
```

<a id="sym-1906156"></a>

## hlsl::DxilInst_TextureLoad::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2858 · function

```
void hlsl::DxilInst_TextureLoad::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2858–2858

```
2858 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906157"></a>

## hlsl::DxilInst_TextureLoad::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2859 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2859–2859

```
2859 Возвращает Instr->getOperand(7)
```

<a id="sym-1906158"></a>

## hlsl::DxilInst_TextureLoad::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2860 · function

```
void hlsl::DxilInst_TextureLoad::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2860–2860

```
2860 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906159"></a>

## hlsl::DxilInst_TextureLoad::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2861 · function

```
llvm::Value * hlsl::DxilInst_TextureLoad::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2861–2861

```
2861 Возвращает Instr->getOperand(8)
```

<a id="sym-1906160"></a>

## hlsl::DxilInst_TextureLoad::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2862 · function

```
void hlsl::DxilInst_TextureLoad::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2862–2862

```
2862 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906161"></a>

## hlsl::DxilInst_TextureStore::DxilInst_TextureStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2869 · function

```
hlsl::DxilInst_TextureStore::DxilInst_TextureStore(llvm::Instruction * pInstr)
```

AST · строки 2869–2869

```
2869 Инициализирует — : Instr(pInstr)
2869 Пустое тело функции.
```

<a id="sym-1906162"></a>

## hlsl::DxilInst_TextureStore::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2870 · function

```
hlsl::DxilInst_TextureStore::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TextureStore. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2870–2873

```
2871 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TextureStore)
```

<a id="sym-1906163"></a>

## hlsl::DxilInst_TextureStore::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2875 · function

```
bool hlsl::DxilInst_TextureStore::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2875–2875

```
2875 Возвращает true
```

<a id="sym-1906164"></a>

## hlsl::DxilInst_TextureStore::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2876 · function

```
bool hlsl::DxilInst_TextureStore::isArgumentListValid() const
```

AST · строки 2876–2880

```
2877 Если (10 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2878   Возвращает false
2879 Возвращает true
```

<a id="sym-1906165"></a>

## hlsl::DxilInst_TextureStore::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2882 · function

```
bool hlsl::DxilInst_TextureStore::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2882–2882

```
2882 Возвращает false
```

<a id="sym-1906166"></a>

## hlsl::DxilInst_TextureStore::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2896 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2896–2896

```
2896 Возвращает Instr->getOperand(1)
```

<a id="sym-1906167"></a>

## hlsl::DxilInst_TextureStore::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2897 · function

```
void hlsl::DxilInst_TextureStore::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2897–2897

```
2897 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906168"></a>

## hlsl::DxilInst_TextureStore::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2898 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2898–2898

```
2898 Возвращает Instr->getOperand(2)
```

<a id="sym-1906169"></a>

## hlsl::DxilInst_TextureStore::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2899 · function

```
void hlsl::DxilInst_TextureStore::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2899–2899

```
2899 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906170"></a>

## hlsl::DxilInst_TextureStore::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2900 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2900–2900

```
2900 Возвращает Instr->getOperand(3)
```

<a id="sym-1906171"></a>

## hlsl::DxilInst_TextureStore::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2901 · function

```
void hlsl::DxilInst_TextureStore::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2901–2901

```
2901 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906172"></a>

## hlsl::DxilInst_TextureStore::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2902 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2902–2902

```
2902 Возвращает Instr->getOperand(4)
```

<a id="sym-1906173"></a>

## hlsl::DxilInst_TextureStore::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2903 · function

```
void hlsl::DxilInst_TextureStore::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2903–2903

```
2903 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906174"></a>

## hlsl::DxilInst_TextureStore::get_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2904 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_value0() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2904–2904

```
2904 Возвращает Instr->getOperand(5)
```

<a id="sym-1906175"></a>

## hlsl::DxilInst_TextureStore::set_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2905 · function

```
void hlsl::DxilInst_TextureStore::set_value0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2905–2905

```
2905 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906176"></a>

## hlsl::DxilInst_TextureStore::get_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2906 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_value1() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2906–2906

```
2906 Возвращает Instr->getOperand(6)
```

<a id="sym-1906177"></a>

## hlsl::DxilInst_TextureStore::set_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2907 · function

```
void hlsl::DxilInst_TextureStore::set_value1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2907–2907

```
2907 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906178"></a>

## hlsl::DxilInst_TextureStore::get_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2908 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_value2() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2908–2908

```
2908 Возвращает Instr->getOperand(7)
```

<a id="sym-1906179"></a>

## hlsl::DxilInst_TextureStore::set_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2909 · function

```
void hlsl::DxilInst_TextureStore::set_value2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2909–2909

```
2909 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906180"></a>

## hlsl::DxilInst_TextureStore::get_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2910 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_value3() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2910–2910

```
2910 Возвращает Instr->getOperand(8)
```

<a id="sym-1906181"></a>

## hlsl::DxilInst_TextureStore::set_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2911 · function

```
void hlsl::DxilInst_TextureStore::set_value3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2911–2911

```
2911 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906182"></a>

## hlsl::DxilInst_TextureStore::get_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2912 · function

```
llvm::Value * hlsl::DxilInst_TextureStore::get_mask() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2912–2912

```
2912 Возвращает Instr->getOperand(9)
```

<a id="sym-1906183"></a>

## hlsl::DxilInst_TextureStore::set_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2913 · function

```
void hlsl::DxilInst_TextureStore::set_mask(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 2913–2913

```
2913 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906184"></a>

## hlsl::DxilInst_BufferLoad::DxilInst_BufferLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2920 · function

```
hlsl::DxilInst_BufferLoad::DxilInst_BufferLoad(llvm::Instruction * pInstr)
```

AST · строки 2920–2920

```
2920 Инициализирует — : Instr(pInstr)
2920 Пустое тело функции.
```

<a id="sym-1906185"></a>

## hlsl::DxilInst_BufferLoad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2921 · function

```
hlsl::DxilInst_BufferLoad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BufferLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2921–2923

```
2922 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BufferLoad)
```

<a id="sym-1906186"></a>

## hlsl::DxilInst_BufferLoad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2925 · function

```
bool hlsl::DxilInst_BufferLoad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2925–2925

```
2925 Возвращает true
```

<a id="sym-1906187"></a>

## hlsl::DxilInst_BufferLoad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2926 · function

```
bool hlsl::DxilInst_BufferLoad::isArgumentListValid() const
```

AST · строки 2926–2930

```
2927 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2928   Возвращает false
2929 Возвращает true
```

<a id="sym-1906188"></a>

## hlsl::DxilInst_BufferLoad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2932 · function

```
bool hlsl::DxilInst_BufferLoad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2932–2932

```
2932 Возвращает false
```

<a id="sym-1906189"></a>

## hlsl::DxilInst_BufferLoad::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2940 · function

```
llvm::Value * hlsl::DxilInst_BufferLoad::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2940–2940

```
2940 Возвращает Instr->getOperand(1)
```

<a id="sym-1906190"></a>

## hlsl::DxilInst_BufferLoad::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2941 · function

```
void hlsl::DxilInst_BufferLoad::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2941–2941

```
2941 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906191"></a>

## hlsl::DxilInst_BufferLoad::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2942 · function

```
llvm::Value * hlsl::DxilInst_BufferLoad::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2942–2942

```
2942 Возвращает Instr->getOperand(2)
```

<a id="sym-1906192"></a>

## hlsl::DxilInst_BufferLoad::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2943 · function

```
void hlsl::DxilInst_BufferLoad::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2943–2943

```
2943 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906193"></a>

## hlsl::DxilInst_BufferLoad::get_wot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2944 · function

```
llvm::Value * hlsl::DxilInst_BufferLoad::get_wot() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2944–2944

```
2944 Возвращает Instr->getOperand(3)
```

<a id="sym-1906194"></a>

## hlsl::DxilInst_BufferLoad::set_wot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2945 · function

```
void hlsl::DxilInst_BufferLoad::set_wot(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2945–2945

```
2945 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906195"></a>

## hlsl::DxilInst_BufferStore::DxilInst_BufferStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2952 · function

```
hlsl::DxilInst_BufferStore::DxilInst_BufferStore(llvm::Instruction * pInstr)
```

AST · строки 2952–2952

```
2952 Инициализирует — : Instr(pInstr)
2952 Пустое тело функции.
```

<a id="sym-1906196"></a>

## hlsl::DxilInst_BufferStore::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2953 · function

```
hlsl::DxilInst_BufferStore::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BufferStore. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2953–2955

```
2954 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BufferStore)
```

<a id="sym-1906197"></a>

## hlsl::DxilInst_BufferStore::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2957 · function

```
bool hlsl::DxilInst_BufferStore::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2957–2957

```
2957 Возвращает true
```

<a id="sym-1906198"></a>

## hlsl::DxilInst_BufferStore::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2958 · function

```
bool hlsl::DxilInst_BufferStore::isArgumentListValid() const
```

AST · строки 2958–2962

```
2959 Если (9 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2960   Возвращает false
2961 Возвращает true
```

<a id="sym-1906199"></a>

## hlsl::DxilInst_BufferStore::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2964 · function

```
bool hlsl::DxilInst_BufferStore::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2964–2964

```
2964 Возвращает false
```

<a id="sym-1906200"></a>

## hlsl::DxilInst_BufferStore::get_uav

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2977 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_uav() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2977–2977

```
2977 Возвращает Instr->getOperand(1)
```

<a id="sym-1906201"></a>

## hlsl::DxilInst_BufferStore::set_uav

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2978 · function

```
void hlsl::DxilInst_BufferStore::set_uav(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2978–2978

```
2978 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906202"></a>

## hlsl::DxilInst_BufferStore::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2979 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2979–2979

```
2979 Возвращает Instr->getOperand(2)
```

<a id="sym-1906203"></a>

## hlsl::DxilInst_BufferStore::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2980 · function

```
void hlsl::DxilInst_BufferStore::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2980–2980

```
2980 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906204"></a>

## hlsl::DxilInst_BufferStore::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2981 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2981–2981

```
2981 Возвращает Instr->getOperand(3)
```

<a id="sym-1906205"></a>

## hlsl::DxilInst_BufferStore::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2982 · function

```
void hlsl::DxilInst_BufferStore::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2982–2982

```
2982 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906206"></a>

## hlsl::DxilInst_BufferStore::get_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2983 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_value0() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2983–2983

```
2983 Возвращает Instr->getOperand(4)
```

<a id="sym-1906207"></a>

## hlsl::DxilInst_BufferStore::set_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2984 · function

```
void hlsl::DxilInst_BufferStore::set_value0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2984–2984

```
2984 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906208"></a>

## hlsl::DxilInst_BufferStore::get_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2985 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_value1() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2985–2985

```
2985 Возвращает Instr->getOperand(5)
```

<a id="sym-1906209"></a>

## hlsl::DxilInst_BufferStore::set_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2986 · function

```
void hlsl::DxilInst_BufferStore::set_value1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2986–2986

```
2986 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906210"></a>

## hlsl::DxilInst_BufferStore::get_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2987 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_value2() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2987–2987

```
2987 Возвращает Instr->getOperand(6)
```

<a id="sym-1906211"></a>

## hlsl::DxilInst_BufferStore::set_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2988 · function

```
void hlsl::DxilInst_BufferStore::set_value2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2988–2988

```
2988 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906212"></a>

## hlsl::DxilInst_BufferStore::get_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2989 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_value3() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2989–2989

```
2989 Возвращает Instr->getOperand(7)
```

<a id="sym-1906213"></a>

## hlsl::DxilInst_BufferStore::set_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2990 · function

```
void hlsl::DxilInst_BufferStore::set_value3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2990–2990

```
2990 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906214"></a>

## hlsl::DxilInst_BufferStore::get_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2991 · function

```
llvm::Value * hlsl::DxilInst_BufferStore::get_mask() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2991–2991

```
2991 Возвращает Instr->getOperand(8)
```

<a id="sym-1906215"></a>

## hlsl::DxilInst_BufferStore::set_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2992 · function

```
void hlsl::DxilInst_BufferStore::set_mask(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2992–2992

```
2992 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906216"></a>

## hlsl::DxilInst_BufferUpdateCounter::DxilInst_BufferUpdateCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3000 · function

```
hlsl::DxilInst_BufferUpdateCounter::DxilInst_BufferUpdateCounter(llvm::Instruction * pInstr)
```

AST · строки 3000–3000

```
3000 Инициализирует — : Instr(pInstr)
3000 Пустое тело функции.
```

<a id="sym-1906217"></a>

## hlsl::DxilInst_BufferUpdateCounter::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3001 · function

```
hlsl::DxilInst_BufferUpdateCounter::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::BufferUpdateCounter. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3001–3004

```
3002 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::BufferUpdateCounter)
```

<a id="sym-1906218"></a>

## hlsl::DxilInst_BufferUpdateCounter::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3006 · function

```
bool hlsl::DxilInst_BufferUpdateCounter::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3006–3006

```
3006 Возвращает true
```

<a id="sym-1906219"></a>

## hlsl::DxilInst_BufferUpdateCounter::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3007 · function

```
bool hlsl::DxilInst_BufferUpdateCounter::isArgumentListValid() const
```

AST · строки 3007–3011

```
3008 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3009   Возвращает false
3010 Возвращает true
```

<a id="sym-1906220"></a>

## hlsl::DxilInst_BufferUpdateCounter::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3013 · function

```
bool hlsl::DxilInst_BufferUpdateCounter::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3013–3013

```
3013 Возвращает false
```

<a id="sym-1906221"></a>

## hlsl::DxilInst_BufferUpdateCounter::get_uav

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3020 · function

```
llvm::Value * hlsl::DxilInst_BufferUpdateCounter::get_uav() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3020–3020

```
3020 Возвращает Instr->getOperand(1)
```

<a id="sym-1906222"></a>

## hlsl::DxilInst_BufferUpdateCounter::set_uav

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3021 · function

```
void hlsl::DxilInst_BufferUpdateCounter::set_uav(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3021–3021

```
3021 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906223"></a>

## hlsl::DxilInst_BufferUpdateCounter::get_inc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3022 · function

```
llvm::Value * hlsl::DxilInst_BufferUpdateCounter::get_inc() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3022–3022

```
3022 Возвращает Instr->getOperand(2)
```

<a id="sym-1906224"></a>

## hlsl::DxilInst_BufferUpdateCounter::set_inc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3023 · function

```
void hlsl::DxilInst_BufferUpdateCounter::set_inc(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3023–3023

```
3023 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906225"></a>

## hlsl::DxilInst_CheckAccessFullyMapped::DxilInst_CheckAccessFullyMapped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3031 · function

```
hlsl::DxilInst_CheckAccessFullyMapped::DxilInst_CheckAccessFullyMapped(llvm::Instruction * pInstr)
```

AST · строки 3031–3031

```
3031 Инициализирует — : Instr(pInstr)
3031 Пустое тело функции.
```

<a id="sym-1906226"></a>

## hlsl::DxilInst_CheckAccessFullyMapped::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3032 · function

```
hlsl::DxilInst_CheckAccessFullyMapped::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::CheckAccessFullyMapped. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3032–3035

```
3033 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::CheckAccessFullyMapped)
```

<a id="sym-1906227"></a>

## hlsl::DxilInst_CheckAccessFullyMapped::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3037 · function

```
bool hlsl::DxilInst_CheckAccessFullyMapped::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3037–3037

```
3037 Возвращает true
```

<a id="sym-1906228"></a>

## hlsl::DxilInst_CheckAccessFullyMapped::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3038 · function

```
bool hlsl::DxilInst_CheckAccessFullyMapped::isArgumentListValid() const
```

AST · строки 3038–3042

```
3039 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3040   Возвращает false
3041 Возвращает true
```

<a id="sym-1906229"></a>

## hlsl::DxilInst_CheckAccessFullyMapped::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3044 · function

```
bool hlsl::DxilInst_CheckAccessFullyMapped::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3044–3044

```
3044 Возвращает false
```

<a id="sym-1906230"></a>

## hlsl::DxilInst_CheckAccessFullyMapped::get_status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3050 · function

```
llvm::Value * hlsl::DxilInst_CheckAccessFullyMapped::get_status() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3050–3050

```
3050 Возвращает Instr->getOperand(1)
```

<a id="sym-1906231"></a>

## hlsl::DxilInst_CheckAccessFullyMapped::set_status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3051 · function

```
void hlsl::DxilInst_CheckAccessFullyMapped::set_status(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3051–3051

```
3051 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906232"></a>

## hlsl::DxilInst_GetDimensions::DxilInst_GetDimensions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3058 · function

```
hlsl::DxilInst_GetDimensions::DxilInst_GetDimensions(llvm::Instruction * pInstr)
```

AST · строки 3058–3058

```
3058 Инициализирует — : Instr(pInstr)
3058 Пустое тело функции.
```

<a id="sym-1906233"></a>

## hlsl::DxilInst_GetDimensions::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3059 · function

```
hlsl::DxilInst_GetDimensions::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::GetDimensions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3059–3062

```
3060 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::GetDimensions)
```

<a id="sym-1906234"></a>

## hlsl::DxilInst_GetDimensions::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3064 · function

```
bool hlsl::DxilInst_GetDimensions::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3064–3064

```
3064 Возвращает true
```

<a id="sym-1906235"></a>

## hlsl::DxilInst_GetDimensions::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3065 · function

```
bool hlsl::DxilInst_GetDimensions::isArgumentListValid() const
```

AST · строки 3065–3069

```
3066 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3067   Возвращает false
3068 Возвращает true
```

<a id="sym-1906236"></a>

## hlsl::DxilInst_GetDimensions::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3071 · function

```
bool hlsl::DxilInst_GetDimensions::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3071–3071

```
3071 Возвращает false
```

<a id="sym-1906237"></a>

## hlsl::DxilInst_GetDimensions::get_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3078 · function

```
llvm::Value * hlsl::DxilInst_GetDimensions::get_handle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3078–3078

```
3078 Возвращает Instr->getOperand(1)
```

<a id="sym-1906238"></a>

## hlsl::DxilInst_GetDimensions::set_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3079 · function

```
void hlsl::DxilInst_GetDimensions::set_handle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3079–3079

```
3079 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906239"></a>

## hlsl::DxilInst_GetDimensions::get_mipLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3080 · function

```
llvm::Value * hlsl::DxilInst_GetDimensions::get_mipLevel() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3080–3080

```
3080 Возвращает Instr->getOperand(2)
```

<a id="sym-1906240"></a>

## hlsl::DxilInst_GetDimensions::set_mipLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3081 · function

```
void hlsl::DxilInst_GetDimensions::set_mipLevel(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3081–3081

```
3081 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906241"></a>

## hlsl::DxilInst_TextureGather::DxilInst_TextureGather

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3089 · function

```
hlsl::DxilInst_TextureGather::DxilInst_TextureGather(llvm::Instruction * pInstr)
```

AST · строки 3089–3089

```
3089 Инициализирует — : Instr(pInstr)
3089 Пустое тело функции.
```

<a id="sym-1906242"></a>

## hlsl::DxilInst_TextureGather::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3090 · function

```
hlsl::DxilInst_TextureGather::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TextureGather. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3090–3093

```
3091 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TextureGather)
```

<a id="sym-1906243"></a>

## hlsl::DxilInst_TextureGather::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3095 · function

```
bool hlsl::DxilInst_TextureGather::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3095–3095

```
3095 Возвращает true
```

<a id="sym-1906244"></a>

## hlsl::DxilInst_TextureGather::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3096 · function

```
bool hlsl::DxilInst_TextureGather::isArgumentListValid() const
```

AST · строки 3096–3100

```
3097 Если (10 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3098   Возвращает false
3099 Возвращает true
```

<a id="sym-1906245"></a>

## hlsl::DxilInst_TextureGather::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3102 · function

```
bool hlsl::DxilInst_TextureGather::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3102–3102

```
3102 Возвращает false
```

<a id="sym-1906246"></a>

## hlsl::DxilInst_TextureGather::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3116 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3116–3116

```
3116 Возвращает Instr->getOperand(1)
```

<a id="sym-1906247"></a>

## hlsl::DxilInst_TextureGather::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3117 · function

```
void hlsl::DxilInst_TextureGather::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3117–3117

```
3117 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906248"></a>

## hlsl::DxilInst_TextureGather::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3118 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3118–3118

```
3118 Возвращает Instr->getOperand(2)
```

<a id="sym-1906249"></a>

## hlsl::DxilInst_TextureGather::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3119 · function

```
void hlsl::DxilInst_TextureGather::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3119–3119

```
3119 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906250"></a>

## hlsl::DxilInst_TextureGather::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3120 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3120–3120

```
3120 Возвращает Instr->getOperand(3)
```

<a id="sym-1906251"></a>

## hlsl::DxilInst_TextureGather::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3121 · function

```
void hlsl::DxilInst_TextureGather::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3121–3121

```
3121 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906252"></a>

## hlsl::DxilInst_TextureGather::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3122 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3122–3122

```
3122 Возвращает Instr->getOperand(4)
```

<a id="sym-1906253"></a>

## hlsl::DxilInst_TextureGather::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3123 · function

```
void hlsl::DxilInst_TextureGather::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 3123–3123

```
3123 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906254"></a>

## hlsl::DxilInst_TextureGather::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3124 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3124–3124

```
3124 Возвращает Instr->getOperand(5)
```

<a id="sym-1906255"></a>

## hlsl::DxilInst_TextureGather::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3125 · function

```
void hlsl::DxilInst_TextureGather::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 3125–3125

```
3125 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906256"></a>

## hlsl::DxilInst_TextureGather::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3126 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3126–3126

```
3126 Возвращает Instr->getOperand(6)
```

<a id="sym-1906257"></a>

## hlsl::DxilInst_TextureGather::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3127 · function

```
void hlsl::DxilInst_TextureGather::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 3127–3127

```
3127 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906258"></a>

## hlsl::DxilInst_TextureGather::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3128 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3128–3128

```
3128 Возвращает Instr->getOperand(7)
```

<a id="sym-1906259"></a>

## hlsl::DxilInst_TextureGather::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3129 · function

```
void hlsl::DxilInst_TextureGather::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 3129–3129

```
3129 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906260"></a>

## hlsl::DxilInst_TextureGather::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3130 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3130–3130

```
3130 Возвращает Instr->getOperand(8)
```

<a id="sym-1906261"></a>

## hlsl::DxilInst_TextureGather::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3131 · function

```
void hlsl::DxilInst_TextureGather::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 3131–3131

```
3131 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906262"></a>

## hlsl::DxilInst_TextureGather::get_channel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3132 · function

```
llvm::Value * hlsl::DxilInst_TextureGather::get_channel() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3132–3132

```
3132 Возвращает Instr->getOperand(9)
```

<a id="sym-1906263"></a>

## hlsl::DxilInst_TextureGather::set_channel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3133 · function

```
void hlsl::DxilInst_TextureGather::set_channel(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 3133–3133

```
3133 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906264"></a>

## hlsl::DxilInst_TextureGatherCmp::DxilInst_TextureGatherCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3141 · function

```
hlsl::DxilInst_TextureGatherCmp::DxilInst_TextureGatherCmp(llvm::Instruction * pInstr)
```

AST · строки 3141–3141

```
3141 Инициализирует — : Instr(pInstr)
3141 Пустое тело функции.
```

<a id="sym-1906265"></a>

## hlsl::DxilInst_TextureGatherCmp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3142 · function

```
hlsl::DxilInst_TextureGatherCmp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TextureGatherCmp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3142–3145

```
3143 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TextureGatherCmp)
```

<a id="sym-1906266"></a>

## hlsl::DxilInst_TextureGatherCmp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3147 · function

```
bool hlsl::DxilInst_TextureGatherCmp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3147–3147

```
3147 Возвращает true
```

<a id="sym-1906267"></a>

## hlsl::DxilInst_TextureGatherCmp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3148 · function

```
bool hlsl::DxilInst_TextureGatherCmp::isArgumentListValid() const
```

AST · строки 3148–3152

```
3149 Если (11 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3150   Возвращает false
3151 Возвращает true
```

<a id="sym-1906268"></a>

## hlsl::DxilInst_TextureGatherCmp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3154 · function

```
bool hlsl::DxilInst_TextureGatherCmp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3154–3154

```
3154 Возвращает false
```

<a id="sym-1906269"></a>

## hlsl::DxilInst_TextureGatherCmp::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3169 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3169–3169

```
3169 Возвращает Instr->getOperand(1)
```

<a id="sym-1906270"></a>

## hlsl::DxilInst_TextureGatherCmp::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3170 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3170–3170

```
3170 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906271"></a>

## hlsl::DxilInst_TextureGatherCmp::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3171 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3171–3171

```
3171 Возвращает Instr->getOperand(2)
```

<a id="sym-1906272"></a>

## hlsl::DxilInst_TextureGatherCmp::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3172 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3172–3172

```
3172 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906273"></a>

## hlsl::DxilInst_TextureGatherCmp::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3173 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3173–3173

```
3173 Возвращает Instr->getOperand(3)
```

<a id="sym-1906274"></a>

## hlsl::DxilInst_TextureGatherCmp::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3174 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3174–3174

```
3174 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906275"></a>

## hlsl::DxilInst_TextureGatherCmp::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3175 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3175–3175

```
3175 Возвращает Instr->getOperand(4)
```

<a id="sym-1906276"></a>

## hlsl::DxilInst_TextureGatherCmp::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3176 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 3176–3176

```
3176 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906277"></a>

## hlsl::DxilInst_TextureGatherCmp::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3177 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3177–3177

```
3177 Возвращает Instr->getOperand(5)
```

<a id="sym-1906278"></a>

## hlsl::DxilInst_TextureGatherCmp::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3178 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 3178–3178

```
3178 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906279"></a>

## hlsl::DxilInst_TextureGatherCmp::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3179 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3179–3179

```
3179 Возвращает Instr->getOperand(6)
```

<a id="sym-1906280"></a>

## hlsl::DxilInst_TextureGatherCmp::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3180 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 3180–3180

```
3180 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906281"></a>

## hlsl::DxilInst_TextureGatherCmp::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3181 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3181–3181

```
3181 Возвращает Instr->getOperand(7)
```

<a id="sym-1906282"></a>

## hlsl::DxilInst_TextureGatherCmp::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3182 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 3182–3182

```
3182 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906283"></a>

## hlsl::DxilInst_TextureGatherCmp::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3183 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3183–3183

```
3183 Возвращает Instr->getOperand(8)
```

<a id="sym-1906284"></a>

## hlsl::DxilInst_TextureGatherCmp::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3184 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 3184–3184

```
3184 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906285"></a>

## hlsl::DxilInst_TextureGatherCmp::get_channel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3185 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_channel() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3185–3185

```
3185 Возвращает Instr->getOperand(9)
```

<a id="sym-1906286"></a>

## hlsl::DxilInst_TextureGatherCmp::set_channel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3186 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_channel(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 3186–3186

```
3186 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906287"></a>

## hlsl::DxilInst_TextureGatherCmp::get_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3187 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherCmp::get_compareValue() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3187–3187

```
3187 Возвращает Instr->getOperand(10)
```

<a id="sym-1906288"></a>

## hlsl::DxilInst_TextureGatherCmp::set_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3188 · function

```
void hlsl::DxilInst_TextureGatherCmp::set_compareValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 3188–3188

```
3188 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1906289"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::DxilInst_Texture2DMSGetSamplePosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3195 · function

```
hlsl::DxilInst_Texture2DMSGetSamplePosition::DxilInst_Texture2DMSGetSamplePosition(llvm::Instruction * pInstr)
```

AST · строки 3195–3196

```
3196 Инициализирует — : Instr(pInstr)
3196 Пустое тело функции.
```

<a id="sym-1906290"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3197 · function

```
hlsl::DxilInst_Texture2DMSGetSamplePosition::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::Texture2DMSGetSamplePosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3197–3200

```
3198 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::Texture2DMSGetSamplePosition)
```

<a id="sym-1906291"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3202 · function

```
bool hlsl::DxilInst_Texture2DMSGetSamplePosition::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3202–3202

```
3202 Возвращает true
```

<a id="sym-1906292"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3203 · function

```
bool hlsl::DxilInst_Texture2DMSGetSamplePosition::isArgumentListValid() const
```

AST · строки 3203–3207

```
3204 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3205   Возвращает false
3206 Возвращает true
```

<a id="sym-1906293"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3209 · function

```
bool hlsl::DxilInst_Texture2DMSGetSamplePosition::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3209–3209

```
3209 Возвращает false
```

<a id="sym-1906294"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3216 · function

```
llvm::Value * hlsl::DxilInst_Texture2DMSGetSamplePosition::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3216–3216

```
3216 Возвращает Instr->getOperand(1)
```

<a id="sym-1906295"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3217 · function

```
void hlsl::DxilInst_Texture2DMSGetSamplePosition::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3217–3217

```
3217 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906296"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3218 · function

```
llvm::Value * hlsl::DxilInst_Texture2DMSGetSamplePosition::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3218–3218

```
3218 Возвращает Instr->getOperand(2)
```

<a id="sym-1906297"></a>

## hlsl::DxilInst_Texture2DMSGetSamplePosition::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3219 · function

```
void hlsl::DxilInst_Texture2DMSGetSamplePosition::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3219–3219

```
3219 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906298"></a>

## hlsl::DxilInst_RenderTargetGetSamplePosition::DxilInst_RenderTargetGetSamplePosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3226 · function

```
hlsl::DxilInst_RenderTargetGetSamplePosition::DxilInst_RenderTargetGetSamplePosition(llvm::Instruction * pInstr)
```

AST · строки 3226–3227

```
3227 Инициализирует — : Instr(pInstr)
3227 Пустое тело функции.
```

<a id="sym-1906299"></a>

## hlsl::DxilInst_RenderTargetGetSamplePosition::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3228 · function

```
hlsl::DxilInst_RenderTargetGetSamplePosition::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RenderTargetGetSamplePosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3228–3231

```
3229 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RenderTargetGetSamplePosition)
```

<a id="sym-1906300"></a>

## hlsl::DxilInst_RenderTargetGetSamplePosition::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3233 · function

```
bool hlsl::DxilInst_RenderTargetGetSamplePosition::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3233–3233

```
3233 Возвращает true
```

<a id="sym-1906301"></a>

## hlsl::DxilInst_RenderTargetGetSamplePosition::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3234 · function

```
bool hlsl::DxilInst_RenderTargetGetSamplePosition::isArgumentListValid() const
```

AST · строки 3234–3238

```
3235 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3236   Возвращает false
3237 Возвращает true
```

<a id="sym-1906302"></a>

## hlsl::DxilInst_RenderTargetGetSamplePosition::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3240 · function

```
bool hlsl::DxilInst_RenderTargetGetSamplePosition::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3240–3240

```
3240 Возвращает false
```

<a id="sym-1906303"></a>

## hlsl::DxilInst_RenderTargetGetSamplePosition::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3246 · function

```
llvm::Value * hlsl::DxilInst_RenderTargetGetSamplePosition::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3246–3246

```
3246 Возвращает Instr->getOperand(1)
```

<a id="sym-1906304"></a>

## hlsl::DxilInst_RenderTargetGetSamplePosition::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3247 · function

```
void hlsl::DxilInst_RenderTargetGetSamplePosition::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3247–3247

```
3247 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906305"></a>

## hlsl::DxilInst_RenderTargetGetSampleCount::DxilInst_RenderTargetGetSampleCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3254 · function

```
hlsl::DxilInst_RenderTargetGetSampleCount::DxilInst_RenderTargetGetSampleCount(llvm::Instruction * pInstr)
```

AST · строки 3254–3255

```
3255 Инициализирует — : Instr(pInstr)
3255 Пустое тело функции.
```

<a id="sym-1906306"></a>

## hlsl::DxilInst_RenderTargetGetSampleCount::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3256 · function

```
hlsl::DxilInst_RenderTargetGetSampleCount::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RenderTargetGetSampleCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3256–3259

```
3257 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RenderTargetGetSampleCount)
```

<a id="sym-1906307"></a>

## hlsl::DxilInst_RenderTargetGetSampleCount::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3261 · function

```
bool hlsl::DxilInst_RenderTargetGetSampleCount::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3261–3261

```
3261 Возвращает true
```

<a id="sym-1906308"></a>

## hlsl::DxilInst_RenderTargetGetSampleCount::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3262 · function

```
bool hlsl::DxilInst_RenderTargetGetSampleCount::isArgumentListValid() const
```

AST · строки 3262–3266

```
3263 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3264   Возвращает false
3265 Возвращает true
```

<a id="sym-1906309"></a>

## hlsl::DxilInst_RenderTargetGetSampleCount::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3268 · function

```
bool hlsl::DxilInst_RenderTargetGetSampleCount::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3268–3268

```
3268 Возвращает false
```

<a id="sym-1906310"></a>

## hlsl::DxilInst_AtomicBinOp::DxilInst_AtomicBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3275 · function

```
hlsl::DxilInst_AtomicBinOp::DxilInst_AtomicBinOp(llvm::Instruction * pInstr)
```

AST · строки 3275–3275

```
3275 Инициализирует — : Instr(pInstr)
3275 Пустое тело функции.
```

<a id="sym-1906311"></a>

## hlsl::DxilInst_AtomicBinOp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3276 · function

```
hlsl::DxilInst_AtomicBinOp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::AtomicBinOp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3276–3278

```
3277 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::AtomicBinOp)
```

<a id="sym-1906312"></a>

## hlsl::DxilInst_AtomicBinOp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3280 · function

```
bool hlsl::DxilInst_AtomicBinOp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3280–3280

```
3280 Возвращает true
```

<a id="sym-1906313"></a>

## hlsl::DxilInst_AtomicBinOp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3281 · function

```
bool hlsl::DxilInst_AtomicBinOp::isArgumentListValid() const
```

AST · строки 3281–3285

```
3282 Если (7 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3283   Возвращает false
3284 Возвращает true
```

<a id="sym-1906314"></a>

## hlsl::DxilInst_AtomicBinOp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3287 · function

```
bool hlsl::DxilInst_AtomicBinOp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3287–3287

```
3287 Возвращает false
```

<a id="sym-1906315"></a>

## hlsl::DxilInst_AtomicBinOp::get_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3298 · function

```
llvm::Value * hlsl::DxilInst_AtomicBinOp::get_handle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3298–3298

```
3298 Возвращает Instr->getOperand(1)
```

<a id="sym-1906316"></a>

## hlsl::DxilInst_AtomicBinOp::set_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3299 · function

```
void hlsl::DxilInst_AtomicBinOp::set_handle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3299–3299

```
3299 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906317"></a>

## hlsl::DxilInst_AtomicBinOp::get_atomicOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3300 · function

```
llvm::Value * hlsl::DxilInst_AtomicBinOp::get_atomicOp() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3300–3300

```
3300 Возвращает Instr->getOperand(2)
```

<a id="sym-1906318"></a>

## hlsl::DxilInst_AtomicBinOp::set_atomicOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3301 · function

```
void hlsl::DxilInst_AtomicBinOp::set_atomicOp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3301–3301

```
3301 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906319"></a>

## hlsl::DxilInst_AtomicBinOp::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3302 · function

```
llvm::Value * hlsl::DxilInst_AtomicBinOp::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3302–3302

```
3302 Возвращает Instr->getOperand(3)
```

<a id="sym-1906320"></a>

## hlsl::DxilInst_AtomicBinOp::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3303 · function

```
void hlsl::DxilInst_AtomicBinOp::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3303–3303

```
3303 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906321"></a>

## hlsl::DxilInst_AtomicBinOp::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3304 · function

```
llvm::Value * hlsl::DxilInst_AtomicBinOp::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3304–3304

```
3304 Возвращает Instr->getOperand(4)
```

<a id="sym-1906322"></a>

## hlsl::DxilInst_AtomicBinOp::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3305 · function

```
void hlsl::DxilInst_AtomicBinOp::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 3305–3305

```
3305 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906323"></a>

## hlsl::DxilInst_AtomicBinOp::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3306 · function

```
llvm::Value * hlsl::DxilInst_AtomicBinOp::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3306–3306

```
3306 Возвращает Instr->getOperand(5)
```

<a id="sym-1906324"></a>

## hlsl::DxilInst_AtomicBinOp::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3307 · function

```
void hlsl::DxilInst_AtomicBinOp::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 3307–3307

```
3307 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906325"></a>

## hlsl::DxilInst_AtomicBinOp::get_newValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3308 · function

```
llvm::Value * hlsl::DxilInst_AtomicBinOp::get_newValue() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3308–3308

```
3308 Возвращает Instr->getOperand(6)
```

<a id="sym-1906326"></a>

## hlsl::DxilInst_AtomicBinOp::set_newValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3309 · function

```
void hlsl::DxilInst_AtomicBinOp::set_newValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 3309–3309

```
3309 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906327"></a>

## hlsl::DxilInst_AtomicCompareExchange::DxilInst_AtomicCompareExchange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3316 · function

```
hlsl::DxilInst_AtomicCompareExchange::DxilInst_AtomicCompareExchange(llvm::Instruction * pInstr)
```

AST · строки 3316–3316

```
3316 Инициализирует — : Instr(pInstr)
3316 Пустое тело функции.
```

<a id="sym-1906328"></a>

## hlsl::DxilInst_AtomicCompareExchange::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3317 · function

```
hlsl::DxilInst_AtomicCompareExchange::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::AtomicCompareExchange. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3317–3320

```
3318 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::AtomicCompareExchange)
```

<a id="sym-1906329"></a>

## hlsl::DxilInst_AtomicCompareExchange::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3322 · function

```
bool hlsl::DxilInst_AtomicCompareExchange::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3322–3322

```
3322 Возвращает true
```

<a id="sym-1906330"></a>

## hlsl::DxilInst_AtomicCompareExchange::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3323 · function

```
bool hlsl::DxilInst_AtomicCompareExchange::isArgumentListValid() const
```

AST · строки 3323–3327

```
3324 Если (7 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3325   Возвращает false
3326 Возвращает true
```

<a id="sym-1906331"></a>

## hlsl::DxilInst_AtomicCompareExchange::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3329 · function

```
bool hlsl::DxilInst_AtomicCompareExchange::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3329–3329

```
3329 Возвращает false
```

<a id="sym-1906332"></a>

## hlsl::DxilInst_AtomicCompareExchange::get_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3340 · function

```
llvm::Value * hlsl::DxilInst_AtomicCompareExchange::get_handle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3340–3340

```
3340 Возвращает Instr->getOperand(1)
```

<a id="sym-1906333"></a>

## hlsl::DxilInst_AtomicCompareExchange::set_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3341 · function

```
void hlsl::DxilInst_AtomicCompareExchange::set_handle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3341–3341

```
3341 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906334"></a>

## hlsl::DxilInst_AtomicCompareExchange::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3342 · function

```
llvm::Value * hlsl::DxilInst_AtomicCompareExchange::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3342–3342

```
3342 Возвращает Instr->getOperand(2)
```

<a id="sym-1906335"></a>

## hlsl::DxilInst_AtomicCompareExchange::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3343 · function

```
void hlsl::DxilInst_AtomicCompareExchange::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3343–3343

```
3343 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906336"></a>

## hlsl::DxilInst_AtomicCompareExchange::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3344 · function

```
llvm::Value * hlsl::DxilInst_AtomicCompareExchange::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3344–3344

```
3344 Возвращает Instr->getOperand(3)
```

<a id="sym-1906337"></a>

## hlsl::DxilInst_AtomicCompareExchange::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3345 · function

```
void hlsl::DxilInst_AtomicCompareExchange::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3345–3345

```
3345 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906338"></a>

## hlsl::DxilInst_AtomicCompareExchange::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3346 · function

```
llvm::Value * hlsl::DxilInst_AtomicCompareExchange::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3346–3346

```
3346 Возвращает Instr->getOperand(4)
```

<a id="sym-1906339"></a>

## hlsl::DxilInst_AtomicCompareExchange::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3347 · function

```
void hlsl::DxilInst_AtomicCompareExchange::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 3347–3347

```
3347 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906340"></a>

## hlsl::DxilInst_AtomicCompareExchange::get_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3348 · function

```
llvm::Value * hlsl::DxilInst_AtomicCompareExchange::get_compareValue() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3348–3348

```
3348 Возвращает Instr->getOperand(5)
```

<a id="sym-1906341"></a>

## hlsl::DxilInst_AtomicCompareExchange::set_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3349 · function

```
void hlsl::DxilInst_AtomicCompareExchange::set_compareValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 3349–3349

```
3349 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906342"></a>

## hlsl::DxilInst_AtomicCompareExchange::get_newValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3350 · function

```
llvm::Value * hlsl::DxilInst_AtomicCompareExchange::get_newValue() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3350–3350

```
3350 Возвращает Instr->getOperand(6)
```

<a id="sym-1906343"></a>

## hlsl::DxilInst_AtomicCompareExchange::set_newValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3351 · function

```
void hlsl::DxilInst_AtomicCompareExchange::set_newValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 3351–3351

```
3351 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906344"></a>

## hlsl::DxilInst_Barrier::DxilInst_Barrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3358 · function

```
hlsl::DxilInst_Barrier::DxilInst_Barrier(llvm::Instruction * pInstr)
```

AST · строки 3358–3358

```
3358 Инициализирует — : Instr(pInstr)
3358 Пустое тело функции.
```

<a id="sym-1906345"></a>

## hlsl::DxilInst_Barrier::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3359 · function

```
hlsl::DxilInst_Barrier::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Barrier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3359–3361

```
3360 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Barrier)
```

<a id="sym-1906346"></a>

## hlsl::DxilInst_Barrier::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3363 · function

```
bool hlsl::DxilInst_Barrier::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3363–3363

```
3363 Возвращает true
```

<a id="sym-1906347"></a>

## hlsl::DxilInst_Barrier::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3364 · function

```
bool hlsl::DxilInst_Barrier::isArgumentListValid() const
```

AST · строки 3364–3368

```
3365 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3366   Возвращает false
3367 Возвращает true
```

<a id="sym-1906348"></a>

## hlsl::DxilInst_Barrier::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3370 · function

```
bool hlsl::DxilInst_Barrier::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3370–3370

```
3370 Возвращает false
```

<a id="sym-1906349"></a>

## hlsl::DxilInst_Barrier::get_barrierMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3376 · function

```
llvm::Value * hlsl::DxilInst_Barrier::get_barrierMode() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3376–3376

```
3376 Возвращает Instr->getOperand(1)
```

<a id="sym-1906350"></a>

## hlsl::DxilInst_Barrier::set_barrierMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3377 · function

```
void hlsl::DxilInst_Barrier::set_barrierMode(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3377–3377

```
3377 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906351"></a>

## hlsl::DxilInst_Barrier::get_barrierMode_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3378 · function

```
int32_t hlsl::DxilInst_Barrier::get_barrierMode_val() const
```

AST · строки 3378–3381

```
3379 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(1)) ->getZExtValue())
```

<a id="sym-1906352"></a>

## hlsl::DxilInst_Barrier::set_barrierMode_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3382 · function

```
void hlsl::DxilInst_Barrier::set_barrierMode_val(int32_t val)
```

AST · строки 3382–3386

```
3383 Вызывает Instr->setOperand(1, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1906353"></a>

## hlsl::DxilInst_CalculateLOD::DxilInst_CalculateLOD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3393 · function

```
hlsl::DxilInst_CalculateLOD::DxilInst_CalculateLOD(llvm::Instruction * pInstr)
```

AST · строки 3393–3393

```
3393 Инициализирует — : Instr(pInstr)
3393 Пустое тело функции.
```

<a id="sym-1906354"></a>

## hlsl::DxilInst_CalculateLOD::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3394 · function

```
hlsl::DxilInst_CalculateLOD::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CalculateLOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3394–3397

```
3395 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CalculateLOD)
```

<a id="sym-1906355"></a>

## hlsl::DxilInst_CalculateLOD::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3399 · function

```
bool hlsl::DxilInst_CalculateLOD::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3399–3399

```
3399 Возвращает true
```

<a id="sym-1906356"></a>

## hlsl::DxilInst_CalculateLOD::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3400 · function

```
bool hlsl::DxilInst_CalculateLOD::isArgumentListValid() const
```

AST · строки 3400–3404

```
3401 Если (7 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3402   Возвращает false
3403 Возвращает true
```

<a id="sym-1906357"></a>

## hlsl::DxilInst_CalculateLOD::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3406 · function

```
bool hlsl::DxilInst_CalculateLOD::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3406–3406

```
3406 Возвращает false
```

<a id="sym-1906358"></a>

## hlsl::DxilInst_CalculateLOD::get_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3417 · function

```
llvm::Value * hlsl::DxilInst_CalculateLOD::get_handle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3417–3417

```
3417 Возвращает Instr->getOperand(1)
```

<a id="sym-1906359"></a>

## hlsl::DxilInst_CalculateLOD::set_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3418 · function

```
void hlsl::DxilInst_CalculateLOD::set_handle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3418–3418

```
3418 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906360"></a>

## hlsl::DxilInst_CalculateLOD::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3419 · function

```
llvm::Value * hlsl::DxilInst_CalculateLOD::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3419–3419

```
3419 Возвращает Instr->getOperand(2)
```

<a id="sym-1906361"></a>

## hlsl::DxilInst_CalculateLOD::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3420 · function

```
void hlsl::DxilInst_CalculateLOD::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3420–3420

```
3420 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906362"></a>

## hlsl::DxilInst_CalculateLOD::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3421 · function

```
llvm::Value * hlsl::DxilInst_CalculateLOD::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3421–3421

```
3421 Возвращает Instr->getOperand(3)
```

<a id="sym-1906363"></a>

## hlsl::DxilInst_CalculateLOD::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3422 · function

```
void hlsl::DxilInst_CalculateLOD::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3422–3422

```
3422 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906364"></a>

## hlsl::DxilInst_CalculateLOD::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3423 · function

```
llvm::Value * hlsl::DxilInst_CalculateLOD::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3423–3423

```
3423 Возвращает Instr->getOperand(4)
```

<a id="sym-1906365"></a>

## hlsl::DxilInst_CalculateLOD::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3424 · function

```
void hlsl::DxilInst_CalculateLOD::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 3424–3424

```
3424 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906366"></a>

## hlsl::DxilInst_CalculateLOD::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3425 · function

```
llvm::Value * hlsl::DxilInst_CalculateLOD::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3425–3425

```
3425 Возвращает Instr->getOperand(5)
```

<a id="sym-1906367"></a>

## hlsl::DxilInst_CalculateLOD::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3426 · function

```
void hlsl::DxilInst_CalculateLOD::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 3426–3426

```
3426 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906368"></a>

## hlsl::DxilInst_CalculateLOD::get_clamped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3427 · function

```
llvm::Value * hlsl::DxilInst_CalculateLOD::get_clamped() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3427–3427

```
3427 Возвращает Instr->getOperand(6)
```

<a id="sym-1906369"></a>

## hlsl::DxilInst_CalculateLOD::set_clamped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3428 · function

```
void hlsl::DxilInst_CalculateLOD::set_clamped(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 3428–3428

```
3428 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906370"></a>

## hlsl::DxilInst_Discard::DxilInst_Discard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3435 · function

```
hlsl::DxilInst_Discard::DxilInst_Discard(llvm::Instruction * pInstr)
```

AST · строки 3435–3435

```
3435 Инициализирует — : Instr(pInstr)
3435 Пустое тело функции.
```

<a id="sym-1906371"></a>

## hlsl::DxilInst_Discard::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3436 · function

```
hlsl::DxilInst_Discard::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Discard. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3436–3438

```
3437 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Discard)
```

<a id="sym-1906372"></a>

## hlsl::DxilInst_Discard::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3440 · function

```
bool hlsl::DxilInst_Discard::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3440–3440

```
3440 Возвращает true
```

<a id="sym-1906373"></a>

## hlsl::DxilInst_Discard::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3441 · function

```
bool hlsl::DxilInst_Discard::isArgumentListValid() const
```

AST · строки 3441–3445

```
3442 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3443   Возвращает false
3444 Возвращает true
```

<a id="sym-1906374"></a>

## hlsl::DxilInst_Discard::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3447 · function

```
bool hlsl::DxilInst_Discard::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3447–3447

```
3447 Возвращает false
```

<a id="sym-1906375"></a>

## hlsl::DxilInst_Discard::get_condition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3453 · function

```
llvm::Value * hlsl::DxilInst_Discard::get_condition() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3453–3453

```
3453 Возвращает Instr->getOperand(1)
```

<a id="sym-1906376"></a>

## hlsl::DxilInst_Discard::set_condition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3454 · function

```
void hlsl::DxilInst_Discard::set_condition(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3454–3454

```
3454 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906377"></a>

## hlsl::DxilInst_DerivCoarseX::DxilInst_DerivCoarseX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3461 · function

```
hlsl::DxilInst_DerivCoarseX::DxilInst_DerivCoarseX(llvm::Instruction * pInstr)
```

AST · строки 3461–3461

```
3461 Инициализирует — : Instr(pInstr)
3461 Пустое тело функции.
```

<a id="sym-1906378"></a>

## hlsl::DxilInst_DerivCoarseX::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3462 · function

```
hlsl::DxilInst_DerivCoarseX::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::DerivCoarseX. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3462–3465

```
3463 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::DerivCoarseX)
```

<a id="sym-1906379"></a>

## hlsl::DxilInst_DerivCoarseX::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3467 · function

```
bool hlsl::DxilInst_DerivCoarseX::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3467–3467

```
3467 Возвращает true
```

<a id="sym-1906380"></a>

## hlsl::DxilInst_DerivCoarseX::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3468 · function

```
bool hlsl::DxilInst_DerivCoarseX::isArgumentListValid() const
```

AST · строки 3468–3472

```
3469 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3470   Возвращает false
3471 Возвращает true
```

<a id="sym-1906381"></a>

## hlsl::DxilInst_DerivCoarseX::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3474 · function

```
bool hlsl::DxilInst_DerivCoarseX::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3474–3474

```
3474 Возвращает false
```

<a id="sym-1906382"></a>

## hlsl::DxilInst_DerivCoarseX::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3480 · function

```
llvm::Value * hlsl::DxilInst_DerivCoarseX::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3480–3480

```
3480 Возвращает Instr->getOperand(1)
```

<a id="sym-1906383"></a>

## hlsl::DxilInst_DerivCoarseX::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3481 · function

```
void hlsl::DxilInst_DerivCoarseX::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3481–3481

```
3481 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906384"></a>

## hlsl::DxilInst_DerivCoarseY::DxilInst_DerivCoarseY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3488 · function

```
hlsl::DxilInst_DerivCoarseY::DxilInst_DerivCoarseY(llvm::Instruction * pInstr)
```

AST · строки 3488–3488

```
3488 Инициализирует — : Instr(pInstr)
3488 Пустое тело функции.
```

<a id="sym-1906385"></a>

## hlsl::DxilInst_DerivCoarseY::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3489 · function

```
hlsl::DxilInst_DerivCoarseY::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::DerivCoarseY. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3489–3492

```
3490 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::DerivCoarseY)
```

<a id="sym-1906386"></a>

## hlsl::DxilInst_DerivCoarseY::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3494 · function

```
bool hlsl::DxilInst_DerivCoarseY::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3494–3494

```
3494 Возвращает true
```

<a id="sym-1906387"></a>

## hlsl::DxilInst_DerivCoarseY::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3495 · function

```
bool hlsl::DxilInst_DerivCoarseY::isArgumentListValid() const
```

AST · строки 3495–3499

```
3496 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3497   Возвращает false
3498 Возвращает true
```

<a id="sym-1906388"></a>

## hlsl::DxilInst_DerivCoarseY::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3501 · function

```
bool hlsl::DxilInst_DerivCoarseY::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3501–3501

```
3501 Возвращает false
```

<a id="sym-1906389"></a>

## hlsl::DxilInst_DerivCoarseY::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3507 · function

```
llvm::Value * hlsl::DxilInst_DerivCoarseY::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3507–3507

```
3507 Возвращает Instr->getOperand(1)
```

<a id="sym-1906390"></a>

## hlsl::DxilInst_DerivCoarseY::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3508 · function

```
void hlsl::DxilInst_DerivCoarseY::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3508–3508

```
3508 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906391"></a>

## hlsl::DxilInst_DerivFineX::DxilInst_DerivFineX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3515 · function

```
hlsl::DxilInst_DerivFineX::DxilInst_DerivFineX(llvm::Instruction * pInstr)
```

AST · строки 3515–3515

```
3515 Инициализирует — : Instr(pInstr)
3515 Пустое тело функции.
```

<a id="sym-1906392"></a>

## hlsl::DxilInst_DerivFineX::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3516 · function

```
hlsl::DxilInst_DerivFineX::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::DerivFineX. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3516–3518

```
3517 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::DerivFineX)
```

<a id="sym-1906393"></a>

## hlsl::DxilInst_DerivFineX::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3520 · function

```
bool hlsl::DxilInst_DerivFineX::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3520–3520

```
3520 Возвращает true
```

<a id="sym-1906394"></a>

## hlsl::DxilInst_DerivFineX::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3521 · function

```
bool hlsl::DxilInst_DerivFineX::isArgumentListValid() const
```

AST · строки 3521–3525

```
3522 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3523   Возвращает false
3524 Возвращает true
```

<a id="sym-1906395"></a>

## hlsl::DxilInst_DerivFineX::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3527 · function

```
bool hlsl::DxilInst_DerivFineX::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3527–3527

```
3527 Возвращает false
```

<a id="sym-1906396"></a>

## hlsl::DxilInst_DerivFineX::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3533 · function

```
llvm::Value * hlsl::DxilInst_DerivFineX::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3533–3533

```
3533 Возвращает Instr->getOperand(1)
```

<a id="sym-1906397"></a>

## hlsl::DxilInst_DerivFineX::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3534 · function

```
void hlsl::DxilInst_DerivFineX::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3534–3534

```
3534 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906398"></a>

## hlsl::DxilInst_DerivFineY::DxilInst_DerivFineY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3541 · function

```
hlsl::DxilInst_DerivFineY::DxilInst_DerivFineY(llvm::Instruction * pInstr)
```

AST · строки 3541–3541

```
3541 Инициализирует — : Instr(pInstr)
3541 Пустое тело функции.
```

<a id="sym-1906399"></a>

## hlsl::DxilInst_DerivFineY::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3542 · function

```
hlsl::DxilInst_DerivFineY::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::DerivFineY. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3542–3544

```
3543 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::DerivFineY)
```

<a id="sym-1906400"></a>

## hlsl::DxilInst_DerivFineY::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3546 · function

```
bool hlsl::DxilInst_DerivFineY::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3546–3546

```
3546 Возвращает true
```

<a id="sym-1906401"></a>

## hlsl::DxilInst_DerivFineY::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3547 · function

```
bool hlsl::DxilInst_DerivFineY::isArgumentListValid() const
```

AST · строки 3547–3551

```
3548 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3549   Возвращает false
3550 Возвращает true
```

<a id="sym-1906402"></a>

## hlsl::DxilInst_DerivFineY::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3553 · function

```
bool hlsl::DxilInst_DerivFineY::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3553–3553

```
3553 Возвращает false
```

<a id="sym-1906403"></a>

## hlsl::DxilInst_DerivFineY::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3559 · function

```
llvm::Value * hlsl::DxilInst_DerivFineY::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3559–3559

```
3559 Возвращает Instr->getOperand(1)
```

<a id="sym-1906404"></a>

## hlsl::DxilInst_DerivFineY::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3560 · function

```
void hlsl::DxilInst_DerivFineY::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3560–3560

```
3560 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906405"></a>

## hlsl::DxilInst_EvalSnapped::DxilInst_EvalSnapped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3567 · function

```
hlsl::DxilInst_EvalSnapped::DxilInst_EvalSnapped(llvm::Instruction * pInstr)
```

AST · строки 3567–3567

```
3567 Инициализирует — : Instr(pInstr)
3567 Пустое тело функции.
```

<a id="sym-1906406"></a>

## hlsl::DxilInst_EvalSnapped::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3568 · function

```
hlsl::DxilInst_EvalSnapped::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::EvalSnapped. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3568–3570

```
3569 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::EvalSnapped)
```

<a id="sym-1906407"></a>

## hlsl::DxilInst_EvalSnapped::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3572 · function

```
bool hlsl::DxilInst_EvalSnapped::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3572–3572

```
3572 Возвращает true
```

<a id="sym-1906408"></a>

## hlsl::DxilInst_EvalSnapped::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3573 · function

```
bool hlsl::DxilInst_EvalSnapped::isArgumentListValid() const
```

AST · строки 3573–3577

```
3574 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3575   Возвращает false
3576 Возвращает true
```

<a id="sym-1906409"></a>

## hlsl::DxilInst_EvalSnapped::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3579 · function

```
bool hlsl::DxilInst_EvalSnapped::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3579–3579

```
3579 Возвращает false
```

<a id="sym-1906410"></a>

## hlsl::DxilInst_EvalSnapped::get_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3589 · function

```
llvm::Value * hlsl::DxilInst_EvalSnapped::get_inputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3589–3589

```
3589 Возвращает Instr->getOperand(1)
```

<a id="sym-1906411"></a>

## hlsl::DxilInst_EvalSnapped::set_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3590 · function

```
void hlsl::DxilInst_EvalSnapped::set_inputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3590–3590

```
3590 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906412"></a>

## hlsl::DxilInst_EvalSnapped::get_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3591 · function

```
llvm::Value * hlsl::DxilInst_EvalSnapped::get_inputRowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3591–3591

```
3591 Возвращает Instr->getOperand(2)
```

<a id="sym-1906413"></a>

## hlsl::DxilInst_EvalSnapped::set_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3592 · function

```
void hlsl::DxilInst_EvalSnapped::set_inputRowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3592–3592

```
3592 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906414"></a>

## hlsl::DxilInst_EvalSnapped::get_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3593 · function

```
llvm::Value * hlsl::DxilInst_EvalSnapped::get_inputColIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3593–3593

```
3593 Возвращает Instr->getOperand(3)
```

<a id="sym-1906415"></a>

## hlsl::DxilInst_EvalSnapped::set_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3594 · function

```
void hlsl::DxilInst_EvalSnapped::set_inputColIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3594–3594

```
3594 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906416"></a>

## hlsl::DxilInst_EvalSnapped::get_offsetX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3595 · function

```
llvm::Value * hlsl::DxilInst_EvalSnapped::get_offsetX() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3595–3595

```
3595 Возвращает Instr->getOperand(4)
```

<a id="sym-1906417"></a>

## hlsl::DxilInst_EvalSnapped::set_offsetX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3596 · function

```
void hlsl::DxilInst_EvalSnapped::set_offsetX(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 3596–3596

```
3596 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906418"></a>

## hlsl::DxilInst_EvalSnapped::get_offsetY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3597 · function

```
llvm::Value * hlsl::DxilInst_EvalSnapped::get_offsetY() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3597–3597

```
3597 Возвращает Instr->getOperand(5)
```

<a id="sym-1906419"></a>

## hlsl::DxilInst_EvalSnapped::set_offsetY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3598 · function

```
void hlsl::DxilInst_EvalSnapped::set_offsetY(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 3598–3598

```
3598 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906420"></a>

## hlsl::DxilInst_EvalSampleIndex::DxilInst_EvalSampleIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3605 · function

```
hlsl::DxilInst_EvalSampleIndex::DxilInst_EvalSampleIndex(llvm::Instruction * pInstr)
```

AST · строки 3605–3605

```
3605 Инициализирует — : Instr(pInstr)
3605 Пустое тело функции.
```

<a id="sym-1906421"></a>

## hlsl::DxilInst_EvalSampleIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3606 · function

```
hlsl::DxilInst_EvalSampleIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::EvalSampleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3606–3609

```
3607 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::EvalSampleIndex)
```

<a id="sym-1906422"></a>

## hlsl::DxilInst_EvalSampleIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3611 · function

```
bool hlsl::DxilInst_EvalSampleIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3611–3611

```
3611 Возвращает true
```

<a id="sym-1906423"></a>

## hlsl::DxilInst_EvalSampleIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3612 · function

```
bool hlsl::DxilInst_EvalSampleIndex::isArgumentListValid() const
```

AST · строки 3612–3616

```
3613 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3614   Возвращает false
3615 Возвращает true
```

<a id="sym-1906424"></a>

## hlsl::DxilInst_EvalSampleIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3618 · function

```
bool hlsl::DxilInst_EvalSampleIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3618–3618

```
3618 Возвращает false
```

<a id="sym-1906425"></a>

## hlsl::DxilInst_EvalSampleIndex::get_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3627 · function

```
llvm::Value * hlsl::DxilInst_EvalSampleIndex::get_inputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3627–3627

```
3627 Возвращает Instr->getOperand(1)
```

<a id="sym-1906426"></a>

## hlsl::DxilInst_EvalSampleIndex::set_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3628 · function

```
void hlsl::DxilInst_EvalSampleIndex::set_inputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3628–3628

```
3628 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906427"></a>

## hlsl::DxilInst_EvalSampleIndex::get_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3629 · function

```
llvm::Value * hlsl::DxilInst_EvalSampleIndex::get_inputRowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3629–3629

```
3629 Возвращает Instr->getOperand(2)
```

<a id="sym-1906428"></a>

## hlsl::DxilInst_EvalSampleIndex::set_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3630 · function

```
void hlsl::DxilInst_EvalSampleIndex::set_inputRowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3630–3630

```
3630 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906429"></a>

## hlsl::DxilInst_EvalSampleIndex::get_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3631 · function

```
llvm::Value * hlsl::DxilInst_EvalSampleIndex::get_inputColIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3631–3631

```
3631 Возвращает Instr->getOperand(3)
```

<a id="sym-1906430"></a>

## hlsl::DxilInst_EvalSampleIndex::set_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3632 · function

```
void hlsl::DxilInst_EvalSampleIndex::set_inputColIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3632–3632

```
3632 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906431"></a>

## hlsl::DxilInst_EvalSampleIndex::get_sampleIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3633 · function

```
llvm::Value * hlsl::DxilInst_EvalSampleIndex::get_sampleIndex() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3633–3633

```
3633 Возвращает Instr->getOperand(4)
```

<a id="sym-1906432"></a>

## hlsl::DxilInst_EvalSampleIndex::set_sampleIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3634 · function

```
void hlsl::DxilInst_EvalSampleIndex::set_sampleIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 3634–3634

```
3634 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906433"></a>

## hlsl::DxilInst_EvalCentroid::DxilInst_EvalCentroid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3641 · function

```
hlsl::DxilInst_EvalCentroid::DxilInst_EvalCentroid(llvm::Instruction * pInstr)
```

AST · строки 3641–3641

```
3641 Инициализирует — : Instr(pInstr)
3641 Пустое тело функции.
```

<a id="sym-1906434"></a>

## hlsl::DxilInst_EvalCentroid::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3642 · function

```
hlsl::DxilInst_EvalCentroid::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::EvalCentroid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3642–3645

```
3643 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::EvalCentroid)
```

<a id="sym-1906435"></a>

## hlsl::DxilInst_EvalCentroid::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3647 · function

```
bool hlsl::DxilInst_EvalCentroid::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3647–3647

```
3647 Возвращает true
```

<a id="sym-1906436"></a>

## hlsl::DxilInst_EvalCentroid::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3648 · function

```
bool hlsl::DxilInst_EvalCentroid::isArgumentListValid() const
```

AST · строки 3648–3652

```
3649 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3650   Возвращает false
3651 Возвращает true
```

<a id="sym-1906437"></a>

## hlsl::DxilInst_EvalCentroid::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3654 · function

```
bool hlsl::DxilInst_EvalCentroid::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3654–3654

```
3654 Возвращает false
```

<a id="sym-1906438"></a>

## hlsl::DxilInst_EvalCentroid::get_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3662 · function

```
llvm::Value * hlsl::DxilInst_EvalCentroid::get_inputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3662–3662

```
3662 Возвращает Instr->getOperand(1)
```

<a id="sym-1906439"></a>

## hlsl::DxilInst_EvalCentroid::set_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3663 · function

```
void hlsl::DxilInst_EvalCentroid::set_inputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3663–3663

```
3663 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906440"></a>

## hlsl::DxilInst_EvalCentroid::get_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3664 · function

```
llvm::Value * hlsl::DxilInst_EvalCentroid::get_inputRowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3664–3664

```
3664 Возвращает Instr->getOperand(2)
```

<a id="sym-1906441"></a>

## hlsl::DxilInst_EvalCentroid::set_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3665 · function

```
void hlsl::DxilInst_EvalCentroid::set_inputRowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3665–3665

```
3665 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906442"></a>

## hlsl::DxilInst_EvalCentroid::get_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3666 · function

```
llvm::Value * hlsl::DxilInst_EvalCentroid::get_inputColIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3666–3666

```
3666 Возвращает Instr->getOperand(3)
```

<a id="sym-1906443"></a>

## hlsl::DxilInst_EvalCentroid::set_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3667 · function

```
void hlsl::DxilInst_EvalCentroid::set_inputColIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 3667–3667

```
3667 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906444"></a>

## hlsl::DxilInst_SampleIndex::DxilInst_SampleIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3674 · function

```
hlsl::DxilInst_SampleIndex::DxilInst_SampleIndex(llvm::Instruction * pInstr)
```

AST · строки 3674–3674

```
3674 Инициализирует — : Instr(pInstr)
3674 Пустое тело функции.
```

<a id="sym-1906445"></a>

## hlsl::DxilInst_SampleIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3675 · function

```
hlsl::DxilInst_SampleIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3675–3677

```
3676 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleIndex)
```

<a id="sym-1906446"></a>

## hlsl::DxilInst_SampleIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3679 · function

```
bool hlsl::DxilInst_SampleIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3679–3679

```
3679 Возвращает true
```

<a id="sym-1906447"></a>

## hlsl::DxilInst_SampleIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3680 · function

```
bool hlsl::DxilInst_SampleIndex::isArgumentListValid() const
```

AST · строки 3680–3684

```
3681 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3682   Возвращает false
3683 Возвращает true
```

<a id="sym-1906448"></a>

## hlsl::DxilInst_SampleIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3686 · function

```
bool hlsl::DxilInst_SampleIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3686–3686

```
3686 Возвращает false
```

<a id="sym-1906449"></a>

## hlsl::DxilInst_Coverage::DxilInst_Coverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3693 · function

```
hlsl::DxilInst_Coverage::DxilInst_Coverage(llvm::Instruction * pInstr)
```

AST · строки 3693–3693

```
3693 Инициализирует — : Instr(pInstr)
3693 Пустое тело функции.
```

<a id="sym-1906450"></a>

## hlsl::DxilInst_Coverage::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3694 · function

```
hlsl::DxilInst_Coverage::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Coverage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3694–3696

```
3695 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Coverage)
```

<a id="sym-1906451"></a>

## hlsl::DxilInst_Coverage::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3698 · function

```
bool hlsl::DxilInst_Coverage::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3698–3698

```
3698 Возвращает true
```

<a id="sym-1906452"></a>

## hlsl::DxilInst_Coverage::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3699 · function

```
bool hlsl::DxilInst_Coverage::isArgumentListValid() const
```

AST · строки 3699–3703

```
3700 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3701   Возвращает false
3702 Возвращает true
```

<a id="sym-1906453"></a>

## hlsl::DxilInst_Coverage::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3705 · function

```
bool hlsl::DxilInst_Coverage::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3705–3705

```
3705 Возвращает false
```

<a id="sym-1906454"></a>

## hlsl::DxilInst_InnerCoverage::DxilInst_InnerCoverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3713 · function

```
hlsl::DxilInst_InnerCoverage::DxilInst_InnerCoverage(llvm::Instruction * pInstr)
```

AST · строки 3713–3713

```
3713 Инициализирует — : Instr(pInstr)
3713 Пустое тело функции.
```

<a id="sym-1906455"></a>

## hlsl::DxilInst_InnerCoverage::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3714 · function

```
hlsl::DxilInst_InnerCoverage::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::InnerCoverage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3714–3717

```
3715 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::InnerCoverage)
```

<a id="sym-1906456"></a>

## hlsl::DxilInst_InnerCoverage::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3719 · function

```
bool hlsl::DxilInst_InnerCoverage::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3719–3719

```
3719 Возвращает true
```

<a id="sym-1906457"></a>

## hlsl::DxilInst_InnerCoverage::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3720 · function

```
bool hlsl::DxilInst_InnerCoverage::isArgumentListValid() const
```

AST · строки 3720–3724

```
3721 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3722   Возвращает false
3723 Возвращает true
```

<a id="sym-1906458"></a>

## hlsl::DxilInst_InnerCoverage::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3726 · function

```
bool hlsl::DxilInst_InnerCoverage::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3726–3726

```
3726 Возвращает false
```

<a id="sym-1906459"></a>

## hlsl::DxilInst_ThreadId::DxilInst_ThreadId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3733 · function

```
hlsl::DxilInst_ThreadId::DxilInst_ThreadId(llvm::Instruction * pInstr)
```

AST · строки 3733–3733

```
3733 Инициализирует — : Instr(pInstr)
3733 Пустое тело функции.
```

<a id="sym-1906460"></a>

## hlsl::DxilInst_ThreadId::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3734 · function

```
hlsl::DxilInst_ThreadId::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::ThreadId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3734–3736

```
3735 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::ThreadId)
```

<a id="sym-1906461"></a>

## hlsl::DxilInst_ThreadId::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3738 · function

```
bool hlsl::DxilInst_ThreadId::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3738–3738

```
3738 Возвращает true
```

<a id="sym-1906462"></a>

## hlsl::DxilInst_ThreadId::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3739 · function

```
bool hlsl::DxilInst_ThreadId::isArgumentListValid() const
```

AST · строки 3739–3743

```
3740 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3741   Возвращает false
3742 Возвращает true
```

<a id="sym-1906463"></a>

## hlsl::DxilInst_ThreadId::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3745 · function

```
bool hlsl::DxilInst_ThreadId::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3745–3745

```
3745 Возвращает false
```

<a id="sym-1906464"></a>

## hlsl::DxilInst_ThreadId::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3751 · function

```
llvm::Value * hlsl::DxilInst_ThreadId::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3751–3751

```
3751 Возвращает Instr->getOperand(1)
```

<a id="sym-1906465"></a>

## hlsl::DxilInst_ThreadId::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3752 · function

```
void hlsl::DxilInst_ThreadId::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3752–3752

```
3752 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906466"></a>

## hlsl::DxilInst_GroupId::DxilInst_GroupId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3759 · function

```
hlsl::DxilInst_GroupId::DxilInst_GroupId(llvm::Instruction * pInstr)
```

AST · строки 3759–3759

```
3759 Инициализирует — : Instr(pInstr)
3759 Пустое тело функции.
```

<a id="sym-1906467"></a>

## hlsl::DxilInst_GroupId::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3760 · function

```
hlsl::DxilInst_GroupId::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::GroupId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3760–3762

```
3761 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::GroupId)
```

<a id="sym-1906468"></a>

## hlsl::DxilInst_GroupId::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3764 · function

```
bool hlsl::DxilInst_GroupId::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3764–3764

```
3764 Возвращает true
```

<a id="sym-1906469"></a>

## hlsl::DxilInst_GroupId::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3765 · function

```
bool hlsl::DxilInst_GroupId::isArgumentListValid() const
```

AST · строки 3765–3769

```
3766 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3767   Возвращает false
3768 Возвращает true
```

<a id="sym-1906470"></a>

## hlsl::DxilInst_GroupId::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3771 · function

```
bool hlsl::DxilInst_GroupId::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3771–3771

```
3771 Возвращает false
```

<a id="sym-1906471"></a>

## hlsl::DxilInst_GroupId::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3777 · function

```
llvm::Value * hlsl::DxilInst_GroupId::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3777–3777

```
3777 Возвращает Instr->getOperand(1)
```

<a id="sym-1906472"></a>

## hlsl::DxilInst_GroupId::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3778 · function

```
void hlsl::DxilInst_GroupId::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3778–3778

```
3778 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906473"></a>

## hlsl::DxilInst_ThreadIdInGroup::DxilInst_ThreadIdInGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3785 · function

```
hlsl::DxilInst_ThreadIdInGroup::DxilInst_ThreadIdInGroup(llvm::Instruction * pInstr)
```

AST · строки 3785–3785

```
3785 Инициализирует — : Instr(pInstr)
3785 Пустое тело функции.
```

<a id="sym-1906474"></a>

## hlsl::DxilInst_ThreadIdInGroup::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3786 · function

```
hlsl::DxilInst_ThreadIdInGroup::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::ThreadIdInGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3786–3789

```
3787 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::ThreadIdInGroup)
```

<a id="sym-1906475"></a>

## hlsl::DxilInst_ThreadIdInGroup::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3791 · function

```
bool hlsl::DxilInst_ThreadIdInGroup::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3791–3791

```
3791 Возвращает true
```

<a id="sym-1906476"></a>

## hlsl::DxilInst_ThreadIdInGroup::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3792 · function

```
bool hlsl::DxilInst_ThreadIdInGroup::isArgumentListValid() const
```

AST · строки 3792–3796

```
3793 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3794   Возвращает false
3795 Возвращает true
```

<a id="sym-1906477"></a>

## hlsl::DxilInst_ThreadIdInGroup::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3798 · function

```
bool hlsl::DxilInst_ThreadIdInGroup::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3798–3798

```
3798 Возвращает false
```

<a id="sym-1906478"></a>

## hlsl::DxilInst_ThreadIdInGroup::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3804 · function

```
llvm::Value * hlsl::DxilInst_ThreadIdInGroup::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3804–3804

```
3804 Возвращает Instr->getOperand(1)
```

<a id="sym-1906479"></a>

## hlsl::DxilInst_ThreadIdInGroup::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3805 · function

```
void hlsl::DxilInst_ThreadIdInGroup::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3805–3805

```
3805 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906480"></a>

## hlsl::DxilInst_FlattenedThreadIdInGroup::DxilInst_FlattenedThreadIdInGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3813 · function

```
hlsl::DxilInst_FlattenedThreadIdInGroup::DxilInst_FlattenedThreadIdInGroup(llvm::Instruction * pInstr)
```

AST · строки 3813–3814

```
3814 Инициализирует — : Instr(pInstr)
3814 Пустое тело функции.
```

<a id="sym-1906481"></a>

## hlsl::DxilInst_FlattenedThreadIdInGroup::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3815 · function

```
hlsl::DxilInst_FlattenedThreadIdInGroup::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::FlattenedThreadIdInGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3815–3818

```
3816 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::FlattenedThreadIdInGroup)
```

<a id="sym-1906482"></a>

## hlsl::DxilInst_FlattenedThreadIdInGroup::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3820 · function

```
bool hlsl::DxilInst_FlattenedThreadIdInGroup::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3820–3820

```
3820 Возвращает true
```

<a id="sym-1906483"></a>

## hlsl::DxilInst_FlattenedThreadIdInGroup::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3821 · function

```
bool hlsl::DxilInst_FlattenedThreadIdInGroup::isArgumentListValid() const
```

AST · строки 3821–3825

```
3822 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3823   Возвращает false
3824 Возвращает true
```

<a id="sym-1906484"></a>

## hlsl::DxilInst_FlattenedThreadIdInGroup::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3827 · function

```
bool hlsl::DxilInst_FlattenedThreadIdInGroup::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3827–3827

```
3827 Возвращает false
```

<a id="sym-1906485"></a>

## hlsl::DxilInst_EmitStream::DxilInst_EmitStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3834 · function

```
hlsl::DxilInst_EmitStream::DxilInst_EmitStream(llvm::Instruction * pInstr)
```

AST · строки 3834–3834

```
3834 Инициализирует — : Instr(pInstr)
3834 Пустое тело функции.
```

<a id="sym-1906486"></a>

## hlsl::DxilInst_EmitStream::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3835 · function

```
hlsl::DxilInst_EmitStream::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::EmitStream. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3835–3837

```
3836 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::EmitStream)
```

<a id="sym-1906487"></a>

## hlsl::DxilInst_EmitStream::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3839 · function

```
bool hlsl::DxilInst_EmitStream::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3839–3839

```
3839 Возвращает true
```

<a id="sym-1906488"></a>

## hlsl::DxilInst_EmitStream::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3840 · function

```
bool hlsl::DxilInst_EmitStream::isArgumentListValid() const
```

AST · строки 3840–3844

```
3841 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3842   Возвращает false
3843 Возвращает true
```

<a id="sym-1906489"></a>

## hlsl::DxilInst_EmitStream::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3846 · function

```
bool hlsl::DxilInst_EmitStream::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3846–3846

```
3846 Возвращает false
```

<a id="sym-1906490"></a>

## hlsl::DxilInst_EmitStream::get_streamId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3852 · function

```
llvm::Value * hlsl::DxilInst_EmitStream::get_streamId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3852–3852

```
3852 Возвращает Instr->getOperand(1)
```

<a id="sym-1906491"></a>

## hlsl::DxilInst_EmitStream::set_streamId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3853 · function

```
void hlsl::DxilInst_EmitStream::set_streamId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3853–3853

```
3853 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906492"></a>

## hlsl::DxilInst_CutStream::DxilInst_CutStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3861 · function

```
hlsl::DxilInst_CutStream::DxilInst_CutStream(llvm::Instruction * pInstr)
```

AST · строки 3861–3861

```
3861 Инициализирует — : Instr(pInstr)
3861 Пустое тело функции.
```

<a id="sym-1906493"></a>

## hlsl::DxilInst_CutStream::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3862 · function

```
hlsl::DxilInst_CutStream::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CutStream. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3862–3864

```
3863 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CutStream)
```

<a id="sym-1906494"></a>

## hlsl::DxilInst_CutStream::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3866 · function

```
bool hlsl::DxilInst_CutStream::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3866–3866

```
3866 Возвращает true
```

<a id="sym-1906495"></a>

## hlsl::DxilInst_CutStream::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3867 · function

```
bool hlsl::DxilInst_CutStream::isArgumentListValid() const
```

AST · строки 3867–3871

```
3868 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3869   Возвращает false
3870 Возвращает true
```

<a id="sym-1906496"></a>

## hlsl::DxilInst_CutStream::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3873 · function

```
bool hlsl::DxilInst_CutStream::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3873–3873

```
3873 Возвращает false
```

<a id="sym-1906497"></a>

## hlsl::DxilInst_CutStream::get_streamId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3879 · function

```
llvm::Value * hlsl::DxilInst_CutStream::get_streamId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3879–3879

```
3879 Возвращает Instr->getOperand(1)
```

<a id="sym-1906498"></a>

## hlsl::DxilInst_CutStream::set_streamId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3880 · function

```
void hlsl::DxilInst_CutStream::set_streamId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3880–3880

```
3880 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906499"></a>

## hlsl::DxilInst_EmitThenCutStream::DxilInst_EmitThenCutStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3887 · function

```
hlsl::DxilInst_EmitThenCutStream::DxilInst_EmitThenCutStream(llvm::Instruction * pInstr)
```

AST · строки 3887–3887

```
3887 Инициализирует — : Instr(pInstr)
3887 Пустое тело функции.
```

<a id="sym-1906500"></a>

## hlsl::DxilInst_EmitThenCutStream::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3888 · function

```
hlsl::DxilInst_EmitThenCutStream::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::EmitThenCutStream. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3888–3891

```
3889 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::EmitThenCutStream)
```

<a id="sym-1906501"></a>

## hlsl::DxilInst_EmitThenCutStream::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3893 · function

```
bool hlsl::DxilInst_EmitThenCutStream::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3893–3893

```
3893 Возвращает true
```

<a id="sym-1906502"></a>

## hlsl::DxilInst_EmitThenCutStream::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3894 · function

```
bool hlsl::DxilInst_EmitThenCutStream::isArgumentListValid() const
```

AST · строки 3894–3898

```
3895 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3896   Возвращает false
3897 Возвращает true
```

<a id="sym-1906503"></a>

## hlsl::DxilInst_EmitThenCutStream::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3900 · function

```
bool hlsl::DxilInst_EmitThenCutStream::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3900–3900

```
3900 Возвращает false
```

<a id="sym-1906504"></a>

## hlsl::DxilInst_EmitThenCutStream::get_streamId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3906 · function

```
llvm::Value * hlsl::DxilInst_EmitThenCutStream::get_streamId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3906–3906

```
3906 Возвращает Instr->getOperand(1)
```

<a id="sym-1906505"></a>

## hlsl::DxilInst_EmitThenCutStream::set_streamId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3907 · function

```
void hlsl::DxilInst_EmitThenCutStream::set_streamId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3907–3907

```
3907 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906506"></a>

## hlsl::DxilInst_GSInstanceID::DxilInst_GSInstanceID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3914 · function

```
hlsl::DxilInst_GSInstanceID::DxilInst_GSInstanceID(llvm::Instruction * pInstr)
```

AST · строки 3914–3914

```
3914 Инициализирует — : Instr(pInstr)
3914 Пустое тело функции.
```

<a id="sym-1906507"></a>

## hlsl::DxilInst_GSInstanceID::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3915 · function

```
hlsl::DxilInst_GSInstanceID::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::GSInstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3915–3918

```
3916 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::GSInstanceID)
```

<a id="sym-1906508"></a>

## hlsl::DxilInst_GSInstanceID::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3920 · function

```
bool hlsl::DxilInst_GSInstanceID::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3920–3920

```
3920 Возвращает true
```

<a id="sym-1906509"></a>

## hlsl::DxilInst_GSInstanceID::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3921 · function

```
bool hlsl::DxilInst_GSInstanceID::isArgumentListValid() const
```

AST · строки 3921–3925

```
3922 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3923   Возвращает false
3924 Возвращает true
```

<a id="sym-1906510"></a>

## hlsl::DxilInst_GSInstanceID::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3927 · function

```
bool hlsl::DxilInst_GSInstanceID::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3927–3927

```
3927 Возвращает false
```

<a id="sym-1906511"></a>

## hlsl::DxilInst_MakeDouble::DxilInst_MakeDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3934 · function

```
hlsl::DxilInst_MakeDouble::DxilInst_MakeDouble(llvm::Instruction * pInstr)
```

AST · строки 3934–3934

```
3934 Инициализирует — : Instr(pInstr)
3934 Пустое тело функции.
```

<a id="sym-1906512"></a>

## hlsl::DxilInst_MakeDouble::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3935 · function

```
hlsl::DxilInst_MakeDouble::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::MakeDouble. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3935–3937

```
3936 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::MakeDouble)
```

<a id="sym-1906513"></a>

## hlsl::DxilInst_MakeDouble::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3939 · function

```
bool hlsl::DxilInst_MakeDouble::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3939–3939

```
3939 Возвращает true
```

<a id="sym-1906514"></a>

## hlsl::DxilInst_MakeDouble::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3940 · function

```
bool hlsl::DxilInst_MakeDouble::isArgumentListValid() const
```

AST · строки 3940–3944

```
3941 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3942   Возвращает false
3943 Возвращает true
```

<a id="sym-1906515"></a>

## hlsl::DxilInst_MakeDouble::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3946 · function

```
bool hlsl::DxilInst_MakeDouble::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3946–3946

```
3946 Возвращает false
```

<a id="sym-1906516"></a>

## hlsl::DxilInst_MakeDouble::get_lo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3953 · function

```
llvm::Value * hlsl::DxilInst_MakeDouble::get_lo() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3953–3953

```
3953 Возвращает Instr->getOperand(1)
```

<a id="sym-1906517"></a>

## hlsl::DxilInst_MakeDouble::set_lo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3954 · function

```
void hlsl::DxilInst_MakeDouble::set_lo(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3954–3954

```
3954 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906518"></a>

## hlsl::DxilInst_MakeDouble::get_hi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3955 · function

```
llvm::Value * hlsl::DxilInst_MakeDouble::get_hi() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3955–3955

```
3955 Возвращает Instr->getOperand(2)
```

<a id="sym-1906519"></a>

## hlsl::DxilInst_MakeDouble::set_hi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3956 · function

```
void hlsl::DxilInst_MakeDouble::set_hi(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 3956–3956

```
3956 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906520"></a>

## hlsl::DxilInst_SplitDouble::DxilInst_SplitDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3963 · function

```
hlsl::DxilInst_SplitDouble::DxilInst_SplitDouble(llvm::Instruction * pInstr)
```

AST · строки 3963–3963

```
3963 Инициализирует — : Instr(pInstr)
3963 Пустое тело функции.
```

<a id="sym-1906521"></a>

## hlsl::DxilInst_SplitDouble::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3964 · function

```
hlsl::DxilInst_SplitDouble::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SplitDouble. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3964–3966

```
3965 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SplitDouble)
```

<a id="sym-1906522"></a>

## hlsl::DxilInst_SplitDouble::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3968 · function

```
bool hlsl::DxilInst_SplitDouble::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3968–3968

```
3968 Возвращает true
```

<a id="sym-1906523"></a>

## hlsl::DxilInst_SplitDouble::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3969 · function

```
bool hlsl::DxilInst_SplitDouble::isArgumentListValid() const
```

AST · строки 3969–3973

```
3970 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3971   Возвращает false
3972 Возвращает true
```

<a id="sym-1906524"></a>

## hlsl::DxilInst_SplitDouble::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3975 · function

```
bool hlsl::DxilInst_SplitDouble::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3975–3975

```
3975 Возвращает false
```

<a id="sym-1906525"></a>

## hlsl::DxilInst_SplitDouble::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3981 · function

```
llvm::Value * hlsl::DxilInst_SplitDouble::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3981–3981

```
3981 Возвращает Instr->getOperand(1)
```

<a id="sym-1906526"></a>

## hlsl::DxilInst_SplitDouble::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3982 · function

```
void hlsl::DxilInst_SplitDouble::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 3982–3982

```
3982 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906527"></a>

## hlsl::DxilInst_LoadOutputControlPoint::DxilInst_LoadOutputControlPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3989 · function

```
hlsl::DxilInst_LoadOutputControlPoint::DxilInst_LoadOutputControlPoint(llvm::Instruction * pInstr)
```

AST · строки 3989–3989

```
3989 Инициализирует — : Instr(pInstr)
3989 Пустое тело функции.
```

<a id="sym-1906528"></a>

## hlsl::DxilInst_LoadOutputControlPoint::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3990 · function

```
hlsl::DxilInst_LoadOutputControlPoint::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::LoadOutputControlPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3990–3993

```
3991 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::LoadOutputControlPoint)
```

<a id="sym-1906529"></a>

## hlsl::DxilInst_LoadOutputControlPoint::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3995 · function

```
bool hlsl::DxilInst_LoadOutputControlPoint::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3995–3995

```
3995 Возвращает true
```

<a id="sym-1906530"></a>

## hlsl::DxilInst_LoadOutputControlPoint::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 3996 · function

```
bool hlsl::DxilInst_LoadOutputControlPoint::isArgumentListValid() const
```

AST · строки 3996–4000

```
3997 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
3998   Возвращает false
3999 Возвращает true
```

<a id="sym-1906531"></a>

## hlsl::DxilInst_LoadOutputControlPoint::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4002 · function

```
bool hlsl::DxilInst_LoadOutputControlPoint::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4002–4002

```
4002 Возвращает false
```

<a id="sym-1906532"></a>

## hlsl::DxilInst_LoadOutputControlPoint::get_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4011 · function

```
llvm::Value * hlsl::DxilInst_LoadOutputControlPoint::get_inputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4011–4011

```
4011 Возвращает Instr->getOperand(1)
```

<a id="sym-1906533"></a>

## hlsl::DxilInst_LoadOutputControlPoint::set_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4012 · function

```
void hlsl::DxilInst_LoadOutputControlPoint::set_inputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4012–4012

```
4012 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906534"></a>

## hlsl::DxilInst_LoadOutputControlPoint::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4013 · function

```
llvm::Value * hlsl::DxilInst_LoadOutputControlPoint::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4013–4013

```
4013 Возвращает Instr->getOperand(2)
```

<a id="sym-1906535"></a>

## hlsl::DxilInst_LoadOutputControlPoint::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4014 · function

```
void hlsl::DxilInst_LoadOutputControlPoint::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4014–4014

```
4014 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906536"></a>

## hlsl::DxilInst_LoadOutputControlPoint::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4015 · function

```
llvm::Value * hlsl::DxilInst_LoadOutputControlPoint::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4015–4015

```
4015 Возвращает Instr->getOperand(3)
```

<a id="sym-1906537"></a>

## hlsl::DxilInst_LoadOutputControlPoint::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4016 · function

```
void hlsl::DxilInst_LoadOutputControlPoint::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 4016–4016

```
4016 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906538"></a>

## hlsl::DxilInst_LoadOutputControlPoint::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4017 · function

```
llvm::Value * hlsl::DxilInst_LoadOutputControlPoint::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4017–4017

```
4017 Возвращает Instr->getOperand(4)
```

<a id="sym-1906539"></a>

## hlsl::DxilInst_LoadOutputControlPoint::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4018 · function

```
void hlsl::DxilInst_LoadOutputControlPoint::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 4018–4018

```
4018 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906540"></a>

## hlsl::DxilInst_LoadPatchConstant::DxilInst_LoadPatchConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4025 · function

```
hlsl::DxilInst_LoadPatchConstant::DxilInst_LoadPatchConstant(llvm::Instruction * pInstr)
```

AST · строки 4025–4025

```
4025 Инициализирует — : Instr(pInstr)
4025 Пустое тело функции.
```

<a id="sym-1906541"></a>

## hlsl::DxilInst_LoadPatchConstant::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4026 · function

```
hlsl::DxilInst_LoadPatchConstant::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::LoadPatchConstant. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4026–4029

```
4027 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::LoadPatchConstant)
```

<a id="sym-1906542"></a>

## hlsl::DxilInst_LoadPatchConstant::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4031 · function

```
bool hlsl::DxilInst_LoadPatchConstant::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4031–4031

```
4031 Возвращает true
```

<a id="sym-1906543"></a>

## hlsl::DxilInst_LoadPatchConstant::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4032 · function

```
bool hlsl::DxilInst_LoadPatchConstant::isArgumentListValid() const
```

AST · строки 4032–4036

```
4033 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4034   Возвращает false
4035 Возвращает true
```

<a id="sym-1906544"></a>

## hlsl::DxilInst_LoadPatchConstant::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4038 · function

```
bool hlsl::DxilInst_LoadPatchConstant::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4038–4038

```
4038 Возвращает false
```

<a id="sym-1906545"></a>

## hlsl::DxilInst_LoadPatchConstant::get_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4046 · function

```
llvm::Value * hlsl::DxilInst_LoadPatchConstant::get_inputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4046–4046

```
4046 Возвращает Instr->getOperand(1)
```

<a id="sym-1906546"></a>

## hlsl::DxilInst_LoadPatchConstant::set_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4047 · function

```
void hlsl::DxilInst_LoadPatchConstant::set_inputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4047–4047

```
4047 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906547"></a>

## hlsl::DxilInst_LoadPatchConstant::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4048 · function

```
llvm::Value * hlsl::DxilInst_LoadPatchConstant::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4048–4048

```
4048 Возвращает Instr->getOperand(2)
```

<a id="sym-1906548"></a>

## hlsl::DxilInst_LoadPatchConstant::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4049 · function

```
void hlsl::DxilInst_LoadPatchConstant::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4049–4049

```
4049 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906549"></a>

## hlsl::DxilInst_LoadPatchConstant::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4050 · function

```
llvm::Value * hlsl::DxilInst_LoadPatchConstant::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4050–4050

```
4050 Возвращает Instr->getOperand(3)
```

<a id="sym-1906550"></a>

## hlsl::DxilInst_LoadPatchConstant::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4051 · function

```
void hlsl::DxilInst_LoadPatchConstant::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 4051–4051

```
4051 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906551"></a>

## hlsl::DxilInst_DomainLocation::DxilInst_DomainLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4058 · function

```
hlsl::DxilInst_DomainLocation::DxilInst_DomainLocation(llvm::Instruction * pInstr)
```

AST · строки 4058–4058

```
4058 Инициализирует — : Instr(pInstr)
4058 Пустое тело функции.
```

<a id="sym-1906552"></a>

## hlsl::DxilInst_DomainLocation::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4059 · function

```
hlsl::DxilInst_DomainLocation::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::DomainLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4059–4062

```
4060 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::DomainLocation)
```

<a id="sym-1906553"></a>

## hlsl::DxilInst_DomainLocation::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4064 · function

```
bool hlsl::DxilInst_DomainLocation::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4064–4064

```
4064 Возвращает true
```

<a id="sym-1906554"></a>

## hlsl::DxilInst_DomainLocation::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4065 · function

```
bool hlsl::DxilInst_DomainLocation::isArgumentListValid() const
```

AST · строки 4065–4069

```
4066 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4067   Возвращает false
4068 Возвращает true
```

<a id="sym-1906555"></a>

## hlsl::DxilInst_DomainLocation::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4071 · function

```
bool hlsl::DxilInst_DomainLocation::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4071–4071

```
4071 Возвращает false
```

<a id="sym-1906556"></a>

## hlsl::DxilInst_DomainLocation::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4077 · function

```
llvm::Value * hlsl::DxilInst_DomainLocation::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4077–4077

```
4077 Возвращает Instr->getOperand(1)
```

<a id="sym-1906557"></a>

## hlsl::DxilInst_DomainLocation::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4078 · function

```
void hlsl::DxilInst_DomainLocation::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4078–4078

```
4078 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906558"></a>

## hlsl::DxilInst_DomainLocation::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4079 · function

```
int8_t hlsl::DxilInst_DomainLocation::get_component_val() const
```

AST · строки 4079–4082

```
4080 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(1)) ->getZExtValue())
```

<a id="sym-1906559"></a>

## hlsl::DxilInst_DomainLocation::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4083 · function

```
void hlsl::DxilInst_DomainLocation::set_component_val(int8_t val)
```

AST · строки 4083–4087

```
4084 Вызывает Instr->setOperand(1, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906560"></a>

## hlsl::DxilInst_StorePatchConstant::DxilInst_StorePatchConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4094 · function

```
hlsl::DxilInst_StorePatchConstant::DxilInst_StorePatchConstant(llvm::Instruction * pInstr)
```

AST · строки 4094–4094

```
4094 Инициализирует — : Instr(pInstr)
4094 Пустое тело функции.
```

<a id="sym-1906561"></a>

## hlsl::DxilInst_StorePatchConstant::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4095 · function

```
hlsl::DxilInst_StorePatchConstant::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::StorePatchConstant. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4095–4098

```
4096 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::StorePatchConstant)
```

<a id="sym-1906562"></a>

## hlsl::DxilInst_StorePatchConstant::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4100 · function

```
bool hlsl::DxilInst_StorePatchConstant::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4100–4100

```
4100 Возвращает true
```

<a id="sym-1906563"></a>

## hlsl::DxilInst_StorePatchConstant::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4101 · function

```
bool hlsl::DxilInst_StorePatchConstant::isArgumentListValid() const
```

AST · строки 4101–4105

```
4102 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4103   Возвращает false
4104 Возвращает true
```

<a id="sym-1906564"></a>

## hlsl::DxilInst_StorePatchConstant::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4107 · function

```
bool hlsl::DxilInst_StorePatchConstant::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4107–4107

```
4107 Возвращает false
```

<a id="sym-1906565"></a>

## hlsl::DxilInst_StorePatchConstant::get_outputSigID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4116 · function

```
llvm::Value * hlsl::DxilInst_StorePatchConstant::get_outputSigID() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4116–4116

```
4116 Возвращает Instr->getOperand(1)
```

<a id="sym-1906566"></a>

## hlsl::DxilInst_StorePatchConstant::set_outputSigID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4117 · function

```
void hlsl::DxilInst_StorePatchConstant::set_outputSigID(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4117–4117

```
4117 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906567"></a>

## hlsl::DxilInst_StorePatchConstant::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4118 · function

```
llvm::Value * hlsl::DxilInst_StorePatchConstant::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4118–4118

```
4118 Возвращает Instr->getOperand(2)
```

<a id="sym-1906568"></a>

## hlsl::DxilInst_StorePatchConstant::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4119 · function

```
void hlsl::DxilInst_StorePatchConstant::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4119–4119

```
4119 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906569"></a>

## hlsl::DxilInst_StorePatchConstant::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4120 · function

```
llvm::Value * hlsl::DxilInst_StorePatchConstant::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4120–4120

```
4120 Возвращает Instr->getOperand(3)
```

<a id="sym-1906570"></a>

## hlsl::DxilInst_StorePatchConstant::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4121 · function

```
void hlsl::DxilInst_StorePatchConstant::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 4121–4121

```
4121 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906571"></a>

## hlsl::DxilInst_StorePatchConstant::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4122 · function

```
llvm::Value * hlsl::DxilInst_StorePatchConstant::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4122–4122

```
4122 Возвращает Instr->getOperand(4)
```

<a id="sym-1906572"></a>

## hlsl::DxilInst_StorePatchConstant::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4123 · function

```
void hlsl::DxilInst_StorePatchConstant::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 4123–4123

```
4123 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906573"></a>

## hlsl::DxilInst_OutputControlPointID::DxilInst_OutputControlPointID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4130 · function

```
hlsl::DxilInst_OutputControlPointID::DxilInst_OutputControlPointID(llvm::Instruction * pInstr)
```

AST · строки 4130–4130

```
4130 Инициализирует — : Instr(pInstr)
4130 Пустое тело функции.
```

<a id="sym-1906574"></a>

## hlsl::DxilInst_OutputControlPointID::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4131 · function

```
hlsl::DxilInst_OutputControlPointID::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::OutputControlPointID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4131–4134

```
4132 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::OutputControlPointID)
```

<a id="sym-1906575"></a>

## hlsl::DxilInst_OutputControlPointID::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4136 · function

```
bool hlsl::DxilInst_OutputControlPointID::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4136–4136

```
4136 Возвращает true
```

<a id="sym-1906576"></a>

## hlsl::DxilInst_OutputControlPointID::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4137 · function

```
bool hlsl::DxilInst_OutputControlPointID::isArgumentListValid() const
```

AST · строки 4137–4141

```
4138 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4139   Возвращает false
4140 Возвращает true
```

<a id="sym-1906577"></a>

## hlsl::DxilInst_OutputControlPointID::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4143 · function

```
bool hlsl::DxilInst_OutputControlPointID::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4143–4143

```
4143 Возвращает false
```

<a id="sym-1906578"></a>

## hlsl::DxilInst_PrimitiveID::DxilInst_PrimitiveID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4150 · function

```
hlsl::DxilInst_PrimitiveID::DxilInst_PrimitiveID(llvm::Instruction * pInstr)
```

AST · строки 4150–4150

```
4150 Инициализирует — : Instr(pInstr)
4150 Пустое тело функции.
```

<a id="sym-1906579"></a>

## hlsl::DxilInst_PrimitiveID::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4151 · function

```
hlsl::DxilInst_PrimitiveID::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::PrimitiveID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4151–4153

```
4152 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::PrimitiveID)
```

<a id="sym-1906580"></a>

## hlsl::DxilInst_PrimitiveID::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4155 · function

```
bool hlsl::DxilInst_PrimitiveID::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4155–4155

```
4155 Возвращает true
```

<a id="sym-1906581"></a>

## hlsl::DxilInst_PrimitiveID::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4156 · function

```
bool hlsl::DxilInst_PrimitiveID::isArgumentListValid() const
```

AST · строки 4156–4160

```
4157 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4158   Возвращает false
4159 Возвращает true
```

<a id="sym-1906582"></a>

## hlsl::DxilInst_PrimitiveID::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4162 · function

```
bool hlsl::DxilInst_PrimitiveID::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4162–4162

```
4162 Возвращает false
```

<a id="sym-1906583"></a>

## hlsl::DxilInst_CycleCounterLegacy::DxilInst_CycleCounterLegacy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4169 · function

```
hlsl::DxilInst_CycleCounterLegacy::DxilInst_CycleCounterLegacy(llvm::Instruction * pInstr)
```

AST · строки 4169–4169

```
4169 Инициализирует — : Instr(pInstr)
4169 Пустое тело функции.
```

<a id="sym-1906584"></a>

## hlsl::DxilInst_CycleCounterLegacy::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4170 · function

```
hlsl::DxilInst_CycleCounterLegacy::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CycleCounterLegacy. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4170–4173

```
4171 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CycleCounterLegacy)
```

<a id="sym-1906585"></a>

## hlsl::DxilInst_CycleCounterLegacy::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4175 · function

```
bool hlsl::DxilInst_CycleCounterLegacy::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4175–4175

```
4175 Возвращает true
```

<a id="sym-1906586"></a>

## hlsl::DxilInst_CycleCounterLegacy::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4176 · function

```
bool hlsl::DxilInst_CycleCounterLegacy::isArgumentListValid() const
```

AST · строки 4176–4180

```
4177 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4178   Возвращает false
4179 Возвращает true
```

<a id="sym-1906587"></a>

## hlsl::DxilInst_CycleCounterLegacy::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4182 · function

```
bool hlsl::DxilInst_CycleCounterLegacy::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4182–4182

```
4182 Возвращает false
```

<a id="sym-1906588"></a>

## hlsl::DxilInst_WaveIsFirstLane::DxilInst_WaveIsFirstLane

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4189 · function

```
hlsl::DxilInst_WaveIsFirstLane::DxilInst_WaveIsFirstLane(llvm::Instruction * pInstr)
```

AST · строки 4189–4189

```
4189 Инициализирует — : Instr(pInstr)
4189 Пустое тело функции.
```

<a id="sym-1906589"></a>

## hlsl::DxilInst_WaveIsFirstLane::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4190 · function

```
hlsl::DxilInst_WaveIsFirstLane::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveIsFirstLane. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4190–4193

```
4191 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveIsFirstLane)
```

<a id="sym-1906590"></a>

## hlsl::DxilInst_WaveIsFirstLane::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4195 · function

```
bool hlsl::DxilInst_WaveIsFirstLane::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4195–4195

```
4195 Возвращает true
```

<a id="sym-1906591"></a>

## hlsl::DxilInst_WaveIsFirstLane::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4196 · function

```
bool hlsl::DxilInst_WaveIsFirstLane::isArgumentListValid() const
```

AST · строки 4196–4200

```
4197 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4198   Возвращает false
4199 Возвращает true
```

<a id="sym-1906592"></a>

## hlsl::DxilInst_WaveIsFirstLane::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4202 · function

```
bool hlsl::DxilInst_WaveIsFirstLane::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4202–4202

```
4202 Возвращает false
```

<a id="sym-1906593"></a>

## hlsl::DxilInst_WaveGetLaneIndex::DxilInst_WaveGetLaneIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4209 · function

```
hlsl::DxilInst_WaveGetLaneIndex::DxilInst_WaveGetLaneIndex(llvm::Instruction * pInstr)
```

AST · строки 4209–4209

```
4209 Инициализирует — : Instr(pInstr)
4209 Пустое тело функции.
```

<a id="sym-1906594"></a>

## hlsl::DxilInst_WaveGetLaneIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4210 · function

```
hlsl::DxilInst_WaveGetLaneIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveGetLaneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4210–4213

```
4211 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveGetLaneIndex)
```

<a id="sym-1906595"></a>

## hlsl::DxilInst_WaveGetLaneIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4215 · function

```
bool hlsl::DxilInst_WaveGetLaneIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4215–4215

```
4215 Возвращает true
```

<a id="sym-1906596"></a>

## hlsl::DxilInst_WaveGetLaneIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4216 · function

```
bool hlsl::DxilInst_WaveGetLaneIndex::isArgumentListValid() const
```

AST · строки 4216–4220

```
4217 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4218   Возвращает false
4219 Возвращает true
```

<a id="sym-1906597"></a>

## hlsl::DxilInst_WaveGetLaneIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4222 · function

```
bool hlsl::DxilInst_WaveGetLaneIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4222–4222

```
4222 Возвращает false
```

<a id="sym-1906598"></a>

## hlsl::DxilInst_WaveGetLaneCount::DxilInst_WaveGetLaneCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4229 · function

```
hlsl::DxilInst_WaveGetLaneCount::DxilInst_WaveGetLaneCount(llvm::Instruction * pInstr)
```

AST · строки 4229–4229

```
4229 Инициализирует — : Instr(pInstr)
4229 Пустое тело функции.
```

<a id="sym-1906599"></a>

## hlsl::DxilInst_WaveGetLaneCount::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4230 · function

```
hlsl::DxilInst_WaveGetLaneCount::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveGetLaneCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4230–4233

```
4231 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveGetLaneCount)
```

<a id="sym-1906600"></a>

## hlsl::DxilInst_WaveGetLaneCount::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4235 · function

```
bool hlsl::DxilInst_WaveGetLaneCount::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4235–4235

```
4235 Возвращает true
```

<a id="sym-1906601"></a>

## hlsl::DxilInst_WaveGetLaneCount::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4236 · function

```
bool hlsl::DxilInst_WaveGetLaneCount::isArgumentListValid() const
```

AST · строки 4236–4240

```
4237 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4238   Возвращает false
4239 Возвращает true
```

<a id="sym-1906602"></a>

## hlsl::DxilInst_WaveGetLaneCount::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4242 · function

```
bool hlsl::DxilInst_WaveGetLaneCount::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4242–4242

```
4242 Возвращает false
```

<a id="sym-1906603"></a>

## hlsl::DxilInst_WaveAnyTrue::DxilInst_WaveAnyTrue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4249 · function

```
hlsl::DxilInst_WaveAnyTrue::DxilInst_WaveAnyTrue(llvm::Instruction * pInstr)
```

AST · строки 4249–4249

```
4249 Инициализирует — : Instr(pInstr)
4249 Пустое тело функции.
```

<a id="sym-1906604"></a>

## hlsl::DxilInst_WaveAnyTrue::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4250 · function

```
hlsl::DxilInst_WaveAnyTrue::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveAnyTrue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4250–4252

```
4251 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveAnyTrue)
```

<a id="sym-1906605"></a>

## hlsl::DxilInst_WaveAnyTrue::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4254 · function

```
bool hlsl::DxilInst_WaveAnyTrue::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4254–4254

```
4254 Возвращает true
```

<a id="sym-1906606"></a>

## hlsl::DxilInst_WaveAnyTrue::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4255 · function

```
bool hlsl::DxilInst_WaveAnyTrue::isArgumentListValid() const
```

AST · строки 4255–4259

```
4256 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4257   Возвращает false
4258 Возвращает true
```

<a id="sym-1906607"></a>

## hlsl::DxilInst_WaveAnyTrue::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4261 · function

```
bool hlsl::DxilInst_WaveAnyTrue::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4261–4261

```
4261 Возвращает false
```

<a id="sym-1906608"></a>

## hlsl::DxilInst_WaveAnyTrue::get_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4267 · function

```
llvm::Value * hlsl::DxilInst_WaveAnyTrue::get_cond() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4267–4267

```
4267 Возвращает Instr->getOperand(1)
```

<a id="sym-1906609"></a>

## hlsl::DxilInst_WaveAnyTrue::set_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4268 · function

```
void hlsl::DxilInst_WaveAnyTrue::set_cond(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4268–4268

```
4268 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906610"></a>

## hlsl::DxilInst_WaveAllTrue::DxilInst_WaveAllTrue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4275 · function

```
hlsl::DxilInst_WaveAllTrue::DxilInst_WaveAllTrue(llvm::Instruction * pInstr)
```

AST · строки 4275–4275

```
4275 Инициализирует — : Instr(pInstr)
4275 Пустое тело функции.
```

<a id="sym-1906611"></a>

## hlsl::DxilInst_WaveAllTrue::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4276 · function

```
hlsl::DxilInst_WaveAllTrue::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveAllTrue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4276–4278

```
4277 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveAllTrue)
```

<a id="sym-1906612"></a>

## hlsl::DxilInst_WaveAllTrue::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4280 · function

```
bool hlsl::DxilInst_WaveAllTrue::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4280–4280

```
4280 Возвращает true
```

<a id="sym-1906613"></a>

## hlsl::DxilInst_WaveAllTrue::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4281 · function

```
bool hlsl::DxilInst_WaveAllTrue::isArgumentListValid() const
```

AST · строки 4281–4285

```
4282 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4283   Возвращает false
4284 Возвращает true
```

<a id="sym-1906614"></a>

## hlsl::DxilInst_WaveAllTrue::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4287 · function

```
bool hlsl::DxilInst_WaveAllTrue::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4287–4287

```
4287 Возвращает false
```

<a id="sym-1906615"></a>

## hlsl::DxilInst_WaveAllTrue::get_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4293 · function

```
llvm::Value * hlsl::DxilInst_WaveAllTrue::get_cond() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4293–4293

```
4293 Возвращает Instr->getOperand(1)
```

<a id="sym-1906616"></a>

## hlsl::DxilInst_WaveAllTrue::set_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4294 · function

```
void hlsl::DxilInst_WaveAllTrue::set_cond(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4294–4294

```
4294 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906617"></a>

## hlsl::DxilInst_WaveActiveAllEqual::DxilInst_WaveActiveAllEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4301 · function

```
hlsl::DxilInst_WaveActiveAllEqual::DxilInst_WaveActiveAllEqual(llvm::Instruction * pInstr)
```

AST · строки 4301–4301

```
4301 Инициализирует — : Instr(pInstr)
4301 Пустое тело функции.
```

<a id="sym-1906618"></a>

## hlsl::DxilInst_WaveActiveAllEqual::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4302 · function

```
hlsl::DxilInst_WaveActiveAllEqual::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveActiveAllEqual. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4302–4305

```
4303 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveActiveAllEqual)
```

<a id="sym-1906619"></a>

## hlsl::DxilInst_WaveActiveAllEqual::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4307 · function

```
bool hlsl::DxilInst_WaveActiveAllEqual::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4307–4307

```
4307 Возвращает true
```

<a id="sym-1906620"></a>

## hlsl::DxilInst_WaveActiveAllEqual::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4308 · function

```
bool hlsl::DxilInst_WaveActiveAllEqual::isArgumentListValid() const
```

AST · строки 4308–4312

```
4309 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4310   Возвращает false
4311 Возвращает true
```

<a id="sym-1906621"></a>

## hlsl::DxilInst_WaveActiveAllEqual::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4314 · function

```
bool hlsl::DxilInst_WaveActiveAllEqual::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4314–4314

```
4314 Возвращает false
```

<a id="sym-1906622"></a>

## hlsl::DxilInst_WaveActiveAllEqual::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4320 · function

```
llvm::Value * hlsl::DxilInst_WaveActiveAllEqual::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4320–4320

```
4320 Возвращает Instr->getOperand(1)
```

<a id="sym-1906623"></a>

## hlsl::DxilInst_WaveActiveAllEqual::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4321 · function

```
void hlsl::DxilInst_WaveActiveAllEqual::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4321–4321

```
4321 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906624"></a>

## hlsl::DxilInst_WaveActiveBallot::DxilInst_WaveActiveBallot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4329 · function

```
hlsl::DxilInst_WaveActiveBallot::DxilInst_WaveActiveBallot(llvm::Instruction * pInstr)
```

AST · строки 4329–4329

```
4329 Инициализирует — : Instr(pInstr)
4329 Пустое тело функции.
```

<a id="sym-1906625"></a>

## hlsl::DxilInst_WaveActiveBallot::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4330 · function

```
hlsl::DxilInst_WaveActiveBallot::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveActiveBallot. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4330–4333

```
4331 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveActiveBallot)
```

<a id="sym-1906626"></a>

## hlsl::DxilInst_WaveActiveBallot::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4335 · function

```
bool hlsl::DxilInst_WaveActiveBallot::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4335–4335

```
4335 Возвращает true
```

<a id="sym-1906627"></a>

## hlsl::DxilInst_WaveActiveBallot::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4336 · function

```
bool hlsl::DxilInst_WaveActiveBallot::isArgumentListValid() const
```

AST · строки 4336–4340

```
4337 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4338   Возвращает false
4339 Возвращает true
```

<a id="sym-1906628"></a>

## hlsl::DxilInst_WaveActiveBallot::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4342 · function

```
bool hlsl::DxilInst_WaveActiveBallot::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4342–4342

```
4342 Возвращает false
```

<a id="sym-1906629"></a>

## hlsl::DxilInst_WaveActiveBallot::get_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4348 · function

```
llvm::Value * hlsl::DxilInst_WaveActiveBallot::get_cond() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4348–4348

```
4348 Возвращает Instr->getOperand(1)
```

<a id="sym-1906630"></a>

## hlsl::DxilInst_WaveActiveBallot::set_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4349 · function

```
void hlsl::DxilInst_WaveActiveBallot::set_cond(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4349–4349

```
4349 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906631"></a>

## hlsl::DxilInst_WaveReadLaneAt::DxilInst_WaveReadLaneAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4356 · function

```
hlsl::DxilInst_WaveReadLaneAt::DxilInst_WaveReadLaneAt(llvm::Instruction * pInstr)
```

AST · строки 4356–4356

```
4356 Инициализирует — : Instr(pInstr)
4356 Пустое тело функции.
```

<a id="sym-1906632"></a>

## hlsl::DxilInst_WaveReadLaneAt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4357 · function

```
hlsl::DxilInst_WaveReadLaneAt::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveReadLaneAt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4357–4360

```
4358 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveReadLaneAt)
```

<a id="sym-1906633"></a>

## hlsl::DxilInst_WaveReadLaneAt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4362 · function

```
bool hlsl::DxilInst_WaveReadLaneAt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4362–4362

```
4362 Возвращает true
```

<a id="sym-1906634"></a>

## hlsl::DxilInst_WaveReadLaneAt::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4363 · function

```
bool hlsl::DxilInst_WaveReadLaneAt::isArgumentListValid() const
```

AST · строки 4363–4367

```
4364 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4365   Возвращает false
4366 Возвращает true
```

<a id="sym-1906635"></a>

## hlsl::DxilInst_WaveReadLaneAt::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4369 · function

```
bool hlsl::DxilInst_WaveReadLaneAt::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4369–4369

```
4369 Возвращает false
```

<a id="sym-1906636"></a>

## hlsl::DxilInst_WaveReadLaneAt::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4376 · function

```
llvm::Value * hlsl::DxilInst_WaveReadLaneAt::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4376–4376

```
4376 Возвращает Instr->getOperand(1)
```

<a id="sym-1906637"></a>

## hlsl::DxilInst_WaveReadLaneAt::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4377 · function

```
void hlsl::DxilInst_WaveReadLaneAt::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4377–4377

```
4377 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906638"></a>

## hlsl::DxilInst_WaveReadLaneAt::get_lane

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4378 · function

```
llvm::Value * hlsl::DxilInst_WaveReadLaneAt::get_lane() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4378–4378

```
4378 Возвращает Instr->getOperand(2)
```

<a id="sym-1906639"></a>

## hlsl::DxilInst_WaveReadLaneAt::set_lane

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4379 · function

```
void hlsl::DxilInst_WaveReadLaneAt::set_lane(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4379–4379

```
4379 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906640"></a>

## hlsl::DxilInst_WaveReadLaneFirst::DxilInst_WaveReadLaneFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4386 · function

```
hlsl::DxilInst_WaveReadLaneFirst::DxilInst_WaveReadLaneFirst(llvm::Instruction * pInstr)
```

AST · строки 4386–4386

```
4386 Инициализирует — : Instr(pInstr)
4386 Пустое тело функции.
```

<a id="sym-1906641"></a>

## hlsl::DxilInst_WaveReadLaneFirst::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4387 · function

```
hlsl::DxilInst_WaveReadLaneFirst::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveReadLaneFirst. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4387–4390

```
4388 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveReadLaneFirst)
```

<a id="sym-1906642"></a>

## hlsl::DxilInst_WaveReadLaneFirst::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4392 · function

```
bool hlsl::DxilInst_WaveReadLaneFirst::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4392–4392

```
4392 Возвращает true
```

<a id="sym-1906643"></a>

## hlsl::DxilInst_WaveReadLaneFirst::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4393 · function

```
bool hlsl::DxilInst_WaveReadLaneFirst::isArgumentListValid() const
```

AST · строки 4393–4397

```
4394 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4395   Возвращает false
4396 Возвращает true
```

<a id="sym-1906644"></a>

## hlsl::DxilInst_WaveReadLaneFirst::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4399 · function

```
bool hlsl::DxilInst_WaveReadLaneFirst::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4399–4399

```
4399 Возвращает false
```

<a id="sym-1906645"></a>

## hlsl::DxilInst_WaveReadLaneFirst::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4405 · function

```
llvm::Value * hlsl::DxilInst_WaveReadLaneFirst::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4405–4405

```
4405 Возвращает Instr->getOperand(1)
```

<a id="sym-1906646"></a>

## hlsl::DxilInst_WaveReadLaneFirst::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4406 · function

```
void hlsl::DxilInst_WaveReadLaneFirst::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4406–4406

```
4406 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906647"></a>

## hlsl::DxilInst_WaveActiveOp::DxilInst_WaveActiveOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4413 · function

```
hlsl::DxilInst_WaveActiveOp::DxilInst_WaveActiveOp(llvm::Instruction * pInstr)
```

AST · строки 4413–4413

```
4413 Инициализирует — : Instr(pInstr)
4413 Пустое тело функции.
```

<a id="sym-1906648"></a>

## hlsl::DxilInst_WaveActiveOp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4414 · function

```
hlsl::DxilInst_WaveActiveOp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveActiveOp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4414–4417

```
4415 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveActiveOp)
```

<a id="sym-1906649"></a>

## hlsl::DxilInst_WaveActiveOp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4419 · function

```
bool hlsl::DxilInst_WaveActiveOp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4419–4419

```
4419 Возвращает true
```

<a id="sym-1906650"></a>

## hlsl::DxilInst_WaveActiveOp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4420 · function

```
bool hlsl::DxilInst_WaveActiveOp::isArgumentListValid() const
```

AST · строки 4420–4424

```
4421 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4422   Возвращает false
4423 Возвращает true
```

<a id="sym-1906651"></a>

## hlsl::DxilInst_WaveActiveOp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4426 · function

```
bool hlsl::DxilInst_WaveActiveOp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4426–4426

```
4426 Возвращает false
```

<a id="sym-1906652"></a>

## hlsl::DxilInst_WaveActiveOp::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4434 · function

```
llvm::Value * hlsl::DxilInst_WaveActiveOp::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4434–4434

```
4434 Возвращает Instr->getOperand(1)
```

<a id="sym-1906653"></a>

## hlsl::DxilInst_WaveActiveOp::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4435 · function

```
void hlsl::DxilInst_WaveActiveOp::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4435–4435

```
4435 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906654"></a>

## hlsl::DxilInst_WaveActiveOp::get_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4436 · function

```
llvm::Value * hlsl::DxilInst_WaveActiveOp::get_op() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4436–4436

```
4436 Возвращает Instr->getOperand(2)
```

<a id="sym-1906655"></a>

## hlsl::DxilInst_WaveActiveOp::set_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4437 · function

```
void hlsl::DxilInst_WaveActiveOp::set_op(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4437–4437

```
4437 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906656"></a>

## hlsl::DxilInst_WaveActiveOp::get_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4438 · function

```
int8_t hlsl::DxilInst_WaveActiveOp::get_op_val() const
```

AST · строки 4438–4441

```
4439 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1906657"></a>

## hlsl::DxilInst_WaveActiveOp::set_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4442 · function

```
void hlsl::DxilInst_WaveActiveOp::set_op_val(int8_t val)
```

AST · строки 4442–4446

```
4443 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906658"></a>

## hlsl::DxilInst_WaveActiveOp::get_sop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4447 · function

```
llvm::Value * hlsl::DxilInst_WaveActiveOp::get_sop() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4447–4447

```
4447 Возвращает Instr->getOperand(3)
```

<a id="sym-1906659"></a>

## hlsl::DxilInst_WaveActiveOp::set_sop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4448 · function

```
void hlsl::DxilInst_WaveActiveOp::set_sop(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 4448–4448

```
4448 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906660"></a>

## hlsl::DxilInst_WaveActiveOp::get_sop_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4449 · function

```
int8_t hlsl::DxilInst_WaveActiveOp::get_sop_val() const
```

AST · строки 4449–4452

```
4450 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(3)) ->getZExtValue())
```

<a id="sym-1906661"></a>

## hlsl::DxilInst_WaveActiveOp::set_sop_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4453 · function

```
void hlsl::DxilInst_WaveActiveOp::set_sop_val(int8_t val)
```

AST · строки 4453–4457

```
4454 Вызывает Instr->setOperand(3, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906662"></a>

## hlsl::DxilInst_WaveActiveBit::DxilInst_WaveActiveBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4464 · function

```
hlsl::DxilInst_WaveActiveBit::DxilInst_WaveActiveBit(llvm::Instruction * pInstr)
```

AST · строки 4464–4464

```
4464 Инициализирует — : Instr(pInstr)
4464 Пустое тело функции.
```

<a id="sym-1906663"></a>

## hlsl::DxilInst_WaveActiveBit::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4465 · function

```
hlsl::DxilInst_WaveActiveBit::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveActiveBit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4465–4468

```
4466 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveActiveBit)
```

<a id="sym-1906664"></a>

## hlsl::DxilInst_WaveActiveBit::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4470 · function

```
bool hlsl::DxilInst_WaveActiveBit::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4470–4470

```
4470 Возвращает true
```

<a id="sym-1906665"></a>

## hlsl::DxilInst_WaveActiveBit::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4471 · function

```
bool hlsl::DxilInst_WaveActiveBit::isArgumentListValid() const
```

AST · строки 4471–4475

```
4472 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4473   Возвращает false
4474 Возвращает true
```

<a id="sym-1906666"></a>

## hlsl::DxilInst_WaveActiveBit::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4477 · function

```
bool hlsl::DxilInst_WaveActiveBit::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4477–4477

```
4477 Возвращает false
```

<a id="sym-1906667"></a>

## hlsl::DxilInst_WaveActiveBit::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4484 · function

```
llvm::Value * hlsl::DxilInst_WaveActiveBit::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4484–4484

```
4484 Возвращает Instr->getOperand(1)
```

<a id="sym-1906668"></a>

## hlsl::DxilInst_WaveActiveBit::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4485 · function

```
void hlsl::DxilInst_WaveActiveBit::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4485–4485

```
4485 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906669"></a>

## hlsl::DxilInst_WaveActiveBit::get_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4486 · function

```
llvm::Value * hlsl::DxilInst_WaveActiveBit::get_op() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4486–4486

```
4486 Возвращает Instr->getOperand(2)
```

<a id="sym-1906670"></a>

## hlsl::DxilInst_WaveActiveBit::set_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4487 · function

```
void hlsl::DxilInst_WaveActiveBit::set_op(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4487–4487

```
4487 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906671"></a>

## hlsl::DxilInst_WaveActiveBit::get_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4488 · function

```
int8_t hlsl::DxilInst_WaveActiveBit::get_op_val() const
```

AST · строки 4488–4491

```
4489 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1906672"></a>

## hlsl::DxilInst_WaveActiveBit::set_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4492 · function

```
void hlsl::DxilInst_WaveActiveBit::set_op_val(int8_t val)
```

AST · строки 4492–4496

```
4493 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906673"></a>

## hlsl::DxilInst_WavePrefixOp::DxilInst_WavePrefixOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4503 · function

```
hlsl::DxilInst_WavePrefixOp::DxilInst_WavePrefixOp(llvm::Instruction * pInstr)
```

AST · строки 4503–4503

```
4503 Инициализирует — : Instr(pInstr)
4503 Пустое тело функции.
```

<a id="sym-1906674"></a>

## hlsl::DxilInst_WavePrefixOp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4504 · function

```
hlsl::DxilInst_WavePrefixOp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WavePrefixOp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4504–4507

```
4505 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WavePrefixOp)
```

<a id="sym-1906675"></a>

## hlsl::DxilInst_WavePrefixOp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4509 · function

```
bool hlsl::DxilInst_WavePrefixOp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4509–4509

```
4509 Возвращает true
```

<a id="sym-1906676"></a>

## hlsl::DxilInst_WavePrefixOp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4510 · function

```
bool hlsl::DxilInst_WavePrefixOp::isArgumentListValid() const
```

AST · строки 4510–4514

```
4511 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4512   Возвращает false
4513 Возвращает true
```

<a id="sym-1906677"></a>

## hlsl::DxilInst_WavePrefixOp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4516 · function

```
bool hlsl::DxilInst_WavePrefixOp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4516–4516

```
4516 Возвращает false
```

<a id="sym-1906678"></a>

## hlsl::DxilInst_WavePrefixOp::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4524 · function

```
llvm::Value * hlsl::DxilInst_WavePrefixOp::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4524–4524

```
4524 Возвращает Instr->getOperand(1)
```

<a id="sym-1906679"></a>

## hlsl::DxilInst_WavePrefixOp::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4525 · function

```
void hlsl::DxilInst_WavePrefixOp::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4525–4525

```
4525 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906680"></a>

## hlsl::DxilInst_WavePrefixOp::get_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4526 · function

```
llvm::Value * hlsl::DxilInst_WavePrefixOp::get_op() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4526–4526

```
4526 Возвращает Instr->getOperand(2)
```

<a id="sym-1906681"></a>

## hlsl::DxilInst_WavePrefixOp::set_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4527 · function

```
void hlsl::DxilInst_WavePrefixOp::set_op(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4527–4527

```
4527 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906682"></a>

## hlsl::DxilInst_WavePrefixOp::get_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4528 · function

```
int8_t hlsl::DxilInst_WavePrefixOp::get_op_val() const
```

AST · строки 4528–4531

```
4529 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1906683"></a>

## hlsl::DxilInst_WavePrefixOp::set_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4532 · function

```
void hlsl::DxilInst_WavePrefixOp::set_op_val(int8_t val)
```

AST · строки 4532–4536

```
4533 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906684"></a>

## hlsl::DxilInst_WavePrefixOp::get_sop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4537 · function

```
llvm::Value * hlsl::DxilInst_WavePrefixOp::get_sop() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4537–4537

```
4537 Возвращает Instr->getOperand(3)
```

<a id="sym-1906685"></a>

## hlsl::DxilInst_WavePrefixOp::set_sop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4538 · function

```
void hlsl::DxilInst_WavePrefixOp::set_sop(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 4538–4538

```
4538 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906686"></a>

## hlsl::DxilInst_WavePrefixOp::get_sop_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4539 · function

```
int8_t hlsl::DxilInst_WavePrefixOp::get_sop_val() const
```

AST · строки 4539–4542

```
4540 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(3)) ->getZExtValue())
```

<a id="sym-1906687"></a>

## hlsl::DxilInst_WavePrefixOp::set_sop_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4543 · function

```
void hlsl::DxilInst_WavePrefixOp::set_sop_val(int8_t val)
```

AST · строки 4543–4547

```
4544 Вызывает Instr->setOperand(3, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906688"></a>

## hlsl::DxilInst_QuadReadLaneAt::DxilInst_QuadReadLaneAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4554 · function

```
hlsl::DxilInst_QuadReadLaneAt::DxilInst_QuadReadLaneAt(llvm::Instruction * pInstr)
```

AST · строки 4554–4554

```
4554 Инициализирует — : Instr(pInstr)
4554 Пустое тело функции.
```

<a id="sym-1906689"></a>

## hlsl::DxilInst_QuadReadLaneAt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4555 · function

```
hlsl::DxilInst_QuadReadLaneAt::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::QuadReadLaneAt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4555–4558

```
4556 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::QuadReadLaneAt)
```

<a id="sym-1906690"></a>

## hlsl::DxilInst_QuadReadLaneAt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4560 · function

```
bool hlsl::DxilInst_QuadReadLaneAt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4560–4560

```
4560 Возвращает true
```

<a id="sym-1906691"></a>

## hlsl::DxilInst_QuadReadLaneAt::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4561 · function

```
bool hlsl::DxilInst_QuadReadLaneAt::isArgumentListValid() const
```

AST · строки 4561–4565

```
4562 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4563   Возвращает false
4564 Возвращает true
```

<a id="sym-1906692"></a>

## hlsl::DxilInst_QuadReadLaneAt::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4567 · function

```
bool hlsl::DxilInst_QuadReadLaneAt::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4567–4567

```
4567 Возвращает false
```

<a id="sym-1906693"></a>

## hlsl::DxilInst_QuadReadLaneAt::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4574 · function

```
llvm::Value * hlsl::DxilInst_QuadReadLaneAt::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4574–4574

```
4574 Возвращает Instr->getOperand(1)
```

<a id="sym-1906694"></a>

## hlsl::DxilInst_QuadReadLaneAt::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4575 · function

```
void hlsl::DxilInst_QuadReadLaneAt::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4575–4575

```
4575 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906695"></a>

## hlsl::DxilInst_QuadReadLaneAt::get_quadLane

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4576 · function

```
llvm::Value * hlsl::DxilInst_QuadReadLaneAt::get_quadLane() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4576–4576

```
4576 Возвращает Instr->getOperand(2)
```

<a id="sym-1906696"></a>

## hlsl::DxilInst_QuadReadLaneAt::set_quadLane

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4577 · function

```
void hlsl::DxilInst_QuadReadLaneAt::set_quadLane(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4577–4577

```
4577 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906697"></a>

## hlsl::DxilInst_QuadOp::DxilInst_QuadOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4584 · function

```
hlsl::DxilInst_QuadOp::DxilInst_QuadOp(llvm::Instruction * pInstr)
```

AST · строки 4584–4584

```
4584 Инициализирует — : Instr(pInstr)
4584 Пустое тело функции.
```

<a id="sym-1906698"></a>

## hlsl::DxilInst_QuadOp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4585 · function

```
hlsl::DxilInst_QuadOp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::QuadOp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4585–4587

```
4586 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::QuadOp)
```

<a id="sym-1906699"></a>

## hlsl::DxilInst_QuadOp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4589 · function

```
bool hlsl::DxilInst_QuadOp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4589–4589

```
4589 Возвращает true
```

<a id="sym-1906700"></a>

## hlsl::DxilInst_QuadOp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4590 · function

```
bool hlsl::DxilInst_QuadOp::isArgumentListValid() const
```

AST · строки 4590–4594

```
4591 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4592   Возвращает false
4593 Возвращает true
```

<a id="sym-1906701"></a>

## hlsl::DxilInst_QuadOp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4596 · function

```
bool hlsl::DxilInst_QuadOp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4596–4596

```
4596 Возвращает false
```

<a id="sym-1906702"></a>

## hlsl::DxilInst_QuadOp::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4603 · function

```
llvm::Value * hlsl::DxilInst_QuadOp::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4603–4603

```
4603 Возвращает Instr->getOperand(1)
```

<a id="sym-1906703"></a>

## hlsl::DxilInst_QuadOp::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4604 · function

```
void hlsl::DxilInst_QuadOp::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4604–4604

```
4604 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906704"></a>

## hlsl::DxilInst_QuadOp::get_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4605 · function

```
llvm::Value * hlsl::DxilInst_QuadOp::get_op() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4605–4605

```
4605 Возвращает Instr->getOperand(2)
```

<a id="sym-1906705"></a>

## hlsl::DxilInst_QuadOp::set_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4606 · function

```
void hlsl::DxilInst_QuadOp::set_op(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 4606–4606

```
4606 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906706"></a>

## hlsl::DxilInst_QuadOp::get_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4607 · function

```
int8_t hlsl::DxilInst_QuadOp::get_op_val() const
```

AST · строки 4607–4610

```
4608 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1906707"></a>

## hlsl::DxilInst_QuadOp::set_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4611 · function

```
void hlsl::DxilInst_QuadOp::set_op_val(int8_t val)
```

AST · строки 4611–4615

```
4612 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906708"></a>

## hlsl::DxilInst_BitcastI16toF16::DxilInst_BitcastI16toF16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4622 · function

```
hlsl::DxilInst_BitcastI16toF16::DxilInst_BitcastI16toF16(llvm::Instruction * pInstr)
```

AST · строки 4622–4622

```
4622 Инициализирует — : Instr(pInstr)
4622 Пустое тело функции.
```

<a id="sym-1906709"></a>

## hlsl::DxilInst_BitcastI16toF16::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4623 · function

```
hlsl::DxilInst_BitcastI16toF16::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BitcastI16toF16. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4623–4626

```
4624 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BitcastI16toF16)
```

<a id="sym-1906710"></a>

## hlsl::DxilInst_BitcastI16toF16::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4628 · function

```
bool hlsl::DxilInst_BitcastI16toF16::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4628–4628

```
4628 Возвращает true
```

<a id="sym-1906711"></a>

## hlsl::DxilInst_BitcastI16toF16::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4629 · function

```
bool hlsl::DxilInst_BitcastI16toF16::isArgumentListValid() const
```

AST · строки 4629–4633

```
4630 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4631   Возвращает false
4632 Возвращает true
```

<a id="sym-1906712"></a>

## hlsl::DxilInst_BitcastI16toF16::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4635 · function

```
bool hlsl::DxilInst_BitcastI16toF16::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4635–4635

```
4635 Возвращает false
```

<a id="sym-1906713"></a>

## hlsl::DxilInst_BitcastI16toF16::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4641 · function

```
llvm::Value * hlsl::DxilInst_BitcastI16toF16::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4641–4641

```
4641 Возвращает Instr->getOperand(1)
```

<a id="sym-1906714"></a>

## hlsl::DxilInst_BitcastI16toF16::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4642 · function

```
void hlsl::DxilInst_BitcastI16toF16::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4642–4642

```
4642 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906715"></a>

## hlsl::DxilInst_BitcastF16toI16::DxilInst_BitcastF16toI16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4649 · function

```
hlsl::DxilInst_BitcastF16toI16::DxilInst_BitcastF16toI16(llvm::Instruction * pInstr)
```

AST · строки 4649–4649

```
4649 Инициализирует — : Instr(pInstr)
4649 Пустое тело функции.
```

<a id="sym-1906716"></a>

## hlsl::DxilInst_BitcastF16toI16::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4650 · function

```
hlsl::DxilInst_BitcastF16toI16::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BitcastF16toI16. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4650–4653

```
4651 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BitcastF16toI16)
```

<a id="sym-1906717"></a>

## hlsl::DxilInst_BitcastF16toI16::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4655 · function

```
bool hlsl::DxilInst_BitcastF16toI16::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4655–4655

```
4655 Возвращает true
```

<a id="sym-1906718"></a>

## hlsl::DxilInst_BitcastF16toI16::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4656 · function

```
bool hlsl::DxilInst_BitcastF16toI16::isArgumentListValid() const
```

AST · строки 4656–4660

```
4657 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4658   Возвращает false
4659 Возвращает true
```

<a id="sym-1906719"></a>

## hlsl::DxilInst_BitcastF16toI16::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4662 · function

```
bool hlsl::DxilInst_BitcastF16toI16::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4662–4662

```
4662 Возвращает false
```

<a id="sym-1906720"></a>

## hlsl::DxilInst_BitcastF16toI16::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4668 · function

```
llvm::Value * hlsl::DxilInst_BitcastF16toI16::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4668–4668

```
4668 Возвращает Instr->getOperand(1)
```

<a id="sym-1906721"></a>

## hlsl::DxilInst_BitcastF16toI16::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4669 · function

```
void hlsl::DxilInst_BitcastF16toI16::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4669–4669

```
4669 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906722"></a>

## hlsl::DxilInst_BitcastI32toF32::DxilInst_BitcastI32toF32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4676 · function

```
hlsl::DxilInst_BitcastI32toF32::DxilInst_BitcastI32toF32(llvm::Instruction * pInstr)
```

AST · строки 4676–4676

```
4676 Инициализирует — : Instr(pInstr)
4676 Пустое тело функции.
```

<a id="sym-1906723"></a>

## hlsl::DxilInst_BitcastI32toF32::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4677 · function

```
hlsl::DxilInst_BitcastI32toF32::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BitcastI32toF32. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4677–4680

```
4678 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BitcastI32toF32)
```

<a id="sym-1906724"></a>

## hlsl::DxilInst_BitcastI32toF32::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4682 · function

```
bool hlsl::DxilInst_BitcastI32toF32::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4682–4682

```
4682 Возвращает true
```

<a id="sym-1906725"></a>

## hlsl::DxilInst_BitcastI32toF32::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4683 · function

```
bool hlsl::DxilInst_BitcastI32toF32::isArgumentListValid() const
```

AST · строки 4683–4687

```
4684 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4685   Возвращает false
4686 Возвращает true
```

<a id="sym-1906726"></a>

## hlsl::DxilInst_BitcastI32toF32::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4689 · function

```
bool hlsl::DxilInst_BitcastI32toF32::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4689–4689

```
4689 Возвращает false
```

<a id="sym-1906727"></a>

## hlsl::DxilInst_BitcastI32toF32::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4695 · function

```
llvm::Value * hlsl::DxilInst_BitcastI32toF32::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4695–4695

```
4695 Возвращает Instr->getOperand(1)
```

<a id="sym-1906728"></a>

## hlsl::DxilInst_BitcastI32toF32::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4696 · function

```
void hlsl::DxilInst_BitcastI32toF32::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4696–4696

```
4696 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906729"></a>

## hlsl::DxilInst_BitcastF32toI32::DxilInst_BitcastF32toI32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4703 · function

```
hlsl::DxilInst_BitcastF32toI32::DxilInst_BitcastF32toI32(llvm::Instruction * pInstr)
```

AST · строки 4703–4703

```
4703 Инициализирует — : Instr(pInstr)
4703 Пустое тело функции.
```

<a id="sym-1906730"></a>

## hlsl::DxilInst_BitcastF32toI32::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4704 · function

```
hlsl::DxilInst_BitcastF32toI32::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BitcastF32toI32. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4704–4707

```
4705 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BitcastF32toI32)
```

<a id="sym-1906731"></a>

## hlsl::DxilInst_BitcastF32toI32::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4709 · function

```
bool hlsl::DxilInst_BitcastF32toI32::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4709–4709

```
4709 Возвращает true
```

<a id="sym-1906732"></a>

## hlsl::DxilInst_BitcastF32toI32::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4710 · function

```
bool hlsl::DxilInst_BitcastF32toI32::isArgumentListValid() const
```

AST · строки 4710–4714

```
4711 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4712   Возвращает false
4713 Возвращает true
```

<a id="sym-1906733"></a>

## hlsl::DxilInst_BitcastF32toI32::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4716 · function

```
bool hlsl::DxilInst_BitcastF32toI32::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4716–4716

```
4716 Возвращает false
```

<a id="sym-1906734"></a>

## hlsl::DxilInst_BitcastF32toI32::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4722 · function

```
llvm::Value * hlsl::DxilInst_BitcastF32toI32::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4722–4722

```
4722 Возвращает Instr->getOperand(1)
```

<a id="sym-1906735"></a>

## hlsl::DxilInst_BitcastF32toI32::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4723 · function

```
void hlsl::DxilInst_BitcastF32toI32::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4723–4723

```
4723 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906736"></a>

## hlsl::DxilInst_BitcastI64toF64::DxilInst_BitcastI64toF64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4730 · function

```
hlsl::DxilInst_BitcastI64toF64::DxilInst_BitcastI64toF64(llvm::Instruction * pInstr)
```

AST · строки 4730–4730

```
4730 Инициализирует — : Instr(pInstr)
4730 Пустое тело функции.
```

<a id="sym-1906737"></a>

## hlsl::DxilInst_BitcastI64toF64::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4731 · function

```
hlsl::DxilInst_BitcastI64toF64::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BitcastI64toF64. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4731–4734

```
4732 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BitcastI64toF64)
```

<a id="sym-1906738"></a>

## hlsl::DxilInst_BitcastI64toF64::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4736 · function

```
bool hlsl::DxilInst_BitcastI64toF64::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4736–4736

```
4736 Возвращает true
```

<a id="sym-1906739"></a>

## hlsl::DxilInst_BitcastI64toF64::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4737 · function

```
bool hlsl::DxilInst_BitcastI64toF64::isArgumentListValid() const
```

AST · строки 4737–4741

```
4738 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4739   Возвращает false
4740 Возвращает true
```

<a id="sym-1906740"></a>

## hlsl::DxilInst_BitcastI64toF64::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4743 · function

```
bool hlsl::DxilInst_BitcastI64toF64::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4743–4743

```
4743 Возвращает false
```

<a id="sym-1906741"></a>

## hlsl::DxilInst_BitcastI64toF64::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4749 · function

```
llvm::Value * hlsl::DxilInst_BitcastI64toF64::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4749–4749

```
4749 Возвращает Instr->getOperand(1)
```

<a id="sym-1906742"></a>

## hlsl::DxilInst_BitcastI64toF64::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4750 · function

```
void hlsl::DxilInst_BitcastI64toF64::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4750–4750

```
4750 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906743"></a>

## hlsl::DxilInst_BitcastF64toI64::DxilInst_BitcastF64toI64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4757 · function

```
hlsl::DxilInst_BitcastF64toI64::DxilInst_BitcastF64toI64(llvm::Instruction * pInstr)
```

AST · строки 4757–4757

```
4757 Инициализирует — : Instr(pInstr)
4757 Пустое тело функции.
```

<a id="sym-1906744"></a>

## hlsl::DxilInst_BitcastF64toI64::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4758 · function

```
hlsl::DxilInst_BitcastF64toI64::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::BitcastF64toI64. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4758–4761

```
4759 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::BitcastF64toI64)
```

<a id="sym-1906745"></a>

## hlsl::DxilInst_BitcastF64toI64::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4763 · function

```
bool hlsl::DxilInst_BitcastF64toI64::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4763–4763

```
4763 Возвращает true
```

<a id="sym-1906746"></a>

## hlsl::DxilInst_BitcastF64toI64::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4764 · function

```
bool hlsl::DxilInst_BitcastF64toI64::isArgumentListValid() const
```

AST · строки 4764–4768

```
4765 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4766   Возвращает false
4767 Возвращает true
```

<a id="sym-1906747"></a>

## hlsl::DxilInst_BitcastF64toI64::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4770 · function

```
bool hlsl::DxilInst_BitcastF64toI64::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4770–4770

```
4770 Возвращает false
```

<a id="sym-1906748"></a>

## hlsl::DxilInst_BitcastF64toI64::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4776 · function

```
llvm::Value * hlsl::DxilInst_BitcastF64toI64::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4776–4776

```
4776 Возвращает Instr->getOperand(1)
```

<a id="sym-1906749"></a>

## hlsl::DxilInst_BitcastF64toI64::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4777 · function

```
void hlsl::DxilInst_BitcastF64toI64::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4777–4777

```
4777 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906750"></a>

## hlsl::DxilInst_LegacyF32ToF16::DxilInst_LegacyF32ToF16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4785 · function

```
hlsl::DxilInst_LegacyF32ToF16::DxilInst_LegacyF32ToF16(llvm::Instruction * pInstr)
```

AST · строки 4785–4785

```
4785 Инициализирует — : Instr(pInstr)
4785 Пустое тело функции.
```

<a id="sym-1906751"></a>

## hlsl::DxilInst_LegacyF32ToF16::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4786 · function

```
hlsl::DxilInst_LegacyF32ToF16::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::LegacyF32ToF16. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4786–4789

```
4787 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::LegacyF32ToF16)
```

<a id="sym-1906752"></a>

## hlsl::DxilInst_LegacyF32ToF16::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4791 · function

```
bool hlsl::DxilInst_LegacyF32ToF16::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4791–4791

```
4791 Возвращает true
```

<a id="sym-1906753"></a>

## hlsl::DxilInst_LegacyF32ToF16::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4792 · function

```
bool hlsl::DxilInst_LegacyF32ToF16::isArgumentListValid() const
```

AST · строки 4792–4796

```
4793 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4794   Возвращает false
4795 Возвращает true
```

<a id="sym-1906754"></a>

## hlsl::DxilInst_LegacyF32ToF16::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4798 · function

```
bool hlsl::DxilInst_LegacyF32ToF16::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4798–4798

```
4798 Возвращает false
```

<a id="sym-1906755"></a>

## hlsl::DxilInst_LegacyF32ToF16::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4804 · function

```
llvm::Value * hlsl::DxilInst_LegacyF32ToF16::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4804–4804

```
4804 Возвращает Instr->getOperand(1)
```

<a id="sym-1906756"></a>

## hlsl::DxilInst_LegacyF32ToF16::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4805 · function

```
void hlsl::DxilInst_LegacyF32ToF16::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4805–4805

```
4805 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906757"></a>

## hlsl::DxilInst_LegacyF16ToF32::DxilInst_LegacyF16ToF32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4813 · function

```
hlsl::DxilInst_LegacyF16ToF32::DxilInst_LegacyF16ToF32(llvm::Instruction * pInstr)
```

AST · строки 4813–4813

```
4813 Инициализирует — : Instr(pInstr)
4813 Пустое тело функции.
```

<a id="sym-1906758"></a>

## hlsl::DxilInst_LegacyF16ToF32::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4814 · function

```
hlsl::DxilInst_LegacyF16ToF32::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::LegacyF16ToF32. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4814–4817

```
4815 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::LegacyF16ToF32)
```

<a id="sym-1906759"></a>

## hlsl::DxilInst_LegacyF16ToF32::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4819 · function

```
bool hlsl::DxilInst_LegacyF16ToF32::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4819–4819

```
4819 Возвращает true
```

<a id="sym-1906760"></a>

## hlsl::DxilInst_LegacyF16ToF32::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4820 · function

```
bool hlsl::DxilInst_LegacyF16ToF32::isArgumentListValid() const
```

AST · строки 4820–4824

```
4821 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4822   Возвращает false
4823 Возвращает true
```

<a id="sym-1906761"></a>

## hlsl::DxilInst_LegacyF16ToF32::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4826 · function

```
bool hlsl::DxilInst_LegacyF16ToF32::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4826–4826

```
4826 Возвращает false
```

<a id="sym-1906762"></a>

## hlsl::DxilInst_LegacyF16ToF32::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4832 · function

```
llvm::Value * hlsl::DxilInst_LegacyF16ToF32::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4832–4832

```
4832 Возвращает Instr->getOperand(1)
```

<a id="sym-1906763"></a>

## hlsl::DxilInst_LegacyF16ToF32::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4833 · function

```
void hlsl::DxilInst_LegacyF16ToF32::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4833–4833

```
4833 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906764"></a>

## hlsl::DxilInst_LegacyDoubleToFloat::DxilInst_LegacyDoubleToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4840 · function

```
hlsl::DxilInst_LegacyDoubleToFloat::DxilInst_LegacyDoubleToFloat(llvm::Instruction * pInstr)
```

AST · строки 4840–4840

```
4840 Инициализирует — : Instr(pInstr)
4840 Пустое тело функции.
```

<a id="sym-1906765"></a>

## hlsl::DxilInst_LegacyDoubleToFloat::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4841 · function

```
hlsl::DxilInst_LegacyDoubleToFloat::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::LegacyDoubleToFloat. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4841–4844

```
4842 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::LegacyDoubleToFloat)
```

<a id="sym-1906766"></a>

## hlsl::DxilInst_LegacyDoubleToFloat::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4846 · function

```
bool hlsl::DxilInst_LegacyDoubleToFloat::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4846–4846

```
4846 Возвращает true
```

<a id="sym-1906767"></a>

## hlsl::DxilInst_LegacyDoubleToFloat::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4847 · function

```
bool hlsl::DxilInst_LegacyDoubleToFloat::isArgumentListValid() const
```

AST · строки 4847–4851

```
4848 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4849   Возвращает false
4850 Возвращает true
```

<a id="sym-1906768"></a>

## hlsl::DxilInst_LegacyDoubleToFloat::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4853 · function

```
bool hlsl::DxilInst_LegacyDoubleToFloat::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4853–4853

```
4853 Возвращает false
```

<a id="sym-1906769"></a>

## hlsl::DxilInst_LegacyDoubleToFloat::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4859 · function

```
llvm::Value * hlsl::DxilInst_LegacyDoubleToFloat::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4859–4859

```
4859 Возвращает Instr->getOperand(1)
```

<a id="sym-1906770"></a>

## hlsl::DxilInst_LegacyDoubleToFloat::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4860 · function

```
void hlsl::DxilInst_LegacyDoubleToFloat::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4860–4860

```
4860 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906771"></a>

## hlsl::DxilInst_LegacyDoubleToSInt32::DxilInst_LegacyDoubleToSInt32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4867 · function

```
hlsl::DxilInst_LegacyDoubleToSInt32::DxilInst_LegacyDoubleToSInt32(llvm::Instruction * pInstr)
```

AST · строки 4867–4867

```
4867 Инициализирует — : Instr(pInstr)
4867 Пустое тело функции.
```

<a id="sym-1906772"></a>

## hlsl::DxilInst_LegacyDoubleToSInt32::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4868 · function

```
hlsl::DxilInst_LegacyDoubleToSInt32::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::LegacyDoubleToSInt32. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4868–4871

```
4869 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::LegacyDoubleToSInt32)
```

<a id="sym-1906773"></a>

## hlsl::DxilInst_LegacyDoubleToSInt32::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4873 · function

```
bool hlsl::DxilInst_LegacyDoubleToSInt32::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4873–4873

```
4873 Возвращает true
```

<a id="sym-1906774"></a>

## hlsl::DxilInst_LegacyDoubleToSInt32::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4874 · function

```
bool hlsl::DxilInst_LegacyDoubleToSInt32::isArgumentListValid() const
```

AST · строки 4874–4878

```
4875 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4876   Возвращает false
4877 Возвращает true
```

<a id="sym-1906775"></a>

## hlsl::DxilInst_LegacyDoubleToSInt32::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4880 · function

```
bool hlsl::DxilInst_LegacyDoubleToSInt32::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4880–4880

```
4880 Возвращает false
```

<a id="sym-1906776"></a>

## hlsl::DxilInst_LegacyDoubleToSInt32::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4886 · function

```
llvm::Value * hlsl::DxilInst_LegacyDoubleToSInt32::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4886–4886

```
4886 Возвращает Instr->getOperand(1)
```

<a id="sym-1906777"></a>

## hlsl::DxilInst_LegacyDoubleToSInt32::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4887 · function

```
void hlsl::DxilInst_LegacyDoubleToSInt32::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4887–4887

```
4887 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906778"></a>

## hlsl::DxilInst_LegacyDoubleToUInt32::DxilInst_LegacyDoubleToUInt32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4894 · function

```
hlsl::DxilInst_LegacyDoubleToUInt32::DxilInst_LegacyDoubleToUInt32(llvm::Instruction * pInstr)
```

AST · строки 4894–4894

```
4894 Инициализирует — : Instr(pInstr)
4894 Пустое тело функции.
```

<a id="sym-1906779"></a>

## hlsl::DxilInst_LegacyDoubleToUInt32::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4895 · function

```
hlsl::DxilInst_LegacyDoubleToUInt32::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::LegacyDoubleToUInt32. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4895–4898

```
4896 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::LegacyDoubleToUInt32)
```

<a id="sym-1906780"></a>

## hlsl::DxilInst_LegacyDoubleToUInt32::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4900 · function

```
bool hlsl::DxilInst_LegacyDoubleToUInt32::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4900–4900

```
4900 Возвращает true
```

<a id="sym-1906781"></a>

## hlsl::DxilInst_LegacyDoubleToUInt32::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4901 · function

```
bool hlsl::DxilInst_LegacyDoubleToUInt32::isArgumentListValid() const
```

AST · строки 4901–4905

```
4902 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4903   Возвращает false
4904 Возвращает true
```

<a id="sym-1906782"></a>

## hlsl::DxilInst_LegacyDoubleToUInt32::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4907 · function

```
bool hlsl::DxilInst_LegacyDoubleToUInt32::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4907–4907

```
4907 Возвращает false
```

<a id="sym-1906783"></a>

## hlsl::DxilInst_LegacyDoubleToUInt32::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4913 · function

```
llvm::Value * hlsl::DxilInst_LegacyDoubleToUInt32::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4913–4913

```
4913 Возвращает Instr->getOperand(1)
```

<a id="sym-1906784"></a>

## hlsl::DxilInst_LegacyDoubleToUInt32::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4914 · function

```
void hlsl::DxilInst_LegacyDoubleToUInt32::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4914–4914

```
4914 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906785"></a>

## hlsl::DxilInst_WaveAllBitCount::DxilInst_WaveAllBitCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4921 · function

```
hlsl::DxilInst_WaveAllBitCount::DxilInst_WaveAllBitCount(llvm::Instruction * pInstr)
```

AST · строки 4921–4921

```
4921 Инициализирует — : Instr(pInstr)
4921 Пустое тело функции.
```

<a id="sym-1906786"></a>

## hlsl::DxilInst_WaveAllBitCount::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4922 · function

```
hlsl::DxilInst_WaveAllBitCount::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveAllBitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4922–4925

```
4923 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveAllBitCount)
```

<a id="sym-1906787"></a>

## hlsl::DxilInst_WaveAllBitCount::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4927 · function

```
bool hlsl::DxilInst_WaveAllBitCount::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4927–4927

```
4927 Возвращает true
```

<a id="sym-1906788"></a>

## hlsl::DxilInst_WaveAllBitCount::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4928 · function

```
bool hlsl::DxilInst_WaveAllBitCount::isArgumentListValid() const
```

AST · строки 4928–4932

```
4929 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4930   Возвращает false
4931 Возвращает true
```

<a id="sym-1906789"></a>

## hlsl::DxilInst_WaveAllBitCount::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4934 · function

```
bool hlsl::DxilInst_WaveAllBitCount::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4934–4934

```
4934 Возвращает false
```

<a id="sym-1906790"></a>

## hlsl::DxilInst_WaveAllBitCount::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4940 · function

```
llvm::Value * hlsl::DxilInst_WaveAllBitCount::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4940–4940

```
4940 Возвращает Instr->getOperand(1)
```

<a id="sym-1906791"></a>

## hlsl::DxilInst_WaveAllBitCount::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4941 · function

```
void hlsl::DxilInst_WaveAllBitCount::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4941–4941

```
4941 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906792"></a>

## hlsl::DxilInst_WavePrefixBitCount::DxilInst_WavePrefixBitCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4948 · function

```
hlsl::DxilInst_WavePrefixBitCount::DxilInst_WavePrefixBitCount(llvm::Instruction * pInstr)
```

AST · строки 4948–4948

```
4948 Инициализирует — : Instr(pInstr)
4948 Пустое тело функции.
```

<a id="sym-1906793"></a>

## hlsl::DxilInst_WavePrefixBitCount::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4949 · function

```
hlsl::DxilInst_WavePrefixBitCount::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WavePrefixBitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4949–4952

```
4950 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WavePrefixBitCount)
```

<a id="sym-1906794"></a>

## hlsl::DxilInst_WavePrefixBitCount::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4954 · function

```
bool hlsl::DxilInst_WavePrefixBitCount::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4954–4954

```
4954 Возвращает true
```

<a id="sym-1906795"></a>

## hlsl::DxilInst_WavePrefixBitCount::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4955 · function

```
bool hlsl::DxilInst_WavePrefixBitCount::isArgumentListValid() const
```

AST · строки 4955–4959

```
4956 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4957   Возвращает false
4958 Возвращает true
```

<a id="sym-1906796"></a>

## hlsl::DxilInst_WavePrefixBitCount::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4961 · function

```
bool hlsl::DxilInst_WavePrefixBitCount::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4961–4961

```
4961 Возвращает false
```

<a id="sym-1906797"></a>

## hlsl::DxilInst_WavePrefixBitCount::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4967 · function

```
llvm::Value * hlsl::DxilInst_WavePrefixBitCount::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4967–4967

```
4967 Возвращает Instr->getOperand(1)
```

<a id="sym-1906798"></a>

## hlsl::DxilInst_WavePrefixBitCount::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4968 · function

```
void hlsl::DxilInst_WavePrefixBitCount::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4968–4968

```
4968 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906799"></a>

## hlsl::DxilInst_AttributeAtVertex::DxilInst_AttributeAtVertex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4975 · function

```
hlsl::DxilInst_AttributeAtVertex::DxilInst_AttributeAtVertex(llvm::Instruction * pInstr)
```

AST · строки 4975–4975

```
4975 Инициализирует — : Instr(pInstr)
4975 Пустое тело функции.
```

<a id="sym-1906800"></a>

## hlsl::DxilInst_AttributeAtVertex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4976 · function

```
hlsl::DxilInst_AttributeAtVertex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::AttributeAtVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4976–4979

```
4977 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::AttributeAtVertex)
```

<a id="sym-1906801"></a>

## hlsl::DxilInst_AttributeAtVertex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4981 · function

```
bool hlsl::DxilInst_AttributeAtVertex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4981–4981

```
4981 Возвращает true
```

<a id="sym-1906802"></a>

## hlsl::DxilInst_AttributeAtVertex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4982 · function

```
bool hlsl::DxilInst_AttributeAtVertex::isArgumentListValid() const
```

AST · строки 4982–4986

```
4983 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
4984   Возвращает false
4985 Возвращает true
```

<a id="sym-1906803"></a>

## hlsl::DxilInst_AttributeAtVertex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4988 · function

```
bool hlsl::DxilInst_AttributeAtVertex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4988–4988

```
4988 Возвращает false
```

<a id="sym-1906804"></a>

## hlsl::DxilInst_AttributeAtVertex::get_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4997 · function

```
llvm::Value * hlsl::DxilInst_AttributeAtVertex::get_inputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4997–4997

```
4997 Возвращает Instr->getOperand(1)
```

<a id="sym-1906805"></a>

## hlsl::DxilInst_AttributeAtVertex::set_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4998 · function

```
void hlsl::DxilInst_AttributeAtVertex::set_inputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 4998–4998

```
4998 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906806"></a>

## hlsl::DxilInst_AttributeAtVertex::get_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 4999 · function

```
llvm::Value * hlsl::DxilInst_AttributeAtVertex::get_inputRowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4999–4999

```
4999 Возвращает Instr->getOperand(2)
```

<a id="sym-1906807"></a>

## hlsl::DxilInst_AttributeAtVertex::set_inputRowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5000 · function

```
void hlsl::DxilInst_AttributeAtVertex::set_inputRowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5000–5000

```
5000 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906808"></a>

## hlsl::DxilInst_AttributeAtVertex::get_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5001 · function

```
llvm::Value * hlsl::DxilInst_AttributeAtVertex::get_inputColIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5001–5001

```
5001 Возвращает Instr->getOperand(3)
```

<a id="sym-1906809"></a>

## hlsl::DxilInst_AttributeAtVertex::set_inputColIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5002 · function

```
void hlsl::DxilInst_AttributeAtVertex::set_inputColIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5002–5002

```
5002 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906810"></a>

## hlsl::DxilInst_AttributeAtVertex::get_VertexID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5003 · function

```
llvm::Value * hlsl::DxilInst_AttributeAtVertex::get_VertexID() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5003–5003

```
5003 Возвращает Instr->getOperand(4)
```

<a id="sym-1906811"></a>

## hlsl::DxilInst_AttributeAtVertex::set_VertexID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5004 · function

```
void hlsl::DxilInst_AttributeAtVertex::set_VertexID(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 5004–5004

```
5004 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906812"></a>

## hlsl::DxilInst_ViewID::DxilInst_ViewID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5011 · function

```
hlsl::DxilInst_ViewID::DxilInst_ViewID(llvm::Instruction * pInstr)
```

AST · строки 5011–5011

```
5011 Инициализирует — : Instr(pInstr)
5011 Пустое тело функции.
```

<a id="sym-1906813"></a>

## hlsl::DxilInst_ViewID::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5012 · function

```
hlsl::DxilInst_ViewID::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::ViewID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5012–5014

```
5013 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::ViewID)
```

<a id="sym-1906814"></a>

## hlsl::DxilInst_ViewID::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5016 · function

```
bool hlsl::DxilInst_ViewID::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5016–5016

```
5016 Возвращает true
```

<a id="sym-1906815"></a>

## hlsl::DxilInst_ViewID::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5017 · function

```
bool hlsl::DxilInst_ViewID::isArgumentListValid() const
```

AST · строки 5017–5021

```
5018 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5019   Возвращает false
5020 Возвращает true
```

<a id="sym-1906816"></a>

## hlsl::DxilInst_ViewID::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5023 · function

```
bool hlsl::DxilInst_ViewID::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5023–5023

```
5023 Возвращает false
```

<a id="sym-1906817"></a>

## hlsl::DxilInst_RawBufferLoad::DxilInst_RawBufferLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5030 · function

```
hlsl::DxilInst_RawBufferLoad::DxilInst_RawBufferLoad(llvm::Instruction * pInstr)
```

AST · строки 5030–5030

```
5030 Инициализирует — : Instr(pInstr)
5030 Пустое тело функции.
```

<a id="sym-1906818"></a>

## hlsl::DxilInst_RawBufferLoad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5031 · function

```
hlsl::DxilInst_RawBufferLoad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RawBufferLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5031–5034

```
5032 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RawBufferLoad)
```

<a id="sym-1906819"></a>

## hlsl::DxilInst_RawBufferLoad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5036 · function

```
bool hlsl::DxilInst_RawBufferLoad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5036–5036

```
5036 Возвращает true
```

<a id="sym-1906820"></a>

## hlsl::DxilInst_RawBufferLoad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5037 · function

```
bool hlsl::DxilInst_RawBufferLoad::isArgumentListValid() const
```

AST · строки 5037–5041

```
5038 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5039   Возвращает false
5040 Возвращает true
```

<a id="sym-1906821"></a>

## hlsl::DxilInst_RawBufferLoad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5043 · function

```
bool hlsl::DxilInst_RawBufferLoad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5043–5043

```
5043 Возвращает false
```

<a id="sym-1906822"></a>

## hlsl::DxilInst_RawBufferLoad::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5053 · function

```
llvm::Value * hlsl::DxilInst_RawBufferLoad::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5053–5053

```
5053 Возвращает Instr->getOperand(1)
```

<a id="sym-1906823"></a>

## hlsl::DxilInst_RawBufferLoad::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5054 · function

```
void hlsl::DxilInst_RawBufferLoad::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5054–5054

```
5054 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906824"></a>

## hlsl::DxilInst_RawBufferLoad::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5055 · function

```
llvm::Value * hlsl::DxilInst_RawBufferLoad::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5055–5055

```
5055 Возвращает Instr->getOperand(2)
```

<a id="sym-1906825"></a>

## hlsl::DxilInst_RawBufferLoad::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5056 · function

```
void hlsl::DxilInst_RawBufferLoad::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5056–5056

```
5056 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906826"></a>

## hlsl::DxilInst_RawBufferLoad::get_elementOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5057 · function

```
llvm::Value * hlsl::DxilInst_RawBufferLoad::get_elementOffset() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5057–5057

```
5057 Возвращает Instr->getOperand(3)
```

<a id="sym-1906827"></a>

## hlsl::DxilInst_RawBufferLoad::set_elementOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5058 · function

```
void hlsl::DxilInst_RawBufferLoad::set_elementOffset(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5058–5058

```
5058 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906828"></a>

## hlsl::DxilInst_RawBufferLoad::get_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5059 · function

```
llvm::Value * hlsl::DxilInst_RawBufferLoad::get_mask() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5059–5059

```
5059 Возвращает Instr->getOperand(4)
```

<a id="sym-1906829"></a>

## hlsl::DxilInst_RawBufferLoad::set_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5060 · function

```
void hlsl::DxilInst_RawBufferLoad::set_mask(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 5060–5060

```
5060 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906830"></a>

## hlsl::DxilInst_RawBufferLoad::get_mask_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5061 · function

```
int8_t hlsl::DxilInst_RawBufferLoad::get_mask_val() const
```

AST · строки 5061–5064

```
5062 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(4)) ->getZExtValue())
```

<a id="sym-1906831"></a>

## hlsl::DxilInst_RawBufferLoad::set_mask_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5065 · function

```
void hlsl::DxilInst_RawBufferLoad::set_mask_val(int8_t val)
```

AST · строки 5065–5069

```
5066 Вызывает Instr->setOperand(4, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906832"></a>

## hlsl::DxilInst_RawBufferLoad::get_alignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5070 · function

```
llvm::Value * hlsl::DxilInst_RawBufferLoad::get_alignment() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5070–5070

```
5070 Возвращает Instr->getOperand(5)
```

<a id="sym-1906833"></a>

## hlsl::DxilInst_RawBufferLoad::set_alignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5071 · function

```
void hlsl::DxilInst_RawBufferLoad::set_alignment(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 5071–5071

```
5071 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906834"></a>

## hlsl::DxilInst_RawBufferLoad::get_alignment_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5072 · function

```
int32_t hlsl::DxilInst_RawBufferLoad::get_alignment_val() const
```

AST · строки 5072–5075

```
5073 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(5)) ->getZExtValue())
```

<a id="sym-1906835"></a>

## hlsl::DxilInst_RawBufferLoad::set_alignment_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5076 · function

```
void hlsl::DxilInst_RawBufferLoad::set_alignment_val(int32_t val)
```

AST · строки 5076–5080

```
5077 Вызывает Instr->setOperand(5, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1906836"></a>

## hlsl::DxilInst_RawBufferStore::DxilInst_RawBufferStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5087 · function

```
hlsl::DxilInst_RawBufferStore::DxilInst_RawBufferStore(llvm::Instruction * pInstr)
```

AST · строки 5087–5087

```
5087 Инициализирует — : Instr(pInstr)
5087 Пустое тело функции.
```

<a id="sym-1906837"></a>

## hlsl::DxilInst_RawBufferStore::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5088 · function

```
hlsl::DxilInst_RawBufferStore::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RawBufferStore. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5088–5091

```
5089 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RawBufferStore)
```

<a id="sym-1906838"></a>

## hlsl::DxilInst_RawBufferStore::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5093 · function

```
bool hlsl::DxilInst_RawBufferStore::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5093–5093

```
5093 Возвращает true
```

<a id="sym-1906839"></a>

## hlsl::DxilInst_RawBufferStore::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5094 · function

```
bool hlsl::DxilInst_RawBufferStore::isArgumentListValid() const
```

AST · строки 5094–5098

```
5095 Если (10 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5096   Возвращает false
5097 Возвращает true
```

<a id="sym-1906840"></a>

## hlsl::DxilInst_RawBufferStore::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5100 · function

```
bool hlsl::DxilInst_RawBufferStore::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5100–5100

```
5100 Возвращает false
```

<a id="sym-1906841"></a>

## hlsl::DxilInst_RawBufferStore::get_uav

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5114 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_uav() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5114–5114

```
5114 Возвращает Instr->getOperand(1)
```

<a id="sym-1906842"></a>

## hlsl::DxilInst_RawBufferStore::set_uav

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5115 · function

```
void hlsl::DxilInst_RawBufferStore::set_uav(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5115–5115

```
5115 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906843"></a>

## hlsl::DxilInst_RawBufferStore::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5116 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5116–5116

```
5116 Возвращает Instr->getOperand(2)
```

<a id="sym-1906844"></a>

## hlsl::DxilInst_RawBufferStore::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5117 · function

```
void hlsl::DxilInst_RawBufferStore::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5117–5117

```
5117 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906845"></a>

## hlsl::DxilInst_RawBufferStore::get_elementOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5118 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_elementOffset() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5118–5118

```
5118 Возвращает Instr->getOperand(3)
```

<a id="sym-1906846"></a>

## hlsl::DxilInst_RawBufferStore::set_elementOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5119 · function

```
void hlsl::DxilInst_RawBufferStore::set_elementOffset(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5119–5119

```
5119 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906847"></a>

## hlsl::DxilInst_RawBufferStore::get_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5120 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_value0() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5120–5120

```
5120 Возвращает Instr->getOperand(4)
```

<a id="sym-1906848"></a>

## hlsl::DxilInst_RawBufferStore::set_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5121 · function

```
void hlsl::DxilInst_RawBufferStore::set_value0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 5121–5121

```
5121 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906849"></a>

## hlsl::DxilInst_RawBufferStore::get_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5122 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_value1() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5122–5122

```
5122 Возвращает Instr->getOperand(5)
```

<a id="sym-1906850"></a>

## hlsl::DxilInst_RawBufferStore::set_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5123 · function

```
void hlsl::DxilInst_RawBufferStore::set_value1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 5123–5123

```
5123 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906851"></a>

## hlsl::DxilInst_RawBufferStore::get_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5124 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_value2() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5124–5124

```
5124 Возвращает Instr->getOperand(6)
```

<a id="sym-1906852"></a>

## hlsl::DxilInst_RawBufferStore::set_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5125 · function

```
void hlsl::DxilInst_RawBufferStore::set_value2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 5125–5125

```
5125 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906853"></a>

## hlsl::DxilInst_RawBufferStore::get_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5126 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_value3() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5126–5126

```
5126 Возвращает Instr->getOperand(7)
```

<a id="sym-1906854"></a>

## hlsl::DxilInst_RawBufferStore::set_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5127 · function

```
void hlsl::DxilInst_RawBufferStore::set_value3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 5127–5127

```
5127 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906855"></a>

## hlsl::DxilInst_RawBufferStore::get_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5128 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_mask() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5128–5128

```
5128 Возвращает Instr->getOperand(8)
```

<a id="sym-1906856"></a>

## hlsl::DxilInst_RawBufferStore::set_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5129 · function

```
void hlsl::DxilInst_RawBufferStore::set_mask(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 5129–5129

```
5129 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906857"></a>

## hlsl::DxilInst_RawBufferStore::get_mask_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5130 · function

```
int8_t hlsl::DxilInst_RawBufferStore::get_mask_val() const
```

AST · строки 5130–5133

```
5131 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(8)) ->getZExtValue())
```

<a id="sym-1906858"></a>

## hlsl::DxilInst_RawBufferStore::set_mask_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5134 · function

```
void hlsl::DxilInst_RawBufferStore::set_mask_val(int8_t val)
```

AST · строки 5134–5138

```
5135 Вызывает Instr->setOperand(8, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1906859"></a>

## hlsl::DxilInst_RawBufferStore::get_alignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5139 · function

```
llvm::Value * hlsl::DxilInst_RawBufferStore::get_alignment() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5139–5139

```
5139 Возвращает Instr->getOperand(9)
```

<a id="sym-1906860"></a>

## hlsl::DxilInst_RawBufferStore::set_alignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5140 · function

```
void hlsl::DxilInst_RawBufferStore::set_alignment(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 5140–5140

```
5140 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906861"></a>

## hlsl::DxilInst_RawBufferStore::get_alignment_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5141 · function

```
int32_t hlsl::DxilInst_RawBufferStore::get_alignment_val() const
```

AST · строки 5141–5144

```
5142 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(9)) ->getZExtValue())
```

<a id="sym-1906862"></a>

## hlsl::DxilInst_RawBufferStore::set_alignment_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5145 · function

```
void hlsl::DxilInst_RawBufferStore::set_alignment_val(int32_t val)
```

AST · строки 5145–5149

```
5146 Вызывает Instr->setOperand(9, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1906863"></a>

## hlsl::DxilInst_InstanceID::DxilInst_InstanceID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5157 · function

```
hlsl::DxilInst_InstanceID::DxilInst_InstanceID(llvm::Instruction * pInstr)
```

AST · строки 5157–5157

```
5157 Инициализирует — : Instr(pInstr)
5157 Пустое тело функции.
```

<a id="sym-1906864"></a>

## hlsl::DxilInst_InstanceID::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5158 · function

```
hlsl::DxilInst_InstanceID::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5158–5160

```
5159 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::InstanceID)
```

<a id="sym-1906865"></a>

## hlsl::DxilInst_InstanceID::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5162 · function

```
bool hlsl::DxilInst_InstanceID::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5162–5162

```
5162 Возвращает true
```

<a id="sym-1906866"></a>

## hlsl::DxilInst_InstanceID::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5163 · function

```
bool hlsl::DxilInst_InstanceID::isArgumentListValid() const
```

AST · строки 5163–5167

```
5164 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5165   Возвращает false
5166 Возвращает true
```

<a id="sym-1906867"></a>

## hlsl::DxilInst_InstanceID::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5169 · function

```
bool hlsl::DxilInst_InstanceID::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5169–5169

```
5169 Возвращает false
```

<a id="sym-1906868"></a>

## hlsl::DxilInst_InstanceIndex::DxilInst_InstanceIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5177 · function

```
hlsl::DxilInst_InstanceIndex::DxilInst_InstanceIndex(llvm::Instruction * pInstr)
```

AST · строки 5177–5177

```
5177 Инициализирует — : Instr(pInstr)
5177 Пустое тело функции.
```

<a id="sym-1906869"></a>

## hlsl::DxilInst_InstanceIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5178 · function

```
hlsl::DxilInst_InstanceIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::InstanceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5178–5181

```
5179 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::InstanceIndex)
```

<a id="sym-1906870"></a>

## hlsl::DxilInst_InstanceIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5183 · function

```
bool hlsl::DxilInst_InstanceIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5183–5183

```
5183 Возвращает true
```

<a id="sym-1906871"></a>

## hlsl::DxilInst_InstanceIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5184 · function

```
bool hlsl::DxilInst_InstanceIndex::isArgumentListValid() const
```

AST · строки 5184–5188

```
5185 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5186   Возвращает false
5187 Возвращает true
```

<a id="sym-1906872"></a>

## hlsl::DxilInst_InstanceIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5190 · function

```
bool hlsl::DxilInst_InstanceIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5190–5190

```
5190 Возвращает false
```

<a id="sym-1906873"></a>

## hlsl::DxilInst_HitKind::DxilInst_HitKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5200 · function

```
hlsl::DxilInst_HitKind::DxilInst_HitKind(llvm::Instruction * pInstr)
```

AST · строки 5200–5200

```
5200 Инициализирует — : Instr(pInstr)
5200 Пустое тело функции.
```

<a id="sym-1906874"></a>

## hlsl::DxilInst_HitKind::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5201 · function

```
hlsl::DxilInst_HitKind::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::HitKind. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5201–5203

```
5202 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::HitKind)
```

<a id="sym-1906875"></a>

## hlsl::DxilInst_HitKind::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5205 · function

```
bool hlsl::DxilInst_HitKind::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5205–5205

```
5205 Возвращает true
```

<a id="sym-1906876"></a>

## hlsl::DxilInst_HitKind::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5206 · function

```
bool hlsl::DxilInst_HitKind::isArgumentListValid() const
```

AST · строки 5206–5210

```
5207 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5208   Возвращает false
5209 Возвращает true
```

<a id="sym-1906877"></a>

## hlsl::DxilInst_HitKind::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5212 · function

```
bool hlsl::DxilInst_HitKind::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5212–5212

```
5212 Возвращает false
```

<a id="sym-1906878"></a>

## hlsl::DxilInst_RayFlags::DxilInst_RayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5219 · function

```
hlsl::DxilInst_RayFlags::DxilInst_RayFlags(llvm::Instruction * pInstr)
```

AST · строки 5219–5219

```
5219 Инициализирует — : Instr(pInstr)
5219 Пустое тело функции.
```

<a id="sym-1906879"></a>

## hlsl::DxilInst_RayFlags::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5220 · function

```
hlsl::DxilInst_RayFlags::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RayFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5220–5222

```
5221 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RayFlags)
```

<a id="sym-1906880"></a>

## hlsl::DxilInst_RayFlags::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5224 · function

```
bool hlsl::DxilInst_RayFlags::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5224–5224

```
5224 Возвращает true
```

<a id="sym-1906881"></a>

## hlsl::DxilInst_RayFlags::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5225 · function

```
bool hlsl::DxilInst_RayFlags::isArgumentListValid() const
```

AST · строки 5225–5229

```
5226 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5227   Возвращает false
5228 Возвращает true
```

<a id="sym-1906882"></a>

## hlsl::DxilInst_RayFlags::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5231 · function

```
bool hlsl::DxilInst_RayFlags::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5231–5231

```
5231 Возвращает false
```

<a id="sym-1906883"></a>

## hlsl::DxilInst_DispatchRaysIndex::DxilInst_DispatchRaysIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5238 · function

```
hlsl::DxilInst_DispatchRaysIndex::DxilInst_DispatchRaysIndex(llvm::Instruction * pInstr)
```

AST · строки 5238–5238

```
5238 Инициализирует — : Instr(pInstr)
5238 Пустое тело функции.
```

<a id="sym-1906884"></a>

## hlsl::DxilInst_DispatchRaysIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5239 · function

```
hlsl::DxilInst_DispatchRaysIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::DispatchRaysIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5239–5242

```
5240 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::DispatchRaysIndex)
```

<a id="sym-1906885"></a>

## hlsl::DxilInst_DispatchRaysIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5244 · function

```
bool hlsl::DxilInst_DispatchRaysIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5244–5244

```
5244 Возвращает true
```

<a id="sym-1906886"></a>

## hlsl::DxilInst_DispatchRaysIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5245 · function

```
bool hlsl::DxilInst_DispatchRaysIndex::isArgumentListValid() const
```

AST · строки 5245–5249

```
5246 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5247   Возвращает false
5248 Возвращает true
```

<a id="sym-1906887"></a>

## hlsl::DxilInst_DispatchRaysIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5251 · function

```
bool hlsl::DxilInst_DispatchRaysIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5251–5251

```
5251 Возвращает false
```

<a id="sym-1906888"></a>

## hlsl::DxilInst_DispatchRaysIndex::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5257 · function

```
llvm::Value * hlsl::DxilInst_DispatchRaysIndex::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5257–5257

```
5257 Возвращает Instr->getOperand(1)
```

<a id="sym-1906889"></a>

## hlsl::DxilInst_DispatchRaysIndex::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5258 · function

```
void hlsl::DxilInst_DispatchRaysIndex::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5258–5258

```
5258 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906890"></a>

## hlsl::DxilInst_DispatchRaysDimensions::DxilInst_DispatchRaysDimensions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5267 · function

```
hlsl::DxilInst_DispatchRaysDimensions::DxilInst_DispatchRaysDimensions(llvm::Instruction * pInstr)
```

AST · строки 5267–5267

```
5267 Инициализирует — : Instr(pInstr)
5267 Пустое тело функции.
```

<a id="sym-1906891"></a>

## hlsl::DxilInst_DispatchRaysDimensions::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5268 · function

```
hlsl::DxilInst_DispatchRaysDimensions::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::DispatchRaysDimensions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5268–5271

```
5269 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::DispatchRaysDimensions)
```

<a id="sym-1906892"></a>

## hlsl::DxilInst_DispatchRaysDimensions::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5273 · function

```
bool hlsl::DxilInst_DispatchRaysDimensions::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5273–5273

```
5273 Возвращает true
```

<a id="sym-1906893"></a>

## hlsl::DxilInst_DispatchRaysDimensions::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5274 · function

```
bool hlsl::DxilInst_DispatchRaysDimensions::isArgumentListValid() const
```

AST · строки 5274–5278

```
5275 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5276   Возвращает false
5277 Возвращает true
```

<a id="sym-1906894"></a>

## hlsl::DxilInst_DispatchRaysDimensions::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5280 · function

```
bool hlsl::DxilInst_DispatchRaysDimensions::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5280–5280

```
5280 Возвращает false
```

<a id="sym-1906895"></a>

## hlsl::DxilInst_DispatchRaysDimensions::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5286 · function

```
llvm::Value * hlsl::DxilInst_DispatchRaysDimensions::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5286–5286

```
5286 Возвращает Instr->getOperand(1)
```

<a id="sym-1906896"></a>

## hlsl::DxilInst_DispatchRaysDimensions::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5287 · function

```
void hlsl::DxilInst_DispatchRaysDimensions::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5287–5287

```
5287 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906897"></a>

## hlsl::DxilInst_WorldRayOrigin::DxilInst_WorldRayOrigin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5294 · function

```
hlsl::DxilInst_WorldRayOrigin::DxilInst_WorldRayOrigin(llvm::Instruction * pInstr)
```

AST · строки 5294–5294

```
5294 Инициализирует — : Instr(pInstr)
5294 Пустое тело функции.
```

<a id="sym-1906898"></a>

## hlsl::DxilInst_WorldRayOrigin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5295 · function

```
hlsl::DxilInst_WorldRayOrigin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WorldRayOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5295–5298

```
5296 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WorldRayOrigin)
```

<a id="sym-1906899"></a>

## hlsl::DxilInst_WorldRayOrigin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5300 · function

```
bool hlsl::DxilInst_WorldRayOrigin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5300–5300

```
5300 Возвращает true
```

<a id="sym-1906900"></a>

## hlsl::DxilInst_WorldRayOrigin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5301 · function

```
bool hlsl::DxilInst_WorldRayOrigin::isArgumentListValid() const
```

AST · строки 5301–5305

```
5302 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5303   Возвращает false
5304 Возвращает true
```

<a id="sym-1906901"></a>

## hlsl::DxilInst_WorldRayOrigin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5307 · function

```
bool hlsl::DxilInst_WorldRayOrigin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5307–5307

```
5307 Возвращает false
```

<a id="sym-1906902"></a>

## hlsl::DxilInst_WorldRayOrigin::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5313 · function

```
llvm::Value * hlsl::DxilInst_WorldRayOrigin::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5313–5313

```
5313 Возвращает Instr->getOperand(1)
```

<a id="sym-1906903"></a>

## hlsl::DxilInst_WorldRayOrigin::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5314 · function

```
void hlsl::DxilInst_WorldRayOrigin::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5314–5314

```
5314 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906904"></a>

## hlsl::DxilInst_WorldRayDirection::DxilInst_WorldRayDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5321 · function

```
hlsl::DxilInst_WorldRayDirection::DxilInst_WorldRayDirection(llvm::Instruction * pInstr)
```

AST · строки 5321–5321

```
5321 Инициализирует — : Instr(pInstr)
5321 Пустое тело функции.
```

<a id="sym-1906905"></a>

## hlsl::DxilInst_WorldRayDirection::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5322 · function

```
hlsl::DxilInst_WorldRayDirection::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WorldRayDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5322–5325

```
5323 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WorldRayDirection)
```

<a id="sym-1906906"></a>

## hlsl::DxilInst_WorldRayDirection::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5327 · function

```
bool hlsl::DxilInst_WorldRayDirection::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5327–5327

```
5327 Возвращает true
```

<a id="sym-1906907"></a>

## hlsl::DxilInst_WorldRayDirection::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5328 · function

```
bool hlsl::DxilInst_WorldRayDirection::isArgumentListValid() const
```

AST · строки 5328–5332

```
5329 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5330   Возвращает false
5331 Возвращает true
```

<a id="sym-1906908"></a>

## hlsl::DxilInst_WorldRayDirection::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5334 · function

```
bool hlsl::DxilInst_WorldRayDirection::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5334–5334

```
5334 Возвращает false
```

<a id="sym-1906909"></a>

## hlsl::DxilInst_WorldRayDirection::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5340 · function

```
llvm::Value * hlsl::DxilInst_WorldRayDirection::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5340–5340

```
5340 Возвращает Instr->getOperand(1)
```

<a id="sym-1906910"></a>

## hlsl::DxilInst_WorldRayDirection::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5341 · function

```
void hlsl::DxilInst_WorldRayDirection::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5341–5341

```
5341 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906911"></a>

## hlsl::DxilInst_ObjectRayOrigin::DxilInst_ObjectRayOrigin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5348 · function

```
hlsl::DxilInst_ObjectRayOrigin::DxilInst_ObjectRayOrigin(llvm::Instruction * pInstr)
```

AST · строки 5348–5348

```
5348 Инициализирует — : Instr(pInstr)
5348 Пустое тело функции.
```

<a id="sym-1906912"></a>

## hlsl::DxilInst_ObjectRayOrigin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5349 · function

```
hlsl::DxilInst_ObjectRayOrigin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::ObjectRayOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5349–5352

```
5350 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::ObjectRayOrigin)
```

<a id="sym-1906913"></a>

## hlsl::DxilInst_ObjectRayOrigin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5354 · function

```
bool hlsl::DxilInst_ObjectRayOrigin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5354–5354

```
5354 Возвращает true
```

<a id="sym-1906914"></a>

## hlsl::DxilInst_ObjectRayOrigin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5355 · function

```
bool hlsl::DxilInst_ObjectRayOrigin::isArgumentListValid() const
```

AST · строки 5355–5359

```
5356 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5357   Возвращает false
5358 Возвращает true
```

<a id="sym-1906915"></a>

## hlsl::DxilInst_ObjectRayOrigin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5361 · function

```
bool hlsl::DxilInst_ObjectRayOrigin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5361–5361

```
5361 Возвращает false
```

<a id="sym-1906916"></a>

## hlsl::DxilInst_ObjectRayOrigin::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5367 · function

```
llvm::Value * hlsl::DxilInst_ObjectRayOrigin::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5367–5367

```
5367 Возвращает Instr->getOperand(1)
```

<a id="sym-1906917"></a>

## hlsl::DxilInst_ObjectRayOrigin::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5368 · function

```
void hlsl::DxilInst_ObjectRayOrigin::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5368–5368

```
5368 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906918"></a>

## hlsl::DxilInst_ObjectRayDirection::DxilInst_ObjectRayDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5375 · function

```
hlsl::DxilInst_ObjectRayDirection::DxilInst_ObjectRayDirection(llvm::Instruction * pInstr)
```

AST · строки 5375–5375

```
5375 Инициализирует — : Instr(pInstr)
5375 Пустое тело функции.
```

<a id="sym-1906919"></a>

## hlsl::DxilInst_ObjectRayDirection::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5376 · function

```
hlsl::DxilInst_ObjectRayDirection::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::ObjectRayDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5376–5379

```
5377 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::ObjectRayDirection)
```

<a id="sym-1906920"></a>

## hlsl::DxilInst_ObjectRayDirection::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5381 · function

```
bool hlsl::DxilInst_ObjectRayDirection::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5381–5381

```
5381 Возвращает true
```

<a id="sym-1906921"></a>

## hlsl::DxilInst_ObjectRayDirection::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5382 · function

```
bool hlsl::DxilInst_ObjectRayDirection::isArgumentListValid() const
```

AST · строки 5382–5386

```
5383 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5384   Возвращает false
5385 Возвращает true
```

<a id="sym-1906922"></a>

## hlsl::DxilInst_ObjectRayDirection::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5388 · function

```
bool hlsl::DxilInst_ObjectRayDirection::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5388–5388

```
5388 Возвращает false
```

<a id="sym-1906923"></a>

## hlsl::DxilInst_ObjectRayDirection::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5394 · function

```
llvm::Value * hlsl::DxilInst_ObjectRayDirection::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5394–5394

```
5394 Возвращает Instr->getOperand(1)
```

<a id="sym-1906924"></a>

## hlsl::DxilInst_ObjectRayDirection::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5395 · function

```
void hlsl::DxilInst_ObjectRayDirection::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5395–5395

```
5395 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906925"></a>

## hlsl::DxilInst_ObjectToWorld::DxilInst_ObjectToWorld

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5402 · function

```
hlsl::DxilInst_ObjectToWorld::DxilInst_ObjectToWorld(llvm::Instruction * pInstr)
```

AST · строки 5402–5402

```
5402 Инициализирует — : Instr(pInstr)
5402 Пустое тело функции.
```

<a id="sym-1906926"></a>

## hlsl::DxilInst_ObjectToWorld::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5403 · function

```
hlsl::DxilInst_ObjectToWorld::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::ObjectToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5403–5406

```
5404 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::ObjectToWorld)
```

<a id="sym-1906927"></a>

## hlsl::DxilInst_ObjectToWorld::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5408 · function

```
bool hlsl::DxilInst_ObjectToWorld::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5408–5408

```
5408 Возвращает true
```

<a id="sym-1906928"></a>

## hlsl::DxilInst_ObjectToWorld::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5409 · function

```
bool hlsl::DxilInst_ObjectToWorld::isArgumentListValid() const
```

AST · строки 5409–5413

```
5410 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5411   Возвращает false
5412 Возвращает true
```

<a id="sym-1906929"></a>

## hlsl::DxilInst_ObjectToWorld::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5415 · function

```
bool hlsl::DxilInst_ObjectToWorld::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5415–5415

```
5415 Возвращает false
```

<a id="sym-1906930"></a>

## hlsl::DxilInst_ObjectToWorld::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5422 · function

```
llvm::Value * hlsl::DxilInst_ObjectToWorld::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5422–5422

```
5422 Возвращает Instr->getOperand(1)
```

<a id="sym-1906931"></a>

## hlsl::DxilInst_ObjectToWorld::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5423 · function

```
void hlsl::DxilInst_ObjectToWorld::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5423–5423

```
5423 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906932"></a>

## hlsl::DxilInst_ObjectToWorld::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5424 · function

```
llvm::Value * hlsl::DxilInst_ObjectToWorld::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5424–5424

```
5424 Возвращает Instr->getOperand(2)
```

<a id="sym-1906933"></a>

## hlsl::DxilInst_ObjectToWorld::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5425 · function

```
void hlsl::DxilInst_ObjectToWorld::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5425–5425

```
5425 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906934"></a>

## hlsl::DxilInst_WorldToObject::DxilInst_WorldToObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5432 · function

```
hlsl::DxilInst_WorldToObject::DxilInst_WorldToObject(llvm::Instruction * pInstr)
```

AST · строки 5432–5432

```
5432 Инициализирует — : Instr(pInstr)
5432 Пустое тело функции.
```

<a id="sym-1906935"></a>

## hlsl::DxilInst_WorldToObject::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5433 · function

```
hlsl::DxilInst_WorldToObject::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WorldToObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5433–5436

```
5434 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WorldToObject)
```

<a id="sym-1906936"></a>

## hlsl::DxilInst_WorldToObject::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5438 · function

```
bool hlsl::DxilInst_WorldToObject::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5438–5438

```
5438 Возвращает true
```

<a id="sym-1906937"></a>

## hlsl::DxilInst_WorldToObject::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5439 · function

```
bool hlsl::DxilInst_WorldToObject::isArgumentListValid() const
```

AST · строки 5439–5443

```
5440 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5441   Возвращает false
5442 Возвращает true
```

<a id="sym-1906938"></a>

## hlsl::DxilInst_WorldToObject::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5445 · function

```
bool hlsl::DxilInst_WorldToObject::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5445–5445

```
5445 Возвращает false
```

<a id="sym-1906939"></a>

## hlsl::DxilInst_WorldToObject::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5452 · function

```
llvm::Value * hlsl::DxilInst_WorldToObject::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5452–5452

```
5452 Возвращает Instr->getOperand(1)
```

<a id="sym-1906940"></a>

## hlsl::DxilInst_WorldToObject::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5453 · function

```
void hlsl::DxilInst_WorldToObject::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5453–5453

```
5453 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906941"></a>

## hlsl::DxilInst_WorldToObject::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5454 · function

```
llvm::Value * hlsl::DxilInst_WorldToObject::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5454–5454

```
5454 Возвращает Instr->getOperand(2)
```

<a id="sym-1906942"></a>

## hlsl::DxilInst_WorldToObject::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5455 · function

```
void hlsl::DxilInst_WorldToObject::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5455–5455

```
5455 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906943"></a>

## hlsl::DxilInst_RayTMin::DxilInst_RayTMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5463 · function

```
hlsl::DxilInst_RayTMin::DxilInst_RayTMin(llvm::Instruction * pInstr)
```

AST · строки 5463–5463

```
5463 Инициализирует — : Instr(pInstr)
5463 Пустое тело функции.
```

<a id="sym-1906944"></a>

## hlsl::DxilInst_RayTMin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5464 · function

```
hlsl::DxilInst_RayTMin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RayTMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5464–5466

```
5465 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RayTMin)
```

<a id="sym-1906945"></a>

## hlsl::DxilInst_RayTMin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5468 · function

```
bool hlsl::DxilInst_RayTMin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5468–5468

```
5468 Возвращает true
```

<a id="sym-1906946"></a>

## hlsl::DxilInst_RayTMin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5469 · function

```
bool hlsl::DxilInst_RayTMin::isArgumentListValid() const
```

AST · строки 5469–5473

```
5470 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5471   Возвращает false
5472 Возвращает true
```

<a id="sym-1906947"></a>

## hlsl::DxilInst_RayTMin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5475 · function

```
bool hlsl::DxilInst_RayTMin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5475–5475

```
5475 Возвращает false
```

<a id="sym-1906948"></a>

## hlsl::DxilInst_RayTCurrent::DxilInst_RayTCurrent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5483 · function

```
hlsl::DxilInst_RayTCurrent::DxilInst_RayTCurrent(llvm::Instruction * pInstr)
```

AST · строки 5483–5483

```
5483 Инициализирует — : Instr(pInstr)
5483 Пустое тело функции.
```

<a id="sym-1906949"></a>

## hlsl::DxilInst_RayTCurrent::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5484 · function

```
hlsl::DxilInst_RayTCurrent::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RayTCurrent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5484–5486

```
5485 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RayTCurrent)
```

<a id="sym-1906950"></a>

## hlsl::DxilInst_RayTCurrent::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5488 · function

```
bool hlsl::DxilInst_RayTCurrent::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5488–5488

```
5488 Возвращает true
```

<a id="sym-1906951"></a>

## hlsl::DxilInst_RayTCurrent::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5489 · function

```
bool hlsl::DxilInst_RayTCurrent::isArgumentListValid() const
```

AST · строки 5489–5493

```
5490 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5491   Возвращает false
5492 Возвращает true
```

<a id="sym-1906952"></a>

## hlsl::DxilInst_RayTCurrent::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5495 · function

```
bool hlsl::DxilInst_RayTCurrent::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5495–5495

```
5495 Возвращает false
```

<a id="sym-1906953"></a>

## hlsl::DxilInst_IgnoreHit::DxilInst_IgnoreHit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5503 · function

```
hlsl::DxilInst_IgnoreHit::DxilInst_IgnoreHit(llvm::Instruction * pInstr)
```

AST · строки 5503–5503

```
5503 Инициализирует — : Instr(pInstr)
5503 Пустое тело функции.
```

<a id="sym-1906954"></a>

## hlsl::DxilInst_IgnoreHit::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5504 · function

```
hlsl::DxilInst_IgnoreHit::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IgnoreHit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5504–5506

```
5505 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IgnoreHit)
```

<a id="sym-1906955"></a>

## hlsl::DxilInst_IgnoreHit::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5508 · function

```
bool hlsl::DxilInst_IgnoreHit::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5508–5508

```
5508 Возвращает true
```

<a id="sym-1906956"></a>

## hlsl::DxilInst_IgnoreHit::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5509 · function

```
bool hlsl::DxilInst_IgnoreHit::isArgumentListValid() const
```

AST · строки 5509–5513

```
5510 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5511   Возвращает false
5512 Возвращает true
```

<a id="sym-1906957"></a>

## hlsl::DxilInst_IgnoreHit::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5515 · function

```
bool hlsl::DxilInst_IgnoreHit::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5515–5515

```
5515 Возвращает false
```

<a id="sym-1906958"></a>

## hlsl::DxilInst_AcceptHitAndEndSearch::DxilInst_AcceptHitAndEndSearch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5524 · function

```
hlsl::DxilInst_AcceptHitAndEndSearch::DxilInst_AcceptHitAndEndSearch(llvm::Instruction * pInstr)
```

AST · строки 5524–5524

```
5524 Инициализирует — : Instr(pInstr)
5524 Пустое тело функции.
```

<a id="sym-1906959"></a>

## hlsl::DxilInst_AcceptHitAndEndSearch::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5525 · function

```
hlsl::DxilInst_AcceptHitAndEndSearch::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::AcceptHitAndEndSearch. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5525–5528

```
5526 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::AcceptHitAndEndSearch)
```

<a id="sym-1906960"></a>

## hlsl::DxilInst_AcceptHitAndEndSearch::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5530 · function

```
bool hlsl::DxilInst_AcceptHitAndEndSearch::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5530–5530

```
5530 Возвращает true
```

<a id="sym-1906961"></a>

## hlsl::DxilInst_AcceptHitAndEndSearch::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5531 · function

```
bool hlsl::DxilInst_AcceptHitAndEndSearch::isArgumentListValid() const
```

AST · строки 5531–5535

```
5532 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5533   Возвращает false
5534 Возвращает true
```

<a id="sym-1906962"></a>

## hlsl::DxilInst_AcceptHitAndEndSearch::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5537 · function

```
bool hlsl::DxilInst_AcceptHitAndEndSearch::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5537–5537

```
5537 Возвращает false
```

<a id="sym-1906963"></a>

## hlsl::DxilInst_TraceRay::DxilInst_TraceRay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5544 · function

```
hlsl::DxilInst_TraceRay::DxilInst_TraceRay(llvm::Instruction * pInstr)
```

AST · строки 5544–5544

```
5544 Инициализирует — : Instr(pInstr)
5544 Пустое тело функции.
```

<a id="sym-1906964"></a>

## hlsl::DxilInst_TraceRay::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5545 · function

```
hlsl::DxilInst_TraceRay::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TraceRay. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5545–5547

```
5546 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TraceRay)
```

<a id="sym-1906965"></a>

## hlsl::DxilInst_TraceRay::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5549 · function

```
bool hlsl::DxilInst_TraceRay::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5549–5549

```
5549 Возвращает true
```

<a id="sym-1906966"></a>

## hlsl::DxilInst_TraceRay::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5550 · function

```
bool hlsl::DxilInst_TraceRay::isArgumentListValid() const
```

AST · строки 5550–5554

```
5551 Если (16 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5552   Возвращает false
5553 Возвращает true
```

<a id="sym-1906967"></a>

## hlsl::DxilInst_TraceRay::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5556 · function

```
bool hlsl::DxilInst_TraceRay::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5556–5556

```
5556 Возвращает false
```

<a id="sym-1906968"></a>

## hlsl::DxilInst_TraceRay::get_AccelerationStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5576 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_AccelerationStructure() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5576–5578

```
5577 Возвращает Instr->getOperand(1)
```

<a id="sym-1906969"></a>

## hlsl::DxilInst_TraceRay::set_AccelerationStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5579 · function

```
void hlsl::DxilInst_TraceRay::set_AccelerationStructure(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5579–5581

```
5580 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1906970"></a>

## hlsl::DxilInst_TraceRay::get_RayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5582 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_RayFlags() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5582–5582

```
5582 Возвращает Instr->getOperand(2)
```

<a id="sym-1906971"></a>

## hlsl::DxilInst_TraceRay::set_RayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5583 · function

```
void hlsl::DxilInst_TraceRay::set_RayFlags(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5583–5583

```
5583 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1906972"></a>

## hlsl::DxilInst_TraceRay::get_InstanceInclusionMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5584 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_InstanceInclusionMask() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5584–5586

```
5585 Возвращает Instr->getOperand(3)
```

<a id="sym-1906973"></a>

## hlsl::DxilInst_TraceRay::set_InstanceInclusionMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5587 · function

```
void hlsl::DxilInst_TraceRay::set_InstanceInclusionMask(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5587–5589

```
5588 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1906974"></a>

## hlsl::DxilInst_TraceRay::get_RayContributionToHitGroupIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5590 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_RayContributionToHitGroupIndex() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5590–5592

```
5591 Возвращает Instr->getOperand(4)
```

<a id="sym-1906975"></a>

## hlsl::DxilInst_TraceRay::set_RayContributionToHitGroupIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5593 · function

```
void hlsl::DxilInst_TraceRay::set_RayContributionToHitGroupIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 5593–5595

```
5594 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1906976"></a>

## hlsl::DxilInst_TraceRay::get_MultiplierForGeometryContributionToShaderIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5596 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_MultiplierForGeometryContributionToShaderIndex() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5596–5598

```
5597 Возвращает Instr->getOperand(5)
```

<a id="sym-1906977"></a>

## hlsl::DxilInst_TraceRay::set_MultiplierForGeometryContributionToShaderIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5599 · function

```
void hlsl::DxilInst_TraceRay::set_MultiplierForGeometryContributionToShaderIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 5599–5601

```
5600 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1906978"></a>

## hlsl::DxilInst_TraceRay::get_MissShaderIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5602 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_MissShaderIndex() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5602–5602

```
5602 Возвращает Instr->getOperand(6)
```

<a id="sym-1906979"></a>

## hlsl::DxilInst_TraceRay::set_MissShaderIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5603 · function

```
void hlsl::DxilInst_TraceRay::set_MissShaderIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 5603–5603

```
5603 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1906980"></a>

## hlsl::DxilInst_TraceRay::get_Origin_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5604 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_Origin_X() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5604–5604

```
5604 Возвращает Instr->getOperand(7)
```

<a id="sym-1906981"></a>

## hlsl::DxilInst_TraceRay::set_Origin_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5605 · function

```
void hlsl::DxilInst_TraceRay::set_Origin_X(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 5605–5605

```
5605 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1906982"></a>

## hlsl::DxilInst_TraceRay::get_Origin_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5606 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_Origin_Y() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5606–5606

```
5606 Возвращает Instr->getOperand(8)
```

<a id="sym-1906983"></a>

## hlsl::DxilInst_TraceRay::set_Origin_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5607 · function

```
void hlsl::DxilInst_TraceRay::set_Origin_Y(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 5607–5607

```
5607 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1906984"></a>

## hlsl::DxilInst_TraceRay::get_Origin_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5608 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_Origin_Z() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5608–5608

```
5608 Возвращает Instr->getOperand(9)
```

<a id="sym-1906985"></a>

## hlsl::DxilInst_TraceRay::set_Origin_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5609 · function

```
void hlsl::DxilInst_TraceRay::set_Origin_Z(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 5609–5609

```
5609 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1906986"></a>

## hlsl::DxilInst_TraceRay::get_TMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5610 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_TMin() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5610–5610

```
5610 Возвращает Instr->getOperand(10)
```

<a id="sym-1906987"></a>

## hlsl::DxilInst_TraceRay::set_TMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5611 · function

```
void hlsl::DxilInst_TraceRay::set_TMin(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 5611–5611

```
5611 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1906988"></a>

## hlsl::DxilInst_TraceRay::get_Direction_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5612 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_Direction_X() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5612–5612

```
5612 Возвращает Instr->getOperand(11)
```

<a id="sym-1906989"></a>

## hlsl::DxilInst_TraceRay::set_Direction_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5613 · function

```
void hlsl::DxilInst_TraceRay::set_Direction_X(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 5613–5613

```
5613 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1906990"></a>

## hlsl::DxilInst_TraceRay::get_Direction_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5614 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_Direction_Y() const
```

Возвращает результат Instr->getOperand с аргументами 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5614–5614

```
5614 Возвращает Instr->getOperand(12)
```

<a id="sym-1906991"></a>

## hlsl::DxilInst_TraceRay::set_Direction_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5615 · function

```
void hlsl::DxilInst_TraceRay::set_Direction_Y(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 12, val. Сам вызов записан как отдельная инструкция.

AST · строки 5615–5615

```
5615 Вызывает Instr->setOperand(12, val)
```

<a id="sym-1906992"></a>

## hlsl::DxilInst_TraceRay::get_Direction_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5616 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_Direction_Z() const
```

Возвращает результат Instr->getOperand с аргументами 13. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5616–5616

```
5616 Возвращает Instr->getOperand(13)
```

<a id="sym-1906993"></a>

## hlsl::DxilInst_TraceRay::set_Direction_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5617 · function

```
void hlsl::DxilInst_TraceRay::set_Direction_Z(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 13, val. Сам вызов записан как отдельная инструкция.

AST · строки 5617–5617

```
5617 Вызывает Instr->setOperand(13, val)
```

<a id="sym-1906994"></a>

## hlsl::DxilInst_TraceRay::get_TMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5618 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_TMax() const
```

Возвращает результат Instr->getOperand с аргументами 14. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5618–5618

```
5618 Возвращает Instr->getOperand(14)
```

<a id="sym-1906995"></a>

## hlsl::DxilInst_TraceRay::set_TMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5619 · function

```
void hlsl::DxilInst_TraceRay::set_TMax(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 14, val. Сам вызов записан как отдельная инструкция.

AST · строки 5619–5619

```
5619 Вызывает Instr->setOperand(14, val)
```

<a id="sym-1906996"></a>

## hlsl::DxilInst_TraceRay::get_payload

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5620 · function

```
llvm::Value * hlsl::DxilInst_TraceRay::get_payload() const
```

Возвращает результат Instr->getOperand с аргументами 15. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5620–5620

```
5620 Возвращает Instr->getOperand(15)
```

<a id="sym-1906997"></a>

## hlsl::DxilInst_TraceRay::set_payload

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5621 · function

```
void hlsl::DxilInst_TraceRay::set_payload(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 15, val. Сам вызов записан как отдельная инструкция.

AST · строки 5621–5621

```
5621 Вызывает Instr->setOperand(15, val)
```

<a id="sym-1906998"></a>

## hlsl::DxilInst_ReportHit::DxilInst_ReportHit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5628 · function

```
hlsl::DxilInst_ReportHit::DxilInst_ReportHit(llvm::Instruction * pInstr)
```

AST · строки 5628–5628

```
5628 Инициализирует — : Instr(pInstr)
5628 Пустое тело функции.
```

<a id="sym-1906999"></a>

## hlsl::DxilInst_ReportHit::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5629 · function

```
hlsl::DxilInst_ReportHit::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::ReportHit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5629–5631

```
5630 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::ReportHit)
```

<a id="sym-1907000"></a>

## hlsl::DxilInst_ReportHit::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5633 · function

```
bool hlsl::DxilInst_ReportHit::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5633–5633

```
5633 Возвращает true
```

