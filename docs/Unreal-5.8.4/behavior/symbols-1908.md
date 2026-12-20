# Записи 1907001–1908000

[По модулям](README.md) · [Предыдущий том](symbols-1907.md) · [Следующий том](symbols-1909.md)

<a id="sym-1907001"></a>

## hlsl::DxilInst_ReportHit::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5634 · function

```
bool hlsl::DxilInst_ReportHit::isArgumentListValid() const
```

AST · строки 5634–5638

```
5635 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5636   Возвращает false
5637 Возвращает true
```

<a id="sym-1907002"></a>

## hlsl::DxilInst_ReportHit::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5640 · function

```
bool hlsl::DxilInst_ReportHit::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5640–5640

```
5640 Возвращает false
```

<a id="sym-1907003"></a>

## hlsl::DxilInst_ReportHit::get_THit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5648 · function

```
llvm::Value * hlsl::DxilInst_ReportHit::get_THit() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5648–5648

```
5648 Возвращает Instr->getOperand(1)
```

<a id="sym-1907004"></a>

## hlsl::DxilInst_ReportHit::set_THit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5649 · function

```
void hlsl::DxilInst_ReportHit::set_THit(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5649–5649

```
5649 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907005"></a>

## hlsl::DxilInst_ReportHit::get_HitKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5650 · function

```
llvm::Value * hlsl::DxilInst_ReportHit::get_HitKind() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5650–5650

```
5650 Возвращает Instr->getOperand(2)
```

<a id="sym-1907006"></a>

## hlsl::DxilInst_ReportHit::set_HitKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5651 · function

```
void hlsl::DxilInst_ReportHit::set_HitKind(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5651–5651

```
5651 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907007"></a>

## hlsl::DxilInst_ReportHit::get_Attributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5652 · function

```
llvm::Value * hlsl::DxilInst_ReportHit::get_Attributes() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5652–5652

```
5652 Возвращает Instr->getOperand(3)
```

<a id="sym-1907008"></a>

## hlsl::DxilInst_ReportHit::set_Attributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5653 · function

```
void hlsl::DxilInst_ReportHit::set_Attributes(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5653–5653

```
5653 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907009"></a>

## hlsl::DxilInst_CallShader::DxilInst_CallShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5661 · function

```
hlsl::DxilInst_CallShader::DxilInst_CallShader(llvm::Instruction * pInstr)
```

AST · строки 5661–5661

```
5661 Инициализирует — : Instr(pInstr)
5661 Пустое тело функции.
```

<a id="sym-1907010"></a>

## hlsl::DxilInst_CallShader::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5662 · function

```
hlsl::DxilInst_CallShader::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CallShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5662–5664

```
5663 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CallShader)
```

<a id="sym-1907011"></a>

## hlsl::DxilInst_CallShader::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5666 · function

```
bool hlsl::DxilInst_CallShader::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5666–5666

```
5666 Возвращает true
```

<a id="sym-1907012"></a>

## hlsl::DxilInst_CallShader::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5667 · function

```
bool hlsl::DxilInst_CallShader::isArgumentListValid() const
```

AST · строки 5667–5671

```
5668 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5669   Возвращает false
5670 Возвращает true
```

<a id="sym-1907013"></a>

## hlsl::DxilInst_CallShader::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5673 · function

```
bool hlsl::DxilInst_CallShader::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5673–5673

```
5673 Возвращает false
```

<a id="sym-1907014"></a>

## hlsl::DxilInst_CallShader::get_ShaderIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5680 · function

```
llvm::Value * hlsl::DxilInst_CallShader::get_ShaderIndex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5680–5680

```
5680 Возвращает Instr->getOperand(1)
```

<a id="sym-1907015"></a>

## hlsl::DxilInst_CallShader::set_ShaderIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5681 · function

```
void hlsl::DxilInst_CallShader::set_ShaderIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5681–5681

```
5681 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907016"></a>

## hlsl::DxilInst_CallShader::get_Parameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5682 · function

```
llvm::Value * hlsl::DxilInst_CallShader::get_Parameter() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5682–5682

```
5682 Возвращает Instr->getOperand(2)
```

<a id="sym-1907017"></a>

## hlsl::DxilInst_CallShader::set_Parameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5683 · function

```
void hlsl::DxilInst_CallShader::set_Parameter(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5683–5683

```
5683 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907018"></a>

## hlsl::DxilInst_CreateHandleForLib::DxilInst_CreateHandleForLib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5690 · function

```
hlsl::DxilInst_CreateHandleForLib::DxilInst_CreateHandleForLib(llvm::Instruction * pInstr)
```

AST · строки 5690–5690

```
5690 Инициализирует — : Instr(pInstr)
5690 Пустое тело функции.
```

<a id="sym-1907019"></a>

## hlsl::DxilInst_CreateHandleForLib::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5691 · function

```
hlsl::DxilInst_CreateHandleForLib::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CreateHandleForLib. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5691–5694

```
5692 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CreateHandleForLib)
```

<a id="sym-1907020"></a>

## hlsl::DxilInst_CreateHandleForLib::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5696 · function

```
bool hlsl::DxilInst_CreateHandleForLib::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5696–5696

```
5696 Возвращает true
```

<a id="sym-1907021"></a>

## hlsl::DxilInst_CreateHandleForLib::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5697 · function

```
bool hlsl::DxilInst_CreateHandleForLib::isArgumentListValid() const
```

AST · строки 5697–5701

```
5698 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5699   Возвращает false
5700 Возвращает true
```

<a id="sym-1907022"></a>

## hlsl::DxilInst_CreateHandleForLib::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5703 · function

```
bool hlsl::DxilInst_CreateHandleForLib::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5703–5703

```
5703 Возвращает false
```

<a id="sym-1907023"></a>

## hlsl::DxilInst_CreateHandleForLib::get_Resource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5709 · function

```
llvm::Value * hlsl::DxilInst_CreateHandleForLib::get_Resource() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5709–5709

```
5709 Возвращает Instr->getOperand(1)
```

<a id="sym-1907024"></a>

## hlsl::DxilInst_CreateHandleForLib::set_Resource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5710 · function

```
void hlsl::DxilInst_CreateHandleForLib::set_Resource(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5710–5710

```
5710 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907025"></a>

## hlsl::DxilInst_PrimitiveIndex::DxilInst_PrimitiveIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5717 · function

```
hlsl::DxilInst_PrimitiveIndex::DxilInst_PrimitiveIndex(llvm::Instruction * pInstr)
```

AST · строки 5717–5717

```
5717 Инициализирует — : Instr(pInstr)
5717 Пустое тело функции.
```

<a id="sym-1907026"></a>

## hlsl::DxilInst_PrimitiveIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5718 · function

```
hlsl::DxilInst_PrimitiveIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::PrimitiveIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5718–5721

```
5719 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::PrimitiveIndex)
```

<a id="sym-1907027"></a>

## hlsl::DxilInst_PrimitiveIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5723 · function

```
bool hlsl::DxilInst_PrimitiveIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5723–5723

```
5723 Возвращает true
```

<a id="sym-1907028"></a>

## hlsl::DxilInst_PrimitiveIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5724 · function

```
bool hlsl::DxilInst_PrimitiveIndex::isArgumentListValid() const
```

AST · строки 5724–5728

```
5725 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5726   Возвращает false
5727 Возвращает true
```

<a id="sym-1907029"></a>

## hlsl::DxilInst_PrimitiveIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5730 · function

```
bool hlsl::DxilInst_PrimitiveIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5730–5730

```
5730 Возвращает false
```

<a id="sym-1907030"></a>

## hlsl::DxilInst_Dot2AddHalf::DxilInst_Dot2AddHalf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5737 · function

```
hlsl::DxilInst_Dot2AddHalf::DxilInst_Dot2AddHalf(llvm::Instruction * pInstr)
```

AST · строки 5737–5737

```
5737 Инициализирует — : Instr(pInstr)
5737 Пустое тело функции.
```

<a id="sym-1907031"></a>

## hlsl::DxilInst_Dot2AddHalf::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5738 · function

```
hlsl::DxilInst_Dot2AddHalf::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Dot2AddHalf. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5738–5740

```
5739 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Dot2AddHalf)
```

<a id="sym-1907032"></a>

## hlsl::DxilInst_Dot2AddHalf::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5742 · function

```
bool hlsl::DxilInst_Dot2AddHalf::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5742–5742

```
5742 Возвращает true
```

<a id="sym-1907033"></a>

## hlsl::DxilInst_Dot2AddHalf::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5743 · function

```
bool hlsl::DxilInst_Dot2AddHalf::isArgumentListValid() const
```

AST · строки 5743–5747

```
5744 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5745   Возвращает false
5746 Возвращает true
```

<a id="sym-1907034"></a>

## hlsl::DxilInst_Dot2AddHalf::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5749 · function

```
bool hlsl::DxilInst_Dot2AddHalf::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5749–5749

```
5749 Возвращает false
```

<a id="sym-1907035"></a>

## hlsl::DxilInst_Dot2AddHalf::get_acc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5759 · function

```
llvm::Value * hlsl::DxilInst_Dot2AddHalf::get_acc() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5759–5759

```
5759 Возвращает Instr->getOperand(1)
```

<a id="sym-1907036"></a>

## hlsl::DxilInst_Dot2AddHalf::set_acc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5760 · function

```
void hlsl::DxilInst_Dot2AddHalf::set_acc(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5760–5760

```
5760 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907037"></a>

## hlsl::DxilInst_Dot2AddHalf::get_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5761 · function

```
llvm::Value * hlsl::DxilInst_Dot2AddHalf::get_ax() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5761–5761

```
5761 Возвращает Instr->getOperand(2)
```

<a id="sym-1907038"></a>

## hlsl::DxilInst_Dot2AddHalf::set_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5762 · function

```
void hlsl::DxilInst_Dot2AddHalf::set_ax(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5762–5762

```
5762 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907039"></a>

## hlsl::DxilInst_Dot2AddHalf::get_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5763 · function

```
llvm::Value * hlsl::DxilInst_Dot2AddHalf::get_ay() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5763–5763

```
5763 Возвращает Instr->getOperand(3)
```

<a id="sym-1907040"></a>

## hlsl::DxilInst_Dot2AddHalf::set_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5764 · function

```
void hlsl::DxilInst_Dot2AddHalf::set_ay(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5764–5764

```
5764 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907041"></a>

## hlsl::DxilInst_Dot2AddHalf::get_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5765 · function

```
llvm::Value * hlsl::DxilInst_Dot2AddHalf::get_bx() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5765–5765

```
5765 Возвращает Instr->getOperand(4)
```

<a id="sym-1907042"></a>

## hlsl::DxilInst_Dot2AddHalf::set_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5766 · function

```
void hlsl::DxilInst_Dot2AddHalf::set_bx(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 5766–5766

```
5766 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907043"></a>

## hlsl::DxilInst_Dot2AddHalf::get_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5767 · function

```
llvm::Value * hlsl::DxilInst_Dot2AddHalf::get_by() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5767–5767

```
5767 Возвращает Instr->getOperand(5)
```

<a id="sym-1907044"></a>

## hlsl::DxilInst_Dot2AddHalf::set_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5768 · function

```
void hlsl::DxilInst_Dot2AddHalf::set_by(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 5768–5768

```
5768 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907045"></a>

## hlsl::DxilInst_Dot4AddI8Packed::DxilInst_Dot4AddI8Packed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5776 · function

```
hlsl::DxilInst_Dot4AddI8Packed::DxilInst_Dot4AddI8Packed(llvm::Instruction * pInstr)
```

AST · строки 5776–5776

```
5776 Инициализирует — : Instr(pInstr)
5776 Пустое тело функции.
```

<a id="sym-1907046"></a>

## hlsl::DxilInst_Dot4AddI8Packed::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5777 · function

```
hlsl::DxilInst_Dot4AddI8Packed::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Dot4AddI8Packed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5777–5780

```
5778 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Dot4AddI8Packed)
```

<a id="sym-1907047"></a>

## hlsl::DxilInst_Dot4AddI8Packed::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5782 · function

```
bool hlsl::DxilInst_Dot4AddI8Packed::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5782–5782

```
5782 Возвращает true
```

<a id="sym-1907048"></a>

## hlsl::DxilInst_Dot4AddI8Packed::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5783 · function

```
bool hlsl::DxilInst_Dot4AddI8Packed::isArgumentListValid() const
```

AST · строки 5783–5787

```
5784 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5785   Возвращает false
5786 Возвращает true
```

<a id="sym-1907049"></a>

## hlsl::DxilInst_Dot4AddI8Packed::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5789 · function

```
bool hlsl::DxilInst_Dot4AddI8Packed::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5789–5789

```
5789 Возвращает false
```

<a id="sym-1907050"></a>

## hlsl::DxilInst_Dot4AddI8Packed::get_acc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5797 · function

```
llvm::Value * hlsl::DxilInst_Dot4AddI8Packed::get_acc() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5797–5797

```
5797 Возвращает Instr->getOperand(1)
```

<a id="sym-1907051"></a>

## hlsl::DxilInst_Dot4AddI8Packed::set_acc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5798 · function

```
void hlsl::DxilInst_Dot4AddI8Packed::set_acc(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5798–5798

```
5798 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907052"></a>

## hlsl::DxilInst_Dot4AddI8Packed::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5799 · function

```
llvm::Value * hlsl::DxilInst_Dot4AddI8Packed::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5799–5799

```
5799 Возвращает Instr->getOperand(2)
```

<a id="sym-1907053"></a>

## hlsl::DxilInst_Dot4AddI8Packed::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5800 · function

```
void hlsl::DxilInst_Dot4AddI8Packed::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5800–5800

```
5800 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907054"></a>

## hlsl::DxilInst_Dot4AddI8Packed::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5801 · function

```
llvm::Value * hlsl::DxilInst_Dot4AddI8Packed::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5801–5801

```
5801 Возвращает Instr->getOperand(3)
```

<a id="sym-1907055"></a>

## hlsl::DxilInst_Dot4AddI8Packed::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5802 · function

```
void hlsl::DxilInst_Dot4AddI8Packed::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5802–5802

```
5802 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907056"></a>

## hlsl::DxilInst_Dot4AddU8Packed::DxilInst_Dot4AddU8Packed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5810 · function

```
hlsl::DxilInst_Dot4AddU8Packed::DxilInst_Dot4AddU8Packed(llvm::Instruction * pInstr)
```

AST · строки 5810–5810

```
5810 Инициализирует — : Instr(pInstr)
5810 Пустое тело функции.
```

<a id="sym-1907057"></a>

## hlsl::DxilInst_Dot4AddU8Packed::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5811 · function

```
hlsl::DxilInst_Dot4AddU8Packed::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Dot4AddU8Packed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5811–5814

```
5812 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Dot4AddU8Packed)
```

<a id="sym-1907058"></a>

## hlsl::DxilInst_Dot4AddU8Packed::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5816 · function

```
bool hlsl::DxilInst_Dot4AddU8Packed::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5816–5816

```
5816 Возвращает true
```

<a id="sym-1907059"></a>

## hlsl::DxilInst_Dot4AddU8Packed::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5817 · function

```
bool hlsl::DxilInst_Dot4AddU8Packed::isArgumentListValid() const
```

AST · строки 5817–5821

```
5818 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5819   Возвращает false
5820 Возвращает true
```

<a id="sym-1907060"></a>

## hlsl::DxilInst_Dot4AddU8Packed::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5823 · function

```
bool hlsl::DxilInst_Dot4AddU8Packed::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5823–5823

```
5823 Возвращает false
```

<a id="sym-1907061"></a>

## hlsl::DxilInst_Dot4AddU8Packed::get_acc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5831 · function

```
llvm::Value * hlsl::DxilInst_Dot4AddU8Packed::get_acc() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5831–5831

```
5831 Возвращает Instr->getOperand(1)
```

<a id="sym-1907062"></a>

## hlsl::DxilInst_Dot4AddU8Packed::set_acc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5832 · function

```
void hlsl::DxilInst_Dot4AddU8Packed::set_acc(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5832–5832

```
5832 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907063"></a>

## hlsl::DxilInst_Dot4AddU8Packed::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5833 · function

```
llvm::Value * hlsl::DxilInst_Dot4AddU8Packed::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5833–5833

```
5833 Возвращает Instr->getOperand(2)
```

<a id="sym-1907064"></a>

## hlsl::DxilInst_Dot4AddU8Packed::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5834 · function

```
void hlsl::DxilInst_Dot4AddU8Packed::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5834–5834

```
5834 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907065"></a>

## hlsl::DxilInst_Dot4AddU8Packed::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5835 · function

```
llvm::Value * hlsl::DxilInst_Dot4AddU8Packed::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5835–5835

```
5835 Возвращает Instr->getOperand(3)
```

<a id="sym-1907066"></a>

## hlsl::DxilInst_Dot4AddU8Packed::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5836 · function

```
void hlsl::DxilInst_Dot4AddU8Packed::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5836–5836

```
5836 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907067"></a>

## hlsl::DxilInst_WaveMatch::DxilInst_WaveMatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5844 · function

```
hlsl::DxilInst_WaveMatch::DxilInst_WaveMatch(llvm::Instruction * pInstr)
```

AST · строки 5844–5844

```
5844 Инициализирует — : Instr(pInstr)
5844 Пустое тело функции.
```

<a id="sym-1907068"></a>

## hlsl::DxilInst_WaveMatch::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5845 · function

```
hlsl::DxilInst_WaveMatch::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5845–5847

```
5846 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveMatch)
```

<a id="sym-1907069"></a>

## hlsl::DxilInst_WaveMatch::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5849 · function

```
bool hlsl::DxilInst_WaveMatch::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5849–5849

```
5849 Возвращает true
```

<a id="sym-1907070"></a>

## hlsl::DxilInst_WaveMatch::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5850 · function

```
bool hlsl::DxilInst_WaveMatch::isArgumentListValid() const
```

AST · строки 5850–5854

```
5851 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5852   Возвращает false
5853 Возвращает true
```

<a id="sym-1907071"></a>

## hlsl::DxilInst_WaveMatch::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5856 · function

```
bool hlsl::DxilInst_WaveMatch::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5856–5856

```
5856 Возвращает false
```

<a id="sym-1907072"></a>

## hlsl::DxilInst_WaveMatch::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5862 · function

```
llvm::Value * hlsl::DxilInst_WaveMatch::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5862–5862

```
5862 Возвращает Instr->getOperand(1)
```

<a id="sym-1907073"></a>

## hlsl::DxilInst_WaveMatch::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5863 · function

```
void hlsl::DxilInst_WaveMatch::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5863–5863

```
5863 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907074"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::DxilInst_WaveMultiPrefixOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5871 · function

```
hlsl::DxilInst_WaveMultiPrefixOp::DxilInst_WaveMultiPrefixOp(llvm::Instruction * pInstr)
```

AST · строки 5871–5871

```
5871 Инициализирует — : Instr(pInstr)
5871 Пустое тело функции.
```

<a id="sym-1907075"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5872 · function

```
hlsl::DxilInst_WaveMultiPrefixOp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveMultiPrefixOp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5872–5875

```
5873 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveMultiPrefixOp)
```

<a id="sym-1907076"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5877 · function

```
bool hlsl::DxilInst_WaveMultiPrefixOp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5877–5877

```
5877 Возвращает true
```

<a id="sym-1907077"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5878 · function

```
bool hlsl::DxilInst_WaveMultiPrefixOp::isArgumentListValid() const
```

AST · строки 5878–5882

```
5879 Если (8 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5880   Возвращает false
5881 Возвращает true
```

<a id="sym-1907078"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5884 · function

```
bool hlsl::DxilInst_WaveMultiPrefixOp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5884–5884

```
5884 Возвращает false
```

<a id="sym-1907079"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5896 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixOp::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5896–5896

```
5896 Возвращает Instr->getOperand(1)
```

<a id="sym-1907080"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5897 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5897–5897

```
5897 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907081"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_mask0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5898 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixOp::get_mask0() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5898–5898

```
5898 Возвращает Instr->getOperand(2)
```

<a id="sym-1907082"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_mask0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5899 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_mask0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5899–5899

```
5899 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907083"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_mask1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5900 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixOp::get_mask1() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5900–5900

```
5900 Возвращает Instr->getOperand(3)
```

<a id="sym-1907084"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_mask1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5901 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_mask1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5901–5901

```
5901 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907085"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_mask2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5902 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixOp::get_mask2() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5902–5902

```
5902 Возвращает Instr->getOperand(4)
```

<a id="sym-1907086"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_mask2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5903 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_mask2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 5903–5903

```
5903 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907087"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_mask3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5904 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixOp::get_mask3() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5904–5904

```
5904 Возвращает Instr->getOperand(5)
```

<a id="sym-1907088"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_mask3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5905 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_mask3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 5905–5905

```
5905 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907089"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5906 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixOp::get_op() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5906–5906

```
5906 Возвращает Instr->getOperand(6)
```

<a id="sym-1907090"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5907 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_op(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 5907–5907

```
5907 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907091"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5908 · function

```
int8_t hlsl::DxilInst_WaveMultiPrefixOp::get_op_val() const
```

AST · строки 5908–5911

```
5909 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(6)) ->getZExtValue())
```

<a id="sym-1907092"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5912 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_op_val(int8_t val)
```

AST · строки 5912–5916

```
5913 Вызывает Instr->setOperand(6, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907093"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_sop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5917 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixOp::get_sop() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5917–5917

```
5917 Возвращает Instr->getOperand(7)
```

<a id="sym-1907094"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_sop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5918 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_sop(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 5918–5918

```
5918 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907095"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::get_sop_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5919 · function

```
int8_t hlsl::DxilInst_WaveMultiPrefixOp::get_sop_val() const
```

AST · строки 5919–5922

```
5920 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(7)) ->getZExtValue())
```

<a id="sym-1907096"></a>

## hlsl::DxilInst_WaveMultiPrefixOp::set_sop_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5923 · function

```
void hlsl::DxilInst_WaveMultiPrefixOp::set_sop_val(int8_t val)
```

AST · строки 5923–5927

```
5924 Вызывает Instr->setOperand(7, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907097"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::DxilInst_WaveMultiPrefixBitCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5935 · function

```
hlsl::DxilInst_WaveMultiPrefixBitCount::DxilInst_WaveMultiPrefixBitCount(llvm::Instruction * pInstr)
```

AST · строки 5935–5935

```
5935 Инициализирует — : Instr(pInstr)
5935 Пустое тело функции.
```

<a id="sym-1907098"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5936 · function

```
hlsl::DxilInst_WaveMultiPrefixBitCount::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMultiPrefixBitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5936–5939

```
5937 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMultiPrefixBitCount)
```

<a id="sym-1907099"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5941 · function

```
bool hlsl::DxilInst_WaveMultiPrefixBitCount::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5941–5941

```
5941 Возвращает true
```

<a id="sym-1907100"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5942 · function

```
bool hlsl::DxilInst_WaveMultiPrefixBitCount::isArgumentListValid() const
```

AST · строки 5942–5946

```
5943 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5944   Возвращает false
5945 Возвращает true
```

<a id="sym-1907101"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5948 · function

```
bool hlsl::DxilInst_WaveMultiPrefixBitCount::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5948–5948

```
5948 Возвращает false
```

<a id="sym-1907102"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5958 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixBitCount::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5958–5958

```
5958 Возвращает Instr->getOperand(1)
```

<a id="sym-1907103"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5959 · function

```
void hlsl::DxilInst_WaveMultiPrefixBitCount::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5959–5959

```
5959 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907104"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5960 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask0() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5960–5960

```
5960 Возвращает Instr->getOperand(2)
```

<a id="sym-1907105"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5961 · function

```
void hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5961–5961

```
5961 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907106"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5962 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask1() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5962–5962

```
5962 Возвращает Instr->getOperand(3)
```

<a id="sym-1907107"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5963 · function

```
void hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 5963–5963

```
5963 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907108"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5964 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask2() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5964–5964

```
5964 Возвращает Instr->getOperand(4)
```

<a id="sym-1907109"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5965 · function

```
void hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 5965–5965

```
5965 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907110"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5966 · function

```
llvm::Value * hlsl::DxilInst_WaveMultiPrefixBitCount::get_mask3() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5966–5966

```
5966 Возвращает Instr->getOperand(5)
```

<a id="sym-1907111"></a>

## hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5967 · function

```
void hlsl::DxilInst_WaveMultiPrefixBitCount::set_mask3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 5967–5967

```
5967 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907112"></a>

## hlsl::DxilInst_SetMeshOutputCounts::DxilInst_SetMeshOutputCounts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5974 · function

```
hlsl::DxilInst_SetMeshOutputCounts::DxilInst_SetMeshOutputCounts(llvm::Instruction * pInstr)
```

AST · строки 5974–5974

```
5974 Инициализирует — : Instr(pInstr)
5974 Пустое тело функции.
```

<a id="sym-1907113"></a>

## hlsl::DxilInst_SetMeshOutputCounts::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5975 · function

```
hlsl::DxilInst_SetMeshOutputCounts::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::SetMeshOutputCounts. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5975–5978

```
5976 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::SetMeshOutputCounts)
```

<a id="sym-1907114"></a>

## hlsl::DxilInst_SetMeshOutputCounts::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5980 · function

```
bool hlsl::DxilInst_SetMeshOutputCounts::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5980–5980

```
5980 Возвращает true
```

<a id="sym-1907115"></a>

## hlsl::DxilInst_SetMeshOutputCounts::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5981 · function

```
bool hlsl::DxilInst_SetMeshOutputCounts::isArgumentListValid() const
```

AST · строки 5981–5985

```
5982 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
5983   Возвращает false
5984 Возвращает true
```

<a id="sym-1907116"></a>

## hlsl::DxilInst_SetMeshOutputCounts::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5987 · function

```
bool hlsl::DxilInst_SetMeshOutputCounts::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5987–5987

```
5987 Возвращает false
```

<a id="sym-1907117"></a>

## hlsl::DxilInst_SetMeshOutputCounts::get_numVertices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5994 · function

```
llvm::Value * hlsl::DxilInst_SetMeshOutputCounts::get_numVertices() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5994–5994

```
5994 Возвращает Instr->getOperand(1)
```

<a id="sym-1907118"></a>

## hlsl::DxilInst_SetMeshOutputCounts::set_numVertices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5995 · function

```
void hlsl::DxilInst_SetMeshOutputCounts::set_numVertices(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 5995–5995

```
5995 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907119"></a>

## hlsl::DxilInst_SetMeshOutputCounts::get_numPrimitives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5996 · function

```
llvm::Value * hlsl::DxilInst_SetMeshOutputCounts::get_numPrimitives() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5996–5996

```
5996 Возвращает Instr->getOperand(2)
```

<a id="sym-1907120"></a>

## hlsl::DxilInst_SetMeshOutputCounts::set_numPrimitives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 5997 · function

```
void hlsl::DxilInst_SetMeshOutputCounts::set_numPrimitives(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 5997–5997

```
5997 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907121"></a>

## hlsl::DxilInst_EmitIndices::DxilInst_EmitIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6004 · function

```
hlsl::DxilInst_EmitIndices::DxilInst_EmitIndices(llvm::Instruction * pInstr)
```

AST · строки 6004–6004

```
6004 Инициализирует — : Instr(pInstr)
6004 Пустое тело функции.
```

<a id="sym-1907122"></a>

## hlsl::DxilInst_EmitIndices::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6005 · function

```
hlsl::DxilInst_EmitIndices::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::EmitIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6005–6007

```
6006 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::EmitIndices)
```

<a id="sym-1907123"></a>

## hlsl::DxilInst_EmitIndices::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6009 · function

```
bool hlsl::DxilInst_EmitIndices::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6009–6009

```
6009 Возвращает true
```

<a id="sym-1907124"></a>

## hlsl::DxilInst_EmitIndices::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6010 · function

```
bool hlsl::DxilInst_EmitIndices::isArgumentListValid() const
```

AST · строки 6010–6014

```
6011 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6012   Возвращает false
6013 Возвращает true
```

<a id="sym-1907125"></a>

## hlsl::DxilInst_EmitIndices::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6016 · function

```
bool hlsl::DxilInst_EmitIndices::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6016–6016

```
6016 Возвращает false
```

<a id="sym-1907126"></a>

## hlsl::DxilInst_EmitIndices::get_PrimitiveIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6025 · function

```
llvm::Value * hlsl::DxilInst_EmitIndices::get_PrimitiveIndex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6025–6025

```
6025 Возвращает Instr->getOperand(1)
```

<a id="sym-1907127"></a>

## hlsl::DxilInst_EmitIndices::set_PrimitiveIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6026 · function

```
void hlsl::DxilInst_EmitIndices::set_PrimitiveIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6026–6026

```
6026 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907128"></a>

## hlsl::DxilInst_EmitIndices::get_VertexIndex0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6027 · function

```
llvm::Value * hlsl::DxilInst_EmitIndices::get_VertexIndex0() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6027–6027

```
6027 Возвращает Instr->getOperand(2)
```

<a id="sym-1907129"></a>

## hlsl::DxilInst_EmitIndices::set_VertexIndex0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6028 · function

```
void hlsl::DxilInst_EmitIndices::set_VertexIndex0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6028–6028

```
6028 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907130"></a>

## hlsl::DxilInst_EmitIndices::get_VertexIndex1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6029 · function

```
llvm::Value * hlsl::DxilInst_EmitIndices::get_VertexIndex1() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6029–6029

```
6029 Возвращает Instr->getOperand(3)
```

<a id="sym-1907131"></a>

## hlsl::DxilInst_EmitIndices::set_VertexIndex1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6030 · function

```
void hlsl::DxilInst_EmitIndices::set_VertexIndex1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6030–6030

```
6030 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907132"></a>

## hlsl::DxilInst_EmitIndices::get_VertexIndex2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6031 · function

```
llvm::Value * hlsl::DxilInst_EmitIndices::get_VertexIndex2() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6031–6031

```
6031 Возвращает Instr->getOperand(4)
```

<a id="sym-1907133"></a>

## hlsl::DxilInst_EmitIndices::set_VertexIndex2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6032 · function

```
void hlsl::DxilInst_EmitIndices::set_VertexIndex2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6032–6032

```
6032 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907134"></a>

## hlsl::DxilInst_GetMeshPayload::DxilInst_GetMeshPayload

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6039 · function

```
hlsl::DxilInst_GetMeshPayload::DxilInst_GetMeshPayload(llvm::Instruction * pInstr)
```

AST · строки 6039–6039

```
6039 Инициализирует — : Instr(pInstr)
6039 Пустое тело функции.
```

<a id="sym-1907135"></a>

## hlsl::DxilInst_GetMeshPayload::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6040 · function

```
hlsl::DxilInst_GetMeshPayload::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::GetMeshPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6040–6043

```
6041 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::GetMeshPayload)
```

<a id="sym-1907136"></a>

## hlsl::DxilInst_GetMeshPayload::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6045 · function

```
bool hlsl::DxilInst_GetMeshPayload::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6045–6045

```
6045 Возвращает true
```

<a id="sym-1907137"></a>

## hlsl::DxilInst_GetMeshPayload::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6046 · function

```
bool hlsl::DxilInst_GetMeshPayload::isArgumentListValid() const
```

AST · строки 6046–6050

```
6047 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6048   Возвращает false
6049 Возвращает true
```

<a id="sym-1907138"></a>

## hlsl::DxilInst_GetMeshPayload::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6052 · function

```
bool hlsl::DxilInst_GetMeshPayload::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6052–6052

```
6052 Возвращает false
```

<a id="sym-1907139"></a>

## hlsl::DxilInst_StoreVertexOutput::DxilInst_StoreVertexOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6059 · function

```
hlsl::DxilInst_StoreVertexOutput::DxilInst_StoreVertexOutput(llvm::Instruction * pInstr)
```

AST · строки 6059–6059

```
6059 Инициализирует — : Instr(pInstr)
6059 Пустое тело функции.
```

<a id="sym-1907140"></a>

## hlsl::DxilInst_StoreVertexOutput::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6060 · function

```
hlsl::DxilInst_StoreVertexOutput::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::StoreVertexOutput. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6060–6063

```
6061 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::StoreVertexOutput)
```

<a id="sym-1907141"></a>

## hlsl::DxilInst_StoreVertexOutput::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6065 · function

```
bool hlsl::DxilInst_StoreVertexOutput::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6065–6065

```
6065 Возвращает true
```

<a id="sym-1907142"></a>

## hlsl::DxilInst_StoreVertexOutput::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6066 · function

```
bool hlsl::DxilInst_StoreVertexOutput::isArgumentListValid() const
```

AST · строки 6066–6070

```
6067 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6068   Возвращает false
6069 Возвращает true
```

<a id="sym-1907143"></a>

## hlsl::DxilInst_StoreVertexOutput::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6072 · function

```
bool hlsl::DxilInst_StoreVertexOutput::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6072–6072

```
6072 Возвращает false
```

<a id="sym-1907144"></a>

## hlsl::DxilInst_StoreVertexOutput::get_outputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6082 · function

```
llvm::Value * hlsl::DxilInst_StoreVertexOutput::get_outputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6082–6082

```
6082 Возвращает Instr->getOperand(1)
```

<a id="sym-1907145"></a>

## hlsl::DxilInst_StoreVertexOutput::set_outputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6083 · function

```
void hlsl::DxilInst_StoreVertexOutput::set_outputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6083–6083

```
6083 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907146"></a>

## hlsl::DxilInst_StoreVertexOutput::get_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6084 · function

```
llvm::Value * hlsl::DxilInst_StoreVertexOutput::get_rowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6084–6084

```
6084 Возвращает Instr->getOperand(2)
```

<a id="sym-1907147"></a>

## hlsl::DxilInst_StoreVertexOutput::set_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6085 · function

```
void hlsl::DxilInst_StoreVertexOutput::set_rowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6085–6085

```
6085 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907148"></a>

## hlsl::DxilInst_StoreVertexOutput::get_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6086 · function

```
llvm::Value * hlsl::DxilInst_StoreVertexOutput::get_colIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6086–6086

```
6086 Возвращает Instr->getOperand(3)
```

<a id="sym-1907149"></a>

## hlsl::DxilInst_StoreVertexOutput::set_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6087 · function

```
void hlsl::DxilInst_StoreVertexOutput::set_colIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6087–6087

```
6087 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907150"></a>

## hlsl::DxilInst_StoreVertexOutput::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6088 · function

```
llvm::Value * hlsl::DxilInst_StoreVertexOutput::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6088–6088

```
6088 Возвращает Instr->getOperand(4)
```

<a id="sym-1907151"></a>

## hlsl::DxilInst_StoreVertexOutput::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6089 · function

```
void hlsl::DxilInst_StoreVertexOutput::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6089–6089

```
6089 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907152"></a>

## hlsl::DxilInst_StoreVertexOutput::get_vertexIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6090 · function

```
llvm::Value * hlsl::DxilInst_StoreVertexOutput::get_vertexIndex() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6090–6090

```
6090 Возвращает Instr->getOperand(5)
```

<a id="sym-1907153"></a>

## hlsl::DxilInst_StoreVertexOutput::set_vertexIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6091 · function

```
void hlsl::DxilInst_StoreVertexOutput::set_vertexIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 6091–6091

```
6091 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907154"></a>

## hlsl::DxilInst_StorePrimitiveOutput::DxilInst_StorePrimitiveOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6098 · function

```
hlsl::DxilInst_StorePrimitiveOutput::DxilInst_StorePrimitiveOutput(llvm::Instruction * pInstr)
```

AST · строки 6098–6098

```
6098 Инициализирует — : Instr(pInstr)
6098 Пустое тело функции.
```

<a id="sym-1907155"></a>

## hlsl::DxilInst_StorePrimitiveOutput::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6099 · function

```
hlsl::DxilInst_StorePrimitiveOutput::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::StorePrimitiveOutput. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6099–6102

```
6100 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::StorePrimitiveOutput)
```

<a id="sym-1907156"></a>

## hlsl::DxilInst_StorePrimitiveOutput::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6104 · function

```
bool hlsl::DxilInst_StorePrimitiveOutput::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6104–6104

```
6104 Возвращает true
```

<a id="sym-1907157"></a>

## hlsl::DxilInst_StorePrimitiveOutput::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6105 · function

```
bool hlsl::DxilInst_StorePrimitiveOutput::isArgumentListValid() const
```

AST · строки 6105–6109

```
6106 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6107   Возвращает false
6108 Возвращает true
```

<a id="sym-1907158"></a>

## hlsl::DxilInst_StorePrimitiveOutput::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6111 · function

```
bool hlsl::DxilInst_StorePrimitiveOutput::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6111–6111

```
6111 Возвращает false
```

<a id="sym-1907159"></a>

## hlsl::DxilInst_StorePrimitiveOutput::get_outputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6121 · function

```
llvm::Value * hlsl::DxilInst_StorePrimitiveOutput::get_outputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6121–6121

```
6121 Возвращает Instr->getOperand(1)
```

<a id="sym-1907160"></a>

## hlsl::DxilInst_StorePrimitiveOutput::set_outputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6122 · function

```
void hlsl::DxilInst_StorePrimitiveOutput::set_outputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6122–6122

```
6122 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907161"></a>

## hlsl::DxilInst_StorePrimitiveOutput::get_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6123 · function

```
llvm::Value * hlsl::DxilInst_StorePrimitiveOutput::get_rowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6123–6123

```
6123 Возвращает Instr->getOperand(2)
```

<a id="sym-1907162"></a>

## hlsl::DxilInst_StorePrimitiveOutput::set_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6124 · function

```
void hlsl::DxilInst_StorePrimitiveOutput::set_rowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6124–6124

```
6124 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907163"></a>

## hlsl::DxilInst_StorePrimitiveOutput::get_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6125 · function

```
llvm::Value * hlsl::DxilInst_StorePrimitiveOutput::get_colIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6125–6125

```
6125 Возвращает Instr->getOperand(3)
```

<a id="sym-1907164"></a>

## hlsl::DxilInst_StorePrimitiveOutput::set_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6126 · function

```
void hlsl::DxilInst_StorePrimitiveOutput::set_colIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6126–6126

```
6126 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907165"></a>

## hlsl::DxilInst_StorePrimitiveOutput::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6127 · function

```
llvm::Value * hlsl::DxilInst_StorePrimitiveOutput::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6127–6127

```
6127 Возвращает Instr->getOperand(4)
```

<a id="sym-1907166"></a>

## hlsl::DxilInst_StorePrimitiveOutput::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6128 · function

```
void hlsl::DxilInst_StorePrimitiveOutput::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6128–6128

```
6128 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907167"></a>

## hlsl::DxilInst_StorePrimitiveOutput::get_primitiveIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6129 · function

```
llvm::Value * hlsl::DxilInst_StorePrimitiveOutput::get_primitiveIndex() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6129–6129

```
6129 Возвращает Instr->getOperand(5)
```

<a id="sym-1907168"></a>

## hlsl::DxilInst_StorePrimitiveOutput::set_primitiveIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6130 · function

```
void hlsl::DxilInst_StorePrimitiveOutput::set_primitiveIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 6130–6130

```
6130 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907169"></a>

## hlsl::DxilInst_DispatchMesh::DxilInst_DispatchMesh

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6137 · function

```
hlsl::DxilInst_DispatchMesh::DxilInst_DispatchMesh(llvm::Instruction * pInstr)
```

AST · строки 6137–6137

```
6137 Инициализирует — : Instr(pInstr)
6137 Пустое тело функции.
```

<a id="sym-1907170"></a>

## hlsl::DxilInst_DispatchMesh::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6138 · function

```
hlsl::DxilInst_DispatchMesh::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::DispatchMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6138–6141

```
6139 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::DispatchMesh)
```

<a id="sym-1907171"></a>

## hlsl::DxilInst_DispatchMesh::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6143 · function

```
bool hlsl::DxilInst_DispatchMesh::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6143–6143

```
6143 Возвращает true
```

<a id="sym-1907172"></a>

## hlsl::DxilInst_DispatchMesh::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6144 · function

```
bool hlsl::DxilInst_DispatchMesh::isArgumentListValid() const
```

AST · строки 6144–6148

```
6145 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6146   Возвращает false
6147 Возвращает true
```

<a id="sym-1907173"></a>

## hlsl::DxilInst_DispatchMesh::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6150 · function

```
bool hlsl::DxilInst_DispatchMesh::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6150–6150

```
6150 Возвращает false
```

<a id="sym-1907174"></a>

## hlsl::DxilInst_DispatchMesh::get_threadGroupCountX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6159 · function

```
llvm::Value * hlsl::DxilInst_DispatchMesh::get_threadGroupCountX() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6159–6159

```
6159 Возвращает Instr->getOperand(1)
```

<a id="sym-1907175"></a>

## hlsl::DxilInst_DispatchMesh::set_threadGroupCountX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6160 · function

```
void hlsl::DxilInst_DispatchMesh::set_threadGroupCountX(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6160–6160

```
6160 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907176"></a>

## hlsl::DxilInst_DispatchMesh::get_threadGroupCountY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6161 · function

```
llvm::Value * hlsl::DxilInst_DispatchMesh::get_threadGroupCountY() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6161–6161

```
6161 Возвращает Instr->getOperand(2)
```

<a id="sym-1907177"></a>

## hlsl::DxilInst_DispatchMesh::set_threadGroupCountY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6162 · function

```
void hlsl::DxilInst_DispatchMesh::set_threadGroupCountY(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6162–6162

```
6162 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907178"></a>

## hlsl::DxilInst_DispatchMesh::get_threadGroupCountZ

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6163 · function

```
llvm::Value * hlsl::DxilInst_DispatchMesh::get_threadGroupCountZ() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6163–6163

```
6163 Возвращает Instr->getOperand(3)
```

<a id="sym-1907179"></a>

## hlsl::DxilInst_DispatchMesh::set_threadGroupCountZ

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6164 · function

```
void hlsl::DxilInst_DispatchMesh::set_threadGroupCountZ(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6164–6164

```
6164 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907180"></a>

## hlsl::DxilInst_DispatchMesh::get_payload

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6165 · function

```
llvm::Value * hlsl::DxilInst_DispatchMesh::get_payload() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6165–6165

```
6165 Возвращает Instr->getOperand(4)
```

<a id="sym-1907181"></a>

## hlsl::DxilInst_DispatchMesh::set_payload

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6166 · function

```
void hlsl::DxilInst_DispatchMesh::set_payload(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6166–6166

```
6166 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907182"></a>

## hlsl::DxilInst_WriteSamplerFeedback::DxilInst_WriteSamplerFeedback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6173 · function

```
hlsl::DxilInst_WriteSamplerFeedback::DxilInst_WriteSamplerFeedback(llvm::Instruction * pInstr)
```

AST · строки 6173–6173

```
6173 Инициализирует — : Instr(pInstr)
6173 Пустое тело функции.
```

<a id="sym-1907183"></a>

## hlsl::DxilInst_WriteSamplerFeedback::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6174 · function

```
hlsl::DxilInst_WriteSamplerFeedback::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WriteSamplerFeedback. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6174–6177

```
6175 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WriteSamplerFeedback)
```

<a id="sym-1907184"></a>

## hlsl::DxilInst_WriteSamplerFeedback::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6179 · function

```
bool hlsl::DxilInst_WriteSamplerFeedback::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6179–6179

```
6179 Возвращает true
```

<a id="sym-1907185"></a>

## hlsl::DxilInst_WriteSamplerFeedback::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6180 · function

```
bool hlsl::DxilInst_WriteSamplerFeedback::isArgumentListValid() const
```

AST · строки 6180–6184

```
6181 Если (9 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6182   Возвращает false
6183 Возвращает true
```

<a id="sym-1907186"></a>

## hlsl::DxilInst_WriteSamplerFeedback::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6186 · function

```
bool hlsl::DxilInst_WriteSamplerFeedback::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6186–6186

```
6186 Возвращает false
```

<a id="sym-1907187"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6199 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_feedbackTex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6199–6199

```
6199 Возвращает Instr->getOperand(1)
```

<a id="sym-1907188"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6200 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_feedbackTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6200–6200

```
6200 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907189"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6201 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_sampledTex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6201–6201

```
6201 Возвращает Instr->getOperand(2)
```

<a id="sym-1907190"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6202 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_sampledTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6202–6202

```
6202 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907191"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6203 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6203–6203

```
6203 Возвращает Instr->getOperand(3)
```

<a id="sym-1907192"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6204 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6204–6204

```
6204 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907193"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6205 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_c0() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6205–6205

```
6205 Возвращает Instr->getOperand(4)
```

<a id="sym-1907194"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6206 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_c0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6206–6206

```
6206 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907195"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6207 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_c1() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6207–6207

```
6207 Возвращает Instr->getOperand(5)
```

<a id="sym-1907196"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6208 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_c1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 6208–6208

```
6208 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907197"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6209 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_c2() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6209–6209

```
6209 Возвращает Instr->getOperand(6)
```

<a id="sym-1907198"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6210 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_c2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 6210–6210

```
6210 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907199"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6211 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_c3() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6211–6211

```
6211 Возвращает Instr->getOperand(7)
```

<a id="sym-1907200"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6212 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_c3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 6212–6212

```
6212 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907201"></a>

## hlsl::DxilInst_WriteSamplerFeedback::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6213 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedback::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6213–6213

```
6213 Возвращает Instr->getOperand(8)
```

<a id="sym-1907202"></a>

## hlsl::DxilInst_WriteSamplerFeedback::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6214 · function

```
void hlsl::DxilInst_WriteSamplerFeedback::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 6214–6214

```
6214 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907203"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::DxilInst_WriteSamplerFeedbackBias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6222 · function

```
hlsl::DxilInst_WriteSamplerFeedbackBias::DxilInst_WriteSamplerFeedbackBias(llvm::Instruction * pInstr)
```

AST · строки 6222–6223

```
6223 Инициализирует — : Instr(pInstr)
6223 Пустое тело функции.
```

<a id="sym-1907204"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6224 · function

```
hlsl::DxilInst_WriteSamplerFeedbackBias::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WriteSamplerFeedbackBias. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6224–6227

```
6225 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WriteSamplerFeedbackBias)
```

<a id="sym-1907205"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6229 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackBias::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6229–6229

```
6229 Возвращает true
```

<a id="sym-1907206"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6230 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackBias::isArgumentListValid() const
```

AST · строки 6230–6234

```
6231 Если (10 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6232   Возвращает false
6233 Возвращает true
```

<a id="sym-1907207"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6236 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackBias::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6236–6236

```
6236 Возвращает false
```

<a id="sym-1907208"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6250 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_feedbackTex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6250–6250

```
6250 Возвращает Instr->getOperand(1)
```

<a id="sym-1907209"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6251 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_feedbackTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6251–6251

```
6251 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907210"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6252 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_sampledTex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6252–6252

```
6252 Возвращает Instr->getOperand(2)
```

<a id="sym-1907211"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6253 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_sampledTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6253–6253

```
6253 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907212"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6254 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6254–6254

```
6254 Возвращает Instr->getOperand(3)
```

<a id="sym-1907213"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6255 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6255–6255

```
6255 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907214"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6256 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_c0() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6256–6256

```
6256 Возвращает Instr->getOperand(4)
```

<a id="sym-1907215"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6257 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_c0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6257–6257

```
6257 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907216"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6258 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_c1() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6258–6258

```
6258 Возвращает Instr->getOperand(5)
```

<a id="sym-1907217"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6259 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_c1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 6259–6259

```
6259 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907218"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6260 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_c2() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6260–6260

```
6260 Возвращает Instr->getOperand(6)
```

<a id="sym-1907219"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6261 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_c2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 6261–6261

```
6261 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907220"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6262 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_c3() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6262–6262

```
6262 Возвращает Instr->getOperand(7)
```

<a id="sym-1907221"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6263 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_c3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 6263–6263

```
6263 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907222"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_bias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6264 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_bias() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6264–6264

```
6264 Возвращает Instr->getOperand(8)
```

<a id="sym-1907223"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_bias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6265 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_bias(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 6265–6265

```
6265 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907224"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6266 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackBias::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6266–6266

```
6266 Возвращает Instr->getOperand(9)
```

<a id="sym-1907225"></a>

## hlsl::DxilInst_WriteSamplerFeedbackBias::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6267 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackBias::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 6267–6267

```
6267 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1907226"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::DxilInst_WriteSamplerFeedbackLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6275 · function

```
hlsl::DxilInst_WriteSamplerFeedbackLevel::DxilInst_WriteSamplerFeedbackLevel(llvm::Instruction * pInstr)
```

AST · строки 6275–6276

```
6276 Инициализирует — : Instr(pInstr)
6276 Пустое тело функции.
```

<a id="sym-1907227"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6277 · function

```
hlsl::DxilInst_WriteSamplerFeedbackLevel::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WriteSamplerFeedbackLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6277–6280

```
6278 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WriteSamplerFeedbackLevel)
```

<a id="sym-1907228"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6282 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackLevel::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6282–6282

```
6282 Возвращает true
```

<a id="sym-1907229"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6283 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackLevel::isArgumentListValid() const
```

AST · строки 6283–6287

```
6284 Если (9 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6285   Возвращает false
6286 Возвращает true
```

<a id="sym-1907230"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6289 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackLevel::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6289–6289

```
6289 Возвращает false
```

<a id="sym-1907231"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6302 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_feedbackTex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6302–6302

```
6302 Возвращает Instr->getOperand(1)
```

<a id="sym-1907232"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6303 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_feedbackTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6303–6303

```
6303 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907233"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6304 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_sampledTex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6304–6304

```
6304 Возвращает Instr->getOperand(2)
```

<a id="sym-1907234"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6305 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_sampledTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6305–6305

```
6305 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907235"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6306 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6306–6306

```
6306 Возвращает Instr->getOperand(3)
```

<a id="sym-1907236"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6307 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6307–6307

```
6307 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907237"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6308 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c0() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6308–6308

```
6308 Возвращает Instr->getOperand(4)
```

<a id="sym-1907238"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6309 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6309–6309

```
6309 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907239"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6310 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c1() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6310–6310

```
6310 Возвращает Instr->getOperand(5)
```

<a id="sym-1907240"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6311 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 6311–6311

```
6311 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907241"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6312 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c2() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6312–6312

```
6312 Возвращает Instr->getOperand(6)
```

<a id="sym-1907242"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6313 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 6313–6313

```
6313 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907243"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6314 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_c3() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6314–6314

```
6314 Возвращает Instr->getOperand(7)
```

<a id="sym-1907244"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6315 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_c3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 6315–6315

```
6315 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907245"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::get_lod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6316 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackLevel::get_lod() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6316–6316

```
6316 Возвращает Instr->getOperand(8)
```

<a id="sym-1907246"></a>

## hlsl::DxilInst_WriteSamplerFeedbackLevel::set_lod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6317 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackLevel::set_lod(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 6317–6317

```
6317 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907247"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::DxilInst_WriteSamplerFeedbackGrad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6325 · function

```
hlsl::DxilInst_WriteSamplerFeedbackGrad::DxilInst_WriteSamplerFeedbackGrad(llvm::Instruction * pInstr)
```

AST · строки 6325–6326

```
6326 Инициализирует — : Instr(pInstr)
6326 Пустое тело функции.
```

<a id="sym-1907248"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6327 · function

```
hlsl::DxilInst_WriteSamplerFeedbackGrad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WriteSamplerFeedbackGrad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6327–6330

```
6328 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WriteSamplerFeedbackGrad)
```

<a id="sym-1907249"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6332 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackGrad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6332–6332

```
6332 Возвращает true
```

<a id="sym-1907250"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6333 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackGrad::isArgumentListValid() const
```

AST · строки 6333–6337

```
6334 Если (15 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6335   Возвращает false
6336 Возвращает true
```

<a id="sym-1907251"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6339 · function

```
bool hlsl::DxilInst_WriteSamplerFeedbackGrad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6339–6339

```
6339 Возвращает false
```

<a id="sym-1907252"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6358 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_feedbackTex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6358–6358

```
6358 Возвращает Instr->getOperand(1)
```

<a id="sym-1907253"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_feedbackTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6359 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_feedbackTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6359–6359

```
6359 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907254"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6360 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_sampledTex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6360–6360

```
6360 Возвращает Instr->getOperand(2)
```

<a id="sym-1907255"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_sampledTex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6361 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_sampledTex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6361–6361

```
6361 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907256"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6362 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6362–6362

```
6362 Возвращает Instr->getOperand(3)
```

<a id="sym-1907257"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6363 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6363–6363

```
6363 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907258"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6364 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c0() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6364–6364

```
6364 Возвращает Instr->getOperand(4)
```

<a id="sym-1907259"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6365 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6365–6365

```
6365 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907260"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6366 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c1() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6366–6366

```
6366 Возвращает Instr->getOperand(5)
```

<a id="sym-1907261"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6367 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 6367–6367

```
6367 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907262"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6368 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c2() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6368–6368

```
6368 Возвращает Instr->getOperand(6)
```

<a id="sym-1907263"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6369 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 6369–6369

```
6369 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907264"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6370 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_c3() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6370–6370

```
6370 Возвращает Instr->getOperand(7)
```

<a id="sym-1907265"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6371 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_c3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 6371–6371

```
6371 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907266"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddx0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6372 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddx0() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6372–6372

```
6372 Возвращает Instr->getOperand(8)
```

<a id="sym-1907267"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddx0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6373 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddx0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 6373–6373

```
6373 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907268"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddx1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6374 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddx1() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6374–6374

```
6374 Возвращает Instr->getOperand(9)
```

<a id="sym-1907269"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddx1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6375 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddx1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 6375–6375

```
6375 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1907270"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddx2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6376 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddx2() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6376–6376

```
6376 Возвращает Instr->getOperand(10)
```

<a id="sym-1907271"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddx2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6377 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddx2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 6377–6377

```
6377 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1907272"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddy0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6378 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddy0() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6378–6378

```
6378 Возвращает Instr->getOperand(11)
```

<a id="sym-1907273"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddy0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6379 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddy0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 6379–6379

```
6379 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1907274"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddy1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6380 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddy1() const
```

Возвращает результат Instr->getOperand с аргументами 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6380–6380

```
6380 Возвращает Instr->getOperand(12)
```

<a id="sym-1907275"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddy1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6381 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddy1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 12, val. Сам вызов записан как отдельная инструкция.

AST · строки 6381–6381

```
6381 Вызывает Instr->setOperand(12, val)
```

<a id="sym-1907276"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddy2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6382 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_ddy2() const
```

Возвращает результат Instr->getOperand с аргументами 13. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6382–6382

```
6382 Возвращает Instr->getOperand(13)
```

<a id="sym-1907277"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddy2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6383 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_ddy2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 13, val. Сам вызов записан как отдельная инструкция.

AST · строки 6383–6383

```
6383 Вызывает Instr->setOperand(13, val)
```

<a id="sym-1907278"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6384 · function

```
llvm::Value * hlsl::DxilInst_WriteSamplerFeedbackGrad::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 14. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6384–6384

```
6384 Возвращает Instr->getOperand(14)
```

<a id="sym-1907279"></a>

## hlsl::DxilInst_WriteSamplerFeedbackGrad::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6385 · function

```
void hlsl::DxilInst_WriteSamplerFeedbackGrad::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 14, val. Сам вызов записан как отдельная инструкция.

AST · строки 6385–6385

```
6385 Вызывает Instr->setOperand(14, val)
```

<a id="sym-1907280"></a>

## hlsl::DxilInst_AllocateRayQuery::DxilInst_AllocateRayQuery

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6392 · function

```
hlsl::DxilInst_AllocateRayQuery::DxilInst_AllocateRayQuery(llvm::Instruction * pInstr)
```

AST · строки 6392–6392

```
6392 Инициализирует — : Instr(pInstr)
6392 Пустое тело функции.
```

<a id="sym-1907281"></a>

## hlsl::DxilInst_AllocateRayQuery::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6393 · function

```
hlsl::DxilInst_AllocateRayQuery::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::AllocateRayQuery. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6393–6396

```
6394 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::AllocateRayQuery)
```

<a id="sym-1907282"></a>

## hlsl::DxilInst_AllocateRayQuery::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6398 · function

```
bool hlsl::DxilInst_AllocateRayQuery::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6398–6398

```
6398 Возвращает true
```

<a id="sym-1907283"></a>

## hlsl::DxilInst_AllocateRayQuery::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6399 · function

```
bool hlsl::DxilInst_AllocateRayQuery::isArgumentListValid() const
```

AST · строки 6399–6403

```
6400 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6401   Возвращает false
6402 Возвращает true
```

<a id="sym-1907284"></a>

## hlsl::DxilInst_AllocateRayQuery::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6405 · function

```
bool hlsl::DxilInst_AllocateRayQuery::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6405–6405

```
6405 Возвращает false
```

<a id="sym-1907285"></a>

## hlsl::DxilInst_AllocateRayQuery::get_constRayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6411 · function

```
llvm::Value * hlsl::DxilInst_AllocateRayQuery::get_constRayFlags() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6411–6411

```
6411 Возвращает Instr->getOperand(1)
```

<a id="sym-1907286"></a>

## hlsl::DxilInst_AllocateRayQuery::set_constRayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6412 · function

```
void hlsl::DxilInst_AllocateRayQuery::set_constRayFlags(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6412–6412

```
6412 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907287"></a>

## hlsl::DxilInst_AllocateRayQuery::get_constRayFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6413 · function

```
uint32_t hlsl::DxilInst_AllocateRayQuery::get_constRayFlags_val() const
```

AST · строки 6413–6416

```
6414 Возвращает (uint32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(1)) ->getZExtValue())
```

<a id="sym-1907288"></a>

## hlsl::DxilInst_AllocateRayQuery::set_constRayFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6417 · function

```
void hlsl::DxilInst_AllocateRayQuery::set_constRayFlags_val(uint32_t val)
```

AST · строки 6417–6421

```
6418 Вызывает Instr->setOperand(1, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1907289"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::DxilInst_RayQuery_TraceRayInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6428 · function

```
hlsl::DxilInst_RayQuery_TraceRayInline::DxilInst_RayQuery_TraceRayInline(llvm::Instruction * pInstr)
```

AST · строки 6428–6428

```
6428 Инициализирует — : Instr(pInstr)
6428 Пустое тело функции.
```

<a id="sym-1907290"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6429 · function

```
hlsl::DxilInst_RayQuery_TraceRayInline::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_TraceRayInline. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6429–6432

```
6430 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_TraceRayInline)
```

<a id="sym-1907291"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6434 · function

```
bool hlsl::DxilInst_RayQuery_TraceRayInline::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6434–6434

```
6434 Возвращает true
```

<a id="sym-1907292"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6435 · function

```
bool hlsl::DxilInst_RayQuery_TraceRayInline::isArgumentListValid() const
```

AST · строки 6435–6439

```
6436 Если (13 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6437   Возвращает false
6438 Возвращает true
```

<a id="sym-1907293"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6441 · function

```
bool hlsl::DxilInst_RayQuery_TraceRayInline::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6441–6441

```
6441 Возвращает false
```

<a id="sym-1907294"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6458 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6458–6458

```
6458 Возвращает Instr->getOperand(1)
```

<a id="sym-1907295"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6459 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6459–6459

```
6459 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907296"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_accelerationStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6460 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_accelerationStructure() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6460–6462

```
6461 Возвращает Instr->getOperand(2)
```

<a id="sym-1907297"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_accelerationStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6463 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_accelerationStructure(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6463–6465

```
6464 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907298"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_rayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6466 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_rayFlags() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6466–6466

```
6466 Возвращает Instr->getOperand(3)
```

<a id="sym-1907299"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_rayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6467 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_rayFlags(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6467–6467

```
6467 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907300"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_instanceInclusionMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6468 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_instanceInclusionMask() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6468–6470

```
6469 Возвращает Instr->getOperand(4)
```

<a id="sym-1907301"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_instanceInclusionMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6471 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_instanceInclusionMask(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 6471–6473

```
6472 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907302"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_origin_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6474 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_origin_X() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6474–6474

```
6474 Возвращает Instr->getOperand(5)
```

<a id="sym-1907303"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_origin_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6475 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_origin_X(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 6475–6475

```
6475 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907304"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_origin_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6476 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_origin_Y() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6476–6476

```
6476 Возвращает Instr->getOperand(6)
```

<a id="sym-1907305"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_origin_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6477 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_origin_Y(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 6477–6477

```
6477 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907306"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_origin_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6478 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_origin_Z() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6478–6478

```
6478 Возвращает Instr->getOperand(7)
```

<a id="sym-1907307"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_origin_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6479 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_origin_Z(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 6479–6479

```
6479 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907308"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_tMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6480 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_tMin() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6480–6480

```
6480 Возвращает Instr->getOperand(8)
```

<a id="sym-1907309"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_tMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6481 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_tMin(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 6481–6481

```
6481 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907310"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_direction_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6482 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_direction_X() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6482–6482

```
6482 Возвращает Instr->getOperand(9)
```

<a id="sym-1907311"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_direction_X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6483 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_direction_X(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 6483–6483

```
6483 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1907312"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_direction_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6484 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_direction_Y() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6484–6484

```
6484 Возвращает Instr->getOperand(10)
```

<a id="sym-1907313"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_direction_Y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6485 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_direction_Y(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 6485–6485

```
6485 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1907314"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_direction_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6486 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_direction_Z() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6486–6486

```
6486 Возвращает Instr->getOperand(11)
```

<a id="sym-1907315"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_direction_Z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6487 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_direction_Z(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 6487–6487

```
6487 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1907316"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::get_tMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6488 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_TraceRayInline::get_tMax() const
```

Возвращает результат Instr->getOperand с аргументами 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6488–6488

```
6488 Возвращает Instr->getOperand(12)
```

<a id="sym-1907317"></a>

## hlsl::DxilInst_RayQuery_TraceRayInline::set_tMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6489 · function

```
void hlsl::DxilInst_RayQuery_TraceRayInline::set_tMax(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 12, val. Сам вызов записан как отдельная инструкция.

AST · строки 6489–6489

```
6489 Вызывает Instr->setOperand(12, val)
```

<a id="sym-1907318"></a>

## hlsl::DxilInst_RayQuery_Proceed::DxilInst_RayQuery_Proceed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6496 · function

```
hlsl::DxilInst_RayQuery_Proceed::DxilInst_RayQuery_Proceed(llvm::Instruction * pInstr)
```

AST · строки 6496–6496

```
6496 Инициализирует — : Instr(pInstr)
6496 Пустое тело функции.
```

<a id="sym-1907319"></a>

## hlsl::DxilInst_RayQuery_Proceed::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6497 · function

```
hlsl::DxilInst_RayQuery_Proceed::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RayQuery_Proceed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6497–6500

```
6498 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RayQuery_Proceed)
```

<a id="sym-1907320"></a>

## hlsl::DxilInst_RayQuery_Proceed::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6502 · function

```
bool hlsl::DxilInst_RayQuery_Proceed::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6502–6502

```
6502 Возвращает true
```

<a id="sym-1907321"></a>

## hlsl::DxilInst_RayQuery_Proceed::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6503 · function

```
bool hlsl::DxilInst_RayQuery_Proceed::isArgumentListValid() const
```

AST · строки 6503–6507

```
6504 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6505   Возвращает false
6506 Возвращает true
```

<a id="sym-1907322"></a>

## hlsl::DxilInst_RayQuery_Proceed::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6509 · function

```
bool hlsl::DxilInst_RayQuery_Proceed::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6509–6509

```
6509 Возвращает false
```

<a id="sym-1907323"></a>

## hlsl::DxilInst_RayQuery_Proceed::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6515 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_Proceed::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6515–6515

```
6515 Возвращает Instr->getOperand(1)
```

<a id="sym-1907324"></a>

## hlsl::DxilInst_RayQuery_Proceed::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6516 · function

```
void hlsl::DxilInst_RayQuery_Proceed::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6516–6516

```
6516 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907325"></a>

## hlsl::DxilInst_RayQuery_Abort::DxilInst_RayQuery_Abort

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6523 · function

```
hlsl::DxilInst_RayQuery_Abort::DxilInst_RayQuery_Abort(llvm::Instruction * pInstr)
```

AST · строки 6523–6523

```
6523 Инициализирует — : Instr(pInstr)
6523 Пустое тело функции.
```

<a id="sym-1907326"></a>

## hlsl::DxilInst_RayQuery_Abort::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6524 · function

```
hlsl::DxilInst_RayQuery_Abort::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RayQuery_Abort. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6524–6527

```
6525 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RayQuery_Abort)
```

<a id="sym-1907327"></a>

## hlsl::DxilInst_RayQuery_Abort::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6529 · function

```
bool hlsl::DxilInst_RayQuery_Abort::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6529–6529

```
6529 Возвращает true
```

<a id="sym-1907328"></a>

## hlsl::DxilInst_RayQuery_Abort::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6530 · function

```
bool hlsl::DxilInst_RayQuery_Abort::isArgumentListValid() const
```

AST · строки 6530–6534

```
6531 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6532   Возвращает false
6533 Возвращает true
```

<a id="sym-1907329"></a>

## hlsl::DxilInst_RayQuery_Abort::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6536 · function

```
bool hlsl::DxilInst_RayQuery_Abort::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6536–6536

```
6536 Возвращает false
```

<a id="sym-1907330"></a>

## hlsl::DxilInst_RayQuery_Abort::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6542 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_Abort::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6542–6542

```
6542 Возвращает Instr->getOperand(1)
```

<a id="sym-1907331"></a>

## hlsl::DxilInst_RayQuery_Abort::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6543 · function

```
void hlsl::DxilInst_RayQuery_Abort::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6543–6543

```
6543 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907332"></a>

## hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::DxilInst_RayQuery_CommitNonOpaqueTriangleHit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6550 · function

```
hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::DxilInst_RayQuery_CommitNonOpaqueTriangleHit(llvm::Instruction * pInstr)
```

AST · строки 6550–6551

```
6551 Инициализирует — : Instr(pInstr)
6551 Пустое тело функции.
```

<a id="sym-1907333"></a>

## hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6552 · function

```
hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommitNonOpaqueTriangleHit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6552–6555

```
6553 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommitNonOpaqueTriangleHit)
```

<a id="sym-1907334"></a>

## hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6557 · function

```
bool hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6557–6557

```
6557 Возвращает true
```

<a id="sym-1907335"></a>

## hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6558 · function

```
bool hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::isArgumentListValid() const
```

AST · строки 6558–6562

```
6559 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6560   Возвращает false
6561 Возвращает true
```

<a id="sym-1907336"></a>

## hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6564 · function

```
bool hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6564–6564

```
6564 Возвращает false
```

<a id="sym-1907337"></a>

## hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6570 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6570–6570

```
6570 Возвращает Instr->getOperand(1)
```

<a id="sym-1907338"></a>

## hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6571 · function

```
void hlsl::DxilInst_RayQuery_CommitNonOpaqueTriangleHit::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6571–6571

```
6571 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907339"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::DxilInst_RayQuery_CommitProceduralPrimitiveHit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6578 · function

```
hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::DxilInst_RayQuery_CommitProceduralPrimitiveHit(llvm::Instruction * pInstr)
```

AST · строки 6578–6579

```
6579 Инициализирует — : Instr(pInstr)
6579 Пустое тело функции.
```

<a id="sym-1907340"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6580 · function

```
hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommitProceduralPrimitiveHit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6580–6583

```
6581 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommitProceduralPrimitiveHit)
```

<a id="sym-1907341"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6585 · function

```
bool hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6585–6585

```
6585 Возвращает true
```

<a id="sym-1907342"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6586 · function

```
bool hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::isArgumentListValid() const
```

AST · строки 6586–6590

```
6587 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6588   Возвращает false
6589 Возвращает true
```

<a id="sym-1907343"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6592 · function

```
bool hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6592–6592

```
6592 Возвращает false
```

<a id="sym-1907344"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6599 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6599–6599

```
6599 Возвращает Instr->getOperand(1)
```

<a id="sym-1907345"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6600 · function

```
void hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6600–6600

```
6600 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907346"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::get_t

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6601 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::get_t() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6601–6601

```
6601 Возвращает Instr->getOperand(2)
```

<a id="sym-1907347"></a>

## hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::set_t

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6602 · function

```
void hlsl::DxilInst_RayQuery_CommitProceduralPrimitiveHit::set_t(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6602–6602

```
6602 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907348"></a>

## hlsl::DxilInst_RayQuery_CommittedStatus::DxilInst_RayQuery_CommittedStatus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6610 · function

```
hlsl::DxilInst_RayQuery_CommittedStatus::DxilInst_RayQuery_CommittedStatus(llvm::Instruction * pInstr)
```

AST · строки 6610–6611

```
6611 Инициализирует — : Instr(pInstr)
6611 Пустое тело функции.
```

<a id="sym-1907349"></a>

## hlsl::DxilInst_RayQuery_CommittedStatus::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6612 · function

```
hlsl::DxilInst_RayQuery_CommittedStatus::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6612–6615

```
6613 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedStatus)
```

<a id="sym-1907350"></a>

## hlsl::DxilInst_RayQuery_CommittedStatus::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6617 · function

```
bool hlsl::DxilInst_RayQuery_CommittedStatus::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6617–6617

```
6617 Возвращает true
```

<a id="sym-1907351"></a>

## hlsl::DxilInst_RayQuery_CommittedStatus::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6618 · function

```
bool hlsl::DxilInst_RayQuery_CommittedStatus::isArgumentListValid() const
```

AST · строки 6618–6622

```
6619 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6620   Возвращает false
6621 Возвращает true
```

<a id="sym-1907352"></a>

## hlsl::DxilInst_RayQuery_CommittedStatus::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6624 · function

```
bool hlsl::DxilInst_RayQuery_CommittedStatus::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6624–6624

```
6624 Возвращает false
```

<a id="sym-1907353"></a>

## hlsl::DxilInst_RayQuery_CommittedStatus::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6630 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedStatus::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6630–6630

```
6630 Возвращает Instr->getOperand(1)
```

<a id="sym-1907354"></a>

## hlsl::DxilInst_RayQuery_CommittedStatus::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6631 · function

```
void hlsl::DxilInst_RayQuery_CommittedStatus::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6631–6631

```
6631 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907355"></a>

## hlsl::DxilInst_RayQuery_CandidateType::DxilInst_RayQuery_CandidateType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6639 · function

```
hlsl::DxilInst_RayQuery_CandidateType::DxilInst_RayQuery_CandidateType(llvm::Instruction * pInstr)
```

AST · строки 6639–6639

```
6639 Инициализирует — : Instr(pInstr)
6639 Пустое тело функции.
```

<a id="sym-1907356"></a>

## hlsl::DxilInst_RayQuery_CandidateType::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6640 · function

```
hlsl::DxilInst_RayQuery_CandidateType::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6640–6643

```
6641 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateType)
```

<a id="sym-1907357"></a>

## hlsl::DxilInst_RayQuery_CandidateType::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6645 · function

```
bool hlsl::DxilInst_RayQuery_CandidateType::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6645–6645

```
6645 Возвращает true
```

<a id="sym-1907358"></a>

## hlsl::DxilInst_RayQuery_CandidateType::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6646 · function

```
bool hlsl::DxilInst_RayQuery_CandidateType::isArgumentListValid() const
```

AST · строки 6646–6650

```
6647 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6648   Возвращает false
6649 Возвращает true
```

<a id="sym-1907359"></a>

## hlsl::DxilInst_RayQuery_CandidateType::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6652 · function

```
bool hlsl::DxilInst_RayQuery_CandidateType::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6652–6652

```
6652 Возвращает false
```

<a id="sym-1907360"></a>

## hlsl::DxilInst_RayQuery_CandidateType::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6658 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateType::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6658–6658

```
6658 Возвращает Instr->getOperand(1)
```

<a id="sym-1907361"></a>

## hlsl::DxilInst_RayQuery_CandidateType::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6659 · function

```
void hlsl::DxilInst_RayQuery_CandidateType::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6659–6659

```
6659 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907362"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::DxilInst_RayQuery_CandidateObjectToWorld3x4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6667 · function

```
hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::DxilInst_RayQuery_CandidateObjectToWorld3x4(llvm::Instruction * pInstr)
```

AST · строки 6667–6668

```
6668 Инициализирует — : Instr(pInstr)
6668 Пустое тело функции.
```

<a id="sym-1907363"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6669 · function

```
hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateObjectToWorld3x4. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6669–6672

```
6670 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateObjectToWorld3x4)
```

<a id="sym-1907364"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6674 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6674–6674

```
6674 Возвращает true
```

<a id="sym-1907365"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6675 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::isArgumentListValid() const
```

AST · строки 6675–6679

```
6676 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6677   Возвращает false
6678 Возвращает true
```

<a id="sym-1907366"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6681 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6681–6681

```
6681 Возвращает false
```

<a id="sym-1907367"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6689 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6689–6689

```
6689 Возвращает Instr->getOperand(1)
```

<a id="sym-1907368"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6690 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6690–6690

```
6690 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907369"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6691 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6691–6691

```
6691 Возвращает Instr->getOperand(2)
```

<a id="sym-1907370"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6692 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6692–6692

```
6692 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907371"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6693 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6693–6693

```
6693 Возвращает Instr->getOperand(3)
```

<a id="sym-1907372"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6694 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectToWorld3x4::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6694–6694

```
6694 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907373"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::DxilInst_RayQuery_CandidateWorldToObject3x4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6702 · function

```
hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::DxilInst_RayQuery_CandidateWorldToObject3x4(llvm::Instruction * pInstr)
```

AST · строки 6702–6703

```
6703 Инициализирует — : Instr(pInstr)
6703 Пустое тело функции.
```

<a id="sym-1907374"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6704 · function

```
hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateWorldToObject3x4. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6704–6707

```
6705 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateWorldToObject3x4)
```

<a id="sym-1907375"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6709 · function

```
bool hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6709–6709

```
6709 Возвращает true
```

<a id="sym-1907376"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6710 · function

```
bool hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::isArgumentListValid() const
```

AST · строки 6710–6714

```
6711 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6712   Возвращает false
6713 Возвращает true
```

<a id="sym-1907377"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6716 · function

```
bool hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6716–6716

```
6716 Возвращает false
```

<a id="sym-1907378"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6724 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6724–6724

```
6724 Возвращает Instr->getOperand(1)
```

<a id="sym-1907379"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6725 · function

```
void hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6725–6725

```
6725 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907380"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6726 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6726–6726

```
6726 Возвращает Instr->getOperand(2)
```

<a id="sym-1907381"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6727 · function

```
void hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6727–6727

```
6727 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907382"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6728 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6728–6728

```
6728 Возвращает Instr->getOperand(3)
```

<a id="sym-1907383"></a>

## hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6729 · function

```
void hlsl::DxilInst_RayQuery_CandidateWorldToObject3x4::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6729–6729

```
6729 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907384"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::DxilInst_RayQuery_CommittedObjectToWorld3x4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6737 · function

```
hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::DxilInst_RayQuery_CommittedObjectToWorld3x4(llvm::Instruction * pInstr)
```

AST · строки 6737–6738

```
6738 Инициализирует — : Instr(pInstr)
6738 Пустое тело функции.
```

<a id="sym-1907385"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6739 · function

```
hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedObjectToWorld3x4. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6739–6742

```
6740 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedObjectToWorld3x4)
```

<a id="sym-1907386"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6744 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6744–6744

```
6744 Возвращает true
```

<a id="sym-1907387"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6745 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::isArgumentListValid() const
```

AST · строки 6745–6749

```
6746 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6747   Возвращает false
6748 Возвращает true
```

<a id="sym-1907388"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6751 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6751–6751

```
6751 Возвращает false
```

<a id="sym-1907389"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6759 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6759–6759

```
6759 Возвращает Instr->getOperand(1)
```

<a id="sym-1907390"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6760 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6760–6760

```
6760 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907391"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6761 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6761–6761

```
6761 Возвращает Instr->getOperand(2)
```

<a id="sym-1907392"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6762 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6762–6762

```
6762 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907393"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6763 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6763–6763

```
6763 Возвращает Instr->getOperand(3)
```

<a id="sym-1907394"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6764 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectToWorld3x4::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6764–6764

```
6764 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907395"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::DxilInst_RayQuery_CommittedWorldToObject3x4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6772 · function

```
hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::DxilInst_RayQuery_CommittedWorldToObject3x4(llvm::Instruction * pInstr)
```

AST · строки 6772–6773

```
6773 Инициализирует — : Instr(pInstr)
6773 Пустое тело функции.
```

<a id="sym-1907396"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6774 · function

```
hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedWorldToObject3x4. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6774–6777

```
6775 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedWorldToObject3x4)
```

<a id="sym-1907397"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6779 · function

```
bool hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6779–6779

```
6779 Возвращает true
```

<a id="sym-1907398"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6780 · function

```
bool hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::isArgumentListValid() const
```

AST · строки 6780–6784

```
6781 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6782   Возвращает false
6783 Возвращает true
```

<a id="sym-1907399"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6786 · function

```
bool hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6786–6786

```
6786 Возвращает false
```

<a id="sym-1907400"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6794 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6794–6794

```
6794 Возвращает Instr->getOperand(1)
```

<a id="sym-1907401"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6795 · function

```
void hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6795–6795

```
6795 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907402"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::get_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6796 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::get_row() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6796–6796

```
6796 Возвращает Instr->getOperand(2)
```

<a id="sym-1907403"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::set_row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6797 · function

```
void hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::set_row(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6797–6797

```
6797 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907404"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::get_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6798 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::get_col() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6798–6798

```
6798 Возвращает Instr->getOperand(3)
```

<a id="sym-1907405"></a>

## hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::set_col

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6799 · function

```
void hlsl::DxilInst_RayQuery_CommittedWorldToObject3x4::set_col(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 6799–6799

```
6799 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907406"></a>

## hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6807 · function

```
hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque(llvm::Instruction * pInstr)
```

AST · строки 6807–6809

```
6809 Инициализирует — : Instr(pInstr)
6809 Пустое тело функции.
```

<a id="sym-1907407"></a>

## hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6810 · function

```
hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateProceduralPrimitiveNonOpaque. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6810–6814

```
6811 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateProceduralPrimitiveNonOpaque)
```

<a id="sym-1907408"></a>

## hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6816 · function

```
bool hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6816–6816

```
6816 Возвращает true
```

<a id="sym-1907409"></a>

## hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6817 · function

```
bool hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::isArgumentListValid() const
```

AST · строки 6817–6821

```
6818 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6819   Возвращает false
6820 Возвращает true
```

<a id="sym-1907410"></a>

## hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6823 · function

```
bool hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6823–6823

```
6823 Возвращает false
```

<a id="sym-1907411"></a>

## hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6829 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6829–6829

```
6829 Возвращает Instr->getOperand(1)
```

<a id="sym-1907412"></a>

## hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6830 · function

```
void hlsl::DxilInst_RayQuery_CandidateProceduralPrimitiveNonOpaque::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6830–6830

```
6830 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907413"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::DxilInst_RayQuery_CandidateTriangleFrontFace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6837 · function

```
hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::DxilInst_RayQuery_CandidateTriangleFrontFace(llvm::Instruction * pInstr)
```

AST · строки 6837–6838

```
6838 Инициализирует — : Instr(pInstr)
6838 Пустое тело функции.
```

<a id="sym-1907414"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6839 · function

```
hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateTriangleFrontFace. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6839–6842

```
6840 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateTriangleFrontFace)
```

<a id="sym-1907415"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6844 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6844–6844

```
6844 Возвращает true
```

<a id="sym-1907416"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6845 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::isArgumentListValid() const
```

AST · строки 6845–6849

```
6846 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6847   Возвращает false
6848 Возвращает true
```

<a id="sym-1907417"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6851 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6851–6851

```
6851 Возвращает false
```

<a id="sym-1907418"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6857 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6857–6857

```
6857 Возвращает Instr->getOperand(1)
```

<a id="sym-1907419"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6858 · function

```
void hlsl::DxilInst_RayQuery_CandidateTriangleFrontFace::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6858–6858

```
6858 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907420"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::DxilInst_RayQuery_CommittedTriangleFrontFace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6865 · function

```
hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::DxilInst_RayQuery_CommittedTriangleFrontFace(llvm::Instruction * pInstr)
```

AST · строки 6865–6866

```
6866 Инициализирует — : Instr(pInstr)
6866 Пустое тело функции.
```

<a id="sym-1907421"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6867 · function

```
hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedTriangleFrontFace. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6867–6870

```
6868 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedTriangleFrontFace)
```

<a id="sym-1907422"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6872 · function

```
bool hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6872–6872

```
6872 Возвращает true
```

<a id="sym-1907423"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6873 · function

```
bool hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::isArgumentListValid() const
```

AST · строки 6873–6877

```
6874 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6875   Возвращает false
6876 Возвращает true
```

<a id="sym-1907424"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6879 · function

```
bool hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6879–6879

```
6879 Возвращает false
```

<a id="sym-1907425"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6885 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6885–6885

```
6885 Возвращает Instr->getOperand(1)
```

<a id="sym-1907426"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6886 · function

```
void hlsl::DxilInst_RayQuery_CommittedTriangleFrontFace::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6886–6886

```
6886 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907427"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::DxilInst_RayQuery_CandidateTriangleBarycentrics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6893 · function

```
hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::DxilInst_RayQuery_CandidateTriangleBarycentrics(llvm::Instruction * pInstr)
```

AST · строки 6893–6894

```
6894 Инициализирует — : Instr(pInstr)
6894 Пустое тело функции.
```

<a id="sym-1907428"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6895 · function

```
hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateTriangleBarycentrics. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6895–6898

```
6896 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateTriangleBarycentrics)
```

<a id="sym-1907429"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6900 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6900–6900

```
6900 Возвращает true
```

<a id="sym-1907430"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6901 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::isArgumentListValid() const
```

AST · строки 6901–6905

```
6902 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6903   Возвращает false
6904 Возвращает true
```

<a id="sym-1907431"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6907 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6907–6907

```
6907 Возвращает false
```

<a id="sym-1907432"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6914 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6914–6914

```
6914 Возвращает Instr->getOperand(1)
```

<a id="sym-1907433"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6915 · function

```
void hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6915–6915

```
6915 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907434"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6916 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6916–6916

```
6916 Возвращает Instr->getOperand(2)
```

<a id="sym-1907435"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6917 · function

```
void hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6917–6917

```
6917 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907436"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6918 · function

```
int8_t hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::get_component_val() const
```

AST · строки 6918–6921

```
6919 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907437"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6922 · function

```
void hlsl::DxilInst_RayQuery_CandidateTriangleBarycentrics::set_component_val(int8_t val)
```

AST · строки 6922–6926

```
6923 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907438"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::DxilInst_RayQuery_CommittedTriangleBarycentrics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6933 · function

```
hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::DxilInst_RayQuery_CommittedTriangleBarycentrics(llvm::Instruction * pInstr)
```

AST · строки 6933–6934

```
6934 Инициализирует — : Instr(pInstr)
6934 Пустое тело функции.
```

<a id="sym-1907439"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6935 · function

```
hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedTriangleBarycentrics. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6935–6938

```
6936 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedTriangleBarycentrics)
```

<a id="sym-1907440"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6940 · function

```
bool hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6940–6940

```
6940 Возвращает true
```

<a id="sym-1907441"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6941 · function

```
bool hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::isArgumentListValid() const
```

AST · строки 6941–6945

```
6942 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6943   Возвращает false
6944 Возвращает true
```

<a id="sym-1907442"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6947 · function

```
bool hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6947–6947

```
6947 Возвращает false
```

<a id="sym-1907443"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6954 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6954–6954

```
6954 Возвращает Instr->getOperand(1)
```

<a id="sym-1907444"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6955 · function

```
void hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6955–6955

```
6955 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907445"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6956 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6956–6956

```
6956 Возвращает Instr->getOperand(2)
```

<a id="sym-1907446"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6957 · function

```
void hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 6957–6957

```
6957 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907447"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6958 · function

```
int8_t hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::get_component_val() const
```

AST · строки 6958–6961

```
6959 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907448"></a>

## hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6962 · function

```
void hlsl::DxilInst_RayQuery_CommittedTriangleBarycentrics::set_component_val(int8_t val)
```

AST · строки 6962–6966

```
6963 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907449"></a>

## hlsl::DxilInst_RayQuery_RayFlags::DxilInst_RayQuery_RayFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6973 · function

```
hlsl::DxilInst_RayQuery_RayFlags::DxilInst_RayQuery_RayFlags(llvm::Instruction * pInstr)
```

AST · строки 6973–6973

```
6973 Инициализирует — : Instr(pInstr)
6973 Пустое тело функции.
```

<a id="sym-1907450"></a>

## hlsl::DxilInst_RayQuery_RayFlags::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6974 · function

```
hlsl::DxilInst_RayQuery_RayFlags::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RayQuery_RayFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6974–6977

```
6975 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RayQuery_RayFlags)
```

<a id="sym-1907451"></a>

## hlsl::DxilInst_RayQuery_RayFlags::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6979 · function

```
bool hlsl::DxilInst_RayQuery_RayFlags::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6979–6979

```
6979 Возвращает true
```

<a id="sym-1907452"></a>

## hlsl::DxilInst_RayQuery_RayFlags::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6980 · function

```
bool hlsl::DxilInst_RayQuery_RayFlags::isArgumentListValid() const
```

AST · строки 6980–6984

```
6981 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
6982   Возвращает false
6983 Возвращает true
```

<a id="sym-1907453"></a>

## hlsl::DxilInst_RayQuery_RayFlags::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6986 · function

```
bool hlsl::DxilInst_RayQuery_RayFlags::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6986–6986

```
6986 Возвращает false
```

<a id="sym-1907454"></a>

## hlsl::DxilInst_RayQuery_RayFlags::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6992 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_RayFlags::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6992–6992

```
6992 Возвращает Instr->getOperand(1)
```

<a id="sym-1907455"></a>

## hlsl::DxilInst_RayQuery_RayFlags::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 6993 · function

```
void hlsl::DxilInst_RayQuery_RayFlags::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 6993–6993

```
6993 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907456"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::DxilInst_RayQuery_WorldRayOrigin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7000 · function

```
hlsl::DxilInst_RayQuery_WorldRayOrigin::DxilInst_RayQuery_WorldRayOrigin(llvm::Instruction * pInstr)
```

AST · строки 7000–7000

```
7000 Инициализирует — : Instr(pInstr)
7000 Пустое тело функции.
```

<a id="sym-1907457"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7001 · function

```
hlsl::DxilInst_RayQuery_WorldRayOrigin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_WorldRayOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7001–7004

```
7002 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_WorldRayOrigin)
```

<a id="sym-1907458"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7006 · function

```
bool hlsl::DxilInst_RayQuery_WorldRayOrigin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7006–7006

```
7006 Возвращает true
```

<a id="sym-1907459"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7007 · function

```
bool hlsl::DxilInst_RayQuery_WorldRayOrigin::isArgumentListValid() const
```

AST · строки 7007–7011

```
7008 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7009   Возвращает false
7010 Возвращает true
```

<a id="sym-1907460"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7013 · function

```
bool hlsl::DxilInst_RayQuery_WorldRayOrigin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7013–7013

```
7013 Возвращает false
```

<a id="sym-1907461"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7020 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_WorldRayOrigin::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7020–7020

```
7020 Возвращает Instr->getOperand(1)
```

<a id="sym-1907462"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7021 · function

```
void hlsl::DxilInst_RayQuery_WorldRayOrigin::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7021–7021

```
7021 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907463"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7022 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_WorldRayOrigin::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7022–7022

```
7022 Возвращает Instr->getOperand(2)
```

<a id="sym-1907464"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7023 · function

```
void hlsl::DxilInst_RayQuery_WorldRayOrigin::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7023–7023

```
7023 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907465"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7024 · function

```
int8_t hlsl::DxilInst_RayQuery_WorldRayOrigin::get_component_val() const
```

AST · строки 7024–7027

```
7025 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907466"></a>

## hlsl::DxilInst_RayQuery_WorldRayOrigin::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7028 · function

```
void hlsl::DxilInst_RayQuery_WorldRayOrigin::set_component_val(int8_t val)
```

AST · строки 7028–7032

```
7029 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907467"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::DxilInst_RayQuery_WorldRayDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7039 · function

```
hlsl::DxilInst_RayQuery_WorldRayDirection::DxilInst_RayQuery_WorldRayDirection(llvm::Instruction * pInstr)
```

AST · строки 7039–7040

```
7040 Инициализирует — : Instr(pInstr)
7040 Пустое тело функции.
```

<a id="sym-1907468"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7041 · function

```
hlsl::DxilInst_RayQuery_WorldRayDirection::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_WorldRayDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7041–7044

```
7042 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_WorldRayDirection)
```

<a id="sym-1907469"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7046 · function

```
bool hlsl::DxilInst_RayQuery_WorldRayDirection::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7046–7046

```
7046 Возвращает true
```

<a id="sym-1907470"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7047 · function

```
bool hlsl::DxilInst_RayQuery_WorldRayDirection::isArgumentListValid() const
```

AST · строки 7047–7051

```
7048 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7049   Возвращает false
7050 Возвращает true
```

<a id="sym-1907471"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7053 · function

```
bool hlsl::DxilInst_RayQuery_WorldRayDirection::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7053–7053

```
7053 Возвращает false
```

<a id="sym-1907472"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7060 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_WorldRayDirection::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7060–7060

```
7060 Возвращает Instr->getOperand(1)
```

<a id="sym-1907473"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7061 · function

```
void hlsl::DxilInst_RayQuery_WorldRayDirection::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7061–7061

```
7061 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907474"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7062 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_WorldRayDirection::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7062–7062

```
7062 Возвращает Instr->getOperand(2)
```

<a id="sym-1907475"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7063 · function

```
void hlsl::DxilInst_RayQuery_WorldRayDirection::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7063–7063

```
7063 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907476"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7064 · function

```
int8_t hlsl::DxilInst_RayQuery_WorldRayDirection::get_component_val() const
```

AST · строки 7064–7067

```
7065 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907477"></a>

## hlsl::DxilInst_RayQuery_WorldRayDirection::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7068 · function

```
void hlsl::DxilInst_RayQuery_WorldRayDirection::set_component_val(int8_t val)
```

AST · строки 7068–7072

```
7069 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907478"></a>

## hlsl::DxilInst_RayQuery_RayTMin::DxilInst_RayQuery_RayTMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7080 · function

```
hlsl::DxilInst_RayQuery_RayTMin::DxilInst_RayQuery_RayTMin(llvm::Instruction * pInstr)
```

AST · строки 7080–7080

```
7080 Инициализирует — : Instr(pInstr)
7080 Пустое тело функции.
```

<a id="sym-1907479"></a>

## hlsl::DxilInst_RayQuery_RayTMin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7081 · function

```
hlsl::DxilInst_RayQuery_RayTMin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::RayQuery_RayTMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7081–7084

```
7082 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::RayQuery_RayTMin)
```

<a id="sym-1907480"></a>

## hlsl::DxilInst_RayQuery_RayTMin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7086 · function

```
bool hlsl::DxilInst_RayQuery_RayTMin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7086–7086

```
7086 Возвращает true
```

<a id="sym-1907481"></a>

## hlsl::DxilInst_RayQuery_RayTMin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7087 · function

```
bool hlsl::DxilInst_RayQuery_RayTMin::isArgumentListValid() const
```

AST · строки 7087–7091

```
7088 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7089   Возвращает false
7090 Возвращает true
```

<a id="sym-1907482"></a>

## hlsl::DxilInst_RayQuery_RayTMin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7093 · function

```
bool hlsl::DxilInst_RayQuery_RayTMin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7093–7093

```
7093 Возвращает false
```

<a id="sym-1907483"></a>

## hlsl::DxilInst_RayQuery_RayTMin::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7099 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_RayTMin::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7099–7099

```
7099 Возвращает Instr->getOperand(1)
```

<a id="sym-1907484"></a>

## hlsl::DxilInst_RayQuery_RayTMin::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7100 · function

```
void hlsl::DxilInst_RayQuery_RayTMin::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7100–7100

```
7100 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907485"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleRayT::DxilInst_RayQuery_CandidateTriangleRayT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7108 · function

```
hlsl::DxilInst_RayQuery_CandidateTriangleRayT::DxilInst_RayQuery_CandidateTriangleRayT(llvm::Instruction * pInstr)
```

AST · строки 7108–7109

```
7109 Инициализирует — : Instr(pInstr)
7109 Пустое тело функции.
```

<a id="sym-1907486"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleRayT::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7110 · function

```
hlsl::DxilInst_RayQuery_CandidateTriangleRayT::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateTriangleRayT. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7110–7113

```
7111 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateTriangleRayT)
```

<a id="sym-1907487"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleRayT::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7115 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleRayT::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7115–7115

```
7115 Возвращает true
```

<a id="sym-1907488"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleRayT::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7116 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleRayT::isArgumentListValid() const
```

AST · строки 7116–7120

```
7117 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7118   Возвращает false
7119 Возвращает true
```

<a id="sym-1907489"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleRayT::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7122 · function

```
bool hlsl::DxilInst_RayQuery_CandidateTriangleRayT::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7122–7122

```
7122 Возвращает false
```

<a id="sym-1907490"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleRayT::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7128 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateTriangleRayT::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7128–7128

```
7128 Возвращает Instr->getOperand(1)
```

<a id="sym-1907491"></a>

## hlsl::DxilInst_RayQuery_CandidateTriangleRayT::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7129 · function

```
void hlsl::DxilInst_RayQuery_CandidateTriangleRayT::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7129–7129

```
7129 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907492"></a>

## hlsl::DxilInst_RayQuery_CommittedRayT::DxilInst_RayQuery_CommittedRayT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7137 · function

```
hlsl::DxilInst_RayQuery_CommittedRayT::DxilInst_RayQuery_CommittedRayT(llvm::Instruction * pInstr)
```

AST · строки 7137–7137

```
7137 Инициализирует — : Instr(pInstr)
7137 Пустое тело функции.
```

<a id="sym-1907493"></a>

## hlsl::DxilInst_RayQuery_CommittedRayT::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7138 · function

```
hlsl::DxilInst_RayQuery_CommittedRayT::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedRayT. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7138–7141

```
7139 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedRayT)
```

<a id="sym-1907494"></a>

## hlsl::DxilInst_RayQuery_CommittedRayT::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7143 · function

```
bool hlsl::DxilInst_RayQuery_CommittedRayT::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7143–7143

```
7143 Возвращает true
```

<a id="sym-1907495"></a>

## hlsl::DxilInst_RayQuery_CommittedRayT::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7144 · function

```
bool hlsl::DxilInst_RayQuery_CommittedRayT::isArgumentListValid() const
```

AST · строки 7144–7148

```
7145 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7146   Возвращает false
7147 Возвращает true
```

<a id="sym-1907496"></a>

## hlsl::DxilInst_RayQuery_CommittedRayT::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7150 · function

```
bool hlsl::DxilInst_RayQuery_CommittedRayT::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7150–7150

```
7150 Возвращает false
```

<a id="sym-1907497"></a>

## hlsl::DxilInst_RayQuery_CommittedRayT::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7156 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedRayT::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7156–7156

```
7156 Возвращает Instr->getOperand(1)
```

<a id="sym-1907498"></a>

## hlsl::DxilInst_RayQuery_CommittedRayT::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7157 · function

```
void hlsl::DxilInst_RayQuery_CommittedRayT::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7157–7157

```
7157 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907499"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceIndex::DxilInst_RayQuery_CandidateInstanceIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7164 · function

```
hlsl::DxilInst_RayQuery_CandidateInstanceIndex::DxilInst_RayQuery_CandidateInstanceIndex(llvm::Instruction * pInstr)
```

AST · строки 7164–7165

```
7165 Инициализирует — : Instr(pInstr)
7165 Пустое тело функции.
```

<a id="sym-1907500"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7166 · function

```
hlsl::DxilInst_RayQuery_CandidateInstanceIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateInstanceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7166–7169

```
7167 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateInstanceIndex)
```

<a id="sym-1907501"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7171 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7171–7171

```
7171 Возвращает true
```

<a id="sym-1907502"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7172 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceIndex::isArgumentListValid() const
```

AST · строки 7172–7176

```
7173 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7174   Возвращает false
7175 Возвращает true
```

<a id="sym-1907503"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7178 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7178–7178

```
7178 Возвращает false
```

<a id="sym-1907504"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7184 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateInstanceIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7184–7184

```
7184 Возвращает Instr->getOperand(1)
```

<a id="sym-1907505"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7185 · function

```
void hlsl::DxilInst_RayQuery_CandidateInstanceIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7185–7185

```
7185 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907506"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceID::DxilInst_RayQuery_CandidateInstanceID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7192 · function

```
hlsl::DxilInst_RayQuery_CandidateInstanceID::DxilInst_RayQuery_CandidateInstanceID(llvm::Instruction * pInstr)
```

AST · строки 7192–7193

```
7193 Инициализирует — : Instr(pInstr)
7193 Пустое тело функции.
```

<a id="sym-1907507"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceID::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7194 · function

```
hlsl::DxilInst_RayQuery_CandidateInstanceID::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateInstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7194–7197

```
7195 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateInstanceID)
```

<a id="sym-1907508"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceID::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7199 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceID::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7199–7199

```
7199 Возвращает true
```

<a id="sym-1907509"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceID::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7200 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceID::isArgumentListValid() const
```

AST · строки 7200–7204

```
7201 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7202   Возвращает false
7203 Возвращает true
```

<a id="sym-1907510"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceID::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7206 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceID::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7206–7206

```
7206 Возвращает false
```

<a id="sym-1907511"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceID::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7212 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateInstanceID::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7212–7212

```
7212 Возвращает Instr->getOperand(1)
```

<a id="sym-1907512"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceID::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7213 · function

```
void hlsl::DxilInst_RayQuery_CandidateInstanceID::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7213–7213

```
7213 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907513"></a>

## hlsl::DxilInst_RayQuery_CandidateGeometryIndex::DxilInst_RayQuery_CandidateGeometryIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7220 · function

```
hlsl::DxilInst_RayQuery_CandidateGeometryIndex::DxilInst_RayQuery_CandidateGeometryIndex(llvm::Instruction * pInstr)
```

AST · строки 7220–7221

```
7221 Инициализирует — : Instr(pInstr)
7221 Пустое тело функции.
```

<a id="sym-1907514"></a>

## hlsl::DxilInst_RayQuery_CandidateGeometryIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7222 · function

```
hlsl::DxilInst_RayQuery_CandidateGeometryIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateGeometryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7222–7225

```
7223 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateGeometryIndex)
```

<a id="sym-1907515"></a>

## hlsl::DxilInst_RayQuery_CandidateGeometryIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7227 · function

```
bool hlsl::DxilInst_RayQuery_CandidateGeometryIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7227–7227

```
7227 Возвращает true
```

<a id="sym-1907516"></a>

## hlsl::DxilInst_RayQuery_CandidateGeometryIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7228 · function

```
bool hlsl::DxilInst_RayQuery_CandidateGeometryIndex::isArgumentListValid() const
```

AST · строки 7228–7232

```
7229 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7230   Возвращает false
7231 Возвращает true
```

<a id="sym-1907517"></a>

## hlsl::DxilInst_RayQuery_CandidateGeometryIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7234 · function

```
bool hlsl::DxilInst_RayQuery_CandidateGeometryIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7234–7234

```
7234 Возвращает false
```

<a id="sym-1907518"></a>

## hlsl::DxilInst_RayQuery_CandidateGeometryIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7240 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateGeometryIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7240–7240

```
7240 Возвращает Instr->getOperand(1)
```

<a id="sym-1907519"></a>

## hlsl::DxilInst_RayQuery_CandidateGeometryIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7241 · function

```
void hlsl::DxilInst_RayQuery_CandidateGeometryIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7241–7241

```
7241 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907520"></a>

## hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::DxilInst_RayQuery_CandidatePrimitiveIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7248 · function

```
hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::DxilInst_RayQuery_CandidatePrimitiveIndex(llvm::Instruction * pInstr)
```

AST · строки 7248–7249

```
7249 Инициализирует — : Instr(pInstr)
7249 Пустое тело функции.
```

<a id="sym-1907521"></a>

## hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7250 · function

```
hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidatePrimitiveIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7250–7253

```
7251 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidatePrimitiveIndex)
```

<a id="sym-1907522"></a>

## hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7255 · function

```
bool hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7255–7255

```
7255 Возвращает true
```

<a id="sym-1907523"></a>

## hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7256 · function

```
bool hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::isArgumentListValid() const
```

AST · строки 7256–7260

```
7257 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7258   Возвращает false
7259 Возвращает true
```

<a id="sym-1907524"></a>

## hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7262 · function

```
bool hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7262–7262

```
7262 Возвращает false
```

<a id="sym-1907525"></a>

## hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7268 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7268–7268

```
7268 Возвращает Instr->getOperand(1)
```

<a id="sym-1907526"></a>

## hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7269 · function

```
void hlsl::DxilInst_RayQuery_CandidatePrimitiveIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7269–7269

```
7269 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907527"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::DxilInst_RayQuery_CandidateObjectRayOrigin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7276 · function

```
hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::DxilInst_RayQuery_CandidateObjectRayOrigin(llvm::Instruction * pInstr)
```

AST · строки 7276–7277

```
7277 Инициализирует — : Instr(pInstr)
7277 Пустое тело функции.
```

<a id="sym-1907528"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7278 · function

```
hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateObjectRayOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7278–7281

```
7279 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateObjectRayOrigin)
```

<a id="sym-1907529"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7283 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7283–7283

```
7283 Возвращает true
```

<a id="sym-1907530"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7284 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::isArgumentListValid() const
```

AST · строки 7284–7288

```
7285 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7286   Возвращает false
7287 Возвращает true
```

<a id="sym-1907531"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7290 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7290–7290

```
7290 Возвращает false
```

<a id="sym-1907532"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7297 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7297–7297

```
7297 Возвращает Instr->getOperand(1)
```

<a id="sym-1907533"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7298 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7298–7298

```
7298 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907534"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7299 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7299–7299

```
7299 Возвращает Instr->getOperand(2)
```

<a id="sym-1907535"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7300 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7300–7300

```
7300 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907536"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7301 · function

```
int8_t hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::get_component_val() const
```

AST · строки 7301–7304

```
7302 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907537"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7305 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectRayOrigin::set_component_val(int8_t val)
```

AST · строки 7305–7309

```
7306 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907538"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::DxilInst_RayQuery_CandidateObjectRayDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7316 · function

```
hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::DxilInst_RayQuery_CandidateObjectRayDirection(llvm::Instruction * pInstr)
```

AST · строки 7316–7317

```
7317 Инициализирует — : Instr(pInstr)
7317 Пустое тело функции.
```

<a id="sym-1907539"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7318 · function

```
hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CandidateObjectRayDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7318–7321

```
7319 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CandidateObjectRayDirection)
```

<a id="sym-1907540"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7323 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7323–7323

```
7323 Возвращает true
```

<a id="sym-1907541"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7324 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::isArgumentListValid() const
```

AST · строки 7324–7328

```
7325 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7326   Возвращает false
7327 Возвращает true
```

<a id="sym-1907542"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7330 · function

```
bool hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7330–7330

```
7330 Возвращает false
```

<a id="sym-1907543"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7337 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7337–7337

```
7337 Возвращает Instr->getOperand(1)
```

<a id="sym-1907544"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7338 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7338–7338

```
7338 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907545"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7339 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7339–7339

```
7339 Возвращает Instr->getOperand(2)
```

<a id="sym-1907546"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7340 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7340–7340

```
7340 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907547"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7341 · function

```
int8_t hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::get_component_val() const
```

AST · строки 7341–7344

```
7342 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907548"></a>

## hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7345 · function

```
void hlsl::DxilInst_RayQuery_CandidateObjectRayDirection::set_component_val(int8_t val)
```

AST · строки 7345–7349

```
7346 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907549"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceIndex::DxilInst_RayQuery_CommittedInstanceIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7356 · function

```
hlsl::DxilInst_RayQuery_CommittedInstanceIndex::DxilInst_RayQuery_CommittedInstanceIndex(llvm::Instruction * pInstr)
```

AST · строки 7356–7357

```
7357 Инициализирует — : Instr(pInstr)
7357 Пустое тело функции.
```

<a id="sym-1907550"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7358 · function

```
hlsl::DxilInst_RayQuery_CommittedInstanceIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedInstanceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7358–7361

```
7359 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedInstanceIndex)
```

<a id="sym-1907551"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7363 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7363–7363

```
7363 Возвращает true
```

<a id="sym-1907552"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7364 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceIndex::isArgumentListValid() const
```

AST · строки 7364–7368

```
7365 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7366   Возвращает false
7367 Возвращает true
```

<a id="sym-1907553"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7370 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7370–7370

```
7370 Возвращает false
```

<a id="sym-1907554"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7376 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedInstanceIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7376–7376

```
7376 Возвращает Instr->getOperand(1)
```

<a id="sym-1907555"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7377 · function

```
void hlsl::DxilInst_RayQuery_CommittedInstanceIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7377–7377

```
7377 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907556"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceID::DxilInst_RayQuery_CommittedInstanceID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7384 · function

```
hlsl::DxilInst_RayQuery_CommittedInstanceID::DxilInst_RayQuery_CommittedInstanceID(llvm::Instruction * pInstr)
```

AST · строки 7384–7385

```
7385 Инициализирует — : Instr(pInstr)
7385 Пустое тело функции.
```

<a id="sym-1907557"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceID::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7386 · function

```
hlsl::DxilInst_RayQuery_CommittedInstanceID::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedInstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7386–7389

```
7387 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedInstanceID)
```

<a id="sym-1907558"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceID::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7391 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceID::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7391–7391

```
7391 Возвращает true
```

<a id="sym-1907559"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceID::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7392 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceID::isArgumentListValid() const
```

AST · строки 7392–7396

```
7393 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7394   Возвращает false
7395 Возвращает true
```

<a id="sym-1907560"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceID::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7398 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceID::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7398–7398

```
7398 Возвращает false
```

<a id="sym-1907561"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceID::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7404 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedInstanceID::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7404–7404

```
7404 Возвращает Instr->getOperand(1)
```

<a id="sym-1907562"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceID::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7405 · function

```
void hlsl::DxilInst_RayQuery_CommittedInstanceID::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7405–7405

```
7405 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907563"></a>

## hlsl::DxilInst_RayQuery_CommittedGeometryIndex::DxilInst_RayQuery_CommittedGeometryIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7412 · function

```
hlsl::DxilInst_RayQuery_CommittedGeometryIndex::DxilInst_RayQuery_CommittedGeometryIndex(llvm::Instruction * pInstr)
```

AST · строки 7412–7413

```
7413 Инициализирует — : Instr(pInstr)
7413 Пустое тело функции.
```

<a id="sym-1907564"></a>

## hlsl::DxilInst_RayQuery_CommittedGeometryIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7414 · function

```
hlsl::DxilInst_RayQuery_CommittedGeometryIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedGeometryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7414–7417

```
7415 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedGeometryIndex)
```

<a id="sym-1907565"></a>

## hlsl::DxilInst_RayQuery_CommittedGeometryIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7419 · function

```
bool hlsl::DxilInst_RayQuery_CommittedGeometryIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7419–7419

```
7419 Возвращает true
```

<a id="sym-1907566"></a>

## hlsl::DxilInst_RayQuery_CommittedGeometryIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7420 · function

```
bool hlsl::DxilInst_RayQuery_CommittedGeometryIndex::isArgumentListValid() const
```

AST · строки 7420–7424

```
7421 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7422   Возвращает false
7423 Возвращает true
```

<a id="sym-1907567"></a>

## hlsl::DxilInst_RayQuery_CommittedGeometryIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7426 · function

```
bool hlsl::DxilInst_RayQuery_CommittedGeometryIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7426–7426

```
7426 Возвращает false
```

<a id="sym-1907568"></a>

## hlsl::DxilInst_RayQuery_CommittedGeometryIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7432 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedGeometryIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7432–7432

```
7432 Возвращает Instr->getOperand(1)
```

<a id="sym-1907569"></a>

## hlsl::DxilInst_RayQuery_CommittedGeometryIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7433 · function

```
void hlsl::DxilInst_RayQuery_CommittedGeometryIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7433–7433

```
7433 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907570"></a>

## hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::DxilInst_RayQuery_CommittedPrimitiveIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7440 · function

```
hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::DxilInst_RayQuery_CommittedPrimitiveIndex(llvm::Instruction * pInstr)
```

AST · строки 7440–7441

```
7441 Инициализирует — : Instr(pInstr)
7441 Пустое тело функции.
```

<a id="sym-1907571"></a>

## hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7442 · function

```
hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedPrimitiveIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7442–7445

```
7443 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedPrimitiveIndex)
```

<a id="sym-1907572"></a>

## hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7447 · function

```
bool hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7447–7447

```
7447 Возвращает true
```

<a id="sym-1907573"></a>

## hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7448 · function

```
bool hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::isArgumentListValid() const
```

AST · строки 7448–7452

```
7449 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7450   Возвращает false
7451 Возвращает true
```

<a id="sym-1907574"></a>

## hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7454 · function

```
bool hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7454–7454

```
7454 Возвращает false
```

<a id="sym-1907575"></a>

## hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7460 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7460–7460

```
7460 Возвращает Instr->getOperand(1)
```

<a id="sym-1907576"></a>

## hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7461 · function

```
void hlsl::DxilInst_RayQuery_CommittedPrimitiveIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7461–7461

```
7461 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907577"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::DxilInst_RayQuery_CommittedObjectRayOrigin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7468 · function

```
hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::DxilInst_RayQuery_CommittedObjectRayOrigin(llvm::Instruction * pInstr)
```

AST · строки 7468–7469

```
7469 Инициализирует — : Instr(pInstr)
7469 Пустое тело функции.
```

<a id="sym-1907578"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7470 · function

```
hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedObjectRayOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7470–7473

```
7471 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedObjectRayOrigin)
```

<a id="sym-1907579"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7475 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7475–7475

```
7475 Возвращает true
```

<a id="sym-1907580"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7476 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::isArgumentListValid() const
```

AST · строки 7476–7480

```
7477 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7478   Возвращает false
7479 Возвращает true
```

<a id="sym-1907581"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7482 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7482–7482

```
7482 Возвращает false
```

<a id="sym-1907582"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7489 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7489–7489

```
7489 Возвращает Instr->getOperand(1)
```

<a id="sym-1907583"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7490 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7490–7490

```
7490 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907584"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7491 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7491–7491

```
7491 Возвращает Instr->getOperand(2)
```

<a id="sym-1907585"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7492 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7492–7492

```
7492 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907586"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7493 · function

```
int8_t hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::get_component_val() const
```

AST · строки 7493–7496

```
7494 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907587"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7497 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectRayOrigin::set_component_val(int8_t val)
```

AST · строки 7497–7501

```
7498 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907588"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::DxilInst_RayQuery_CommittedObjectRayDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7508 · function

```
hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::DxilInst_RayQuery_CommittedObjectRayDirection(llvm::Instruction * pInstr)
```

AST · строки 7508–7509

```
7509 Инициализирует — : Instr(pInstr)
7509 Пустое тело функции.
```

<a id="sym-1907589"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7510 · function

```
hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::RayQuery_CommittedObjectRayDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7510–7513

```
7511 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::RayQuery_CommittedObjectRayDirection)
```

<a id="sym-1907590"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7515 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7515–7515

```
7515 Возвращает true
```

<a id="sym-1907591"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7516 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::isArgumentListValid() const
```

AST · строки 7516–7520

```
7517 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7518   Возвращает false
7519 Возвращает true
```

<a id="sym-1907592"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7522 · function

```
bool hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7522–7522

```
7522 Возвращает false
```

<a id="sym-1907593"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7529 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7529–7529

```
7529 Возвращает Instr->getOperand(1)
```

<a id="sym-1907594"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7530 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7530–7530

```
7530 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907595"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7531 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7531–7531

```
7531 Возвращает Instr->getOperand(2)
```

<a id="sym-1907596"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7532 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7532–7532

```
7532 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907597"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::get_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7533 · function

```
int8_t hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::get_component_val() const
```

AST · строки 7533–7536

```
7534 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907598"></a>

## hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::set_component_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7537 · function

```
void hlsl::DxilInst_RayQuery_CommittedObjectRayDirection::set_component_val(int8_t val)
```

AST · строки 7537–7541

```
7538 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907599"></a>

## hlsl::DxilInst_GeometryIndex::DxilInst_GeometryIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7549 · function

```
hlsl::DxilInst_GeometryIndex::DxilInst_GeometryIndex(llvm::Instruction * pInstr)
```

AST · строки 7549–7549

```
7549 Инициализирует — : Instr(pInstr)
7549 Пустое тело функции.
```

<a id="sym-1907600"></a>

## hlsl::DxilInst_GeometryIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7550 · function

```
hlsl::DxilInst_GeometryIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::GeometryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7550–7553

```
7551 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::GeometryIndex)
```

<a id="sym-1907601"></a>

## hlsl::DxilInst_GeometryIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7555 · function

```
bool hlsl::DxilInst_GeometryIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7555–7555

```
7555 Возвращает true
```

<a id="sym-1907602"></a>

## hlsl::DxilInst_GeometryIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7556 · function

```
bool hlsl::DxilInst_GeometryIndex::isArgumentListValid() const
```

AST · строки 7556–7560

```
7557 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7558   Возвращает false
7559 Возвращает true
```

<a id="sym-1907603"></a>

## hlsl::DxilInst_GeometryIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7562 · function

```
bool hlsl::DxilInst_GeometryIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7562–7562

```
7562 Возвращает false
```

<a id="sym-1907604"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7569 · function

```
hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex(llvm::Instruction * pInstr)
```

AST · строки 7569–7571

```
7571 Инициализирует — : Instr(pInstr)
7571 Пустое тело функции.
```

<a id="sym-1907605"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7572 · function

```
hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode:: RayQuery_CandidateInstanceContributionToHitGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7572–7576

```
7573 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode:: RayQuery_CandidateInstanceContributionToHitGroupIndex)
```

<a id="sym-1907606"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7578 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7578–7578

```
7578 Возвращает true
```

<a id="sym-1907607"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7579 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::isArgumentListValid() const
```

AST · строки 7579–7583

```
7580 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7581   Возвращает false
7582 Возвращает true
```

<a id="sym-1907608"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7585 · function

```
bool hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7585–7585

```
7585 Возвращает false
```

<a id="sym-1907609"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7591 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7591–7591

```
7591 Возвращает Instr->getOperand(1)
```

<a id="sym-1907610"></a>

## hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7592 · function

```
void hlsl::DxilInst_RayQuery_CandidateInstanceContributionToHitGroupIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7592–7592

```
7592 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907611"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7599 · function

```
hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex(llvm::Instruction * pInstr)
```

AST · строки 7599–7601

```
7601 Инициализирует — : Instr(pInstr)
7601 Пустое тело функции.
```

<a id="sym-1907612"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7602 · function

```
hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode:: RayQuery_CommittedInstanceContributionToHitGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7602–7606

```
7603 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode:: RayQuery_CommittedInstanceContributionToHitGroupIndex)
```

<a id="sym-1907613"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7608 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7608–7608

```
7608 Возвращает true
```

<a id="sym-1907614"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7609 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::isArgumentListValid() const
```

AST · строки 7609–7613

```
7610 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7611   Возвращает false
7612 Возвращает true
```

<a id="sym-1907615"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7615 · function

```
bool hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7615–7615

```
7615 Возвращает false
```

<a id="sym-1907616"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::get_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7621 · function

```
llvm::Value * hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::get_rayQueryHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7621–7621

```
7621 Возвращает Instr->getOperand(1)
```

<a id="sym-1907617"></a>

## hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::set_rayQueryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7622 · function

```
void hlsl::DxilInst_RayQuery_CommittedInstanceContributionToHitGroupIndex::set_rayQueryHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7622–7622

```
7622 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907618"></a>

## hlsl::DxilInst_AnnotateHandle::DxilInst_AnnotateHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7629 · function

```
hlsl::DxilInst_AnnotateHandle::DxilInst_AnnotateHandle(llvm::Instruction * pInstr)
```

AST · строки 7629–7629

```
7629 Инициализирует — : Instr(pInstr)
7629 Пустое тело функции.
```

<a id="sym-1907619"></a>

## hlsl::DxilInst_AnnotateHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7630 · function

```
hlsl::DxilInst_AnnotateHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::AnnotateHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7630–7633

```
7631 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::AnnotateHandle)
```

<a id="sym-1907620"></a>

## hlsl::DxilInst_AnnotateHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7635 · function

```
bool hlsl::DxilInst_AnnotateHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7635–7635

```
7635 Возвращает true
```

<a id="sym-1907621"></a>

## hlsl::DxilInst_AnnotateHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7636 · function

```
bool hlsl::DxilInst_AnnotateHandle::isArgumentListValid() const
```

AST · строки 7636–7640

```
7637 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7638   Возвращает false
7639 Возвращает true
```

<a id="sym-1907622"></a>

## hlsl::DxilInst_AnnotateHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7642 · function

```
bool hlsl::DxilInst_AnnotateHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7642–7642

```
7642 Возвращает false
```

<a id="sym-1907623"></a>

## hlsl::DxilInst_AnnotateHandle::get_res

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7649 · function

```
llvm::Value * hlsl::DxilInst_AnnotateHandle::get_res() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7649–7649

```
7649 Возвращает Instr->getOperand(1)
```

<a id="sym-1907624"></a>

## hlsl::DxilInst_AnnotateHandle::set_res

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7650 · function

```
void hlsl::DxilInst_AnnotateHandle::set_res(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7650–7650

```
7650 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907625"></a>

## hlsl::DxilInst_AnnotateHandle::get_props

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7651 · function

```
llvm::Value * hlsl::DxilInst_AnnotateHandle::get_props() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7651–7651

```
7651 Возвращает Instr->getOperand(2)
```

<a id="sym-1907626"></a>

## hlsl::DxilInst_AnnotateHandle::set_props

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7652 · function

```
void hlsl::DxilInst_AnnotateHandle::set_props(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7652–7652

```
7652 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907627"></a>

## hlsl::DxilInst_CreateHandleFromBinding::DxilInst_CreateHandleFromBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7659 · function

```
hlsl::DxilInst_CreateHandleFromBinding::DxilInst_CreateHandleFromBinding(llvm::Instruction * pInstr)
```

AST · строки 7659–7659

```
7659 Инициализирует — : Instr(pInstr)
7659 Пустое тело функции.
```

<a id="sym-1907628"></a>

## hlsl::DxilInst_CreateHandleFromBinding::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7660 · function

```
hlsl::DxilInst_CreateHandleFromBinding::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::CreateHandleFromBinding. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7660–7663

```
7661 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::CreateHandleFromBinding)
```

<a id="sym-1907629"></a>

## hlsl::DxilInst_CreateHandleFromBinding::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7665 · function

```
bool hlsl::DxilInst_CreateHandleFromBinding::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7665–7665

```
7665 Возвращает true
```

<a id="sym-1907630"></a>

## hlsl::DxilInst_CreateHandleFromBinding::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7666 · function

```
bool hlsl::DxilInst_CreateHandleFromBinding::isArgumentListValid() const
```

AST · строки 7666–7670

```
7667 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7668   Возвращает false
7669 Возвращает true
```

<a id="sym-1907631"></a>

## hlsl::DxilInst_CreateHandleFromBinding::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7672 · function

```
bool hlsl::DxilInst_CreateHandleFromBinding::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7672–7672

```
7672 Возвращает false
```

<a id="sym-1907632"></a>

## hlsl::DxilInst_CreateHandleFromBinding::get_bind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7680 · function

```
llvm::Value * hlsl::DxilInst_CreateHandleFromBinding::get_bind() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7680–7680

```
7680 Возвращает Instr->getOperand(1)
```

<a id="sym-1907633"></a>

## hlsl::DxilInst_CreateHandleFromBinding::set_bind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7681 · function

```
void hlsl::DxilInst_CreateHandleFromBinding::set_bind(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7681–7681

```
7681 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907634"></a>

## hlsl::DxilInst_CreateHandleFromBinding::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7682 · function

```
llvm::Value * hlsl::DxilInst_CreateHandleFromBinding::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7682–7682

```
7682 Возвращает Instr->getOperand(2)
```

<a id="sym-1907635"></a>

## hlsl::DxilInst_CreateHandleFromBinding::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7683 · function

```
void hlsl::DxilInst_CreateHandleFromBinding::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7683–7683

```
7683 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907636"></a>

## hlsl::DxilInst_CreateHandleFromBinding::get_nonUniformIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7684 · function

```
llvm::Value * hlsl::DxilInst_CreateHandleFromBinding::get_nonUniformIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7684–7684

```
7684 Возвращает Instr->getOperand(3)
```

<a id="sym-1907637"></a>

## hlsl::DxilInst_CreateHandleFromBinding::set_nonUniformIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7685 · function

```
void hlsl::DxilInst_CreateHandleFromBinding::set_nonUniformIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 7685–7685

```
7685 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907638"></a>

## hlsl::DxilInst_CreateHandleFromBinding::get_nonUniformIndex_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7686 · function

```
bool hlsl::DxilInst_CreateHandleFromBinding::get_nonUniformIndex_val() const
```

AST · строки 7686–7689

```
7687 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(3)) ->getZExtValue())
```

<a id="sym-1907639"></a>

## hlsl::DxilInst_CreateHandleFromBinding::set_nonUniformIndex_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7690 · function

```
void hlsl::DxilInst_CreateHandleFromBinding::set_nonUniformIndex_val(bool val)
```

AST · строки 7690–7694

```
7691 Вызывает Instr->setOperand(3, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907640"></a>

## hlsl::DxilInst_CreateHandleFromHeap::DxilInst_CreateHandleFromHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7701 · function

```
hlsl::DxilInst_CreateHandleFromHeap::DxilInst_CreateHandleFromHeap(llvm::Instruction * pInstr)
```

AST · строки 7701–7701

```
7701 Инициализирует — : Instr(pInstr)
7701 Пустое тело функции.
```

<a id="sym-1907641"></a>

## hlsl::DxilInst_CreateHandleFromHeap::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7702 · function

```
hlsl::DxilInst_CreateHandleFromHeap::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::CreateHandleFromHeap. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7702–7705

```
7703 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::CreateHandleFromHeap)
```

<a id="sym-1907642"></a>

## hlsl::DxilInst_CreateHandleFromHeap::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7707 · function

```
bool hlsl::DxilInst_CreateHandleFromHeap::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7707–7707

```
7707 Возвращает true
```

<a id="sym-1907643"></a>

## hlsl::DxilInst_CreateHandleFromHeap::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7708 · function

```
bool hlsl::DxilInst_CreateHandleFromHeap::isArgumentListValid() const
```

AST · строки 7708–7712

```
7709 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7710   Возвращает false
7711 Возвращает true
```

<a id="sym-1907644"></a>

## hlsl::DxilInst_CreateHandleFromHeap::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7714 · function

```
bool hlsl::DxilInst_CreateHandleFromHeap::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7714–7714

```
7714 Возвращает false
```

<a id="sym-1907645"></a>

## hlsl::DxilInst_CreateHandleFromHeap::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7722 · function

```
llvm::Value * hlsl::DxilInst_CreateHandleFromHeap::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7722–7722

```
7722 Возвращает Instr->getOperand(1)
```

<a id="sym-1907646"></a>

## hlsl::DxilInst_CreateHandleFromHeap::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7723 · function

```
void hlsl::DxilInst_CreateHandleFromHeap::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7723–7723

```
7723 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907647"></a>

## hlsl::DxilInst_CreateHandleFromHeap::get_samplerHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7724 · function

```
llvm::Value * hlsl::DxilInst_CreateHandleFromHeap::get_samplerHeap() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7724–7724

```
7724 Возвращает Instr->getOperand(2)
```

<a id="sym-1907648"></a>

## hlsl::DxilInst_CreateHandleFromHeap::set_samplerHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7725 · function

```
void hlsl::DxilInst_CreateHandleFromHeap::set_samplerHeap(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7725–7725

```
7725 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907649"></a>

## hlsl::DxilInst_CreateHandleFromHeap::get_samplerHeap_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7726 · function

```
bool hlsl::DxilInst_CreateHandleFromHeap::get_samplerHeap_val() const
```

AST · строки 7726–7729

```
7727 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907650"></a>

## hlsl::DxilInst_CreateHandleFromHeap::set_samplerHeap_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7730 · function

```
void hlsl::DxilInst_CreateHandleFromHeap::set_samplerHeap_val(bool val)
```

AST · строки 7730–7734

```
7731 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907651"></a>

## hlsl::DxilInst_CreateHandleFromHeap::get_nonUniformIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7735 · function

```
llvm::Value * hlsl::DxilInst_CreateHandleFromHeap::get_nonUniformIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7735–7735

```
7735 Возвращает Instr->getOperand(3)
```

<a id="sym-1907652"></a>

## hlsl::DxilInst_CreateHandleFromHeap::set_nonUniformIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7736 · function

```
void hlsl::DxilInst_CreateHandleFromHeap::set_nonUniformIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 7736–7736

```
7736 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907653"></a>

## hlsl::DxilInst_CreateHandleFromHeap::get_nonUniformIndex_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7737 · function

```
bool hlsl::DxilInst_CreateHandleFromHeap::get_nonUniformIndex_val() const
```

AST · строки 7737–7740

```
7738 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(3)) ->getZExtValue())
```

<a id="sym-1907654"></a>

## hlsl::DxilInst_CreateHandleFromHeap::set_nonUniformIndex_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7741 · function

```
void hlsl::DxilInst_CreateHandleFromHeap::set_nonUniformIndex_val(bool val)
```

AST · строки 7741–7745

```
7742 Вызывает Instr->setOperand(3, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907655"></a>

## hlsl::DxilInst_Unpack4x8::DxilInst_Unpack4x8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7753 · function

```
hlsl::DxilInst_Unpack4x8::DxilInst_Unpack4x8(llvm::Instruction * pInstr)
```

AST · строки 7753–7753

```
7753 Инициализирует — : Instr(pInstr)
7753 Пустое тело функции.
```

<a id="sym-1907656"></a>

## hlsl::DxilInst_Unpack4x8::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7754 · function

```
hlsl::DxilInst_Unpack4x8::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Unpack4x8. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7754–7756

```
7755 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Unpack4x8)
```

<a id="sym-1907657"></a>

## hlsl::DxilInst_Unpack4x8::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7758 · function

```
bool hlsl::DxilInst_Unpack4x8::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7758–7758

```
7758 Возвращает true
```

<a id="sym-1907658"></a>

## hlsl::DxilInst_Unpack4x8::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7759 · function

```
bool hlsl::DxilInst_Unpack4x8::isArgumentListValid() const
```

AST · строки 7759–7763

```
7760 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7761   Возвращает false
7762 Возвращает true
```

<a id="sym-1907659"></a>

## hlsl::DxilInst_Unpack4x8::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7765 · function

```
bool hlsl::DxilInst_Unpack4x8::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7765–7765

```
7765 Возвращает false
```

<a id="sym-1907660"></a>

## hlsl::DxilInst_Unpack4x8::get_unpackMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7772 · function

```
llvm::Value * hlsl::DxilInst_Unpack4x8::get_unpackMode() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7772–7772

```
7772 Возвращает Instr->getOperand(1)
```

<a id="sym-1907661"></a>

## hlsl::DxilInst_Unpack4x8::set_unpackMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7773 · function

```
void hlsl::DxilInst_Unpack4x8::set_unpackMode(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7773–7773

```
7773 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907662"></a>

## hlsl::DxilInst_Unpack4x8::get_pk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7774 · function

```
llvm::Value * hlsl::DxilInst_Unpack4x8::get_pk() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7774–7774

```
7774 Возвращает Instr->getOperand(2)
```

<a id="sym-1907663"></a>

## hlsl::DxilInst_Unpack4x8::set_pk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7775 · function

```
void hlsl::DxilInst_Unpack4x8::set_pk(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7775–7775

```
7775 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907664"></a>

## hlsl::DxilInst_Pack4x8::DxilInst_Pack4x8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7783 · function

```
hlsl::DxilInst_Pack4x8::DxilInst_Pack4x8(llvm::Instruction * pInstr)
```

AST · строки 7783–7783

```
7783 Инициализирует — : Instr(pInstr)
7783 Пустое тело функции.
```

<a id="sym-1907665"></a>

## hlsl::DxilInst_Pack4x8::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7784 · function

```
hlsl::DxilInst_Pack4x8::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Pack4x8. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7784–7786

```
7785 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Pack4x8)
```

<a id="sym-1907666"></a>

## hlsl::DxilInst_Pack4x8::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7788 · function

```
bool hlsl::DxilInst_Pack4x8::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7788–7788

```
7788 Возвращает true
```

<a id="sym-1907667"></a>

## hlsl::DxilInst_Pack4x8::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7789 · function

```
bool hlsl::DxilInst_Pack4x8::isArgumentListValid() const
```

AST · строки 7789–7793

```
7790 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7791   Возвращает false
7792 Возвращает true
```

<a id="sym-1907668"></a>

## hlsl::DxilInst_Pack4x8::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7795 · function

```
bool hlsl::DxilInst_Pack4x8::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7795–7795

```
7795 Возвращает false
```

<a id="sym-1907669"></a>

## hlsl::DxilInst_Pack4x8::get_packMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7805 · function

```
llvm::Value * hlsl::DxilInst_Pack4x8::get_packMode() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7805–7805

```
7805 Возвращает Instr->getOperand(1)
```

<a id="sym-1907670"></a>

## hlsl::DxilInst_Pack4x8::set_packMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7806 · function

```
void hlsl::DxilInst_Pack4x8::set_packMode(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7806–7806

```
7806 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907671"></a>

## hlsl::DxilInst_Pack4x8::get_x

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7807 · function

```
llvm::Value * hlsl::DxilInst_Pack4x8::get_x() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7807–7807

```
7807 Возвращает Instr->getOperand(2)
```

<a id="sym-1907672"></a>

## hlsl::DxilInst_Pack4x8::set_x

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7808 · function

```
void hlsl::DxilInst_Pack4x8::set_x(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7808–7808

```
7808 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907673"></a>

## hlsl::DxilInst_Pack4x8::get_y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7809 · function

```
llvm::Value * hlsl::DxilInst_Pack4x8::get_y() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7809–7809

```
7809 Возвращает Instr->getOperand(3)
```

<a id="sym-1907674"></a>

## hlsl::DxilInst_Pack4x8::set_y

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7810 · function

```
void hlsl::DxilInst_Pack4x8::set_y(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 7810–7810

```
7810 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907675"></a>

## hlsl::DxilInst_Pack4x8::get_z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7811 · function

```
llvm::Value * hlsl::DxilInst_Pack4x8::get_z() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7811–7811

```
7811 Возвращает Instr->getOperand(4)
```

<a id="sym-1907676"></a>

## hlsl::DxilInst_Pack4x8::set_z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7812 · function

```
void hlsl::DxilInst_Pack4x8::set_z(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 7812–7812

```
7812 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907677"></a>

## hlsl::DxilInst_Pack4x8::get_w

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7813 · function

```
llvm::Value * hlsl::DxilInst_Pack4x8::get_w() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7813–7813

```
7813 Возвращает Instr->getOperand(5)
```

<a id="sym-1907678"></a>

## hlsl::DxilInst_Pack4x8::set_w

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7814 · function

```
void hlsl::DxilInst_Pack4x8::set_w(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 7814–7814

```
7814 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907679"></a>

## hlsl::DxilInst_IsHelperLane::DxilInst_IsHelperLane

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7821 · function

```
hlsl::DxilInst_IsHelperLane::DxilInst_IsHelperLane(llvm::Instruction * pInstr)
```

AST · строки 7821–7821

```
7821 Инициализирует — : Instr(pInstr)
7821 Пустое тело функции.
```

<a id="sym-1907680"></a>

## hlsl::DxilInst_IsHelperLane::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7822 · function

```
hlsl::DxilInst_IsHelperLane::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IsHelperLane. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7822–7825

```
7823 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IsHelperLane)
```

<a id="sym-1907681"></a>

## hlsl::DxilInst_IsHelperLane::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7827 · function

```
bool hlsl::DxilInst_IsHelperLane::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7827–7827

```
7827 Возвращает true
```

<a id="sym-1907682"></a>

## hlsl::DxilInst_IsHelperLane::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7828 · function

```
bool hlsl::DxilInst_IsHelperLane::isArgumentListValid() const
```

AST · строки 7828–7832

```
7829 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7830   Возвращает false
7831 Возвращает true
```

<a id="sym-1907683"></a>

## hlsl::DxilInst_IsHelperLane::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7834 · function

```
bool hlsl::DxilInst_IsHelperLane::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7834–7834

```
7834 Возвращает false
```

<a id="sym-1907684"></a>

## hlsl::DxilInst_QuadVote::DxilInst_QuadVote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7841 · function

```
hlsl::DxilInst_QuadVote::DxilInst_QuadVote(llvm::Instruction * pInstr)
```

AST · строки 7841–7841

```
7841 Инициализирует — : Instr(pInstr)
7841 Пустое тело функции.
```

<a id="sym-1907685"></a>

## hlsl::DxilInst_QuadVote::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7842 · function

```
hlsl::DxilInst_QuadVote::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::QuadVote. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7842–7844

```
7843 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::QuadVote)
```

<a id="sym-1907686"></a>

## hlsl::DxilInst_QuadVote::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7846 · function

```
bool hlsl::DxilInst_QuadVote::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7846–7846

```
7846 Возвращает true
```

<a id="sym-1907687"></a>

## hlsl::DxilInst_QuadVote::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7847 · function

```
bool hlsl::DxilInst_QuadVote::isArgumentListValid() const
```

AST · строки 7847–7851

```
7848 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7849   Возвращает false
7850 Возвращает true
```

<a id="sym-1907688"></a>

## hlsl::DxilInst_QuadVote::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7853 · function

```
bool hlsl::DxilInst_QuadVote::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7853–7853

```
7853 Возвращает false
```

<a id="sym-1907689"></a>

## hlsl::DxilInst_QuadVote::get_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7860 · function

```
llvm::Value * hlsl::DxilInst_QuadVote::get_cond() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7860–7860

```
7860 Возвращает Instr->getOperand(1)
```

<a id="sym-1907690"></a>

## hlsl::DxilInst_QuadVote::set_cond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7861 · function

```
void hlsl::DxilInst_QuadVote::set_cond(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7861–7861

```
7861 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907691"></a>

## hlsl::DxilInst_QuadVote::get_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7862 · function

```
llvm::Value * hlsl::DxilInst_QuadVote::get_op() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7862–7862

```
7862 Возвращает Instr->getOperand(2)
```

<a id="sym-1907692"></a>

## hlsl::DxilInst_QuadVote::set_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7863 · function

```
void hlsl::DxilInst_QuadVote::set_op(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7863–7863

```
7863 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907693"></a>

## hlsl::DxilInst_QuadVote::get_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7864 · function

```
int8_t hlsl::DxilInst_QuadVote::get_op_val() const
```

AST · строки 7864–7867

```
7865 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907694"></a>

## hlsl::DxilInst_QuadVote::set_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7868 · function

```
void hlsl::DxilInst_QuadVote::set_op_val(int8_t val)
```

AST · строки 7868–7872

```
7869 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907695"></a>

## hlsl::DxilInst_TextureGatherRaw::DxilInst_TextureGatherRaw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7880 · function

```
hlsl::DxilInst_TextureGatherRaw::DxilInst_TextureGatherRaw(llvm::Instruction * pInstr)
```

AST · строки 7880–7880

```
7880 Инициализирует — : Instr(pInstr)
7880 Пустое тело функции.
```

<a id="sym-1907696"></a>

## hlsl::DxilInst_TextureGatherRaw::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7881 · function

```
hlsl::DxilInst_TextureGatherRaw::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TextureGatherRaw. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7881–7884

```
7882 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TextureGatherRaw)
```

<a id="sym-1907697"></a>

## hlsl::DxilInst_TextureGatherRaw::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7886 · function

```
bool hlsl::DxilInst_TextureGatherRaw::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7886–7886

```
7886 Возвращает true
```

<a id="sym-1907698"></a>

## hlsl::DxilInst_TextureGatherRaw::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7887 · function

```
bool hlsl::DxilInst_TextureGatherRaw::isArgumentListValid() const
```

AST · строки 7887–7891

```
7888 Если (9 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7889   Возвращает false
7890 Возвращает true
```

<a id="sym-1907699"></a>

## hlsl::DxilInst_TextureGatherRaw::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7893 · function

```
bool hlsl::DxilInst_TextureGatherRaw::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7893–7893

```
7893 Возвращает false
```

<a id="sym-1907700"></a>

## hlsl::DxilInst_TextureGatherRaw::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7906 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7906–7906

```
7906 Возвращает Instr->getOperand(1)
```

<a id="sym-1907701"></a>

## hlsl::DxilInst_TextureGatherRaw::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7907 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7907–7907

```
7907 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907702"></a>

## hlsl::DxilInst_TextureGatherRaw::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7908 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7908–7908

```
7908 Возвращает Instr->getOperand(2)
```

<a id="sym-1907703"></a>

## hlsl::DxilInst_TextureGatherRaw::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7909 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7909–7909

```
7909 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907704"></a>

## hlsl::DxilInst_TextureGatherRaw::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7910 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7910–7910

```
7910 Возвращает Instr->getOperand(3)
```

<a id="sym-1907705"></a>

## hlsl::DxilInst_TextureGatherRaw::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7911 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 7911–7911

```
7911 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907706"></a>

## hlsl::DxilInst_TextureGatherRaw::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7912 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7912–7912

```
7912 Возвращает Instr->getOperand(4)
```

<a id="sym-1907707"></a>

## hlsl::DxilInst_TextureGatherRaw::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7913 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 7913–7913

```
7913 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907708"></a>

## hlsl::DxilInst_TextureGatherRaw::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7914 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7914–7914

```
7914 Возвращает Instr->getOperand(5)
```

<a id="sym-1907709"></a>

## hlsl::DxilInst_TextureGatherRaw::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7915 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 7915–7915

```
7915 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907710"></a>

## hlsl::DxilInst_TextureGatherRaw::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7916 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7916–7916

```
7916 Возвращает Instr->getOperand(6)
```

<a id="sym-1907711"></a>

## hlsl::DxilInst_TextureGatherRaw::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7917 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 7917–7917

```
7917 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907712"></a>

## hlsl::DxilInst_TextureGatherRaw::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7918 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7918–7918

```
7918 Возвращает Instr->getOperand(7)
```

<a id="sym-1907713"></a>

## hlsl::DxilInst_TextureGatherRaw::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7919 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 7919–7919

```
7919 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907714"></a>

## hlsl::DxilInst_TextureGatherRaw::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7920 · function

```
llvm::Value * hlsl::DxilInst_TextureGatherRaw::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7920–7920

```
7920 Возвращает Instr->getOperand(8)
```

<a id="sym-1907715"></a>

## hlsl::DxilInst_TextureGatherRaw::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7921 · function

```
void hlsl::DxilInst_TextureGatherRaw::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 7921–7921

```
7921 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907716"></a>

## hlsl::DxilInst_SampleCmpLevel::DxilInst_SampleCmpLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7929 · function

```
hlsl::DxilInst_SampleCmpLevel::DxilInst_SampleCmpLevel(llvm::Instruction * pInstr)
```

AST · строки 7929–7929

```
7929 Инициализирует — : Instr(pInstr)
7929 Пустое тело функции.
```

<a id="sym-1907717"></a>

## hlsl::DxilInst_SampleCmpLevel::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7930 · function

```
hlsl::DxilInst_SampleCmpLevel::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleCmpLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7930–7933

```
7931 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleCmpLevel)
```

<a id="sym-1907718"></a>

## hlsl::DxilInst_SampleCmpLevel::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7935 · function

```
bool hlsl::DxilInst_SampleCmpLevel::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7935–7935

```
7935 Возвращает true
```

<a id="sym-1907719"></a>

## hlsl::DxilInst_SampleCmpLevel::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7936 · function

```
bool hlsl::DxilInst_SampleCmpLevel::isArgumentListValid() const
```

AST · строки 7936–7940

```
7937 Если (12 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7938   Возвращает false
7939 Возвращает true
```

<a id="sym-1907720"></a>

## hlsl::DxilInst_SampleCmpLevel::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7942 · function

```
bool hlsl::DxilInst_SampleCmpLevel::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7942–7942

```
7942 Возвращает false
```

<a id="sym-1907721"></a>

## hlsl::DxilInst_SampleCmpLevel::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7958 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7958–7958

```
7958 Возвращает Instr->getOperand(1)
```

<a id="sym-1907722"></a>

## hlsl::DxilInst_SampleCmpLevel::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7959 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 7959–7959

```
7959 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907723"></a>

## hlsl::DxilInst_SampleCmpLevel::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7960 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7960–7960

```
7960 Возвращает Instr->getOperand(2)
```

<a id="sym-1907724"></a>

## hlsl::DxilInst_SampleCmpLevel::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7961 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 7961–7961

```
7961 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907725"></a>

## hlsl::DxilInst_SampleCmpLevel::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7962 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7962–7962

```
7962 Возвращает Instr->getOperand(3)
```

<a id="sym-1907726"></a>

## hlsl::DxilInst_SampleCmpLevel::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7963 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 7963–7963

```
7963 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907727"></a>

## hlsl::DxilInst_SampleCmpLevel::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7964 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7964–7964

```
7964 Возвращает Instr->getOperand(4)
```

<a id="sym-1907728"></a>

## hlsl::DxilInst_SampleCmpLevel::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7965 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 7965–7965

```
7965 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907729"></a>

## hlsl::DxilInst_SampleCmpLevel::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7966 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7966–7966

```
7966 Возвращает Instr->getOperand(5)
```

<a id="sym-1907730"></a>

## hlsl::DxilInst_SampleCmpLevel::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7967 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 7967–7967

```
7967 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907731"></a>

## hlsl::DxilInst_SampleCmpLevel::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7968 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7968–7968

```
7968 Возвращает Instr->getOperand(6)
```

<a id="sym-1907732"></a>

## hlsl::DxilInst_SampleCmpLevel::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7969 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 7969–7969

```
7969 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907733"></a>

## hlsl::DxilInst_SampleCmpLevel::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7970 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7970–7970

```
7970 Возвращает Instr->getOperand(7)
```

<a id="sym-1907734"></a>

## hlsl::DxilInst_SampleCmpLevel::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7971 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 7971–7971

```
7971 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907735"></a>

## hlsl::DxilInst_SampleCmpLevel::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7972 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7972–7972

```
7972 Возвращает Instr->getOperand(8)
```

<a id="sym-1907736"></a>

## hlsl::DxilInst_SampleCmpLevel::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7973 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 7973–7973

```
7973 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907737"></a>

## hlsl::DxilInst_SampleCmpLevel::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7974 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7974–7974

```
7974 Возвращает Instr->getOperand(9)
```

<a id="sym-1907738"></a>

## hlsl::DxilInst_SampleCmpLevel::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7975 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 7975–7975

```
7975 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1907739"></a>

## hlsl::DxilInst_SampleCmpLevel::get_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7976 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_compareValue() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7976–7976

```
7976 Возвращает Instr->getOperand(10)
```

<a id="sym-1907740"></a>

## hlsl::DxilInst_SampleCmpLevel::set_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7977 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_compareValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 7977–7977

```
7977 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1907741"></a>

## hlsl::DxilInst_SampleCmpLevel::get_lod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7978 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpLevel::get_lod() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7978–7978

```
7978 Возвращает Instr->getOperand(11)
```

<a id="sym-1907742"></a>

## hlsl::DxilInst_SampleCmpLevel::set_lod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7979 · function

```
void hlsl::DxilInst_SampleCmpLevel::set_lod(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 7979–7979

```
7979 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1907743"></a>

## hlsl::DxilInst_TextureStoreSample::DxilInst_TextureStoreSample

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7986 · function

```
hlsl::DxilInst_TextureStoreSample::DxilInst_TextureStoreSample(llvm::Instruction * pInstr)
```

AST · строки 7986–7986

```
7986 Инициализирует — : Instr(pInstr)
7986 Пустое тело функции.
```

<a id="sym-1907744"></a>

## hlsl::DxilInst_TextureStoreSample::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7987 · function

```
hlsl::DxilInst_TextureStoreSample::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TextureStoreSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7987–7990

```
7988 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TextureStoreSample)
```

<a id="sym-1907745"></a>

## hlsl::DxilInst_TextureStoreSample::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7992 · function

```
bool hlsl::DxilInst_TextureStoreSample::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7992–7992

```
7992 Возвращает true
```

<a id="sym-1907746"></a>

## hlsl::DxilInst_TextureStoreSample::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7993 · function

```
bool hlsl::DxilInst_TextureStoreSample::isArgumentListValid() const
```

AST · строки 7993–7997

```
7994 Если (11 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
7995   Возвращает false
7996 Возвращает true
```

<a id="sym-1907747"></a>

## hlsl::DxilInst_TextureStoreSample::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 7999 · function

```
bool hlsl::DxilInst_TextureStoreSample::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7999–7999

```
7999 Возвращает false
```

<a id="sym-1907748"></a>

## hlsl::DxilInst_TextureStoreSample::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8014 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8014–8014

```
8014 Возвращает Instr->getOperand(1)
```

<a id="sym-1907749"></a>

## hlsl::DxilInst_TextureStoreSample::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8015 · function

```
void hlsl::DxilInst_TextureStoreSample::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8015–8015

```
8015 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907750"></a>

## hlsl::DxilInst_TextureStoreSample::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8016 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8016–8016

```
8016 Возвращает Instr->getOperand(2)
```

<a id="sym-1907751"></a>

## hlsl::DxilInst_TextureStoreSample::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8017 · function

```
void hlsl::DxilInst_TextureStoreSample::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8017–8017

```
8017 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907752"></a>

## hlsl::DxilInst_TextureStoreSample::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8018 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8018–8018

```
8018 Возвращает Instr->getOperand(3)
```

<a id="sym-1907753"></a>

## hlsl::DxilInst_TextureStoreSample::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8019 · function

```
void hlsl::DxilInst_TextureStoreSample::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8019–8019

```
8019 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907754"></a>

## hlsl::DxilInst_TextureStoreSample::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8020 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8020–8020

```
8020 Возвращает Instr->getOperand(4)
```

<a id="sym-1907755"></a>

## hlsl::DxilInst_TextureStoreSample::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8021 · function

```
void hlsl::DxilInst_TextureStoreSample::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 8021–8021

```
8021 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907756"></a>

## hlsl::DxilInst_TextureStoreSample::get_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8022 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_value0() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8022–8022

```
8022 Возвращает Instr->getOperand(5)
```

<a id="sym-1907757"></a>

## hlsl::DxilInst_TextureStoreSample::set_value0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8023 · function

```
void hlsl::DxilInst_TextureStoreSample::set_value0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 8023–8023

```
8023 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907758"></a>

## hlsl::DxilInst_TextureStoreSample::get_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8024 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_value1() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8024–8024

```
8024 Возвращает Instr->getOperand(6)
```

<a id="sym-1907759"></a>

## hlsl::DxilInst_TextureStoreSample::set_value1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8025 · function

```
void hlsl::DxilInst_TextureStoreSample::set_value1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 8025–8025

```
8025 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907760"></a>

## hlsl::DxilInst_TextureStoreSample::get_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8026 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_value2() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8026–8026

```
8026 Возвращает Instr->getOperand(7)
```

<a id="sym-1907761"></a>

## hlsl::DxilInst_TextureStoreSample::set_value2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8027 · function

```
void hlsl::DxilInst_TextureStoreSample::set_value2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 8027–8027

```
8027 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1907762"></a>

## hlsl::DxilInst_TextureStoreSample::get_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8028 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_value3() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8028–8028

```
8028 Возвращает Instr->getOperand(8)
```

<a id="sym-1907763"></a>

## hlsl::DxilInst_TextureStoreSample::set_value3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8029 · function

```
void hlsl::DxilInst_TextureStoreSample::set_value3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 8029–8029

```
8029 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1907764"></a>

## hlsl::DxilInst_TextureStoreSample::get_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8030 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_mask() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8030–8030

```
8030 Возвращает Instr->getOperand(9)
```

<a id="sym-1907765"></a>

## hlsl::DxilInst_TextureStoreSample::set_mask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8031 · function

```
void hlsl::DxilInst_TextureStoreSample::set_mask(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 8031–8031

```
8031 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1907766"></a>

## hlsl::DxilInst_TextureStoreSample::get_mask_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8032 · function

```
int8_t hlsl::DxilInst_TextureStoreSample::get_mask_val() const
```

AST · строки 8032–8035

```
8033 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(9)) ->getZExtValue())
```

<a id="sym-1907767"></a>

## hlsl::DxilInst_TextureStoreSample::set_mask_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8036 · function

```
void hlsl::DxilInst_TextureStoreSample::set_mask_val(int8_t val)
```

AST · строки 8036–8040

```
8037 Вызывает Instr->setOperand(9, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907768"></a>

## hlsl::DxilInst_TextureStoreSample::get_sampleIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8041 · function

```
llvm::Value * hlsl::DxilInst_TextureStoreSample::get_sampleIdx() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8041–8041

```
8041 Возвращает Instr->getOperand(10)
```

<a id="sym-1907769"></a>

## hlsl::DxilInst_TextureStoreSample::set_sampleIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8042 · function

```
void hlsl::DxilInst_TextureStoreSample::set_sampleIdx(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 8042–8042

```
8042 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1907770"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::DxilInst_WaveMatrix_Annotate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8049 · function

```
hlsl::DxilInst_WaveMatrix_Annotate::DxilInst_WaveMatrix_Annotate(llvm::Instruction * pInstr)
```

AST · строки 8049–8049

```
8049 Инициализирует — : Instr(pInstr)
8049 Пустое тело функции.
```

<a id="sym-1907771"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8050 · function

```
hlsl::DxilInst_WaveMatrix_Annotate::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_Annotate. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8050–8053

```
8051 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_Annotate)
```

<a id="sym-1907772"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8055 · function

```
bool hlsl::DxilInst_WaveMatrix_Annotate::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8055–8055

```
8055 Возвращает true
```

<a id="sym-1907773"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8056 · function

```
bool hlsl::DxilInst_WaveMatrix_Annotate::isArgumentListValid() const
```

AST · строки 8056–8060

```
8057 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8058   Возвращает false
8059 Возвращает true
```

<a id="sym-1907774"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8062 · function

```
bool hlsl::DxilInst_WaveMatrix_Annotate::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8062–8062

```
8062 Возвращает false
```

<a id="sym-1907775"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::get_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8069 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Annotate::get_waveMatrixPtr() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8069–8069

```
8069 Возвращает Instr->getOperand(1)
```

<a id="sym-1907776"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::set_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8070 · function

```
void hlsl::DxilInst_WaveMatrix_Annotate::set_waveMatrixPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8070–8070

```
8070 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907777"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::get_waveMatProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8071 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Annotate::get_waveMatProps() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8071–8071

```
8071 Возвращает Instr->getOperand(2)
```

<a id="sym-1907778"></a>

## hlsl::DxilInst_WaveMatrix_Annotate::set_waveMatProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8072 · function

```
void hlsl::DxilInst_WaveMatrix_Annotate::set_waveMatProps(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8072–8072

```
8072 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907779"></a>

## hlsl::DxilInst_WaveMatrix_Depth::DxilInst_WaveMatrix_Depth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8079 · function

```
hlsl::DxilInst_WaveMatrix_Depth::DxilInst_WaveMatrix_Depth(llvm::Instruction * pInstr)
```

AST · строки 8079–8079

```
8079 Инициализирует — : Instr(pInstr)
8079 Пустое тело функции.
```

<a id="sym-1907780"></a>

## hlsl::DxilInst_WaveMatrix_Depth::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8080 · function

```
hlsl::DxilInst_WaveMatrix_Depth::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveMatrix_Depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8080–8083

```
8081 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveMatrix_Depth)
```

<a id="sym-1907781"></a>

## hlsl::DxilInst_WaveMatrix_Depth::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8085 · function

```
bool hlsl::DxilInst_WaveMatrix_Depth::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8085–8085

```
8085 Возвращает true
```

<a id="sym-1907782"></a>

## hlsl::DxilInst_WaveMatrix_Depth::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8086 · function

```
bool hlsl::DxilInst_WaveMatrix_Depth::isArgumentListValid() const
```

AST · строки 8086–8090

```
8087 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8088   Возвращает false
8089 Возвращает true
```

<a id="sym-1907783"></a>

## hlsl::DxilInst_WaveMatrix_Depth::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8092 · function

```
bool hlsl::DxilInst_WaveMatrix_Depth::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8092–8092

```
8092 Возвращает false
```

<a id="sym-1907784"></a>

## hlsl::DxilInst_WaveMatrix_Depth::get_waveMatProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8098 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Depth::get_waveMatProps() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8098–8098

```
8098 Возвращает Instr->getOperand(1)
```

<a id="sym-1907785"></a>

## hlsl::DxilInst_WaveMatrix_Depth::set_waveMatProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8099 · function

```
void hlsl::DxilInst_WaveMatrix_Depth::set_waveMatProps(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8099–8099

```
8099 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907786"></a>

## hlsl::DxilInst_WaveMatrix_Fill::DxilInst_WaveMatrix_Fill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8106 · function

```
hlsl::DxilInst_WaveMatrix_Fill::DxilInst_WaveMatrix_Fill(llvm::Instruction * pInstr)
```

AST · строки 8106–8106

```
8106 Инициализирует — : Instr(pInstr)
8106 Пустое тело функции.
```

<a id="sym-1907787"></a>

## hlsl::DxilInst_WaveMatrix_Fill::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8107 · function

```
hlsl::DxilInst_WaveMatrix_Fill::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveMatrix_Fill. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8107–8110

```
8108 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveMatrix_Fill)
```

<a id="sym-1907788"></a>

## hlsl::DxilInst_WaveMatrix_Fill::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8112 · function

```
bool hlsl::DxilInst_WaveMatrix_Fill::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8112–8112

```
8112 Возвращает true
```

<a id="sym-1907789"></a>

## hlsl::DxilInst_WaveMatrix_Fill::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8113 · function

```
bool hlsl::DxilInst_WaveMatrix_Fill::isArgumentListValid() const
```

AST · строки 8113–8117

```
8114 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8115   Возвращает false
8116 Возвращает true
```

<a id="sym-1907790"></a>

## hlsl::DxilInst_WaveMatrix_Fill::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8119 · function

```
bool hlsl::DxilInst_WaveMatrix_Fill::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8119–8119

```
8119 Возвращает false
```

<a id="sym-1907791"></a>

## hlsl::DxilInst_WaveMatrix_Fill::get_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8126 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Fill::get_waveMatrixPtr() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8126–8126

```
8126 Возвращает Instr->getOperand(1)
```

<a id="sym-1907792"></a>

## hlsl::DxilInst_WaveMatrix_Fill::set_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8127 · function

```
void hlsl::DxilInst_WaveMatrix_Fill::set_waveMatrixPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8127–8127

```
8127 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907793"></a>

## hlsl::DxilInst_WaveMatrix_Fill::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8128 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Fill::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8128–8128

```
8128 Возвращает Instr->getOperand(2)
```

<a id="sym-1907794"></a>

## hlsl::DxilInst_WaveMatrix_Fill::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8129 · function

```
void hlsl::DxilInst_WaveMatrix_Fill::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8129–8129

```
8129 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907795"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::DxilInst_WaveMatrix_LoadRawBuf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8136 · function

```
hlsl::DxilInst_WaveMatrix_LoadRawBuf::DxilInst_WaveMatrix_LoadRawBuf(llvm::Instruction * pInstr)
```

AST · строки 8136–8136

```
8136 Инициализирует — : Instr(pInstr)
8136 Пустое тело функции.
```

<a id="sym-1907796"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8137 · function

```
hlsl::DxilInst_WaveMatrix_LoadRawBuf::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_LoadRawBuf. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8137–8140

```
8138 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_LoadRawBuf)
```

<a id="sym-1907797"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8142 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadRawBuf::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8142–8142

```
8142 Возвращает true
```

<a id="sym-1907798"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8143 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadRawBuf::isArgumentListValid() const
```

AST · строки 8143–8147

```
8144 Если (7 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8145   Возвращает false
8146 Возвращает true
```

<a id="sym-1907799"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8149 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadRawBuf::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8149–8149

```
8149 Возвращает false
```

<a id="sym-1907800"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8160 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_waveMatrixPtr() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8160–8160

```
8160 Возвращает Instr->getOperand(1)
```

<a id="sym-1907801"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8161 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_waveMatrixPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8161–8161

```
8161 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907802"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_rawBuf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8162 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_rawBuf() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8162–8162

```
8162 Возвращает Instr->getOperand(2)
```

<a id="sym-1907803"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_rawBuf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8163 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_rawBuf(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8163–8163

```
8163 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907804"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_offsetInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8164 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_offsetInBytes() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8164–8164

```
8164 Возвращает Instr->getOperand(3)
```

<a id="sym-1907805"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_offsetInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8165 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_offsetInBytes(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8165–8165

```
8165 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907806"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_strideInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8166 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_strideInBytes() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8166–8166

```
8166 Возвращает Instr->getOperand(4)
```

<a id="sym-1907807"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_strideInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8167 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_strideInBytes(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 8167–8167

```
8167 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907808"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_alignmentInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8168 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_alignmentInBytes() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8168–8168

```
8168 Возвращает Instr->getOperand(5)
```

<a id="sym-1907809"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_alignmentInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8169 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_alignmentInBytes(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 8169–8169

```
8169 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907810"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_alignmentInBytes_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8170 · function

```
int8_t hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_alignmentInBytes_val() const
```

AST · строки 8170–8173

```
8171 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(5)) ->getZExtValue())
```

<a id="sym-1907811"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_alignmentInBytes_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8174 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_alignmentInBytes_val(int8_t val)
```

AST · строки 8174–8178

```
8175 Вызывает Instr->setOperand(5, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907812"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8179 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_colMajor() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8179–8179

```
8179 Возвращает Instr->getOperand(6)
```

<a id="sym-1907813"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8180 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_colMajor(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 8180–8180

```
8180 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907814"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8181 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadRawBuf::get_colMajor_val() const
```

AST · строки 8181–8184

```
8182 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(6)) ->getZExtValue())
```

<a id="sym-1907815"></a>

## hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8185 · function

```
void hlsl::DxilInst_WaveMatrix_LoadRawBuf::set_colMajor_val(bool val)
```

AST · строки 8185–8189

```
8186 Вызывает Instr->setOperand(6, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907816"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::DxilInst_WaveMatrix_LoadGroupShared

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8196 · function

```
hlsl::DxilInst_WaveMatrix_LoadGroupShared::DxilInst_WaveMatrix_LoadGroupShared(llvm::Instruction * pInstr)
```

AST · строки 8196–8197

```
8197 Инициализирует — : Instr(pInstr)
8197 Пустое тело функции.
```

<a id="sym-1907817"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8198 · function

```
hlsl::DxilInst_WaveMatrix_LoadGroupShared::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_LoadGroupShared. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8198–8201

```
8199 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_LoadGroupShared)
```

<a id="sym-1907818"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8203 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadGroupShared::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8203–8203

```
8203 Возвращает true
```

<a id="sym-1907819"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8204 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadGroupShared::isArgumentListValid() const
```

AST · строки 8204–8208

```
8205 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8206   Возвращает false
8207 Возвращает true
```

<a id="sym-1907820"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8210 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadGroupShared::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8210–8210

```
8210 Возвращает false
```

<a id="sym-1907821"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8220 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_waveMatrixPtr() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8220–8220

```
8220 Возвращает Instr->getOperand(1)
```

<a id="sym-1907822"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8221 · function

```
void hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_waveMatrixPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8221–8221

```
8221 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907823"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_groupsharedPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8222 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_groupsharedPtr() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8222–8222

```
8222 Возвращает Instr->getOperand(2)
```

<a id="sym-1907824"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_groupsharedPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8223 · function

```
void hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_groupsharedPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8223–8223

```
8223 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907825"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_startArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8224 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_startArrayIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8224–8224

```
8224 Возвращает Instr->getOperand(3)
```

<a id="sym-1907826"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_startArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8225 · function

```
void hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_startArrayIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8225–8225

```
8225 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907827"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_strideInElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8226 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_strideInElements() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8226–8226

```
8226 Возвращает Instr->getOperand(4)
```

<a id="sym-1907828"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_strideInElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8227 · function

```
void hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_strideInElements(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 8227–8227

```
8227 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907829"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8228 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_colMajor() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8228–8228

```
8228 Возвращает Instr->getOperand(5)
```

<a id="sym-1907830"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8229 · function

```
void hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_colMajor(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 8229–8229

```
8229 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907831"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8230 · function

```
bool hlsl::DxilInst_WaveMatrix_LoadGroupShared::get_colMajor_val() const
```

AST · строки 8230–8233

```
8231 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(5)) ->getZExtValue())
```

<a id="sym-1907832"></a>

## hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8234 · function

```
void hlsl::DxilInst_WaveMatrix_LoadGroupShared::set_colMajor_val(bool val)
```

AST · строки 8234–8238

```
8235 Вызывает Instr->setOperand(5, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907833"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::DxilInst_WaveMatrix_StoreRawBuf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8245 · function

```
hlsl::DxilInst_WaveMatrix_StoreRawBuf::DxilInst_WaveMatrix_StoreRawBuf(llvm::Instruction * pInstr)
```

AST · строки 8245–8245

```
8245 Инициализирует — : Instr(pInstr)
8245 Пустое тело функции.
```

<a id="sym-1907834"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8246 · function

```
hlsl::DxilInst_WaveMatrix_StoreRawBuf::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_StoreRawBuf. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8246–8249

```
8247 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_StoreRawBuf)
```

<a id="sym-1907835"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8251 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreRawBuf::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8251–8251

```
8251 Возвращает true
```

<a id="sym-1907836"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8252 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreRawBuf::isArgumentListValid() const
```

AST · строки 8252–8256

```
8253 Если (7 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8254   Возвращает false
8255 Возвращает true
```

<a id="sym-1907837"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8258 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreRawBuf::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8258–8258

```
8258 Возвращает false
```

<a id="sym-1907838"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8269 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_waveMatrixPtr() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8269–8269

```
8269 Возвращает Instr->getOperand(1)
```

<a id="sym-1907839"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8270 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_waveMatrixPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8270–8270

```
8270 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907840"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_rawBuf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8271 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_rawBuf() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8271–8271

```
8271 Возвращает Instr->getOperand(2)
```

<a id="sym-1907841"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_rawBuf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8272 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_rawBuf(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8272–8272

```
8272 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907842"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_offsetInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8273 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_offsetInBytes() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8273–8273

```
8273 Возвращает Instr->getOperand(3)
```

<a id="sym-1907843"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_offsetInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8274 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_offsetInBytes(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8274–8274

```
8274 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907844"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_strideInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8275 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_strideInBytes() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8275–8275

```
8275 Возвращает Instr->getOperand(4)
```

<a id="sym-1907845"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_strideInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8276 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_strideInBytes(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 8276–8276

```
8276 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907846"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_alignmentInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8277 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_alignmentInBytes() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8277–8277

```
8277 Возвращает Instr->getOperand(5)
```

<a id="sym-1907847"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_alignmentInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8278 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_alignmentInBytes(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 8278–8278

```
8278 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907848"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_alignmentInBytes_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8279 · function

```
int8_t hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_alignmentInBytes_val() const
```

AST · строки 8279–8282

```
8280 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(5)) ->getZExtValue())
```

<a id="sym-1907849"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_alignmentInBytes_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8283 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_alignmentInBytes_val(int8_t val)
```

AST · строки 8283–8287

```
8284 Вызывает Instr->setOperand(5, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907850"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8288 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_colMajor() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8288–8288

```
8288 Возвращает Instr->getOperand(6)
```

<a id="sym-1907851"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8289 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_colMajor(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 8289–8289

```
8289 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1907852"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8290 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreRawBuf::get_colMajor_val() const
```

AST · строки 8290–8293

```
8291 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(6)) ->getZExtValue())
```

<a id="sym-1907853"></a>

## hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8294 · function

```
void hlsl::DxilInst_WaveMatrix_StoreRawBuf::set_colMajor_val(bool val)
```

AST · строки 8294–8298

```
8295 Вызывает Instr->setOperand(6, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907854"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::DxilInst_WaveMatrix_StoreGroupShared

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8305 · function

```
hlsl::DxilInst_WaveMatrix_StoreGroupShared::DxilInst_WaveMatrix_StoreGroupShared(llvm::Instruction * pInstr)
```

AST · строки 8305–8306

```
8306 Инициализирует — : Instr(pInstr)
8306 Пустое тело функции.
```

<a id="sym-1907855"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8307 · function

```
hlsl::DxilInst_WaveMatrix_StoreGroupShared::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_StoreGroupShared. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8307–8310

```
8308 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_StoreGroupShared)
```

<a id="sym-1907856"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8312 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreGroupShared::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8312–8312

```
8312 Возвращает true
```

<a id="sym-1907857"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8313 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreGroupShared::isArgumentListValid() const
```

AST · строки 8313–8317

```
8314 Если (6 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8315   Возвращает false
8316 Возвращает true
```

<a id="sym-1907858"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8319 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreGroupShared::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8319–8319

```
8319 Возвращает false
```

<a id="sym-1907859"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8329 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_waveMatrixPtr() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8329–8329

```
8329 Возвращает Instr->getOperand(1)
```

<a id="sym-1907860"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8330 · function

```
void hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_waveMatrixPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8330–8330

```
8330 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907861"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_groupsharedPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8331 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_groupsharedPtr() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8331–8331

```
8331 Возвращает Instr->getOperand(2)
```

<a id="sym-1907862"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_groupsharedPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8332 · function

```
void hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_groupsharedPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8332–8332

```
8332 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907863"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_startArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8333 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_startArrayIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8333–8333

```
8333 Возвращает Instr->getOperand(3)
```

<a id="sym-1907864"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_startArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8334 · function

```
void hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_startArrayIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8334–8334

```
8334 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907865"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_strideInElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8335 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_strideInElements() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8335–8335

```
8335 Возвращает Instr->getOperand(4)
```

<a id="sym-1907866"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_strideInElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8336 · function

```
void hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_strideInElements(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 8336–8336

```
8336 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1907867"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8337 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_colMajor() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8337–8337

```
8337 Возвращает Instr->getOperand(5)
```

<a id="sym-1907868"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_colMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8338 · function

```
void hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_colMajor(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 8338–8338

```
8338 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1907869"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8339 · function

```
bool hlsl::DxilInst_WaveMatrix_StoreGroupShared::get_colMajor_val() const
```

AST · строки 8339–8342

```
8340 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(5)) ->getZExtValue())
```

<a id="sym-1907870"></a>

## hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_colMajor_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8343 · function

```
void hlsl::DxilInst_WaveMatrix_StoreGroupShared::set_colMajor_val(bool val)
```

AST · строки 8343–8347

```
8344 Вызывает Instr->setOperand(5, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907871"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::DxilInst_WaveMatrix_Multiply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8354 · function

```
hlsl::DxilInst_WaveMatrix_Multiply::DxilInst_WaveMatrix_Multiply(llvm::Instruction * pInstr)
```

AST · строки 8354–8354

```
8354 Инициализирует — : Instr(pInstr)
8354 Пустое тело функции.
```

<a id="sym-1907872"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8355 · function

```
hlsl::DxilInst_WaveMatrix_Multiply::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_Multiply. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8355–8358

```
8356 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_Multiply)
```

<a id="sym-1907873"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8360 · function

```
bool hlsl::DxilInst_WaveMatrix_Multiply::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8360–8360

```
8360 Возвращает true
```

<a id="sym-1907874"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8361 · function

```
bool hlsl::DxilInst_WaveMatrix_Multiply::isArgumentListValid() const
```

AST · строки 8361–8365

```
8362 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8363   Возвращает false
8364 Возвращает true
```

<a id="sym-1907875"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8367 · function

```
bool hlsl::DxilInst_WaveMatrix_Multiply::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8367–8367

```
8367 Возвращает false
```

<a id="sym-1907876"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::get_waveMatrixAccumulator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8375 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Multiply::get_waveMatrixAccumulator() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8375–8377

```
8376 Возвращает Instr->getOperand(1)
```

<a id="sym-1907877"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::set_waveMatrixAccumulator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8378 · function

```
void hlsl::DxilInst_WaveMatrix_Multiply::set_waveMatrixAccumulator(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8378–8380

```
8379 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907878"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::get_waveMatrixLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8381 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Multiply::get_waveMatrixLeft() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8381–8381

```
8381 Возвращает Instr->getOperand(2)
```

<a id="sym-1907879"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::set_waveMatrixLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8382 · function

```
void hlsl::DxilInst_WaveMatrix_Multiply::set_waveMatrixLeft(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8382–8382

```
8382 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907880"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::get_waveMatrixRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8383 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Multiply::get_waveMatrixRight() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8383–8383

```
8383 Возвращает Instr->getOperand(3)
```

<a id="sym-1907881"></a>

## hlsl::DxilInst_WaveMatrix_Multiply::set_waveMatrixRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8384 · function

```
void hlsl::DxilInst_WaveMatrix_Multiply::set_waveMatrixRight(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8384–8384

```
8384 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907882"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::DxilInst_WaveMatrix_MultiplyAccumulate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8392 · function

```
hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::DxilInst_WaveMatrix_MultiplyAccumulate(llvm::Instruction * pInstr)
```

AST · строки 8392–8393

```
8393 Инициализирует — : Instr(pInstr)
8393 Пустое тело функции.
```

<a id="sym-1907883"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8394 · function

```
hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_MultiplyAccumulate. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8394–8397

```
8395 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_MultiplyAccumulate)
```

<a id="sym-1907884"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8399 · function

```
bool hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8399–8399

```
8399 Возвращает true
```

<a id="sym-1907885"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8400 · function

```
bool hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::isArgumentListValid() const
```

AST · строки 8400–8404

```
8401 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8402   Возвращает false
8403 Возвращает true
```

<a id="sym-1907886"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8406 · function

```
bool hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8406–8406

```
8406 Возвращает false
```

<a id="sym-1907887"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::get_waveMatrixAccumulator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8414 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::get_waveMatrixAccumulator() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8414–8416

```
8415 Возвращает Instr->getOperand(1)
```

<a id="sym-1907888"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::set_waveMatrixAccumulator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8417 · function

```
void hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::set_waveMatrixAccumulator(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8417–8419

```
8418 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907889"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::get_waveMatrixLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8420 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::get_waveMatrixLeft() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8420–8420

```
8420 Возвращает Instr->getOperand(2)
```

<a id="sym-1907890"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::set_waveMatrixLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8421 · function

```
void hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::set_waveMatrixLeft(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8421–8421

```
8421 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907891"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::get_waveMatrixRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8422 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::get_waveMatrixRight() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8422–8422

```
8422 Возвращает Instr->getOperand(3)
```

<a id="sym-1907892"></a>

## hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::set_waveMatrixRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8423 · function

```
void hlsl::DxilInst_WaveMatrix_MultiplyAccumulate::set_waveMatrixRight(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8423–8423

```
8423 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907893"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::DxilInst_WaveMatrix_ScalarOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8430 · function

```
hlsl::DxilInst_WaveMatrix_ScalarOp::DxilInst_WaveMatrix_ScalarOp(llvm::Instruction * pInstr)
```

AST · строки 8430–8430

```
8430 Инициализирует — : Instr(pInstr)
8430 Пустое тело функции.
```

<a id="sym-1907894"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8431 · function

```
hlsl::DxilInst_WaveMatrix_ScalarOp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_ScalarOp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8431–8434

```
8432 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_ScalarOp)
```

<a id="sym-1907895"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8436 · function

```
bool hlsl::DxilInst_WaveMatrix_ScalarOp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8436–8436

```
8436 Возвращает true
```

<a id="sym-1907896"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8437 · function

```
bool hlsl::DxilInst_WaveMatrix_ScalarOp::isArgumentListValid() const
```

AST · строки 8437–8441

```
8438 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8439   Возвращает false
8440 Возвращает true
```

<a id="sym-1907897"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8443 · function

```
bool hlsl::DxilInst_WaveMatrix_ScalarOp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8443–8443

```
8443 Возвращает false
```

<a id="sym-1907898"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::get_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8451 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_ScalarOp::get_waveMatrixPtr() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8451–8451

```
8451 Возвращает Instr->getOperand(1)
```

<a id="sym-1907899"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::set_waveMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8452 · function

```
void hlsl::DxilInst_WaveMatrix_ScalarOp::set_waveMatrixPtr(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8452–8452

```
8452 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907900"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::get_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8453 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_ScalarOp::get_op() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8453–8453

```
8453 Возвращает Instr->getOperand(2)
```

<a id="sym-1907901"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::set_op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8454 · function

```
void hlsl::DxilInst_WaveMatrix_ScalarOp::set_op(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8454–8454

```
8454 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907902"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::get_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8455 · function

```
int8_t hlsl::DxilInst_WaveMatrix_ScalarOp::get_op_val() const
```

AST · строки 8455–8458

```
8456 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907903"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::set_op_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8459 · function

```
void hlsl::DxilInst_WaveMatrix_ScalarOp::set_op_val(int8_t val)
```

AST · строки 8459–8463

```
8460 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1907904"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8464 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_ScalarOp::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8464–8464

```
8464 Возвращает Instr->getOperand(3)
```

<a id="sym-1907905"></a>

## hlsl::DxilInst_WaveMatrix_ScalarOp::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8465 · function

```
void hlsl::DxilInst_WaveMatrix_ScalarOp::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8465–8465

```
8465 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907906"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::DxilInst_WaveMatrix_SumAccumulate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8473 · function

```
hlsl::DxilInst_WaveMatrix_SumAccumulate::DxilInst_WaveMatrix_SumAccumulate(llvm::Instruction * pInstr)
```

AST · строки 8473–8474

```
8474 Инициализирует — : Instr(pInstr)
8474 Пустое тело функции.
```

<a id="sym-1907907"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8475 · function

```
hlsl::DxilInst_WaveMatrix_SumAccumulate::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::WaveMatrix_SumAccumulate. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8475–8478

```
8476 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::WaveMatrix_SumAccumulate)
```

<a id="sym-1907908"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8480 · function

```
bool hlsl::DxilInst_WaveMatrix_SumAccumulate::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8480–8480

```
8480 Возвращает true
```

<a id="sym-1907909"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8481 · function

```
bool hlsl::DxilInst_WaveMatrix_SumAccumulate::isArgumentListValid() const
```

AST · строки 8481–8485

```
8482 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8483   Возвращает false
8484 Возвращает true
```

<a id="sym-1907910"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8487 · function

```
bool hlsl::DxilInst_WaveMatrix_SumAccumulate::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8487–8487

```
8487 Возвращает false
```

<a id="sym-1907911"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::get_waveMatrixFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8494 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_SumAccumulate::get_waveMatrixFragment() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8494–8494

```
8494 Возвращает Instr->getOperand(1)
```

<a id="sym-1907912"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::set_waveMatrixFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8495 · function

```
void hlsl::DxilInst_WaveMatrix_SumAccumulate::set_waveMatrixFragment(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8495–8495

```
8495 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907913"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::get_waveMatrixInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8496 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_SumAccumulate::get_waveMatrixInput() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8496–8496

```
8496 Возвращает Instr->getOperand(2)
```

<a id="sym-1907914"></a>

## hlsl::DxilInst_WaveMatrix_SumAccumulate::set_waveMatrixInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8497 · function

```
void hlsl::DxilInst_WaveMatrix_SumAccumulate::set_waveMatrixInput(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8497–8497

```
8497 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907915"></a>

## hlsl::DxilInst_WaveMatrix_Add::DxilInst_WaveMatrix_Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8505 · function

```
hlsl::DxilInst_WaveMatrix_Add::DxilInst_WaveMatrix_Add(llvm::Instruction * pInstr)
```

AST · строки 8505–8505

```
8505 Инициализирует — : Instr(pInstr)
8505 Пустое тело функции.
```

<a id="sym-1907916"></a>

## hlsl::DxilInst_WaveMatrix_Add::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8506 · function

```
hlsl::DxilInst_WaveMatrix_Add::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::WaveMatrix_Add. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8506–8509

```
8507 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::WaveMatrix_Add)
```

<a id="sym-1907917"></a>

## hlsl::DxilInst_WaveMatrix_Add::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8511 · function

```
bool hlsl::DxilInst_WaveMatrix_Add::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8511–8511

```
8511 Возвращает true
```

<a id="sym-1907918"></a>

## hlsl::DxilInst_WaveMatrix_Add::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8512 · function

```
bool hlsl::DxilInst_WaveMatrix_Add::isArgumentListValid() const
```

AST · строки 8512–8516

```
8513 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8514   Возвращает false
8515 Возвращает true
```

<a id="sym-1907919"></a>

## hlsl::DxilInst_WaveMatrix_Add::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8518 · function

```
bool hlsl::DxilInst_WaveMatrix_Add::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8518–8518

```
8518 Возвращает false
```

<a id="sym-1907920"></a>

## hlsl::DxilInst_WaveMatrix_Add::get_waveMatrixAccumulator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8525 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Add::get_waveMatrixAccumulator() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8525–8527

```
8526 Возвращает Instr->getOperand(1)
```

<a id="sym-1907921"></a>

## hlsl::DxilInst_WaveMatrix_Add::set_waveMatrixAccumulator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8528 · function

```
void hlsl::DxilInst_WaveMatrix_Add::set_waveMatrixAccumulator(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8528–8530

```
8529 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907922"></a>

## hlsl::DxilInst_WaveMatrix_Add::get_waveMatrixAccumulatorOrFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8531 · function

```
llvm::Value * hlsl::DxilInst_WaveMatrix_Add::get_waveMatrixAccumulatorOrFragment() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8531–8533

```
8532 Возвращает Instr->getOperand(2)
```

<a id="sym-1907923"></a>

## hlsl::DxilInst_WaveMatrix_Add::set_waveMatrixAccumulatorOrFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8534 · function

```
void hlsl::DxilInst_WaveMatrix_Add::set_waveMatrixAccumulatorOrFragment(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8534–8536

```
8535 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907924"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::DxilInst_AllocateNodeOutputRecords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8543 · function

```
hlsl::DxilInst_AllocateNodeOutputRecords::DxilInst_AllocateNodeOutputRecords(llvm::Instruction * pInstr)
```

AST · строки 8543–8544

```
8544 Инициализирует — : Instr(pInstr)
8544 Пустое тело функции.
```

<a id="sym-1907925"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8545 · function

```
hlsl::DxilInst_AllocateNodeOutputRecords::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::AllocateNodeOutputRecords. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8545–8548

```
8546 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::AllocateNodeOutputRecords)
```

<a id="sym-1907926"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8550 · function

```
bool hlsl::DxilInst_AllocateNodeOutputRecords::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8550–8550

```
8550 Возвращает true
```

<a id="sym-1907927"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8551 · function

```
bool hlsl::DxilInst_AllocateNodeOutputRecords::isArgumentListValid() const
```

AST · строки 8551–8555

```
8552 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8553   Возвращает false
8554 Возвращает true
```

<a id="sym-1907928"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8557 · function

```
bool hlsl::DxilInst_AllocateNodeOutputRecords::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8557–8557

```
8557 Возвращает false
```

<a id="sym-1907929"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::get_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8565 · function

```
llvm::Value * hlsl::DxilInst_AllocateNodeOutputRecords::get_output() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8565–8565

```
8565 Возвращает Instr->getOperand(1)
```

<a id="sym-1907930"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::set_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8566 · function

```
void hlsl::DxilInst_AllocateNodeOutputRecords::set_output(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8566–8566

```
8566 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907931"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::get_numRecords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8567 · function

```
llvm::Value * hlsl::DxilInst_AllocateNodeOutputRecords::get_numRecords() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8567–8567

```
8567 Возвращает Instr->getOperand(2)
```

<a id="sym-1907932"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::set_numRecords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8568 · function

```
void hlsl::DxilInst_AllocateNodeOutputRecords::set_numRecords(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8568–8568

```
8568 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907933"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::get_perThread

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8569 · function

```
llvm::Value * hlsl::DxilInst_AllocateNodeOutputRecords::get_perThread() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8569–8569

```
8569 Возвращает Instr->getOperand(3)
```

<a id="sym-1907934"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::set_perThread

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8570 · function

```
void hlsl::DxilInst_AllocateNodeOutputRecords::set_perThread(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8570–8570

```
8570 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907935"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::get_perThread_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8571 · function

```
bool hlsl::DxilInst_AllocateNodeOutputRecords::get_perThread_val() const
```

AST · строки 8571–8574

```
8572 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(3)) ->getZExtValue())
```

<a id="sym-1907936"></a>

## hlsl::DxilInst_AllocateNodeOutputRecords::set_perThread_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8575 · function

```
void hlsl::DxilInst_AllocateNodeOutputRecords::set_perThread_val(bool val)
```

AST · строки 8575–8579

```
8576 Вызывает Instr->setOperand(3, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907937"></a>

## hlsl::DxilInst_GetNodeRecordPtr::DxilInst_GetNodeRecordPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8587 · function

```
hlsl::DxilInst_GetNodeRecordPtr::DxilInst_GetNodeRecordPtr(llvm::Instruction * pInstr)
```

AST · строки 8587–8587

```
8587 Инициализирует — : Instr(pInstr)
8587 Пустое тело функции.
```

<a id="sym-1907938"></a>

## hlsl::DxilInst_GetNodeRecordPtr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8588 · function

```
hlsl::DxilInst_GetNodeRecordPtr::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::GetNodeRecordPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8588–8591

```
8589 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::GetNodeRecordPtr)
```

<a id="sym-1907939"></a>

## hlsl::DxilInst_GetNodeRecordPtr::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8593 · function

```
bool hlsl::DxilInst_GetNodeRecordPtr::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8593–8593

```
8593 Возвращает true
```

<a id="sym-1907940"></a>

## hlsl::DxilInst_GetNodeRecordPtr::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8594 · function

```
bool hlsl::DxilInst_GetNodeRecordPtr::isArgumentListValid() const
```

AST · строки 8594–8598

```
8595 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8596   Возвращает false
8597 Возвращает true
```

<a id="sym-1907941"></a>

## hlsl::DxilInst_GetNodeRecordPtr::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8600 · function

```
bool hlsl::DxilInst_GetNodeRecordPtr::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8600–8600

```
8600 Возвращает false
```

<a id="sym-1907942"></a>

## hlsl::DxilInst_GetNodeRecordPtr::get_recordhandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8607 · function

```
llvm::Value * hlsl::DxilInst_GetNodeRecordPtr::get_recordhandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8607–8607

```
8607 Возвращает Instr->getOperand(1)
```

<a id="sym-1907943"></a>

## hlsl::DxilInst_GetNodeRecordPtr::set_recordhandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8608 · function

```
void hlsl::DxilInst_GetNodeRecordPtr::set_recordhandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8608–8608

```
8608 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907944"></a>

## hlsl::DxilInst_GetNodeRecordPtr::get_arrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8609 · function

```
llvm::Value * hlsl::DxilInst_GetNodeRecordPtr::get_arrayIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8609–8609

```
8609 Возвращает Instr->getOperand(2)
```

<a id="sym-1907945"></a>

## hlsl::DxilInst_GetNodeRecordPtr::set_arrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8610 · function

```
void hlsl::DxilInst_GetNodeRecordPtr::set_arrayIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8610–8610

```
8610 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907946"></a>

## hlsl::DxilInst_IncrementOutputCount::DxilInst_IncrementOutputCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8618 · function

```
hlsl::DxilInst_IncrementOutputCount::DxilInst_IncrementOutputCount(llvm::Instruction * pInstr)
```

AST · строки 8618–8618

```
8618 Инициализирует — : Instr(pInstr)
8618 Пустое тело функции.
```

<a id="sym-1907947"></a>

## hlsl::DxilInst_IncrementOutputCount::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8619 · function

```
hlsl::DxilInst_IncrementOutputCount::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::IncrementOutputCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8619–8622

```
8620 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::IncrementOutputCount)
```

<a id="sym-1907948"></a>

## hlsl::DxilInst_IncrementOutputCount::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8624 · function

```
bool hlsl::DxilInst_IncrementOutputCount::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8624–8624

```
8624 Возвращает true
```

<a id="sym-1907949"></a>

## hlsl::DxilInst_IncrementOutputCount::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8625 · function

```
bool hlsl::DxilInst_IncrementOutputCount::isArgumentListValid() const
```

AST · строки 8625–8629

```
8626 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8627   Возвращает false
8628 Возвращает true
```

<a id="sym-1907950"></a>

## hlsl::DxilInst_IncrementOutputCount::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8631 · function

```
bool hlsl::DxilInst_IncrementOutputCount::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8631–8631

```
8631 Возвращает false
```

<a id="sym-1907951"></a>

## hlsl::DxilInst_IncrementOutputCount::get_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8639 · function

```
llvm::Value * hlsl::DxilInst_IncrementOutputCount::get_output() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8639–8639

```
8639 Возвращает Instr->getOperand(1)
```

<a id="sym-1907952"></a>

## hlsl::DxilInst_IncrementOutputCount::set_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8640 · function

```
void hlsl::DxilInst_IncrementOutputCount::set_output(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8640–8640

```
8640 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907953"></a>

## hlsl::DxilInst_IncrementOutputCount::get_count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8641 · function

```
llvm::Value * hlsl::DxilInst_IncrementOutputCount::get_count() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8641–8641

```
8641 Возвращает Instr->getOperand(2)
```

<a id="sym-1907954"></a>

## hlsl::DxilInst_IncrementOutputCount::set_count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8642 · function

```
void hlsl::DxilInst_IncrementOutputCount::set_count(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8642–8642

```
8642 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907955"></a>

## hlsl::DxilInst_IncrementOutputCount::get_perThread

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8643 · function

```
llvm::Value * hlsl::DxilInst_IncrementOutputCount::get_perThread() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8643–8643

```
8643 Возвращает Instr->getOperand(3)
```

<a id="sym-1907956"></a>

## hlsl::DxilInst_IncrementOutputCount::set_perThread

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8644 · function

```
void hlsl::DxilInst_IncrementOutputCount::set_perThread(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 8644–8644

```
8644 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1907957"></a>

## hlsl::DxilInst_IncrementOutputCount::get_perThread_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8645 · function

```
bool hlsl::DxilInst_IncrementOutputCount::get_perThread_val() const
```

AST · строки 8645–8648

```
8646 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(3)) ->getZExtValue())
```

<a id="sym-1907958"></a>

## hlsl::DxilInst_IncrementOutputCount::set_perThread_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8649 · function

```
void hlsl::DxilInst_IncrementOutputCount::set_perThread_val(bool val)
```

AST · строки 8649–8653

```
8650 Вызывает Instr->setOperand(3, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1907959"></a>

## hlsl::DxilInst_OutputComplete::DxilInst_OutputComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8660 · function

```
hlsl::DxilInst_OutputComplete::DxilInst_OutputComplete(llvm::Instruction * pInstr)
```

AST · строки 8660–8660

```
8660 Инициализирует — : Instr(pInstr)
8660 Пустое тело функции.
```

<a id="sym-1907960"></a>

## hlsl::DxilInst_OutputComplete::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8661 · function

```
hlsl::DxilInst_OutputComplete::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::OutputComplete. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8661–8664

```
8662 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::OutputComplete)
```

<a id="sym-1907961"></a>

## hlsl::DxilInst_OutputComplete::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8666 · function

```
bool hlsl::DxilInst_OutputComplete::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8666–8666

```
8666 Возвращает true
```

<a id="sym-1907962"></a>

## hlsl::DxilInst_OutputComplete::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8667 · function

```
bool hlsl::DxilInst_OutputComplete::isArgumentListValid() const
```

AST · строки 8667–8671

```
8668 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8669   Возвращает false
8670 Возвращает true
```

<a id="sym-1907963"></a>

## hlsl::DxilInst_OutputComplete::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8673 · function

```
bool hlsl::DxilInst_OutputComplete::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8673–8673

```
8673 Возвращает false
```

<a id="sym-1907964"></a>

## hlsl::DxilInst_OutputComplete::get_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8679 · function

```
llvm::Value * hlsl::DxilInst_OutputComplete::get_output() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8679–8679

```
8679 Возвращает Instr->getOperand(1)
```

<a id="sym-1907965"></a>

## hlsl::DxilInst_OutputComplete::set_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8680 · function

```
void hlsl::DxilInst_OutputComplete::set_output(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8680–8680

```
8680 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907966"></a>

## hlsl::DxilInst_GetInputRecordCount::DxilInst_GetInputRecordCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8688 · function

```
hlsl::DxilInst_GetInputRecordCount::DxilInst_GetInputRecordCount(llvm::Instruction * pInstr)
```

AST · строки 8688–8688

```
8688 Инициализирует — : Instr(pInstr)
8688 Пустое тело функции.
```

<a id="sym-1907967"></a>

## hlsl::DxilInst_GetInputRecordCount::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8689 · function

```
hlsl::DxilInst_GetInputRecordCount::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::GetInputRecordCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8689–8692

```
8690 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::GetInputRecordCount)
```

<a id="sym-1907968"></a>

## hlsl::DxilInst_GetInputRecordCount::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8694 · function

```
bool hlsl::DxilInst_GetInputRecordCount::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8694–8694

```
8694 Возвращает true
```

<a id="sym-1907969"></a>

## hlsl::DxilInst_GetInputRecordCount::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8695 · function

```
bool hlsl::DxilInst_GetInputRecordCount::isArgumentListValid() const
```

AST · строки 8695–8699

```
8696 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8697   Возвращает false
8698 Возвращает true
```

<a id="sym-1907970"></a>

## hlsl::DxilInst_GetInputRecordCount::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8701 · function

```
bool hlsl::DxilInst_GetInputRecordCount::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8701–8701

```
8701 Возвращает false
```

<a id="sym-1907971"></a>

## hlsl::DxilInst_GetInputRecordCount::get_input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8707 · function

```
llvm::Value * hlsl::DxilInst_GetInputRecordCount::get_input() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8707–8707

```
8707 Возвращает Instr->getOperand(1)
```

<a id="sym-1907972"></a>

## hlsl::DxilInst_GetInputRecordCount::set_input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8708 · function

```
void hlsl::DxilInst_GetInputRecordCount::set_input(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8708–8708

```
8708 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907973"></a>

## hlsl::DxilInst_FinishedCrossGroupSharing::DxilInst_FinishedCrossGroupSharing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8716 · function

```
hlsl::DxilInst_FinishedCrossGroupSharing::DxilInst_FinishedCrossGroupSharing(llvm::Instruction * pInstr)
```

AST · строки 8716–8717

```
8717 Инициализирует — : Instr(pInstr)
8717 Пустое тело функции.
```

<a id="sym-1907974"></a>

## hlsl::DxilInst_FinishedCrossGroupSharing::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8718 · function

```
hlsl::DxilInst_FinishedCrossGroupSharing::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::FinishedCrossGroupSharing. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8718–8721

```
8719 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::FinishedCrossGroupSharing)
```

<a id="sym-1907975"></a>

## hlsl::DxilInst_FinishedCrossGroupSharing::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8723 · function

```
bool hlsl::DxilInst_FinishedCrossGroupSharing::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8723–8723

```
8723 Возвращает true
```

<a id="sym-1907976"></a>

## hlsl::DxilInst_FinishedCrossGroupSharing::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8724 · function

```
bool hlsl::DxilInst_FinishedCrossGroupSharing::isArgumentListValid() const
```

AST · строки 8724–8728

```
8725 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8726   Возвращает false
8727 Возвращает true
```

<a id="sym-1907977"></a>

## hlsl::DxilInst_FinishedCrossGroupSharing::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8730 · function

```
bool hlsl::DxilInst_FinishedCrossGroupSharing::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8730–8730

```
8730 Возвращает false
```

<a id="sym-1907978"></a>

## hlsl::DxilInst_FinishedCrossGroupSharing::get_input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8736 · function

```
llvm::Value * hlsl::DxilInst_FinishedCrossGroupSharing::get_input() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8736–8736

```
8736 Возвращает Instr->getOperand(1)
```

<a id="sym-1907979"></a>

## hlsl::DxilInst_FinishedCrossGroupSharing::set_input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8737 · function

```
void hlsl::DxilInst_FinishedCrossGroupSharing::set_input(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8737–8737

```
8737 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907980"></a>

## hlsl::DxilInst_BarrierByMemoryType::DxilInst_BarrierByMemoryType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8745 · function

```
hlsl::DxilInst_BarrierByMemoryType::DxilInst_BarrierByMemoryType(llvm::Instruction * pInstr)
```

AST · строки 8745–8745

```
8745 Инициализирует — : Instr(pInstr)
8745 Пустое тело функции.
```

<a id="sym-1907981"></a>

## hlsl::DxilInst_BarrierByMemoryType::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8746 · function

```
hlsl::DxilInst_BarrierByMemoryType::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::BarrierByMemoryType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8746–8749

```
8747 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::BarrierByMemoryType)
```

<a id="sym-1907982"></a>

## hlsl::DxilInst_BarrierByMemoryType::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8751 · function

```
bool hlsl::DxilInst_BarrierByMemoryType::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8751–8751

```
8751 Возвращает true
```

<a id="sym-1907983"></a>

## hlsl::DxilInst_BarrierByMemoryType::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8752 · function

```
bool hlsl::DxilInst_BarrierByMemoryType::isArgumentListValid() const
```

AST · строки 8752–8756

```
8753 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8754   Возвращает false
8755 Возвращает true
```

<a id="sym-1907984"></a>

## hlsl::DxilInst_BarrierByMemoryType::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8758 · function

```
bool hlsl::DxilInst_BarrierByMemoryType::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8758–8758

```
8758 Возвращает false
```

<a id="sym-1907985"></a>

## hlsl::DxilInst_BarrierByMemoryType::get_MemoryTypeFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8765 · function

```
llvm::Value * hlsl::DxilInst_BarrierByMemoryType::get_MemoryTypeFlags() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8765–8765

```
8765 Возвращает Instr->getOperand(1)
```

<a id="sym-1907986"></a>

## hlsl::DxilInst_BarrierByMemoryType::set_MemoryTypeFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8766 · function

```
void hlsl::DxilInst_BarrierByMemoryType::set_MemoryTypeFlags(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8766–8766

```
8766 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1907987"></a>

## hlsl::DxilInst_BarrierByMemoryType::get_MemoryTypeFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8767 · function

```
int32_t hlsl::DxilInst_BarrierByMemoryType::get_MemoryTypeFlags_val() const
```

AST · строки 8767–8770

```
8768 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(1)) ->getZExtValue())
```

<a id="sym-1907988"></a>

## hlsl::DxilInst_BarrierByMemoryType::set_MemoryTypeFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8771 · function

```
void hlsl::DxilInst_BarrierByMemoryType::set_MemoryTypeFlags_val(int32_t val)
```

AST · строки 8771–8775

```
8772 Вызывает Instr->setOperand(1, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1907989"></a>

## hlsl::DxilInst_BarrierByMemoryType::get_SemanticFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8776 · function

```
llvm::Value * hlsl::DxilInst_BarrierByMemoryType::get_SemanticFlags() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8776–8776

```
8776 Возвращает Instr->getOperand(2)
```

<a id="sym-1907990"></a>

## hlsl::DxilInst_BarrierByMemoryType::set_SemanticFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8777 · function

```
void hlsl::DxilInst_BarrierByMemoryType::set_SemanticFlags(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8777–8777

```
8777 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1907991"></a>

## hlsl::DxilInst_BarrierByMemoryType::get_SemanticFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8778 · function

```
int32_t hlsl::DxilInst_BarrierByMemoryType::get_SemanticFlags_val() const
```

AST · строки 8778–8781

```
8779 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1907992"></a>

## hlsl::DxilInst_BarrierByMemoryType::set_SemanticFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8782 · function

```
void hlsl::DxilInst_BarrierByMemoryType::set_SemanticFlags_val(int32_t val)
```

AST · строки 8782–8786

```
8783 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1907993"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::DxilInst_BarrierByMemoryHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8794 · function

```
hlsl::DxilInst_BarrierByMemoryHandle::DxilInst_BarrierByMemoryHandle(llvm::Instruction * pInstr)
```

AST · строки 8794–8794

```
8794 Инициализирует — : Instr(pInstr)
8794 Пустое тело функции.
```

<a id="sym-1907994"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8795 · function

```
hlsl::DxilInst_BarrierByMemoryHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::BarrierByMemoryHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8795–8798

```
8796 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::BarrierByMemoryHandle)
```

<a id="sym-1907995"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8800 · function

```
bool hlsl::DxilInst_BarrierByMemoryHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8800–8800

```
8800 Возвращает true
```

<a id="sym-1907996"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8801 · function

```
bool hlsl::DxilInst_BarrierByMemoryHandle::isArgumentListValid() const
```

AST · строки 8801–8805

```
8802 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8803   Возвращает false
8804 Возвращает true
```

<a id="sym-1907997"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8807 · function

```
bool hlsl::DxilInst_BarrierByMemoryHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8807–8807

```
8807 Возвращает false
```

<a id="sym-1907998"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::get_object

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8814 · function

```
llvm::Value * hlsl::DxilInst_BarrierByMemoryHandle::get_object() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8814–8814

```
8814 Возвращает Instr->getOperand(1)
```

<a id="sym-1907999"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::set_object

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8815 · function

```
void hlsl::DxilInst_BarrierByMemoryHandle::set_object(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8815–8815

```
8815 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908000"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::get_SemanticFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8816 · function

```
llvm::Value * hlsl::DxilInst_BarrierByMemoryHandle::get_SemanticFlags() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8816–8816

```
8816 Возвращает Instr->getOperand(2)
```

