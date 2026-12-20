# Записи 1908001–1909000

[По модулям](README.md) · [Предыдущий том](symbols-1908.md) · [Следующий том](symbols-1910.md)

<a id="sym-1908001"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::set_SemanticFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8817 · function

```
void hlsl::DxilInst_BarrierByMemoryHandle::set_SemanticFlags(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8817–8817

```
8817 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1908002"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::get_SemanticFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8818 · function

```
int32_t hlsl::DxilInst_BarrierByMemoryHandle::get_SemanticFlags_val() const
```

AST · строки 8818–8821

```
8819 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1908003"></a>

## hlsl::DxilInst_BarrierByMemoryHandle::set_SemanticFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8822 · function

```
void hlsl::DxilInst_BarrierByMemoryHandle::set_SemanticFlags_val(int32_t val)
```

AST · строки 8822–8826

```
8823 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1908004"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::DxilInst_BarrierByNodeRecordHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8834 · function

```
hlsl::DxilInst_BarrierByNodeRecordHandle::DxilInst_BarrierByNodeRecordHandle(llvm::Instruction * pInstr)
```

AST · строки 8834–8835

```
8835 Инициализирует — : Instr(pInstr)
8835 Пустое тело функции.
```

<a id="sym-1908005"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8836 · function

```
hlsl::DxilInst_BarrierByNodeRecordHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::BarrierByNodeRecordHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8836–8839

```
8837 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::BarrierByNodeRecordHandle)
```

<a id="sym-1908006"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8841 · function

```
bool hlsl::DxilInst_BarrierByNodeRecordHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8841–8841

```
8841 Возвращает true
```

<a id="sym-1908007"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8842 · function

```
bool hlsl::DxilInst_BarrierByNodeRecordHandle::isArgumentListValid() const
```

AST · строки 8842–8846

```
8843 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8844   Возвращает false
8845 Возвращает true
```

<a id="sym-1908008"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8848 · function

```
bool hlsl::DxilInst_BarrierByNodeRecordHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8848–8848

```
8848 Возвращает false
```

<a id="sym-1908009"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::get_object

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8855 · function

```
llvm::Value * hlsl::DxilInst_BarrierByNodeRecordHandle::get_object() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8855–8855

```
8855 Возвращает Instr->getOperand(1)
```

<a id="sym-1908010"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::set_object

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8856 · function

```
void hlsl::DxilInst_BarrierByNodeRecordHandle::set_object(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8856–8856

```
8856 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908011"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::get_SemanticFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8857 · function

```
llvm::Value * hlsl::DxilInst_BarrierByNodeRecordHandle::get_SemanticFlags() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8857–8857

```
8857 Возвращает Instr->getOperand(2)
```

<a id="sym-1908012"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::set_SemanticFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8858 · function

```
void hlsl::DxilInst_BarrierByNodeRecordHandle::set_SemanticFlags(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8858–8858

```
8858 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1908013"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::get_SemanticFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8859 · function

```
int32_t hlsl::DxilInst_BarrierByNodeRecordHandle::get_SemanticFlags_val() const
```

AST · строки 8859–8862

```
8860 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1908014"></a>

## hlsl::DxilInst_BarrierByNodeRecordHandle::set_SemanticFlags_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8863 · function

```
void hlsl::DxilInst_BarrierByNodeRecordHandle::set_SemanticFlags_val(int32_t val)
```

AST · строки 8863–8867

```
8864 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1908015"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::DxilInst_CreateNodeOutputHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8874 · function

```
hlsl::DxilInst_CreateNodeOutputHandle::DxilInst_CreateNodeOutputHandle(llvm::Instruction * pInstr)
```

AST · строки 8874–8874

```
8874 Инициализирует — : Instr(pInstr)
8874 Пустое тело функции.
```

<a id="sym-1908016"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8875 · function

```
hlsl::DxilInst_CreateNodeOutputHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::CreateNodeOutputHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8875–8878

```
8876 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::CreateNodeOutputHandle)
```

<a id="sym-1908017"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8880 · function

```
bool hlsl::DxilInst_CreateNodeOutputHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8880–8880

```
8880 Возвращает true
```

<a id="sym-1908018"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8881 · function

```
bool hlsl::DxilInst_CreateNodeOutputHandle::isArgumentListValid() const
```

AST · строки 8881–8885

```
8882 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8883   Возвращает false
8884 Возвращает true
```

<a id="sym-1908019"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8887 · function

```
bool hlsl::DxilInst_CreateNodeOutputHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8887–8887

```
8887 Возвращает false
```

<a id="sym-1908020"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::get_MetadataIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8893 · function

```
llvm::Value * hlsl::DxilInst_CreateNodeOutputHandle::get_MetadataIdx() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8893–8893

```
8893 Возвращает Instr->getOperand(1)
```

<a id="sym-1908021"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::set_MetadataIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8894 · function

```
void hlsl::DxilInst_CreateNodeOutputHandle::set_MetadataIdx(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8894–8894

```
8894 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908022"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::get_MetadataIdx_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8895 · function

```
int32_t hlsl::DxilInst_CreateNodeOutputHandle::get_MetadataIdx_val() const
```

AST · строки 8895–8898

```
8896 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(1)) ->getZExtValue())
```

<a id="sym-1908023"></a>

## hlsl::DxilInst_CreateNodeOutputHandle::set_MetadataIdx_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8899 · function

```
void hlsl::DxilInst_CreateNodeOutputHandle::set_MetadataIdx_val(int32_t val)
```

AST · строки 8899–8903

```
8900 Вызывает Instr->setOperand(1, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1908024"></a>

## hlsl::DxilInst_IndexNodeHandle::DxilInst_IndexNodeHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8911 · function

```
hlsl::DxilInst_IndexNodeHandle::DxilInst_IndexNodeHandle(llvm::Instruction * pInstr)
```

AST · строки 8911–8911

```
8911 Инициализирует — : Instr(pInstr)
8911 Пустое тело функции.
```

<a id="sym-1908025"></a>

## hlsl::DxilInst_IndexNodeHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8912 · function

```
hlsl::DxilInst_IndexNodeHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IndexNodeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8912–8915

```
8913 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IndexNodeHandle)
```

<a id="sym-1908026"></a>

## hlsl::DxilInst_IndexNodeHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8917 · function

```
bool hlsl::DxilInst_IndexNodeHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8917–8917

```
8917 Возвращает true
```

<a id="sym-1908027"></a>

## hlsl::DxilInst_IndexNodeHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8918 · function

```
bool hlsl::DxilInst_IndexNodeHandle::isArgumentListValid() const
```

AST · строки 8918–8922

```
8919 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8920   Возвращает false
8921 Возвращает true
```

<a id="sym-1908028"></a>

## hlsl::DxilInst_IndexNodeHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8924 · function

```
bool hlsl::DxilInst_IndexNodeHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8924–8924

```
8924 Возвращает false
```

<a id="sym-1908029"></a>

## hlsl::DxilInst_IndexNodeHandle::get_NodeOutputHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8931 · function

```
llvm::Value * hlsl::DxilInst_IndexNodeHandle::get_NodeOutputHandle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8931–8931

```
8931 Возвращает Instr->getOperand(1)
```

<a id="sym-1908030"></a>

## hlsl::DxilInst_IndexNodeHandle::set_NodeOutputHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8932 · function

```
void hlsl::DxilInst_IndexNodeHandle::set_NodeOutputHandle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8932–8932

```
8932 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908031"></a>

## hlsl::DxilInst_IndexNodeHandle::get_ArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8933 · function

```
llvm::Value * hlsl::DxilInst_IndexNodeHandle::get_ArrayIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8933–8933

```
8933 Возвращает Instr->getOperand(2)
```

<a id="sym-1908032"></a>

## hlsl::DxilInst_IndexNodeHandle::set_ArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8934 · function

```
void hlsl::DxilInst_IndexNodeHandle::set_ArrayIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8934–8934

```
8934 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1908033"></a>

## hlsl::DxilInst_AnnotateNodeHandle::DxilInst_AnnotateNodeHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8941 · function

```
hlsl::DxilInst_AnnotateNodeHandle::DxilInst_AnnotateNodeHandle(llvm::Instruction * pInstr)
```

AST · строки 8941–8941

```
8941 Инициализирует — : Instr(pInstr)
8941 Пустое тело функции.
```

<a id="sym-1908034"></a>

## hlsl::DxilInst_AnnotateNodeHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8942 · function

```
hlsl::DxilInst_AnnotateNodeHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::AnnotateNodeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8942–8945

```
8943 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::AnnotateNodeHandle)
```

<a id="sym-1908035"></a>

## hlsl::DxilInst_AnnotateNodeHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8947 · function

```
bool hlsl::DxilInst_AnnotateNodeHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8947–8947

```
8947 Возвращает true
```

<a id="sym-1908036"></a>

## hlsl::DxilInst_AnnotateNodeHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8948 · function

```
bool hlsl::DxilInst_AnnotateNodeHandle::isArgumentListValid() const
```

AST · строки 8948–8952

```
8949 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8950   Возвращает false
8951 Возвращает true
```

<a id="sym-1908037"></a>

## hlsl::DxilInst_AnnotateNodeHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8954 · function

```
bool hlsl::DxilInst_AnnotateNodeHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8954–8954

```
8954 Возвращает false
```

<a id="sym-1908038"></a>

## hlsl::DxilInst_AnnotateNodeHandle::get_node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8961 · function

```
llvm::Value * hlsl::DxilInst_AnnotateNodeHandle::get_node() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8961–8961

```
8961 Возвращает Instr->getOperand(1)
```

<a id="sym-1908039"></a>

## hlsl::DxilInst_AnnotateNodeHandle::set_node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8962 · function

```
void hlsl::DxilInst_AnnotateNodeHandle::set_node(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8962–8962

```
8962 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908040"></a>

## hlsl::DxilInst_AnnotateNodeHandle::get_props

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8963 · function

```
llvm::Value * hlsl::DxilInst_AnnotateNodeHandle::get_props() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8963–8963

```
8963 Возвращает Instr->getOperand(2)
```

<a id="sym-1908041"></a>

## hlsl::DxilInst_AnnotateNodeHandle::set_props

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8964 · function

```
void hlsl::DxilInst_AnnotateNodeHandle::set_props(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 8964–8964

```
8964 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1908042"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::DxilInst_CreateNodeInputRecordHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8971 · function

```
hlsl::DxilInst_CreateNodeInputRecordHandle::DxilInst_CreateNodeInputRecordHandle(llvm::Instruction * pInstr)
```

AST · строки 8971–8972

```
8972 Инициализирует — : Instr(pInstr)
8972 Пустое тело функции.
```

<a id="sym-1908043"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8973 · function

```
hlsl::DxilInst_CreateNodeInputRecordHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::CreateNodeInputRecordHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8973–8976

```
8974 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::CreateNodeInputRecordHandle)
```

<a id="sym-1908044"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8978 · function

```
bool hlsl::DxilInst_CreateNodeInputRecordHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8978–8978

```
8978 Возвращает true
```

<a id="sym-1908045"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8979 · function

```
bool hlsl::DxilInst_CreateNodeInputRecordHandle::isArgumentListValid() const
```

AST · строки 8979–8983

```
8980 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
8981   Возвращает false
8982 Возвращает true
```

<a id="sym-1908046"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8985 · function

```
bool hlsl::DxilInst_CreateNodeInputRecordHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8985–8985

```
8985 Возвращает false
```

<a id="sym-1908047"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::get_MetadataIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8991 · function

```
llvm::Value * hlsl::DxilInst_CreateNodeInputRecordHandle::get_MetadataIdx() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8991–8991

```
8991 Возвращает Instr->getOperand(1)
```

<a id="sym-1908048"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::set_MetadataIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8992 · function

```
void hlsl::DxilInst_CreateNodeInputRecordHandle::set_MetadataIdx(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 8992–8992

```
8992 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908049"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::get_MetadataIdx_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8993 · function

```
int32_t hlsl::DxilInst_CreateNodeInputRecordHandle::get_MetadataIdx_val() const
```

AST · строки 8993–8996

```
8994 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(1)) ->getZExtValue())
```

<a id="sym-1908050"></a>

## hlsl::DxilInst_CreateNodeInputRecordHandle::set_MetadataIdx_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 8997 · function

```
void hlsl::DxilInst_CreateNodeInputRecordHandle::set_MetadataIdx_val(int32_t val)
```

AST · строки 8997–9001

```
8998 Вызывает Instr->setOperand(1, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1908051"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::DxilInst_AnnotateNodeRecordHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9008 · function

```
hlsl::DxilInst_AnnotateNodeRecordHandle::DxilInst_AnnotateNodeRecordHandle(llvm::Instruction * pInstr)
```

AST · строки 9008–9009

```
9009 Инициализирует — : Instr(pInstr)
9009 Пустое тело функции.
```

<a id="sym-1908052"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9010 · function

```
hlsl::DxilInst_AnnotateNodeRecordHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::AnnotateNodeRecordHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9010–9013

```
9011 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::AnnotateNodeRecordHandle)
```

<a id="sym-1908053"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9015 · function

```
bool hlsl::DxilInst_AnnotateNodeRecordHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9015–9015

```
9015 Возвращает true
```

<a id="sym-1908054"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9016 · function

```
bool hlsl::DxilInst_AnnotateNodeRecordHandle::isArgumentListValid() const
```

AST · строки 9016–9020

```
9017 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
9018   Возвращает false
9019 Возвращает true
```

<a id="sym-1908055"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9022 · function

```
bool hlsl::DxilInst_AnnotateNodeRecordHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9022–9022

```
9022 Возвращает false
```

<a id="sym-1908056"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::get_noderecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9029 · function

```
llvm::Value * hlsl::DxilInst_AnnotateNodeRecordHandle::get_noderecord() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9029–9029

```
9029 Возвращает Instr->getOperand(1)
```

<a id="sym-1908057"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::set_noderecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9030 · function

```
void hlsl::DxilInst_AnnotateNodeRecordHandle::set_noderecord(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 9030–9030

```
9030 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908058"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::get_props

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9031 · function

```
llvm::Value * hlsl::DxilInst_AnnotateNodeRecordHandle::get_props() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9031–9031

```
9031 Возвращает Instr->getOperand(2)
```

<a id="sym-1908059"></a>

## hlsl::DxilInst_AnnotateNodeRecordHandle::set_props

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9032 · function

```
void hlsl::DxilInst_AnnotateNodeRecordHandle::set_props(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 9032–9032

```
9032 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1908060"></a>

## hlsl::DxilInst_NodeOutputIsValid::DxilInst_NodeOutputIsValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9040 · function

```
hlsl::DxilInst_NodeOutputIsValid::DxilInst_NodeOutputIsValid(llvm::Instruction * pInstr)
```

AST · строки 9040–9040

```
9040 Инициализирует — : Instr(pInstr)
9040 Пустое тело функции.
```

<a id="sym-1908061"></a>

## hlsl::DxilInst_NodeOutputIsValid::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9041 · function

```
hlsl::DxilInst_NodeOutputIsValid::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::NodeOutputIsValid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9041–9044

```
9042 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::NodeOutputIsValid)
```

<a id="sym-1908062"></a>

## hlsl::DxilInst_NodeOutputIsValid::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9046 · function

```
bool hlsl::DxilInst_NodeOutputIsValid::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9046–9046

```
9046 Возвращает true
```

<a id="sym-1908063"></a>

## hlsl::DxilInst_NodeOutputIsValid::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9047 · function

```
bool hlsl::DxilInst_NodeOutputIsValid::isArgumentListValid() const
```

AST · строки 9047–9051

```
9048 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
9049   Возвращает false
9050 Возвращает true
```

<a id="sym-1908064"></a>

## hlsl::DxilInst_NodeOutputIsValid::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9053 · function

```
bool hlsl::DxilInst_NodeOutputIsValid::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9053–9053

```
9053 Возвращает false
```

<a id="sym-1908065"></a>

## hlsl::DxilInst_NodeOutputIsValid::get_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9059 · function

```
llvm::Value * hlsl::DxilInst_NodeOutputIsValid::get_output() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9059–9059

```
9059 Возвращает Instr->getOperand(1)
```

<a id="sym-1908066"></a>

## hlsl::DxilInst_NodeOutputIsValid::set_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9060 · function

```
void hlsl::DxilInst_NodeOutputIsValid::set_output(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 9060–9060

```
9060 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908067"></a>

## hlsl::DxilInst_GetRemainingRecursionLevels::DxilInst_GetRemainingRecursionLevels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9067 · function

```
hlsl::DxilInst_GetRemainingRecursionLevels::DxilInst_GetRemainingRecursionLevels(llvm::Instruction * pInstr)
```

AST · строки 9067–9068

```
9068 Инициализирует — : Instr(pInstr)
9068 Пустое тело функции.
```

<a id="sym-1908068"></a>

## hlsl::DxilInst_GetRemainingRecursionLevels::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9069 · function

```
hlsl::DxilInst_GetRemainingRecursionLevels::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::GetRemainingRecursionLevels. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9069–9072

```
9070 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::GetRemainingRecursionLevels)
```

<a id="sym-1908069"></a>

## hlsl::DxilInst_GetRemainingRecursionLevels::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9074 · function

```
bool hlsl::DxilInst_GetRemainingRecursionLevels::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9074–9074

```
9074 Возвращает true
```

<a id="sym-1908070"></a>

## hlsl::DxilInst_GetRemainingRecursionLevels::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9075 · function

```
bool hlsl::DxilInst_GetRemainingRecursionLevels::isArgumentListValid() const
```

AST · строки 9075–9079

```
9076 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
9077   Возвращает false
9078 Возвращает true
```

<a id="sym-1908071"></a>

## hlsl::DxilInst_GetRemainingRecursionLevels::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9081 · function

```
bool hlsl::DxilInst_GetRemainingRecursionLevels::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9081–9081

```
9081 Возвращает false
```

<a id="sym-1908072"></a>

## hlsl::DxilInst_SampleCmpGrad::DxilInst_SampleCmpGrad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9089 · function

```
hlsl::DxilInst_SampleCmpGrad::DxilInst_SampleCmpGrad(llvm::Instruction * pInstr)
```

AST · строки 9089–9089

```
9089 Инициализирует — : Instr(pInstr)
9089 Пустое тело функции.
```

<a id="sym-1908073"></a>

## hlsl::DxilInst_SampleCmpGrad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9090 · function

```
hlsl::DxilInst_SampleCmpGrad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleCmpGrad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9090–9093

```
9091 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleCmpGrad)
```

<a id="sym-1908074"></a>

## hlsl::DxilInst_SampleCmpGrad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9095 · function

```
bool hlsl::DxilInst_SampleCmpGrad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9095–9095

```
9095 Возвращает true
```

<a id="sym-1908075"></a>

## hlsl::DxilInst_SampleCmpGrad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9096 · function

```
bool hlsl::DxilInst_SampleCmpGrad::isArgumentListValid() const
```

AST · строки 9096–9100

```
9097 Если (18 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
9098   Возвращает false
9099 Возвращает true
```

<a id="sym-1908076"></a>

## hlsl::DxilInst_SampleCmpGrad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9102 · function

```
bool hlsl::DxilInst_SampleCmpGrad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9102–9102

```
9102 Возвращает false
```

<a id="sym-1908077"></a>

## hlsl::DxilInst_SampleCmpGrad::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9124 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9124–9124

```
9124 Возвращает Instr->getOperand(1)
```

<a id="sym-1908078"></a>

## hlsl::DxilInst_SampleCmpGrad::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9125 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 9125–9125

```
9125 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908079"></a>

## hlsl::DxilInst_SampleCmpGrad::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9126 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9126–9126

```
9126 Возвращает Instr->getOperand(2)
```

<a id="sym-1908080"></a>

## hlsl::DxilInst_SampleCmpGrad::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9127 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 9127–9127

```
9127 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1908081"></a>

## hlsl::DxilInst_SampleCmpGrad::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9128 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9128–9128

```
9128 Возвращает Instr->getOperand(3)
```

<a id="sym-1908082"></a>

## hlsl::DxilInst_SampleCmpGrad::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9129 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 9129–9129

```
9129 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1908083"></a>

## hlsl::DxilInst_SampleCmpGrad::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9130 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9130–9130

```
9130 Возвращает Instr->getOperand(4)
```

<a id="sym-1908084"></a>

## hlsl::DxilInst_SampleCmpGrad::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9131 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 9131–9131

```
9131 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1908085"></a>

## hlsl::DxilInst_SampleCmpGrad::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9132 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9132–9132

```
9132 Возвращает Instr->getOperand(5)
```

<a id="sym-1908086"></a>

## hlsl::DxilInst_SampleCmpGrad::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9133 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 9133–9133

```
9133 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1908087"></a>

## hlsl::DxilInst_SampleCmpGrad::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9134 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9134–9134

```
9134 Возвращает Instr->getOperand(6)
```

<a id="sym-1908088"></a>

## hlsl::DxilInst_SampleCmpGrad::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9135 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 9135–9135

```
9135 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1908089"></a>

## hlsl::DxilInst_SampleCmpGrad::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9136 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9136–9136

```
9136 Возвращает Instr->getOperand(7)
```

<a id="sym-1908090"></a>

## hlsl::DxilInst_SampleCmpGrad::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9137 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 9137–9137

```
9137 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1908091"></a>

## hlsl::DxilInst_SampleCmpGrad::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9138 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9138–9138

```
9138 Возвращает Instr->getOperand(8)
```

<a id="sym-1908092"></a>

## hlsl::DxilInst_SampleCmpGrad::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9139 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 9139–9139

```
9139 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1908093"></a>

## hlsl::DxilInst_SampleCmpGrad::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9140 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9140–9140

```
9140 Возвращает Instr->getOperand(9)
```

<a id="sym-1908094"></a>

## hlsl::DxilInst_SampleCmpGrad::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9141 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 9141–9141

```
9141 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1908095"></a>

## hlsl::DxilInst_SampleCmpGrad::get_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9142 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_compareValue() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9142–9142

```
9142 Возвращает Instr->getOperand(10)
```

<a id="sym-1908096"></a>

## hlsl::DxilInst_SampleCmpGrad::set_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9143 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_compareValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 9143–9143

```
9143 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1908097"></a>

## hlsl::DxilInst_SampleCmpGrad::get_ddx0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9144 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_ddx0() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9144–9144

```
9144 Возвращает Instr->getOperand(11)
```

<a id="sym-1908098"></a>

## hlsl::DxilInst_SampleCmpGrad::set_ddx0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9145 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_ddx0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 9145–9145

```
9145 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1908099"></a>

## hlsl::DxilInst_SampleCmpGrad::get_ddx1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9146 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_ddx1() const
```

Возвращает результат Instr->getOperand с аргументами 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9146–9146

```
9146 Возвращает Instr->getOperand(12)
```

<a id="sym-1908100"></a>

## hlsl::DxilInst_SampleCmpGrad::set_ddx1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9147 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_ddx1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 12, val. Сам вызов записан как отдельная инструкция.

AST · строки 9147–9147

```
9147 Вызывает Instr->setOperand(12, val)
```

<a id="sym-1908101"></a>

## hlsl::DxilInst_SampleCmpGrad::get_ddx2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9148 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_ddx2() const
```

Возвращает результат Instr->getOperand с аргументами 13. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9148–9148

```
9148 Возвращает Instr->getOperand(13)
```

<a id="sym-1908102"></a>

## hlsl::DxilInst_SampleCmpGrad::set_ddx2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9149 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_ddx2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 13, val. Сам вызов записан как отдельная инструкция.

AST · строки 9149–9149

```
9149 Вызывает Instr->setOperand(13, val)
```

<a id="sym-1908103"></a>

## hlsl::DxilInst_SampleCmpGrad::get_ddy0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9150 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_ddy0() const
```

Возвращает результат Instr->getOperand с аргументами 14. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9150–9150

```
9150 Возвращает Instr->getOperand(14)
```

<a id="sym-1908104"></a>

## hlsl::DxilInst_SampleCmpGrad::set_ddy0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9151 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_ddy0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 14, val. Сам вызов записан как отдельная инструкция.

AST · строки 9151–9151

```
9151 Вызывает Instr->setOperand(14, val)
```

<a id="sym-1908105"></a>

## hlsl::DxilInst_SampleCmpGrad::get_ddy1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9152 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_ddy1() const
```

Возвращает результат Instr->getOperand с аргументами 15. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9152–9152

```
9152 Возвращает Instr->getOperand(15)
```

<a id="sym-1908106"></a>

## hlsl::DxilInst_SampleCmpGrad::set_ddy1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9153 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_ddy1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 15, val. Сам вызов записан как отдельная инструкция.

AST · строки 9153–9153

```
9153 Вызывает Instr->setOperand(15, val)
```

<a id="sym-1908107"></a>

## hlsl::DxilInst_SampleCmpGrad::get_ddy2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9154 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_ddy2() const
```

Возвращает результат Instr->getOperand с аргументами 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9154–9154

```
9154 Возвращает Instr->getOperand(16)
```

<a id="sym-1908108"></a>

## hlsl::DxilInst_SampleCmpGrad::set_ddy2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9155 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_ddy2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 16, val. Сам вызов записан как отдельная инструкция.

AST · строки 9155–9155

```
9155 Вызывает Instr->setOperand(16, val)
```

<a id="sym-1908109"></a>

## hlsl::DxilInst_SampleCmpGrad::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9156 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpGrad::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 17. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9156–9156

```
9156 Возвращает Instr->getOperand(17)
```

<a id="sym-1908110"></a>

## hlsl::DxilInst_SampleCmpGrad::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9157 · function

```
void hlsl::DxilInst_SampleCmpGrad::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 17, val. Сам вызов записан как отдельная инструкция.

AST · строки 9157–9157

```
9157 Вызывает Instr->setOperand(17, val)
```

<a id="sym-1908111"></a>

## hlsl::DxilInst_SampleCmpBias::DxilInst_SampleCmpBias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9166 · function

```
hlsl::DxilInst_SampleCmpBias::DxilInst_SampleCmpBias(llvm::Instruction * pInstr)
```

AST · строки 9166–9166

```
9166 Инициализирует — : Instr(pInstr)
9166 Пустое тело функции.
```

<a id="sym-1908112"></a>

## hlsl::DxilInst_SampleCmpBias::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9167 · function

```
hlsl::DxilInst_SampleCmpBias::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleCmpBias. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9167–9170

```
9168 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleCmpBias)
```

<a id="sym-1908113"></a>

## hlsl::DxilInst_SampleCmpBias::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9172 · function

```
bool hlsl::DxilInst_SampleCmpBias::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9172–9172

```
9172 Возвращает true
```

<a id="sym-1908114"></a>

## hlsl::DxilInst_SampleCmpBias::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9173 · function

```
bool hlsl::DxilInst_SampleCmpBias::isArgumentListValid() const
```

AST · строки 9173–9177

```
9174 Если (13 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
9175   Возвращает false
9176 Возвращает true
```

<a id="sym-1908115"></a>

## hlsl::DxilInst_SampleCmpBias::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9179 · function

```
bool hlsl::DxilInst_SampleCmpBias::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9179–9179

```
9179 Возвращает false
```

<a id="sym-1908116"></a>

## hlsl::DxilInst_SampleCmpBias::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9196 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9196–9196

```
9196 Возвращает Instr->getOperand(1)
```

<a id="sym-1908117"></a>

## hlsl::DxilInst_SampleCmpBias::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9197 · function

```
void hlsl::DxilInst_SampleCmpBias::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 9197–9197

```
9197 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1908118"></a>

## hlsl::DxilInst_SampleCmpBias::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9198 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9198–9198

```
9198 Возвращает Instr->getOperand(2)
```

<a id="sym-1908119"></a>

## hlsl::DxilInst_SampleCmpBias::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9199 · function

```
void hlsl::DxilInst_SampleCmpBias::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 9199–9199

```
9199 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1908120"></a>

## hlsl::DxilInst_SampleCmpBias::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9200 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9200–9200

```
9200 Возвращает Instr->getOperand(3)
```

<a id="sym-1908121"></a>

## hlsl::DxilInst_SampleCmpBias::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9201 · function

```
void hlsl::DxilInst_SampleCmpBias::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 9201–9201

```
9201 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1908122"></a>

## hlsl::DxilInst_SampleCmpBias::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9202 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9202–9202

```
9202 Возвращает Instr->getOperand(4)
```

<a id="sym-1908123"></a>

## hlsl::DxilInst_SampleCmpBias::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9203 · function

```
void hlsl::DxilInst_SampleCmpBias::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 9203–9203

```
9203 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1908124"></a>

## hlsl::DxilInst_SampleCmpBias::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9204 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9204–9204

```
9204 Возвращает Instr->getOperand(5)
```

<a id="sym-1908125"></a>

## hlsl::DxilInst_SampleCmpBias::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9205 · function

```
void hlsl::DxilInst_SampleCmpBias::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 9205–9205

```
9205 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1908126"></a>

## hlsl::DxilInst_SampleCmpBias::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9206 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9206–9206

```
9206 Возвращает Instr->getOperand(6)
```

<a id="sym-1908127"></a>

## hlsl::DxilInst_SampleCmpBias::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9207 · function

```
void hlsl::DxilInst_SampleCmpBias::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 9207–9207

```
9207 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1908128"></a>

## hlsl::DxilInst_SampleCmpBias::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9208 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9208–9208

```
9208 Возвращает Instr->getOperand(7)
```

<a id="sym-1908129"></a>

## hlsl::DxilInst_SampleCmpBias::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9209 · function

```
void hlsl::DxilInst_SampleCmpBias::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 9209–9209

```
9209 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1908130"></a>

## hlsl::DxilInst_SampleCmpBias::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9210 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9210–9210

```
9210 Возвращает Instr->getOperand(8)
```

<a id="sym-1908131"></a>

## hlsl::DxilInst_SampleCmpBias::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9211 · function

```
void hlsl::DxilInst_SampleCmpBias::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 9211–9211

```
9211 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1908132"></a>

## hlsl::DxilInst_SampleCmpBias::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9212 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9212–9212

```
9212 Возвращает Instr->getOperand(9)
```

<a id="sym-1908133"></a>

## hlsl::DxilInst_SampleCmpBias::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9213 · function

```
void hlsl::DxilInst_SampleCmpBias::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 9213–9213

```
9213 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1908134"></a>

## hlsl::DxilInst_SampleCmpBias::get_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9214 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_compareValue() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9214–9214

```
9214 Возвращает Instr->getOperand(10)
```

<a id="sym-1908135"></a>

## hlsl::DxilInst_SampleCmpBias::set_compareValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9215 · function

```
void hlsl::DxilInst_SampleCmpBias::set_compareValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 9215–9215

```
9215 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1908136"></a>

## hlsl::DxilInst_SampleCmpBias::get_bias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9216 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_bias() const
```

Возвращает результат Instr->getOperand с аргументами 11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9216–9216

```
9216 Возвращает Instr->getOperand(11)
```

<a id="sym-1908137"></a>

## hlsl::DxilInst_SampleCmpBias::set_bias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9217 · function

```
void hlsl::DxilInst_SampleCmpBias::set_bias(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 11, val. Сам вызов записан как отдельная инструкция.

AST · строки 9217–9217

```
9217 Вызывает Instr->setOperand(11, val)
```

<a id="sym-1908138"></a>

## hlsl::DxilInst_SampleCmpBias::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9218 · function

```
llvm::Value * hlsl::DxilInst_SampleCmpBias::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9218–9218

```
9218 Возвращает Instr->getOperand(12)
```

<a id="sym-1908139"></a>

## hlsl::DxilInst_SampleCmpBias::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9219 · function

```
void hlsl::DxilInst_SampleCmpBias::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 12, val. Сам вызов записан как отдельная инструкция.

AST · строки 9219–9219

```
9219 Вызывает Instr->setOperand(12, val)
```

<a id="sym-1908140"></a>

## hlsl::DxilInst_StartVertexLocation::DxilInst_StartVertexLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9227 · function

```
hlsl::DxilInst_StartVertexLocation::DxilInst_StartVertexLocation(llvm::Instruction * pInstr)
```

AST · строки 9227–9227

```
9227 Инициализирует — : Instr(pInstr)
9227 Пустое тело функции.
```

<a id="sym-1908141"></a>

## hlsl::DxilInst_StartVertexLocation::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9228 · function

```
hlsl::DxilInst_StartVertexLocation::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::StartVertexLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9228–9231

```
9229 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::StartVertexLocation)
```

<a id="sym-1908142"></a>

## hlsl::DxilInst_StartVertexLocation::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9233 · function

```
bool hlsl::DxilInst_StartVertexLocation::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9233–9233

```
9233 Возвращает true
```

<a id="sym-1908143"></a>

## hlsl::DxilInst_StartVertexLocation::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9234 · function

```
bool hlsl::DxilInst_StartVertexLocation::isArgumentListValid() const
```

AST · строки 9234–9238

```
9235 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
9236   Возвращает false
9237 Возвращает true
```

<a id="sym-1908144"></a>

## hlsl::DxilInst_StartVertexLocation::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9240 · function

```
bool hlsl::DxilInst_StartVertexLocation::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9240–9240

```
9240 Возвращает false
```

<a id="sym-1908145"></a>

## hlsl::DxilInst_StartInstanceLocation::DxilInst_StartInstanceLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9247 · function

```
hlsl::DxilInst_StartInstanceLocation::DxilInst_StartInstanceLocation(llvm::Instruction * pInstr)
```

AST · строки 9247–9247

```
9247 Инициализирует — : Instr(pInstr)
9247 Пустое тело функции.
```

<a id="sym-1908146"></a>

## hlsl::DxilInst_StartInstanceLocation::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9248 · function

```
hlsl::DxilInst_StartInstanceLocation::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами  Instr, hlsl::OP::OpCode::StartInstanceLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9248–9251

```
9249 Возвращает hlsl::OP::IsDxilOpFuncCallInst( Instr, hlsl::OP::OpCode::StartInstanceLocation)
```

<a id="sym-1908147"></a>

## hlsl::DxilInst_StartInstanceLocation::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9253 · function

```
bool hlsl::DxilInst_StartInstanceLocation::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9253–9253

```
9253 Возвращает true
```

<a id="sym-1908148"></a>

## hlsl::DxilInst_StartInstanceLocation::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9254 · function

```
bool hlsl::DxilInst_StartInstanceLocation::isArgumentListValid() const
```

AST · строки 9254–9258

```
9255 Если (1 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
9256   Возвращает false
9257 Возвращает true
```

<a id="sym-1908149"></a>

## hlsl::DxilInst_StartInstanceLocation::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 9260 · function

```
bool hlsl::DxilInst_StartInstanceLocation::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9260–9260

```
9260 Возвращает false
```

<a id="sym-1908150"></a>

## hlsl::InterpolationMode::InterpolationMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 23 · prototype

```
hlsl::InterpolationMode::InterpolationMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908151"></a>

## hlsl::InterpolationMode::InterpolationMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 24 · prototype

```
hlsl::InterpolationMode::InterpolationMode(const InterpolationMode & Mode)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1908152"></a>

## hlsl::InterpolationMode::InterpolationMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 25 · prototype

```
hlsl::InterpolationMode::InterpolationMode(Kind Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908153"></a>

## hlsl::InterpolationMode::InterpolationMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 26 · prototype

```
hlsl::InterpolationMode::InterpolationMode(unsigned long long Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908154"></a>

## hlsl::InterpolationMode::InterpolationMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 27 · prototype

```
hlsl::InterpolationMode::InterpolationMode(bool bNoInterpolation,bool bLinear,bool bNoperspective,bool bCentroid,bool bSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908155"></a>

## hlsl::InterpolationMode::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 29 · prototype

```
InterpolationMode & hlsl::InterpolationMode::operator =(const InterpolationMode & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908156"></a>

## hlsl::InterpolationMode::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 30 · prototype

```
bool hlsl::InterpolationMode::operator ==(const InterpolationMode & o) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908157"></a>

## hlsl::InterpolationMode::IsValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 32 · function

```
bool hlsl::InterpolationMode::IsValid() const
```

AST · строки 32–34

```
33 Возвращает m_Kind >= Kind::Undefined && m_Kind < Kind::Invalid
```

<a id="sym-1908158"></a>

## hlsl::InterpolationMode::IsUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 35 · function

```
bool hlsl::InterpolationMode::IsUndefined() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Undefined.

AST · строки 35–35

```
35 Возвращает m_Kind == Kind::Undefined
```

<a id="sym-1908159"></a>

## hlsl::InterpolationMode::IsConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 36 · function

```
bool hlsl::InterpolationMode::IsConstant() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Constant.

AST · строки 36–36

```
36 Возвращает m_Kind == Kind::Constant
```

<a id="sym-1908160"></a>

## hlsl::InterpolationMode::IsLinear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 37 · function

```
bool hlsl::InterpolationMode::IsLinear() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Linear.

AST · строки 37–37

```
37 Возвращает m_Kind == Kind::Linear
```

<a id="sym-1908161"></a>

## hlsl::InterpolationMode::IsLinearCentroid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 38 · function

```
bool hlsl::InterpolationMode::IsLinearCentroid() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::LinearCentroid.

AST · строки 38–38

```
38 Возвращает m_Kind == Kind::LinearCentroid
```

<a id="sym-1908162"></a>

## hlsl::InterpolationMode::IsLinearNoperspective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 39 · function

```
bool hlsl::InterpolationMode::IsLinearNoperspective() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::LinearNoperspective.

AST · строки 39–41

```
40 Возвращает m_Kind == Kind::LinearNoperspective
```

<a id="sym-1908163"></a>

## hlsl::InterpolationMode::IsLinearNoperspectiveCentroid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 42 · function

```
bool hlsl::InterpolationMode::IsLinearNoperspectiveCentroid() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::LinearNoperspectiveCentroid.

AST · строки 42–44

```
43 Возвращает m_Kind == Kind::LinearNoperspectiveCentroid
```

<a id="sym-1908164"></a>

## hlsl::InterpolationMode::IsLinearSample

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 45 · function

```
bool hlsl::InterpolationMode::IsLinearSample() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::LinearSample.

AST · строки 45–45

```
45 Возвращает m_Kind == Kind::LinearSample
```

<a id="sym-1908165"></a>

## hlsl::InterpolationMode::IsLinearNoperspectiveSample

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 46 · function

```
bool hlsl::InterpolationMode::IsLinearNoperspectiveSample() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::LinearNoperspectiveSample.

AST · строки 46–48

```
47 Возвращает m_Kind == Kind::LinearNoperspectiveSample
```

<a id="sym-1908166"></a>

## hlsl::InterpolationMode::IsAnyLinear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 50 · prototype

```
bool hlsl::InterpolationMode::IsAnyLinear() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908167"></a>

## hlsl::InterpolationMode::IsAnyNoPerspective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 51 · prototype

```
bool hlsl::InterpolationMode::IsAnyNoPerspective() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908168"></a>

## hlsl::InterpolationMode::IsAnyCentroid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 52 · prototype

```
bool hlsl::InterpolationMode::IsAnyCentroid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908169"></a>

## hlsl::InterpolationMode::IsAnySample

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 53 · prototype

```
bool hlsl::InterpolationMode::IsAnySample() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908170"></a>

## hlsl::InterpolationMode::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 55 · function

```
Kind hlsl::InterpolationMode::GetKind() const
```

AST · строки 55–55

```
55 Возвращает m_Kind
```

<a id="sym-1908171"></a>

## hlsl::InterpolationMode::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInterpolationMode.h, строка 56 · prototype

```
const char * hlsl::InterpolationMode::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908172"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::ExtraPropertyHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 378 · prototype

```
hlsl::DxilMDHelper::ExtraPropertyHelper::ExtraPropertyHelper(llvm::Module * pModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908173"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::~ExtraPropertyHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 379 · function

```
hlsl::DxilMDHelper::ExtraPropertyHelper::~ExtraPropertyHelper()
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-1908174"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::EmitSRVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 381 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::EmitSRVProperties(const DxilResource & SRV,std::vector<llvm::Metadata * > & MDVals)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908175"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::LoadSRVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 383 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::LoadSRVProperties(const llvm::MDOperand & MDO,DxilResource & SRV)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908176"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::EmitUAVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 386 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::EmitUAVProperties(const DxilResource & UAV,std::vector<llvm::Metadata * > & MDVals)
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908177"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::LoadUAVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 388 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::LoadUAVProperties(const llvm::MDOperand & MDO,DxilResource & UAV)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908178"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::EmitCBufferProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 392 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::EmitCBufferProperties(const DxilCBuffer & CB,std::vector<llvm::Metadata * > & MDVals)
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908179"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::LoadCBufferProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 394 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::LoadCBufferProperties(const llvm::MDOperand & MDO,DxilCBuffer & CB)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908180"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::EmitSamplerProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 398 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::EmitSamplerProperties(const DxilSampler & S,std::vector<llvm::Metadata * > & MDVals)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908181"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::LoadSamplerProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 400 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::LoadSamplerProperties(const llvm::MDOperand & MDO,DxilSampler & S)
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908182"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::EmitSignatureElementProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 404 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::EmitSignatureElementProperties(const DxilSignatureElement & SE,std::vector<llvm::Metadata * > & MDVals)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908183"></a>

## hlsl::DxilMDHelper::ExtraPropertyHelper::LoadSignatureElementProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 406 · prototype

```
void hlsl::DxilMDHelper::ExtraPropertyHelper::LoadSignatureElementProperties(const llvm::MDOperand & MDO,DxilSignatureElement & SE)
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1908184"></a>

## hlsl::DxilMDHelper::DxilMDHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 421 · prototype

```
hlsl::DxilMDHelper::DxilMDHelper(llvm::Module * pModule,std::unique_ptr<ExtraPropertyHelper> EPH)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908185"></a>

## hlsl::DxilMDHelper::~DxilMDHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 422 · prototype

```
hlsl::DxilMDHelper::~DxilMDHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908186"></a>

## hlsl::DxilMDHelper::SetShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 424 · prototype

```
void hlsl::DxilMDHelper::SetShaderModel(const ShaderModel * pSM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908187"></a>

## hlsl::DxilMDHelper::GetShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 425 · prototype

```
const ShaderModel * hlsl::DxilMDHelper::GetShaderModel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908188"></a>

## hlsl::DxilMDHelper::EmitDxilVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 428 · prototype

```
void hlsl::DxilMDHelper::EmitDxilVersion(unsigned Major,unsigned Minor)
```

Комментарий исходника

```
Dxil version.
```

<a id="sym-1908189"></a>

## hlsl::DxilMDHelper::LoadDxilVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 429 · prototype

```
void hlsl::DxilMDHelper::LoadDxilVersion(unsigned & Major,unsigned & Minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908190"></a>

## hlsl::DxilMDHelper::EmitValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 432 · prototype

```
void hlsl::DxilMDHelper::EmitValidatorVersion(unsigned Major,unsigned Minor)
```

Комментарий исходника

```
Validator version.
```

<a id="sym-1908191"></a>

## hlsl::DxilMDHelper::LoadValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 433 · prototype

```
void hlsl::DxilMDHelper::LoadValidatorVersion(unsigned & Major,unsigned & Minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908192"></a>

## hlsl::DxilMDHelper::EmitDxilShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 436 · prototype

```
void hlsl::DxilMDHelper::EmitDxilShaderModel(const ShaderModel * pSM)
```

Комментарий исходника

```
Shader model.
```

<a id="sym-1908193"></a>

## hlsl::DxilMDHelper::LoadDxilShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 437 · prototype

```
void hlsl::DxilMDHelper::LoadDxilShaderModel(const ShaderModel * & pSM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908194"></a>

## hlsl::DxilMDHelper::EmitDxilIntermediateOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 440 · prototype

```
void hlsl::DxilMDHelper::EmitDxilIntermediateOptions(uint32_t flags)
```

Комментарий исходника

```
Intermediate flags
```

<a id="sym-1908195"></a>

## hlsl::DxilMDHelper::LoadDxilIntermediateOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 441 · prototype

```
void hlsl::DxilMDHelper::LoadDxilIntermediateOptions(uint32_t & flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908196"></a>

## hlsl::DxilMDHelper::EmitDxilEntryPoints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 444 · prototype

```
void hlsl::DxilMDHelper::EmitDxilEntryPoints(std::vector<llvm::MDNode * > & MDEntries)
```

Комментарий исходника

```
Entry points.
```

<a id="sym-1908197"></a>

## hlsl::DxilMDHelper::UpdateDxilEntryPoints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 445 · prototype

```
void hlsl::DxilMDHelper::UpdateDxilEntryPoints(std::vector<llvm::MDNode * > & MDEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908198"></a>

## hlsl::DxilMDHelper::GetDxilEntryPoints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 446 · prototype

```
const llvm::NamedMDNode * hlsl::DxilMDHelper::GetDxilEntryPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908199"></a>

## hlsl::DxilMDHelper::EmitDxilEntryPointTuple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 447 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilEntryPointTuple(llvm::Function * pFunc,const std::string & Name,llvm::MDTuple * pSignatures,llvm::MDTuple * pResources,llvm::MDTuple * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908200"></a>

## hlsl::DxilMDHelper::GetDxilEntryPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 452 · prototype

```
void hlsl::DxilMDHelper::GetDxilEntryPoint(const llvm::MDNode * MDO,llvm::Function * & pFunc,std::string & Name,const llvm::MDOperand * & pSignatures,const llvm::MDOperand * & pResources,const llvm::MDOperand * & pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908201"></a>

## hlsl::DxilMDHelper::EmitDxilSignatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 458 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilSignatures(const DxilEntrySignature & EntrySig)
```

Комментарий исходника

```
Signatures.
```

<a id="sym-1908202"></a>

## hlsl::DxilMDHelper::LoadDxilSignatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 459 · prototype

```
void hlsl::DxilMDHelper::LoadDxilSignatures(const llvm::MDOperand & MDO,DxilEntrySignature & EntrySig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908203"></a>

## hlsl::DxilMDHelper::EmitSignatureMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 461 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitSignatureMetadata(const DxilSignature & Sig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908204"></a>

## hlsl::DxilMDHelper::EmitRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 462 · prototype

```
void hlsl::DxilMDHelper::EmitRootSignature(std::vector<uint8_t> & SerializedRootSignature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908205"></a>

## hlsl::DxilMDHelper::LoadSignatureMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 463 · prototype

```
void hlsl::DxilMDHelper::LoadSignatureMetadata(const llvm::MDOperand & MDO,DxilSignature & Sig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908206"></a>

## hlsl::DxilMDHelper::EmitSignatureElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 464 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitSignatureElement(const DxilSignatureElement & SE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908207"></a>

## hlsl::DxilMDHelper::LoadSignatureElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 465 · prototype

```
void hlsl::DxilMDHelper::LoadSignatureElement(const llvm::MDOperand & MDO,DxilSignatureElement & SE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908208"></a>

## hlsl::DxilMDHelper::LoadRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 467 · prototype

```
void hlsl::DxilMDHelper::LoadRootSignature(std::vector<uint8_t> & SerializedRootSignature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908209"></a>

## hlsl::DxilMDHelper::EmitDxilResourceTuple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 470 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilResourceTuple(llvm::MDTuple * pSRVs,llvm::MDTuple * pUAVs,llvm::MDTuple * pCBuffers,llvm::MDTuple * pSamplers)
```

Комментарий исходника

```
Resources.
```

<a id="sym-1908210"></a>

## hlsl::DxilMDHelper::EmitDxilResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 474 · prototype

```
void hlsl::DxilMDHelper::EmitDxilResources(llvm::MDTuple * pDxilResourceTuple)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908211"></a>

## hlsl::DxilMDHelper::UpdateDxilResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 475 · prototype

```
void hlsl::DxilMDHelper::UpdateDxilResources(llvm::MDTuple * pDxilResourceTuple)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908212"></a>

## hlsl::DxilMDHelper::GetDxilResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 476 · prototype

```
void hlsl::DxilMDHelper::GetDxilResources(const llvm::MDOperand & MDO,const llvm::MDTuple * & pSRVs,const llvm::MDTuple * & pUAVs,const llvm::MDTuple * & pCBuffers,const llvm::MDTuple * & pSamplers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908213"></a>

## hlsl::DxilMDHelper::EmitDxilResourceBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 480 · prototype

```
void hlsl::DxilMDHelper::EmitDxilResourceBase(const DxilResourceBase & R,llvm::Metadata * ppMDVals[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1908214"></a>

## hlsl::DxilMDHelper::LoadDxilResourceBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 482 · prototype

```
void hlsl::DxilMDHelper::LoadDxilResourceBase(const llvm::MDOperand & MDO,DxilResourceBase & R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908215"></a>

## hlsl::DxilMDHelper::EmitDxilSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 483 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilSRV(const DxilResource & SRV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908216"></a>

## hlsl::DxilMDHelper::LoadDxilSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 484 · prototype

```
void hlsl::DxilMDHelper::LoadDxilSRV(const llvm::MDOperand & MDO,DxilResource & SRV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908217"></a>

## hlsl::DxilMDHelper::EmitDxilUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 485 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilUAV(const DxilResource & UAV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908218"></a>

## hlsl::DxilMDHelper::LoadDxilUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 486 · prototype

```
void hlsl::DxilMDHelper::LoadDxilUAV(const llvm::MDOperand & MDO,DxilResource & UAV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908219"></a>

## hlsl::DxilMDHelper::EmitDxilCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 487 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilCBuffer(const DxilCBuffer & CB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908220"></a>

## hlsl::DxilMDHelper::LoadDxilCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 488 · prototype

```
void hlsl::DxilMDHelper::LoadDxilCBuffer(const llvm::MDOperand & MDO,DxilCBuffer & CB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908221"></a>

## hlsl::DxilMDHelper::EmitDxilSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 489 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilSampler(const DxilSampler & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908222"></a>

## hlsl::DxilMDHelper::LoadDxilSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 490 · prototype

```
void hlsl::DxilMDHelper::LoadDxilSampler(const llvm::MDOperand & MDO,DxilSampler & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908223"></a>

## hlsl::DxilMDHelper::GetResourceClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 491 · prototype

```
const llvm::MDOperand & hlsl::DxilMDHelper::GetResourceClass(llvm::MDNode * MD,DXIL::ResourceClass & RC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908224"></a>

## hlsl::DxilMDHelper::EmitDxilTypeSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 495 · prototype

```
void hlsl::DxilMDHelper::EmitDxilTypeSystem(DxilTypeSystem & TypeSystem,std::vector<llvm::GlobalVariable * > & LLVMUsed)
```

Комментарий исходника

```
Type system.
```

<a id="sym-1908225"></a>

## hlsl::DxilMDHelper::LoadDxilTypeSystemNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 497 · prototype

```
void hlsl::DxilMDHelper::LoadDxilTypeSystemNode(const llvm::MDTuple & MDT,DxilTypeSystem & TypeSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908226"></a>

## hlsl::DxilMDHelper::LoadDxilTypeSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 499 · prototype

```
void hlsl::DxilMDHelper::LoadDxilTypeSystem(DxilTypeSystem & TypeSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908227"></a>

## hlsl::DxilMDHelper::EmitDxilStructAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 500 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxilStructAnnotation(const DxilStructAnnotation & SA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908228"></a>

## hlsl::DxilMDHelper::LoadDxilStructAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 501 · prototype

```
void hlsl::DxilMDHelper::LoadDxilStructAnnotation(const llvm::MDOperand & MDO,DxilStructAnnotation & SA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908229"></a>

## hlsl::DxilMDHelper::EmitDxilFieldAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 503 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxilFieldAnnotation(const DxilFieldAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908230"></a>

## hlsl::DxilMDHelper::LoadDxilFieldAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 504 · prototype

```
void hlsl::DxilMDHelper::LoadDxilFieldAnnotation(const llvm::MDOperand & MDO,DxilFieldAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908231"></a>

## hlsl::DxilMDHelper::EmitDxilFunctionAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 506 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxilFunctionAnnotation(const DxilFunctionAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908232"></a>

## hlsl::DxilMDHelper::LoadDxilFunctionAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 507 · prototype

```
void hlsl::DxilMDHelper::LoadDxilFunctionAnnotation(const llvm::MDOperand & MDO,DxilFunctionAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908233"></a>

## hlsl::DxilMDHelper::EmitDxilParamAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 509 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxilParamAnnotation(const DxilParameterAnnotation & PA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908234"></a>

## hlsl::DxilMDHelper::LoadDxilParamAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 510 · prototype

```
void hlsl::DxilMDHelper::LoadDxilParamAnnotation(const llvm::MDOperand & MDO,DxilParameterAnnotation & PA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908235"></a>

## hlsl::DxilMDHelper::EmitDxilParamAnnotations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 512 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxilParamAnnotations(const DxilFunctionAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908236"></a>

## hlsl::DxilMDHelper::LoadDxilParamAnnotations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 513 · prototype

```
void hlsl::DxilMDHelper::LoadDxilParamAnnotations(const llvm::MDOperand & MDO,DxilFunctionAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908237"></a>

## hlsl::DxilMDHelper::EmitDxilTemplateArgAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 516 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxilTemplateArgAnnotation(const DxilTemplateArgAnnotation & annotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908238"></a>

## hlsl::DxilMDHelper::LoadDxilTemplateArgAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 517 · prototype

```
void hlsl::DxilMDHelper::LoadDxilTemplateArgAnnotation(const llvm::MDOperand & MDO,DxilTemplateArgAnnotation & annotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908239"></a>

## hlsl::DxilMDHelper::EmitDxrPayloadAnnotations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 521 · prototype

```
void hlsl::DxilMDHelper::EmitDxrPayloadAnnotations(DxilTypeSystem & TypeSystem)
```

Комментарий исходника

```
DXR Payload Annotations
```

<a id="sym-1908240"></a>

## hlsl::DxilMDHelper::EmitDxrPayloadStructAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 523 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxrPayloadStructAnnotation(const DxilPayloadAnnotation & SA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908241"></a>

## hlsl::DxilMDHelper::EmitDxrPayloadFieldAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 525 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitDxrPayloadFieldAnnotation(const DxilPayloadFieldAnnotation & FA,llvm::Type * fieldType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908242"></a>

## hlsl::DxilMDHelper::LoadDxrPayloadAnnotationNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 527 · prototype

```
void hlsl::DxilMDHelper::LoadDxrPayloadAnnotationNode(const llvm::MDTuple & MDT,DxilTypeSystem & TypeSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908243"></a>

## hlsl::DxilMDHelper::LoadDxrPayloadAnnotations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 529 · prototype

```
void hlsl::DxilMDHelper::LoadDxrPayloadAnnotations(DxilTypeSystem & TypeSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908244"></a>

## hlsl::DxilMDHelper::LoadDxrPayloadFieldAnnoations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 530 · prototype

```
void hlsl::DxilMDHelper::LoadDxrPayloadFieldAnnoations(const llvm::MDOperand & MDO,DxilPayloadAnnotation & SA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908245"></a>

## hlsl::DxilMDHelper::LoadDxrPayloadFieldAnnoation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 532 · prototype

```
void hlsl::DxilMDHelper::LoadDxrPayloadFieldAnnoation(const llvm::MDOperand & MDO,DxilPayloadFieldAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908246"></a>

## hlsl::DxilMDHelper::LoadDxrPayloadAccessQualifiers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 534 · prototype

```
void hlsl::DxilMDHelper::LoadDxrPayloadAccessQualifiers(const llvm::MDOperand & MDO,DxilPayloadFieldAnnotation & FA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908247"></a>

## hlsl::DxilMDHelper::SerializeNodeProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 538 · prototype

```
void hlsl::DxilMDHelper::SerializeNodeProps(llvm::SmallVectorImpl<llvm::Metadata * > & MDVals,unsigned & valIdx,const hlsl::DxilFunctionProps * props)
```

Комментарий исходника

```
Function props.
```

<a id="sym-1908248"></a>

## hlsl::DxilMDHelper::DeserializeNodeProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 541 · prototype

```
void hlsl::DxilMDHelper::DeserializeNodeProps(const llvm::MDTuple * pProps,unsigned & idx,hlsl::DxilFunctionProps * props)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908249"></a>

## hlsl::DxilMDHelper::EmitDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 543 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilFunctionProps(const hlsl::DxilFunctionProps * props,const llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908250"></a>

## hlsl::DxilMDHelper::LoadDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 545 · prototype

```
const llvm::Function * hlsl::DxilMDHelper::LoadDxilFunctionProps(const llvm::MDTuple * pProps,hlsl::DxilFunctionProps * props)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908251"></a>

## hlsl::DxilMDHelper::EmitDxilEntryProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 547 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilEntryProperties(uint64_t rawShaderFlag,const hlsl::DxilFunctionProps & props,uint32_t autoBindingSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908252"></a>

## hlsl::DxilMDHelper::LoadDxilEntryProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 550 · prototype

```
void hlsl::DxilMDHelper::LoadDxilEntryProperties(const llvm::MDOperand & MDO,uint64_t & rawShaderFlag,hlsl::DxilFunctionProps & props,uint32_t & autoBindingSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908253"></a>

## hlsl::DxilMDHelper::EmitDxilViewIdState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 556 · prototype

```
void hlsl::DxilMDHelper::EmitDxilViewIdState(std::vector<unsigned> & SerializedState)
```

Комментарий исходника

```
ViewId state.
```

<a id="sym-1908254"></a>

## hlsl::DxilMDHelper::LoadDxilViewIdState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 557 · prototype

```
void hlsl::DxilMDHelper::LoadDxilViewIdState(std::vector<unsigned> & SerializedState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908255"></a>

## hlsl::DxilMDHelper::EmitControlFlowHints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 560 · prototype

```
llvm::MDNode * hlsl::DxilMDHelper::EmitControlFlowHints(llvm::LLVMContext & Ctx,std::vector<DXIL::ControlFlowHint> & hints)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908256"></a>

## hlsl::DxilMDHelper::GetControlFlowHintMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 562 · prototype

```
unsigned hlsl::DxilMDHelper::GetControlFlowHintMask(const llvm::Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908257"></a>

## hlsl::DxilMDHelper::HasControlFlowHintToPreventFlatten

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 563 · prototype

```
bool hlsl::DxilMDHelper::HasControlFlowHintToPreventFlatten(const llvm::Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908258"></a>

## hlsl::DxilMDHelper::EmitSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 566 · prototype

```
void hlsl::DxilMDHelper::EmitSubobjects(const DxilSubobjects & Subobjects)
```

Комментарий исходника

```
Subobjects
```

<a id="sym-1908259"></a>

## hlsl::DxilMDHelper::LoadSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 567 · prototype

```
void hlsl::DxilMDHelper::LoadSubobjects(DxilSubobjects & Subobjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908260"></a>

## hlsl::DxilMDHelper::EmitSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 568 · prototype

```
llvm::Metadata * hlsl::DxilMDHelper::EmitSubobject(const DxilSubobject & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908261"></a>

## hlsl::DxilMDHelper::LoadSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 569 · prototype

```
void hlsl::DxilMDHelper::LoadSubobject(const llvm::MDNode & MDO,DxilSubobjects & Subobjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908262"></a>

## hlsl::DxilMDHelper::HasExtraMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 572 · function

```
bool hlsl::DxilMDHelper::HasExtraMetadata()
```

AST · строки 572–572

```
572 Возвращает m_bExtraMetadata
```

<a id="sym-1908263"></a>

## hlsl::DxilMDHelper::EmitDxilCounters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 575 · prototype

```
void hlsl::DxilMDHelper::EmitDxilCounters(const DxilCounters & counters)
```

Комментарий исходника

```
Instruction Counters
```

<a id="sym-1908264"></a>

## hlsl::DxilMDHelper::LoadDxilCounters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 576 · prototype

```
void hlsl::DxilMDHelper::LoadDxilCounters(DxilCounters & counters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908265"></a>

## hlsl::DxilMDHelper::EmitDxilGSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 581 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilGSState(DXIL::InputPrimitive Primitive,unsigned MaxVertexCount,unsigned ActiveStreamMask,DXIL::PrimitiveTopology StreamPrimitiveTopology,unsigned GSInstanceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908266"></a>

## hlsl::DxilMDHelper::LoadDxilGSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 585 · prototype

```
void hlsl::DxilMDHelper::LoadDxilGSState(const llvm::MDOperand & MDO,DXIL::InputPrimitive & Primitive,unsigned & MaxVertexCount,unsigned & ActiveStreamMask,DXIL::PrimitiveTopology & StreamPrimitiveTopology,unsigned & GSInstanceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908267"></a>

## hlsl::DxilMDHelper::EmitDxilDSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 591 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilDSState(DXIL::TessellatorDomain Domain,unsigned InputControlPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908268"></a>

## hlsl::DxilMDHelper::LoadDxilDSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 593 · prototype

```
void hlsl::DxilMDHelper::LoadDxilDSState(const llvm::MDOperand & MDO,DXIL::TessellatorDomain & Domain,unsigned & InputControlPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908269"></a>

## hlsl::DxilMDHelper::EmitDxilHSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 597 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilHSState(llvm::Function * pPatchConstantFunction,unsigned InputControlPointCount,unsigned OutputControlPointCount,DXIL::TessellatorDomain TessDomain,DXIL::TessellatorPartitioning TessPartitioning,DXIL::TessellatorOutputPrimitive TessOutputPrimitive,float MaxTessFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908270"></a>

## hlsl::DxilMDHelper::LoadDxilHSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 603 · prototype

```
void hlsl::DxilMDHelper::LoadDxilHSState(const llvm::MDOperand & MDO,llvm::Function * & pPatchConstantFunction,unsigned & InputControlPointCount,unsigned & OutputControlPointCount,DXIL::TessellatorDomain & TessDomain,DXIL::TessellatorPartitioning & TessPartitioning,DXIL::TessellatorOutputPrimitive & TessOutputPrimitive,float & MaxTessFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908271"></a>

## hlsl::DxilMDHelper::EmitDxilMSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 612 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilMSState(const unsigned * NumThreads,unsigned MaxVertexCount,unsigned MaxPrimitiveCount,DXIL::MeshOutputTopology OutputTopology,unsigned payloadSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908272"></a>

## hlsl::DxilMDHelper::LoadDxilMSState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 617 · prototype

```
void hlsl::DxilMDHelper::LoadDxilMSState(const llvm::MDOperand & MDO,unsigned * NumThreads,unsigned & MaxVertexCount,unsigned & MaxPrimitiveCount,DXIL::MeshOutputTopology & OutputTopology,unsigned & payloadSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908273"></a>

## hlsl::DxilMDHelper::EmitDxilASState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 622 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilASState(const unsigned * NumThreads,unsigned payloadSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908274"></a>

## hlsl::DxilMDHelper::LoadDxilASState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 624 · prototype

```
void hlsl::DxilMDHelper::LoadDxilASState(const llvm::MDOperand & MDO,unsigned * NumThreads,unsigned & payloadSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908275"></a>

## hlsl::DxilMDHelper::EmitDxilNodeIOState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 627 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilNodeIOState(const NodeIOProperties & Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908276"></a>

## hlsl::DxilMDHelper::EmitDxilNodeRecordType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 628 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::EmitDxilNodeRecordType(const NodeRecordType & RecordType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908277"></a>

## hlsl::DxilMDHelper::LoadDxilNodeIOState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 629 · prototype

```
hlsl::NodeIOProperties hlsl::DxilMDHelper::LoadDxilNodeIOState(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908278"></a>

## hlsl::DxilMDHelper::LoadDxilNodeRecordType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 630 · prototype

```
hlsl::NodeRecordType hlsl::DxilMDHelper::LoadDxilNodeRecordType(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908279"></a>

## hlsl::DxilMDHelper::EmitDxilNodeState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 632 · prototype

```
void hlsl::DxilMDHelper::EmitDxilNodeState(std::vector<llvm::Metadata * > & MDVals,const DxilFunctionProps & props)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908280"></a>

## hlsl::DxilMDHelper::AddCounterIfNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 635 · prototype

```
void hlsl::DxilMDHelper::AddCounterIfNonZero(uint32_t value,llvm::StringRef name,std::vector<llvm::Metadata * > & MDVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908281"></a>

## hlsl::DxilMDHelper::LoadCounterMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 637 · prototype

```
void hlsl::DxilMDHelper::LoadCounterMD(const llvm::MDOperand & MDName,const llvm::MDOperand & MDValue,DxilCounters & counters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908282"></a>

## hlsl::DxilMDHelper::IsKnownNamedMetaData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 643 · prototype

```
bool hlsl::DxilMDHelper::IsKnownNamedMetaData(const llvm::NamedMDNode & Node)
```

Комментарий исходника

```
Utility functions.
```

<a id="sym-1908283"></a>

## hlsl::DxilMDHelper::IsKnownMetadataID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 644 · prototype

```
bool hlsl::DxilMDHelper::IsKnownMetadataID(llvm::LLVMContext & Ctx,unsigned ID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908284"></a>

## hlsl::DxilMDHelper::GetKnownMetadataIDs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 645 · prototype

```
void hlsl::DxilMDHelper::GetKnownMetadataIDs(llvm::LLVMContext & Ctx,llvm::SmallVectorImpl<unsigned> * pIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908285"></a>

## hlsl::DxilMDHelper::combineDxilMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 647 · prototype

```
void hlsl::DxilMDHelper::combineDxilMetadata(llvm::Instruction * K,const llvm::Instruction * J)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908286"></a>

## hlsl::DxilMDHelper::Int32ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 649 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Int32ToConstMD(int32_t v,llvm::LLVMContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908287"></a>

## hlsl::DxilMDHelper::Int32ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 651 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Int32ToConstMD(int32_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908288"></a>

## hlsl::DxilMDHelper::Uint32ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 652 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Uint32ToConstMD(unsigned v,llvm::LLVMContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908289"></a>

## hlsl::DxilMDHelper::Uint32ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 654 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Uint32ToConstMD(unsigned v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908290"></a>

## hlsl::DxilMDHelper::Uint64ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 655 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Uint64ToConstMD(uint64_t v,llvm::LLVMContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908291"></a>

## hlsl::DxilMDHelper::Uint64ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 657 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Uint64ToConstMD(uint64_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908292"></a>

## hlsl::DxilMDHelper::Int8ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 658 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Int8ToConstMD(int8_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908293"></a>

## hlsl::DxilMDHelper::Uint8ToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 659 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::Uint8ToConstMD(uint8_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908294"></a>

## hlsl::DxilMDHelper::BoolToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 660 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::BoolToConstMD(bool v,llvm::LLVMContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908295"></a>

## hlsl::DxilMDHelper::BoolToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 662 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::BoolToConstMD(bool v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908296"></a>

## hlsl::DxilMDHelper::FloatToConstMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 663 · prototype

```
llvm::ConstantAsMetadata * hlsl::DxilMDHelper::FloatToConstMD(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908297"></a>

## hlsl::DxilMDHelper::ConstMDToInt32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 664 · prototype

```
int32_t hlsl::DxilMDHelper::ConstMDToInt32(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908298"></a>

## hlsl::DxilMDHelper::ConstMDToUint32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 665 · prototype

```
unsigned hlsl::DxilMDHelper::ConstMDToUint32(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908299"></a>

## hlsl::DxilMDHelper::ConstMDToUint64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 666 · prototype

```
uint64_t hlsl::DxilMDHelper::ConstMDToUint64(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908300"></a>

## hlsl::DxilMDHelper::ConstMDToInt8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 667 · prototype

```
int8_t hlsl::DxilMDHelper::ConstMDToInt8(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908301"></a>

## hlsl::DxilMDHelper::ConstMDToUint8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 668 · prototype

```
uint8_t hlsl::DxilMDHelper::ConstMDToUint8(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908302"></a>

## hlsl::DxilMDHelper::ConstMDToBool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 669 · prototype

```
bool hlsl::DxilMDHelper::ConstMDToBool(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908303"></a>

## hlsl::DxilMDHelper::ConstMDToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 670 · prototype

```
float hlsl::DxilMDHelper::ConstMDToFloat(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908304"></a>

## hlsl::DxilMDHelper::StringMDToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 671 · prototype

```
std::string hlsl::DxilMDHelper::StringMDToString(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908305"></a>

## hlsl::DxilMDHelper::StringMDToStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 672 · prototype

```
llvm::StringRef hlsl::DxilMDHelper::StringMDToStringRef(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908306"></a>

## hlsl::DxilMDHelper::ValueMDToValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 673 · prototype

```
llvm::Value * hlsl::DxilMDHelper::ValueMDToValue(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908307"></a>

## hlsl::DxilMDHelper::Uint32VectorToConstMDTuple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 674 · prototype

```
llvm::MDTuple * hlsl::DxilMDHelper::Uint32VectorToConstMDTuple(const std::vector<unsigned> & Vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908308"></a>

## hlsl::DxilMDHelper::ConstMDTupleToUint32Vector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 675 · prototype

```
void hlsl::DxilMDHelper::ConstMDTupleToUint32Vector(llvm::MDTuple * pTupleMD,std::vector<unsigned> & Vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908309"></a>

## hlsl::DxilMDHelper::IsMarkedPrecise

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 677 · prototype

```
bool hlsl::DxilMDHelper::IsMarkedPrecise(const llvm::Instruction * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908310"></a>

## hlsl::DxilMDHelper::MarkPrecise

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 678 · prototype

```
void hlsl::DxilMDHelper::MarkPrecise(llvm::Instruction * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908311"></a>

## hlsl::DxilMDHelper::IsMarkedNonUniform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 679 · prototype

```
bool hlsl::DxilMDHelper::IsMarkedNonUniform(const llvm::Instruction * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908312"></a>

## hlsl::DxilMDHelper::MarkNonUniform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 680 · prototype

```
void hlsl::DxilMDHelper::MarkNonUniform(llvm::Instruction * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908313"></a>

## hlsl::DxilMDHelper::GetVariableDebugLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 681 · prototype

```
bool hlsl::DxilMDHelper::GetVariableDebugLayout(llvm::DbgDeclareInst * inst,unsigned & StartOffsetInBits,std::vector<DxilDIArrayDim> & ArrayDims)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908314"></a>

## hlsl::DxilMDHelper::SetVariableDebugLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 685 · prototype

```
void hlsl::DxilMDHelper::SetVariableDebugLayout(llvm::DbgDeclareInst * inst,unsigned StartOffsetInBits,const std::vector<DxilDIArrayDim> & ArrayDims)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908315"></a>

## hlsl::DxilMDHelper::CopyMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 688 · prototype

```
void hlsl::DxilMDHelper::CopyMetadata(llvm::Instruction & I,llvm::Instruction & SrcInst,llvm::ArrayRef<unsigned> WL=llvm::ArrayRef<unsigned> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1908316"></a>

## hlsl::DxilExtraPropertyHelper::DxilExtraPropertyHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 709 · prototype

```
hlsl::DxilExtraPropertyHelper::DxilExtraPropertyHelper(llvm::Module * pModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908317"></a>

## hlsl::DxilExtraPropertyHelper::~DxilExtraPropertyHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 710 · function

```
hlsl::DxilExtraPropertyHelper::~DxilExtraPropertyHelper()
```

AST · строки 710–710

```
710 Пустое тело функции.
```

<a id="sym-1908318"></a>

## hlsl::DxilExtraPropertyHelper::EmitSRVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 712 · prototype

```
void hlsl::DxilExtraPropertyHelper::EmitSRVProperties(const DxilResource & SRV,std::vector<llvm::Metadata * > & MDVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908319"></a>

## hlsl::DxilExtraPropertyHelper::LoadSRVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 714 · prototype

```
void hlsl::DxilExtraPropertyHelper::LoadSRVProperties(const llvm::MDOperand & MDO,DxilResource & SRV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908320"></a>

## hlsl::DxilExtraPropertyHelper::EmitUAVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 716 · prototype

```
void hlsl::DxilExtraPropertyHelper::EmitUAVProperties(const DxilResource & UAV,std::vector<llvm::Metadata * > & MDVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908321"></a>

## hlsl::DxilExtraPropertyHelper::LoadUAVProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 718 · prototype

```
void hlsl::DxilExtraPropertyHelper::LoadUAVProperties(const llvm::MDOperand & MDO,DxilResource & UAV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908322"></a>

## hlsl::DxilExtraPropertyHelper::EmitCBufferProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 720 · prototype

```
void hlsl::DxilExtraPropertyHelper::EmitCBufferProperties(const DxilCBuffer & CB,std::vector<llvm::Metadata * > & MDVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908323"></a>

## hlsl::DxilExtraPropertyHelper::LoadCBufferProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 722 · prototype

```
void hlsl::DxilExtraPropertyHelper::LoadCBufferProperties(const llvm::MDOperand & MDO,DxilCBuffer & CB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908324"></a>

## hlsl::DxilExtraPropertyHelper::EmitSamplerProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 725 · prototype

```
void hlsl::DxilExtraPropertyHelper::EmitSamplerProperties(const DxilSampler & S,std::vector<llvm::Metadata * > & MDVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908325"></a>

## hlsl::DxilExtraPropertyHelper::LoadSamplerProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 727 · prototype

```
void hlsl::DxilExtraPropertyHelper::LoadSamplerProperties(const llvm::MDOperand & MDO,DxilSampler & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908326"></a>

## hlsl::DxilExtraPropertyHelper::EmitSignatureElementProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 731 · prototype

```
void hlsl::DxilExtraPropertyHelper::EmitSignatureElementProperties(const DxilSignatureElement & SE,std::vector<llvm::Metadata * > & MDVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908327"></a>

## hlsl::DxilExtraPropertyHelper::LoadSignatureElementProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilMetadataHelper.h, строка 733 · prototype

```
void hlsl::DxilExtraPropertyHelper::LoadSignatureElementProperties(const llvm::MDOperand & MDO,DxilSignatureElement & SE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908328"></a>

## hlsl::DxilModule::DxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 54 · prototype

```
hlsl::DxilModule::DxilModule(llvm::Module * pModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908329"></a>

## hlsl::DxilModule::~DxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 55 · prototype

```
hlsl::DxilModule::~DxilModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908330"></a>

## hlsl::DxilModule::GetCtx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 58 · prototype

```
llvm::LLVMContext & hlsl::DxilModule::GetCtx() const
```

Комментарий исходника

```
Subsystems.
```

<a id="sym-1908331"></a>

## hlsl::DxilModule::GetModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 59 · prototype

```
llvm::Module * hlsl::DxilModule::GetModule() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908332"></a>

## hlsl::DxilModule::GetOP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 60 · prototype

```
OP * hlsl::DxilModule::GetOP() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908333"></a>

## hlsl::DxilModule::SetShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 61 · prototype

```
void hlsl::DxilModule::SetShaderModel(const ShaderModel * pSM,bool bUseMinPrecision=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908334"></a>

## hlsl::DxilModule::GetShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 62 · prototype

```
const ShaderModel * hlsl::DxilModule::GetShaderModel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908335"></a>

## hlsl::DxilModule::GetDxilVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 63 · prototype

```
void hlsl::DxilModule::GetDxilVersion(unsigned & DxilMajor,unsigned & DxilMinor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908336"></a>

## hlsl::DxilModule::SetValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 64 · prototype

```
void hlsl::DxilModule::SetValidatorVersion(unsigned ValMajor,unsigned ValMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908337"></a>

## hlsl::DxilModule::UpgradeValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 65 · prototype

```
bool hlsl::DxilModule::UpgradeValidatorVersion(unsigned ValMajor,unsigned ValMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908338"></a>

## hlsl::DxilModule::GetValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 66 · prototype

```
void hlsl::DxilModule::GetValidatorVersion(unsigned & ValMajor,unsigned & ValMinor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908339"></a>

## hlsl::DxilModule::SetForceZeroStoreLifetimes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 67 · prototype

```
void hlsl::DxilModule::SetForceZeroStoreLifetimes(bool ForceZeroStoreLifetimes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908340"></a>

## hlsl::DxilModule::GetForceZeroStoreLifetimes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 68 · prototype

```
bool hlsl::DxilModule::GetForceZeroStoreLifetimes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908341"></a>

## hlsl::DxilModule::GetMinValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 72 · prototype

```
bool hlsl::DxilModule::GetMinValidatorVersion(unsigned & ValMajor,unsigned & ValMinor) const
```

Комментарий исходника

```
Return true on success, requires valid shader model and CollectShaderFlags
to have been set
```

<a id="sym-1908342"></a>

## hlsl::DxilModule::UpgradeToMinValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 75 · prototype

```
bool hlsl::DxilModule::UpgradeToMinValidatorVersion()
```

Комментарий исходника

```
Update validator version to minimum if higher than current (ex: after
CollectShaderFlags)
```

<a id="sym-1908343"></a>

## hlsl::DxilModule::GetEntryFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 78 · prototype

```
llvm::Function * hlsl::DxilModule::GetEntryFunction()
```

Комментарий исходника

```
Entry functions.
```

<a id="sym-1908344"></a>

## hlsl::DxilModule::GetEntryFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 79 · prototype

```
const llvm::Function * hlsl::DxilModule::GetEntryFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908345"></a>

## hlsl::DxilModule::SetEntryFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 80 · prototype

```
void hlsl::DxilModule::SetEntryFunction(llvm::Function * pEntryFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908346"></a>

## hlsl::DxilModule::GetEntryFunctionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 81 · prototype

```
const std::string & hlsl::DxilModule::GetEntryFunctionName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908347"></a>

## hlsl::DxilModule::SetEntryFunctionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 82 · prototype

```
void hlsl::DxilModule::SetEntryFunctionName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908348"></a>

## hlsl::DxilModule::GetPatchConstantFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 83 · prototype

```
llvm::Function * hlsl::DxilModule::GetPatchConstantFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908349"></a>

## hlsl::DxilModule::GetPatchConstantFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 84 · prototype

```
const llvm::Function * hlsl::DxilModule::GetPatchConstantFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908350"></a>

## hlsl::DxilModule::SetPatchConstantFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 85 · prototype

```
void hlsl::DxilModule::SetPatchConstantFunction(llvm::Function * pFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908351"></a>

## hlsl::DxilModule::IsEntryOrPatchConstantFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 86 · prototype

```
bool hlsl::DxilModule::IsEntryOrPatchConstantFunction(const llvm::Function * pFunc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908352"></a>

## hlsl::DxilModule::GetExportedFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 87 · prototype

```
llvm::SmallVector<llvm::Function *,64> hlsl::DxilModule::GetExportedFunctions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908353"></a>

## hlsl::DxilModule::GetGlobalFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 90 · prototype

```
unsigned hlsl::DxilModule::GetGlobalFlags() const
```

Комментарий исходника

```
Flags.
```

<a id="sym-1908354"></a>

## hlsl::DxilModule::CollectShaderFlagsForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 91 · prototype

```
void hlsl::DxilModule::CollectShaderFlagsForModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908355"></a>

## hlsl::DxilModule::AddCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 94 · prototype

```
unsigned hlsl::DxilModule::AddCBuffer(std::unique_ptr<DxilCBuffer> pCB)
```

Комментарий исходника

```
Resources.
```

<a id="sym-1908356"></a>

## hlsl::DxilModule::GetCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 95 · prototype

```
DxilCBuffer & hlsl::DxilModule::GetCBuffer(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908357"></a>

## hlsl::DxilModule::GetCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 96 · prototype

```
const DxilCBuffer & hlsl::DxilModule::GetCBuffer(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908358"></a>

## hlsl::DxilModule::GetCBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 97 · prototype

```
const std::vector<std::unique_ptr<DxilCBuffer>> & hlsl::DxilModule::GetCBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908359"></a>

## hlsl::DxilModule::AddSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 99 · prototype

```
unsigned hlsl::DxilModule::AddSampler(std::unique_ptr<DxilSampler> pSampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908360"></a>

## hlsl::DxilModule::GetSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 100 · prototype

```
DxilSampler & hlsl::DxilModule::GetSampler(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908361"></a>

## hlsl::DxilModule::GetSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 101 · prototype

```
const DxilSampler & hlsl::DxilModule::GetSampler(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908362"></a>

## hlsl::DxilModule::GetSamplers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 102 · prototype

```
const std::vector<std::unique_ptr<DxilSampler>> & hlsl::DxilModule::GetSamplers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908363"></a>

## hlsl::DxilModule::AddSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 104 · prototype

```
unsigned hlsl::DxilModule::AddSRV(std::unique_ptr<DxilResource> pSRV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908364"></a>

## hlsl::DxilModule::GetSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 105 · prototype

```
DxilResource & hlsl::DxilModule::GetSRV(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908365"></a>

## hlsl::DxilModule::GetSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 106 · prototype

```
const DxilResource & hlsl::DxilModule::GetSRV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908366"></a>

## hlsl::DxilModule::GetSRVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 107 · prototype

```
const std::vector<std::unique_ptr<DxilResource>> & hlsl::DxilModule::GetSRVs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908367"></a>

## hlsl::DxilModule::AddUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 109 · prototype

```
unsigned hlsl::DxilModule::AddUAV(std::unique_ptr<DxilResource> pUAV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908368"></a>

## hlsl::DxilModule::GetUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 110 · prototype

```
DxilResource & hlsl::DxilModule::GetUAV(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908369"></a>

## hlsl::DxilModule::GetUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 111 · prototype

```
const DxilResource & hlsl::DxilModule::GetUAV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908370"></a>

## hlsl::DxilModule::GetUAVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 112 · prototype

```
const std::vector<std::unique_ptr<DxilResource>> & hlsl::DxilModule::GetUAVs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908371"></a>

## hlsl::DxilModule::RemoveUnusedResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 114 · prototype

```
void hlsl::DxilModule::RemoveUnusedResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908372"></a>

## hlsl::DxilModule::RemoveResourcesWithUnusedSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 115 · prototype

```
void hlsl::DxilModule::RemoveResourcesWithUnusedSymbols()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908373"></a>

## hlsl::DxilModule::RemoveFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 116 · prototype

```
void hlsl::DxilModule::RemoveFunction(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908374"></a>

## hlsl::DxilModule::RenameResourcesWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 118 · prototype

```
bool hlsl::DxilModule::RenameResourcesWithPrefix(const std::string & prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908375"></a>

## hlsl::DxilModule::RenameResourceGlobalsWithBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 119 · prototype

```
bool hlsl::DxilModule::RenameResourceGlobalsWithBinding(bool bKeepName=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908376"></a>

## hlsl::DxilModule::GetInputSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 122 · prototype

```
DxilSignature & hlsl::DxilModule::GetInputSignature()
```

Комментарий исходника

```
Signatures.
```

<a id="sym-1908377"></a>

## hlsl::DxilModule::GetInputSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 123 · prototype

```
const DxilSignature & hlsl::DxilModule::GetInputSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908378"></a>

## hlsl::DxilModule::GetOutputSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 124 · prototype

```
DxilSignature & hlsl::DxilModule::GetOutputSignature()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908379"></a>

## hlsl::DxilModule::GetOutputSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 125 · prototype

```
const DxilSignature & hlsl::DxilModule::GetOutputSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908380"></a>

## hlsl::DxilModule::GetPatchConstOrPrimSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 126 · prototype

```
DxilSignature & hlsl::DxilModule::GetPatchConstOrPrimSignature()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908381"></a>

## hlsl::DxilModule::GetPatchConstOrPrimSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 127 · prototype

```
const DxilSignature & hlsl::DxilModule::GetPatchConstOrPrimSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908382"></a>

## hlsl::DxilModule::GetSerializedRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 128 · prototype

```
const std::vector<uint8_t> & hlsl::DxilModule::GetSerializedRootSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908383"></a>

## hlsl::DxilModule::GetSerializedRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 129 · prototype

```
std::vector<uint8_t> & hlsl::DxilModule::GetSerializedRootSignature()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908384"></a>

## hlsl::DxilModule::HasDxilEntrySignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 131 · prototype

```
bool hlsl::DxilModule::HasDxilEntrySignature(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908385"></a>

## hlsl::DxilModule::GetDxilEntrySignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 132 · prototype

```
DxilEntrySignature & hlsl::DxilModule::GetDxilEntrySignature(const llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908386"></a>

## hlsl::DxilModule::ReplaceDxilEntryProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 134 · prototype

```
void hlsl::DxilModule::ReplaceDxilEntryProps(llvm::Function * F,llvm::Function * NewF)
```

Комментарий исходника

```
Move DxilEntryProps of F to NewF.
```

<a id="sym-1908387"></a>

## hlsl::DxilModule::CloneDxilEntryProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 136 · prototype

```
void hlsl::DxilModule::CloneDxilEntryProps(llvm::Function * F,llvm::Function * NewF)
```

Комментарий исходника

```
Clone DxilEntryProps of F to NewF.
```

<a id="sym-1908388"></a>

## hlsl::DxilModule::HasDxilEntryProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 137 · prototype

```
bool hlsl::DxilModule::HasDxilEntryProps(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908389"></a>

## hlsl::DxilModule::GetDxilEntryProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 138 · prototype

```
DxilEntryProps & hlsl::DxilModule::GetDxilEntryProps(const llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908390"></a>

## hlsl::DxilModule::GetDxilEntryProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 139 · prototype

```
const DxilEntryProps & hlsl::DxilModule::GetDxilEntryProps(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908391"></a>

## hlsl::DxilModule::HasDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 142 · prototype

```
bool hlsl::DxilModule::HasDxilFunctionProps(const llvm::Function * F) const
```

Комментарий исходника

```
DxilFunctionProps.
```

<a id="sym-1908392"></a>

## hlsl::DxilModule::GetDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 143 · prototype

```
DxilFunctionProps & hlsl::DxilModule::GetDxilFunctionProps(const llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908393"></a>

## hlsl::DxilModule::GetDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 144 · prototype

```
const DxilFunctionProps & hlsl::DxilModule::GetDxilFunctionProps(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908394"></a>

## hlsl::DxilModule::SetPatchConstantFunctionForHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 147 · prototype

```
void hlsl::DxilModule::SetPatchConstantFunctionForHS(llvm::Function * hullShaderFunc,llvm::Function * patchConstantFunc)
```

Комментарий исходника

```
Move DxilFunctionProps of F to NewF.
```

<a id="sym-1908395"></a>

## hlsl::DxilModule::IsGraphicsShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 149 · prototype

```
bool hlsl::DxilModule::IsGraphicsShader(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908396"></a>

## hlsl::DxilModule::IsPatchConstantShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 150 · prototype

```
bool hlsl::DxilModule::IsPatchConstantShader(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908397"></a>

## hlsl::DxilModule::IsComputeShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 151 · prototype

```
bool hlsl::DxilModule::IsComputeShader(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908398"></a>

## hlsl::DxilModule::IsEntryThatUsesSignatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 155 · prototype

```
bool hlsl::DxilModule::IsEntryThatUsesSignatures(const llvm::Function * F) const
```

Комментарий исходника

```
Is an entry function that uses input/output signature conventions?
Includes: vs/hs/ds/gs/ps/cs as well as the patch constant function.
```

<a id="sym-1908399"></a>

## hlsl::DxilModule::IsEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 158 · prototype

```
bool hlsl::DxilModule::IsEntry(const llvm::Function * F) const
```

Комментарий исходника

```
Is F an entry?
Includes: IsEntryThatUsesSignatures and all ray tracing shaders.
```

<a id="sym-1908400"></a>

## hlsl::DxilModule::StripRootSignatureFromMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 161 · prototype

```
bool hlsl::DxilModule::StripRootSignatureFromMetadata()
```

Комментарий исходника

```
Remove Root Signature from module metadata, return true if changed
```

<a id="sym-1908401"></a>

## hlsl::DxilModule::StripSubobjectsFromMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 163 · prototype

```
bool hlsl::DxilModule::StripSubobjectsFromMetadata()
```

Комментарий исходника

```
Remove Subobjects from module metadata, return true if changed
```

<a id="sym-1908402"></a>

## hlsl::DxilModule::UpdateValidatorVersionMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 165 · prototype

```
void hlsl::DxilModule::UpdateValidatorVersionMetadata()
```

Комментарий исходника

```
Update validator version metadata to current setting
```

<a id="sym-1908403"></a>

## hlsl::DxilModule::GetTypeSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 168 · prototype

```
DxilTypeSystem & hlsl::DxilModule::GetTypeSystem()
```

Комментарий исходника

```
DXIL type system.
```

<a id="sym-1908404"></a>

## hlsl::DxilModule::GetTypeSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 169 · prototype

```
const DxilTypeSystem & hlsl::DxilModule::GetTypeSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908405"></a>

## hlsl::DxilModule::EmitLLVMUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 173 · prototype

```
void hlsl::DxilModule::EmitLLVMUsed()
```

Комментарий исходника

```
Emit llvm.used array to make sure that optimizations do not remove
unreferenced globals.
```

<a id="sym-1908406"></a>

## hlsl::DxilModule::GetLLVMUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 174 · prototype

```
std::vector<llvm::GlobalVariable * > & hlsl::DxilModule::GetLLVMUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908407"></a>

## hlsl::DxilModule::ClearLLVMUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 175 · prototype

```
void hlsl::DxilModule::ClearLLVMUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908408"></a>

## hlsl::DxilModule::GetSerializedViewIdState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 178 · prototype

```
std::vector<unsigned> & hlsl::DxilModule::GetSerializedViewIdState()
```

Комментарий исходника

```
ViewId state.
```

<a id="sym-1908409"></a>

## hlsl::DxilModule::GetSerializedViewIdState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 179 · prototype

```
const std::vector<unsigned> & hlsl::DxilModule::GetSerializedViewIdState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908410"></a>

## hlsl::DxilModule::ClearDxilMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 183 · prototype

```
void hlsl::DxilModule::ClearDxilMetadata(llvm::Module & M)
```

Комментарий исходника

```
DXIL metadata manipulation.
Clear all DXIL data that exists in in-memory form.
```

<a id="sym-1908411"></a>

## hlsl::DxilModule::EmitDxilMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 185 · prototype

```
void hlsl::DxilModule::EmitDxilMetadata()
```

Комментарий исходника

```
Serialize DXIL in-memory form to metadata form.
```

<a id="sym-1908412"></a>

## hlsl::DxilModule::ReEmitDxilResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 188 · prototype

```
void hlsl::DxilModule::ReEmitDxilResources()
```

Комментарий исходника

```
Update resource metadata.
Note: this method not update Metadata for ViewIdState.
```

<a id="sym-1908413"></a>

## hlsl::DxilModule::LoadDxilMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 190 · prototype

```
void hlsl::DxilModule::LoadDxilMetadata()
```

Комментарий исходника

```
Deserialize DXIL metadata form into in-memory form.
```

<a id="sym-1908414"></a>

## hlsl::DxilModule::HasMetadataErrors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 192 · prototype

```
bool hlsl::DxilModule::HasMetadataErrors()
```

Комментарий исходника

```
Return true if non-fatal metadata error was detected.
```

<a id="sym-1908415"></a>

## hlsl::DxilModule::EmitDxilCounters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 194 · prototype

```
void hlsl::DxilModule::EmitDxilCounters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908416"></a>

## hlsl::DxilModule::LoadDxilCounters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 195 · prototype

```
void hlsl::DxilModule::LoadDxilCounters(DxilCounters & counters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908417"></a>

## hlsl::DxilModule::IsKnownNamedMetaData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 198 · prototype

```
bool hlsl::DxilModule::IsKnownNamedMetaData(llvm::NamedMDNode & Node)
```

Комментарий исходника

```
Check if a Named meta data node is known by dxil module.
```

<a id="sym-1908418"></a>

## hlsl::DxilModule::ResetEntrySignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 201 · prototype

```
void hlsl::DxilModule::ResetEntrySignature(DxilEntrySignature * pValue)
```

Комментарий исходника

```
Reset functions used to transfer ownership.
```

<a id="sym-1908419"></a>

## hlsl::DxilModule::ResetSerializedRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 202 · prototype

```
void hlsl::DxilModule::ResetSerializedRootSignature(std::vector<uint8_t> & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908420"></a>

## hlsl::DxilModule::ResetTypeSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 203 · prototype

```
void hlsl::DxilModule::ResetTypeSystem(DxilTypeSystem * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908421"></a>

## hlsl::DxilModule::ResetOP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 204 · prototype

```
void hlsl::DxilModule::ResetOP(hlsl::OP * hlslOP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908422"></a>

## hlsl::DxilModule::ResetEntryPropsMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 205 · prototype

```
void hlsl::DxilModule::ResetEntryPropsMap(DxilEntryPropsMap && PropMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908423"></a>

## hlsl::DxilModule::StripReflection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 207 · prototype

```
bool hlsl::DxilModule::StripReflection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908424"></a>

## hlsl::DxilModule::StripDebugRelatedCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 208 · prototype

```
void hlsl::DxilModule::StripDebugRelatedCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908425"></a>

## hlsl::DxilModule::RemoveUnusedTypeAnnotations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 209 · prototype

```
void hlsl::DxilModule::RemoveUnusedTypeAnnotations()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908426"></a>

## hlsl::DxilModule::RestoreResourceReflection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 212 · prototype

```
void hlsl::DxilModule::RestoreResourceReflection(const DxilModule & SourceDM)
```

Комментарий исходника

```
Copy resource reflection back to this module's resources.
```

<a id="sym-1908427"></a>

## hlsl::DxilModule::StripShaderSourcesAndCompileOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 217 · prototype

```
void hlsl::DxilModule::StripShaderSourcesAndCompileOptions(bool bReplaceWithDummyData=false)
```

Комментарий исходника

```
Helper to remove dx.* metadata with source and compile options.
If the parameter `bReplaceWithDummyData` is true, the named metadata
are replaced with valid empty data that satisfy tools.
```

<a id="sym-1908428"></a>

## hlsl::DxilModule::GetOrCreateDebugInfoFinder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 218 · prototype

```
llvm::DebugInfoFinder & hlsl::DxilModule::GetOrCreateDebugInfoFinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908429"></a>

## hlsl::DxilModule::TryGetDxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 220 · prototype

```
DxilModule * hlsl::DxilModule::TryGetDxilModule(llvm::Module * pModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908430"></a>

## hlsl::DxilModule::IsPrecise

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 232 · prototype

```
bool hlsl::DxilModule::IsPrecise(const llvm::Instruction * inst) const
```

Комментарий исходника

```
Return true if the instruction should be considered precise.

An instruction can be marked precise in the following ways:

1. Global refactoring is disabled.
2. The instruction has a precise metadata annotation.
3. The instruction has precise fast math flags set.
```

<a id="sym-1908431"></a>

## hlsl::DxilModule::HasPreciseFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 236 · prototype

```
bool hlsl::DxilModule::HasPreciseFastMathFlags(const llvm::Instruction * inst)
```

Комментарий исходника

```
Check if the instruction has fast math flags configured to indicate
the instruction is precise.
```

<a id="sym-1908432"></a>

## hlsl::DxilModule::SetPreciseFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 239 · prototype

```
void hlsl::DxilModule::SetPreciseFastMathFlags(llvm::Instruction * inst)
```

Комментарий исходника

```
Set fast math flags configured to indicate the instruction is precise.
```

<a id="sym-1908433"></a>

## hlsl::DxilModule::PreservesFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 242 · prototype

```
bool hlsl::DxilModule::PreservesFastMathFlags(const llvm::Instruction * inst)
```

Комментарий исходника

```
True if fast math flags are preserved across serialize/deserialize.
```

<a id="sym-1908434"></a>

## hlsl::DxilModule::CollectShaderFlagsForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 246 · prototype

```
void hlsl::DxilModule::CollectShaderFlagsForModule(ShaderFlags & Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908435"></a>

## hlsl::DxilModule::GetModuleUsesDerivatives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 249 · prototype

```
bool hlsl::DxilModule::GetModuleUsesDerivatives() const
```

Комментарий исходника

```
UE Change Begin: Check for derivative ops (in compute)
```

<a id="sym-1908436"></a>

## hlsl::DxilModule::ModuleHasMulticomponentUAVLoads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 255 · prototype

```
bool hlsl::DxilModule::ModuleHasMulticomponentUAVLoads()
```

Комментарий исходника

```
Check if DxilModule contains multi component UAV Loads.
This funciton must be called after unused resources are removed from
DxilModule
```

<a id="sym-1908437"></a>

## hlsl::DxilModule::SetNumThreads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 258 · prototype

```
void hlsl::DxilModule::SetNumThreads(unsigned x,unsigned y,unsigned z)
```

Комментарий исходника

```
Compute/Mesh/Amplification shader.
```

<a id="sym-1908438"></a>

## hlsl::DxilModule::GetNumThreads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 259 · prototype

```
unsigned hlsl::DxilModule::GetNumThreads(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908439"></a>

## hlsl::DxilModule::GetWaveSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 262 · prototype

```
DxilWaveSize & hlsl::DxilModule::GetWaveSize()
```

Комментарий исходника

```
Compute shader
```

<a id="sym-1908440"></a>

## hlsl::DxilModule::GetWaveSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 263 · prototype

```
const DxilWaveSize & hlsl::DxilModule::GetWaveSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908441"></a>

## hlsl::DxilModule::GetInputPrimitive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 266 · prototype

```
DXIL::InputPrimitive hlsl::DxilModule::GetInputPrimitive() const
```

Комментарий исходника

```
Geometry shader.
```

<a id="sym-1908442"></a>

## hlsl::DxilModule::SetInputPrimitive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 267 · prototype

```
void hlsl::DxilModule::SetInputPrimitive(DXIL::InputPrimitive IP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908443"></a>

## hlsl::DxilModule::GetMaxVertexCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 268 · prototype

```
unsigned hlsl::DxilModule::GetMaxVertexCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908444"></a>

## hlsl::DxilModule::SetMaxVertexCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 269 · prototype

```
void hlsl::DxilModule::SetMaxVertexCount(unsigned Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908445"></a>

## hlsl::DxilModule::GetStreamPrimitiveTopology

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 270 · prototype

```
DXIL::PrimitiveTopology hlsl::DxilModule::GetStreamPrimitiveTopology() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908446"></a>

## hlsl::DxilModule::SetStreamPrimitiveTopology

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 271 · prototype

```
void hlsl::DxilModule::SetStreamPrimitiveTopology(DXIL::PrimitiveTopology Topology)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908447"></a>

## hlsl::DxilModule::HasMultipleOutputStreams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 272 · prototype

```
bool hlsl::DxilModule::HasMultipleOutputStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908448"></a>

## hlsl::DxilModule::GetOutputStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 273 · prototype

```
unsigned hlsl::DxilModule::GetOutputStream() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908449"></a>

## hlsl::DxilModule::GetGSInstanceCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 274 · prototype

```
unsigned hlsl::DxilModule::GetGSInstanceCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908450"></a>

## hlsl::DxilModule::SetGSInstanceCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 275 · prototype

```
void hlsl::DxilModule::SetGSInstanceCount(unsigned Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908451"></a>

## hlsl::DxilModule::IsStreamActive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 276 · prototype

```
bool hlsl::DxilModule::IsStreamActive(unsigned Stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908452"></a>

## hlsl::DxilModule::SetStreamActive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 277 · prototype

```
void hlsl::DxilModule::SetStreamActive(unsigned Stream,bool bActive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908453"></a>

## hlsl::DxilModule::SetActiveStreamMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 278 · prototype

```
void hlsl::DxilModule::SetActiveStreamMask(unsigned Mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908454"></a>

## hlsl::DxilModule::GetActiveStreamMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 279 · prototype

```
unsigned hlsl::DxilModule::GetActiveStreamMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908455"></a>

## hlsl::DxilModule::GetUseMinPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 283 · prototype

```
bool hlsl::DxilModule::GetUseMinPrecision() const
```

Комментарий исходника

```
Language options
UseMinPrecision must be set at SetShaderModel time.
```

<a id="sym-1908456"></a>

## hlsl::DxilModule::SetDisableOptimization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 284 · prototype

```
void hlsl::DxilModule::SetDisableOptimization(bool disableOptimization)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908457"></a>

## hlsl::DxilModule::GetDisableOptimization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 285 · prototype

```
bool hlsl::DxilModule::GetDisableOptimization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908458"></a>

## hlsl::DxilModule::SetAllResourcesBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 286 · prototype

```
void hlsl::DxilModule::SetAllResourcesBound(bool resourcesBound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908459"></a>

## hlsl::DxilModule::GetAllResourcesBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 287 · prototype

```
bool hlsl::DxilModule::GetAllResourcesBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908460"></a>

## hlsl::DxilModule::SetResMayAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 288 · prototype

```
void hlsl::DxilModule::SetResMayAlias(bool resMayAlias)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908461"></a>

## hlsl::DxilModule::GetResMayAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 289 · prototype

```
bool hlsl::DxilModule::GetResMayAlias() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908462"></a>

## hlsl::DxilModule::SetLegacyResourceReservation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 292 · prototype

```
void hlsl::DxilModule::SetLegacyResourceReservation(bool legacyResourceReservation)
```

Комментарий исходника

```
Intermediate options that do not make it to DXIL
```

<a id="sym-1908463"></a>

## hlsl::DxilModule::GetLegacyResourceReservation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 293 · prototype

```
bool hlsl::DxilModule::GetLegacyResourceReservation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908464"></a>

## hlsl::DxilModule::ClearIntermediateOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 294 · prototype

```
void hlsl::DxilModule::ClearIntermediateOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908465"></a>

## hlsl::DxilModule::GetInputControlPointCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 297 · prototype

```
unsigned hlsl::DxilModule::GetInputControlPointCount() const
```

Комментарий исходника

```
Hull and Domain shaders.
```

<a id="sym-1908466"></a>

## hlsl::DxilModule::SetInputControlPointCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 298 · prototype

```
void hlsl::DxilModule::SetInputControlPointCount(unsigned NumICPs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908467"></a>

## hlsl::DxilModule::GetTessellatorDomain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 299 · prototype

```
DXIL::TessellatorDomain hlsl::DxilModule::GetTessellatorDomain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908468"></a>

## hlsl::DxilModule::SetTessellatorDomain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 300 · prototype

```
void hlsl::DxilModule::SetTessellatorDomain(DXIL::TessellatorDomain TessDomain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908469"></a>

## hlsl::DxilModule::GetOutputControlPointCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 303 · prototype

```
unsigned hlsl::DxilModule::GetOutputControlPointCount() const
```

Комментарий исходника

```
Hull shader.
```

<a id="sym-1908470"></a>

## hlsl::DxilModule::SetOutputControlPointCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 304 · prototype

```
void hlsl::DxilModule::SetOutputControlPointCount(unsigned NumOCPs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908471"></a>

## hlsl::DxilModule::GetTessellatorPartitioning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 305 · prototype

```
DXIL::TessellatorPartitioning hlsl::DxilModule::GetTessellatorPartitioning() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908472"></a>

## hlsl::DxilModule::SetTessellatorPartitioning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 307 · prototype

```
void hlsl::DxilModule::SetTessellatorPartitioning(DXIL::TessellatorPartitioning TessPartitioning)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908473"></a>

## hlsl::DxilModule::GetTessellatorOutputPrimitive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 308 · prototype

```
DXIL::TessellatorOutputPrimitive hlsl::DxilModule::GetTessellatorOutputPrimitive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908474"></a>

## hlsl::DxilModule::SetTessellatorOutputPrimitive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 309 · prototype

```
void hlsl::DxilModule::SetTessellatorOutputPrimitive(DXIL::TessellatorOutputPrimitive TessOutputPrimitive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908475"></a>

## hlsl::DxilModule::GetMaxTessellationFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 311 · prototype

```
float hlsl::DxilModule::GetMaxTessellationFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908476"></a>

## hlsl::DxilModule::SetMaxTessellationFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 312 · prototype

```
void hlsl::DxilModule::SetMaxTessellationFactor(float MaxTessellationFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908477"></a>

## hlsl::DxilModule::GetMaxOutputVertices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 315 · prototype

```
unsigned hlsl::DxilModule::GetMaxOutputVertices() const
```

Комментарий исходника

```
Mesh shader
```

<a id="sym-1908478"></a>

## hlsl::DxilModule::SetMaxOutputVertices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 316 · prototype

```
void hlsl::DxilModule::SetMaxOutputVertices(unsigned NumOVs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908479"></a>

## hlsl::DxilModule::GetMaxOutputPrimitives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 317 · prototype

```
unsigned hlsl::DxilModule::GetMaxOutputPrimitives() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908480"></a>

## hlsl::DxilModule::SetMaxOutputPrimitives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 318 · prototype

```
void hlsl::DxilModule::SetMaxOutputPrimitives(unsigned NumOPs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908481"></a>

## hlsl::DxilModule::GetMeshOutputTopology

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 319 · prototype

```
DXIL::MeshOutputTopology hlsl::DxilModule::GetMeshOutputTopology() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908482"></a>

## hlsl::DxilModule::SetMeshOutputTopology

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 320 · prototype

```
void hlsl::DxilModule::SetMeshOutputTopology(DXIL::MeshOutputTopology MeshOutputTopology)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908483"></a>

## hlsl::DxilModule::GetPayloadSizeInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 321 · prototype

```
unsigned hlsl::DxilModule::GetPayloadSizeInBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908484"></a>

## hlsl::DxilModule::SetPayloadSizeInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 322 · prototype

```
void hlsl::DxilModule::SetPayloadSizeInBytes(unsigned Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908485"></a>

## hlsl::DxilModule::SetAutoBindingSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 326 · prototype

```
void hlsl::DxilModule::SetAutoBindingSpace(uint32_t Space)
```

Комментарий исходника

```
AutoBindingSpace also enables automatic binding for libraries if set.
UINT_MAX == unset
```

<a id="sym-1908486"></a>

## hlsl::DxilModule::GetAutoBindingSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 327 · prototype

```
uint32_t hlsl::DxilModule::GetAutoBindingSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908487"></a>

## hlsl::DxilModule::SetShaderProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 329 · prototype

```
void hlsl::DxilModule::SetShaderProperties(DxilFunctionProps * props)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908488"></a>

## hlsl::DxilModule::GetSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 331 · prototype

```
DxilSubobjects * hlsl::DxilModule::GetSubobjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908489"></a>

## hlsl::DxilModule::GetSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 332 · prototype

```
const DxilSubobjects * hlsl::DxilModule::GetSubobjects() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908490"></a>

## hlsl::DxilModule::ReleaseSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 333 · prototype

```
DxilSubobjects * hlsl::DxilModule::ReleaseSubobjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908491"></a>

## hlsl::DxilModule::ResetSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 334 · prototype

```
void hlsl::DxilModule::ResetSubobjects(DxilSubobjects * subobjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908492"></a>

## hlsl::DxilModule::EmitDxilResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 406 · prototype

```
llvm::MDTuple * hlsl::DxilModule::EmitDxilResources()
```

Комментарий исходника

```
DXIL metadata serialization/deserialization.
```

<a id="sym-1908493"></a>

## hlsl::DxilModule::LoadDxilResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 407 · prototype

```
void hlsl::DxilModule::LoadDxilResources(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908494"></a>

## hlsl::DxilModule::AddResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 411 · prototype

```
unsigned hlsl::DxilModule::AddResource(std::vector<std::unique_ptr<T>> & Vec,std::unique_ptr<T> pRes)
```

Комментарий исходника

```
Helpers.
```

<a id="sym-1908495"></a>

## hlsl::DxilModule::LoadDxilSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 413 · prototype

```
void hlsl::DxilModule::LoadDxilSignature(const llvm::MDTuple * pSigTuple,DxilSignature & Sig,bool bInput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908496"></a>

## hlsl::DxilModule::ShaderCompatInfo::Merge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 427 · prototype

```
bool hlsl::DxilModule::ShaderCompatInfo::Merge(ShaderCompatInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908497"></a>

## hlsl::DxilModule::ComputeShaderCompatInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 431 · prototype

```
void hlsl::DxilModule::ComputeShaderCompatInfo()
```

Комментарий исходника

```
Compute ShaderCompatInfo for all functions in module.
```

<a id="sym-1908498"></a>

## hlsl::DxilModule::GetCompatInfoForFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 434 · prototype

```
const ShaderCompatInfo * hlsl::DxilModule::GetCompatInfoForFunction(const llvm::Function * F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908499"></a>

## hlsl::DxilModule::UpdateFunctionToShaderCompat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilModule.h, строка 440 · prototype

```
void hlsl::DxilModule::UpdateFunctionToShaderCompat(const llvm::Function * dxilFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908500"></a>

## hlsl::NodeInfo::NodeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 57 · function

```
hlsl::NodeInfo::NodeInfo()
```

AST · строки 57–57

```
57 Инициализирует — : NodeInfo(DXIL::NodeIOFlags::None)
57 Пустое тело функции.
```

<a id="sym-1908501"></a>

## hlsl::NodeInfo::NodeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 58 · function

```
hlsl::NodeInfo::NodeInfo(DXIL::NodeIOFlags flags,unsigned recordSize=0)
```

AST · строки 58–59

```
59 Инициализирует — : IOFlags((unsigned)flags), RecordSize(recordSize)
59 Пустое тело функции.
```

<a id="sym-1908502"></a>

## hlsl::NodeInfo::NodeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 60 · function

```
hlsl::NodeInfo::NodeInfo(DXIL::NodeIOKind kind,unsigned recordSize=0)
```

AST · строки 60–61

```
61 Инициализирует — : NodeInfo((DXIL::NodeIOFlags)kind, recordSize)
61 Пустое тело функции.
```

<a id="sym-1908503"></a>

## hlsl::NodeFlags::NodeFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 98 · prototype

```
hlsl::NodeFlags::NodeFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908504"></a>

## hlsl::NodeFlags::NodeFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 99 · prototype

```
hlsl::NodeFlags::NodeFlags(DXIL::NodeIOFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908505"></a>

## hlsl::NodeFlags::NodeFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 100 · prototype

```
hlsl::NodeFlags::NodeFlags(DXIL::NodeIOKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908506"></a>

## hlsl::NodeFlags::NodeFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 101 · prototype

```
hlsl::NodeFlags::NodeFlags(uint32_t F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908507"></a>

## hlsl::NodeFlags::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 103 · prototype

```
bool hlsl::NodeFlags::operator ==(const NodeFlags & o) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908508"></a>

## hlsl::NodeFlags::operator uint32_t

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 104 · prototype

```
hlsl::NodeFlags::operator uint32_t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908509"></a>

## hlsl::NodeFlags::GetNodeIOKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 106 · prototype

```
DXIL::NodeIOKind hlsl::NodeFlags::GetNodeIOKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908510"></a>

## hlsl::NodeFlags::GetNodeIOFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 107 · prototype

```
DXIL::NodeIOFlags hlsl::NodeFlags::GetNodeIOFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908511"></a>

## hlsl::NodeFlags::IsInputRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 109 · prototype

```
bool hlsl::NodeFlags::IsInputRecord() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908512"></a>

## hlsl::NodeFlags::IsRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 110 · prototype

```
bool hlsl::NodeFlags::IsRecord() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908513"></a>

## hlsl::NodeFlags::IsOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 111 · prototype

```
bool hlsl::NodeFlags::IsOutput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908514"></a>

## hlsl::NodeFlags::IsOutputNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 112 · prototype

```
bool hlsl::NodeFlags::IsOutputNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908515"></a>

## hlsl::NodeFlags::IsOutputRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 113 · prototype

```
bool hlsl::NodeFlags::IsOutputRecord() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908516"></a>

## hlsl::NodeFlags::IsReadWrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 114 · prototype

```
bool hlsl::NodeFlags::IsReadWrite() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908517"></a>

## hlsl::NodeFlags::IsEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 115 · prototype

```
bool hlsl::NodeFlags::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908518"></a>

## hlsl::NodeFlags::IsEmptyInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 116 · prototype

```
bool hlsl::NodeFlags::IsEmptyInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908519"></a>

## hlsl::NodeFlags::IsValidNodeKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 117 · prototype

```
bool hlsl::NodeFlags::IsValidNodeKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908520"></a>

## hlsl::NodeFlags::RecordTypeMatchesLaunchType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 118 · prototype

```
bool hlsl::NodeFlags::RecordTypeMatchesLaunchType(DXIL::NodeLaunchType launchType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908521"></a>

## hlsl::NodeFlags::SetTrackRWInputSharing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 120 · prototype

```
void hlsl::NodeFlags::SetTrackRWInputSharing()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908522"></a>

## hlsl::NodeFlags::GetTrackRWInputSharing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 121 · prototype

```
bool hlsl::NodeFlags::GetTrackRWInputSharing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908523"></a>

## hlsl::NodeFlags::SetGloballyCoherent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 123 · prototype

```
void hlsl::NodeFlags::SetGloballyCoherent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908524"></a>

## hlsl::NodeFlags::GetGloballyCoherent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 124 · prototype

```
bool hlsl::NodeFlags::GetGloballyCoherent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908525"></a>

## hlsl::NodeIOProperties::NodeIOProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 145 · function

```
hlsl::NodeIOProperties::NodeIOProperties()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1908526"></a>

## hlsl::NodeIOProperties::NodeIOProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 146 · function

```
hlsl::NodeIOProperties::NodeIOProperties(NodeFlags flags)
```

AST · строки 146–146

```
146 Инициализирует — : Flags(flags)
146 Пустое тело функции.
```

<a id="sym-1908527"></a>

## hlsl::NodeIOProperties::GetNodeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 148 · prototype

```
NodeInfo hlsl::NodeIOProperties::GetNodeInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908528"></a>

## hlsl::NodeIOProperties::GetNodeRecordInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilNodeProps.h, строка 149 · prototype

```
NodeRecordInfo hlsl::NodeIOProperties::GetNodeRecordInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908529"></a>

## hlsl::OP::OP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 42 · prototype

```
hlsl::OP::OP()
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1908530"></a>

## hlsl::OP::OP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 43 · prototype

```
hlsl::OP::OP(llvm::LLVMContext & Ctx,llvm::Module * pModule)
```

[Одноимённые определения макроса](macros.md#macro-1604)

<a id="sym-1908531"></a>

## hlsl::OP::InitWithMinPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 48 · prototype

```
void hlsl::OP::InitWithMinPrecision(bool bMinPrecision)
```

Комментарий исходника

```
InitWithMinPrecision sets the low-precision mode and calls
FixOverloadNames() and RefreshCache() to set up caches for any existing
DXIL operations and types used in the module.
```

<a id="sym-1908532"></a>

## hlsl::OP::FixOverloadNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 54 · prototype

```
void hlsl::OP::FixOverloadNames()
```

Комментарий исходника

```
FixOverloadNames fixes the names of DXIL operation overloads, particularly
when they depend on user defined type names. User defined type names can be
modified by name collisions from multiple modules being loaded into the
same llvm context, such as during module linking.
```

<a id="sym-1908533"></a>

## hlsl::OP::RefreshCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 58 · prototype

```
void hlsl::OP::RefreshCache()
```

Комментарий исходника

```
RefreshCache places DXIL types and operation overloads from the module into
caches.
```

<a id="sym-1908534"></a>

## hlsl::OP::GetOpFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 60 · prototype

```
llvm::Function * hlsl::OP::GetOpFunc(OpCode OpCode,llvm::Type * pOverloadType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908535"></a>

## hlsl::OP::GetOpFuncList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 62 · prototype

```
const llvm::SmallMapVector<llvm::Type *,llvm::Function *,8> & hlsl::OP::GetOpFuncList(OpCode OpCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908536"></a>

## hlsl::OP::IsDxilOpUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 63 · prototype

```
bool hlsl::OP::IsDxilOpUsed(OpCode opcode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908537"></a>

## hlsl::OP::RemoveFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 64 · prototype

```
void hlsl::OP::RemoveFunction(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908538"></a>

## hlsl::OP::GetCtx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 65 · function

```
llvm::LLVMContext & hlsl::OP::GetCtx()
```

Границы Ctags · строки 65–65

```
65 Возвращает m_Ctx
```

<a id="sym-1908539"></a>

## hlsl::OP::GetHandleType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 66 · prototype

```
llvm::Type * hlsl::OP::GetHandleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908540"></a>

## hlsl::OP::GetNodeHandleType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 67 · prototype

```
llvm::Type * hlsl::OP::GetNodeHandleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908541"></a>

## hlsl::OP::GetNodeRecordHandleType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 68 · prototype

```
llvm::Type * hlsl::OP::GetNodeRecordHandleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908542"></a>

## hlsl::OP::GetResourcePropertiesType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 69 · prototype

```
llvm::Type * hlsl::OP::GetResourcePropertiesType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908543"></a>

## hlsl::OP::GetNodePropertiesType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 70 · prototype

```
llvm::Type * hlsl::OP::GetNodePropertiesType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908544"></a>

## hlsl::OP::GetNodeRecordPropertiesType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 71 · prototype

```
llvm::Type * hlsl::OP::GetNodeRecordPropertiesType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908545"></a>

## hlsl::OP::GetResourceBindingType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 72 · prototype

```
llvm::Type * hlsl::OP::GetResourceBindingType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908546"></a>

## hlsl::OP::GetDimensionsType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 73 · prototype

```
llvm::Type * hlsl::OP::GetDimensionsType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908547"></a>

## hlsl::OP::GetSamplePosType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 74 · prototype

```
llvm::Type * hlsl::OP::GetSamplePosType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908548"></a>

## hlsl::OP::GetBinaryWithCarryType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 75 · prototype

```
llvm::Type * hlsl::OP::GetBinaryWithCarryType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908549"></a>

## hlsl::OP::GetBinaryWithTwoOutputsType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 76 · prototype

```
llvm::Type * hlsl::OP::GetBinaryWithTwoOutputsType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908550"></a>

## hlsl::OP::GetSplitDoubleType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 77 · prototype

```
llvm::Type * hlsl::OP::GetSplitDoubleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908551"></a>

## hlsl::OP::GetFourI32Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 78 · prototype

```
llvm::Type * hlsl::OP::GetFourI32Type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908552"></a>

## hlsl::OP::GetFourI16Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 79 · prototype

```
llvm::Type * hlsl::OP::GetFourI16Type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908553"></a>

## hlsl::OP::GetWaveMatrixPropertiesType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 80 · prototype

```
llvm::StructType * hlsl::OP::GetWaveMatrixPropertiesType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908554"></a>

## hlsl::OP::GetWaveMatPtrType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 81 · prototype

```
llvm::PointerType * hlsl::OP::GetWaveMatPtrType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908555"></a>

## hlsl::OP::GetResRetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 83 · prototype

```
llvm::Type * hlsl::OP::GetResRetType(llvm::Type * pOverloadType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908556"></a>

## hlsl::OP::GetCBufferRetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 84 · prototype

```
llvm::Type * hlsl::OP::GetCBufferRetType(llvm::Type * pOverloadType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908557"></a>

## hlsl::OP::GetVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 85 · prototype

```
llvm::Type * hlsl::OP::GetVectorType(unsigned numElements,llvm::Type * pOverloadType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908558"></a>

## hlsl::OP::IsResRetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 86 · prototype

```
bool hlsl::OP::IsResRetType(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908559"></a>

## hlsl::OP::GetOpCodeClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 91 · prototype

```
bool hlsl::OP::GetOpCodeClass(const llvm::Function * F,OpCodeClass & opClass)
```

Комментарий исходника

```
Try to get the opcode class for a function.
Return true and set `opClass` if the given function is a dxil function.
Return false if the given function is not a dxil function.
```

<a id="sym-1908560"></a>

## hlsl::OP::UseMinPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 94 · prototype

```
bool hlsl::OP::UseMinPrecision()
```

Комментарий исходника

```
To check if operation uses strict precision types
```

<a id="sym-1908561"></a>

## hlsl::OP::GetAllocSizeForType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 97 · prototype

```
uint64_t hlsl::OP::GetAllocSizeForType(llvm::Type * Ty)
```

Комментарий исходника

```
Get the size of the type for a given layout
```

<a id="sym-1908562"></a>

## hlsl::OP::GetI1Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 100 · prototype

```
llvm::Constant * hlsl::OP::GetI1Const(bool v)
```

Комментарий исходника

```
LLVM helpers. Perhaps, move to a separate utility class.
```

<a id="sym-1908563"></a>

## hlsl::OP::GetI8Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 101 · prototype

```
llvm::Constant * hlsl::OP::GetI8Const(char v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908564"></a>

## hlsl::OP::GetU8Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 102 · prototype

```
llvm::Constant * hlsl::OP::GetU8Const(unsigned char v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908565"></a>

## hlsl::OP::GetI16Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 103 · prototype

```
llvm::Constant * hlsl::OP::GetI16Const(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908566"></a>

## hlsl::OP::GetU16Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 104 · prototype

```
llvm::Constant * hlsl::OP::GetU16Const(unsigned v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908567"></a>

## hlsl::OP::GetI32Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 105 · prototype

```
llvm::Constant * hlsl::OP::GetI32Const(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908568"></a>

## hlsl::OP::GetU32Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 106 · prototype

```
llvm::Constant * hlsl::OP::GetU32Const(unsigned v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908569"></a>

## hlsl::OP::GetU64Const

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 107 · prototype

```
llvm::Constant * hlsl::OP::GetU64Const(unsigned long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908570"></a>

## hlsl::OP::GetFloatConst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 108 · prototype

```
llvm::Constant * hlsl::OP::GetFloatConst(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908571"></a>

## hlsl::OP::GetDoubleConst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 109 · prototype

```
llvm::Constant * hlsl::OP::GetDoubleConst(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908572"></a>

## hlsl::OP::getOpCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 111 · prototype

```
OP::OpCode hlsl::OP::getOpCode(const llvm::Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908573"></a>

## hlsl::OP::GetOverloadType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 112 · prototype

```
llvm::Type * hlsl::OP::GetOverloadType(OpCode OpCode,llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908574"></a>

## hlsl::OP::GetDxilOpFuncCallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 113 · prototype

```
OpCode hlsl::OP::GetDxilOpFuncCallInst(const llvm::Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908575"></a>

## hlsl::OP::GetOpCodeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 114 · prototype

```
const char * hlsl::OP::GetOpCodeName(OpCode OpCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908576"></a>

## hlsl::OP::GetAtomicOpName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 115 · prototype

```
const char * hlsl::OP::GetAtomicOpName(DXIL::AtomicBinOpCode OpCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908577"></a>

## hlsl::OP::GetOpCodeClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 116 · prototype

```
OpCodeClass hlsl::OP::GetOpCodeClass(OpCode OpCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908578"></a>

## hlsl::OP::GetOpCodeClassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 117 · prototype

```
const char * hlsl::OP::GetOpCodeClassName(OpCode OpCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908579"></a>

## hlsl::OP::GetMemAccessAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 118 · prototype

```
llvm::Attribute::AttrKind hlsl::OP::GetMemAccessAttr(OpCode opCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908580"></a>

## hlsl::OP::IsOverloadLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 119 · prototype

```
bool hlsl::OP::IsOverloadLegal(OpCode OpCode,llvm::Type * pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908581"></a>

## hlsl::OP::CheckOpCodeTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 120 · prototype

```
bool hlsl::OP::CheckOpCodeTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908582"></a>

## hlsl::OP::IsDxilOpFuncName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 121 · prototype

```
bool hlsl::OP::IsDxilOpFuncName(llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908583"></a>

## hlsl::OP::IsDxilOpFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 122 · prototype

```
bool hlsl::OP::IsDxilOpFunc(const llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908584"></a>

## hlsl::OP::IsDxilOpFuncCallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 123 · prototype

```
bool hlsl::OP::IsDxilOpFuncCallInst(const llvm::Instruction * I)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 678](symbols-1906.md#sym-1905425) · [строка 704](symbols-1906.md#sym-1905432) · [строка 734](symbols-1906.md#sym-1905441) · [строка 767](symbols-1906.md#sym-1905452)

<a id="sym-1908585"></a>

## hlsl::OP::IsDxilOpFuncCallInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 124 · prototype

```
bool hlsl::OP::IsDxilOpFuncCallInst(const llvm::Instruction * I,OpCode opcode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 678](symbols-1906.md#sym-1905425) · [строка 704](symbols-1906.md#sym-1905432) · [строка 734](symbols-1906.md#sym-1905441) · [строка 767](symbols-1906.md#sym-1905452)

<a id="sym-1908586"></a>

## hlsl::OP::IsDxilOpWave

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 125 · prototype

```
bool hlsl::OP::IsDxilOpWave(OpCode C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908587"></a>

## hlsl::OP::IsDxilOpGradient

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 126 · prototype

```
bool hlsl::OP::IsDxilOpGradient(OpCode C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908588"></a>

## hlsl::OP::IsDxilOpFeedback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 127 · prototype

```
bool hlsl::OP::IsDxilOpFeedback(OpCode C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908589"></a>

## hlsl::OP::IsDxilOpBarrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 128 · prototype

```
bool hlsl::OP::IsDxilOpBarrier(OpCode C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908590"></a>

## hlsl::OP::BarrierRequiresGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 129 · prototype

```
bool hlsl::OP::BarrierRequiresGroup(const llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908591"></a>

## hlsl::OP::BarrierRequiresNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 130 · prototype

```
bool hlsl::OP::BarrierRequiresNode(const llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908592"></a>

## hlsl::OP::TranslateToBarrierMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 131 · prototype

```
DXIL::BarrierMode hlsl::OP::TranslateToBarrierMode(const llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908593"></a>

## hlsl::OP::IsDxilOpTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 132 · prototype

```
bool hlsl::OP::IsDxilOpTypeName(llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908594"></a>

## hlsl::OP::IsDxilOpType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 133 · prototype

```
bool hlsl::OP::IsDxilOpType(llvm::StructType * ST)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908595"></a>

## hlsl::OP::IsDupDxilOpType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 134 · prototype

```
bool hlsl::OP::IsDupDxilOpType(llvm::StructType * ST)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908596"></a>

## hlsl::OP::GetOriginalDxilOpType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 135 · prototype

```
llvm::StructType * hlsl::OP::GetOriginalDxilOpType(llvm::StructType * ST,llvm::Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908597"></a>

## hlsl::OP::GetMinShaderModelAndMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 137 · prototype

```
void hlsl::OP::GetMinShaderModelAndMask(OpCode C,bool bWithTranslation,unsigned & major,unsigned & minor,unsigned & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908598"></a>

## hlsl::OP::GetMinShaderModelAndMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 140 · prototype

```
void hlsl::OP::GetMinShaderModelAndMask(const llvm::CallInst * CI,bool bWithTranslation,unsigned valMajor,unsigned valMinor,unsigned & major,unsigned & minor,unsigned & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908599"></a>

## hlsl::OP::UpdateCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 182 · prototype

```
void hlsl::OP::UpdateCache(OpCodeClass opClass,llvm::Type * Ty,llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908600"></a>

## hlsl::OP::GetTypeSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 201 · prototype

```
unsigned hlsl::OP::GetTypeSlot(llvm::Type * pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908601"></a>

## hlsl::OP::GetOverloadTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 202 · prototype

```
const char * hlsl::OP::GetOverloadTypeName(unsigned TypeSlot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908602"></a>

## hlsl::OP::GetTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 203 · prototype

```
llvm::StringRef hlsl::OP::GetTypeName(llvm::Type * Ty,std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908603"></a>

## hlsl::OP::ConstructOverloadName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilOperations.h, строка 204 · prototype

```
llvm::StringRef hlsl::OP::ConstructOverloadName(llvm::Type * Ty,DXIL::OpCode opCode,std::string & funcNameStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908604"></a>

## hlsl::pdb::LoadDataFromStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilPDB.h, строка 22 · prototype

```
HRESULT hlsl::pdb::LoadDataFromStream(IMalloc * pMalloc,IStream * pIStream,IDxcBlob ** ppHash,IDxcBlob ** ppContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908605"></a>

## hlsl::pdb::LoadDataFromStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilPDB.h, строка 24 · prototype

```
HRESULT hlsl::pdb::LoadDataFromStream(IMalloc * pMalloc,IStream * pIStream,IDxcBlob ** pOutContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908606"></a>

## hlsl::pdb::WriteDxilPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilPDB.h, строка 26 · prototype

```
HRESULT hlsl::pdb::WriteDxilPDB(IMalloc * pMalloc,IDxcBlob * pContainer,llvm::ArrayRef<BYTE> HashData,IDxcBlob ** ppOutBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908607"></a>

## hlsl::pdb::WriteDxilPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilPDB.h, строка 28 · prototype

```
HRESULT hlsl::pdb::WriteDxilPDB(IMalloc * pMalloc,llvm::ArrayRef<BYTE> ContainerData,llvm::ArrayRef<BYTE> HashData,IDxcBlob ** ppOutBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908608"></a>

## hlsl::DxilResource::GetNumCoords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 24 · prototype

```
unsigned hlsl::DxilResource::GetNumCoords(Kind ResourceKind)
```

Комментарий исходника

```
Total number of coordinates necessary to access resource.
```

<a id="sym-1908609"></a>

## hlsl::DxilResource::GetNumDimensions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 26 · prototype

```
unsigned hlsl::DxilResource::GetNumDimensions(Kind ResourceKind)
```

Комментарий исходника

```
Total number of resource dimensions (Only width and height for cube).
```

<a id="sym-1908610"></a>

## hlsl::DxilResource::GetNumDimensionsForCalcLOD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 28 · prototype

```
unsigned hlsl::DxilResource::GetNumDimensionsForCalcLOD(Kind ResourceKind)
```

Комментарий исходника

```
Total number of resource dimensions for CalcLOD (no array).
```

<a id="sym-1908611"></a>

## hlsl::DxilResource::GetNumOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 30 · prototype

```
unsigned hlsl::DxilResource::GetNumOffsets(Kind ResourceKind)
```

Комментарий исходника

```
Total number of offsets (in [-8,7]) necessary to access resource.
```

<a id="sym-1908612"></a>

## hlsl::DxilResource::IsAnyTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 33 · prototype

```
bool hlsl::DxilResource::IsAnyTexture(Kind ResourceKind)
```

Комментарий исходника

```
Whether the resource kind is a texture. This does not include
FeedbackTextures.
```

<a id="sym-1908613"></a>

## hlsl::DxilResource::IsAnyArrayTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 36 · prototype

```
bool hlsl::DxilResource::IsAnyArrayTexture(Kind ResourceKind)
```

Комментарий исходника

```
Whether the resource kind is an array of textures. This does not include
FeedbackTextures.
```

<a id="sym-1908614"></a>

## hlsl::DxilResource::IsAnyTextureCube

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 38 · prototype

```
bool hlsl::DxilResource::IsAnyTextureCube(Kind ResourceKind)
```

Комментарий исходника

```
Whether the resource kind is a TextureCube or TextureCubeArray.
```

<a id="sym-1908615"></a>

## hlsl::DxilResource::IsFeedbackTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 40 · prototype

```
bool hlsl::DxilResource::IsFeedbackTexture(Kind ResourceKind)
```

Комментарий исходника

```
Whether the resource kind is a FeedbackTexture.
```

<a id="sym-1908616"></a>

## hlsl::DxilResource::IsArrayKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 43 · prototype

```
bool hlsl::DxilResource::IsArrayKind(Kind ResourceKind)
```

Комментарий исходника

```
Whether the resource kind is a Texture or FeedbackTexture kind with array
dimension.
```

<a id="sym-1908617"></a>

## hlsl::DxilResource::DxilResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 45 · prototype

```
hlsl::DxilResource::DxilResource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908618"></a>

## hlsl::DxilResource::GetCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 47 · prototype

```
CompType hlsl::DxilResource::GetCompType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908619"></a>

## hlsl::DxilResource::SetCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 48 · prototype

```
void hlsl::DxilResource::SetCompType(const CompType CT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908620"></a>

## hlsl::DxilResource::GetRetType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 50 · prototype

```
llvm::Type * hlsl::DxilResource::GetRetType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908621"></a>

## hlsl::DxilResource::GetSampleCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 52 · prototype

```
unsigned hlsl::DxilResource::GetSampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908622"></a>

## hlsl::DxilResource::SetSampleCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 53 · prototype

```
void hlsl::DxilResource::SetSampleCount(unsigned SampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908623"></a>

## hlsl::DxilResource::GetElementStride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 55 · prototype

```
unsigned hlsl::DxilResource::GetElementStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908624"></a>

## hlsl::DxilResource::SetElementStride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 56 · prototype

```
void hlsl::DxilResource::SetElementStride(unsigned ElemStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908625"></a>

## hlsl::DxilResource::GetBaseAlignLog2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 58 · prototype

```
unsigned hlsl::DxilResource::GetBaseAlignLog2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908626"></a>

## hlsl::DxilResource::SetBaseAlignLog2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 59 · prototype

```
void hlsl::DxilResource::SetBaseAlignLog2(unsigned baseAlignLog2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908627"></a>

## hlsl::DxilResource::GetSamplerFeedbackType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 61 · prototype

```
DXIL::SamplerFeedbackType hlsl::DxilResource::GetSamplerFeedbackType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908628"></a>

## hlsl::DxilResource::SetSamplerFeedbackType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 62 · prototype

```
void hlsl::DxilResource::SetSamplerFeedbackType(DXIL::SamplerFeedbackType Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908629"></a>

## hlsl::DxilResource::IsGloballyCoherent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 64 · prototype

```
bool hlsl::DxilResource::IsGloballyCoherent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908630"></a>

## hlsl::DxilResource::SetGloballyCoherent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 65 · prototype

```
void hlsl::DxilResource::SetGloballyCoherent(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908631"></a>

## hlsl::DxilResource::HasCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 66 · prototype

```
bool hlsl::DxilResource::HasCounter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908632"></a>

## hlsl::DxilResource::SetHasCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 67 · prototype

```
void hlsl::DxilResource::SetHasCounter(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908633"></a>

## hlsl::DxilResource::IsRO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 69 · prototype

```
bool hlsl::DxilResource::IsRO() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908634"></a>

## hlsl::DxilResource::IsRW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 70 · prototype

```
bool hlsl::DxilResource::IsRW() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908635"></a>

## hlsl::DxilResource::SetRW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 71 · prototype

```
void hlsl::DxilResource::SetRW(bool bRW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908636"></a>

## hlsl::DxilResource::IsROV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 72 · prototype

```
bool hlsl::DxilResource::IsROV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908637"></a>

## hlsl::DxilResource::SetROV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 73 · prototype

```
void hlsl::DxilResource::SetROV(bool bROV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908638"></a>

## hlsl::DxilResource::IsAnyTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 75 · prototype

```
bool hlsl::DxilResource::IsAnyTexture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908639"></a>

## hlsl::DxilResource::IsStructuredBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 76 · prototype

```
bool hlsl::DxilResource::IsStructuredBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908640"></a>

## hlsl::DxilResource::IsTypedBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 77 · prototype

```
bool hlsl::DxilResource::IsTypedBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908641"></a>

## hlsl::DxilResource::IsRawBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 78 · prototype

```
bool hlsl::DxilResource::IsRawBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908642"></a>

## hlsl::DxilResource::IsTBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 79 · prototype

```
bool hlsl::DxilResource::IsTBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908643"></a>

## hlsl::DxilResource::IsFeedbackTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 80 · prototype

```
bool hlsl::DxilResource::IsFeedbackTexture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908644"></a>

## hlsl::DxilResource::IsAnyArrayTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 81 · prototype

```
bool hlsl::DxilResource::IsAnyArrayTexture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908645"></a>

## hlsl::DxilResource::IsAnyTextureCube

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 82 · prototype

```
bool hlsl::DxilResource::IsAnyTextureCube() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908646"></a>

## hlsl::DxilResource::IsArrayKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 83 · prototype

```
bool hlsl::DxilResource::IsArrayKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908647"></a>

## hlsl::DxilResource::HasAtomic64Use

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 85 · prototype

```
bool hlsl::DxilResource::HasAtomic64Use() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908648"></a>

## hlsl::DxilResource::SetHasAtomic64Use

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 86 · prototype

```
void hlsl::DxilResource::SetHasAtomic64Use(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908649"></a>

## hlsl::DxilResource::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResource.h, строка 88 · function

```
bool hlsl::DxilResource::classof(const DxilResourceBase * R)
```

AST · строки 88–91

```
89 Возвращает R->GetClass() == DXIL::ResourceClass::SRV || R->GetClass() == DXIL::ResourceClass::UAV
```

<a id="sym-1908650"></a>

## hlsl::DxilResourceBase::DxilResourceBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 33 · prototype

```
hlsl::DxilResourceBase::DxilResourceBase(Class C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908651"></a>

## hlsl::DxilResourceBase::~DxilResourceBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 34 · function

```
hlsl::DxilResourceBase::~DxilResourceBase()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1908652"></a>

## hlsl::DxilResourceBase::GetClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 36 · prototype

```
Class hlsl::DxilResourceBase::GetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908653"></a>

## hlsl::DxilResourceBase::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 37 · prototype

```
DxilResourceBase::Kind hlsl::DxilResourceBase::GetKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908654"></a>

## hlsl::DxilResourceBase::GetID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 38 · prototype

```
unsigned hlsl::DxilResourceBase::GetID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908655"></a>

## hlsl::DxilResourceBase::GetSpaceID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 39 · prototype

```
unsigned hlsl::DxilResourceBase::GetSpaceID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908656"></a>

## hlsl::DxilResourceBase::GetLowerBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 40 · prototype

```
unsigned hlsl::DxilResourceBase::GetLowerBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908657"></a>

## hlsl::DxilResourceBase::GetUpperBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 41 · prototype

```
unsigned hlsl::DxilResourceBase::GetUpperBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908658"></a>

## hlsl::DxilResourceBase::GetRangeSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 42 · prototype

```
unsigned hlsl::DxilResourceBase::GetRangeSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908659"></a>

## hlsl::DxilResourceBase::GetGlobalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 43 · prototype

```
llvm::Constant * hlsl::DxilResourceBase::GetGlobalSymbol() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908660"></a>

## hlsl::DxilResourceBase::GetHLSLType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 44 · prototype

```
llvm::Type * hlsl::DxilResourceBase::GetHLSLType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908661"></a>

## hlsl::DxilResourceBase::GetGlobalName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 45 · prototype

```
const std::string & hlsl::DxilResourceBase::GetGlobalName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908662"></a>

## hlsl::DxilResourceBase::GetHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 46 · prototype

```
llvm::Value * hlsl::DxilResourceBase::GetHandle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908663"></a>

## hlsl::DxilResourceBase::IsAllocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 47 · prototype

```
bool hlsl::DxilResourceBase::IsAllocated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908664"></a>

## hlsl::DxilResourceBase::IsUnbounded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 48 · prototype

```
bool hlsl::DxilResourceBase::IsUnbounded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908665"></a>

## hlsl::DxilResourceBase::SetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 50 · prototype

```
void hlsl::DxilResourceBase::SetKind(DxilResourceBase::Kind ResourceKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908666"></a>

## hlsl::DxilResourceBase::SetSpaceID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 51 · prototype

```
void hlsl::DxilResourceBase::SetSpaceID(unsigned SpaceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908667"></a>

## hlsl::DxilResourceBase::SetLowerBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 52 · prototype

```
void hlsl::DxilResourceBase::SetLowerBound(unsigned LB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908668"></a>

## hlsl::DxilResourceBase::SetRangeSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 53 · prototype

```
void hlsl::DxilResourceBase::SetRangeSize(unsigned RangeSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908669"></a>

## hlsl::DxilResourceBase::SetGlobalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 54 · prototype

```
void hlsl::DxilResourceBase::SetGlobalSymbol(llvm::Constant * pGV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908670"></a>

## hlsl::DxilResourceBase::SetGlobalName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 55 · prototype

```
void hlsl::DxilResourceBase::SetGlobalName(const std::string & Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908671"></a>

## hlsl::DxilResourceBase::SetHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 56 · prototype

```
void hlsl::DxilResourceBase::SetHandle(llvm::Value * pHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908672"></a>

## hlsl::DxilResourceBase::SetHLSLType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 57 · prototype

```
void hlsl::DxilResourceBase::SetHLSLType(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908673"></a>

## hlsl::DxilResourceBase::SetID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 60 · prototype

```
void hlsl::DxilResourceBase::SetID(unsigned ID)
```

Комментарий исходника

```
TODO: check whether we can make this a protected method.
```

<a id="sym-1908674"></a>

## hlsl::DxilResourceBase::GetResClassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 62 · prototype

```
const char * hlsl::DxilResourceBase::GetResClassName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908675"></a>

## hlsl::DxilResourceBase::GetResDimName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 63 · prototype

```
const char * hlsl::DxilResourceBase::GetResDimName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908676"></a>

## hlsl::DxilResourceBase::GetResIDPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 64 · prototype

```
const char * hlsl::DxilResourceBase::GetResIDPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908677"></a>

## hlsl::DxilResourceBase::GetResBindPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 65 · prototype

```
const char * hlsl::DxilResourceBase::GetResBindPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908678"></a>

## hlsl::DxilResourceBase::GetResKindName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 66 · prototype

```
const char * hlsl::DxilResourceBase::GetResKindName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908679"></a>

## hlsl::DxilResourceBase::SetClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 69 · prototype

```
void hlsl::DxilResourceBase::SetClass(Class C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908680"></a>

## hlsl::GetResourceKindName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBase.h, строка 85 · prototype

```
const char * hlsl::GetResourceKindName(DXIL::ResourceKind K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908681"></a>

## hlsl::DxilResourceBinding::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBinding.h, строка 31 · prototype

```
bool hlsl::DxilResourceBinding::operator ==(const DxilResourceBinding &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908682"></a>

## hlsl::DxilResourceBinding::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBinding.h, строка 32 · prototype

```
bool hlsl::DxilResourceBinding::operator !=(const DxilResourceBinding &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908683"></a>

## hlsl::resource_helper::getAsConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBinding.h, строка 44 · prototype

```
llvm::Constant * hlsl::resource_helper::getAsConstant(const DxilResourceBinding &,llvm::Type * Ty,const ShaderModel &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908684"></a>

## hlsl::resource_helper::loadBindingFromConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBinding.h, строка 46 · prototype

```
DxilResourceBinding hlsl::resource_helper::loadBindingFromConstant(const llvm::Constant & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908685"></a>

## hlsl::resource_helper::loadBindingFromCreateHandleFromBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBinding.h, строка 47 · prototype

```
DxilResourceBinding hlsl::resource_helper::loadBindingFromCreateHandleFromBinding(const DxilInst_CreateHandleFromBinding & createHandle,llvm::Type * Ty,const ShaderModel &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908686"></a>

## hlsl::resource_helper::loadBindingFromResourceBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceBinding.h, строка 50 · prototype

```
DxilResourceBinding hlsl::resource_helper::loadBindingFromResourceBase(DxilResourceBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908687"></a>

## hlsl::DxilResourceProperties::DxilResourceProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 68 · prototype

```
hlsl::DxilResourceProperties::DxilResourceProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908688"></a>

## hlsl::DxilResourceProperties::getResourceClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 69 · prototype

```
DXIL::ResourceClass hlsl::DxilResourceProperties::getResourceClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908689"></a>

## hlsl::DxilResourceProperties::getResourceKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 70 · prototype

```
DXIL::ResourceKind hlsl::DxilResourceProperties::getResourceKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908690"></a>

## hlsl::DxilResourceProperties::getCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 71 · prototype

```
DXIL::ComponentType hlsl::DxilResourceProperties::getCompType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908691"></a>

## hlsl::DxilResourceProperties::getElementStride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 72 · prototype

```
unsigned hlsl::DxilResourceProperties::getElementStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908692"></a>

## hlsl::DxilResourceProperties::setResourceKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 73 · prototype

```
void hlsl::DxilResourceProperties::setResourceKind(DXIL::ResourceKind RK)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908693"></a>

## hlsl::DxilResourceProperties::isUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 74 · prototype

```
bool hlsl::DxilResourceProperties::isUAV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908694"></a>

## hlsl::DxilResourceProperties::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 75 · prototype

```
bool hlsl::DxilResourceProperties::operator ==(const DxilResourceProperties &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908695"></a>

## hlsl::DxilResourceProperties::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 76 · prototype

```
bool hlsl::DxilResourceProperties::operator !=(const DxilResourceProperties &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908696"></a>

## hlsl::DxilResourceProperties::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 77 · prototype

```
bool hlsl::DxilResourceProperties::isValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908697"></a>

## hlsl::resource_helper::getAsConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 89 · prototype

```
llvm::Constant * hlsl::resource_helper::getAsConstant(const DxilResourceProperties &,llvm::Type * Ty,const ShaderModel &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908698"></a>

## hlsl::resource_helper::loadPropsFromConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 91 · prototype

```
DxilResourceProperties hlsl::resource_helper::loadPropsFromConstant(const llvm::Constant & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908699"></a>

## hlsl::resource_helper::loadPropsFromAnnotateHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 93 · prototype

```
DxilResourceProperties hlsl::resource_helper::loadPropsFromAnnotateHandle(DxilInst_AnnotateHandle & annotateHandle,const ShaderModel &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908700"></a>

## hlsl::resource_helper::loadPropsFromResourceBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 95 · prototype

```
DxilResourceProperties hlsl::resource_helper::loadPropsFromResourceBase(const DxilResourceBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908701"></a>

## hlsl::resource_helper::tryMergeProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 96 · prototype

```
DxilResourceProperties hlsl::resource_helper::tryMergeProps(DxilResourceProperties,DxilResourceProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908702"></a>

## hlsl::resource_helper::tryMergeProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilResourceProperties.h, строка 99 · prototype

```
llvm::Constant * hlsl::resource_helper::tryMergeProps(const llvm::Constant *,const llvm::Constant *,llvm::Type * Ty,const ShaderModel &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908703"></a>

## hlsl::DxilSampler::DxilSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSampler.h, строка 23 · prototype

```
hlsl::DxilSampler::DxilSampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908704"></a>

## hlsl::DxilSampler::GetSamplerKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSampler.h, строка 25 · prototype

```
SamplerKind hlsl::DxilSampler::GetSamplerKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908705"></a>

## hlsl::DxilSampler::IsCompSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSampler.h, строка 26 · prototype

```
bool hlsl::DxilSampler::IsCompSampler() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908706"></a>

## hlsl::DxilSampler::SetSamplerKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSampler.h, строка 28 · prototype

```
void hlsl::DxilSampler::SetSamplerKind(SamplerKind K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908707"></a>

## hlsl::Semantic::GetByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 29 · prototype

```
const Semantic * hlsl::Semantic::GetByName(llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908708"></a>

## hlsl::Semantic::GetByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 31 · prototype

```
const Semantic * hlsl::Semantic::GetByName(llvm::StringRef Name,DXIL::SigPointKind sigPointKind,unsigned MajorVersion=ShaderModel::kHighestMajor,unsigned MinorVersion=ShaderModel::kHighestMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908709"></a>

## hlsl::Semantic::Get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 34 · prototype

```
const Semantic * hlsl::Semantic::Get(Kind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908710"></a>

## hlsl::Semantic::Get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 36 · prototype

```
const Semantic * hlsl::Semantic::Get(Kind kind,DXIL::SigPointKind sigPointKind,unsigned MajorVersion=ShaderModel::kHighestMajor,unsigned MinorVersion=ShaderModel::kHighestMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908711"></a>

## hlsl::Semantic::GetInvalid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 39 · prototype

```
const Semantic * hlsl::Semantic::GetInvalid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908712"></a>

## hlsl::Semantic::GetArbitrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 40 · prototype

```
const Semantic * hlsl::Semantic::GetArbitrary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908713"></a>

## hlsl::Semantic::HasSVPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 41 · prototype

```
bool hlsl::Semantic::HasSVPrefix(llvm::StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908714"></a>

## hlsl::Semantic::DecomposeNameAndIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 42 · prototype

```
void hlsl::Semantic::DecomposeNameAndIndex(llvm::StringRef FullName,llvm::StringRef * pName,unsigned * pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908715"></a>

## hlsl::Semantic::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 45 · prototype

```
Kind hlsl::Semantic::GetKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908716"></a>

## hlsl::Semantic::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 46 · prototype

```
const char * hlsl::Semantic::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908717"></a>

## hlsl::Semantic::IsArbitrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 47 · prototype

```
bool hlsl::Semantic::IsArbitrary() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908718"></a>

## hlsl::Semantic::IsInvalid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 48 · prototype

```
bool hlsl::Semantic::IsInvalid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908719"></a>

## hlsl::Semantic::Semantic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 54 · prototype

```
hlsl::Semantic::Semantic()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1908720"></a>

## hlsl::Semantic::Semantic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSemantic.h, строка 55 · prototype

```
hlsl::Semantic::Semantic(Kind Kind,const char * pszName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908721"></a>

## hlsl::ShaderFlags::ShaderFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 29 · prototype

```
hlsl::ShaderFlags::ShaderFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908722"></a>

## hlsl::ShaderFlags::CollectShaderFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 31 · prototype

```
ShaderFlags hlsl::ShaderFlags::CollectShaderFlags(const llvm::Function * F,const hlsl::DxilModule * M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908723"></a>

## hlsl::ShaderFlags::GetGlobalFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 33 · prototype

```
unsigned hlsl::ShaderFlags::GetGlobalFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908724"></a>

## hlsl::ShaderFlags::GetFeatureInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 34 · prototype

```
uint64_t hlsl::ShaderFlags::GetFeatureInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908725"></a>

## hlsl::ShaderFlags::GetShaderFlagsRawForCollection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 36 · prototype

```
uint64_t hlsl::ShaderFlags::GetShaderFlagsRawForCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908726"></a>

## hlsl::ShaderFlags::GetShaderFlagsRaw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 38 · prototype

```
uint64_t hlsl::ShaderFlags::GetShaderFlagsRaw() const
```

Комментарий исходника

```
some provided (eg allow refactoring)
```

<a id="sym-1908727"></a>

## hlsl::ShaderFlags::SetShaderFlagsRaw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 39 · prototype

```
void hlsl::ShaderFlags::SetShaderFlagsRaw(uint64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908728"></a>

## hlsl::ShaderFlags::CombineShaderFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 40 · prototype

```
void hlsl::ShaderFlags::CombineShaderFlags(const ShaderFlags & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908729"></a>

## hlsl::ShaderFlags::ClearLocalFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 42 · prototype

```
void hlsl::ShaderFlags::ClearLocalFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908730"></a>

## hlsl::ShaderFlags::SetDisableOptimizations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 44 · function

```
void hlsl::ShaderFlags::SetDisableOptimizations(bool flag)
```

Выполняет присваивание m_bDisableOptimizations из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в m_bDisableOptimizations значение flag
```

<a id="sym-1908731"></a>

## hlsl::ShaderFlags::GetDisableOptimizations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 45 · function

```
bool hlsl::ShaderFlags::GetDisableOptimizations() const
```

AST · строки 45–45

```
45 Возвращает m_bDisableOptimizations
```

<a id="sym-1908732"></a>

## hlsl::ShaderFlags::SetDisableMathRefactoring

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 47 · function

```
void hlsl::ShaderFlags::SetDisableMathRefactoring(bool flag)
```

Выполняет присваивание m_bDisableMathRefactoring из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–49

```
48 Записывает в m_bDisableMathRefactoring значение flag
```

<a id="sym-1908733"></a>

## hlsl::ShaderFlags::GetDisableMathRefactoring

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 50 · function

```
bool hlsl::ShaderFlags::GetDisableMathRefactoring() const
```

AST · строки 50–50

```
50 Возвращает m_bDisableMathRefactoring
```

<a id="sym-1908734"></a>

## hlsl::ShaderFlags::SetEnableDoublePrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 52 · function

```
void hlsl::ShaderFlags::SetEnableDoublePrecision(bool flag)
```

Выполняет присваивание m_bEnableDoublePrecision из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в m_bEnableDoublePrecision значение flag
```

<a id="sym-1908735"></a>

## hlsl::ShaderFlags::GetEnableDoublePrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 53 · function

```
bool hlsl::ShaderFlags::GetEnableDoublePrecision() const
```

AST · строки 53–53

```
53 Возвращает m_bEnableDoublePrecision
```

<a id="sym-1908736"></a>

## hlsl::ShaderFlags::SetForceEarlyDepthStencil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 55 · function

```
void hlsl::ShaderFlags::SetForceEarlyDepthStencil(bool flag)
```

Выполняет присваивание m_bForceEarlyDepthStencil из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–57

```
56 Записывает в m_bForceEarlyDepthStencil значение flag
```

<a id="sym-1908737"></a>

## hlsl::ShaderFlags::GetForceEarlyDepthStencil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 58 · function

```
bool hlsl::ShaderFlags::GetForceEarlyDepthStencil() const
```

AST · строки 58–58

```
58 Возвращает m_bForceEarlyDepthStencil
```

<a id="sym-1908738"></a>

## hlsl::ShaderFlags::SetEnableRawAndStructuredBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 60 · function

```
void hlsl::ShaderFlags::SetEnableRawAndStructuredBuffers(bool flag)
```

Выполняет присваивание m_bEnableRawAndStructuredBuffers из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–62

```
61 Записывает в m_bEnableRawAndStructuredBuffers значение flag
```

<a id="sym-1908739"></a>

## hlsl::ShaderFlags::GetEnableRawAndStructuredBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 63 · function

```
bool hlsl::ShaderFlags::GetEnableRawAndStructuredBuffers() const
```

AST · строки 63–65

```
64 Возвращает m_bEnableRawAndStructuredBuffers
```

<a id="sym-1908740"></a>

## hlsl::ShaderFlags::SetLowPrecisionPresent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 67 · function

```
void hlsl::ShaderFlags::SetLowPrecisionPresent(bool flag)
```

Выполняет присваивание m_bLowPrecisionPresent из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в m_bLowPrecisionPresent значение flag
```

<a id="sym-1908741"></a>

## hlsl::ShaderFlags::GetLowPrecisionPresent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 68 · function

```
bool hlsl::ShaderFlags::GetLowPrecisionPresent() const
```

AST · строки 68–68

```
68 Возвращает m_bLowPrecisionPresent
```

<a id="sym-1908742"></a>

## hlsl::ShaderFlags::SetEnableDoubleExtensions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 70 · function

```
void hlsl::ShaderFlags::SetEnableDoubleExtensions(bool flag)
```

Выполняет присваивание m_bEnableDoubleExtensions из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–72

```
71 Записывает в m_bEnableDoubleExtensions значение flag
```

<a id="sym-1908743"></a>

## hlsl::ShaderFlags::GetEnableDoubleExtensions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 73 · function

```
bool hlsl::ShaderFlags::GetEnableDoubleExtensions() const
```

AST · строки 73–73

```
73 Возвращает m_bEnableDoubleExtensions
```

<a id="sym-1908744"></a>

## hlsl::ShaderFlags::SetEnableMSAD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 75 · function

```
void hlsl::ShaderFlags::SetEnableMSAD(bool flag)
```

Выполняет присваивание m_bEnableMSAD из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в m_bEnableMSAD значение flag
```

<a id="sym-1908745"></a>

## hlsl::ShaderFlags::GetEnableMSAD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 76 · function

```
bool hlsl::ShaderFlags::GetEnableMSAD() const
```

AST · строки 76–76

```
76 Возвращает m_bEnableMSAD
```

<a id="sym-1908746"></a>

## hlsl::ShaderFlags::SetAllResourcesBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 78 · function

```
void hlsl::ShaderFlags::SetAllResourcesBound(bool flag)
```

Выполняет присваивание m_bAllResourcesBound из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в m_bAllResourcesBound значение flag
```

<a id="sym-1908747"></a>

## hlsl::ShaderFlags::GetAllResourcesBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 79 · function

```
bool hlsl::ShaderFlags::GetAllResourcesBound() const
```

AST · строки 79–79

```
79 Возвращает m_bAllResourcesBound
```

<a id="sym-1908748"></a>

## hlsl::ShaderFlags::SetCSRawAndStructuredViaShader4X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 81 · function

```
void hlsl::ShaderFlags::SetCSRawAndStructuredViaShader4X(bool flag)
```

Выполняет присваивание m_bCSRawAndStructuredViaShader4X из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–83

```
82 Записывает в m_bCSRawAndStructuredViaShader4X значение flag
```

<a id="sym-1908749"></a>

## hlsl::ShaderFlags::GetCSRawAndStructuredViaShader4X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 84 · function

```
bool hlsl::ShaderFlags::GetCSRawAndStructuredViaShader4X() const
```

AST · строки 84–86

```
85 Возвращает m_bCSRawAndStructuredViaShader4X
```

<a id="sym-1908750"></a>

## hlsl::ShaderFlags::SetROVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 88 · function

```
void hlsl::ShaderFlags::SetROVs(bool flag)
```

Выполняет присваивание m_bROVS из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в m_bROVS значение flag
```

<a id="sym-1908751"></a>

## hlsl::ShaderFlags::GetROVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 89 · function

```
bool hlsl::ShaderFlags::GetROVs() const
```

AST · строки 89–89

```
89 Возвращает m_bROVS
```

<a id="sym-1908752"></a>

## hlsl::ShaderFlags::SetWaveOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 91 · function

```
void hlsl::ShaderFlags::SetWaveOps(bool flag)
```

Выполняет присваивание m_bWaveOps из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в m_bWaveOps значение flag
```

<a id="sym-1908753"></a>

## hlsl::ShaderFlags::GetWaveOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 92 · function

```
bool hlsl::ShaderFlags::GetWaveOps() const
```

AST · строки 92–92

```
92 Возвращает m_bWaveOps
```

<a id="sym-1908754"></a>

## hlsl::ShaderFlags::SetInt64Ops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 94 · function

```
void hlsl::ShaderFlags::SetInt64Ops(bool flag)
```

Выполняет присваивание m_bInt64Ops из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в m_bInt64Ops значение flag
```

<a id="sym-1908755"></a>

## hlsl::ShaderFlags::GetInt64Ops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 95 · function

```
bool hlsl::ShaderFlags::GetInt64Ops() const
```

AST · строки 95–95

```
95 Возвращает m_bInt64Ops
```

<a id="sym-1908756"></a>

## hlsl::ShaderFlags::SetTiledResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 97 · function

```
void hlsl::ShaderFlags::SetTiledResources(bool flag)
```

Выполняет присваивание m_bTiledResources из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в m_bTiledResources значение flag
```

<a id="sym-1908757"></a>

## hlsl::ShaderFlags::GetTiledResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 98 · function

```
bool hlsl::ShaderFlags::GetTiledResources() const
```

AST · строки 98–98

```
98 Возвращает m_bTiledResources
```

<a id="sym-1908758"></a>

## hlsl::ShaderFlags::SetStencilRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 100 · function

```
void hlsl::ShaderFlags::SetStencilRef(bool flag)
```

Выполняет присваивание m_bStencilRef из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в m_bStencilRef значение flag
```

<a id="sym-1908759"></a>

## hlsl::ShaderFlags::GetStencilRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 101 · function

```
bool hlsl::ShaderFlags::GetStencilRef() const
```

AST · строки 101–101

```
101 Возвращает m_bStencilRef
```

<a id="sym-1908760"></a>

## hlsl::ShaderFlags::SetInnerCoverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 103 · function

```
void hlsl::ShaderFlags::SetInnerCoverage(bool flag)
```

Выполняет присваивание m_bInnerCoverage из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в m_bInnerCoverage значение flag
```

<a id="sym-1908761"></a>

## hlsl::ShaderFlags::GetInnerCoverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 104 · function

```
bool hlsl::ShaderFlags::GetInnerCoverage() const
```

AST · строки 104–104

```
104 Возвращает m_bInnerCoverage
```

<a id="sym-1908762"></a>

## hlsl::ShaderFlags::SetViewportAndRTArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 106 · function

```
void hlsl::ShaderFlags::SetViewportAndRTArrayIndex(bool flag)
```

Выполняет присваивание m_bViewportAndRTArrayIndex из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–108

```
107 Записывает в m_bViewportAndRTArrayIndex значение flag
```

<a id="sym-1908763"></a>

## hlsl::ShaderFlags::GetViewportAndRTArrayIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 109 · function

```
bool hlsl::ShaderFlags::GetViewportAndRTArrayIndex() const
```

AST · строки 109–109

```
109 Возвращает m_bViewportAndRTArrayIndex
```

<a id="sym-1908764"></a>

## hlsl::ShaderFlags::SetUAVLoadAdditionalFormats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 111 · function

```
void hlsl::ShaderFlags::SetUAVLoadAdditionalFormats(bool flag)
```

Выполняет присваивание m_bUAVLoadAdditionalFormats из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–113

```
112 Записывает в m_bUAVLoadAdditionalFormats значение flag
```

<a id="sym-1908765"></a>

## hlsl::ShaderFlags::GetUAVLoadAdditionalFormats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 114 · function

```
bool hlsl::ShaderFlags::GetUAVLoadAdditionalFormats() const
```

AST · строки 114–116

```
115 Возвращает m_bUAVLoadAdditionalFormats
```

<a id="sym-1908766"></a>

## hlsl::ShaderFlags::SetLevel9ComparisonFiltering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 118 · function

```
void hlsl::ShaderFlags::SetLevel9ComparisonFiltering(bool flag)
```

Выполняет присваивание m_bLevel9ComparisonFiltering из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–120

```
119 Записывает в m_bLevel9ComparisonFiltering значение flag
```

<a id="sym-1908767"></a>

## hlsl::ShaderFlags::GetLevel9ComparisonFiltering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 121 · function

```
bool hlsl::ShaderFlags::GetLevel9ComparisonFiltering() const
```

AST · строки 121–123

```
122 Возвращает m_bLevel9ComparisonFiltering
```

<a id="sym-1908768"></a>

## hlsl::ShaderFlags::Set64UAVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 125 · function

```
void hlsl::ShaderFlags::Set64UAVs(bool flag)
```

Выполняет присваивание m_b64UAVs из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в m_b64UAVs значение flag
```

<a id="sym-1908769"></a>

## hlsl::ShaderFlags::Get64UAVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 126 · function

```
bool hlsl::ShaderFlags::Get64UAVs() const
```

AST · строки 126–126

```
126 Возвращает m_b64UAVs
```

<a id="sym-1908770"></a>

## hlsl::ShaderFlags::SetUAVsAtEveryStage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 128 · function

```
void hlsl::ShaderFlags::SetUAVsAtEveryStage(bool flag)
```

Выполняет присваивание m_UAVsAtEveryStage из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в m_UAVsAtEveryStage значение flag
```

<a id="sym-1908771"></a>

## hlsl::ShaderFlags::GetUAVsAtEveryStage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 129 · function

```
bool hlsl::ShaderFlags::GetUAVsAtEveryStage() const
```

AST · строки 129–129

```
129 Возвращает m_UAVsAtEveryStage
```

<a id="sym-1908772"></a>

## hlsl::ShaderFlags::SetViewID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 132 · function

```
void hlsl::ShaderFlags::SetViewID(bool flag)
```

Выполняет присваивание m_bViewID из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в m_bViewID значение flag
```

<a id="sym-1908773"></a>

## hlsl::ShaderFlags::GetViewID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 133 · function

```
bool hlsl::ShaderFlags::GetViewID() const
```

AST · строки 133–133

```
133 Возвращает m_bViewID
```

<a id="sym-1908774"></a>

## hlsl::ShaderFlags::SetBarycentrics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 135 · function

```
void hlsl::ShaderFlags::SetBarycentrics(bool flag)
```

Выполняет присваивание m_bBarycentrics из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в m_bBarycentrics значение flag
```

<a id="sym-1908775"></a>

## hlsl::ShaderFlags::GetBarycentrics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 136 · function

```
bool hlsl::ShaderFlags::GetBarycentrics() const
```

AST · строки 136–136

```
136 Возвращает m_bBarycentrics
```

<a id="sym-1908776"></a>

## hlsl::ShaderFlags::SetUseNativeLowPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 139 · function

```
void hlsl::ShaderFlags::SetUseNativeLowPrecision(bool flag)
```

Выполняет присваивание m_bUseNativeLowPrecision из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в m_bUseNativeLowPrecision значение flag
```

<a id="sym-1908777"></a>

## hlsl::ShaderFlags::GetUseNativeLowPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 140 · function

```
bool hlsl::ShaderFlags::GetUseNativeLowPrecision() const
```

AST · строки 140–140

```
140 Возвращает m_bUseNativeLowPrecision
```

<a id="sym-1908778"></a>

## hlsl::ShaderFlags::SetShadingRate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 143 · function

```
void hlsl::ShaderFlags::SetShadingRate(bool flag)
```

Выполняет присваивание m_bShadingRate из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в m_bShadingRate значение flag
```

<a id="sym-1908779"></a>

## hlsl::ShaderFlags::GetShadingRate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 144 · function

```
bool hlsl::ShaderFlags::GetShadingRate() const
```

AST · строки 144–144

```
144 Возвращает m_bShadingRate
```

<a id="sym-1908780"></a>

## hlsl::ShaderFlags::SetRaytracingTier1_1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 147 · function

```
void hlsl::ShaderFlags::SetRaytracingTier1_1(bool flag)
```

Выполняет присваивание m_bRaytracingTier1_1 из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в m_bRaytracingTier1_1 значение flag
```

<a id="sym-1908781"></a>

## hlsl::ShaderFlags::GetRaytracingTier1_1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 148 · function

```
bool hlsl::ShaderFlags::GetRaytracingTier1_1() const
```

AST · строки 148–148

```
148 Возвращает m_bRaytracingTier1_1
```

<a id="sym-1908782"></a>

## hlsl::ShaderFlags::SetSamplerFeedback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 150 · function

```
void hlsl::ShaderFlags::SetSamplerFeedback(bool flag)
```

Выполняет присваивание m_bSamplerFeedback из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в m_bSamplerFeedback значение flag
```

<a id="sym-1908783"></a>

## hlsl::ShaderFlags::GetSamplerFeedback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 151 · function

```
bool hlsl::ShaderFlags::GetSamplerFeedback() const
```

AST · строки 151–151

```
151 Возвращает m_bSamplerFeedback
```

<a id="sym-1908784"></a>

## hlsl::ShaderFlags::SetAtomicInt64OnTypedResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 154 · function

```
void hlsl::ShaderFlags::SetAtomicInt64OnTypedResource(bool flag)
```

Выполняет присваивание m_bAtomicInt64OnTypedResource из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–156

```
155 Записывает в m_bAtomicInt64OnTypedResource значение flag
```

<a id="sym-1908785"></a>

## hlsl::ShaderFlags::GetAtomicInt64OnTypedResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 157 · function

```
bool hlsl::ShaderFlags::GetAtomicInt64OnTypedResource() const
```

AST · строки 157–159

```
158 Возвращает m_bAtomicInt64OnTypedResource
```

<a id="sym-1908786"></a>

## hlsl::ShaderFlags::SetAtomicInt64OnGroupShared

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 161 · function

```
void hlsl::ShaderFlags::SetAtomicInt64OnGroupShared(bool flag)
```

Выполняет присваивание m_bAtomicInt64OnGroupShared из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–163

```
162 Записывает в m_bAtomicInt64OnGroupShared значение flag
```

<a id="sym-1908787"></a>

## hlsl::ShaderFlags::GetAtomicInt64OnGroupShared

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 164 · function

```
bool hlsl::ShaderFlags::GetAtomicInt64OnGroupShared() const
```

AST · строки 164–166

```
165 Возвращает m_bAtomicInt64OnGroupShared
```

<a id="sym-1908788"></a>

## hlsl::ShaderFlags::SetHasComputeDerivativeOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 169 · function

```
void hlsl::ShaderFlags::SetHasComputeDerivativeOps(bool flag)
```

Выполняет присваивание m_bHasComputeDerivativeOps из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–169

```
169 Записывает в m_bHasComputeDerivativeOps значение flag
```

<a id="sym-1908789"></a>

## hlsl::ShaderFlags::GetHasComputeDerivativeOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 170 · function

```
bool hlsl::ShaderFlags::GetHasComputeDerivativeOps() const
```

AST · строки 170–170

```
170 Возвращает m_bHasComputeDerivativeOps
```

<a id="sym-1908790"></a>

## hlsl::ShaderFlags::SetDerivativesInMeshAndAmpShaders

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 173 · function

```
void hlsl::ShaderFlags::SetDerivativesInMeshAndAmpShaders(bool flag)
```

Выполняет присваивание m_bDerivativesInMeshAndAmpShaders из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–175

```
174 Записывает в m_bDerivativesInMeshAndAmpShaders значение flag
```

<a id="sym-1908791"></a>

## hlsl::ShaderFlags::GetDerivativesInMeshAndAmpShaders

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 176 · function

```
bool hlsl::ShaderFlags::GetDerivativesInMeshAndAmpShaders() const
```

AST · строки 176–178

```
177 Возвращает m_bDerivativesInMeshAndAmpShaders
```

<a id="sym-1908792"></a>

## hlsl::ShaderFlags::SetAtomicInt64OnHeapResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 180 · function

```
void hlsl::ShaderFlags::SetAtomicInt64OnHeapResource(bool flag)
```

Выполняет присваивание m_bAtomicInt64OnHeapResource из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–182

```
181 Записывает в m_bAtomicInt64OnHeapResource значение flag
```

<a id="sym-1908793"></a>

## hlsl::ShaderFlags::GetAtomicInt64OnHeapResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 183 · function

```
bool hlsl::ShaderFlags::GetAtomicInt64OnHeapResource() const
```

AST · строки 183–185

```
184 Возвращает m_bAtomicInt64OnHeapResource
```

<a id="sym-1908794"></a>

## hlsl::ShaderFlags::SetResourceDescriptorHeapIndexing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 187 · function

```
void hlsl::ShaderFlags::SetResourceDescriptorHeapIndexing(bool flag)
```

Выполняет присваивание m_bResourceDescriptorHeapIndexing из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–189

```
188 Записывает в m_bResourceDescriptorHeapIndexing значение flag
```

<a id="sym-1908795"></a>

## hlsl::ShaderFlags::GetResourceDescriptorHeapIndexing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 190 · function

```
bool hlsl::ShaderFlags::GetResourceDescriptorHeapIndexing() const
```

AST · строки 190–192

```
191 Возвращает m_bResourceDescriptorHeapIndexing
```

<a id="sym-1908796"></a>

## hlsl::ShaderFlags::SetSamplerDescriptorHeapIndexing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 194 · function

```
void hlsl::ShaderFlags::SetSamplerDescriptorHeapIndexing(bool flag)
```

Выполняет присваивание m_bSamplerDescriptorHeapIndexing из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–196

```
195 Записывает в m_bSamplerDescriptorHeapIndexing значение flag
```

<a id="sym-1908797"></a>

## hlsl::ShaderFlags::GetSamplerDescriptorHeapIndexing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 197 · function

```
bool hlsl::ShaderFlags::GetSamplerDescriptorHeapIndexing() const
```

AST · строки 197–199

```
198 Возвращает m_bSamplerDescriptorHeapIndexing
```

<a id="sym-1908798"></a>

## hlsl::ShaderFlags::SetResMayNotAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 202 · function

```
void hlsl::ShaderFlags::SetResMayNotAlias(bool flag)
```

Выполняет присваивание m_bResMayNotAlias из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–202

```
202 Записывает в m_bResMayNotAlias значение flag
```

<a id="sym-1908799"></a>

## hlsl::ShaderFlags::GetResMayNotAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 203 · function

```
bool hlsl::ShaderFlags::GetResMayNotAlias() const
```

AST · строки 203–203

```
203 Возвращает m_bResMayNotAlias
```

<a id="sym-1908800"></a>

## hlsl::ShaderFlags::SetAdvancedTextureOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 205 · function

```
void hlsl::ShaderFlags::SetAdvancedTextureOps(bool flag)
```

Выполняет присваивание m_bAdvancedTextureOps из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–205

```
205 Записывает в m_bAdvancedTextureOps значение flag
```

<a id="sym-1908801"></a>

## hlsl::ShaderFlags::GetAdvancedTextureOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 206 · function

```
bool hlsl::ShaderFlags::GetAdvancedTextureOps() const
```

AST · строки 206–206

```
206 Возвращает m_bAdvancedTextureOps
```

<a id="sym-1908802"></a>

## hlsl::ShaderFlags::SetWriteableMSAATextures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 208 · function

```
void hlsl::ShaderFlags::SetWriteableMSAATextures(bool flag)
```

Выполняет присваивание m_bWriteableMSAATextures из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в m_bWriteableMSAATextures значение flag
```

<a id="sym-1908803"></a>

## hlsl::ShaderFlags::GetWriteableMSAATextures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 209 · function

```
bool hlsl::ShaderFlags::GetWriteableMSAATextures() const
```

AST · строки 209–209

```
209 Возвращает m_bWriteableMSAATextures
```

<a id="sym-1908804"></a>

## hlsl::ShaderFlags::SetSampleCmpGradientOrBias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 212 · function

```
void hlsl::ShaderFlags::SetSampleCmpGradientOrBias(bool flag)
```

Выполняет присваивание m_bSampleCmpGradientOrBias из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–214

```
213 Записывает в m_bSampleCmpGradientOrBias значение flag
```

<a id="sym-1908805"></a>

## hlsl::ShaderFlags::GetSampleCmpGradientOrBias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 215 · function

```
bool hlsl::ShaderFlags::GetSampleCmpGradientOrBias() const
```

AST · строки 215–215

```
215 Возвращает m_bSampleCmpGradientOrBias
```

<a id="sym-1908806"></a>

## hlsl::ShaderFlags::SetExtendedCommandInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 217 · function

```
void hlsl::ShaderFlags::SetExtendedCommandInfo(bool flag)
```

Выполняет присваивание m_bExtendedCommandInfo из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–217

```
217 Записывает в m_bExtendedCommandInfo значение flag
```

<a id="sym-1908807"></a>

## hlsl::ShaderFlags::GetExtendedCommandInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 218 · function

```
bool hlsl::ShaderFlags::GetExtendedCommandInfo() const
```

AST · строки 218–218

```
218 Возвращает m_bExtendedCommandInfo
```

<a id="sym-1908808"></a>

## hlsl::ShaderFlags::SetWaveMMA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 221 · function

```
void hlsl::ShaderFlags::SetWaveMMA(bool flag)
```

Выполняет присваивание m_bWaveMMA из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–221

```
221 Записывает в m_bWaveMMA значение flag
```

<a id="sym-1908809"></a>

## hlsl::ShaderFlags::GetWaveMMA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 222 · function

```
bool hlsl::ShaderFlags::GetWaveMMA() const
```

AST · строки 222–222

```
222 Возвращает m_bWaveMMA
```

<a id="sym-1908810"></a>

## hlsl::ShaderFlags::SetUsesDerivatives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 225 · function

```
void hlsl::ShaderFlags::SetUsesDerivatives(bool flag)
```

Выполняет присваивание m_bUsesDerivatives из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–225

```
225 Записывает в m_bUsesDerivatives значение flag
```

<a id="sym-1908811"></a>

## hlsl::ShaderFlags::GetUsesDerivatives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 226 · function

```
bool hlsl::ShaderFlags::GetUsesDerivatives() const
```

AST · строки 226–226

```
226 Возвращает m_bUsesDerivatives
```

<a id="sym-1908812"></a>

## hlsl::ShaderFlags::SetRequiresGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 228 · function

```
void hlsl::ShaderFlags::SetRequiresGroup(bool flag)
```

Выполняет присваивание m_bRequiresGroup из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–228

```
228 Записывает в m_bRequiresGroup значение flag
```

<a id="sym-1908813"></a>

## hlsl::ShaderFlags::GetRequiresGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderFlags.h, строка 229 · function

```
bool hlsl::ShaderFlags::GetRequiresGroup() const
```

AST · строки 229–229

```
229 Возвращает m_bRequiresGroup
```

<a id="sym-1908814"></a>

## hlsl::ShaderModel::IsPS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 40 · function

```
bool hlsl::ShaderModel::IsPS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Pixel.

AST · строки 40–40

```
40 Возвращает m_Kind == Kind::Pixel
```

<a id="sym-1908815"></a>

## hlsl::ShaderModel::IsVS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 41 · function

```
bool hlsl::ShaderModel::IsVS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Vertex.

AST · строки 41–41

```
41 Возвращает m_Kind == Kind::Vertex
```

<a id="sym-1908816"></a>

## hlsl::ShaderModel::IsGS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 42 · function

```
bool hlsl::ShaderModel::IsGS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Geometry.

AST · строки 42–42

```
42 Возвращает m_Kind == Kind::Geometry
```

<a id="sym-1908817"></a>

## hlsl::ShaderModel::IsHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 43 · function

```
bool hlsl::ShaderModel::IsHS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Hull.

AST · строки 43–43

```
43 Возвращает m_Kind == Kind::Hull
```

<a id="sym-1908818"></a>

## hlsl::ShaderModel::IsDS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 44 · function

```
bool hlsl::ShaderModel::IsDS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Domain.

AST · строки 44–44

```
44 Возвращает m_Kind == Kind::Domain
```

<a id="sym-1908819"></a>

## hlsl::ShaderModel::IsCS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 45 · function

```
bool hlsl::ShaderModel::IsCS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Compute.

AST · строки 45–45

```
45 Возвращает m_Kind == Kind::Compute
```

<a id="sym-1908820"></a>

## hlsl::ShaderModel::IsLib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 46 · function

```
bool hlsl::ShaderModel::IsLib() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Library.

AST · строки 46–46

```
46 Возвращает m_Kind == Kind::Library
```

<a id="sym-1908821"></a>

## hlsl::ShaderModel::IsMS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 47 · function

```
bool hlsl::ShaderModel::IsMS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Mesh.

AST · строки 47–47

```
47 Возвращает m_Kind == Kind::Mesh
```

<a id="sym-1908822"></a>

## hlsl::ShaderModel::IsAS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 48 · function

```
bool hlsl::ShaderModel::IsAS() const
```

Результат определяет оператор == для левого операнда m_Kind и правого операнда Kind::Amplification.

AST · строки 48–48

```
48 Возвращает m_Kind == Kind::Amplification
```

<a id="sym-1908823"></a>

## hlsl::ShaderModel::IsValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 49 · prototype

```
bool hlsl::ShaderModel::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908824"></a>

## hlsl::ShaderModel::IsValidForDxil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 50 · prototype

```
bool hlsl::ShaderModel::IsValidForDxil() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908825"></a>

## hlsl::ShaderModel::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 52 · function

```
Kind hlsl::ShaderModel::GetKind() const
```

AST · строки 52–52

```
52 Возвращает m_Kind
```

<a id="sym-1908826"></a>

## hlsl::ShaderModel::GetMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 53 · function

```
unsigned hlsl::ShaderModel::GetMajor() const
```

AST · строки 53–53

```
53 Возвращает m_Major
```

<a id="sym-1908827"></a>

## hlsl::ShaderModel::GetMinor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 54 · function

```
unsigned hlsl::ShaderModel::GetMinor() const
```

AST · строки 54–54

```
54 Возвращает m_Minor
```

<a id="sym-1908828"></a>

## hlsl::ShaderModel::GetDxilVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 55 · prototype

```
void hlsl::ShaderModel::GetDxilVersion(unsigned & DxilMajor,unsigned & DxilMinor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908829"></a>

## hlsl::ShaderModel::GetMinValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 56 · prototype

```
void hlsl::ShaderModel::GetMinValidatorVersion(unsigned & ValMajor,unsigned & ValMinor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908830"></a>

## hlsl::ShaderModel::IsSMAtLeast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 57 · function

```
bool hlsl::ShaderModel::IsSMAtLeast(unsigned Major,unsigned Minor) const
```

AST · строки 57–59

```
58 Возвращает m_Major > Major || (m_Major == Major && m_Minor >= Minor)
```

<a id="sym-1908831"></a>

## hlsl::ShaderModel::IsSM50Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 60 · function

```
bool hlsl::ShaderModel::IsSM50Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 5, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает IsSMAtLeast(5, 0)
```

<a id="sym-1908832"></a>

## hlsl::ShaderModel::IsSM51Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 61 · function

```
bool hlsl::ShaderModel::IsSM51Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 5, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает IsSMAtLeast(5, 1)
```

<a id="sym-1908833"></a>

## hlsl::ShaderModel::AllowDerivatives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 62 · prototype

```
bool hlsl::ShaderModel::AllowDerivatives(DXIL::ShaderKind sk) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908834"></a>

## hlsl::ShaderModel::IsSM60Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 68 · function

```
bool hlsl::ShaderModel::IsSM60Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает IsSMAtLeast(6, 0)
```

<a id="sym-1908835"></a>

## hlsl::ShaderModel::IsSM61Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 69 · function

```
bool hlsl::ShaderModel::IsSM61Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает IsSMAtLeast(6, 1)
```

<a id="sym-1908836"></a>

## hlsl::ShaderModel::IsSM62Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 70 · function

```
bool hlsl::ShaderModel::IsSM62Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает IsSMAtLeast(6, 2)
```

<a id="sym-1908837"></a>

## hlsl::ShaderModel::IsSM63Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 71 · function

```
bool hlsl::ShaderModel::IsSM63Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает IsSMAtLeast(6, 3)
```

<a id="sym-1908838"></a>

## hlsl::ShaderModel::IsSM64Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 72 · function

```
bool hlsl::ShaderModel::IsSM64Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает IsSMAtLeast(6, 4)
```

<a id="sym-1908839"></a>

## hlsl::ShaderModel::IsSM65Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 73 · function

```
bool hlsl::ShaderModel::IsSM65Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает IsSMAtLeast(6, 5)
```

<a id="sym-1908840"></a>

## hlsl::ShaderModel::IsSM66Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 74 · function

```
bool hlsl::ShaderModel::IsSM66Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает IsSMAtLeast(6, 6)
```

<a id="sym-1908841"></a>

## hlsl::ShaderModel::IsSM67Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 75 · function

```
bool hlsl::ShaderModel::IsSM67Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает IsSMAtLeast(6, 7)
```

<a id="sym-1908842"></a>

## hlsl::ShaderModel::IsSM68Plus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 76 · function

```
bool hlsl::ShaderModel::IsSM68Plus() const
```

Возвращает результат IsSMAtLeast с аргументами 6, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает IsSMAtLeast(6, 8)
```

<a id="sym-1908843"></a>

## hlsl::ShaderModel::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 78 · function

```
const char * hlsl::ShaderModel::GetName() const
```

AST · строки 78–78

```
78 Возвращает m_pszName
```

<a id="sym-1908844"></a>

## hlsl::ShaderModel::GetKindName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 79 · prototype

```
const char * hlsl::ShaderModel::GetKindName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908845"></a>

## hlsl::ShaderModel::GetDefaultPackingStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 81 · function

```
DXIL::PackingStrategy hlsl::ShaderModel::GetDefaultPackingStrategy() const
```

AST · строки 81–83

```
82 Возвращает DXIL::PackingStrategy::PrefixStable
```

<a id="sym-1908846"></a>

## hlsl::ShaderModel::Get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 85 · prototype

```
const ShaderModel * hlsl::ShaderModel::Get(Kind Kind,unsigned Major,unsigned Minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908847"></a>

## hlsl::ShaderModel::GetByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 86 · prototype

```
const ShaderModel * hlsl::ShaderModel::GetByName(llvm::StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908848"></a>

## hlsl::ShaderModel::GetKindName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 87 · prototype

```
const char * hlsl::ShaderModel::GetKindName(Kind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908849"></a>

## hlsl::ShaderModel::KindFromFullName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 88 · prototype

```
DXIL::ShaderKind hlsl::ShaderModel::KindFromFullName(llvm::StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908850"></a>

## hlsl::ShaderModel::FullNameFromKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 89 · prototype

```
const llvm::StringRef hlsl::ShaderModel::FullNameFromKind(DXIL::ShaderKind sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908851"></a>

## hlsl::ShaderModel::GetNodeLaunchTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 90 · prototype

```
const char * hlsl::ShaderModel::GetNodeLaunchTypeName(DXIL::NodeLaunchType launchTy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908852"></a>

## hlsl::ShaderModel::NodeLaunchTypeFromName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 91 · prototype

```
DXIL::NodeLaunchType hlsl::ShaderModel::NodeLaunchTypeFromName(llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908853"></a>

## hlsl::ShaderModel::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 93 · prototype

```
bool hlsl::ShaderModel::operator ==(const ShaderModel & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908854"></a>

## hlsl::ShaderModel::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 94 · function

```
bool hlsl::ShaderModel::operator !=(const ShaderModel & other) const
```

AST · строки 94–94

```
94 Возвращает !(*this == other)
```

<a id="sym-1908855"></a>

## hlsl::ShaderModel::ShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 106 · prototype

```
hlsl::ShaderModel::ShaderModel()
```

Явное объявление · строки 106–106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1908856"></a>

## hlsl::ShaderModel::ShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 107 · prototype

```
hlsl::ShaderModel::ShaderModel(Kind Kind,unsigned Major,unsigned Minor,const char * pszName,unsigned m_NumInputRegs,unsigned m_NumOutputRegs,bool m_bUAVs,bool m_bTypedUavs,unsigned m_UAVRegsLim)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908857"></a>

## hlsl::ShaderModel::GetInvalid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilShaderModel.h, строка 116 · prototype

```
const ShaderModel * hlsl::ShaderModel::GetInvalid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908858"></a>

## hlsl::VersionedSemanticInterpretation::VersionedSemanticInterpretation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 19 · function

```
hlsl::VersionedSemanticInterpretation::VersionedSemanticInterpretation(DXIL::SemanticInterpretationKind k,unsigned MajorVersion=0,unsigned MinorVersion=0)
```

AST · строки 19–23

```
22 Инициализирует — : Kind(k), Major((unsigned short)MajorVersion), Minor((unsigned short)MinorVersion)
23 Пустое тело функции.
```

<a id="sym-1908859"></a>

## hlsl::SigPoint::SigPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 35 · prototype

```
hlsl::SigPoint::SigPoint(DXIL::SigPointKind spk,const char * name,DXIL::SigPointKind rspk,DXIL::ShaderKind shk,DXIL::SignatureKind sigk,DXIL::PackingKind pk)
```

[Разбор связанной реализации](symbols-1909.md#sym-1908875)

<a id="sym-1908860"></a>

## hlsl::SigPoint::IsInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 39 · function

```
bool hlsl::SigPoint::IsInput() const
```

Результат определяет оператор == для левого операнда m_SignatureKind и правого операнда DXIL::SignatureKind::Input.

AST · строки 39–39

```
39 Возвращает m_SignatureKind == DXIL::SignatureKind::Input
```

<a id="sym-1908861"></a>

## hlsl::SigPoint::IsOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 40 · function

```
bool hlsl::SigPoint::IsOutput() const
```

Результат определяет оператор == для левого операнда m_SignatureKind и правого операнда DXIL::SignatureKind::Output.

AST · строки 40–42

```
41 Возвращает m_SignatureKind == DXIL::SignatureKind::Output
```

<a id="sym-1908862"></a>

## hlsl::SigPoint::IsPatchConstOrPrim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 43 · function

```
bool hlsl::SigPoint::IsPatchConstOrPrim() const
```

Результат определяет оператор == для левого операнда m_SignatureKind и правого операнда DXIL::SignatureKind::PatchConstOrPrim.

AST · строки 43–45

```
44 Возвращает m_SignatureKind == DXIL::SignatureKind::PatchConstOrPrim
```

<a id="sym-1908863"></a>

## hlsl::SigPoint::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 47 · function

```
Kind hlsl::SigPoint::GetKind() const
```

AST · строки 47–47

```
47 Возвращает m_Kind
```

<a id="sym-1908864"></a>

## hlsl::SigPoint::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 48 · function

```
const char * hlsl::SigPoint::GetName() const
```

AST · строки 48–48

```
48 Возвращает m_pszName
```

<a id="sym-1908865"></a>

## hlsl::SigPoint::GetShaderKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 49 · function

```
DXIL::ShaderKind hlsl::SigPoint::GetShaderKind() const
```

AST · строки 49–49

```
49 Возвращает m_ShaderKind
```

<a id="sym-1908866"></a>

## hlsl::SigPoint::GetRelatedKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 50 · function

```
Kind hlsl::SigPoint::GetRelatedKind() const
```

AST · строки 50–50

```
50 Возвращает m_RelatedKind
```

<a id="sym-1908867"></a>

## hlsl::SigPoint::GetSignatureKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 51 · function

```
DXIL::SignatureKind hlsl::SigPoint::GetSignatureKind() const
```

AST · строки 51–51

```
51 Возвращает m_SignatureKind
```

<a id="sym-1908868"></a>

## hlsl::SigPoint::GetSignatureKindWithFallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 52 · prototype

```
DXIL::SignatureKind hlsl::SigPoint::GetSignatureKindWithFallback() const
```

[Разбор связанной реализации](symbols-1909.md#sym-1908876)

<a id="sym-1908869"></a>

## hlsl::SigPoint::GetPackingKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 53 · function

```
DXIL::PackingKind hlsl::SigPoint::GetPackingKind() const
```

AST · строки 53–53

```
53 Возвращает m_PackingKind
```

<a id="sym-1908870"></a>

## hlsl::SigPoint::NeedsInterpMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 54 · function

```
bool hlsl::SigPoint::NeedsInterpMode() const
```

Результат определяет оператор == для левого операнда m_PackingKind и правого операнда DXIL::PackingKind::Vertex.

AST · строки 54–56

```
55 Возвращает m_PackingKind == DXIL::PackingKind::Vertex
```

<a id="sym-1908871"></a>

## hlsl::SigPoint::GetSigPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 58 · prototype

```
const SigPoint * hlsl::SigPoint::GetSigPoint(Kind K)
```

[Разбор связанной реализации](symbols-1909.md#sym-1908879)

<a id="sym-1908872"></a>

## hlsl::SigPoint::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 65 · prototype

```
DXIL::SigPointKind hlsl::SigPoint::GetKind(DXIL::ShaderKind shaderKind,DXIL::SignatureKind sigKind,bool isPatchConstantFunction,bool isSpecialInput)
```

[Разбор связанной реализации](symbols-1909.md#sym-1908880)

Комментарий исходника

```
isSpecialInput selects a signature point outside the normal
input/output/patch constant signatures. These are used for a few system
values that should not be included as part of the regular input structure
because they do not have the same dimensionality as other inputs, such as
SV_PrimitiveID for Geometry, Hull, and Patch Constant Functions.
```

<a id="sym-1908873"></a>

## hlsl::SigPoint::GetInterpretation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 73 · prototype

```
DXIL::SemanticInterpretationKind hlsl::SigPoint::GetInterpretation(DXIL::SemanticKind SK,Kind K,unsigned MajorVersion,unsigned MinorVersion)
```

[Разбор связанной реализации](symbols-1909.md#sym-1908877)

<a id="sym-1908874"></a>

## hlsl::SigPoint::RecoverKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.h, строка 77 · prototype

```
Kind hlsl::SigPoint::RecoverKind(DXIL::SemanticKind SK,Kind K)
```

[Разбор связанной реализации](symbols-1909.md#sym-1908878)

Комментарий исходника

```
For Shadow elements, recover original SigPointKind
```

<a id="sym-1908875"></a>

## hlsl::SigPoint::SigPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.inl, строка 189 · function

```
hlsl::SigPoint::SigPoint(DXIL::SigPointKind spk,const char * name,DXIL::SigPointKind rspk,DXIL::ShaderKind shk,DXIL::SignatureKind sigk,DXIL::PackingKind pk)
```

AST · строки 189–193

```
192 Инициализирует — : m_Kind(spk), m_RelatedKind(rspk), m_ShaderKind(shk), m_SignatureKind(sigk), m_pszName(name), m_PackingKind(pk)
193 Пустое тело функции.
```

<a id="sym-1908876"></a>

## hlsl::SigPoint::GetSignatureKindWithFallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.inl, строка 195 · function

```
DXIL::SignatureKind hlsl::SigPoint::GetSignatureKindWithFallback() const
```

AST · строки 195–203

```
196 Объявляет — DXIL::SignatureKind sigKind = GetSignatureKind();
197 Если (sigKind == DXIL::SignatureKind::Invalid)
198   Объявляет — DXIL::SigPointKind RK = GetRelatedKind();
199   Если (RK != DXIL::SigPointKind::Invalid)
200     Записывает в sigKind значение SigPoint::GetSigPoint(RK)->GetSignatureKind()
202 Возвращает sigKind
```

<a id="sym-1908877"></a>

## hlsl::SigPoint::GetInterpretation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.inl, строка 206 · function

```
DXIL::SemanticInterpretationKind hlsl::SigPoint::GetInterpretation(DXIL::SemanticKind SK,Kind K,unsigned MajorVersion,unsigned MinorVersion)
```

AST · строки 206–219

```
208 Если (SK < DXIL::SemanticKind::Invalid && K < Kind::Invalid)
209   Объявляет — const VersionedSemanticInterpretation &VSI = ms_SemanticInterpretationTable[(unsigned)SK][(unsigned)K];
211   Если (VSI.Kind != DXIL::SemanticInterpretationKind::NA)
212     Если (MajorVersion > (unsigned)VSI.Major || (MajorVersion == (unsigned)VSI.Major && MinorVersion >= (unsigned)VSI.Minor))
215       Возвращает VSI.Kind
218 Возвращает DXIL::SemanticInterpretationKind::NA
```

<a id="sym-1908878"></a>

## hlsl::SigPoint::RecoverKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.inl, строка 221 · function

```
SigPoint::Kind hlsl::SigPoint::RecoverKind(DXIL::SemanticKind SK,Kind K)
```

AST · строки 221–225

```
222 Если (SK == DXIL::SemanticKind::PrimitiveID && K == Kind::GSVIn)
223   Возвращает Kind::GSIn
224 Возвращает K
```

<a id="sym-1908879"></a>

## hlsl::SigPoint::GetSigPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.inl, строка 230 · function

```
const SigPoint * hlsl::SigPoint::GetSigPoint(Kind K)
```

AST · строки 230–234

```
231 Возвращает ((unsigned)K < kNumSigPointRecords) ? &ms_SigPoints[(unsigned)K] : &ms_SigPoints[(unsigned)Kind::Invalid]
```

<a id="sym-1908880"></a>

## hlsl::SigPoint::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSigPoint.inl, строка 236 · function

```
DXIL::SigPointKind hlsl::SigPoint::GetKind(DXIL::ShaderKind shaderKind,DXIL::SignatureKind sigKind,bool isPatchConstantFunction,bool isSpecialInput)
```

AST · строки 236–344

```
240 Если (isSpecialInput)
241   Выбор ветви — switch (shaderKind)
242     Ветка DXIL::ShaderKind::Hull
243       Если (sigKind == DXIL::SignatureKind::Input)
244         Возвращает isPatchConstantFunction ? DXIL::SigPointKind::PCIn : DXIL::SigPointKind::HSIn
246       Выходит из ближайшего цикла или switch — break;
247     Ветка DXIL::ShaderKind::Geometry
248       Если (sigKind == DXIL::SignatureKind::Input)
249         Возвращает DXIL::SigPointKind::GSIn
250       Выходит из ближайшего цикла или switch — break;
251     Ветка default
252       Выходит из ближайшего цикла или switch — break;
256 Выбор ветви — switch (shaderKind)
257   Ветка DXIL::ShaderKind::Vertex
258     Выбор ветви — switch (sigKind)
259       Ветка DXIL::SignatureKind::Input
260         Возвращает DXIL::SigPointKind::VSIn
261       Ветка DXIL::SignatureKind::Output
262         Возвращает DXIL::SigPointKind::VSOut
263       Ветка default
264         Выходит из ближайшего цикла или switch — break;
266     Выходит из ближайшего цикла или switch — break;
267   Ветка DXIL::ShaderKind::Hull
268     Выбор ветви — switch (sigKind)
269       Ветка DXIL::SignatureKind::Input
270         Возвращает DXIL::SigPointKind::HSCPIn
271       Ветка DXIL::SignatureKind::Output
272         Возвращает DXIL::SigPointKind::HSCPOut
273       Ветка DXIL::SignatureKind::PatchConstOrPrim
274         Возвращает DXIL::SigPointKind::PCOut
275       Ветка default
276         Выходит из ближайшего цикла или switch — break;
278     Выходит из ближайшего цикла или switch — break;
279   Ветка DXIL::ShaderKind::Domain
280     Выбор ветви — switch (sigKind)
281       Ветка DXIL::SignatureKind::Input
282         Возвращает DXIL::SigPointKind::DSCPIn
283       Ветка DXIL::SignatureKind::Output
284         Возвращает DXIL::SigPointKind::DSOut
285       Ветка DXIL::SignatureKind::PatchConstOrPrim
286         Возвращает DXIL::SigPointKind::DSIn
287       Ветка default
288         Выходит из ближайшего цикла или switch — break;
290     Выходит из ближайшего цикла или switch — break;
291   Ветка DXIL::ShaderKind::Geometry
292     Выбор ветви — switch (sigKind)
293       Ветка DXIL::SignatureKind::Input
294         Возвращает DXIL::SigPointKind::GSVIn
295       Ветка DXIL::SignatureKind::Output
296         Возвращает DXIL::SigPointKind::GSOut
297       Ветка default
298         Выходит из ближайшего цикла или switch — break;
300     Выходит из ближайшего цикла или switch — break;
301   Ветка DXIL::ShaderKind::Pixel
302     Выбор ветви — switch (sigKind)
303       Ветка DXIL::SignatureKind::Input
304         Возвращает DXIL::SigPointKind::PSIn
305       Ветка DXIL::SignatureKind::Output
306         Возвращает DXIL::SigPointKind::PSOut
307       Ветка default
308         Выходит из ближайшего цикла или switch — break;
310     Выходит из ближайшего цикла или switch — break;
311   Ветка DXIL::ShaderKind::Compute
312     Выбор ветви — switch (sigKind)
313       Ветка DXIL::SignatureKind::Input
314         Возвращает DXIL::SigPointKind::CSIn
315       Ветка default
316         Выходит из ближайшего цикла или switch — break;
318     Выходит из ближайшего цикла или switch — break;
319   Ветка DXIL::ShaderKind::Mesh
320     Выбор ветви — switch (sigKind)
321       Ветка DXIL::SignatureKind::Input
322         Возвращает DXIL::SigPointKind::MSIn
323       Ветка DXIL::SignatureKind::Output
324         Возвращает DXIL::SigPointKind::MSOut
325       Ветка DXIL::SignatureKind::PatchConstOrPrim
326         Возвращает DXIL::SigPointKind::MSPOut
327       Ветка default
328         Выходит из ближайшего цикла или switch — break;
330     Выходит из ближайшего цикла или switch — break;
331   Ветка DXIL::ShaderKind::Amplification
332     Выбор ветви — switch (sigKind)
333       Ветка DXIL::SignatureKind::Input
334         Возвращает DXIL::SigPointKind::ASIn
335       Ветка default
336         Выходит из ближайшего цикла или switch — break;
338     Выходит из ближайшего цикла или switch — break;
339   Ветка default
340     Выходит из ближайшего цикла или switch — break;
343 Возвращает DXIL::SigPointKind::Invalid
```

<a id="sym-1908881"></a>

## hlsl::DxilSignature::DxilSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 26 · prototype

```
hlsl::DxilSignature::DxilSignature(DXIL::ShaderKind shaderKind,DXIL::SignatureKind sigKind,bool useMinPrecision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908882"></a>

## hlsl::DxilSignature::DxilSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 28 · prototype

```
hlsl::DxilSignature::DxilSignature(DXIL::SigPointKind sigPointKind,bool useMinPrecision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908883"></a>

## hlsl::DxilSignature::DxilSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 29 · prototype

```
hlsl::DxilSignature::DxilSignature(const DxilSignature & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908884"></a>

## hlsl::DxilSignature::~DxilSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 30 · prototype

```
hlsl::DxilSignature::~DxilSignature()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908885"></a>

## hlsl::DxilSignature::IsInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 32 · prototype

```
bool hlsl::DxilSignature::IsInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908886"></a>

## hlsl::DxilSignature::IsOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 33 · prototype

```
bool hlsl::DxilSignature::IsOutput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908887"></a>

## hlsl::DxilSignature::CreateElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 35 · prototype

```
std::unique_ptr<DxilSignatureElement> hlsl::DxilSignature::CreateElement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908888"></a>

## hlsl::DxilSignature::AppendElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 37 · prototype

```
unsigned hlsl::DxilSignature::AppendElement(std::unique_ptr<DxilSignatureElement> pSE,bool bSetID=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908889"></a>

## hlsl::DxilSignature::GetElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 40 · prototype

```
DxilSignatureElement & hlsl::DxilSignature::GetElement(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908890"></a>

## hlsl::DxilSignature::GetElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 41 · prototype

```
const DxilSignatureElement & hlsl::DxilSignature::GetElement(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908891"></a>

## hlsl::DxilSignature::GetElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 42 · prototype

```
const std::vector<std::unique_ptr<DxilSignatureElement>> & hlsl::DxilSignature::GetElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908892"></a>

## hlsl::DxilSignature::IsFullyAllocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 46 · prototype

```
bool hlsl::DxilSignature::IsFullyAllocated() const
```

Комментарий исходника

```
Returns true if all signature elements that should be allocated are
allocated
```

<a id="sym-1908893"></a>

## hlsl::DxilSignature::NumVectorsUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 49 · prototype

```
unsigned hlsl::DxilSignature::NumVectorsUsed(unsigned streamIndex=0) const
```

Комментарий исходника

```
Returns the number of allocated vectors used to contain signature
```

<a id="sym-1908894"></a>

## hlsl::DxilSignature::UseMinPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 51 · function

```
bool hlsl::DxilSignature::UseMinPrecision() const
```

AST · строки 51–51

```
51 Возвращает m_UseMinPrecision
```

<a id="sym-1908895"></a>

## hlsl::DxilSignature::GetSigPointKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 53 · function

```
DXIL::SigPointKind hlsl::DxilSignature::GetSigPointKind() const
```

AST · строки 53–53

```
53 Возвращает m_sigPointKind
```

<a id="sym-1908896"></a>

## hlsl::DxilSignature::ShouldBeAllocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 55 · prototype

```
bool hlsl::DxilSignature::ShouldBeAllocated(DXIL::SemanticInterpretationKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908897"></a>

## hlsl::DxilSignature::GetRowCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 57 · prototype

```
unsigned hlsl::DxilSignature::GetRowCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908898"></a>

## hlsl::DxilEntrySignature::DxilEntrySignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 66 · function

```
hlsl::DxilEntrySignature::DxilEntrySignature(DXIL::ShaderKind shaderKind,bool useMinPrecision)
```

AST · строки 66–72

```
67 Инициализирует — : InputSignature(shaderKind, DxilSignature::Kind::Input, useMinPrecision), OutputSignature(shaderKind, DxilSignature::Kind::Output, useMinPrecision), PatchConstOrPrimSignature(shaderKind, DxilSignature::Kind::PatchConstOrPrim, useMinPrecision)
72 Пустое тело функции.
```

<a id="sym-1908899"></a>

## hlsl::DxilEntrySignature::DxilEntrySignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignature.h, строка 73 · prototype

```
hlsl::DxilEntrySignature::DxilEntrySignature(const DxilEntrySignature & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908900"></a>

## hlsl::DxilSignatureElement::DxilSignatureElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 35 · prototype

```
hlsl::DxilSignatureElement::DxilSignatureElement(Kind K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908901"></a>

## hlsl::DxilSignatureElement::~DxilSignatureElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 36 · prototype

```
hlsl::DxilSignatureElement::~DxilSignatureElement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908902"></a>

## hlsl::DxilSignatureElement::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 38 · prototype

```
void hlsl::DxilSignatureElement::Initialize(llvm::StringRef Name,const CompType & ElementType,const InterpolationMode & InterpMode,unsigned Rows,unsigned Cols,int StartRow=Semantic::kUndefinedRow,int StartCol=Semantic::kUndefinedCol,unsigned ID=kUndefinedID,const std::vector<unsigned> & IndexVector=std::vector<unsigned> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1908903"></a>

## hlsl::DxilSignatureElement::GetID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 45 · prototype

```
unsigned hlsl::DxilSignatureElement::GetID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908904"></a>

## hlsl::DxilSignatureElement::SetID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 46 · prototype

```
void hlsl::DxilSignatureElement::SetID(unsigned ID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908905"></a>

## hlsl::DxilSignatureElement::GetShaderKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 48 · prototype

```
DXIL::ShaderKind hlsl::DxilSignatureElement::GetShaderKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908906"></a>

## hlsl::DxilSignatureElement::GetSigPointKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 50 · prototype

```
DXIL::SigPointKind hlsl::DxilSignatureElement::GetSigPointKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908907"></a>

## hlsl::DxilSignatureElement::SetSigPointKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 51 · prototype

```
void hlsl::DxilSignatureElement::SetSigPointKind(DXIL::SigPointKind K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908908"></a>

## hlsl::DxilSignatureElement::IsInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 53 · prototype

```
bool hlsl::DxilSignatureElement::IsInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908909"></a>

## hlsl::DxilSignatureElement::IsOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 54 · prototype

```
bool hlsl::DxilSignatureElement::IsOutput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908910"></a>

## hlsl::DxilSignatureElement::IsPatchConstOrPrim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 55 · prototype

```
bool hlsl::DxilSignatureElement::IsPatchConstOrPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908911"></a>

## hlsl::DxilSignatureElement::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 56 · prototype

```
const char * hlsl::DxilSignatureElement::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908912"></a>

## hlsl::DxilSignatureElement::GetRows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 57 · prototype

```
unsigned hlsl::DxilSignatureElement::GetRows() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908913"></a>

## hlsl::DxilSignatureElement::SetRows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 58 · prototype

```
void hlsl::DxilSignatureElement::SetRows(unsigned Rows)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908914"></a>

## hlsl::DxilSignatureElement::GetCols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 59 · prototype

```
unsigned hlsl::DxilSignatureElement::GetCols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908915"></a>

## hlsl::DxilSignatureElement::SetCols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 60 · prototype

```
void hlsl::DxilSignatureElement::SetCols(unsigned Cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908916"></a>

## hlsl::DxilSignatureElement::GetInterpolationMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 61 · prototype

```
const InterpolationMode * hlsl::DxilSignatureElement::GetInterpolationMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908917"></a>

## hlsl::DxilSignatureElement::GetCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 62 · prototype

```
CompType hlsl::DxilSignatureElement::GetCompType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908918"></a>

## hlsl::DxilSignatureElement::GetOutputStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 63 · prototype

```
unsigned hlsl::DxilSignatureElement::GetOutputStream() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908919"></a>

## hlsl::DxilSignatureElement::SetOutputStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 64 · prototype

```
void hlsl::DxilSignatureElement::SetOutputStream(unsigned Stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908920"></a>

## hlsl::DxilSignatureElement::GetSemantic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 67 · prototype

```
const Semantic * hlsl::DxilSignatureElement::GetSemantic() const
```

Комментарий исходника

```
Semantic properties.
```

<a id="sym-1908921"></a>

## hlsl::DxilSignatureElement::SetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 68 · prototype

```
void hlsl::DxilSignatureElement::SetKind(Semantic::Kind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908922"></a>

## hlsl::DxilSignatureElement::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 69 · prototype

```
Semantic::Kind hlsl::DxilSignatureElement::GetKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908923"></a>

## hlsl::DxilSignatureElement::IsArbitrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 70 · prototype

```
bool hlsl::DxilSignatureElement::IsArbitrary() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908924"></a>

## hlsl::DxilSignatureElement::IsDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 71 · prototype

```
bool hlsl::DxilSignatureElement::IsDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908925"></a>

## hlsl::DxilSignatureElement::IsDepthLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 72 · prototype

```
bool hlsl::DxilSignatureElement::IsDepthLE() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908926"></a>

## hlsl::DxilSignatureElement::IsDepthGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 73 · prototype

```
bool hlsl::DxilSignatureElement::IsDepthGE() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908927"></a>

## hlsl::DxilSignatureElement::IsAnyDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 74 · prototype

```
bool hlsl::DxilSignatureElement::IsAnyDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908928"></a>

## hlsl::DxilSignatureElement::GetInterpretation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 75 · prototype

```
DXIL::SemanticInterpretationKind hlsl::DxilSignatureElement::GetInterpretation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908929"></a>

## hlsl::DxilSignatureElement::GetSemanticName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 77 · prototype

```
llvm::StringRef hlsl::DxilSignatureElement::GetSemanticName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908930"></a>

## hlsl::DxilSignatureElement::GetSemanticStartIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 78 · prototype

```
unsigned hlsl::DxilSignatureElement::GetSemanticStartIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908931"></a>

## hlsl::DxilSignatureElement::GetStartRow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 81 · prototype

```
int hlsl::DxilSignatureElement::GetStartRow() const
```

Комментарий исходника

```
Low-level properties.
```

<a id="sym-1908932"></a>

## hlsl::DxilSignatureElement::SetStartRow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 82 · prototype

```
void hlsl::DxilSignatureElement::SetStartRow(int StartRow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908933"></a>

## hlsl::DxilSignatureElement::GetStartCol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 83 · prototype

```
int hlsl::DxilSignatureElement::GetStartCol() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908934"></a>

## hlsl::DxilSignatureElement::SetStartCol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 84 · prototype

```
void hlsl::DxilSignatureElement::SetStartCol(int Component)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908935"></a>

## hlsl::DxilSignatureElement::GetSemanticIndexVec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 85 · prototype

```
const std::vector<unsigned> & hlsl::DxilSignatureElement::GetSemanticIndexVec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908936"></a>

## hlsl::DxilSignatureElement::SetSemanticIndexVec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 86 · prototype

```
void hlsl::DxilSignatureElement::SetSemanticIndexVec(const std::vector<unsigned> & Vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908937"></a>

## hlsl::DxilSignatureElement::AppendSemanticIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 87 · prototype

```
void hlsl::DxilSignatureElement::AppendSemanticIndex(unsigned SemIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908938"></a>

## hlsl::DxilSignatureElement::SetCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 88 · prototype

```
void hlsl::DxilSignatureElement::SetCompType(CompType CT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908939"></a>

## hlsl::DxilSignatureElement::GetColsAsMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 89 · prototype

```
uint8_t hlsl::DxilSignatureElement::GetColsAsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908940"></a>

## hlsl::DxilSignatureElement::IsAllocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 90 · prototype

```
bool hlsl::DxilSignatureElement::IsAllocated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908941"></a>

## hlsl::DxilSignatureElement::GetDynIdxCompMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 91 · prototype

```
unsigned hlsl::DxilSignatureElement::GetDynIdxCompMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908942"></a>

## hlsl::DxilSignatureElement::SetDynIdxCompMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 92 · prototype

```
void hlsl::DxilSignatureElement::SetDynIdxCompMask(unsigned DynIdxCompMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908943"></a>

## hlsl::DxilSignatureElement::GetUsageMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 94 · prototype

```
uint8_t hlsl::DxilSignatureElement::GetUsageMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908944"></a>

## hlsl::DxilSignatureElement::SetUsageMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSignatureElement.h, строка 95 · prototype

```
void hlsl::DxilSignatureElement::SetUsageMask(unsigned UsageMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908945"></a>

## hlsl::DxilSubobject::DxilSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 34 · prototype

```
hlsl::DxilSubobject::DxilSubobject()
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1908946"></a>

## hlsl::DxilSubobject::DxilSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 35 · prototype

```
hlsl::DxilSubobject::DxilSubobject(const DxilSubobject & other)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1908947"></a>

## hlsl::DxilSubobject::DxilSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 36 · prototype

```
hlsl::DxilSubobject::DxilSubobject(DxilSubobject && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908948"></a>

## hlsl::DxilSubobject::~DxilSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 37 · prototype

```
hlsl::DxilSubobject::~DxilSubobject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908949"></a>

## hlsl::DxilSubobject::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 39 · prototype

```
DxilSubobject & hlsl::DxilSubobject::operator =(const DxilSubobject & other)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1908950"></a>

## hlsl::DxilSubobject::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 41 · function

```
Kind hlsl::DxilSubobject::GetKind() const
```

AST · строки 41–41

```
41 Возвращает m_Kind
```

<a id="sym-1908951"></a>

## hlsl::DxilSubobject::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 42 · function

```
llvm::StringRef hlsl::DxilSubobject::GetName() const
```

AST · строки 42–42

```
42 Возвращает m_Name
```

<a id="sym-1908952"></a>

## hlsl::DxilSubobject::GetStateObjectConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 47 · prototype

```
bool hlsl::DxilSubobject::GetStateObjectConfig(uint32_t & Flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908953"></a>

## hlsl::DxilSubobject::GetRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 48 · prototype

```
bool hlsl::DxilSubobject::GetRootSignature(bool local,const void * & Data,uint32_t & Size,const char ** pText=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908954"></a>

## hlsl::DxilSubobject::GetSubobjectToExportsAssociation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 50 · prototype

```
bool hlsl::DxilSubobject::GetSubobjectToExportsAssociation(llvm::StringRef & Subobject,const char * const * & Exports,uint32_t & NumExports) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908955"></a>

## hlsl::DxilSubobject::GetRaytracingShaderConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 53 · prototype

```
bool hlsl::DxilSubobject::GetRaytracingShaderConfig(uint32_t & MaxPayloadSizeInBytes,uint32_t & MaxAttributeSizeInBytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908956"></a>

## hlsl::DxilSubobject::GetRaytracingPipelineConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 55 · prototype

```
bool hlsl::DxilSubobject::GetRaytracingPipelineConfig(uint32_t & MaxTraceRecursionDepth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908957"></a>

## hlsl::DxilSubobject::GetRaytracingPipelineConfig1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 56 · prototype

```
bool hlsl::DxilSubobject::GetRaytracingPipelineConfig1(uint32_t & MaxTraceRecursionDepth,uint32_t & Flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908958"></a>

## hlsl::DxilSubobject::GetHitGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 58 · prototype

```
bool hlsl::DxilSubobject::GetHitGroup(DXIL::HitGroupType & hitGroupType,llvm::StringRef & AnyHit,llvm::StringRef & ClosestHit,llvm::StringRef & Intersection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908959"></a>

## hlsl::DxilSubobject::DxilSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 63 · prototype

```
hlsl::DxilSubobject::DxilSubobject(DxilSubobjects & owner,Kind kind,llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908960"></a>

## hlsl::DxilSubobject::DxilSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 64 · prototype

```
hlsl::DxilSubobject::DxilSubobject(DxilSubobjects & owner,const DxilSubobject & other,llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908961"></a>

## hlsl::DxilSubobject::CopyUnionedContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 66 · prototype

```
void hlsl::DxilSubobject::CopyUnionedContents(const DxilSubobject & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908962"></a>

## hlsl::DxilSubobject::InternStrings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 67 · prototype

```
void hlsl::DxilSubobject::InternStrings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908963"></a>

## hlsl::DxilSubobjects::DxilSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 126 · prototype

```
hlsl::DxilSubobjects::DxilSubobjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908964"></a>

## hlsl::DxilSubobjects::DxilSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 127 · prototype

```
hlsl::DxilSubobjects::DxilSubobjects(const DxilSubobjects & other)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1908965"></a>

## hlsl::DxilSubobjects::DxilSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 128 · prototype

```
hlsl::DxilSubobjects::DxilSubobjects(DxilSubobjects && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908966"></a>

## hlsl::DxilSubobjects::~DxilSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 129 · prototype

```
hlsl::DxilSubobjects::~DxilSubobjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908967"></a>

## hlsl::DxilSubobjects::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 131 · prototype

```
DxilSubobjects & hlsl::DxilSubobjects::operator =(const DxilSubobjects & other)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1908968"></a>

## hlsl::DxilSubobjects::InternString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 134 · prototype

```
llvm::StringRef hlsl::DxilSubobjects::InternString(llvm::StringRef value)
```

Комментарий исходника

```
Add/find string in owned subobject strings, returning canonical ptr
```

<a id="sym-1908969"></a>

## hlsl::DxilSubobjects::InternRawBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 136 · prototype

```
const void * hlsl::DxilSubobjects::InternRawBytes(const void * ptr,size_t size)
```

Комментарий исходника

```
Add/find raw bytes, returning canonical ptr
```

<a id="sym-1908970"></a>

## hlsl::DxilSubobjects::FindSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 137 · prototype

```
DxilSubobject * hlsl::DxilSubobjects::FindSubobject(llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908971"></a>

## hlsl::DxilSubobjects::RemoveSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 138 · prototype

```
void hlsl::DxilSubobjects::RemoveSubobject(llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908972"></a>

## hlsl::DxilSubobjects::CloneSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 139 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CloneSubobject(const DxilSubobject & Subobject,llvm::StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908973"></a>

## hlsl::DxilSubobjects::GetSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 141 · function

```
const SubobjectStorage & hlsl::DxilSubobjects::GetSubobjects() const
```

Границы Ctags · строки 141–141

```
141 Возвращает m_Subobjects
```

<a id="sym-1908974"></a>

## hlsl::DxilSubobjects::CreateStateObjectConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 145 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateStateObjectConfig(llvm::StringRef Name,uint32_t Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908975"></a>

## hlsl::DxilSubobjects::CreateRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 147 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateRootSignature(llvm::StringRef Name,bool local,const void * Data,uint32_t Size,llvm::StringRef * pText=nullptr)
```

Комментарий исходника

```
Local/Global RootSignature
```

<a id="sym-1908976"></a>

## hlsl::DxilSubobjects::CreateSubobjectToExportsAssociation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 150 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateSubobjectToExportsAssociation(llvm::StringRef Name,llvm::StringRef Subobject,llvm::StringRef * Exports,uint32_t NumExports)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908977"></a>

## hlsl::DxilSubobjects::CreateRaytracingShaderConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 154 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateRaytracingShaderConfig(llvm::StringRef Name,uint32_t MaxPayloadSizeInBytes,uint32_t MaxAttributeSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908978"></a>

## hlsl::DxilSubobjects::CreateRaytracingPipelineConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 158 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateRaytracingPipelineConfig(llvm::StringRef Name,uint32_t MaxTraceRecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908979"></a>

## hlsl::DxilSubobjects::CreateRaytracingPipelineConfig1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 160 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateRaytracingPipelineConfig1(llvm::StringRef Name,uint32_t MaxTraceRecursionDepth,uint32_t Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908980"></a>

## hlsl::DxilSubobjects::CreateHitGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 162 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateHitGroup(llvm::StringRef Name,DXIL::HitGroupType hitGroupType,llvm::StringRef AnyHit,llvm::StringRef ClosestHit,llvm::StringRef Intersection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908981"></a>

## hlsl::DxilSubobjects::CreateSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 169 · prototype

```
DxilSubobject & hlsl::DxilSubobjects::CreateSubobject(Kind kind,llvm::StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908982"></a>

## hlsl::LoadSubobjectsFromRDAT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilSubobject.h, строка 175 · prototype

```
bool hlsl::LoadSubobjectsFromRDAT(DxilSubobjects & subobjects,const RDAT::DxilRuntimeData & rdat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908983"></a>

## hlsl::DxilMatrixAnnotation::DxilMatrixAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 47 · prototype

```
hlsl::DxilMatrixAnnotation::DxilMatrixAnnotation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908984"></a>

## hlsl::DxilFieldAnnotation::DxilFieldAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 53 · prototype

```
hlsl::DxilFieldAnnotation::DxilFieldAnnotation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1908985"></a>

## hlsl::DxilFieldAnnotation::IsPrecise

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 55 · prototype

```
bool hlsl::DxilFieldAnnotation::IsPrecise() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908986"></a>

## hlsl::DxilFieldAnnotation::SetPrecise

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 56 · prototype

```
void hlsl::DxilFieldAnnotation::SetPrecise(bool b=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908987"></a>

## hlsl::DxilFieldAnnotation::HasMatrixAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 58 · prototype

```
bool hlsl::DxilFieldAnnotation::HasMatrixAnnotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908988"></a>

## hlsl::DxilFieldAnnotation::GetMatrixAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 59 · prototype

```
const DxilMatrixAnnotation & hlsl::DxilFieldAnnotation::GetMatrixAnnotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908989"></a>

## hlsl::DxilFieldAnnotation::SetMatrixAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 60 · prototype

```
void hlsl::DxilFieldAnnotation::SetMatrixAnnotation(const DxilMatrixAnnotation & MA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908990"></a>

## hlsl::DxilFieldAnnotation::GetVectorSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 62 · prototype

```
unsigned hlsl::DxilFieldAnnotation::GetVectorSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908991"></a>

## hlsl::DxilFieldAnnotation::SetVectorSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 63 · prototype

```
void hlsl::DxilFieldAnnotation::SetVectorSize(unsigned size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908992"></a>

## hlsl::DxilFieldAnnotation::HasResourceProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 68 · prototype

```
bool hlsl::DxilFieldAnnotation::HasResourceProperties() const
```

Комментарий исходника

```
Currently, ResourceProperties is only used to capture resource type
information during CodeGen for the annotate handle generated during
AddOpcodeParamForIntrinsic.
```

<a id="sym-1908993"></a>

## hlsl::DxilFieldAnnotation::GetResourceProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 69 · prototype

```
const DxilResourceProperties & hlsl::DxilFieldAnnotation::GetResourceProperties() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908994"></a>

## hlsl::DxilFieldAnnotation::SetResourceProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 70 · prototype

```
void hlsl::DxilFieldAnnotation::SetResourceProperties(const DxilResourceProperties & RP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908995"></a>

## hlsl::DxilFieldAnnotation::HasCBufferOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 72 · prototype

```
bool hlsl::DxilFieldAnnotation::HasCBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908996"></a>

## hlsl::DxilFieldAnnotation::GetCBufferOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 73 · prototype

```
unsigned hlsl::DxilFieldAnnotation::GetCBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908997"></a>

## hlsl::DxilFieldAnnotation::SetCBufferOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 74 · prototype

```
void hlsl::DxilFieldAnnotation::SetCBufferOffset(unsigned Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1908998"></a>

## hlsl::DxilFieldAnnotation::HasCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 76 · prototype

```
bool hlsl::DxilFieldAnnotation::HasCompType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1908999"></a>

## hlsl::DxilFieldAnnotation::GetCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 77 · prototype

```
const CompType & hlsl::DxilFieldAnnotation::GetCompType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1909000"></a>

## hlsl::DxilFieldAnnotation::SetCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilTypeSystem.h, строка 78 · prototype

```
void hlsl::DxilFieldAnnotation::SetCompType(CompType::Kind kind)
```

Реализация для этой записи пока не установлена.

