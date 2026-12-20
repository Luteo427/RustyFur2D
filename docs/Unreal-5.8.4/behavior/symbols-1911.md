# Записи 1910001–1911000

[По модулям](README.md) · [Предыдущий том](symbols-1910.md) · [Следующий том](symbols-1912.md)

<a id="sym-1910001"></a>

## hlsl::ReplaceUsesForLoweredUDT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLLowerUDT.h, строка 36 · prototype

```
void hlsl::ReplaceUsesForLoweredUDT(llvm::Value * V,llvm::Value * NewV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910002"></a>

## hlsl::HLMatrixLower::BuildVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixLowerHelper.h, строка 29 · prototype

```
llvm::Value * hlsl::HLMatrixLower::BuildVector(llvm::Type * EltTy,llvm::ArrayRef<llvm::Value * > elts,llvm::IRBuilder<> & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910003"></a>

## llvm::createHLMatrixLowerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixLowerPass.h, строка 20 · prototype

```
ModulePass * llvm::createHLMatrixLowerPass()
```

Комментарий исходника

```
\brief Create and return a pass that lower high level matrix.
Note that this pass is designed for use with the legacy pass manager.
```

<a id="sym-1910004"></a>

## llvm::initializeHLMatrixLowerPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixLowerPass.h, строка 21 · prototype

```
void llvm::initializeHLMatrixLowerPassPass(llvm::PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910005"></a>

## hlsl::HLMatrixType::HLMatrixType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 48 · function

```
hlsl::HLMatrixType::HLMatrixType()
```

AST · строки 48–48

```
48 Инициализирует — : RegReprElemTy(nullptr), NumRows(0), NumColumns(0)
48 Пустое тело функции.
```

<a id="sym-1910006"></a>

## hlsl::HLMatrixType::HLMatrixType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 49 · prototype

```
hlsl::HLMatrixType::HLMatrixType(llvm::Type * RegReprElemTy,unsigned NumRows,unsigned NumColumns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910007"></a>

## hlsl::HLMatrixType::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 54 · function

```
hlsl::HLMatrixType::operator bool() const
```

Результат определяет оператор != для левого операнда RegReprElemTy и правого операнда nullptr.

Границы Ctags · строки 54–54

```
54 Возвращает RegReprElemTy != nullptr
```

<a id="sym-1910008"></a>

## hlsl::HLMatrixType::getElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 56 · prototype

```
llvm::Type * hlsl::HLMatrixType::getElementType(bool MemRepr) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 57](symbols-1911.md#sym-1910009) · [строка 58](symbols-1911.md#sym-1910010)

<a id="sym-1910009"></a>

## hlsl::HLMatrixType::getElementTypeForReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 57 · function

```
llvm::Type * hlsl::HLMatrixType::getElementTypeForReg() const
```

Возвращает результат getElementType с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает getElementType(false)
```

<a id="sym-1910010"></a>

## hlsl::HLMatrixType::getElementTypeForMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 58 · function

```
llvm::Type * hlsl::HLMatrixType::getElementTypeForMem() const
```

Возвращает результат getElementType с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает getElementType(true)
```

<a id="sym-1910011"></a>

## hlsl::HLMatrixType::getNumRows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 59 · function

```
unsigned hlsl::HLMatrixType::getNumRows() const
```

AST · строки 59–59

```
59 Возвращает NumRows
```

<a id="sym-1910012"></a>

## hlsl::HLMatrixType::getNumColumns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 60 · function

```
unsigned hlsl::HLMatrixType::getNumColumns() const
```

AST · строки 60–60

```
60 Возвращает NumColumns
```

<a id="sym-1910013"></a>

## hlsl::HLMatrixType::getNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 61 · function

```
unsigned hlsl::HLMatrixType::getNumElements() const
```

AST · строки 61–61

```
61 Возвращает NumRows * NumColumns
```

<a id="sym-1910014"></a>

## hlsl::HLMatrixType::getRowMajorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 62 · prototype

```
unsigned hlsl::HLMatrixType::getRowMajorIndex(unsigned RowIdx,unsigned ColIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910015"></a>

## hlsl::HLMatrixType::getColumnMajorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 63 · prototype

```
unsigned hlsl::HLMatrixType::getColumnMajorIndex(unsigned RowIdx,unsigned ColIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910016"></a>

## hlsl::HLMatrixType::getRowMajorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 64 · prototype

```
unsigned hlsl::HLMatrixType::getRowMajorIndex(unsigned RowIdx,unsigned ColIdx,unsigned NumRows,unsigned NumColumns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910017"></a>

## hlsl::HLMatrixType::getColumnMajorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 66 · prototype

```
unsigned hlsl::HLMatrixType::getColumnMajorIndex(unsigned RowIdx,unsigned ColIdx,unsigned NumRows,unsigned NumColumns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910018"></a>

## hlsl::HLMatrixType::getLoweredVectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 69 · prototype

```
llvm::VectorType * hlsl::HLMatrixType::getLoweredVectorType(bool MemRepr) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 71](symbols-1911.md#sym-1910019) · [строка 74](symbols-1911.md#sym-1910020)

<a id="sym-1910019"></a>

## hlsl::HLMatrixType::getLoweredVectorTypeForReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 70 · function

```
llvm::VectorType * hlsl::HLMatrixType::getLoweredVectorTypeForReg() const
```

Возвращает результат getLoweredVectorType с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает getLoweredVectorType(false)
```

<a id="sym-1910020"></a>

## hlsl::HLMatrixType::getLoweredVectorTypeForMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 73 · function

```
llvm::VectorType * hlsl::HLMatrixType::getLoweredVectorTypeForMem() const
```

Возвращает результат getLoweredVectorType с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает getLoweredVectorType(true)
```

<a id="sym-1910021"></a>

## hlsl::HLMatrixType::emitLoweredMemToReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 77 · prototype

```
llvm::Value * hlsl::HLMatrixType::emitLoweredMemToReg(llvm::Value * Val,llvm::IRBuilder<> & Builder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910022"></a>

## hlsl::HLMatrixType::emitLoweredRegToMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 79 · prototype

```
llvm::Value * hlsl::HLMatrixType::emitLoweredRegToMem(llvm::Value * Val,llvm::IRBuilder<> & Builder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910023"></a>

## hlsl::HLMatrixType::emitLoweredLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 81 · prototype

```
llvm::Value * hlsl::HLMatrixType::emitLoweredLoad(llvm::Value * Ptr,llvm::IRBuilder<> & Builder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910024"></a>

## hlsl::HLMatrixType::emitLoweredStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 83 · prototype

```
llvm::StoreInst * hlsl::HLMatrixType::emitLoweredStore(llvm::Value * Val,llvm::Value * Ptr,llvm::IRBuilder<> & Builder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910025"></a>

## hlsl::HLMatrixType::emitLoweredVectorRowToCol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 86 · prototype

```
llvm::Value * hlsl::HLMatrixType::emitLoweredVectorRowToCol(llvm::Value * VecVal,llvm::IRBuilder<> & Builder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910026"></a>

## hlsl::HLMatrixType::emitLoweredVectorColToRow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 88 · prototype

```
llvm::Value * hlsl::HLMatrixType::emitLoweredVectorColToRow(llvm::Value * VecVal,llvm::IRBuilder<> & Builder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910027"></a>

## hlsl::HLMatrixType::isa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 91 · prototype

```
bool hlsl::HLMatrixType::isa(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910028"></a>

## hlsl::HLMatrixType::isMatrixPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 92 · prototype

```
bool hlsl::HLMatrixType::isMatrixPtr(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910029"></a>

## hlsl::HLMatrixType::isMatrixArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 93 · prototype

```
bool hlsl::HLMatrixType::isMatrixArray(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910030"></a>

## hlsl::HLMatrixType::isMatrixArrayPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 94 · prototype

```
bool hlsl::HLMatrixType::isMatrixArrayPtr(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910031"></a>

## hlsl::HLMatrixType::isMatrixPtrOrArrayPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 95 · prototype

```
bool hlsl::HLMatrixType::isMatrixPtrOrArrayPtr(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910032"></a>

## hlsl::HLMatrixType::isMatrixOrPtrOrArrayPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 96 · prototype

```
bool hlsl::HLMatrixType::isMatrixOrPtrOrArrayPtr(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910033"></a>

## hlsl::HLMatrixType::getLoweredType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 98 · prototype

```
llvm::Type * hlsl::HLMatrixType::getLoweredType(llvm::Type * Ty,bool MemRepr=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910034"></a>

## hlsl::HLMatrixType::cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 100 · prototype

```
HLMatrixType hlsl::HLMatrixType::cast(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910035"></a>

## hlsl::HLMatrixType::dyn_cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLMatrixType.h, строка 101 · prototype

```
HLMatrixType hlsl::HLMatrixType::dyn_cast(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910036"></a>

## hlsl::HLOptions::HLOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 52 · function

```
hlsl::HLOptions::HLOptions()
```

AST · строки 52–57

```
53 Инициализирует — : bDefaultRowMajor(false), bIEEEStrict(false), bAllResourcesBound(false), bDisableOptimizations(false), bLegacyCBufferLoad(false), PackingStrategy(0), bUseMinPrecision(false), bDX9CompatMode(false), bFXCCompatMode(false), bLegacyResourceReservation(false), bForceZeroStoreLifetimes(false), unused(0)
57 Пустое тело функции.
```

<a id="sym-1910037"></a>

## hlsl::HLOptions::GetHLOptionsRaw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 58 · prototype

```
uint32_t hlsl::HLOptions::GetHLOptionsRaw() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910038"></a>

## hlsl::HLOptions::SetHLOptionsRaw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 59 · prototype

```
void hlsl::HLOptions::SetHLOptionsRaw(uint32_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910039"></a>

## hlsl::HLModule::HLModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 84 · prototype

```
hlsl::HLModule::HLModule(llvm::Module * pModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910040"></a>

## hlsl::HLModule::~HLModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 85 · prototype

```
hlsl::HLModule::~HLModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910041"></a>

## hlsl::HLModule::GetCtx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 88 · prototype

```
llvm::LLVMContext & hlsl::HLModule::GetCtx() const
```

Комментарий исходника

```
Subsystems.
```

<a id="sym-1910042"></a>

## hlsl::HLModule::GetModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 89 · prototype

```
llvm::Module * hlsl::HLModule::GetModule() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910043"></a>

## hlsl::HLModule::GetOP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 90 · prototype

```
OP * hlsl::HLModule::GetOP() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910044"></a>

## hlsl::HLModule::SetShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 91 · prototype

```
void hlsl::HLModule::SetShaderModel(const ShaderModel * pSM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910045"></a>

## hlsl::HLModule::GetShaderModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 92 · prototype

```
const ShaderModel * hlsl::HLModule::GetShaderModel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910046"></a>

## hlsl::HLModule::SetValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 93 · prototype

```
void hlsl::HLModule::SetValidatorVersion(unsigned ValMajor,unsigned ValMinor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910047"></a>

## hlsl::HLModule::GetValidatorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 94 · prototype

```
void hlsl::HLModule::GetValidatorVersion(unsigned & ValMajor,unsigned & ValMinor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910048"></a>

## hlsl::HLModule::SetForceZeroStoreLifetimes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 95 · prototype

```
void hlsl::HLModule::SetForceZeroStoreLifetimes(bool ForceZeroStoreLifetimes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910049"></a>

## hlsl::HLModule::GetForceZeroStoreLifetimes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 96 · prototype

```
bool hlsl::HLModule::GetForceZeroStoreLifetimes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910050"></a>

## hlsl::HLModule::SetHLOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 99 · prototype

```
void hlsl::HLModule::SetHLOptions(HLOptions & opts)
```

Комментарий исходника

```
HLOptions
```

<a id="sym-1910051"></a>

## hlsl::HLModule::GetHLOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 100 · prototype

```
const HLOptions & hlsl::HLModule::GetHLOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910052"></a>

## hlsl::HLModule::SetAutoBindingSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 104 · prototype

```
void hlsl::HLModule::SetAutoBindingSpace(uint32_t Space)
```

Комментарий исходника

```
AutoBindingSpace also enables automatic binding for libraries if set.
UINT_MAX == unset
```

<a id="sym-1910053"></a>

## hlsl::HLModule::GetAutoBindingSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 105 · prototype

```
uint32_t hlsl::HLModule::GetAutoBindingSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910054"></a>

## hlsl::HLModule::GetEntryFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 108 · prototype

```
llvm::Function * hlsl::HLModule::GetEntryFunction() const
```

Комментарий исходника

```
Entry function.
```

<a id="sym-1910055"></a>

## hlsl::HLModule::SetEntryFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 109 · prototype

```
void hlsl::HLModule::SetEntryFunction(llvm::Function * pEntryFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910056"></a>

## hlsl::HLModule::GetEntryFunctionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 110 · prototype

```
const std::string & hlsl::HLModule::GetEntryFunctionName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910057"></a>

## hlsl::HLModule::SetEntryFunctionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 111 · prototype

```
void hlsl::HLModule::SetEntryFunctionName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910058"></a>

## hlsl::HLModule::GetPatchConstantFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 112 · prototype

```
llvm::Function * hlsl::HLModule::GetPatchConstantFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910059"></a>

## hlsl::HLModule::AddCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 115 · prototype

```
unsigned hlsl::HLModule::AddCBuffer(std::unique_ptr<DxilCBuffer> pCB)
```

Комментарий исходника

```
Resources.
```

<a id="sym-1910060"></a>

## hlsl::HLModule::GetCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 116 · prototype

```
DxilCBuffer & hlsl::HLModule::GetCBuffer(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910061"></a>

## hlsl::HLModule::GetCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 117 · prototype

```
const DxilCBuffer & hlsl::HLModule::GetCBuffer(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910062"></a>

## hlsl::HLModule::GetCBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 118 · prototype

```
const std::vector<std::unique_ptr<DxilCBuffer>> & hlsl::HLModule::GetCBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910063"></a>

## hlsl::HLModule::AddSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 120 · prototype

```
unsigned hlsl::HLModule::AddSampler(std::unique_ptr<DxilSampler> pSampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910064"></a>

## hlsl::HLModule::GetSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 121 · prototype

```
DxilSampler & hlsl::HLModule::GetSampler(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910065"></a>

## hlsl::HLModule::GetSampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 122 · prototype

```
const DxilSampler & hlsl::HLModule::GetSampler(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910066"></a>

## hlsl::HLModule::GetSamplers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 123 · prototype

```
const std::vector<std::unique_ptr<DxilSampler>> & hlsl::HLModule::GetSamplers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910067"></a>

## hlsl::HLModule::AddSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 125 · prototype

```
unsigned hlsl::HLModule::AddSRV(std::unique_ptr<HLResource> pSRV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910068"></a>

## hlsl::HLModule::GetSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 126 · prototype

```
HLResource & hlsl::HLModule::GetSRV(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910069"></a>

## hlsl::HLModule::GetSRV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 127 · prototype

```
const HLResource & hlsl::HLModule::GetSRV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910070"></a>

## hlsl::HLModule::GetSRVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 128 · prototype

```
const std::vector<std::unique_ptr<HLResource>> & hlsl::HLModule::GetSRVs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910071"></a>

## hlsl::HLModule::AddUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 130 · prototype

```
unsigned hlsl::HLModule::AddUAV(std::unique_ptr<HLResource> pUAV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910072"></a>

## hlsl::HLModule::GetUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 131 · prototype

```
HLResource & hlsl::HLModule::GetUAV(unsigned idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910073"></a>

## hlsl::HLModule::GetUAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 132 · prototype

```
const HLResource & hlsl::HLModule::GetUAV(unsigned idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910074"></a>

## hlsl::HLModule::GetUAVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 133 · prototype

```
const std::vector<std::unique_ptr<HLResource>> & hlsl::HLModule::GetUAVs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910075"></a>

## hlsl::HLModule::RemoveGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 135 · prototype

```
void hlsl::HLModule::RemoveGlobal(llvm::GlobalVariable * GV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910076"></a>

## hlsl::HLModule::RemoveFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 136 · prototype

```
void hlsl::HLModule::RemoveFunction(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910077"></a>

## hlsl::HLModule::tgsm_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 140 · prototype

```
tgsm_iterator hlsl::HLModule::tgsm_begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910078"></a>

## hlsl::HLModule::tgsm_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 141 · prototype

```
tgsm_iterator hlsl::HLModule::tgsm_end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910079"></a>

## hlsl::HLModule::AddGroupSharedVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 142 · prototype

```
void hlsl::HLModule::AddGroupSharedVariable(llvm::GlobalVariable * GV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910080"></a>

## hlsl::HLModule::GetSerializedRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 145 · prototype

```
std::vector<uint8_t> & hlsl::HLModule::GetSerializedRootSignature()
```

Комментарий исходника

```
Signatures.
```

<a id="sym-1910081"></a>

## hlsl::HLModule::SetSerializedRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 146 · prototype

```
void hlsl::HLModule::SetSerializedRootSignature(const uint8_t * pData,unsigned size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910082"></a>

## hlsl::HLModule::HasDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 149 · prototype

```
bool hlsl::HLModule::HasDxilFunctionProps(llvm::Function * F)
```

Комментарий исходника

```
DxilFunctionProps.
```

<a id="sym-1910083"></a>

## hlsl::HLModule::GetDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 150 · prototype

```
DxilFunctionProps & hlsl::HLModule::GetDxilFunctionProps(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910084"></a>

## hlsl::HLModule::AddDxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 151 · prototype

```
void hlsl::HLModule::AddDxilFunctionProps(llvm::Function * F,std::unique_ptr<DxilFunctionProps> & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910085"></a>

## hlsl::HLModule::SetPatchConstantFunctionForHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 153 · prototype

```
void hlsl::HLModule::SetPatchConstantFunctionForHS(llvm::Function * hullShaderFunc,llvm::Function * patchConstantFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910086"></a>

## hlsl::HLModule::IsGraphicsShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 155 · prototype

```
bool hlsl::HLModule::IsGraphicsShader(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910087"></a>

## hlsl::HLModule::IsPatchConstantShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 156 · prototype

```
bool hlsl::HLModule::IsPatchConstantShader(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910088"></a>

## hlsl::HLModule::IsComputeShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 157 · prototype

```
bool hlsl::HLModule::IsComputeShader(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910089"></a>

## hlsl::HLModule::IsNodeShader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 158 · prototype

```
bool hlsl::HLModule::IsNodeShader(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910090"></a>

## hlsl::HLModule::IsEntryThatUsesSignatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 162 · prototype

```
bool hlsl::HLModule::IsEntryThatUsesSignatures(llvm::Function * F)
```

Комментарий исходника

```
Is an entry function that uses input/output signature conventions?
Includes: vs/hs/ds/gs/ps/cs as well as the patch constant function.
```

<a id="sym-1910091"></a>

## hlsl::HLModule::IsEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 165 · prototype

```
bool hlsl::HLModule::IsEntry(llvm::Function * F)
```

Комментарий исходника

```
Is F an entry?
Includes: IsEntryThatUsesSignatures and all ray tracing shaders.
```

<a id="sym-1910092"></a>

## hlsl::HLModule::GetFunctionAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 167 · prototype

```
DxilFunctionAnnotation * hlsl::HLModule::GetFunctionAnnotation(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910093"></a>

## hlsl::HLModule::AddFunctionAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 168 · prototype

```
DxilFunctionAnnotation * hlsl::HLModule::AddFunctionAnnotation(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910094"></a>

## hlsl::HLModule::SetFloat32DenormMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 171 · prototype

```
void hlsl::HLModule::SetFloat32DenormMode(const DXIL::Float32DenormMode mode)
```

Комментарий исходника

```
Float Denorm mode.
```

<a id="sym-1910095"></a>

## hlsl::HLModule::GetFloat32DenormMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 172 · prototype

```
DXIL::Float32DenormMode hlsl::HLModule::GetFloat32DenormMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910096"></a>

## hlsl::HLModule::GetDefaultLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 175 · prototype

```
DXIL::DefaultLinkage hlsl::HLModule::GetDefaultLinkage() const
```

Комментарий исходника

```
Default function linkage for libraries
```

<a id="sym-1910097"></a>

## hlsl::HLModule::SetDefaultLinkage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 176 · prototype

```
void hlsl::HLModule::SetDefaultLinkage(const DXIL::DefaultLinkage linkage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910098"></a>

## hlsl::HLModule::EmitHLMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 180 · prototype

```
void hlsl::HLModule::EmitHLMetadata()
```

Комментарий исходника

```
HLDXIR metadata manipulation.
Serialize HLDXIR in-memory form to metadata form.
```

<a id="sym-1910099"></a>

## hlsl::HLModule::LoadHLMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 182 · prototype

```
void hlsl::HLModule::LoadHLMetadata()
```

Комментарий исходника

```
Deserialize HLDXIR metadata form into in-memory form.
```

<a id="sym-1910100"></a>

## hlsl::HLModule::ClearHLMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 184 · prototype

```
void hlsl::HLModule::ClearHLMetadata(llvm::Module & M)
```

Комментарий исходника

```
Delete any HLDXIR from the specified module.
```

<a id="sym-1910101"></a>

## hlsl::HLModule::AddResourceWithGlobalVariableAndProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 187 · prototype

```
DxilResourceBase * hlsl::HLModule::AddResourceWithGlobalVariableAndProps(llvm::Constant * GV,DxilResourceProperties & RP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910102"></a>

## hlsl::HLModule::GetBindingForResourceInCB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 189 · prototype

```
unsigned hlsl::HLModule::GetBindingForResourceInCB(llvm::GetElementPtrInst * CbPtr,llvm::GlobalVariable * CbGV,DXIL::ResourceClass RC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910103"></a>

## hlsl::HLModule::IsStreamOutputPtrType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 194 · prototype

```
bool hlsl::HLModule::IsStreamOutputPtrType(llvm::Type * Ty)
```

Комментарий исходника

```
Type related methods.
```

<a id="sym-1910104"></a>

## hlsl::HLModule::IsStreamOutputType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 195 · prototype

```
bool hlsl::HLModule::IsStreamOutputType(llvm::Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910105"></a>

## hlsl::HLModule::GetParameterRowsAndCols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 196 · prototype

```
void hlsl::HLModule::GetParameterRowsAndCols(llvm::Type * Ty,unsigned & rows,unsigned & cols,DxilParameterAnnotation & paramAnnotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910106"></a>

## hlsl::HLModule::GetHLOperationFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 201 · prototype

```
llvm::Function * hlsl::HLModule::GetHLOperationFunction(HLOpcodeGroup group,unsigned opcode,llvm::Type * RetType,llvm::ArrayRef<llvm::Value * > paramList,llvm::Module & M)
```

Комментарий исходника

```
HL code gen.
```

<a id="sym-1910107"></a>

## hlsl::HLModule::EmitHLOperationCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 206 · prototype

```
llvm::CallInst * hlsl::HLModule::EmitHLOperationCall(BuilderTy & Builder,HLOpcodeGroup group,unsigned opcode,llvm::Type * RetType,llvm::ArrayRef<llvm::Value * > paramList,llvm::Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910108"></a>

## hlsl::HLModule::GetNumericCastOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 211 · prototype

```
unsigned hlsl::HLModule::GetNumericCastOp(llvm::Type * SrcTy,bool SrcIsUnsigned,llvm::Type * DstTy,bool DstIsUnsigned)
```

Комментарий исходника

```
Caller must handle conversions to bool and no-ops
```

<a id="sym-1910109"></a>

## hlsl::HLModule::HasPreciseAttributeWithMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 218 · prototype

```
bool hlsl::HLModule::HasPreciseAttributeWithMetadata(llvm::Instruction * I)
```

Комментарий исходника

```
Precise attribute.
Note: Precise will be marked on alloca inst with metadata in code gen.
But mem2reg will remove alloca inst, so need mark precise with
function call before mem2reg.
```

<a id="sym-1910110"></a>

## hlsl::HLModule::MarkPreciseAttributeWithMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 219 · prototype

```
void hlsl::HLModule::MarkPreciseAttributeWithMetadata(llvm::Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910111"></a>

## hlsl::HLModule::ClearPreciseAttributeWithMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 220 · prototype

```
void hlsl::HLModule::ClearPreciseAttributeWithMetadata(llvm::Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910112"></a>

## hlsl::HLModule::MarkPreciseAttributeOnValWithFunctionCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 222 · prototype

```
void hlsl::HLModule::MarkPreciseAttributeOnValWithFunctionCall(llvm::Value * V,BuilderTy & Builder,llvm::Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910113"></a>

## hlsl::HLModule::MarkPreciseAttributeOnPtrWithFunctionCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 225 · prototype

```
void hlsl::HLModule::MarkPreciseAttributeOnPtrWithFunctionCall(llvm::Value * Ptr,llvm::Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910114"></a>

## hlsl::HLModule::HasPreciseAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 227 · prototype

```
bool hlsl::HLModule::HasPreciseAttribute(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910115"></a>

## hlsl::HLModule::GetTypeSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 230 · prototype

```
DxilTypeSystem & hlsl::HLModule::GetTypeSystem()
```

Комментарий исходника

```
DXIL type system.
```

<a id="sym-1910116"></a>

## hlsl::HLModule::EmitLLVMUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 234 · prototype

```
void hlsl::HLModule::EmitLLVMUsed()
```

Комментарий исходника

```
Emit llvm.used array to make sure that optimizations do not remove
unreferenced globals.
```

<a id="sym-1910117"></a>

## hlsl::HLModule::GetLLVMUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 235 · prototype

```
std::vector<llvm::GlobalVariable * > & hlsl::HLModule::GetLLVMUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910118"></a>

## hlsl::HLModule::ReleaseTypeSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 238 · prototype

```
DxilTypeSystem * hlsl::HLModule::ReleaseTypeSystem()
```

Комментарий исходника

```
Release functions used to transfer ownership.
```

<a id="sym-1910119"></a>

## hlsl::HLModule::ReleaseOP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 239 · prototype

```
OP * hlsl::HLModule::ReleaseOP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910120"></a>

## hlsl::HLModule::ReleaseFunctionPropsMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 240 · prototype

```
DxilFunctionPropsMap && hlsl::HLModule::ReleaseFunctionPropsMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910121"></a>

## hlsl::HLModule::GetOrCreateDebugInfoFinder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 242 · prototype

```
llvm::DebugInfoFinder & hlsl::HLModule::GetOrCreateDebugInfoFinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910122"></a>

## hlsl::HLModule::CreateElementGlobalVariableDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 245 · prototype

```
void hlsl::HLModule::CreateElementGlobalVariableDebugInfo(llvm::GlobalVariable * GV,llvm::DebugInfoFinder & DbgInfoFinder,llvm::GlobalVariable * EltGV,unsigned sizeInBits,unsigned alignInBits,unsigned offsetInBits,llvm::StringRef eltName)
```

Комментарий исходника

```
Create global variable debug info for element global variable based on the
whole global variable.
```

<a id="sym-1910123"></a>

## hlsl::HLModule::UpdateGlobalVariableDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 251 · prototype

```
void hlsl::HLModule::UpdateGlobalVariableDebugInfo(llvm::GlobalVariable * GV,llvm::DebugInfoFinder & DbgInfoFinder,llvm::GlobalVariable * NewGV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910124"></a>

## hlsl::HLModule::GetSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 255 · prototype

```
DxilSubobjects * hlsl::HLModule::GetSubobjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910125"></a>

## hlsl::HLModule::GetSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 256 · prototype

```
const DxilSubobjects * hlsl::HLModule::GetSubobjects() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910126"></a>

## hlsl::HLModule::ReleaseSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 257 · prototype

```
DxilSubobjects * hlsl::HLModule::ReleaseSubobjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910127"></a>

## hlsl::HLModule::ResetSubobjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 258 · prototype

```
void hlsl::HLModule::ResetSubobjects(DxilSubobjects * subobjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910128"></a>

## hlsl::HLModule::AddRegBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 261 · prototype

```
void hlsl::HLModule::AddRegBinding(unsigned CbID,unsigned ConstantIdx,unsigned Srv,unsigned Uav,unsigned Sampler)
```

Комментарий исходника

```
Reg binding for resource in cb.
```

<a id="sym-1910129"></a>

## hlsl::HLModule::EmitHLResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 309 · prototype

```
llvm::MDTuple * hlsl::HLModule::EmitHLResources()
```

Комментарий исходника

```
DXIL metadata serialization/deserialization.
```

<a id="sym-1910130"></a>

## hlsl::HLModule::LoadHLResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 310 · prototype

```
void hlsl::HLModule::LoadHLResources(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910131"></a>

## hlsl::HLModule::EmitHLShaderProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 311 · prototype

```
llvm::MDTuple * hlsl::HLModule::EmitHLShaderProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910132"></a>

## hlsl::HLModule::LoadHLShaderProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 312 · prototype

```
void hlsl::HLModule::LoadHLShaderProperties(const llvm::MDOperand & MDO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910133"></a>

## hlsl::HLModule::EmitDxilShaderProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 313 · prototype

```
llvm::MDTuple * hlsl::HLModule::EmitDxilShaderProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910134"></a>

## hlsl::HLModule::AddResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 322 · prototype

```
unsigned hlsl::HLModule::AddResource(std::vector<std::unique_ptr<T>> & Vec,std::unique_ptr<T> pRes)
```

Комментарий исходника

```
Helpers.
```

<a id="sym-1910135"></a>

## hlsl::HLExtraPropertyHelper::HLExtraPropertyHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 330 · prototype

```
hlsl::HLExtraPropertyHelper::HLExtraPropertyHelper(llvm::Module * pModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910136"></a>

## hlsl::HLExtraPropertyHelper::~HLExtraPropertyHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 331 · function

```
hlsl::HLExtraPropertyHelper::~HLExtraPropertyHelper()
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-1910137"></a>

## hlsl::HLExtraPropertyHelper::EmitSignatureElementProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 334 · prototype

```
void hlsl::HLExtraPropertyHelper::EmitSignatureElementProperties(const DxilSignatureElement & SE,std::vector<llvm::Metadata * > & MDVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910138"></a>

## hlsl::HLExtraPropertyHelper::LoadSignatureElementProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLModule.h, строка 336 · prototype

```
void hlsl::HLExtraPropertyHelper::LoadSignatureElementProperties(const llvm::MDOperand & MDO,DxilSignatureElement & SE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910139"></a>

## hlsl::TranslateBuiltinOperations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLower.h, строка 25 · prototype

```
void hlsl::TranslateBuiltinOperations(HLModule & HLM,HLSLExtensionsCodegenHelper * extCodegenHelper,std::unordered_set<llvm::Instruction * > & UpdateCounterSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910140"></a>

## hlsl::LowerRecordAccessToGetNodeRecordPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLower.h, строка 29 · prototype

```
void hlsl::LowerRecordAccessToGetNodeRecordPtr(HLModule & HLM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910141"></a>

## hlsl::HLResourceLookup::GetResourceKindName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 32 · prototype

```
bool hlsl::HLResourceLookup::GetResourceKindName(llvm::Value * HLHandle,const char ** ppName)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910142"></a>

## hlsl::HLResourceLookup::~HLResourceLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 34 · function

```
hlsl::HLResourceLookup::~HLResourceLookup()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1910143"></a>

## hlsl::ExtensionLowering::ExtensionLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 52 · prototype

```
hlsl::ExtensionLowering::ExtensionLowering(llvm::StringRef strategy,HLSLExtensionsCodegenHelper * helper,OP & hlslOp,HLResourceLookup & resourceHelper)
```

Комментарий исходника

```
Create the lowering using the given strategy and custom codegen helper.
```

<a id="sym-1910144"></a>

## hlsl::ExtensionLowering::ExtensionLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 55 · prototype

```
hlsl::ExtensionLowering::ExtensionLowering(Strategy strategy,HLSLExtensionsCodegenHelper * helper,OP & hlslOp,HLResourceLookup & resourceHelper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910145"></a>

## hlsl::ExtensionLowering::Translate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 61 · prototype

```
llvm::Value * hlsl::ExtensionLowering::Translate(llvm::CallInst * CI)
```

Комментарий исходника

```
Translate the HL op call to a DXIL op call.
Returns a new value if translation was successful.
Returns nullptr if translation failed or made no changes.
```

<a id="sym-1910146"></a>

## hlsl::ExtensionLowering::GetStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 69 · prototype

```
Strategy hlsl::ExtensionLowering::GetStrategy(llvm::StringRef strategy)
```

Комментарий исходника

```
Translate the strategy string to an enum. The strategy string is
added as a custom attribute on the high level extension function.
It is translated as follows:
"r" -> Replicate
"n" -> NoTranslation
"c" -> Custom
```

<a id="sym-1910147"></a>

## hlsl::ExtensionLowering::GetStrategyName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 73 · prototype

```
llvm::StringRef hlsl::ExtensionLowering::GetStrategyName(Strategy strategy)
```

Комментарий исходника

```
Translate the strategy enum into a name. This is the inverse of the
GetStrategy() function.
```

<a id="sym-1910148"></a>

## hlsl::ExtensionLowering::GetExtensionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 77 · prototype

```
std::string hlsl::ExtensionLowering::GetExtensionName(llvm::CallInst * CI)
```

Комментарий исходника

```
Get the name that will be used for the extension function call after
lowering.
```

<a id="sym-1910149"></a>

## hlsl::ExtensionLowering::Unknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 86 · prototype

```
llvm::Value * hlsl::ExtensionLowering::Unknown(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910150"></a>

## hlsl::ExtensionLowering::NoTranslation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 87 · prototype

```
llvm::Value * hlsl::ExtensionLowering::NoTranslation(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910151"></a>

## hlsl::ExtensionLowering::Replicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 88 · prototype

```
llvm::Value * hlsl::ExtensionLowering::Replicate(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910152"></a>

## hlsl::ExtensionLowering::Pack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 89 · prototype

```
llvm::Value * hlsl::ExtensionLowering::Pack(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910153"></a>

## hlsl::ExtensionLowering::Resource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 90 · prototype

```
llvm::Value * hlsl::ExtensionLowering::Resource(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910154"></a>

## hlsl::ExtensionLowering::Dxil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 91 · prototype

```
llvm::Value * hlsl::ExtensionLowering::Dxil(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910155"></a>

## hlsl::ExtensionLowering::CustomResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 92 · prototype

```
llvm::Value * hlsl::ExtensionLowering::CustomResource(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910156"></a>

## hlsl::ExtensionLowering::Custom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperationLowerExtension.h, строка 93 · prototype

```
llvm::Value * hlsl::ExtensionLowering::Custom(llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910157"></a>

## hlsl::GetHLOpcodeGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 138 · prototype

```
HLOpcodeGroup hlsl::GetHLOpcodeGroup(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910158"></a>

## hlsl::GetHLOpcodeGroupByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 139 · prototype

```
HLOpcodeGroup hlsl::GetHLOpcodeGroupByName(const llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910159"></a>

## hlsl::GetHLOpcodeGroupNameByAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 140 · prototype

```
llvm::StringRef hlsl::GetHLOpcodeGroupNameByAttr(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910160"></a>

## hlsl::GetHLLowerStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 141 · prototype

```
llvm::StringRef hlsl::GetHLLowerStrategy(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910161"></a>

## hlsl::GetHLOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 142 · prototype

```
unsigned hlsl::GetHLOpcode(const llvm::CallInst * CI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910162"></a>

## hlsl::GetRowMajorOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 143 · prototype

```
unsigned hlsl::GetRowMajorOpcode(HLOpcodeGroup group,unsigned opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910163"></a>

## hlsl::SetHLLowerStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 144 · prototype

```
void hlsl::SetHLLowerStrategy(llvm::Function * F,llvm::StringRef S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910164"></a>

## hlsl::SetHLWaveSensitive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 146 · prototype

```
void hlsl::SetHLWaveSensitive(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910165"></a>

## hlsl::IsHLWaveSensitive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 147 · prototype

```
bool hlsl::IsHLWaveSensitive(llvm::Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910166"></a>

## hlsl::GetUnsignedOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 150 · prototype

```
unsigned hlsl::GetUnsignedOpcode(unsigned opcode)
```

Комментарий исходника

```
For intrinsic opcode.
```

<a id="sym-1910167"></a>

## hlsl::HasUnsignedOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 152 · prototype

```
bool hlsl::HasUnsignedOpcode(HLBinaryOpcode opcode)
```

Комментарий исходника

```
For HLBinaryOpcode.
```

<a id="sym-1910168"></a>

## hlsl::GetUnsignedOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 153 · prototype

```
HLBinaryOpcode hlsl::GetUnsignedOpcode(HLBinaryOpcode opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910169"></a>

## hlsl::GetHLOpcodeGroupName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 155 · prototype

```
llvm::StringRef hlsl::GetHLOpcodeGroupName(HLOpcodeGroup op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910170"></a>

## hlsl::GetOrCreateHLFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 453 · prototype

```
llvm::Function * hlsl::GetOrCreateHLFunction(llvm::Module & M,llvm::FunctionType * funcTy,HLOpcodeGroup group,unsigned opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910171"></a>

## hlsl::GetOrCreateHLFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 456 · prototype

```
llvm::Function * hlsl::GetOrCreateHLFunction(llvm::Module & M,llvm::FunctionType * funcTy,HLOpcodeGroup group,llvm::StringRef * groupName,llvm::StringRef * fnName,unsigned opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910172"></a>

## hlsl::GetOrCreateHLFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 462 · prototype

```
llvm::Function * hlsl::GetOrCreateHLFunction(llvm::Module & M,llvm::FunctionType * funcTy,HLOpcodeGroup group,unsigned opcode,const llvm::AttributeSet & attribs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910173"></a>

## hlsl::GetOrCreateHLFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 466 · prototype

```
llvm::Function * hlsl::GetOrCreateHLFunction(llvm::Module & M,llvm::FunctionType * funcTy,HLOpcodeGroup group,llvm::StringRef * groupName,llvm::StringRef * fnName,unsigned opcode,const llvm::AttributeSet & attribs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910174"></a>

## hlsl::GetOrCreateHLFunctionWithBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 473 · prototype

```
llvm::Function * hlsl::GetOrCreateHLFunctionWithBody(llvm::Module & M,llvm::FunctionType * funcTy,HLOpcodeGroup group,unsigned opcode,llvm::StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910175"></a>

## hlsl::callHLFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 479 · prototype

```
llvm::Value * hlsl::callHLFunction(llvm::Module & Module,HLOpcodeGroup OpcodeGroup,unsigned Opcode,llvm::Type * RetTy,llvm::ArrayRef<llvm::Value * > Args,const llvm::AttributeSet & attribs,llvm::IRBuilder<> & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910176"></a>

## hlsl::callHLFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLOperations.h, строка 485 · prototype

```
llvm::Value * hlsl::callHLFunction(llvm::Module & Module,HLOpcodeGroup OpcodeGroup,unsigned Opcode,llvm::Type * RetTy,llvm::ArrayRef<llvm::Value * > Args,llvm::IRBuilder<> & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910177"></a>

## hlsl::HLResource::HLResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLResource.h, строка 25 · prototype

```
hlsl::HLResource::HLResource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910178"></a>

## hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::SemanticDefineError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 51 · function

```
hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::SemanticDefineError(unsigned location,Level level,const std::string & message)
```

AST · строки 51–53

```
53 Инициализирует — : m_location(location), m_level(level), m_message(message)
53 Пустое тело функции.
```

<a id="sym-1910179"></a>

## hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::Location

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 55 · function

```
unsigned hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::Location() const
```

AST · строки 55–55

```
55 Возвращает m_location
```

<a id="sym-1910180"></a>

## hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::IsWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 56 · function

```
bool hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::IsWarning() const
```

Результат определяет оператор == для левого операнда m_level и правого операнда Level::Warning.

AST · строки 56–56

```
56 Возвращает m_level == Level::Warning
```

<a id="sym-1910181"></a>

## hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::Message

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 57 · function

```
const std::string & hlsl::HLSLExtensionsCodegenHelper::SemanticDefineError::Message() const
```

Границы Ctags · строки 57–57

```
57 Возвращает m_message
```

<a id="sym-1910182"></a>

## hlsl::HLSLExtensionsCodegenHelper::WriteSemanticDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 68 · prototype

```
void hlsl::HLSLExtensionsCodegenHelper::WriteSemanticDefines(llvm::Module * M)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910183"></a>

## hlsl::HLSLExtensionsCodegenHelper::UpdateCodeGenOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 69 · prototype

```
void hlsl::HLSLExtensionsCodegenHelper::UpdateCodeGenOptions(clang::CodeGenOptions & CGO)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910184"></a>

## hlsl::HLSLExtensionsCodegenHelper::IsOptionEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 72 · prototype

```
bool hlsl::HLSLExtensionsCodegenHelper::IsOptionEnabled(hlsl::options::Toggle toggle)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910185"></a>

## hlsl::HLSLExtensionsCodegenHelper::GetIntrinsicName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 75 · prototype

```
std::string hlsl::HLSLExtensionsCodegenHelper::GetIntrinsicName(unsigned opcode)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910186"></a>

## hlsl::HLSLExtensionsCodegenHelper::GetDxilOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 81 · prototype

```
bool hlsl::HLSLExtensionsCodegenHelper::GetDxilOpcode(unsigned opcode,OP::OpCode & dxilOpcode)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910187"></a>

## hlsl::HLSLExtensionsCodegenHelper::GetCustomRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 92 · prototype

```
CustomRootSignature::Status hlsl::HLSLExtensionsCodegenHelper::GetCustomRootSignature(CustomRootSignature * out)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910188"></a>

## hlsl::HLSLExtensionsCodegenHelper::~HLSLExtensionsCodegenHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLSLExtensionsCodegenHelper.h, строка 95 · function

```
hlsl::HLSLExtensionsCodegenHelper::~HLSLExtensionsCodegenHelper()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1910189"></a>

## hlsl::hlutil::PointerStatus::analyze

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLUtil.h, строка 83 · prototype

```
void hlsl::hlutil::PointerStatus::analyze(DxilTypeSystem & typeSys,bool bStructElt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910190"></a>

## hlsl::hlutil::PointerStatus::PointerStatus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLUtil.h, строка 85 · prototype

```
hlsl::hlutil::PointerStatus::PointerStatus(llvm::Value * ptr,unsigned size,bool bLdStOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910191"></a>

## hlsl::hlutil::PointerStatus::MarkAsStored

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLUtil.h, строка 86 · prototype

```
void hlsl::hlutil::PointerStatus::MarkAsStored()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910192"></a>

## hlsl::hlutil::PointerStatus::MarkAsLoaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLUtil.h, строка 87 · prototype

```
void hlsl::hlutil::PointerStatus::MarkAsLoaded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910193"></a>

## hlsl::hlutil::PointerStatus::HasStored

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLUtil.h, строка 88 · prototype

```
bool hlsl::hlutil::PointerStatus::HasStored()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910194"></a>

## hlsl::hlutil::PointerStatus::HasLoaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/HLUtil.h, строка 89 · prototype

```
bool hlsl::hlutil::PointerStatus::HasLoaded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910195"></a>

## hlsl::__anond749a2500111::ComponentMask::ComponentMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 20 · function

```
hlsl::__anond749a2500111::ComponentMask::ComponentMask()
```

AST · строки 20–20

```
20 Инициализирует — : PSVComponentMask(Data, 0)
20 Вызывает memset(Data, 0, sizeof(Data))
```

<a id="sym-1910196"></a>

## hlsl::__anond749a2500111::ComponentMask::ComponentMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 21 · function

```
hlsl::__anond749a2500111::ComponentMask::ComponentMask(const ComponentMask & other)
```

AST · строки 21–24

```
22 Инициализирует — : PSVComponentMask(Data, other.NumVectors)
23 Записывает в *this значение other
```

<a id="sym-1910197"></a>

## hlsl::__anond749a2500111::ComponentMask::ComponentMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 25 · function

```
hlsl::__anond749a2500111::ComponentMask::ComponentMask(const PSVComponentMask & other)
```

AST · строки 25–28

```
26 Инициализирует — : PSVComponentMask(Data, other.NumVectors)
27 Записывает в *this значение other
```

<a id="sym-1910198"></a>

## hlsl::__anond749a2500111::ComponentMask::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 29 · function

```
ComponentMask & hlsl::__anond749a2500111::ComponentMask::operator =(const PSVComponentMask & other)
```

Границы Ctags · строки 29–38

```
30 Записывает в NumVectors значение other.NumVectors
31 Если (other.Mask && NumVectors)
32   Вызывает memcpy(Data, other.Mask, sizeof(uint32_t) * PSVComputeMaskDwordsFromVectors(NumVectors))
34 Иначе
35   Вызывает memset(Data, 0, sizeof(Data))
37 Возвращает *this
```

<a id="sym-1910199"></a>

## hlsl::__anond749a2500111::ComponentMask::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 39 · function

```
ComponentMask & hlsl::__anond749a2500111::ComponentMask::operator =(const ComponentMask & other)
```

Границы Ctags · строки 39–42

```
40 Записывает в *this значение (const PSVComponentMask &)other
41 Возвращает *this
```

<a id="sym-1910200"></a>

## hlsl::__anond749a2500111::ComponentMask::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 43 · function

```
ComponentMask & hlsl::__anond749a2500111::ComponentMask::operator |=(const PSVComponentMask & other)
```

Границы Ctags · строки 43–47

```
44 Записывает в NumVectors значение std::max(NumVectors, other.NumVectors)
45 Вызывает PSVComponentMask::operator|=(other)
46 Возвращает *this
```

<a id="sym-1910201"></a>

## hlsl::__anond749a2500111::InitElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 50 · function

```
void hlsl::__anond749a2500111::InitElement(DxilSignatureAllocator::DummyElement & eOut,const PSVSignatureElement & eIn,DXIL::SigPointKind sigPoint)
```

AST · строки 50–66

```
53 Записывает в eOut.rows значение eIn.GetRows()
54 Записывает в eOut.cols значение eIn.GetCols()
55 Записывает в eOut.row значение eIn.GetStartRow()
56 Записывает в eOut.col значение eIn.GetStartCol()
57 Записывает в eOut.kind значение (DXIL::SemanticKind)eIn.GetSemanticKind()
58 Записывает в eOut.interpolation значение (DXIL::InterpolationMode)eIn.GetInterpolationMode()
59 Записывает в eOut.interpretation значение SigPoint::GetInterpretation(eOut.kind, sigPoint, 6, 1)
60 Записывает в eOut.indexFlags значение eIn.GetDynamicIndexMask()
64 Если (eOut.interpretation == DXIL::SemanticInterpretationKind::TessFactor)
65   Записывает в eOut.indexFlags значение (1 << eOut.cols) - 1
```

<a id="sym-1910202"></a>

## hlsl::__anond749a2500111::CopyElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 69 · function

```
void hlsl::__anond749a2500111::CopyElements(ElementVec & outElements,DXIL::SigPointKind sigPoint,unsigned numElements,unsigned streamIndex,std::function<PSVSignatureElement (unsigned)> getElement)
```

AST · строки 69–82

```
72 Вызывает outElements.clear()
73 Вызывает outElements.reserve(numElements)
74 Цикл — for (unsigned i = 0; i < numElements; i++)
75   Объявляет — auto inEl = getElement(i);
76   Если (!inEl.IsAllocated() || inEl.GetOutputStream() != streamIndex)
77     Переходит к следующей итерации — continue;
78   Вызывает outElements.emplace_back(i)
79   Объявляет — DxilSignatureAllocator::DummyElement &el = outElements.back();
80   Вызывает InitElement(el, inEl, sigPoint)
```

<a id="sym-1910203"></a>

## hlsl::__anond749a2500111::AddViewIDElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 84 · function

```
void hlsl::__anond749a2500111::AddViewIDElements(ElementVec & outElements,ElementVec & inElements,PSVComponentMask & mask,unsigned viewIDCount)
```

AST · строки 84–119

```
87 Цикл — for (unsigned adding = 0; adding < 2; adding++)
88   Объявляет — uint32_t numElements = 0;
89   Перебор — for (auto &E : inElements)
90     Цикл — for (uint32_t row = 0; row < E.rows; row++)
91       Цикл — for (uint32_t col = 0; col < E.cols; col++)
92         Объявляет — bool bDynIndex = E.indexFlags & (1 << col);
93         Если (row > 0 && bDynIndex)
94           Переходит к следующей итерации — continue;
95         Если (adding)
96           Объявляет — uint32_t componentIndex = (E.GetStartRow() + row) * 4 + E.GetStartCol() + col;
98           Объявляет — DxilSignatureAllocator::DummyElement NE(E.id);
99           Записывает в NE.kind значение E.kind
100           Записывает в NE.interpolation значение E.interpolation
102           Записывает в NE.interpretation значение DXIL::SemanticInterpretationKind::Arb
103           Записывает в NE.rows значение bDynIndex ? E.GetRows() : 1
104           Цикл — for (uint32_t indexedRow = 0; indexedRow < NE.rows; indexedRow++)
105             Если (mask.Get(componentIndex + (4 * indexedRow)))
106               Обновляет NE.rows операцией *= с viewIDCount
107               Выходит из ближайшего цикла или switch — break;
110           Вызывает outElements.push_back(NE)
112         Операция — numElements++
116   Если (!adding)
117     Вызывает outElements.reserve(numElements)
```

<a id="sym-1910204"></a>

## hlsl::__anond749a2500111::CheckFit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 121 · function

```
bool hlsl::__anond749a2500111::CheckFit(ElementVec & elements)
```

AST · строки 121–138

```
122 Объявляет — std::vector<DxilSignatureAllocator::PackElement *> packElements;
123 Вызывает packElements.reserve(elements.size())
124 Перебор — for (auto &E : elements)
125   Вызывает packElements.push_back(&E)
130 Объявляет — DxilSignatureAllocator alloc(32, true);
131 Вызывает alloc.SetIgnoreIndexing(true)
132 Вызывает alloc.PackOptimized(packElements, 0, 32)
133 Перебор — for (auto &E : elements)
134   Если (!E.IsAllocated())
135     Возвращает false
137 Возвращает true
```

<a id="sym-1910205"></a>

## hlsl::__anond749a2500111::CheckMaxVertexCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 140 · function

```
bool hlsl::__anond749a2500111::CheckMaxVertexCount(const ElementVec & elements,unsigned maxVertexCount)
```

AST · строки 140–147

```
142 Объявляет — unsigned numComponents = 0;
143 Перебор — for (auto &E : elements)
144   Обновляет numComponents операцией += с E.GetRows() * E.GetCols()
145 Возвращает numComponents <= 1024 && maxVertexCount <= 1024 && numComponents * maxVertexCount <= 1024
```

<a id="sym-1910206"></a>

## hlsl::__anond749a2500111::MergeElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 149 · function

```
bool hlsl::__anond749a2500111::MergeElements(const ElementVec & priorElements,ElementVec & inputElements,uint32_t & numVectors,unsigned & mismatchElementId)
```

AST · строки 149–184

```
152 Вызывает inputElements.reserve(std::max(priorElements.size(), inputElements.size()))
153 Объявляет — unsigned minElements = (unsigned)std::min(priorElements.size(), inputElements.size());
155 Цикл — for (unsigned i = 0; i < minElements; i++)
156   Объявляет — const DxilSignatureAllocator::DummyElement &priorEl = priorElements[i];
157   Объявляет — DxilSignatureAllocator::DummyElement &inputEl = inputElements[i];
159   Если (priorEl.rows != inputEl.rows || priorEl.cols != inputEl.cols || priorEl.row != inputEl.row || priorEl.col != inputEl.col || priorEl.kind != inputEl.kind || // don't care about interpolation since normal signature matching // ignores it: priorEl.interpolation != inputEl.interpolation || priorEl.interpretation != inputEl.interpretation)
165     Записывает в mismatchElementId значение inputEl.id
166     Возвращает false
169   Обновляет inputEl.indexFlags операцией |= с priorEl.indexFlags
173 Цикл — for (unsigned i = (unsigned)inputElements.size(); i < (unsigned)priorElements.size(); i++)
175   Вызывает inputElements.push_back(priorElements[i])
179 Цикл — for (unsigned i = 0; i < inputElements.size(); i++)
180   Объявляет — DxilSignatureAllocator::DummyElement &inputEl = inputElements[i];
181   Записывает в numVectors значение std::max(numVectors, inputEl.row + inputEl.rows)
183 Возвращает true
```

<a id="sym-1910207"></a>

## hlsl::__anond749a2500111::PropagateMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 186 · function

```
void hlsl::__anond749a2500111::PropagateMask(const ComponentMask & priorMask,ElementVec & inputElements,ComponentMask & outMask,std::function<PSVComponentMask (unsigned)> getMask)
```

AST · строки 186–203

```
190 Перебор — for (auto &E : inputElements)
191   Цикл — for (unsigned row = 0; row < E.GetRows(); row++)
192     Цикл — for (unsigned col = 0; col < E.GetCols(); col++)
193       Объявляет — uint32_t componentIndex = (E.GetStartRow() + row) * 4 + E.GetStartCol() + col;
196       Если (priorMask.Get(componentIndex))
198         Обновляет outMask операцией |= с getMask(componentIndex)
```

<a id="sym-1910208"></a>

## hlsl::__anond749a2500111::DetectViewIDDependentTessFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 205 · function

```
bool hlsl::__anond749a2500111::DetectViewIDDependentTessFactor(const ElementVec & pcElements,ComponentMask & mask)
```

AST · строки 205–221

```
207 Перебор — for (auto &E : pcElements)
208   Если (E.GetKind() == DXIL::SemanticKind::TessFactor || E.GetKind() == DXIL::SemanticKind::InsideTessFactor)
210     Цикл — for (unsigned row = 0; row < E.GetRows(); row++)
211       Цикл — for (unsigned col = 0; col < E.GetCols(); col++)
212         Объявляет — uint32_t componentIndex = (E.GetStartRow() + row) * 4 + E.GetStartCol() + col;
214         Если (mask.Get(componentIndex))
215           Возвращает true
220 Возвращает false
```

<a id="sym-1910209"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ClearPriorState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 231 · function

```
void hlsl::__anond749a2500111::ViewIDValidator_impl::ClearPriorState()
```

AST · строки 231–236

```
232 Записывает в m_PriorOutputMask значение ComponentMask()
233 Записывает в m_PriorPCMask значение ComponentMask()
234 Вызывает m_PriorOutputSignature.clear()
235 Вызывает m_PriorPCSignature.clear()
```

<a id="sym-1910210"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ViewIDValidator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 239 · function

```
hlsl::__anond749a2500111::ViewIDValidator_impl::ViewIDValidator_impl(unsigned viewIDCount,unsigned gsRastStreamIndex)
```

AST · строки 239–241

```
240 Инициализирует — : m_PriorOutputMask(), m_ViewIDCount(viewIDCount), m_GSRastStreamIndex(gsRastStreamIndex)
241 Пустое тело функции.
```

<a id="sym-1910211"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::~ViewIDValidator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 242 · function

```
hlsl::__anond749a2500111::ViewIDValidator_impl::~ViewIDValidator_impl()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-1910212"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 243 · function

```
Result hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage(const DxilPipelineStateValidation & PSV,bool bFinalStage,bool bExpandInputOnly,unsigned & mismatchElementId)
```

AST · строки 243–547

```
246 Если (!PSV.GetPSVRuntimeInfo0())
247   Возвращает Result::InvalidPSV
248 Если (!PSV.GetPSVRuntimeInfo1())
249   Возвращает Result::InvalidPSVVersion
251 Выбор ветви — switch (PSV.GetShaderKind())
252   Ветка PSVShaderKind::Vertex
253     Если (bExpandInputOnly)
254       Возвращает Result::InvalidUsage
257     Объявляет — ComponentMask mask(PSV.GetViewIDOutputMask(0));
260     Объявляет — ElementVec outSig;
261     Вызывает CopyElements(outSig, DXIL::SigPointKind::VSOut, PSV.GetSigOutputElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetOutputElement0(i)); })
268     Записывает в m_PriorOutputMask значение mask
271     Записывает в m_PriorOutputSignature значение std::move(outSig)
273     Выходит из ближайшего цикла или switch — break;
275   Ветка PSVShaderKind::Hull
276     Если (bFinalStage)
277       Возвращает Result::InvalidUsage
280     Объявляет — ComponentMask outputMask(PSV.GetViewIDOutputMask(0));
281     Объявляет — ComponentMask pcMask(PSV.GetViewIDPCOutputMask());
284     Объявляет — ElementVec inSig, outSig, pcSig;
285     Вызывает CopyElements(inSig, DXIL::SigPointKind::HSCPIn, PSV.GetSigInputElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetInputElement0(i)); })
291     Если (!MergeElements(m_PriorOutputSignature, inSig, m_PriorOutputMask.NumVectors, mismatchElementId))
293       Возвращает Result::MismatchedSignatures
296     Объявляет — ElementVec viewIDSig;
297     Вызывает AddViewIDElements(viewIDSig, inSig, m_PriorOutputMask, m_ViewIDCount)
300     Если (!CheckFit(viewIDSig))
301       Возвращает Result::InsufficientInputSpace
303     Если (bExpandInputOnly)
304       Вызывает ClearPriorState()
305       Возвращает Result::Success
308     Вызывает CopyElements(outSig, DXIL::SigPointKind::HSCPOut, PSV.GetSigOutputElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetOutputElement0(i)); })
313     Вызывает CopyElements(pcSig, DXIL::SigPointKind::PCOut, PSV.GetSigPatchConstOrPrimElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement( PSV.GetPatchConstOrPrimElement0(i)); })
321     Если (PSV.GetInputToOutputTable(0).IsValid())
322       Вызывает PropagateMask(m_PriorOutputMask, inSig, outputMask, [&](unsigned i) -> PSVComponentMask { return PSV.GetInputToOutputTable(0).GetMaskForInput(i); })
327     Если (PSV.GetInputToPCOutputTable().IsValid())
328       Вызывает PropagateMask(m_PriorOutputMask, inSig, pcMask, [&](unsigned i) -> PSVComponentMask { return PSV.GetInputToPCOutputTable().GetMaskForInput(i); })
335     Записывает в m_PriorOutputMask значение outputMask
336     Записывает в m_PriorPCMask значение pcMask
339     Записывает в m_PriorOutputSignature значение std::move(outSig)
340     Записывает в m_PriorPCSignature значение std::move(pcSig)
342     Если (DetectViewIDDependentTessFactor(pcSig, pcMask))
343       Возвращает Result::SuccessWithViewIDDependentTessFactor
346     Выходит из ближайшего цикла или switch — break;
348   Ветка PSVShaderKind::Domain
350     Объявляет — ComponentMask mask(PSV.GetViewIDOutputMask(0));
353     Объявляет — ElementVec inSig, pcSig, outSig;
354     Вызывает CopyElements(inSig, DXIL::SigPointKind::DSCPIn, PSV.GetSigInputElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetInputElement0(i)); })
358     Вызывает CopyElements( pcSig, DXIL::SigPointKind::DSIn, PSV.GetSigPatchConstOrPrimElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetPatchConstOrPrimElement0(i)); })
365     Если (!MergeElements(m_PriorOutputSignature, inSig, m_PriorOutputMask.NumVectors, mismatchElementId))
367       Возвращает Result::MismatchedSignatures
368     Если (!MergeElements(m_PriorPCSignature, pcSig, m_PriorPCMask.NumVectors, mismatchElementId))
370       Возвращает Result::MismatchedPCSignatures
374     Объявляет — ElementVec viewIDSig;
375     Вызывает AddViewIDElements(viewIDSig, inSig, m_PriorOutputMask, m_ViewIDCount)
378     Если (!CheckFit(viewIDSig))
379       Возвращает Result::InsufficientInputSpace
384     Объявляет — ElementVec viewIDSig;
385     Вызывает AddViewIDElements(viewIDSig, pcSig, m_PriorPCMask, m_ViewIDCount)
388     Если (!CheckFit(viewIDSig))
389       Возвращает Result::InsufficientPCSpace
392     Если (bExpandInputOnly)
393       Вызывает ClearPriorState()
394       Возвращает Result::Success
397     Вызывает CopyElements(outSig, DXIL::SigPointKind::DSOut, PSV.GetSigOutputElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetOutputElement0(i)); })
404     Если (PSV.GetInputToOutputTable(0).IsValid())
405       Вызывает PropagateMask(m_PriorOutputMask, inSig, mask, [&](unsigned i) -> PSVComponentMask { return PSV.GetInputToOutputTable(0).GetMaskForInput(i); })
410     Если (PSV.GetPCInputToOutputTable().IsValid())
411       Вызывает PropagateMask(m_PriorPCMask, pcSig, mask, [&](unsigned i) -> PSVComponentMask { return PSV.GetPCInputToOutputTable().GetMaskForInput(i); })
418     Записывает в m_PriorOutputMask значение mask
419     Записывает в m_PriorPCMask значение ComponentMask()
422     Записывает в m_PriorOutputSignature значение std::move(outSig)
423     Вызывает m_PriorPCSignature.clear()
425     Выходит из ближайшего цикла или switch — break;
427   Ветка PSVShaderKind::Geometry
429     Объявляет — ElementVec inSig, outSig[4];
430     Вызывает CopyElements(inSig, DXIL::SigPointKind::GSVIn, PSV.GetSigInputElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetInputElement0(i)); })
436     Если (!MergeElements(m_PriorOutputSignature, inSig, m_PriorOutputMask.NumVectors, mismatchElementId))
438       Возвращает Result::MismatchedSignatures
441     Объявляет — ElementVec viewIDSig;
442     Вызывает AddViewIDElements(viewIDSig, inSig, m_PriorOutputMask, m_ViewIDCount)
445     Если (!CheckFit(viewIDSig))
446       Возвращает Result::InsufficientInputSpace
448     Если (bExpandInputOnly)
449       Вызывает ClearPriorState()
450       Возвращает Result::Success
453     Цикл — for (unsigned streamIndex = 0; streamIndex < 4; streamIndex++)
455       Объявляет — ComponentMask mask(PSV.GetViewIDOutputMask(streamIndex));
457       Вызывает CopyElements(outSig[streamIndex], DXIL::SigPointKind::GSOut, PSV.GetSigOutputElements(), streamIndex, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetOutputElement0(i)); })
463       Если (!outSig[streamIndex].empty())
465         Если (PSV.GetInputToOutputTable(streamIndex).IsValid())
466           Вызывает PropagateMask(m_PriorOutputMask, inSig, mask, [&](unsigned i) -> PSVComponentMask { return PSV.GetInputToOutputTable(streamIndex) .GetMaskForInput(i); })
474         Объявляет — ElementVec viewIDSig;
475         Вызывает AddViewIDElements(viewIDSig, outSig[streamIndex], mask, m_ViewIDCount)
479         Если (!CheckMaxVertexCount(viewIDSig, PSV.GetPSVRuntimeInfo1()->MaxVertexCount))
481           Возвращает Result::InsufficientOutputSpace
482         Если (!CheckFit(viewIDSig))
483           Возвращает Result::InsufficientOutputSpace
487       Если (m_GSRastStreamIndex == streamIndex)
488         Записывает в m_PriorOutputMask значение mask
491     Если (m_GSRastStreamIndex < 4 && !bFinalStage)
492       Записывает в m_PriorOutputSignature значение std::move(outSig[m_GSRastStreamIndex])
493     Иначе
494       Вызывает ClearPriorState()
495       Если (!bFinalStage)
496         Возвращает Result::InvalidUsage
499     Возвращает Result::Success
501   Ветка PSVShaderKind::Pixel
503     Объявляет — ElementVec inSig;
504     Вызывает CopyElements(inSig, DXIL::SigPointKind::PSIn, PSV.GetSigInputElements(), 0, [&](unsigned i) -> PSVSignatureElement { return PSV.GetSignatureElement(PSV.GetInputElement0(i)); })
510     Если (!MergeElements(m_PriorOutputSignature, inSig, m_PriorOutputMask.NumVectors, mismatchElementId))
512       Возвращает Result::MismatchedSignatures
515     Объявляет — ElementVec viewIDSig;
516     Вызывает AddViewIDElements(viewIDSig, inSig, m_PriorOutputMask, m_ViewIDCount)
519     Если (!CheckFit(viewIDSig))
520       Возвращает Result::InsufficientInputSpace
523     Записывает в m_PriorOutputMask значение ComponentMask()
524     Вызывает m_PriorOutputSignature.clear()
527     Возвращает Result::Success
529   Ветка PSVShaderKind::Compute
530   Ветка default
531     Возвращает Result::InvalidUsage
534 Если (bFinalStage)
537   Объявляет — ElementVec viewIDSig;
538   Вызывает AddViewIDElements(viewIDSig, m_PriorOutputSignature, m_PriorOutputMask, m_ViewIDCount)
542   Если (!CheckFit(viewIDSig))
543     Возвращает Result::InsufficientOutputSpace
546 Возвращает Result::Success
```

<a id="sym-1910213"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500202

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 263 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500202(unsigned i)
```

Лямбда AST · строки 263–265

```
263 Захват лямбды — [&]
264 Возвращает PSV.GetSignatureElement(PSV.GetOutputElement0(i))
```

<a id="sym-1910214"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500302

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 286 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500302(unsigned i)
```

Лямбда AST · строки 286–288

```
286 Захват лямбды — [&]
287 Возвращает PSV.GetSignatureElement(PSV.GetInputElement0(i))
```

<a id="sym-1910215"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500402

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 310 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500402(unsigned i)
```

Лямбда AST · строки 310–312

```
310 Захват лямбды — [&]
311 Возвращает PSV.GetSignatureElement(PSV.GetOutputElement0(i))
```

<a id="sym-1910216"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500502

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 315 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500502(unsigned i)
```

Лямбда AST · строки 315–318

```
315 Захват лямбды — [&]
316 Возвращает PSV.GetSignatureElement( PSV.GetPatchConstOrPrimElement0(i))
```

<a id="sym-1910217"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500602

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 323 · function

```
PSVComponentMask hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500602(unsigned i)
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — [&]
324 Возвращает PSV.GetInputToOutputTable(0).GetMaskForInput(i)
```

<a id="sym-1910218"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500702

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 329 · function

```
PSVComponentMask hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500702(unsigned i)
```

Лямбда AST · строки 329–331

```
329 Захват лямбды — [&]
330 Возвращает PSV.GetInputToPCOutputTable().GetMaskForInput(i)
```

<a id="sym-1910219"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500802

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 355 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500802(unsigned i)
```

Лямбда AST · строки 355–357

```
355 Захват лямбды — [&]
356 Возвращает PSV.GetSignatureElement(PSV.GetInputElement0(i))
```

<a id="sym-1910220"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500902

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 360 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500902(unsigned i)
```

Лямбда AST · строки 360–362

```
360 Захват лямбды — [&]
361 Возвращает PSV.GetSignatureElement(PSV.GetPatchConstOrPrimElement0(i))
```

<a id="sym-1910221"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500a02

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 399 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500a02(unsigned i)
```

Лямбда AST · строки 399–401

```
399 Захват лямбды — [&]
400 Возвращает PSV.GetSignatureElement(PSV.GetOutputElement0(i))
```

<a id="sym-1910222"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500b02

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 406 · function

```
PSVComponentMask hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500b02(unsigned i)
```

Лямбда AST · строки 406–408

```
406 Захват лямбды — [&]
407 Возвращает PSV.GetInputToOutputTable(0).GetMaskForInput(i)
```

<a id="sym-1910223"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500c02

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 412 · function

```
PSVComponentMask hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500c02(unsigned i)
```

Лямбда AST · строки 412–414

```
412 Захват лямбды — [&]
413 Возвращает PSV.GetPCInputToOutputTable().GetMaskForInput(i)
```

<a id="sym-1910224"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500d02

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 431 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500d02(unsigned i)
```

Лямбда AST · строки 431–433

```
431 Захват лямбды — [&]
432 Возвращает PSV.GetSignatureElement(PSV.GetInputElement0(i))
```

<a id="sym-1910225"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500e02

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 459 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500e02(unsigned i)
```

Лямбда AST · строки 459–461

```
459 Захват лямбды — [&]
460 Возвращает PSV.GetSignatureElement(PSV.GetOutputElement0(i))
```

<a id="sym-1910226"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500f02

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 467 · function

```
PSVComponentMask hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2500f02(unsigned i)
```

Лямбда AST · строки 467–470

```
467 Захват лямбды — [&]
468 Возвращает PSV.GetInputToOutputTable(streamIndex) .GetMaskForInput(i)
```

<a id="sym-1910227"></a>

## hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2501002

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 505 · function

```
PSVSignatureElement hlsl::__anond749a2500111::ViewIDValidator_impl::ValidateStage::__anond749a2501002(unsigned i)
```

Лямбда AST · строки 505–507

```
505 Захват лямбды — [&]
506 Возвращает PSV.GetSignatureElement(PSV.GetInputElement0(i))
```

<a id="sym-1910228"></a>

## hlsl::NewViewIDValidator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HLSL/ViewIDPipelineValidation.inl, строка 552 · function

```
ViewIDValidator * hlsl::NewViewIDValidator(unsigned viewIDCount,unsigned gsRastStreamIndex)
```

AST · строки 552–555

```
554 Возвращает new ViewIDValidator_impl(viewIDCount, gsRastStreamIndex)
```

<a id="sym-1910229"></a>

## hlsl::HasUnsignedIntrinsicOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HlslIntrinsicOp.h, строка 395 · function

```
bool hlsl::HasUnsignedIntrinsicOpcode(IntrinsicOp opcode)
```

AST · строки 395–423

```
396 Выбор ветви — switch (opcode)
397   Ветка IntrinsicOp::IOP_InterlockedMax
398   Ветка IntrinsicOp::IOP_InterlockedMin
399   Ветка IntrinsicOp::IOP_WaveActiveMax
400   Ветка IntrinsicOp::IOP_WaveActiveMin
401   Ветка IntrinsicOp::IOP_WaveActiveProduct
402   Ветка IntrinsicOp::IOP_WaveActiveSum
403   Ветка IntrinsicOp::IOP_WaveMultiPrefixProduct
404   Ветка IntrinsicOp::IOP_WaveMultiPrefixSum
405   Ветка IntrinsicOp::IOP_WavePrefixProduct
406   Ветка IntrinsicOp::IOP_WavePrefixSum
407   Ветка IntrinsicOp::IOP_abs
408   Ветка IntrinsicOp::IOP_clamp
409   Ветка IntrinsicOp::IOP_firstbithigh
410   Ветка IntrinsicOp::IOP_mad
411   Ветка IntrinsicOp::IOP_max
412   Ветка IntrinsicOp::IOP_min
413   Ветка IntrinsicOp::IOP_mul
414   Ветка IntrinsicOp::IOP_sign
415   Ветка IntrinsicOp::MOP_InterlockedMax
416   Ветка IntrinsicOp::MOP_InterlockedMax64
417   Ветка IntrinsicOp::MOP_InterlockedMin
418   Ветка IntrinsicOp::MOP_InterlockedMin64
419     Возвращает true
420   Ветка default
421     Возвращает false
```

<a id="sym-1910230"></a>

## hlsl::GetUnsignedIntrinsicOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/HlslIntrinsicOp.h, строка 424 · function

```
unsigned hlsl::GetUnsignedIntrinsicOpcode(IntrinsicOp opcode)
```

AST · строки 424–473

```
425 Выбор ветви — switch (opcode)
426   Ветка IntrinsicOp::IOP_InterlockedMax
427     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_InterlockedUMax)
428   Ветка IntrinsicOp::IOP_InterlockedMin
429     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_InterlockedUMin)
430   Ветка IntrinsicOp::IOP_WaveActiveMax
431     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WaveActiveUMax)
432   Ветка IntrinsicOp::IOP_WaveActiveMin
433     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WaveActiveUMin)
434   Ветка IntrinsicOp::IOP_WaveActiveProduct
435     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WaveActiveUProduct)
436   Ветка IntrinsicOp::IOP_WaveActiveSum
437     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WaveActiveUSum)
438   Ветка IntrinsicOp::IOP_WaveMultiPrefixProduct
439     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WaveMultiPrefixUProduct)
440   Ветка IntrinsicOp::IOP_WaveMultiPrefixSum
441     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WaveMultiPrefixUSum)
442   Ветка IntrinsicOp::IOP_WavePrefixProduct
443     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WavePrefixUProduct)
444   Ветка IntrinsicOp::IOP_WavePrefixSum
445     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_WavePrefixUSum)
446   Ветка IntrinsicOp::IOP_abs
447     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_uabs)
448   Ветка IntrinsicOp::IOP_clamp
449     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_uclamp)
450   Ветка IntrinsicOp::IOP_firstbithigh
451     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_ufirstbithigh)
452   Ветка IntrinsicOp::IOP_mad
453     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_umad)
454   Ветка IntrinsicOp::IOP_max
455     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_umax)
456   Ветка IntrinsicOp::IOP_min
457     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_umin)
458   Ветка IntrinsicOp::IOP_mul
459     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_umul)
460   Ветка IntrinsicOp::IOP_sign
461     Возвращает static_cast<unsigned>(IntrinsicOp::IOP_usign)
462   Ветка IntrinsicOp::MOP_InterlockedMax
463     Возвращает static_cast<unsigned>(IntrinsicOp::MOP_InterlockedUMax)
464   Ветка IntrinsicOp::MOP_InterlockedMax64
465     Возвращает static_cast<unsigned>(IntrinsicOp::MOP_InterlockedUMax)
466   Ветка IntrinsicOp::MOP_InterlockedMin
467     Возвращает static_cast<unsigned>(IntrinsicOp::MOP_InterlockedUMin)
468   Ветка IntrinsicOp::MOP_InterlockedMin64
469     Возвращает static_cast<unsigned>(IntrinsicOp::MOP_InterlockedUMin)
470   Ветка default
471     Возвращает static_cast<unsigned>(opcode)
```

<a id="sym-1910231"></a>

## hlsl::DxcLangExtensionsCommonHelper::RegisterIntoVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 40 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::RegisterIntoVector(LPCWSTR name,llvm::SmallVector<std::string,2> & here)
```

AST с фрагментами · строки 40–51

```
41 Фрагмент с неоднозначным синтаксисом — try { IFTPTR(name); std::string s; if (!Unicode::WideToUTF8String(name, &s)) { throw ::hlsl::Exception(E_INVALIDARG); } here.push_back(s); return S_OK; }
50 Вызывает CATCH_CPP_RETURN_HRESULT()
```

<a id="sym-1910232"></a>

## hlsl::DxcLangExtensionsCommonHelper::RegisterIntoSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 54 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::RegisterIntoSet(LPCWSTR name,llvm::SetVector<std::string> & here)
```

AST с фрагментами · строки 54–65

```
55 Фрагмент с неоднозначным синтаксисом — try { IFTPTR(name); std::string s; if (!Unicode::WideToUTF8String(name, &s)) { throw ::hlsl::Exception(E_INVALIDARG); } here.insert(s); return S_OK; }
64 Вызывает CATCH_CPP_RETURN_HRESULT()
```

<a id="sym-1910233"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetSemanticDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 68 · function

```
const llvm::SmallVector<std::string,2> & hlsl::DxcLangExtensionsCommonHelper::GetSemanticDefines() const
```

Границы Ctags · строки 68–70

```
69 Возвращает m_semanticDefines
```

<a id="sym-1910234"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetSemanticDefineExclusions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 71 · function

```
const llvm::SmallVector<std::string,2> & hlsl::DxcLangExtensionsCommonHelper::GetSemanticDefineExclusions() const
```

Границы Ctags · строки 71–73

```
72 Возвращает m_semanticDefineExclusions
```

<a id="sym-1910235"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetNonOptSemanticDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 74 · function

```
const llvm::SetVector<std::string> & hlsl::DxcLangExtensionsCommonHelper::GetNonOptSemanticDefines() const
```

Границы Ctags · строки 74–76

```
75 Возвращает m_nonOptSemanticDefines
```

<a id="sym-1910236"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 77 · function

```
const llvm::SmallVector<std::string,2> & hlsl::DxcLangExtensionsCommonHelper::GetDefines() const
```

Границы Ctags · строки 77–79

```
78 Возвращает m_defines
```

<a id="sym-1910237"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetIntrinsicTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 80 · function

```
llvm::SmallVector<CComPtr<IDxcIntrinsicTable>,2> & hlsl::DxcLangExtensionsCommonHelper::GetIntrinsicTables()
```

Границы Ctags · строки 80–82

```
81 Возвращает m_intrinsicTables
```

<a id="sym-1910238"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetSemanticDefineMetadataName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 83 · function

```
const std::string & hlsl::DxcLangExtensionsCommonHelper::GetSemanticDefineMetadataName()
```

Границы Ctags · строки 83–85

```
84 Возвращает m_semanticDefineMetaDataName
```

<a id="sym-1910239"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 86 · function

```
const std::string & hlsl::DxcLangExtensionsCommonHelper::GetTargetTriple()
```

Границы Ctags · строки 86–86

```
86 Возвращает m_targetTriple
```

<a id="sym-1910240"></a>

## hlsl::DxcLangExtensionsCommonHelper::RegisterSemanticDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 88 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::RegisterSemanticDefine(LPCWSTR name)
```

Возвращает результат RegisterIntoVector с аргументами name, m_semanticDefines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает RegisterIntoVector(name, m_semanticDefines)
```

<a id="sym-1910241"></a>

## hlsl::DxcLangExtensionsCommonHelper::RegisterSemanticDefineExclusion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 92 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::RegisterSemanticDefineExclusion(LPCWSTR name)
```

Возвращает результат RegisterIntoVector с аргументами name, m_semanticDefineExclusions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает RegisterIntoVector(name, m_semanticDefineExclusions)
```

<a id="sym-1910242"></a>

## hlsl::DxcLangExtensionsCommonHelper::RegisterNonOptSemanticDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 96 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::RegisterNonOptSemanticDefine(LPCWSTR name)
```

Возвращает результат RegisterIntoSet с аргументами name, m_nonOptSemanticDefines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает RegisterIntoSet(name, m_nonOptSemanticDefines)
```

<a id="sym-1910243"></a>

## hlsl::DxcLangExtensionsCommonHelper::RegisterDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 100 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::RegisterDefine(LPCWSTR name)
```

Возвращает результат RegisterIntoVector с аргументами name, m_defines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает RegisterIntoVector(name, m_defines)
```

<a id="sym-1910244"></a>

## hlsl::DxcLangExtensionsCommonHelper::RegisterIntrinsicTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 104 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::RegisterIntrinsicTable(IDxcIntrinsicTable * pTable)
```

AST с фрагментами · строки 104–123

```
105 Фрагмент с неоднозначным синтаксисом — try { IFTPTR(pTable); LPCSTR tableName = nullptr; IFT(pTable->GetTableName(&tableName)); IFTPTR(tableName); IFTARG(strcmp(tableName, "op") != 0); // "op" is reserved for builtin intrinsics for (auto &&table : m_intrinsicTables) { LPCSTR otherTableName = nullptr; IFT(table->GetTableName(&otherTableName)); IFTPTR(otherTableName); IFTARG(strcmp(tableName, otherTableName) != 0); // Added a duplicate table name } m_intrinsicTables.push_back(pTable); return S_OK; }
122 Вызывает CATCH_CPP_RETURN_HRESULT()
```

<a id="sym-1910245"></a>

## hlsl::DxcLangExtensionsCommonHelper::SetSemanticDefineValidator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 128 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::SetSemanticDefineValidator(IDxcSemanticDefineValidator * pValidator)
```

AST · строки 128–134

```
129 Если (pValidator == nullptr)
130   Возвращает E_POINTER
132 Записывает в m_semanticDefineValidator значение pValidator
133 Возвращает S_OK
```

<a id="sym-1910246"></a>

## hlsl::DxcLangExtensionsCommonHelper::SetSemanticDefineMetaDataName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 136 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::SetSemanticDefineMetaDataName(LPCSTR name)
```

AST с фрагментами · строки 136–142

```
137 Фрагмент с неоднозначным синтаксисом — try { m_semanticDefineMetaDataName = name; return S_OK; }
141 Вызывает CATCH_CPP_RETURN_HRESULT()
```

<a id="sym-1910247"></a>

## hlsl::DxcLangExtensionsCommonHelper::SetTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 144 · function

```
HRESULT STDMETHODCALLTYPE hlsl::DxcLangExtensionsCommonHelper::SetTargetTriple(LPCSTR triple)
```

AST с фрагментами · строки 144–150

```
145 Фрагмент с неоднозначным синтаксисом — try { m_targetTriple = triple; return S_OK; }
149 Вызывает CATCH_CPP_RETURN_HRESULT()
```

<a id="sym-1910248"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetIntrinsicName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 153 · function

```
std::string hlsl::DxcLangExtensionsCommonHelper::GetIntrinsicName(UINT opcode)
```

AST · строки 153–162

```
154 Объявляет — LPCSTR pName = "";
155 Перебор — for (IDxcIntrinsicTable *table : m_intrinsicTables)
156   Если (SUCCEEDED(table->GetIntrinsicName(opcode, &pName)))
157     Возвращает pName
161 Возвращает ""
```

<a id="sym-1910249"></a>

## hlsl::DxcLangExtensionsCommonHelper::GetDxilOpCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 166 · function

```
bool hlsl::DxcLangExtensionsCommonHelper::GetDxilOpCode(UINT opcode,UINT & dxilOpcode)
```

AST · строки 166–173

```
167 Перебор — for (IDxcIntrinsicTable *table : m_intrinsicTables)
168   Если (SUCCEEDED(table->GetDxilOpCode(opcode, &dxilOpcode)))
169     Возвращает true
172 Возвращает false
```

<a id="sym-1910250"></a>

## hlsl::DxcLangExtensionsCommonHelper::SemanticDefineValidationResult::HasError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 182 · function

```
bool hlsl::DxcLangExtensionsCommonHelper::SemanticDefineValidationResult::HasError()
```

AST · строки 182–182

```
182 Возвращает Error.size() > 0
```

<a id="sym-1910251"></a>

## hlsl::DxcLangExtensionsCommonHelper::SemanticDefineValidationResult::HasWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 183 · function

```
bool hlsl::DxcLangExtensionsCommonHelper::SemanticDefineValidationResult::HasWarning()
```

AST · строки 183–183

```
183 Возвращает Warning.size() > 0
```

<a id="sym-1910252"></a>

## hlsl::DxcLangExtensionsCommonHelper::SemanticDefineValidationResult::Success

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 185 · function

```
SemanticDefineValidationResult hlsl::DxcLangExtensionsCommonHelper::SemanticDefineValidationResult::Success()
```

Возвращает результат SemanticDefineValidationResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает SemanticDefineValidationResult()
```

<a id="sym-1910253"></a>

## hlsl::DxcLangExtensionsCommonHelper::ValidateSemanticDefine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 193 · function

```
SemanticDefineValidationResult hlsl::DxcLangExtensionsCommonHelper::ValidateSemanticDefine(const std::string & name,const std::string & value)
```

AST · строки 193–241

```
194 Если (!m_semanticDefineValidator)
195   Возвращает SemanticDefineValidationResult::Success()
199 Объявляет — CComPtr<IDxcBlobEncoding> pError;
200 Объявляет — CComPtr<IDxcBlobEncoding> pWarning;
201 Объявляет — std::string error;
202 Объявляет — std::string warning;
205 Объявляет — HRESULT result = m_semanticDefineValidator->GetSemanticDefineWarningsAndErrors( name.c_str(), value.c_str(), &pWarning, &pError);
209 Если (FAILED(result))
213   Записывает в error значение "failed to run semantic define validator for: "
214   Вызывает error.append(name)
215   Вызывает error.append("=")
216   Вызывает error.append(value)
217   Возвращает SemanticDefineValidationResult{warning, error}
221 Объявляет — auto GetErrorAsString = [&name](const CComPtr<IDxcBlobEncoding> &pBlobString) -> std::string { CComPtr<IDxcBlobUtf8> pUTF8BlobStr; if (SUCCEEDED(hlsl::DxcGetBlobAsUtf8( pBlobString, DxcGetThreadMallocNoRef(), &pUTF8BlobStr))) return std::string(pUTF8BlobStr->GetStringPointer(), pUTF8BlobStr->GetStringLength()); else return std::string("invalid semantic define " + name); };
233 Если (pError && pError->GetBufferSize())
234   Записывает в error значение GetErrorAsString(pError)
236 Если (pWarning && pWarning->GetBufferSize())
237   Записывает в warning значение GetErrorAsString(pWarning)
240 Возвращает SemanticDefineValidationResult{warning, error}
```

<a id="sym-1910254"></a>

## hlsl::DxcLangExtensionsCommonHelper::ValidateSemanticDefine::__anon237960500102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 222 · function

```
std::string hlsl::DxcLangExtensionsCommonHelper::ValidateSemanticDefine::__anon237960500102(const CComPtr<IDxcBlobEncoding> &pBlobString)
```

Лямбда AST · строки 222–230

```
222 Захват лямбды — [&name]
223 Объявляет — CComPtr<IDxcBlobUtf8> pUTF8BlobStr;
224 Если (SUCCEEDED(hlsl::DxcGetBlobAsUtf8( pBlobString, DxcGetThreadMallocNoRef(), &pUTF8BlobStr)))
226   Возвращает std::string(pUTF8BlobStr->GetStringPointer(), pUTF8BlobStr->GetStringLength())
228 Иначе
229   Возвращает std::string("invalid semantic define " + name)
```

<a id="sym-1910255"></a>

## hlsl::DxcLangExtensionsCommonHelper::DxcLangExtensionsCommonHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsCommonHelper.h, строка 243 · function

```
hlsl::DxcLangExtensionsCommonHelper::DxcLangExtensionsCommonHelper()
```

AST · строки 243–245

```
244 Инициализирует — : m_semanticDefineMetaDataName("hlsl.semdefs"), m_targetTriple("dxil-ms-dx")
245 Пустое тело функции.
```

<a id="sym-1910256"></a>

## hlsl::DxcLangExtensionsHelper::SetupSema

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsHelper.h, строка 40 · function

```
void hlsl::DxcLangExtensionsHelper::SetupSema(clang::Sema & S)
```

AST · строки 40–48

```
41 Объявляет — clang::ExternalASTSource *astSource = S.getASTContext().getExternalSource();
42 Если (clang::ExternalSemaSource *externalSema = llvm::dyn_cast_or_null<clang::ExternalSemaSource>(astSource))
44   Перебор — for (auto &&table : GetIntrinsicTables())
45     Вызывает hlsl::RegisterIntrinsicTable(externalSema, table)
```

<a id="sym-1910257"></a>

## hlsl::DxcLangExtensionsHelper::SetupPreprocessorOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsHelper.h, строка 50 · function

```
void hlsl::DxcLangExtensionsHelper::SetupPreprocessorOptions(clang::PreprocessorOptions & PPOpts)
```

AST · строки 50–54

```
51 Перебор — for (const auto &define : GetDefines())
52   Вызывает PPOpts.addMacroDef(llvm::StringRef(define.c_str()))
```

<a id="sym-1910258"></a>

## hlsl::DxcLangExtensionsHelper::GetDxcLangExtensionsHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsHelper.h, строка 56 · function

```
DxcLangExtensionsHelper * hlsl::DxcLangExtensionsHelper::GetDxcLangExtensionsHelper()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 56–58

```
57 Возвращает this
```

<a id="sym-1910259"></a>

## hlsl::DxcLangExtensionsHelper::DxcLangExtensionsHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsHelper.h, строка 60 · function

```
hlsl::DxcLangExtensionsHelper::DxcLangExtensionsHelper()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1910260"></a>

## hlsl::IsMacroMatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsHelper.h, строка 75 · function

```
bool hlsl::IsMacroMatch(StringRef name,const std::string & mask)
```

AST · строки 75–78

```
76 Возвращает Unicode::IsStarMatchUTF8(mask.c_str(), mask.size(), name.data(), name.size())
```

<a id="sym-1910261"></a>

## hlsl::CollectSemanticDefinesParsedByCompiler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcLangExtensionsHelper.h, строка 82 · prototype

```
ParsedSemanticDefineList hlsl::CollectSemanticDefinesParsedByCompiler(clang::CompilerInstance & compiler,DxcLangExtensionsHelper * helper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910262"></a>

## hlsl::options::Toggle::Toggle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcOptToggles.h, строка 30 · function

```
hlsl::options::Toggle::Toggle(llvm::StringRef Name,bool Default)
```

AST · строки 30–30

```
30 Инициализирует — : Name(Name), Default(Default)
30 Пустое тело функции.
```

<a id="sym-1910263"></a>

## hlsl::options::OptimizationToggles::Set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcOptToggles.h, строка 55 · function

```
void hlsl::options::OptimizationToggles::Set(Toggle Opt,bool Value)
```

AST · строки 55–55

```
55 Записывает в Toggles[Opt.Name] значение Value
```

<a id="sym-1910264"></a>

## hlsl::options::OptimizationToggles::IsSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcOptToggles.h, строка 56 · function

```
bool hlsl::options::OptimizationToggles::IsSet(Toggle Opt) const
```

AST · строки 56–58

```
57 Возвращает Toggles.find(Opt.Name) != Toggles.end()
```

<a id="sym-1910265"></a>

## hlsl::options::OptimizationToggles::IsEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/DxcOptToggles.h, строка 59 · function

```
bool hlsl::options::OptimizationToggles::IsEnabled(Toggle Opt) const
```

AST · строки 59–65

```
60 Объявляет — auto It = Toggles.find(Opt.Name);
61 Объявляет — const bool Found = It != Toggles.end();
62 Если (Found)
63   Возвращает It->second
64 Возвращает Opt.Default
```

<a id="sym-1910266"></a>

## hlsl::GetGlobalHeapMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 29 · prototype

```
IMalloc * hlsl::GetGlobalHeapMalloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910267"></a>

## hlsl::CDxcThreadMallocAllocator::Reallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 34 · function

```
_ATL_DECLSPEC_ALLOCATOR void * hlsl::CDxcThreadMallocAllocator::Reallocate(void * p,size_t nBytes)
```

AST · строки 34–36

```
35 Возвращает DxcGetThreadMallocNoRef()->Realloc(p, nBytes)
```

<a id="sym-1910268"></a>

## hlsl::CDxcThreadMallocAllocator::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 39 · function

```
_ATL_DECLSPEC_ALLOCATOR void * hlsl::CDxcThreadMallocAllocator::Allocate(size_t nBytes)
```

AST · строки 39–41

```
40 Возвращает DxcGetThreadMallocNoRef()->Alloc(nBytes)
```

<a id="sym-1910269"></a>

## hlsl::CDxcThreadMallocAllocator::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 43 · function

```
void hlsl::CDxcThreadMallocAllocator::Free(void * p)
```

AST · строки 43–45

```
44 Возвращает DxcGetThreadMallocNoRef()->Free(p)
```

<a id="sym-1910270"></a>

## hlsl::CDxcTMHeapPtr::CDxcTMHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 52 · function

```
hlsl::CDxcTMHeapPtr::CDxcTMHeapPtr()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1910271"></a>

## hlsl::CDxcTMHeapPtr::CDxcTMHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 54 · function

```
hlsl::CDxcTMHeapPtr::CDxcTMHeapPtr(T * pData)
```

AST · строки 54–55

```
55 Инициализирует — : CHeapPtr<T, CDxcThreadMallocAllocator>(pData)
55 Пустое тело функции.
```

<a id="sym-1910272"></a>

## hlsl::CDxcMallocHeapPtr::CDxcMallocHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 66 · function

```
hlsl::CDxcMallocHeapPtr::CDxcMallocHeapPtr(IMalloc * pMalloc)
```

AST · строки 66–67

```
67 Инициализирует — : m_pMalloc(pMalloc), m_pData(nullptr)
67 Пустое тело функции.
```

<a id="sym-1910273"></a>

## hlsl::CDxcMallocHeapPtr::~CDxcMallocHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 69 · function

```
hlsl::CDxcMallocHeapPtr::~CDxcMallocHeapPtr()
```

AST · строки 69–72

```
70 Если (m_pData)
71   Вызывает m_pMalloc->Free(m_pData)
```

<a id="sym-1910274"></a>

## hlsl::CDxcMallocHeapPtr::operator T*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 74 · function

```
hlsl::CDxcMallocHeapPtr::operator T*() const
```

Границы Ctags · строки 74–74

```
74 Возвращает m_pData
```

<a id="sym-1910275"></a>

## hlsl::CDxcMallocHeapPtr::GetMallocNoRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 76 · function

```
IMalloc * hlsl::CDxcMallocHeapPtr::GetMallocNoRef() const
```

AST · строки 76–76

```
76 Возвращает m_pMalloc.p
```

<a id="sym-1910276"></a>

## hlsl::CDxcMallocHeapPtr::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 78 · function

```
bool hlsl::CDxcMallocHeapPtr::Allocate(SIZE_T ElementCount)
```

AST · строки 78–85

```
79 Вызывает ATLASSERT(m_pData == NULL)
80 Объявляет — SIZE_T nBytes = ElementCount * sizeof(T);
81 Записывает в m_pData значение static_cast<T *>(m_pMalloc->Alloc(nBytes))
82 Если (m_pData == NULL)
83   Возвращает false
84 Возвращает true
```

<a id="sym-1910277"></a>

## hlsl::CDxcMallocHeapPtr::AllocateBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 87 · function

```
void hlsl::CDxcMallocHeapPtr::AllocateBytes(SIZE_T ByteCount)
```

AST · строки 87–91

```
88 Если (m_pData)
89   Вызывает m_pMalloc->Free(m_pData)
90 Записывает в m_pData значение static_cast<T *>(m_pMalloc->Alloc(ByteCount))
```

<a id="sym-1910278"></a>

## hlsl::CDxcMallocHeapPtr::Attach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 94 · function

```
void hlsl::CDxcMallocHeapPtr::Attach(T * pData)
```

AST · строки 94–97

```
95 Вызывает m_pMalloc->Free(m_pData)
96 Записывает в m_pData значение pData
```

<a id="sym-1910279"></a>

## hlsl::CDxcMallocHeapPtr::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 100 · function

```
T * hlsl::CDxcMallocHeapPtr::Detach()
```

AST · строки 100–104

```
101 Объявляет — T *pTemp = m_pData;
102 Записывает в m_pData значение NULL
103 Возвращает pTemp
```

<a id="sym-1910280"></a>

## hlsl::CDxcMallocHeapPtr::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 107 · function

```
void hlsl::CDxcMallocHeapPtr::Free()
```

AST · строки 107–110

```
108 Вызывает m_pMalloc->Free(m_pData)
109 Записывает в m_pData значение NULL
```

<a id="sym-1910281"></a>

## hlsl::ReadBinaryFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 113 · prototype

```
HRESULT hlsl::ReadBinaryFile(IMalloc * pMalloc,LPCWSTR pFileName,void ** ppData,DWORD * pDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910282"></a>

## hlsl::ReadBinaryFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 115 · prototype

```
HRESULT hlsl::ReadBinaryFile(LPCWSTR pFileName,void ** ppData,DWORD * pDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910283"></a>

## hlsl::WriteBinaryFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 117 · prototype

```
HRESULT hlsl::WriteBinaryFile(LPCWSTR pFileName,const void * pData,DWORD DataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910284"></a>

## hlsl::DxcCodePageFromBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 123 · prototype

```
UINT32 hlsl::DxcCodePageFromBytes(const char * bytes,size_t byteLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910285"></a>

## hlsl::DxcCreateBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 133 · prototype

```
HRESULT hlsl::DxcCreateBlob(LPCVOID pPtr,SIZE_T size,bool bPinned,bool bCopy,bool encodingKnown,UINT32 codePage,IMalloc * pMalloc,IDxcBlobEncoding ** ppBlobEncoding)
```

Комментарий исходника

```
More general create blob functions, used by other functions
Null pMalloc means use current thread malloc.
bPinned will point to existing memory without managing it;
bCopy will copy to heap; bPinned and bCopy are mutually exclusive.
If encodingKnown, UTF-8 or wide, and null-termination possible,
an IDxcBlobUtf8 or IDxcBlobWide will be constructed.
If text, it's best if size includes null terminator when not copying,
otherwise IDxcBlobUtf8 or IDxcBlobWide will not be constructed.
```

<a id="sym-1910286"></a>

## hlsl::DxcCreateBlobEncodingFromBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 139 · prototype

```
HRESULT hlsl::DxcCreateBlobEncodingFromBlob(IDxcBlob * pFromBlob,UINT32 offset,UINT32 length,bool encodingKnown,UINT32 codePage,IMalloc * pMalloc,IDxcBlobEncoding ** ppBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910287"></a>

## hlsl::DxcCreateBlobFromFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 145 · prototype

```
HRESULT hlsl::DxcCreateBlobFromFile(IMalloc * pMalloc,LPCWSTR pFileName,UINT32 * pCodePage,IDxcBlobEncoding ** pBlobEncoding)
```

Комментарий исходника

```
Load files
```

<a id="sym-1910288"></a>

## hlsl::DxcCreateBlobFromFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 149 · prototype

```
HRESULT hlsl::DxcCreateBlobFromFile(LPCWSTR pFileName,UINT32 * pCodePage,IDxcBlobEncoding ** ppBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910289"></a>

## hlsl::DxcCreateBlobFromBlob

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 153 · prototype

```
HRESULT hlsl::DxcCreateBlobFromBlob(IDxcBlob * pBlob,UINT32 offset,UINT32 length,IDxcBlob ** ppResult)
```

Комментарий исходника

```
Given a blob, creates a subrange view.
```

<a id="sym-1910290"></a>

## hlsl::DxcCreateBlobOnMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 158 · prototype

```
HRESULT hlsl::DxcCreateBlobOnMalloc(LPCVOID pData,IMalloc * pIMalloc,UINT32 size,IDxcBlob ** ppResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910291"></a>

## hlsl::DxcCreateBlobOnHeapCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 163 · prototype

```
HRESULT hlsl::DxcCreateBlobOnHeapCopy(LPCVOID pData,UINT32 size,IDxcBlob ** ppResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910292"></a>

## hlsl::DxcCreateBlobWithEncodingSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 168 · prototype

```
HRESULT hlsl::DxcCreateBlobWithEncodingSet(IDxcBlob * pBlob,UINT32 codePage,IDxcBlobEncoding ** ppBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910293"></a>

## hlsl::DxcCreateBlobWithEncodingSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 171 · prototype

```
HRESULT hlsl::DxcCreateBlobWithEncodingSet(IMalloc * pMalloc,IDxcBlob * pBlob,UINT32 codePage,IDxcBlobEncoding ** ppBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910294"></a>

## hlsl::DxcCreateBlobWithEncodingFromPinned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 176 · prototype

```
HRESULT hlsl::DxcCreateBlobWithEncodingFromPinned(LPCVOID pText,UINT32 size,UINT32 codePage,IDxcBlobEncoding ** pBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910295"></a>

## hlsl::DxcCreateBlobFromPinned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 179 · prototype

```
HRESULT hlsl::DxcCreateBlobFromPinned(LPCVOID pText,UINT32 size,IDxcBlob ** pBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910296"></a>

## hlsl::DxcCreateBlobWithEncodingFromStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 183 · prototype

```
HRESULT hlsl::DxcCreateBlobWithEncodingFromStream(IStream * pStream,bool newInstanceAlways,UINT32 codePage,IDxcBlobEncoding ** pBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910297"></a>

## hlsl::DxcCreateBlobWithEncodingOnHeapCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 189 · prototype

```
HRESULT hlsl::DxcCreateBlobWithEncodingOnHeapCopy(LPCVOID pText,UINT32 size,UINT32 codePage,IDxcBlobEncoding ** pBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910298"></a>

## hlsl::DxcCreateBlobWithEncodingOnMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 194 · prototype

```
HRESULT hlsl::DxcCreateBlobWithEncodingOnMalloc(LPCVOID pText,IMalloc * pIMalloc,UINT32 size,UINT32 codePage,IDxcBlobEncoding ** pBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910299"></a>

## hlsl::DxcCreateBlobWithEncodingOnMallocCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 201 · prototype

```
HRESULT hlsl::DxcCreateBlobWithEncodingOnMallocCopy(IMalloc * pIMalloc,LPCVOID pText,UINT32 size,UINT32 codePage,IDxcBlobEncoding ** pBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910300"></a>

## hlsl::DxcGetBlobAsUtf8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 205 · prototype

```
HRESULT hlsl::DxcGetBlobAsUtf8(IDxcBlob * pBlob,IMalloc * pMalloc,IDxcBlobUtf8 ** pBlobEncoding,UINT32 defaultCodePage=CP_ACP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910301"></a>

## hlsl::DxcGetBlobAsWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 209 · prototype

```
HRESULT hlsl::DxcGetBlobAsWide(IDxcBlob * pBlob,IMalloc * pMalloc,IDxcBlobWide ** pBlobEncoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910302"></a>

## hlsl::IsBlobNullOrEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 212 · prototype

```
bool hlsl::IsBlobNullOrEmpty(IDxcBlob * pBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910303"></a>

## hlsl::AbstractMemoryStream::GetPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 218 · prototype

```
LPBYTE hlsl::AbstractMemoryStream::GetPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910304"></a>

## hlsl::AbstractMemoryStream::GetPtrSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 219 · prototype

```
ULONG hlsl::AbstractMemoryStream::GetPtrSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910305"></a>

## hlsl::AbstractMemoryStream::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 220 · prototype

```
LPBYTE hlsl::AbstractMemoryStream::Detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910306"></a>

## hlsl::AbstractMemoryStream::GetPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 221 · prototype

```
UINT64 hlsl::AbstractMemoryStream::GetPosition()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910307"></a>

## hlsl::AbstractMemoryStream::Reserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 222 · prototype

```
HRESULT hlsl::AbstractMemoryStream::Reserve(ULONG targetSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910308"></a>

## hlsl::CreateMemoryStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 224 · prototype

```
HRESULT hlsl::CreateMemoryStream(IMalloc * pMalloc,AbstractMemoryStream ** ppResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910309"></a>

## hlsl::CreateReadOnlyBlobStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 226 · prototype

```
HRESULT hlsl::CreateReadOnlyBlobStream(IDxcBlob * pSource,IStream ** ppResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910310"></a>

## hlsl::CreateFixedSizeMemoryStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 227 · prototype

```
HRESULT hlsl::CreateFixedSizeMemoryStream(LPBYTE pBuffer,size_t size,AbstractMemoryStream ** ppResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910311"></a>

## hlsl::WriteStreamValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/FileIOHelper.h, строка 231 · function

```
HRESULT hlsl::WriteStreamValue(IStream * pStream,const T & value)
```

AST · строки 231–234

```
232 Объявляет — ULONG cb;
233 Возвращает pStream->Write(&value, sizeof(value), &cb)
```

<a id="sym-1910312"></a>

## DxcInitThreadMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 45 · prototype

```
HRESULT DxcInitThreadMalloc()
```

Комментарий исходника

```
Used by DllMain to set up and tear down per-thread tracking.
```

<a id="sym-1910313"></a>

## DxcCleanupThreadMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 46 · prototype

```
void DxcCleanupThreadMalloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910314"></a>

## DxcSetThreadMallocToDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 51 · prototype

```
void DxcSetThreadMallocToDefault()
```

Комментарий исходника

```
Used by APIs entry points to set up per-thread/invocation allocator.
Setting the IMalloc on the thread increases the reference count,
clearing it decreases it.
```

<a id="sym-1910315"></a>

## DxcClearThreadMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 52 · prototype

```
void DxcClearThreadMalloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910316"></a>

## DxcGetThreadMallocNoRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 56 · prototype

```
IMalloc * DxcGetThreadMallocNoRef()
```

Комментарий исходника

```
Used to retrieve the current invocation's allocator or perform an
alloc/free/realloc.
```

<a id="sym-1910317"></a>

## DxcNew

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 59 · prototype

```
void * DxcNew(std::size_t size)
```

Комментарий исходника

```
Common implementation of operators new and delete
```

<a id="sym-1910318"></a>

## DxcDelete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 60 · prototype

```
void DxcDelete(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910319"></a>

## DxcThreadMalloc::DxcThreadMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 64 · prototype

```
DxcThreadMalloc::DxcThreadMalloc(IMalloc * pMallocOrNull)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910320"></a>

## DxcThreadMalloc::~DxcThreadMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 65 · prototype

```
DxcThreadMalloc::~DxcThreadMalloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910321"></a>

## DxcThreadMalloc::GetInstalledAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 67 · function

```
IMalloc * DxcThreadMalloc::GetInstalledAllocator() const
```

AST · строки 67–67

```
67 Возвращает p
```

<a id="sym-1910322"></a>

## DxcThreadMalloc::DxcThreadMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 72 · prototype

```
DxcThreadMalloc::DxcThreadMalloc(const DxcThreadMalloc &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1910323"></a>

## DxcThreadMalloc::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 73 · prototype

```
DxcThreadMalloc & DxcThreadMalloc::operator =(const DxcThreadMalloc &)
```

Явное объявление · строки 73–73

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1910324"></a>

## DxcThreadMalloc::DxcThreadMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 75 · prototype

```
DxcThreadMalloc::DxcThreadMalloc(DxcThreadMalloc &&)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1910325"></a>

## DxcThreadMalloc::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 76 · prototype

```
DxcThreadMalloc & DxcThreadMalloc::operator =(DxcThreadMalloc &&)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1910326"></a>

## CheckLLVMErrorCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 84 · prototype

```
void CheckLLVMErrorCode(const std::error_code & ec)
```

Комментарий исходника

```

Error handling support.
```

<a id="sym-1910327"></a>

## VerifyNullAndThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 225 · function

```
T * VerifyNullAndThrow(T * p)
```

AST · строки 225–229

```
226 Если (p == nullptr)
227   Выбрасывает исключение — throw std::bad_alloc();
228 Возвращает p
```

<a id="sym-1910328"></a>

## OutputDebugStringA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 234 · prototype

```
void __stdcall OutputDebugStringA(const char * msg)
```

[Одноимённые определения макроса](macros.md#macro-1621)

Употребления имени в той же области · [строка 253](symbols-1911.md#sym-1910329) · [строка 274](symbols-1911.md#sym-1910330)

<a id="sym-1910329"></a>

## OutputDebugBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 237 · function

```
void OutputDebugBytes(const void * ptr,size_t len)
```

AST · строки 237–264

```
238 Объявляет — const char digits[] = "0123456789abcdef";
239 Объявляет — const unsigned char *pBytes = (const unsigned char *)ptr;
240 Объявляет — const int bytesPerLine = 16;
241 Объявляет — char buffer[bytesPerLine * 3 + 2 + 1];
242 Записывает в buffer[_countof(buffer) - 3] значение '\r'
243 Записывает в buffer[_countof(buffer) - 2] значение '\n'
244 Записывает в buffer[_countof(buffer) - 1] значение '\0'
246 Объявляет — char *pWrite = buffer;
247 Объявляет — char *pEnd = buffer + _countof(buffer) - 3;
248 Цикл с условием — while (len)
249   Записывает в *pWrite++ значение digits[(*pBytes & 0xF0) >> 4]
250   Записывает в *pWrite++ значение digits[*pBytes & 0x0f]
251   Записывает в *pWrite++ значение ' '
252   Если (pWrite == pEnd)
253     Вызывает OutputDebugStringA(buffer)
254     Записывает в pWrite значение buffer
256   Операция — --len
257   Операция — ++pBytes
259 Если (pWrite != buffer)
260   Записывает в *pWrite значение '\0'
261   Вызывает OutputDebugStringA(buffer)
262   Вызывает OutputDebugStringA("\r\n")
```

<a id="sym-1910330"></a>

## OutputDebugFormatA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Global.h, строка 266 · function

```
void OutputDebugFormatA(const char * pszFormat,...)
```

AST · строки 266–278

```
267 Объявляет — char buffer[1024];
269 Объявляет — va_list argList;
270 Вызывает va_start(argList, pszFormat)
271 Объявляет — int count = vsnprintf_s(buffer, _countof(buffer), pszFormat, argList);
272 Вызывает va_end(argList)
274 Вызывает OutputDebugStringA(buffer)
275 Если (count < 0)
276   Вызывает OutputDebugStringA("...\n")
```

<a id="sym-1910331"></a>

## hlsl::options::getHlslOptTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 67 · prototype

```
const llvm::opt::OptTable * hlsl::options::getHlslOptTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910332"></a>

## hlsl::options::initHlslOptTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 68 · prototype

```
std::error_code hlsl::options::initHlslOptTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910333"></a>

## hlsl::options::cleanupHlslOptTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 69 · prototype

```
void hlsl::options::cleanupHlslOptTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910334"></a>

## hlsl::options::DxcDefines::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 90 · prototype

```
void hlsl::options::DxcDefines::push_back(llvm::StringRef value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910335"></a>

## hlsl::options::DxcDefines::~DxcDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 95 · function

```
hlsl::options::DxcDefines::~DxcDefines()
```

AST · строки 95–95

```
95 Операция — delete[] DefineValues
```

<a id="sym-1910336"></a>

## hlsl::options::DxcDefines::DxcDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 96 · prototype

```
hlsl::options::DxcDefines::DxcDefines(const DxcDefines &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1910337"></a>

## hlsl::options::DxcDefines::DxcDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 97 · function

```
hlsl::options::DxcDefines::DxcDefines()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1910338"></a>

## hlsl::options::DxcDefines::BuildDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 98 · prototype

```
void hlsl::options::DxcDefines::BuildDefines()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910339"></a>

## hlsl::options::DxcDefines::ComputeNumberOfWCharsNeededForDefines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 99 · prototype

```
UINT32 hlsl::options::DxcDefines::ComputeNumberOfWCharsNeededForDefines()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910340"></a>

## hlsl::options::DxcDefines::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 100 · function

```
const DxcDefine * hlsl::options::DxcDefines::data() const
```

Возвращает результат DefineVector.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает DefineVector.data()
```

<a id="sym-1910341"></a>

## hlsl::options::DxcDefines::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 101 · function

```
unsigned hlsl::options::DxcDefines::size() const
```

Возвращает результат DefineVector.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает DefineVector.size()
```

<a id="sym-1910342"></a>

## hlsl::options::DxcOpts::IsRootSignatureProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 258 · prototype

```
bool hlsl::options::DxcOpts::IsRootSignatureProfile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910343"></a>

## hlsl::options::DxcOpts::IsLibraryProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 259 · prototype

```
bool hlsl::options::DxcOpts::IsLibraryProfile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910344"></a>

## hlsl::options::DxcOpts::GenerateFullDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 262 · prototype

```
bool hlsl::options::DxcOpts::GenerateFullDebugInfo() const
```

Комментарий исходника

```
Helpers to clarify interpretation of flags for behavior in implementation
```

<a id="sym-1910345"></a>

## hlsl::options::DxcOpts::GeneratePDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 263 · prototype

```
bool hlsl::options::DxcOpts::GeneratePDB() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910346"></a>

## hlsl::options::DxcOpts::EmbedDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 264 · prototype

```
bool hlsl::options::DxcOpts::EmbedDebugInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910347"></a>

## hlsl::options::DxcOpts::EmbedPDBName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 265 · prototype

```
bool hlsl::options::DxcOpts::EmbedPDBName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910348"></a>

## hlsl::options::DxcOpts::DebugFileIsDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 266 · prototype

```
bool hlsl::options::DxcOpts::DebugFileIsDirectory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910349"></a>

## hlsl::options::DxcOpts::GetPDBName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 267 · prototype

```
llvm::StringRef hlsl::options::DxcOpts::GetPDBName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910350"></a>

## hlsl::options::MainArgs::MainArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 285 · prototype

```
hlsl::options::MainArgs::MainArgs()
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910351"></a>

## hlsl::options::MainArgs::MainArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 286 · prototype

```
hlsl::options::MainArgs::MainArgs(int argc,const wchar_t ** argv,int skipArgCount=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910352"></a>

## hlsl::options::MainArgs::MainArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 287 · prototype

```
hlsl::options::MainArgs::MainArgs(int argc,const char ** argv,int skipArgCount=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910353"></a>

## hlsl::options::MainArgs::MainArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 288 · prototype

```
hlsl::options::MainArgs::MainArgs(llvm::ArrayRef<llvm::StringRef> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910354"></a>

## hlsl::options::MainArgs::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 289 · prototype

```
MainArgs & hlsl::options::MainArgs::operator =(const MainArgs & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910355"></a>

## hlsl::options::MainArgs::getArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 290 · function

```
llvm::ArrayRef<const char * > hlsl::options::MainArgs::getArrayRef() const
```

AST · строки 290–293

```
291 Возвращает llvm::ArrayRef<const char *>(Utf8CharPtrVector.data(), Utf8CharPtrVector.size())
```

<a id="sym-1910356"></a>

## hlsl::options::StringRefWide::StringRefWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 303 · prototype

```
hlsl::options::StringRefWide::StringRefWide(llvm::StringRef value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910357"></a>

## hlsl::options::StringRefWide::operator LPCWSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 304 · function

```
hlsl::options::StringRefWide::operator LPCWSTR() const
```

Границы Ctags · строки 304–304

```
304 Возвращает m_value.size() ? m_value.data() : nullptr
```

<a id="sym-1910358"></a>

## hlsl::options::ReadDxcOpts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 309 · prototype

```
int hlsl::options::ReadDxcOpts(const llvm::opt::OptTable * optionTable,unsigned flagsToInclude,const MainArgs & argStrings,DxcOpts & opts,llvm::raw_ostream & errors)
```

Комментарий исходника

```
Reads all options from the given argument strings, populates opts, and
validates reporting errors and warnings.
```

<a id="sym-1910359"></a>

## hlsl::options::SetupDxcDllSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 314 · prototype

```
int hlsl::options::SetupDxcDllSupport(const DxcOpts & opts,dxc::DxcDllSupport & dxcSupport,llvm::raw_ostream & errors)
```

Комментарий исходника

```
Sets up the specified DxcDllSupport instance as per the given options.
```

<a id="sym-1910360"></a>

## hlsl::options::CopyArgsToWStrings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 317 · prototype

```
void hlsl::options::CopyArgsToWStrings(const llvm::opt::InputArgList & inArgs,unsigned flagsToInclude,std::vector<std::wstring> & outArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910361"></a>

## hlsl::options::ComputeSerializeDxilFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLOptions.h, строка 321 · prototype

```
SerializeDxilFlags hlsl::options::ComputeSerializeDxilFlags(const options::DxcOpts & opts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910362"></a>

## hlsl::parseHLSLVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/HLSLVersion.h, строка 35 · prototype

```
LangStd hlsl::parseHLSLVersion(llvm::StringRef Ver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910363"></a>

## MultiByteToWideChar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 22 · prototype

```
int MultiByteToWideChar(uint32_t CodePage,uint32_t dwFlags,const char * lpMultiByteStr,int cbMultiByte,wchar_t * lpWideCharStr,int cchWideChar)
```

Комментарий исходника

```
MultiByteToWideChar which is a Windows-specific method.
This is a very simplistic implementation for non-Windows platforms. This
implementation completely ignores CodePage and dwFlags.
```

<a id="sym-1910364"></a>

## WideCharToMultiByte

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 29 · prototype

```
int WideCharToMultiByte(uint32_t CodePage,uint32_t dwFlags,const wchar_t * lpWideCharStr,int cchWideChar,char * lpMultiByteStr,int cbMultiByte,const char * lpDefaultChar=nullptr,bool * lpUsedDefaultChar=nullptr)
```

Комментарий исходника

```
WideCharToMultiByte is a Windows-specific method.
This is a very simplistic implementation for non-Windows platforms. This
implementation completely ignores CodePage and dwFlags.
```

<a id="sym-1910365"></a>

## Unicode::UTF8ToConsoleString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 56 · prototype

```
bool Unicode::UTF8ToConsoleString(const char * text,size_t textLen,std::string * pValue,bool * lossy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910366"></a>

## Unicode::UTF8ToConsoleString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 59 · prototype

```
bool Unicode::UTF8ToConsoleString(const char * text,std::string * pValue,bool * lossy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910367"></a>

## Unicode::WideToConsoleString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 61 · prototype

```
bool Unicode::WideToConsoleString(const wchar_t * text,size_t textLen,std::string * pValue,bool * lossy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910368"></a>

## Unicode::WideToConsoleString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 64 · prototype

```
bool Unicode::WideToConsoleString(const wchar_t * text,std::string * pValue,bool * lossy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910369"></a>

## Unicode::UTF8ToWideString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 66 · prototype

```
bool Unicode::UTF8ToWideString(const char * pUTF8,std::wstring * pWide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910370"></a>

## Unicode::UTF8ToWideString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 68 · prototype

```
bool Unicode::UTF8ToWideString(const char * pUTF8,size_t cbUTF8,std::wstring * pWide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910371"></a>

## Unicode::UTF8ToWideStringOrThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 70 · prototype

```
std::wstring Unicode::UTF8ToWideStringOrThrow(const char * pUTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910372"></a>

## Unicode::WideToUTF8String

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 72 · prototype

```
bool Unicode::WideToUTF8String(const wchar_t * pWide,size_t cWide,std::string * pUTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910373"></a>

## Unicode::WideToUTF8String

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 73 · prototype

```
bool Unicode::WideToUTF8String(const wchar_t * pWide,std::string * pUTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910374"></a>

## Unicode::WideToUTF8StringOrThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 75 · prototype

```
std::string Unicode::WideToUTF8StringOrThrow(const wchar_t * pWide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910375"></a>

## Unicode::IsStarMatchUTF8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 77 · prototype

```
bool Unicode::IsStarMatchUTF8(const char * pMask,size_t maskLen,const char * pName,size_t nameLen)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 76](symbols-1911.md#sym-1910260)

<a id="sym-1910376"></a>

## Unicode::IsStarMatchWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 79 · prototype

```
bool Unicode::IsStarMatchWide(const wchar_t * pMask,size_t maskLen,const wchar_t * pName,size_t nameLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910377"></a>

## Unicode::UTF8BufferToWideComHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 82 · prototype

```
bool Unicode::UTF8BufferToWideComHeap(const char * pUTF8,wchar_t ** ppWide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910378"></a>

## Unicode::UTF8BufferToWideBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 84 · prototype

```
bool Unicode::UTF8BufferToWideBuffer(const char * pUTF8,int cbUTF8,wchar_t ** ppWide,size_t * pcchWide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910379"></a>

## Unicode::WideBufferToUTF8Buffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/Unicode.h, строка 87 · prototype

```
bool Unicode::WideBufferToUTF8Buffer(const wchar_t * pWide,int cchWide,char ** ppUTF8,size_t * pcbUTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910380"></a>

## DECLARE_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 427 · prototype

```
DECLARE_HANDLE(HINSTANCE)
```

[Одноимённые определения макроса](macros.md#macro-320)

<a id="sym-1910381"></a>

## IsEqualGUID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 461 · function

```
bool IsEqualGUID(REFGUID rguid1,REFGUID rguid2)
```

AST · строки 461–467

```
463 Если (&rguid1 == &rguid2)
464   Возвращает true
466 Возвращает !memcmp(&rguid1, &rguid2, sizeof(GUID))
```

<a id="sym-1910382"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 469 · function

```
bool operator ==(REFGUID guidOne,REFGUID guidOther)
```

AST · строки 469–471

```
470 Возвращает !!IsEqualGUID(guidOne, guidOther)
```

<a id="sym-1910383"></a>

## operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 473 · function

```
bool operator !=(REFGUID guidOne,REFGUID guidOther)
```

AST · строки 473–475

```
474 Возвращает !(guidOne == guidOther)
```

<a id="sym-1910384"></a>

## IsEqualIID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 477 · function

```
bool IsEqualIID(REFIID riid1,REFIID riid2)
```

Возвращает результат IsEqualGUID с аргументами riid1, riid2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–479

```
478 Возвращает IsEqualGUID(riid1, riid2)
```

<a id="sym-1910385"></a>

## IsEqualCLSID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 481 · function

```
bool IsEqualCLSID(REFCLSID rclsid1,REFCLSID rclsid2)
```

Возвращает результат IsEqualGUID с аргументами rclsid1, rclsid2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–483

```
482 Возвращает IsEqualGUID(rclsid1, rclsid2)
```

<a id="sym-1910386"></a>

## nybble_from_hex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 565 · function

```
uint8_t nybble_from_hex(char c)
```

AST · строки 565–572

```
566 Возвращает ((c >= '0' && c <= '9') ? (c - '0') : ((c >= 'a' && c <= 'f') ? (c - 'a' + 10) : ((c >= 'A' && c <= 'F') ? (c - 'A' + 10) : /* Should be an error */ -1)))
```

<a id="sym-1910387"></a>

## byte_from_hex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 574 · function

```
uint8_t byte_from_hex(char c1,char c2)
```

AST · строки 574–576

```
575 Возвращает nybble_from_hex(c1) << 4 | nybble_from_hex(c2)
```

<a id="sym-1910388"></a>

## byte_from_hexstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 578 · function

```
uint8_t byte_from_hexstr(const char str[2])
```

AST · строки 578–580

```
579 Возвращает nybble_from_hex(str[0]) << 4 | nybble_from_hex(str[1])
```

<a id="sym-1910389"></a>

## guid_from_string

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 582 · function

```
GUID guid_from_string(const char str[37])
```

AST · строки 582–597

```
583 Возвращает GUID{static_cast<uint32_t>(byte_from_hexstr(str)) << 24 | static_cast<uint32_t>(byte_from_hexstr(str + 2)) << 16 | static_cast<uint32_t>(byte_from_hexstr(str + 4)) << 8 | byte_from_hexstr(str + 6), static_cast<uint16_t>( static_cast<uint16_t>(byte_from_hexstr(str + 9)) << 8 | byte_from_hexstr(str + 11)), static_cast<uint16_t>( static_cast<uint16_t>(byte_from_hexstr(str + 14)) << 8 | byte_from_hexstr(str + 16)), {byte_from_hexstr(str + 19), byte_from_hexstr(str + 21), byte_from_hexstr(str + 24), byte_from_hexstr(str + 26), byte_from_hexstr(str + 28), byte_from_hexstr(str + 30), byte_from_hexstr(str + 32), byte_from_hexstr(str + 34)}}
```

<a id="sym-1910390"></a>

## __emulated_uuidof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 599 · prototype

```
GUID __emulated_uuidof()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910391"></a>

## IID_PPV_ARGS_Helper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 626 · function

```
void ** IID_PPV_ARGS_Helper(T ** pp)
```

AST · строки 626–628

```
627 Возвращает reinterpret_cast<void **>(pp)
```

<a id="sym-1910392"></a>

## IUnknown::IUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 644 · function

```
IUnknown::IUnknown()
```

AST · строки 644–644

```
644 Пустое тело функции.
```

<a id="sym-1910393"></a>

## IUnknown::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 645 · prototype

```
HRESULT IUnknown::QueryInterface(REFIID riid,void ** ppvObject)
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910394"></a>

## IUnknown::AddRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 646 · prototype

```
ULONG IUnknown::AddRef()
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910395"></a>

## IUnknown::Release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 647 · prototype

```
ULONG IUnknown::Release()
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910396"></a>

## IUnknown::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 648 · function

```
HRESULT IUnknown::QueryInterface(Q ** pp)
```

AST · строки 648–650

```
649 Возвращает QueryInterface(__uuidof(Q), (void **)pp)
```

<a id="sym-1910397"></a>

## IMalloc::Alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 658 · prototype

```
void * IMalloc::Alloc(size_t size)
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910398"></a>

## IMalloc::Realloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 659 · prototype

```
void * IMalloc::Realloc(void * ptr,size_t size)
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910399"></a>

## IMalloc::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 660 · prototype

```
void IMalloc::Free(void * ptr)
```

Явное объявление · строки 660–660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910400"></a>

## IMalloc::GetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 661 · prototype

```
size_t IMalloc::GetSize(void * pv)
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910401"></a>

## IMalloc::DidAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 662 · prototype

```
int IMalloc::DidAlloc(void * pv)
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910402"></a>

## IMalloc::HeapMinimize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 663 · prototype

```
void IMalloc::HeapMinimize(void)
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910403"></a>

## ISequentialStream::Read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 668 · prototype

```
HRESULT ISequentialStream::Read(void * pv,ULONG cb,ULONG * pcbRead)
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910404"></a>

## ISequentialStream::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 669 · prototype

```
HRESULT ISequentialStream::Write(const void * pv,ULONG cb,ULONG * pcbWritten)
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910405"></a>

## IStream::Seek

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 674 · prototype

```
HRESULT IStream::Seek(LARGE_INTEGER dlibMove,DWORD dwOrigin,ULARGE_INTEGER * plibNewPosition)
```

Явное объявление · строки 674–674

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910406"></a>

## IStream::SetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 676 · prototype

```
HRESULT IStream::SetSize(ULARGE_INTEGER libNewSize)
```

Явное объявление · строки 676–676

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910407"></a>

## IStream::CopyTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 677 · prototype

```
HRESULT IStream::CopyTo(IStream * pstm,ULARGE_INTEGER cb,ULARGE_INTEGER * pcbRead,ULARGE_INTEGER * pcbWritten)
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910408"></a>

## IStream::Commit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 681 · prototype

```
HRESULT IStream::Commit(DWORD grfCommitFlags)
```

Явное объявление · строки 681–681

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910409"></a>

## IStream::Revert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 683 · prototype

```
HRESULT IStream::Revert(void)
```

Явное объявление · строки 683–683

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910410"></a>

## IStream::LockRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 685 · prototype

```
HRESULT IStream::LockRegion(ULARGE_INTEGER libOffset,ULARGE_INTEGER cb,DWORD dwLockType)
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910411"></a>

## IStream::UnlockRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 688 · prototype

```
HRESULT IStream::UnlockRegion(ULARGE_INTEGER libOffset,ULARGE_INTEGER cb,DWORD dwLockType)
```

Явное объявление · строки 688–688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910412"></a>

## IStream::Stat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 691 · prototype

```
HRESULT IStream::Stat(STATSTG * pstatstg,DWORD grfStatFlag)
```

Явное объявление · строки 691–691

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910413"></a>

## IStream::Clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 693 · prototype

```
HRESULT IStream::Clone(IStream ** ppstm)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910414"></a>

## CAllocator::Reallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 705 · prototype

```
void * CAllocator::Reallocate(void * p,size_t nBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910415"></a>

## CAllocator::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 706 · prototype

```
void * CAllocator::Allocate(size_t nBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910416"></a>

## CAllocator::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 707 · prototype

```
void CAllocator::Free(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910417"></a>

## CComPtrBase::CComPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 712 · function

```
CComPtrBase::CComPtrBase()
```

Выполняет присваивание p из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 712–712

```
712 Записывает в p значение nullptr
```

<a id="sym-1910418"></a>

## CComPtrBase::CComPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 713 · function

```
CComPtrBase::CComPtrBase(T * lp)
```

AST · строки 713–717

```
714 Записывает в p значение lp
715 Если (p != nullptr)
716   Вызывает p->AddRef()
```

<a id="sym-1910419"></a>

## CComPtrBase::Swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 718 · function

```
void CComPtrBase::Swap(CComPtrBase & other)
```

AST · строки 718–722

```
719 Объявляет — T *pTemp = p;
720 Записывает в p значение other.p
721 Записывает в other.p значение pTemp
```

<a id="sym-1910420"></a>

## CComPtrBase::~CComPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 725 · function

```
CComPtrBase::~CComPtrBase()
```

AST · строки 725–730

```
726 Если (p)
727   Вызывает p->Release()
728   Записывает в p значение nullptr
```

<a id="sym-1910421"></a>

## CComPtrBase::operator T*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 731 · function

```
CComPtrBase::operator T*() const
```

Границы Ctags · строки 731–731

```
731 Возвращает p
```

<a id="sym-1910422"></a>

## CComPtrBase::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 732 · function

```
T & CComPtrBase::operator *() const
```

Границы Ctags · строки 732–732

```
732 Возвращает *p
```

<a id="sym-1910423"></a>

## CComPtrBase::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 733 · function

```
T * CComPtrBase::operator ->() const
```

AST · строки 733–733

```
733 Возвращает p
```

<a id="sym-1910424"></a>

## CComPtrBase::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 734 · function

```
T ** CComPtrBase::operator &()
```

AST · строки 734–737

```
735 Вызывает assert(p == nullptr)
736 Возвращает &p
```

<a id="sym-1910425"></a>

## CComPtrBase::operator !

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 738 · function

```
bool CComPtrBase::operator !() const
```

AST · строки 738–738

```
738 Возвращает (p == nullptr)
```

<a id="sym-1910426"></a>

## CComPtrBase::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 739 · function

```
bool CComPtrBase::operator <(T * pT) const
```

Результат определяет оператор < для левого операнда p и правого операнда pT.

AST · строки 739–739

```
739 Возвращает p < pT
```

<a id="sym-1910427"></a>

## CComPtrBase::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 740 · function

```
bool CComPtrBase::operator !=(T * pT) const
```

AST · строки 740–740

```
740 Возвращает !operator==(pT)
```

<a id="sym-1910428"></a>

## CComPtrBase::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 741 · function

```
bool CComPtrBase::operator ==(T * pT) const
```

Результат определяет оператор == для левого операнда p и правого операнда pT.

AST · строки 741–741

```
741 Возвращает p == pT
```

<a id="sym-1910429"></a>

## CComPtrBase::Release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 744 · function

```
void CComPtrBase::Release()
```

AST · строки 744–750

```
745 Объявляет — T *pTemp = p;
746 Если (pTemp)
747   Записывает в p значение nullptr
748   Вызывает pTemp->Release()
```

<a id="sym-1910430"></a>

## CComPtrBase::Attach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 753 · function

```
void CComPtrBase::Attach(T * p2)
```

AST · строки 753–763

```
754 Если (p)
755   Объявляет — ULONG ref = p->Release();
756   Операция — (void)(ref)
760   Вызывает assert(ref != 0 || p2 != p)
762 Записывает в p значение p2
```

<a id="sym-1910431"></a>

## CComPtrBase::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 766 · function

```
T * CComPtrBase::Detach()
```

AST · строки 766–770

```
767 Объявляет — T *pt = p;
768 Записывает в p значение nullptr
769 Возвращает pt
```

<a id="sym-1910432"></a>

## CComPtrBase::CopyTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 772 · function

```
HRESULT CComPtrBase::CopyTo(T ** ppT)
```

AST · строки 772–780

```
773 Вызывает assert(ppT != nullptr)
774 Если (ppT == nullptr)
775   Возвращает E_POINTER
776 Записывает в *ppT значение p
777 Если (p)
778   Вызывает p->AddRef()
779 Возвращает S_OK
```

<a id="sym-1910433"></a>

## CComPtrBase::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 782 · function

```
HRESULT CComPtrBase::QueryInterface(Q ** pp) const
```

AST · строки 782–785

```
783 Вызывает assert(pp != nullptr)
784 Возвращает p->QueryInterface(__uuidof(Q), (void **)pp)
```

<a id="sym-1910434"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 792 · function

```
CComPtr::CComPtr()
```

AST · строки 792–792

```
792 Пустое тело функции.
```

<a id="sym-1910435"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 793 · function

```
CComPtr::CComPtr(T * lp)
```

AST · строки 793–793

```
793 Инициализирует — : CComPtrBase<T>(lp)
793 Пустое тело функции.
```

<a id="sym-1910436"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 794 · function

```
CComPtr::CComPtr(const CComPtr<T> & lp)
```

AST · строки 794–794

```
794 Инициализирует — : CComPtrBase<T>(lp.p)
794 Пустое тело функции.
```

<a id="sym-1910437"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 795 · function

```
T * CComPtr::operator =(T * lp)
```

AST · строки 795–800

```
796 Если (*this != lp)
797   Вызывает CComPtr(lp).Swap(*this)
799 Возвращает *this
```

<a id="sym-1910438"></a>

## CComPtr::IsEqualObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 802 · function

```
bool CComPtr::IsEqualObject(IUnknown * pOther)
```

AST · строки 802–814

```
803 Если (this->p == nullptr && pOther == nullptr)
804   Возвращает true
806 Если (this->p == nullptr || pOther == nullptr)
807   Возвращает false
809 Объявляет — CComPtr<IUnknown> punk1;
810 Объявляет — CComPtr<IUnknown> punk2;
811 Вызывает this->p->QueryInterface(__uuidof(IUnknown), (void **)&punk1)
812 Вызывает pOther->QueryInterface(__uuidof(IUnknown), (void **)&punk2)
813 Возвращает punk1 == punk2
```

<a id="sym-1910439"></a>

## CComPtr::ComPtrAssign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 816 · function

```
void CComPtr::ComPtrAssign(IUnknown ** pp,IUnknown * lp,REFIID riid)
```

AST · строки 816–822

```
817 Объявляет — IUnknown *pTemp = *pp;
818 Если (lp == nullptr || FAILED(lp->QueryInterface(riid, (void **)pp)))
819   Записывает в *pp значение nullptr
820 Если (pTemp)
821   Вызывает pTemp->Release()
```

<a id="sym-1910440"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 824 · function

```
T * CComPtr::operator =(const CComPtr<Q> & lp)
```

AST · строки 824–829

```
825 Если (!this->IsEqualObject(lp))
826   Вызывает ComPtrAssign((IUnknown **)&this->p, lp, __uuidof(T))
828 Возвращает *this
```

<a id="sym-1910441"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 831 · function

```
T * CComPtr::operator =(const CComPtr<T> & lp)
```

AST · строки 831–836

```
832 Если (*this != lp)
833   Вызывает CComPtr(lp).Swap(*this)
835 Возвращает *this
```

<a id="sym-1910442"></a>

## CComPtr::CComPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 838 · function

```
CComPtr::CComPtr(CComPtr<T> && lp)
```

AST · строки 838–838

```
838 Инициализирует — : CComPtrBase<T>()
838 Вызывает lp.Swap(*this)
```

<a id="sym-1910443"></a>

## CComPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 840 · function

```
T * CComPtr::operator =(CComPtr<T> && lp)
```

AST · строки 840–845

```
841 Если (*this != lp)
842   Вызывает CComPtr(static_cast<CComPtr &&>(lp)).Swap(*this)
844 Возвращает *this
```

<a id="sym-1910444"></a>

## CSimpleArray::Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 850 · function

```
bool CSimpleArray::Add(const T & t)
```

AST · строки 850–853

```
851 Вызывает this->push_back(t)
852 Возвращает true
```

<a id="sym-1910445"></a>

## CSimpleArray::GetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 854 · function

```
int CSimpleArray::GetSize()
```

Возвращает результат this->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–854

```
854 Возвращает this->size()
```

<a id="sym-1910446"></a>

## CSimpleArray::GetData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 855 · function

```
T * CSimpleArray::GetData()
```

Возвращает результат this->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–855

```
855 Возвращает this->data()
```

<a id="sym-1910447"></a>

## CSimpleArray::RemoveAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 856 · function

```
void CSimpleArray::RemoveAll()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 856–856

```
856 Вызывает this->clear()
```

<a id="sym-1910448"></a>

## CHeapPtrBase::CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 861 · function

```
CHeapPtrBase::CHeapPtrBase()
```

AST · строки 861–861

```
861 Инициализирует — : m_pData(NULL)
861 Пустое тело функции.
```

<a id="sym-1910449"></a>

## CHeapPtrBase::CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 862 · function

```
CHeapPtrBase::CHeapPtrBase(CHeapPtrBase<T,Allocator> & p)
```

AST · строки 862–864

```
863 Записывает в m_pData значение p.Detach()
```

<a id="sym-1910450"></a>

## CHeapPtrBase::CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 865 · function

```
CHeapPtrBase::CHeapPtrBase(T * pData)
```

AST · строки 865–865

```
865 Инициализирует — : m_pData(pData)
865 Пустое тело функции.
```

<a id="sym-1910451"></a>

## CHeapPtrBase::~CHeapPtrBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 868 · function

```
CHeapPtrBase::~CHeapPtrBase()
```

Передаёт управление Free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 868–868

```
868 Вызывает Free()
```

<a id="sym-1910452"></a>

## CHeapPtrBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 871 · function

```
CHeapPtrBase<T,Allocator> & CHeapPtrBase::operator =(CHeapPtrBase<T,Allocator> & p)
```

Границы Ctags · строки 871–875

```
872 Если (m_pData != p.m_pData)
873   Вызывает Attach(p.Detach())
874 Возвращает *this
```

<a id="sym-1910453"></a>

## CHeapPtrBase::operator T*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 878 · function

```
CHeapPtrBase::operator T*() const
```

Границы Ctags · строки 878–878

```
878 Возвращает m_pData
```

<a id="sym-1910454"></a>

## CHeapPtrBase::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 879 · function

```
T * CHeapPtrBase::operator ->() const
```

AST · строки 879–882

```
880 Вызывает assert(m_pData != NULL)
881 Возвращает m_pData
```

<a id="sym-1910455"></a>

## CHeapPtrBase::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 884 · function

```
T ** CHeapPtrBase::operator &()
```

AST · строки 884–887

```
885 Вызывает assert(m_pData == NULL)
886 Возвращает &m_pData
```

<a id="sym-1910456"></a>

## CHeapPtrBase::AllocateBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 890 · function

```
bool CHeapPtrBase::AllocateBytes(size_t nBytes)
```

AST · строки 890–897

```
891 Вызывает assert(m_pData == NULL)
892 Записывает в m_pData значение static_cast<T *>(Allocator::Allocate(nBytes * sizeof(char)))
893 Если (m_pData == NULL)
894   Возвращает false
896 Возвращает true
```

<a id="sym-1910457"></a>

## CHeapPtrBase::Attach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 900 · function

```
void CHeapPtrBase::Attach(T * pData)
```

AST · строки 900–903

```
901 Вызывает Allocator::Free(m_pData)
902 Записывает в m_pData значение pData
```

<a id="sym-1910458"></a>

## CHeapPtrBase::Detach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 906 · function

```
T * CHeapPtrBase::Detach()
```

AST · строки 906–910

```
907 Объявляет — T *pTemp = m_pData;
908 Записывает в m_pData значение NULL
909 Возвращает pTemp
```

<a id="sym-1910459"></a>

## CHeapPtrBase::Free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 913 · function

```
void CHeapPtrBase::Free()
```

AST · строки 913–916

```
914 Вызывает Allocator::Free(m_pData)
915 Записывает в m_pData значение NULL
```

<a id="sym-1910460"></a>

## CHeapPtrBase::ReallocateBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 919 · function

```
bool CHeapPtrBase::ReallocateBytes(size_t nBytes)
```

AST · строки 919–928

```
920 Объявляет — T *pNew;
921 Записывает в pNew значение static_cast<T *>(Allocator::Reallocate(m_pData, nBytes * sizeof(char)))
923 Если (pNew == NULL)
924   Возвращает false
925 Записывает в m_pData значение pNew
927 Возвращает true
```

<a id="sym-1910461"></a>

## CHeapPtr::CHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 937 · function

```
CHeapPtr::CHeapPtr()
```

AST · строки 937–937

```
937 Пустое тело функции.
```

<a id="sym-1910462"></a>

## CHeapPtr::CHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 938 · function

```
CHeapPtr::CHeapPtr(CHeapPtr<T,Allocator> & p)
```

AST · строки 938–938

```
938 Инициализирует — : CHeapPtrBase<T, Allocator>(p)
938 Пустое тело функции.
```

<a id="sym-1910463"></a>

## CHeapPtr::CHeapPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 939 · function

```
CHeapPtr::CHeapPtr(T * p)
```

AST · строки 939–939

```
939 Инициализирует — : CHeapPtrBase<T, Allocator>(p)
939 Пустое тело функции.
```

<a id="sym-1910464"></a>

## CHeapPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 940 · function

```
CHeapPtr<T> & CHeapPtr::operator =(CHeapPtr<T,Allocator> & p)
```

Границы Ctags · строки 940–943

```
941 Вызывает CHeapPtrBase<T, Allocator>::operator=(p)
942 Возвращает *this
```

<a id="sym-1910465"></a>

## CHeapPtr::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 946 · function

```
bool CHeapPtr::Allocate(size_t nElements=1)
```

AST · строки 946–949

```
947 Объявляет — size_t nBytes = nElements * sizeof(T);
948 Возвращает this->AllocateBytes(nBytes)
```

<a id="sym-1910466"></a>

## CHeapPtr::Reallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 952 · function

```
bool CHeapPtr::Reallocate(size_t nElements)
```

AST · строки 952–955

```
953 Объявляет — size_t nBytes = nElements * sizeof(T);
954 Возвращает this->ReallocateBytes(nBytes)
```

<a id="sym-1910467"></a>

## SysFreeString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 962 · prototype

```
void SysFreeString(BSTR bstrString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910468"></a>

## SysAllocStringLen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 964 · prototype

```
BSTR SysAllocStringLen(const OLECHAR * strIn,UINT ui)
```

Комментарий исходника

```
Allocate string with length prefix
```

<a id="sym-1910469"></a>

## CPToLocale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 973 · prototype

```
const char * CPToLocale(uint32_t CodePage)
```

Комментарий исходника

```
Convert Windows codepage value to locale string
```

<a id="sym-1910470"></a>

## CW2AEX::CW2AEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 979 · function

```
CW2AEX::CW2AEX(LPCWSTR psz,UINT nCodePage=CP_UTF8)
```

AST · строки 979–998

```
980 Объявляет — const char *locale = CPToLocale(nCodePage);
981 Если (locale == nullptr)
983   Вызывает assert(false && "CW2AEX implementation for Linux only handles " "UTF8 and ACP code pages")
985   Завершает вызов без значения
988 Если (!psz)
989   Записывает в m_psz значение NULL
990   Завершает вызов без значения
993 Записывает в locale значение setlocale(LC_ALL, locale)
994 Объявляет — int len = (wcslen(psz) + 1) * 4;
995 Записывает в m_psz значение new char[len]
996 Вызывает std::wcstombs(m_psz, psz, len)
997 Вызывает setlocale(LC_ALL, locale)
```

<a id="sym-1910471"></a>

## CW2AEX::~CW2AEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1000 · function

```
CW2AEX::~CW2AEX()
```

AST · строки 1000–1000

```
1000 Операция — delete[] m_psz
```

<a id="sym-1910472"></a>

## CW2AEX::operator LPSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1002 · function

```
CW2AEX::operator LPSTR() const
```

Границы Ctags · строки 1002–1002

```
1002 Возвращает m_psz
```

<a id="sym-1910473"></a>

## CA2WEX::CA2WEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1012 · function

```
CA2WEX::CA2WEX(LPCSTR psz,UINT nCodePage=CP_UTF8)
```

AST · строки 1012–1031

```
1013 Объявляет — const char *locale = CPToLocale(nCodePage);
1014 Если (locale == nullptr)
1016   Вызывает assert(false && "CA2WEX implementation for Linux only handles " "UTF8 and ACP code pages")
1018   Завершает вызов без значения
1021 Если (!psz)
1022   Записывает в m_psz значение NULL
1023   Завершает вызов без значения
1026 Записывает в locale значение setlocale(LC_ALL, locale)
1027 Объявляет — int len = strlen(psz) + 1;
1028 Записывает в m_psz значение new wchar_t[len]
1029 Вызывает std::mbstowcs(m_psz, psz, len)
1030 Вызывает setlocale(LC_ALL, locale)
```

<a id="sym-1910474"></a>

## CA2WEX::~CA2WEX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1033 · function

```
CA2WEX::~CA2WEX()
```

AST · строки 1033–1033

```
1033 Операция — delete[] m_psz
```

<a id="sym-1910475"></a>

## CA2WEX::operator LPWSTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1035 · function

```
CA2WEX::operator LPWSTR() const
```

Границы Ctags · строки 1035–1035

```
1035 Возвращает m_psz
```

<a id="sym-1910476"></a>

## CHandle::CHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1046 · prototype

```
CHandle::CHandle(HANDLE h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910477"></a>

## CHandle::~CHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1047 · prototype

```
CHandle::~CHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910478"></a>

## CHandle::operator HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinAdapter.h, строка 1048 · prototype

```
CHandle::operator HANDLE() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1910479"></a>

## StringCchPrintfA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 22 · prototype

```
HRESULT StringCchPrintfA(char * dst,size_t dstSize,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910480"></a>

## UIntAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 23 · prototype

```
HRESULT UIntAdd(UINT uAugend,UINT uAddend,UINT * puResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910481"></a>

## IntToUInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 24 · prototype

```
HRESULT IntToUInt(int in,UINT * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910482"></a>

## SizeTToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 25 · prototype

```
HRESULT SizeTToInt(size_t in,INT * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910483"></a>

## UInt32Mult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 26 · prototype

```
HRESULT UInt32Mult(UINT a,UINT b,UINT * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910484"></a>

## strnicmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 28 · prototype

```
int strnicmp(const char * str1,const char * str2,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910485"></a>

## _stricmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 29 · prototype

```
int _stricmp(const char * str1,const char * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910486"></a>

## _wcsicmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 30 · prototype

```
int _wcsicmp(const wchar_t * str1,const wchar_t * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910487"></a>

## _wcsnicmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 31 · prototype

```
int _wcsnicmp(const wchar_t * str1,const wchar_t * str2,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910488"></a>

## wsprintf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 32 · prototype

```
int wsprintf(wchar_t * wcs,const wchar_t * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910489"></a>

## _BitScanForward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 33 · prototype

```
unsigned char _BitScanForward(unsigned long * Index,unsigned long Mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910490"></a>

## CreateFile2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 35 · prototype

```
HANDLE CreateFile2(LPCWSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,DWORD dwCreationDisposition,void * pCreateExParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910491"></a>

## CreateFileW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 38 · prototype

```
HANDLE CreateFileW(LPCWSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,void * lpSecurityAttributes,DWORD dwCreationDisposition,DWORD dwFlagsAndAttributes,HANDLE hTemplateFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910492"></a>

## GetFileSizeEx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 42 · prototype

```
BOOL GetFileSizeEx(HANDLE hFile,PLARGE_INTEGER lpFileSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910493"></a>

## ReadFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 44 · prototype

```
BOOL ReadFile(HANDLE hFile,LPVOID lpBuffer,DWORD nNumberOfBytesToRead,LPDWORD lpNumberOfBytesRead,void * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910494"></a>

## WriteFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 46 · prototype

```
BOOL WriteFile(HANDLE hFile,LPCVOID lpBuffer,DWORD nNumberOfBytesToWrite,LPDWORD lpNumberOfBytesWritten,void * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910495"></a>

## CloseHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 49 · prototype

```
BOOL CloseHandle(HANDLE hObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910496"></a>

## HeapCreate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 52 · prototype

```
HANDLE HeapCreate(DWORD flOptions,SIZE_T dwInitialSize,SIZE_T dwMaximumSize)
```

Комментарий исходника

```
Windows-specific heap functions
```

<a id="sym-1910497"></a>

## HeapDestroy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 53 · prototype

```
BOOL HeapDestroy(HANDLE heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910498"></a>

## HeapAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 54 · prototype

```
LPVOID HeapAlloc(HANDLE hHeap,DWORD dwFlags,SIZE_T nBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910499"></a>

## HeapReAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 55 · prototype

```
LPVOID HeapReAlloc(HANDLE hHeap,DWORD dwFlags,LPVOID lpMem,SIZE_T dwBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910500"></a>

## HeapFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 56 · prototype

```
BOOL HeapFree(HANDLE hHeap,DWORD dwFlags,LPVOID lpMem)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1875](symbols-1911.md#sym-1910742)

<a id="sym-1910501"></a>

## HeapSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 57 · prototype

```
SIZE_T HeapSize(HANDLE hHeap,DWORD dwFlags,LPCVOID lpMem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910502"></a>

## GetProcessHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinFunctions.h, строка 58 · prototype

```
HANDLE GetProcessHeap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910503"></a>

## swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinIncludes.h, строка 60 · function

```
void swap(CComHeapPtr<T> & a,CComHeapPtr<T> & b)
```

AST · строки 60–64

```
61 Операция — T *c(a.m_pData)
62 Записывает в a.m_pData значение b.m_pData
63 Записывает в b.m_pData значение c
```

<a id="sym-1910504"></a>

## DxcCoGetMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/WinIncludes.h, строка 137 · prototype

```
HRESULT DxcCoGetMalloc(DWORD dwMemContext,IMalloc ** ppMalloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1910505"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 23 · function

```
bool operator ==(const D3D12_VIEWPORT & l,const D3D12_VIEWPORT & r)
```

AST · строки 23–27

```
24 Возвращает l.TopLeftX == r.TopLeftX && l.TopLeftY == r.TopLeftY && l.Width == r.Width && l.Height == r.Height && l.MinDepth == r.MinDepth && l.MaxDepth == r.MaxDepth
```

<a id="sym-1910506"></a>

## operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 30 · function

```
bool operator !=(const D3D12_VIEWPORT & l,const D3D12_VIEWPORT & r)
```

AST · строки 30–32

```
31 Возвращает !(l == r)
```

<a id="sym-1910507"></a>

## CD3DX12_RECT::CD3DX12_RECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 36 · prototype

```
CD3DX12_RECT::CD3DX12_RECT()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910508"></a>

## CD3DX12_RECT::CD3DX12_RECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 37 · function

```
CD3DX12_RECT::CD3DX12_RECT(const D3D12_RECT & o)
```

AST · строки 37–37

```
37 Инициализирует — : D3D12_RECT(o)
37 Пустое тело функции.
```

<a id="sym-1910509"></a>

## CD3DX12_RECT::CD3DX12_RECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 38 · function

```
CD3DX12_RECT::CD3DX12_RECT(LONG Left,LONG Top,LONG Right,LONG Bottom)
```

AST · строки 38–43

```
39 Записывает в left значение Left
40 Записывает в top значение Top
41 Записывает в right значение Right
42 Записывает в bottom значение Bottom
```

<a id="sym-1910510"></a>

## CD3DX12_VIEWPORT::CD3DX12_VIEWPORT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 48 · prototype

```
CD3DX12_VIEWPORT::CD3DX12_VIEWPORT()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910511"></a>

## CD3DX12_VIEWPORT::CD3DX12_VIEWPORT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 49 · function

```
CD3DX12_VIEWPORT::CD3DX12_VIEWPORT(const D3D12_VIEWPORT & o)
```

AST · строки 49–49

```
49 Инициализирует — : D3D12_VIEWPORT(o)
49 Пустое тело функции.
```

<a id="sym-1910512"></a>

## CD3DX12_VIEWPORT::CD3DX12_VIEWPORT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 50 · function

```
CD3DX12_VIEWPORT::CD3DX12_VIEWPORT(FLOAT topLeftX,FLOAT topLeftY,FLOAT width,FLOAT height,FLOAT minDepth=D3D12_MIN_DEPTH,FLOAT maxDepth=D3D12_MAX_DEPTH)
```

AST · строки 50–59

```
53 Записывает в TopLeftX значение topLeftX
54 Записывает в TopLeftY значение topLeftY
55 Записывает в Width значение width
56 Записывает в Height значение height
57 Записывает в MinDepth значение minDepth
58 Записывает в MaxDepth значение maxDepth
```

<a id="sym-1910513"></a>

## CD3DX12_VIEWPORT::CD3DX12_VIEWPORT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 60 · function

```
CD3DX12_VIEWPORT::CD3DX12_VIEWPORT(_In_ ID3D12Resource * pResource,UINT mipSlice=0,FLOAT topLeftX=0.0f,FLOAT topLeftY=0.0f,FLOAT minDepth=D3D12_MIN_DEPTH,FLOAT maxDepth=D3D12_MAX_DEPTH)
```

AST · строки 60–93

```
64 Объявляет — auto Desc = pResource->GetDesc();
65 Объявляет — const UINT64 SubresourceWidth = Desc.Width >> mipSlice;
66 Объявляет — const UINT64 SubresourceHeight = Desc.Height >> mipSlice;
67 Выбор ветви — switch (Desc.Dimension)
68   Ветка D3D12_RESOURCE_DIMENSION_BUFFER
69     Записывает в TopLeftX значение topLeftX
70     Записывает в TopLeftY значение 0.0f
71     Записывает в Width значение Desc.Width - topLeftX
72     Записывает в Height значение 1.0f
73     Выходит из ближайшего цикла или switch — break;
74   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE1D
75     Записывает в TopLeftX значение topLeftX
76     Записывает в TopLeftY значение 0.0f
77     Записывает в Width значение (SubresourceWidth ? SubresourceWidth : 1.0f) - topLeftX
78     Записывает в Height значение 1.0f
79     Выходит из ближайшего цикла или switch — break;
80   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE2D
81   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE3D
82     Записывает в TopLeftX значение topLeftX
83     Записывает в TopLeftY значение topLeftY
84     Записывает в Width значение (SubresourceWidth ? SubresourceWidth : 1.0f) - topLeftX
85     Записывает в Height значение (SubresourceHeight ? SubresourceHeight : 1.0f) - topLeftY
86     Выходит из ближайшего цикла или switch — break;
87   Ветка default
88     Выходит из ближайшего цикла или switch — break;
91 Записывает в MinDepth значение minDepth
92 Записывает в MaxDepth значение maxDepth
```

<a id="sym-1910514"></a>

## CD3DX12_BOX::CD3DX12_BOX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 98 · prototype

```
CD3DX12_BOX::CD3DX12_BOX()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910515"></a>

## CD3DX12_BOX::CD3DX12_BOX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 99 · function

```
CD3DX12_BOX::CD3DX12_BOX(const D3D12_BOX & o)
```

AST · строки 99–99

```
99 Инициализирует — : D3D12_BOX(o)
99 Пустое тело функции.
```

<a id="sym-1910516"></a>

## CD3DX12_BOX::CD3DX12_BOX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 100 · function

```
CD3DX12_BOX::CD3DX12_BOX(LONG Left,LONG Right)
```

AST · строки 100–107

```
101 Записывает в left значение static_cast<UINT>(Left)
102 Записывает в top значение 0
103 Записывает в front значение 0
104 Записывает в right значение static_cast<UINT>(Right)
105 Записывает в bottom значение 1
106 Записывает в back значение 1
```

<a id="sym-1910517"></a>

## CD3DX12_BOX::CD3DX12_BOX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 108 · function

```
CD3DX12_BOX::CD3DX12_BOX(LONG Left,LONG Top,LONG Right,LONG Bottom)
```

AST · строки 108–115

```
109 Записывает в left значение static_cast<UINT>(Left)
110 Записывает в top значение static_cast<UINT>(Top)
111 Записывает в front значение 0
112 Записывает в right значение static_cast<UINT>(Right)
113 Записывает в bottom значение static_cast<UINT>(Bottom)
114 Записывает в back значение 1
```

<a id="sym-1910518"></a>

## CD3DX12_BOX::CD3DX12_BOX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 116 · function

```
CD3DX12_BOX::CD3DX12_BOX(LONG Left,LONG Top,LONG Front,LONG Right,LONG Bottom,LONG Back)
```

AST · строки 116–124

```
118 Записывает в left значение static_cast<UINT>(Left)
119 Записывает в top значение static_cast<UINT>(Top)
120 Записывает в front значение static_cast<UINT>(Front)
121 Записывает в right значение static_cast<UINT>(Right)
122 Записывает в bottom значение static_cast<UINT>(Bottom)
123 Записывает в back значение static_cast<UINT>(Back)
```

<a id="sym-1910519"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 126 · function

```
bool operator ==(const D3D12_BOX & l,const D3D12_BOX & r)
```

AST · строки 126–129

```
127 Возвращает l.left == r.left && l.top == r.top && l.front == r.front && l.right == r.right && l.bottom == r.bottom && l.back == r.back
```

<a id="sym-1910520"></a>

## operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 130 · function

```
bool operator !=(const D3D12_BOX & l,const D3D12_BOX & r)
```

AST · строки 130–132

```
131 Возвращает !(l == r)
```

<a id="sym-1910521"></a>

## CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 136 · prototype

```
CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910522"></a>

## CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 137 · function

```
CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC(const D3D12_DEPTH_STENCIL_DESC & o)
```

AST · строки 137–138

```
138 Инициализирует — : D3D12_DEPTH_STENCIL_DESC(o)
138 Пустое тело функции.
```

<a id="sym-1910523"></a>

## CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 139 · function

```
CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC(CD3DX12_DEFAULT)
```

AST · строки 139–151

```
140 Записывает в DepthEnable значение TRUE
141 Записывает в DepthWriteMask значение D3D12_DEPTH_WRITE_MASK_ALL
142 Записывает в DepthFunc значение D3D12_COMPARISON_FUNC_LESS
143 Записывает в StencilEnable значение FALSE
144 Записывает в StencilReadMask значение D3D12_DEFAULT_STENCIL_READ_MASK
145 Записывает в StencilWriteMask значение D3D12_DEFAULT_STENCIL_WRITE_MASK
146 Объявляет — const D3D12_DEPTH_STENCILOP_DESC defaultStencilOp = { D3D12_STENCIL_OP_KEEP, D3D12_STENCIL_OP_KEEP, D3D12_STENCIL_OP_KEEP, D3D12_COMPARISON_FUNC_ALWAYS};
149 Записывает в FrontFace значение defaultStencilOp
150 Записывает в BackFace значение defaultStencilOp
```

<a id="sym-1910524"></a>

## CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 152 · function

```
CD3DX12_DEPTH_STENCIL_DESC::CD3DX12_DEPTH_STENCIL_DESC(BOOL depthEnable,D3D12_DEPTH_WRITE_MASK depthWriteMask,D3D12_COMPARISON_FUNC depthFunc,BOOL stencilEnable,UINT8 stencilReadMask,UINT8 stencilWriteMask,D3D12_STENCIL_OP frontStencilFailOp,D3D12_STENCIL_OP frontStencilDepthFailOp,D3D12_STENCIL_OP frontStencilPassOp,D3D12_COMPARISON_FUNC frontStencilFunc,D3D12_STENCIL_OP backStencilFailOp,D3D12_STENCIL_OP backStencilDepthFailOp,D3D12_STENCIL_OP backStencilPassOp,D3D12_COMPARISON_FUNC backStencilFunc)
```

AST · строки 152–179

```
165 Записывает в DepthEnable значение depthEnable
166 Записывает в DepthWriteMask значение depthWriteMask
167 Записывает в DepthFunc значение depthFunc
168 Записывает в StencilEnable значение stencilEnable
169 Записывает в StencilReadMask значение stencilReadMask
170 Записывает в StencilWriteMask значение stencilWriteMask
171 Записывает в FrontFace.StencilFailOp значение frontStencilFailOp
172 Записывает в FrontFace.StencilDepthFailOp значение frontStencilDepthFailOp
173 Записывает в FrontFace.StencilPassOp значение frontStencilPassOp
174 Записывает в FrontFace.StencilFunc значение frontStencilFunc
175 Записывает в BackFace.StencilFailOp значение backStencilFailOp
176 Записывает в BackFace.StencilDepthFailOp значение backStencilDepthFailOp
177 Записывает в BackFace.StencilPassOp значение backStencilPassOp
178 Записывает в BackFace.StencilFunc значение backStencilFunc
```

<a id="sym-1910525"></a>

## CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 184 · prototype

```
CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910526"></a>

## CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 185 · function

```
CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1(const D3D12_DEPTH_STENCIL_DESC1 & o)
```

AST · строки 185–186

```
186 Инициализирует — : D3D12_DEPTH_STENCIL_DESC1(o)
186 Пустое тело функции.
```

<a id="sym-1910527"></a>

## CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 187 · function

```
CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1(const D3D12_DEPTH_STENCIL_DESC & o)
```

AST · строки 187–203

```
188 Записывает в DepthEnable значение o.DepthEnable
189 Записывает в DepthWriteMask значение o.DepthWriteMask
190 Записывает в DepthFunc значение o.DepthFunc
191 Записывает в StencilEnable значение o.StencilEnable
192 Записывает в StencilReadMask значение o.StencilReadMask
193 Записывает в StencilWriteMask значение o.StencilWriteMask
194 Записывает в FrontFace.StencilFailOp значение o.FrontFace.StencilFailOp
195 Записывает в FrontFace.StencilDepthFailOp значение o.FrontFace.StencilDepthFailOp
196 Записывает в FrontFace.StencilPassOp значение o.FrontFace.StencilPassOp
197 Записывает в FrontFace.StencilFunc значение o.FrontFace.StencilFunc
198 Записывает в BackFace.StencilFailOp значение o.BackFace.StencilFailOp
199 Записывает в BackFace.StencilDepthFailOp значение o.BackFace.StencilDepthFailOp
200 Записывает в BackFace.StencilPassOp значение o.BackFace.StencilPassOp
201 Записывает в BackFace.StencilFunc значение o.BackFace.StencilFunc
202 Записывает в DepthBoundsTestEnable значение FALSE
```

<a id="sym-1910528"></a>

## CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 204 · function

```
CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1(CD3DX12_DEFAULT)
```

AST · строки 204–217

```
205 Записывает в DepthEnable значение TRUE
206 Записывает в DepthWriteMask значение D3D12_DEPTH_WRITE_MASK_ALL
207 Записывает в DepthFunc значение D3D12_COMPARISON_FUNC_LESS
208 Записывает в StencilEnable значение FALSE
209 Записывает в StencilReadMask значение D3D12_DEFAULT_STENCIL_READ_MASK
210 Записывает в StencilWriteMask значение D3D12_DEFAULT_STENCIL_WRITE_MASK
211 Объявляет — const D3D12_DEPTH_STENCILOP_DESC defaultStencilOp = { D3D12_STENCIL_OP_KEEP, D3D12_STENCIL_OP_KEEP, D3D12_STENCIL_OP_KEEP, D3D12_COMPARISON_FUNC_ALWAYS};
214 Записывает в FrontFace значение defaultStencilOp
215 Записывает в BackFace значение defaultStencilOp
216 Записывает в DepthBoundsTestEnable значение FALSE
```

<a id="sym-1910529"></a>

## CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 218 · function

```
CD3DX12_DEPTH_STENCIL_DESC1::CD3DX12_DEPTH_STENCIL_DESC1(BOOL depthEnable,D3D12_DEPTH_WRITE_MASK depthWriteMask,D3D12_COMPARISON_FUNC depthFunc,BOOL stencilEnable,UINT8 stencilReadMask,UINT8 stencilWriteMask,D3D12_STENCIL_OP frontStencilFailOp,D3D12_STENCIL_OP frontStencilDepthFailOp,D3D12_STENCIL_OP frontStencilPassOp,D3D12_COMPARISON_FUNC frontStencilFunc,D3D12_STENCIL_OP backStencilFailOp,D3D12_STENCIL_OP backStencilDepthFailOp,D3D12_STENCIL_OP backStencilPassOp,D3D12_COMPARISON_FUNC backStencilFunc,BOOL depthBoundsTestEnable)
```

AST · строки 218–245

```
230 Записывает в DepthEnable значение depthEnable
231 Записывает в DepthWriteMask значение depthWriteMask
232 Записывает в DepthFunc значение depthFunc
233 Записывает в StencilEnable значение stencilEnable
234 Записывает в StencilReadMask значение stencilReadMask
235 Записывает в StencilWriteMask значение stencilWriteMask
236 Записывает в FrontFace.StencilFailOp значение frontStencilFailOp
237 Записывает в FrontFace.StencilDepthFailOp значение frontStencilDepthFailOp
238 Записывает в FrontFace.StencilPassOp значение frontStencilPassOp
239 Записывает в FrontFace.StencilFunc значение frontStencilFunc
240 Записывает в BackFace.StencilFailOp значение backStencilFailOp
241 Записывает в BackFace.StencilDepthFailOp значение backStencilDepthFailOp
242 Записывает в BackFace.StencilPassOp значение backStencilPassOp
243 Записывает в BackFace.StencilFunc значение backStencilFunc
244 Записывает в DepthBoundsTestEnable значение depthBoundsTestEnable
```

<a id="sym-1910530"></a>

## CD3DX12_DEPTH_STENCIL_DESC1::operator D3D12_DEPTH_STENCIL_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 246 · function

```
CD3DX12_DEPTH_STENCIL_DESC1::operator D3D12_DEPTH_STENCIL_DESC() const
```

Границы Ctags · строки 246–263

```
247 Объявляет — D3D12_DEPTH_STENCIL_DESC D;
248 Записывает в D.DepthEnable значение DepthEnable
249 Записывает в D.DepthWriteMask значение DepthWriteMask
250 Записывает в D.DepthFunc значение DepthFunc
251 Записывает в D.StencilEnable значение StencilEnable
252 Записывает в D.StencilReadMask значение StencilReadMask
253 Записывает в D.StencilWriteMask значение StencilWriteMask
254 Записывает в D.FrontFace.StencilFailOp значение FrontFace.StencilFailOp
255 Записывает в D.FrontFace.StencilDepthFailOp значение FrontFace.StencilDepthFailOp
256 Записывает в D.FrontFace.StencilPassOp значение FrontFace.StencilPassOp
257 Записывает в D.FrontFace.StencilFunc значение FrontFace.StencilFunc
258 Записывает в D.BackFace.StencilFailOp значение BackFace.StencilFailOp
259 Записывает в D.BackFace.StencilDepthFailOp значение BackFace.StencilDepthFailOp
260 Записывает в D.BackFace.StencilPassOp значение BackFace.StencilPassOp
261 Записывает в D.BackFace.StencilFunc значение BackFace.StencilFunc
262 Возвращает D
```

<a id="sym-1910531"></a>

## CD3DX12_BLEND_DESC::CD3DX12_BLEND_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 268 · prototype

```
CD3DX12_BLEND_DESC::CD3DX12_BLEND_DESC()
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910532"></a>

## CD3DX12_BLEND_DESC::CD3DX12_BLEND_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 269 · function

```
CD3DX12_BLEND_DESC::CD3DX12_BLEND_DESC(const D3D12_BLEND_DESC & o)
```

AST · строки 269–270

```
270 Инициализирует — : D3D12_BLEND_DESC(o)
270 Пустое тело функции.
```

<a id="sym-1910533"></a>

## CD3DX12_BLEND_DESC::CD3DX12_BLEND_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 271 · function

```
CD3DX12_BLEND_DESC::CD3DX12_BLEND_DESC(CD3DX12_DEFAULT)
```

AST · строки 271–288

```
272 Записывает в AlphaToCoverageEnable значение FALSE
273 Записывает в IndependentBlendEnable значение FALSE
274 Объявляет — const D3D12_RENDER_TARGET_BLEND_DESC defaultRenderTargetBlendDesc = { FALSE, FALSE, D3D12_BLEND_ONE, D3D12_BLEND_ZERO, D3D12_BLEND_OP_ADD, D3D12_BLEND_ONE, D3D12_BLEND_ZERO, D3D12_BLEND_OP_ADD, D3D12_LOGIC_OP_NOOP, D3D12_COLOR_WRITE_ENABLE_ALL, };
286 Цикл — for (UINT i = 0; i < D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT; ++i)
287   Записывает в RenderTarget[i] значение defaultRenderTargetBlendDesc
```

<a id="sym-1910534"></a>

## CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 293 · prototype

```
CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910535"></a>

## CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 294 · function

```
CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC(const D3D12_RASTERIZER_DESC & o)
```

AST · строки 294–295

```
295 Инициализирует — : D3D12_RASTERIZER_DESC(o)
295 Пустое тело функции.
```

<a id="sym-1910536"></a>

## CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 296 · function

```
CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC(CD3DX12_DEFAULT)
```

AST · строки 296–308

```
297 Записывает в FillMode значение D3D12_FILL_MODE_SOLID
298 Записывает в CullMode значение D3D12_CULL_MODE_BACK
299 Записывает в FrontCounterClockwise значение FALSE
300 Записывает в DepthBias значение D3D12_DEFAULT_DEPTH_BIAS
301 Записывает в DepthBiasClamp значение D3D12_DEFAULT_DEPTH_BIAS_CLAMP
302 Записывает в SlopeScaledDepthBias значение D3D12_DEFAULT_SLOPE_SCALED_DEPTH_BIAS
303 Записывает в DepthClipEnable значение TRUE
304 Записывает в MultisampleEnable значение FALSE
305 Записывает в AntialiasedLineEnable значение FALSE
306 Записывает в ForcedSampleCount значение 0
307 Записывает в ConservativeRaster значение D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF
```

<a id="sym-1910537"></a>

## CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 309 · function

```
CD3DX12_RASTERIZER_DESC::CD3DX12_RASTERIZER_DESC(D3D12_FILL_MODE fillMode,D3D12_CULL_MODE cullMode,BOOL frontCounterClockwise,INT depthBias,FLOAT depthBiasClamp,FLOAT slopeScaledDepthBias,BOOL depthClipEnable,BOOL multisampleEnable,BOOL antialiasedLineEnable,UINT forcedSampleCount,D3D12_CONSERVATIVE_RASTERIZATION_MODE conservativeRaster)
```

AST · строки 309–326

```
315 Записывает в FillMode значение fillMode
316 Записывает в CullMode значение cullMode
317 Записывает в FrontCounterClockwise значение frontCounterClockwise
318 Записывает в DepthBias значение depthBias
319 Записывает в DepthBiasClamp значение depthBiasClamp
320 Записывает в SlopeScaledDepthBias значение slopeScaledDepthBias
321 Записывает в DepthClipEnable значение depthClipEnable
322 Записывает в MultisampleEnable значение multisampleEnable
323 Записывает в AntialiasedLineEnable значение antialiasedLineEnable
324 Записывает в ForcedSampleCount значение forcedSampleCount
325 Записывает в ConservativeRaster значение conservativeRaster
```

<a id="sym-1910538"></a>

## CD3DX12_RESOURCE_ALLOCATION_INFO::CD3DX12_RESOURCE_ALLOCATION_INFO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 332 · prototype

```
CD3DX12_RESOURCE_ALLOCATION_INFO::CD3DX12_RESOURCE_ALLOCATION_INFO()
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910539"></a>

## CD3DX12_RESOURCE_ALLOCATION_INFO::CD3DX12_RESOURCE_ALLOCATION_INFO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 333 · function

```
CD3DX12_RESOURCE_ALLOCATION_INFO::CD3DX12_RESOURCE_ALLOCATION_INFO(const D3D12_RESOURCE_ALLOCATION_INFO & o)
```

AST · строки 333–335

```
335 Инициализирует — : D3D12_RESOURCE_ALLOCATION_INFO(o)
335 Пустое тело функции.
```

<a id="sym-1910540"></a>

## CD3DX12_RESOURCE_ALLOCATION_INFO::CD3DX12_RESOURCE_ALLOCATION_INFO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 336 · function

```
CD3DX12_RESOURCE_ALLOCATION_INFO::CD3DX12_RESOURCE_ALLOCATION_INFO(UINT64 size,UINT64 alignment)
```

AST · строки 336–339

```
337 Записывает в SizeInBytes значение size
338 Записывает в Alignment значение alignment
```

<a id="sym-1910541"></a>

## CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 344 · prototype

```
CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES()
```

Явное объявление · строки 344–344

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910542"></a>

## CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 345 · function

```
CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES(const D3D12_HEAP_PROPERTIES & o)
```

AST · строки 345–346

```
346 Инициализирует — : D3D12_HEAP_PROPERTIES(o)
346 Пустое тело функции.
```

<a id="sym-1910543"></a>

## CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 347 · function

```
CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES(D3D12_CPU_PAGE_PROPERTY cpuPageProperty,D3D12_MEMORY_POOL memoryPoolPreference,UINT creationNodeMask=1,UINT nodeMask=1)
```

AST · строки 347–355

```
350 Записывает в Type значение D3D12_HEAP_TYPE_CUSTOM
351 Записывает в CPUPageProperty значение cpuPageProperty
352 Записывает в MemoryPoolPreference значение memoryPoolPreference
353 Записывает в CreationNodeMask значение creationNodeMask
354 Записывает в VisibleNodeMask значение nodeMask
```

<a id="sym-1910544"></a>

## CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 356 · function

```
CD3DX12_HEAP_PROPERTIES::CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE type,UINT creationNodeMask=1,UINT nodeMask=1)
```

AST · строки 356–364

```
359 Записывает в Type значение type
360 Записывает в CPUPageProperty значение D3D12_CPU_PAGE_PROPERTY_UNKNOWN
361 Записывает в MemoryPoolPreference значение D3D12_MEMORY_POOL_UNKNOWN
362 Записывает в CreationNodeMask значение creationNodeMask
363 Записывает в VisibleNodeMask значение nodeMask
```

<a id="sym-1910545"></a>

## CD3DX12_HEAP_PROPERTIES::IsCPUAccessible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 365 · function

```
bool CD3DX12_HEAP_PROPERTIES::IsCPUAccessible() const
```

AST · строки 365–370

```
366 Возвращает Type == D3D12_HEAP_TYPE_UPLOAD || Type == D3D12_HEAP_TYPE_READBACK || (Type == D3D12_HEAP_TYPE_CUSTOM && (CPUPageProperty == D3D12_CPU_PAGE_PROPERTY_WRITE_COMBINE || CPUPageProperty == D3D12_CPU_PAGE_PROPERTY_WRITE_BACK))
```

<a id="sym-1910546"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 372 · function

```
bool operator ==(const D3D12_HEAP_PROPERTIES & l,const D3D12_HEAP_PROPERTIES & r)
```

AST · строки 372–378

```
374 Возвращает l.Type == r.Type && l.CPUPageProperty == r.CPUPageProperty && l.MemoryPoolPreference == r.MemoryPoolPreference && l.CreationNodeMask == r.CreationNodeMask && l.VisibleNodeMask == r.VisibleNodeMask
```

<a id="sym-1910547"></a>

## operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 379 · function

```
bool operator !=(const D3D12_HEAP_PROPERTIES & l,const D3D12_HEAP_PROPERTIES & r)
```

AST · строки 379–382

```
381 Возвращает !(l == r)
```

<a id="sym-1910548"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 386 · prototype

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC()
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910549"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 387 · function

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC(const D3D12_HEAP_DESC & o)
```

AST · строки 387–387

```
387 Инициализирует — : D3D12_HEAP_DESC(o)
387 Пустое тело функции.
```

<a id="sym-1910550"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 388 · function

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC(UINT64 size,D3D12_HEAP_PROPERTIES properties,UINT64 alignment=0,D3D12_HEAP_FLAGS flags=D3D12_HEAP_FLAG_NONE)
```

AST · строки 388–395

```
391 Записывает в SizeInBytes значение size
392 Записывает в Properties значение properties
393 Записывает в Alignment значение alignment
394 Записывает в Flags значение flags
```

<a id="sym-1910551"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 396 · function

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC(UINT64 size,D3D12_HEAP_TYPE type,UINT64 alignment=0,D3D12_HEAP_FLAGS flags=D3D12_HEAP_FLAG_NONE)
```

AST · строки 396–402

```
398 Записывает в SizeInBytes значение size
399 Записывает в Properties значение CD3DX12_HEAP_PROPERTIES(type)
400 Записывает в Alignment значение alignment
401 Записывает в Flags значение flags
```

<a id="sym-1910552"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 403 · function

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC(UINT64 size,D3D12_CPU_PAGE_PROPERTY cpuPageProperty,D3D12_MEMORY_POOL memoryPoolPreference,UINT64 alignment=0,D3D12_HEAP_FLAGS flags=D3D12_HEAP_FLAG_NONE)
```

AST · строки 403–411

```
407 Записывает в SizeInBytes значение size
408 Записывает в Properties значение CD3DX12_HEAP_PROPERTIES(cpuPageProperty, memoryPoolPreference)
409 Записывает в Alignment значение alignment
410 Записывает в Flags значение flags
```

<a id="sym-1910553"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 412 · function

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC(const D3D12_RESOURCE_ALLOCATION_INFO & resAllocInfo,D3D12_HEAP_PROPERTIES properties,D3D12_HEAP_FLAGS flags=D3D12_HEAP_FLAG_NONE)
```

AST · строки 412–419

```
415 Записывает в SizeInBytes значение resAllocInfo.SizeInBytes
416 Записывает в Properties значение properties
417 Записывает в Alignment значение resAllocInfo.Alignment
418 Записывает в Flags значение flags
```

<a id="sym-1910554"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 420 · function

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC(const D3D12_RESOURCE_ALLOCATION_INFO & resAllocInfo,D3D12_HEAP_TYPE type,D3D12_HEAP_FLAGS flags=D3D12_HEAP_FLAG_NONE)
```

AST · строки 420–427

```
423 Записывает в SizeInBytes значение resAllocInfo.SizeInBytes
424 Записывает в Properties значение CD3DX12_HEAP_PROPERTIES(type)
425 Записывает в Alignment значение resAllocInfo.Alignment
426 Записывает в Flags значение flags
```

<a id="sym-1910555"></a>

## CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 428 · function

```
CD3DX12_HEAP_DESC::CD3DX12_HEAP_DESC(const D3D12_RESOURCE_ALLOCATION_INFO & resAllocInfo,D3D12_CPU_PAGE_PROPERTY cpuPageProperty,D3D12_MEMORY_POOL memoryPoolPreference,D3D12_HEAP_FLAGS flags=D3D12_HEAP_FLAG_NONE)
```

AST · строки 428–436

```
432 Записывает в SizeInBytes значение resAllocInfo.SizeInBytes
433 Записывает в Properties значение CD3DX12_HEAP_PROPERTIES(cpuPageProperty, memoryPoolPreference)
434 Записывает в Alignment значение resAllocInfo.Alignment
435 Записывает в Flags значение flags
```

<a id="sym-1910556"></a>

## CD3DX12_HEAP_DESC::IsCPUAccessible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 437 · function

```
bool CD3DX12_HEAP_DESC::IsCPUAccessible() const
```

AST · строки 437–440

```
438 Возвращает static_cast<const CD3DX12_HEAP_PROPERTIES *>(&Properties) ->IsCPUAccessible()
```

<a id="sym-1910557"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 442 · function

```
bool operator ==(const D3D12_HEAP_DESC & l,const D3D12_HEAP_DESC & r)
```

AST · строки 442–445

```
443 Возвращает l.SizeInBytes == r.SizeInBytes && l.Properties == r.Properties && l.Alignment == r.Alignment && l.Flags == r.Flags
```

<a id="sym-1910558"></a>

## operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 446 · function

```
bool operator !=(const D3D12_HEAP_DESC & l,const D3D12_HEAP_DESC & r)
```

AST · строки 446–448

```
447 Возвращает !(l == r)
```

<a id="sym-1910559"></a>

## CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 452 · prototype

```
CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE()
```

Явное объявление · строки 452–452

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910560"></a>

## CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 453 · function

```
CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE(const D3D12_CLEAR_VALUE & o)
```

AST · строки 453–454

```
454 Инициализирует — : D3D12_CLEAR_VALUE(o)
454 Пустое тело функции.
```

<a id="sym-1910561"></a>

## CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 455 · function

```
CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE(DXGI_FORMAT format,const FLOAT color[4])
```

AST · строки 455–458

```
456 Записывает в Format значение format
457 Вызывает memcpy(Color, color, sizeof(Color))
```

<a id="sym-1910562"></a>

## CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 459 · function

```
CD3DX12_CLEAR_VALUE::CD3DX12_CLEAR_VALUE(DXGI_FORMAT format,FLOAT depth,UINT8 stencil)
```

AST · строки 459–465

```
460 Записывает в Format значение format
461 Вызывает memset(&Color, 0, sizeof(Color))
463 Вызывает memcpy(&DepthStencil.Depth, &depth, sizeof(depth))
464 Записывает в DepthStencil.Stencil значение stencil
```

<a id="sym-1910563"></a>

## CD3DX12_RANGE::CD3DX12_RANGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 470 · prototype

```
CD3DX12_RANGE::CD3DX12_RANGE()
```

Явное объявление · строки 470–470

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910564"></a>

## CD3DX12_RANGE::CD3DX12_RANGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 471 · function

```
CD3DX12_RANGE::CD3DX12_RANGE(const D3D12_RANGE & o)
```

AST · строки 471–471

```
471 Инициализирует — : D3D12_RANGE(o)
471 Пустое тело функции.
```

<a id="sym-1910565"></a>

## CD3DX12_RANGE::CD3DX12_RANGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 472 · function

```
CD3DX12_RANGE::CD3DX12_RANGE(SIZE_T begin,SIZE_T end)
```

AST · строки 472–475

```
473 Записывает в Begin значение begin
474 Записывает в End значение end
```

<a id="sym-1910566"></a>

## CD3DX12_RANGE_UINT64::CD3DX12_RANGE_UINT64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 480 · prototype

```
CD3DX12_RANGE_UINT64::CD3DX12_RANGE_UINT64()
```

Явное объявление · строки 480–480

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910567"></a>

## CD3DX12_RANGE_UINT64::CD3DX12_RANGE_UINT64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 481 · function

```
CD3DX12_RANGE_UINT64::CD3DX12_RANGE_UINT64(const D3D12_RANGE_UINT64 & o)
```

AST · строки 481–482

```
482 Инициализирует — : D3D12_RANGE_UINT64(o)
482 Пустое тело функции.
```

<a id="sym-1910568"></a>

## CD3DX12_RANGE_UINT64::CD3DX12_RANGE_UINT64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 483 · function

```
CD3DX12_RANGE_UINT64::CD3DX12_RANGE_UINT64(UINT64 begin,UINT64 end)
```

AST · строки 483–486

```
484 Записывает в Begin значение begin
485 Записывает в End значение end
```

<a id="sym-1910569"></a>

## CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 492 · prototype

```
CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64()
```

Явное объявление · строки 492–492

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910570"></a>

## CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 493 · function

```
CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64(const D3D12_SUBRESOURCE_RANGE_UINT64 & o)
```

AST · строки 493–495

```
495 Инициализирует — : D3D12_SUBRESOURCE_RANGE_UINT64(o)
495 Пустое тело функции.
```

<a id="sym-1910571"></a>

## CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 496 · function

```
CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64(UINT subresource,const D3D12_RANGE_UINT64 & range)
```

AST · строки 496–500

```
498 Записывает в Subresource значение subresource
499 Записывает в Range значение range
```

<a id="sym-1910572"></a>

## CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 501 · function

```
CD3DX12_SUBRESOURCE_RANGE_UINT64::CD3DX12_SUBRESOURCE_RANGE_UINT64(UINT subresource,UINT64 begin,UINT64 end)
```

AST · строки 501–505

```
502 Записывает в Subresource значение subresource
503 Записывает в Range.Begin значение begin
504 Записывает в Range.End значение end
```

<a id="sym-1910573"></a>

## CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 510 · prototype

```
CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE()
```

Явное объявление · строки 510–510

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910574"></a>

## CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 511 · function

```
CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE(const D3D12_SHADER_BYTECODE & o)
```

AST · строки 511–512

```
512 Инициализирует — : D3D12_SHADER_BYTECODE(o)
512 Пустое тело функции.
```

<a id="sym-1910575"></a>

## CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 513 · function

```
CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE(_In_ ID3DBlob * pShaderBlob)
```

AST · строки 513–516

```
514 Записывает в pShaderBytecode значение pShaderBlob->GetBufferPointer()
515 Записывает в BytecodeLength значение pShaderBlob->GetBufferSize()
```

<a id="sym-1910576"></a>

## CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 517 · function

```
CD3DX12_SHADER_BYTECODE::CD3DX12_SHADER_BYTECODE(const void * _pShaderBytecode,SIZE_T bytecodeLength)
```

AST · строки 517–520

```
518 Записывает в pShaderBytecode значение _pShaderBytecode
519 Записывает в BytecodeLength значение bytecodeLength
```

<a id="sym-1910577"></a>

## CD3DX12_TILED_RESOURCE_COORDINATE::CD3DX12_TILED_RESOURCE_COORDINATE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 526 · prototype

```
CD3DX12_TILED_RESOURCE_COORDINATE::CD3DX12_TILED_RESOURCE_COORDINATE()
```

Явное объявление · строки 526–526

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910578"></a>

## CD3DX12_TILED_RESOURCE_COORDINATE::CD3DX12_TILED_RESOURCE_COORDINATE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 527 · function

```
CD3DX12_TILED_RESOURCE_COORDINATE::CD3DX12_TILED_RESOURCE_COORDINATE(const D3D12_TILED_RESOURCE_COORDINATE & o)
```

AST · строки 527–529

```
529 Инициализирует — : D3D12_TILED_RESOURCE_COORDINATE(o)
529 Пустое тело функции.
```

<a id="sym-1910579"></a>

## CD3DX12_TILED_RESOURCE_COORDINATE::CD3DX12_TILED_RESOURCE_COORDINATE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 530 · function

```
CD3DX12_TILED_RESOURCE_COORDINATE::CD3DX12_TILED_RESOURCE_COORDINATE(UINT x,UINT y,UINT z,UINT subresource)
```

AST · строки 530–535

```
531 Записывает в X значение x
532 Записывает в Y значение y
533 Записывает в Z значение z
534 Записывает в Subresource значение subresource
```

<a id="sym-1910580"></a>

## CD3DX12_TILE_REGION_SIZE::CD3DX12_TILE_REGION_SIZE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 540 · prototype

```
CD3DX12_TILE_REGION_SIZE::CD3DX12_TILE_REGION_SIZE()
```

Явное объявление · строки 540–540

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910581"></a>

## CD3DX12_TILE_REGION_SIZE::CD3DX12_TILE_REGION_SIZE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 541 · function

```
CD3DX12_TILE_REGION_SIZE::CD3DX12_TILE_REGION_SIZE(const D3D12_TILE_REGION_SIZE & o)
```

AST · строки 541–542

```
542 Инициализирует — : D3D12_TILE_REGION_SIZE(o)
542 Пустое тело функции.
```

<a id="sym-1910582"></a>

## CD3DX12_TILE_REGION_SIZE::CD3DX12_TILE_REGION_SIZE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 543 · function

```
CD3DX12_TILE_REGION_SIZE::CD3DX12_TILE_REGION_SIZE(UINT numTiles,BOOL useBox,UINT width,UINT16 height,UINT16 depth)
```

AST · строки 543–550

```
545 Записывает в NumTiles значение numTiles
546 Записывает в UseBox значение useBox
547 Записывает в Width значение width
548 Записывает в Height значение height
549 Записывает в Depth значение depth
```

<a id="sym-1910583"></a>

## CD3DX12_SUBRESOURCE_TILING::CD3DX12_SUBRESOURCE_TILING

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 555 · prototype

```
CD3DX12_SUBRESOURCE_TILING::CD3DX12_SUBRESOURCE_TILING()
```

Явное объявление · строки 555–555

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910584"></a>

## CD3DX12_SUBRESOURCE_TILING::CD3DX12_SUBRESOURCE_TILING

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 556 · function

```
CD3DX12_SUBRESOURCE_TILING::CD3DX12_SUBRESOURCE_TILING(const D3D12_SUBRESOURCE_TILING & o)
```

AST · строки 556–557

```
557 Инициализирует — : D3D12_SUBRESOURCE_TILING(o)
557 Пустое тело функции.
```

<a id="sym-1910585"></a>

## CD3DX12_SUBRESOURCE_TILING::CD3DX12_SUBRESOURCE_TILING

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 558 · function

```
CD3DX12_SUBRESOURCE_TILING::CD3DX12_SUBRESOURCE_TILING(UINT widthInTiles,UINT16 heightInTiles,UINT16 depthInTiles,UINT startTileIndexInOverallResource)
```

AST · строки 558–565

```
561 Записывает в WidthInTiles значение widthInTiles
562 Записывает в HeightInTiles значение heightInTiles
563 Записывает в DepthInTiles значение depthInTiles
564 Записывает в StartTileIndexInOverallResource значение startTileIndexInOverallResource
```

<a id="sym-1910586"></a>

## CD3DX12_TILE_SHAPE::CD3DX12_TILE_SHAPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 570 · prototype

```
CD3DX12_TILE_SHAPE::CD3DX12_TILE_SHAPE()
```

Явное объявление · строки 570–570

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910587"></a>

## CD3DX12_TILE_SHAPE::CD3DX12_TILE_SHAPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 571 · function

```
CD3DX12_TILE_SHAPE::CD3DX12_TILE_SHAPE(const D3D12_TILE_SHAPE & o)
```

AST · строки 571–572

```
572 Инициализирует — : D3D12_TILE_SHAPE(o)
572 Пустое тело функции.
```

<a id="sym-1910588"></a>

## CD3DX12_TILE_SHAPE::CD3DX12_TILE_SHAPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 573 · function

```
CD3DX12_TILE_SHAPE::CD3DX12_TILE_SHAPE(UINT widthInTexels,UINT heightInTexels,UINT depthInTexels)
```

AST · строки 573–578

```
575 Записывает в WidthInTexels значение widthInTexels
576 Записывает в HeightInTexels значение heightInTexels
577 Записывает в DepthInTexels значение depthInTexels
```

<a id="sym-1910589"></a>

## CD3DX12_RESOURCE_BARRIER::CD3DX12_RESOURCE_BARRIER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 583 · prototype

```
CD3DX12_RESOURCE_BARRIER::CD3DX12_RESOURCE_BARRIER()
```

Явное объявление · строки 583–583

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910590"></a>

## CD3DX12_RESOURCE_BARRIER::CD3DX12_RESOURCE_BARRIER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 584 · function

```
CD3DX12_RESOURCE_BARRIER::CD3DX12_RESOURCE_BARRIER(const D3D12_RESOURCE_BARRIER & o)
```

AST · строки 584–585

```
585 Инициализирует — : D3D12_RESOURCE_BARRIER(o)
585 Пустое тело функции.
```

<a id="sym-1910591"></a>

## CD3DX12_RESOURCE_BARRIER::Transition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 586 · function

```
CD3DX12_RESOURCE_BARRIER CD3DX12_RESOURCE_BARRIER::Transition(_In_ ID3D12Resource * pResource,D3D12_RESOURCE_STATES stateBefore,D3D12_RESOURCE_STATES stateAfter,UINT subresource=D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,D3D12_RESOURCE_BARRIER_FLAGS flags=D3D12_RESOURCE_BARRIER_FLAG_NONE)
```

AST · строки 586–600

```
591 Объявляет — CD3DX12_RESOURCE_BARRIER result = {};
592 Объявляет — D3D12_RESOURCE_BARRIER &barrier = result;
593 Записывает в result.Type значение D3D12_RESOURCE_BARRIER_TYPE_TRANSITION
594 Записывает в result.Flags значение flags
595 Записывает в barrier.Transition.pResource значение pResource
596 Записывает в barrier.Transition.StateBefore значение stateBefore
597 Записывает в barrier.Transition.StateAfter значение stateAfter
598 Записывает в barrier.Transition.Subresource значение subresource
599 Возвращает result
```

<a id="sym-1910592"></a>

## CD3DX12_RESOURCE_BARRIER::Aliasing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 602 · function

```
CD3DX12_RESOURCE_BARRIER CD3DX12_RESOURCE_BARRIER::Aliasing(_In_ ID3D12Resource * pResourceBefore,_In_ ID3D12Resource * pResourceAfter)
```

AST · строки 602–610

```
604 Объявляет — CD3DX12_RESOURCE_BARRIER result = {};
605 Объявляет — D3D12_RESOURCE_BARRIER &barrier = result;
606 Записывает в result.Type значение D3D12_RESOURCE_BARRIER_TYPE_ALIASING
607 Записывает в barrier.Aliasing.pResourceBefore значение pResourceBefore
608 Записывает в barrier.Aliasing.pResourceAfter значение pResourceAfter
609 Возвращает result
```

<a id="sym-1910593"></a>

## CD3DX12_RESOURCE_BARRIER::UAV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 611 · function

```
CD3DX12_RESOURCE_BARRIER CD3DX12_RESOURCE_BARRIER::UAV(_In_ ID3D12Resource * pResource)
```

AST · строки 611–617

```
612 Объявляет — CD3DX12_RESOURCE_BARRIER result = {};
613 Объявляет — D3D12_RESOURCE_BARRIER &barrier = result;
614 Записывает в result.Type значение D3D12_RESOURCE_BARRIER_TYPE_UAV
615 Записывает в barrier.UAV.pResource значение pResource
616 Возвращает result
```

<a id="sym-1910594"></a>

## CD3DX12_PACKED_MIP_INFO::CD3DX12_PACKED_MIP_INFO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 622 · prototype

```
CD3DX12_PACKED_MIP_INFO::CD3DX12_PACKED_MIP_INFO()
```

Явное объявление · строки 622–622

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910595"></a>

## CD3DX12_PACKED_MIP_INFO::CD3DX12_PACKED_MIP_INFO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 623 · function

```
CD3DX12_PACKED_MIP_INFO::CD3DX12_PACKED_MIP_INFO(const D3D12_PACKED_MIP_INFO & o)
```

AST · строки 623–624

```
624 Инициализирует — : D3D12_PACKED_MIP_INFO(o)
624 Пустое тело функции.
```

<a id="sym-1910596"></a>

## CD3DX12_PACKED_MIP_INFO::CD3DX12_PACKED_MIP_INFO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 625 · function

```
CD3DX12_PACKED_MIP_INFO::CD3DX12_PACKED_MIP_INFO(UINT8 numStandardMips,UINT8 numPackedMips,UINT numTilesForPackedMips,UINT startTileIndexInOverallResource)
```

AST · строки 625–632

```
628 Записывает в NumStandardMips значение numStandardMips
629 Записывает в NumPackedMips значение numPackedMips
630 Записывает в NumTilesForPackedMips значение numTilesForPackedMips
631 Записывает в StartTileIndexInOverallResource значение startTileIndexInOverallResource
```

<a id="sym-1910597"></a>

## CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 637 · prototype

```
CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT()
```

Явное объявление · строки 637–637

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910598"></a>

## CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 638 · function

```
CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT(const D3D12_SUBRESOURCE_FOOTPRINT & o)
```

AST · строки 638–639

```
639 Инициализирует — : D3D12_SUBRESOURCE_FOOTPRINT(o)
639 Пустое тело функции.
```

<a id="sym-1910599"></a>

## CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 640 · function

```
CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT(DXGI_FORMAT format,UINT width,UINT height,UINT depth,UINT rowPitch)
```

AST · строки 640–647

```
642 Записывает в Format значение format
643 Записывает в Width значение width
644 Записывает в Height значение height
645 Записывает в Depth значение depth
646 Записывает в RowPitch значение rowPitch
```

<a id="sym-1910600"></a>

## CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 648 · function

```
CD3DX12_SUBRESOURCE_FOOTPRINT::CD3DX12_SUBRESOURCE_FOOTPRINT(const D3D12_RESOURCE_DESC & resDesc,UINT rowPitch)
```

AST · строки 648–657

```
650 Записывает в Format значение resDesc.Format
651 Записывает в Width значение UINT(resDesc.Width)
652 Записывает в Height значение resDesc.Height
653 Записывает в Depth значение (resDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D ? resDesc.DepthOrArraySize : 1)
656 Записывает в RowPitch значение rowPitch
```

<a id="sym-1910601"></a>

## CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 662 · prototype

```
CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION()
```

Явное объявление · строки 662–662

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910602"></a>

## CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 663 · function

```
CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION(const D3D12_TEXTURE_COPY_LOCATION & o)
```

AST · строки 663–664

```
664 Инициализирует — : D3D12_TEXTURE_COPY_LOCATION(o)
664 Пустое тело функции.
```

<a id="sym-1910603"></a>

## CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 665 · function

```
CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION(_In_ ID3D12Resource * pRes)
```

AST · строки 665–669

```
666 Записывает в pResource значение pRes
667 Записывает в Type значение D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX
668 Записывает в PlacedFootprint значение {}
```

<a id="sym-1910604"></a>

## CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 670 · function

```
CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION(_In_ ID3D12Resource * pRes,D3D12_PLACED_SUBRESOURCE_FOOTPRINT const & Footprint)
```

AST · строки 670–676

```
673 Записывает в pResource значение pRes
674 Записывает в Type значение D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT
675 Записывает в PlacedFootprint значение Footprint
```

<a id="sym-1910605"></a>

## CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 677 · function

```
CD3DX12_TEXTURE_COPY_LOCATION::CD3DX12_TEXTURE_COPY_LOCATION(_In_ ID3D12Resource * pRes,UINT Sub)
```

AST · строки 677–682

```
678 Записывает в pResource значение pRes
679 Записывает в Type значение D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX
680 Записывает в PlacedFootprint значение {}
681 Записывает в SubresourceIndex значение Sub
```

<a id="sym-1910606"></a>

## CD3DX12_DESCRIPTOR_RANGE::CD3DX12_DESCRIPTOR_RANGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 687 · prototype

```
CD3DX12_DESCRIPTOR_RANGE::CD3DX12_DESCRIPTOR_RANGE()
```

Явное объявление · строки 687–687

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910607"></a>

## CD3DX12_DESCRIPTOR_RANGE::CD3DX12_DESCRIPTOR_RANGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 688 · function

```
CD3DX12_DESCRIPTOR_RANGE::CD3DX12_DESCRIPTOR_RANGE(const D3D12_DESCRIPTOR_RANGE & o)
```

AST · строки 688–689

```
689 Инициализирует — : D3D12_DESCRIPTOR_RANGE(o)
689 Пустое тело функции.
```

<a id="sym-1910608"></a>

## CD3DX12_DESCRIPTOR_RANGE::CD3DX12_DESCRIPTOR_RANGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 690 · function

```
CD3DX12_DESCRIPTOR_RANGE::CD3DX12_DESCRIPTOR_RANGE(D3D12_DESCRIPTOR_RANGE_TYPE rangeType,UINT numDescriptors,UINT baseShaderRegister,UINT registerSpace=0,UINT offsetInDescriptorsFromTableStart=D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND)
```

Передаёт управление Init с аргументами rangeType, numDescriptors, baseShaderRegister, registerSpace, offsetInDescriptorsFromTableStart. Сам вызов записан как отдельная инструкция.

AST · строки 690–697

```
695 Вызывает Init(rangeType, numDescriptors, baseShaderRegister, registerSpace, offsetInDescriptorsFromTableStart)
```

<a id="sym-1910609"></a>

## CD3DX12_DESCRIPTOR_RANGE::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 699 · function

```
void CD3DX12_DESCRIPTOR_RANGE::Init(D3D12_DESCRIPTOR_RANGE_TYPE rangeType,UINT numDescriptors,UINT baseShaderRegister,UINT registerSpace=0,UINT offsetInDescriptorsFromTableStart=D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND)
```

Передаёт управление Init с аргументами *this, rangeType, numDescriptors, baseShaderRegister, registerSpace, offsetInDescriptorsFromTableStart. Сам вызов записан как отдельная инструкция.

AST · строки 699–705

```
703 Вызывает Init(*this, rangeType, numDescriptors, baseShaderRegister, registerSpace, offsetInDescriptorsFromTableStart)
```

<a id="sym-1910610"></a>

## CD3DX12_DESCRIPTOR_RANGE::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 707 · function

```
void CD3DX12_DESCRIPTOR_RANGE::Init(_Out_ D3D12_DESCRIPTOR_RANGE & range,D3D12_DESCRIPTOR_RANGE_TYPE rangeType,UINT numDescriptors,UINT baseShaderRegister,UINT registerSpace=0,UINT offsetInDescriptorsFromTableStart=D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND)
```

AST · строки 707–718

```
713 Записывает в range.RangeType значение rangeType
714 Записывает в range.NumDescriptors значение numDescriptors
715 Записывает в range.BaseShaderRegister значение baseShaderRegister
716 Записывает в range.RegisterSpace значение registerSpace
717 Записывает в range.OffsetInDescriptorsFromTableStart значение offsetInDescriptorsFromTableStart
```

<a id="sym-1910611"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE::CD3DX12_ROOT_DESCRIPTOR_TABLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 723 · prototype

```
CD3DX12_ROOT_DESCRIPTOR_TABLE::CD3DX12_ROOT_DESCRIPTOR_TABLE()
```

Явное объявление · строки 723–723

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910612"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE::CD3DX12_ROOT_DESCRIPTOR_TABLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 724 · function

```
CD3DX12_ROOT_DESCRIPTOR_TABLE::CD3DX12_ROOT_DESCRIPTOR_TABLE(const D3D12_ROOT_DESCRIPTOR_TABLE & o)
```

AST · строки 724–725

```
725 Инициализирует — : D3D12_ROOT_DESCRIPTOR_TABLE(o)
725 Пустое тело функции.
```

<a id="sym-1910613"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE::CD3DX12_ROOT_DESCRIPTOR_TABLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 726 · function

```
CD3DX12_ROOT_DESCRIPTOR_TABLE::CD3DX12_ROOT_DESCRIPTOR_TABLE(UINT numDescriptorRanges,_In_reads_opt_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE * _pDescriptorRanges)
```

Передаёт управление Init с аргументами numDescriptorRanges, _pDescriptorRanges. Сам вызов записан как отдельная инструкция.

AST · строки 726–731

```
730 Вызывает Init(numDescriptorRanges, _pDescriptorRanges)
```

<a id="sym-1910614"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 733 · function

```
void CD3DX12_ROOT_DESCRIPTOR_TABLE::Init(UINT numDescriptorRanges,_In_reads_opt_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE * _pDescriptorRanges)
```

Передаёт управление Init с аргументами *this, numDescriptorRanges, _pDescriptorRanges. Сам вызов записан как отдельная инструкция.

AST · строки 733–737

```
736 Вызывает Init(*this, numDescriptorRanges, _pDescriptorRanges)
```

<a id="sym-1910615"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 740 · function

```
void CD3DX12_ROOT_DESCRIPTOR_TABLE::Init(_Out_ D3D12_ROOT_DESCRIPTOR_TABLE & rootDescriptorTable,UINT numDescriptorRanges,_In_reads_opt_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE * _pDescriptorRanges)
```

AST · строки 740–746

```
744 Записывает в rootDescriptorTable.NumDescriptorRanges значение numDescriptorRanges
745 Записывает в rootDescriptorTable.pDescriptorRanges значение _pDescriptorRanges
```

<a id="sym-1910616"></a>

## CD3DX12_ROOT_CONSTANTS::CD3DX12_ROOT_CONSTANTS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 751 · prototype

```
CD3DX12_ROOT_CONSTANTS::CD3DX12_ROOT_CONSTANTS()
```

Явное объявление · строки 751–751

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910617"></a>

## CD3DX12_ROOT_CONSTANTS::CD3DX12_ROOT_CONSTANTS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 752 · function

```
CD3DX12_ROOT_CONSTANTS::CD3DX12_ROOT_CONSTANTS(const D3D12_ROOT_CONSTANTS & o)
```

AST · строки 752–753

```
753 Инициализирует — : D3D12_ROOT_CONSTANTS(o)
753 Пустое тело функции.
```

<a id="sym-1910618"></a>

## CD3DX12_ROOT_CONSTANTS::CD3DX12_ROOT_CONSTANTS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 754 · function

```
CD3DX12_ROOT_CONSTANTS::CD3DX12_ROOT_CONSTANTS(UINT num32BitValues,UINT shaderRegister,UINT registerSpace=0)
```

Передаёт управление Init с аргументами num32BitValues, shaderRegister, registerSpace. Сам вызов записан как отдельная инструкция.

AST · строки 754–757

```
756 Вызывает Init(num32BitValues, shaderRegister, registerSpace)
```

<a id="sym-1910619"></a>

## CD3DX12_ROOT_CONSTANTS::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 759 · function

```
void CD3DX12_ROOT_CONSTANTS::Init(UINT num32BitValues,UINT shaderRegister,UINT registerSpace=0)
```

Передаёт управление Init с аргументами *this, num32BitValues, shaderRegister, registerSpace. Сам вызов записан как отдельная инструкция.

AST · строки 759–762

```
761 Вызывает Init(*this, num32BitValues, shaderRegister, registerSpace)
```

<a id="sym-1910620"></a>

## CD3DX12_ROOT_CONSTANTS::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 764 · function

```
void CD3DX12_ROOT_CONSTANTS::Init(_Out_ D3D12_ROOT_CONSTANTS & rootConstants,UINT num32BitValues,UINT shaderRegister,UINT registerSpace=0)
```

AST · строки 764–770

```
767 Записывает в rootConstants.Num32BitValues значение num32BitValues
768 Записывает в rootConstants.ShaderRegister значение shaderRegister
769 Записывает в rootConstants.RegisterSpace значение registerSpace
```

<a id="sym-1910621"></a>

## CD3DX12_ROOT_DESCRIPTOR::CD3DX12_ROOT_DESCRIPTOR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 775 · prototype

```
CD3DX12_ROOT_DESCRIPTOR::CD3DX12_ROOT_DESCRIPTOR()
```

Явное объявление · строки 775–775

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910622"></a>

## CD3DX12_ROOT_DESCRIPTOR::CD3DX12_ROOT_DESCRIPTOR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 776 · function

```
CD3DX12_ROOT_DESCRIPTOR::CD3DX12_ROOT_DESCRIPTOR(const D3D12_ROOT_DESCRIPTOR & o)
```

AST · строки 776–777

```
777 Инициализирует — : D3D12_ROOT_DESCRIPTOR(o)
777 Пустое тело функции.
```

<a id="sym-1910623"></a>

## CD3DX12_ROOT_DESCRIPTOR::CD3DX12_ROOT_DESCRIPTOR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 778 · function

```
CD3DX12_ROOT_DESCRIPTOR::CD3DX12_ROOT_DESCRIPTOR(UINT shaderRegister,UINT registerSpace=0)
```

Передаёт управление Init с аргументами shaderRegister, registerSpace. Сам вызов записан как отдельная инструкция.

AST · строки 778–780

```
779 Вызывает Init(shaderRegister, registerSpace)
```

<a id="sym-1910624"></a>

## CD3DX12_ROOT_DESCRIPTOR::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 782 · function

```
void CD3DX12_ROOT_DESCRIPTOR::Init(UINT shaderRegister,UINT registerSpace=0)
```

Передаёт управление Init с аргументами *this, shaderRegister, registerSpace. Сам вызов записан как отдельная инструкция.

AST · строки 782–784

```
783 Вызывает Init(*this, shaderRegister, registerSpace)
```

<a id="sym-1910625"></a>

## CD3DX12_ROOT_DESCRIPTOR::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 786 · function

```
void CD3DX12_ROOT_DESCRIPTOR::Init(_Out_ D3D12_ROOT_DESCRIPTOR & table,UINT shaderRegister,UINT registerSpace=0)
```

AST · строки 786–790

```
788 Записывает в table.ShaderRegister значение shaderRegister
789 Записывает в table.RegisterSpace значение registerSpace
```

<a id="sym-1910626"></a>

## CD3DX12_ROOT_PARAMETER::CD3DX12_ROOT_PARAMETER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 795 · prototype

```
CD3DX12_ROOT_PARAMETER::CD3DX12_ROOT_PARAMETER()
```

Явное объявление · строки 795–795

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910627"></a>

## CD3DX12_ROOT_PARAMETER::CD3DX12_ROOT_PARAMETER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 796 · function

```
CD3DX12_ROOT_PARAMETER::CD3DX12_ROOT_PARAMETER(const D3D12_ROOT_PARAMETER & o)
```

AST · строки 796–797

```
797 Инициализирует — : D3D12_ROOT_PARAMETER(o)
797 Пустое тело функции.
```

<a id="sym-1910628"></a>

## CD3DX12_ROOT_PARAMETER::InitAsDescriptorTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 799 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsDescriptorTable(_Out_ D3D12_ROOT_PARAMETER & rootParam,UINT numDescriptorRanges,_In_reads_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE * pDescriptorRanges,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 799–808

```
804 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
805 Записывает в rootParam.ShaderVisibility значение visibility
806 Вызывает CD3DX12_ROOT_DESCRIPTOR_TABLE::Init(rootParam.DescriptorTable, numDescriptorRanges, pDescriptorRanges)
```

<a id="sym-1910629"></a>

## CD3DX12_ROOT_PARAMETER::InitAsConstants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 810 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsConstants(_Out_ D3D12_ROOT_PARAMETER & rootParam,UINT num32BitValues,UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 810–818

```
814 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS
815 Записывает в rootParam.ShaderVisibility значение visibility
816 Вызывает CD3DX12_ROOT_CONSTANTS::Init(rootParam.Constants, num32BitValues, shaderRegister, registerSpace)
```

<a id="sym-1910630"></a>

## CD3DX12_ROOT_PARAMETER::InitAsConstantBufferView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 820 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsConstantBufferView(_Out_ D3D12_ROOT_PARAMETER & rootParam,UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 820–828

```
824 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_CBV
825 Записывает в rootParam.ShaderVisibility значение visibility
826 Вызывает CD3DX12_ROOT_DESCRIPTOR::Init(rootParam.Descriptor, shaderRegister, registerSpace)
```

<a id="sym-1910631"></a>

## CD3DX12_ROOT_PARAMETER::InitAsShaderResourceView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 830 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsShaderResourceView(_Out_ D3D12_ROOT_PARAMETER & rootParam,UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 830–838

```
834 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_SRV
835 Записывает в rootParam.ShaderVisibility значение visibility
836 Вызывает CD3DX12_ROOT_DESCRIPTOR::Init(rootParam.Descriptor, shaderRegister, registerSpace)
```

<a id="sym-1910632"></a>

## CD3DX12_ROOT_PARAMETER::InitAsUnorderedAccessView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 840 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsUnorderedAccessView(_Out_ D3D12_ROOT_PARAMETER & rootParam,UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 840–848

```
844 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_UAV
845 Записывает в rootParam.ShaderVisibility значение visibility
846 Вызывает CD3DX12_ROOT_DESCRIPTOR::Init(rootParam.Descriptor, shaderRegister, registerSpace)
```

<a id="sym-1910633"></a>

## CD3DX12_ROOT_PARAMETER::InitAsDescriptorTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 850 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsDescriptorTable(UINT numDescriptorRanges,_In_reads_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE * pDescriptorRanges,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsDescriptorTable с аргументами *this, numDescriptorRanges, pDescriptorRanges, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 850–857

```
855 Вызывает InitAsDescriptorTable(*this, numDescriptorRanges, pDescriptorRanges, visibility)
```

<a id="sym-1910634"></a>

## CD3DX12_ROOT_PARAMETER::InitAsConstants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 859 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsConstants(UINT num32BitValues,UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsConstants с аргументами *this, num32BitValues, shaderRegister, registerSpace, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 859–864

```
862 Вызывает InitAsConstants(*this, num32BitValues, shaderRegister, registerSpace, visibility)
```

<a id="sym-1910635"></a>

## CD3DX12_ROOT_PARAMETER::InitAsConstantBufferView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 866 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsConstantBufferView(UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsConstantBufferView с аргументами *this, shaderRegister, registerSpace, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 866–870

```
869 Вызывает InitAsConstantBufferView(*this, shaderRegister, registerSpace, visibility)
```

<a id="sym-1910636"></a>

## CD3DX12_ROOT_PARAMETER::InitAsShaderResourceView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 872 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsShaderResourceView(UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsShaderResourceView с аргументами *this, shaderRegister, registerSpace, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 872–876

```
875 Вызывает InitAsShaderResourceView(*this, shaderRegister, registerSpace, visibility)
```

<a id="sym-1910637"></a>

## CD3DX12_ROOT_PARAMETER::InitAsUnorderedAccessView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 878 · function

```
void CD3DX12_ROOT_PARAMETER::InitAsUnorderedAccessView(UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsUnorderedAccessView с аргументами *this, shaderRegister, registerSpace, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 878–882

```
881 Вызывает InitAsUnorderedAccessView(*this, shaderRegister, registerSpace, visibility)
```

<a id="sym-1910638"></a>

## CD3DX12_STATIC_SAMPLER_DESC::CD3DX12_STATIC_SAMPLER_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 887 · prototype

```
CD3DX12_STATIC_SAMPLER_DESC::CD3DX12_STATIC_SAMPLER_DESC()
```

Явное объявление · строки 887–887

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910639"></a>

## CD3DX12_STATIC_SAMPLER_DESC::CD3DX12_STATIC_SAMPLER_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 888 · function

```
CD3DX12_STATIC_SAMPLER_DESC::CD3DX12_STATIC_SAMPLER_DESC(const D3D12_STATIC_SAMPLER_DESC & o)
```

AST · строки 888–889

```
889 Инициализирует — : D3D12_STATIC_SAMPLER_DESC(o)
889 Пустое тело функции.
```

<a id="sym-1910640"></a>

## CD3DX12_STATIC_SAMPLER_DESC::CD3DX12_STATIC_SAMPLER_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 890 · function

```
CD3DX12_STATIC_SAMPLER_DESC::CD3DX12_STATIC_SAMPLER_DESC(UINT shaderRegister,D3D12_FILTER filter=D3D12_FILTER_ANISOTROPIC,D3D12_TEXTURE_ADDRESS_MODE addressU=D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE addressV=D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE addressW=D3D12_TEXTURE_ADDRESS_MODE_WRAP,FLOAT mipLODBias=0,UINT maxAnisotropy=16,D3D12_COMPARISON_FUNC comparisonFunc=D3D12_COMPARISON_FUNC_LESS_EQUAL,D3D12_STATIC_BORDER_COLOR borderColor=D3D12_STATIC_BORDER_COLOR_OPAQUE_WHITE,FLOAT minLOD=0.f,FLOAT maxLOD=D3D12_FLOAT32_MAX,D3D12_SHADER_VISIBILITY shaderVisibility=D3D12_SHADER_VISIBILITY_ALL,UINT registerSpace=0)
```

Передаёт управление Init с аргументами shaderRegister, filter, addressU, addressV, addressW, mipLODBias, maxAnisotropy, comparisonFunc, borderColor, minLOD, maxLOD, shaderVisibility, registerSpace. Сам вызов записан как отдельная инструкция.

AST · строки 890–905

```
902 Вызывает Init(shaderRegister, filter, addressU, addressV, addressW, mipLODBias, maxAnisotropy, comparisonFunc, borderColor, minLOD, maxLOD, shaderVisibility, registerSpace)
```

<a id="sym-1910641"></a>

## CD3DX12_STATIC_SAMPLER_DESC::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 908 · function

```
void CD3DX12_STATIC_SAMPLER_DESC::Init(_Out_ D3D12_STATIC_SAMPLER_DESC & samplerDesc,UINT shaderRegister,D3D12_FILTER filter=D3D12_FILTER_ANISOTROPIC,D3D12_TEXTURE_ADDRESS_MODE addressU=D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE addressV=D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE addressW=D3D12_TEXTURE_ADDRESS_MODE_WRAP,FLOAT mipLODBias=0,UINT maxAnisotropy=16,D3D12_COMPARISON_FUNC comparisonFunc=D3D12_COMPARISON_FUNC_LESS_EQUAL,D3D12_STATIC_BORDER_COLOR borderColor=D3D12_STATIC_BORDER_COLOR_OPAQUE_WHITE,FLOAT minLOD=0.f,FLOAT maxLOD=D3D12_FLOAT32_MAX,D3D12_SHADER_VISIBILITY shaderVisibility=D3D12_SHADER_VISIBILITY_ALL,UINT registerSpace=0)
```

AST · строки 908–933

```
920 Записывает в samplerDesc.ShaderRegister значение shaderRegister
921 Записывает в samplerDesc.Filter значение filter
922 Записывает в samplerDesc.AddressU значение addressU
923 Записывает в samplerDesc.AddressV значение addressV
924 Записывает в samplerDesc.AddressW значение addressW
925 Записывает в samplerDesc.MipLODBias значение mipLODBias
926 Записывает в samplerDesc.MaxAnisotropy значение maxAnisotropy
927 Записывает в samplerDesc.ComparisonFunc значение comparisonFunc
928 Записывает в samplerDesc.BorderColor значение borderColor
929 Записывает в samplerDesc.MinLOD значение minLOD
930 Записывает в samplerDesc.MaxLOD значение maxLOD
931 Записывает в samplerDesc.ShaderVisibility значение shaderVisibility
932 Записывает в samplerDesc.RegisterSpace значение registerSpace
```

<a id="sym-1910642"></a>

## CD3DX12_STATIC_SAMPLER_DESC::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 935 · function

```
void CD3DX12_STATIC_SAMPLER_DESC::Init(UINT shaderRegister,D3D12_FILTER filter=D3D12_FILTER_ANISOTROPIC,D3D12_TEXTURE_ADDRESS_MODE addressU=D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE addressV=D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE addressW=D3D12_TEXTURE_ADDRESS_MODE_WRAP,FLOAT mipLODBias=0,UINT maxAnisotropy=16,D3D12_COMPARISON_FUNC comparisonFunc=D3D12_COMPARISON_FUNC_LESS_EQUAL,D3D12_STATIC_BORDER_COLOR borderColor=D3D12_STATIC_BORDER_COLOR_OPAQUE_WHITE,FLOAT minLOD=0.f,FLOAT maxLOD=D3D12_FLOAT32_MAX,D3D12_SHADER_VISIBILITY shaderVisibility=D3D12_SHADER_VISIBILITY_ALL,UINT registerSpace=0)
```

Передаёт управление Init с аргументами *this, shaderRegister, filter, addressU, addressV, addressW, mipLODBias, maxAnisotropy, comparisonFunc, borderColor, minLOD, maxLOD, shaderVisibility, registerSpace. Сам вызов записан как отдельная инструкция.

AST · строки 935–949

```
946 Вызывает Init(*this, shaderRegister, filter, addressU, addressV, addressW, mipLODBias, maxAnisotropy, comparisonFunc, borderColor, minLOD, maxLOD, shaderVisibility, registerSpace)
```

<a id="sym-1910643"></a>

## CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 954 · prototype

```
CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC()
```

Явное объявление · строки 954–954

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910644"></a>

## CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 955 · function

```
CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC(const D3D12_ROOT_SIGNATURE_DESC & o)
```

AST · строки 955–956

```
956 Инициализирует — : D3D12_ROOT_SIGNATURE_DESC(o)
956 Пустое тело функции.
```

<a id="sym-1910645"></a>

## CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 957 · function

```
CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC(UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

Передаёт управление Init с аргументами numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags. Сам вызов записан как отдельная инструкция.

AST · строки 957–966

```
964 Вызывает Init(numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags)
```

<a id="sym-1910646"></a>

## CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 967 · function

```
CD3DX12_ROOT_SIGNATURE_DESC::CD3DX12_ROOT_SIGNATURE_DESC(CD3DX12_DEFAULT)
```

Передаёт управление Init с аргументами 0, nullptr, 0, nullptr, D3D12_ROOT_SIGNATURE_FLAG_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 967–969

```
968 Вызывает Init(0, nullptr, 0, nullptr, D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

<a id="sym-1910647"></a>

## CD3DX12_ROOT_SIGNATURE_DESC::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 972 · function

```
void CD3DX12_ROOT_SIGNATURE_DESC::Init(UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

Передаёт управление Init с аргументами *this, numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags. Сам вызов записан как отдельная инструкция.

AST · строки 972–980

```
978 Вызывает Init(*this, numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags)
```

<a id="sym-1910648"></a>

## CD3DX12_ROOT_SIGNATURE_DESC::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 983 · function

```
void CD3DX12_ROOT_SIGNATURE_DESC::Init(_Out_ D3D12_ROOT_SIGNATURE_DESC & desc,UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

AST · строки 983–994

```
989 Записывает в desc.NumParameters значение numParameters
990 Записывает в desc.pParameters значение _pParameters
991 Записывает в desc.NumStaticSamplers значение numStaticSamplers
992 Записывает в desc.pStaticSamplers значение _pStaticSamplers
993 Записывает в desc.Flags значение flags
```

<a id="sym-1910649"></a>

## CD3DX12_DESCRIPTOR_RANGE1::CD3DX12_DESCRIPTOR_RANGE1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 999 · prototype

```
CD3DX12_DESCRIPTOR_RANGE1::CD3DX12_DESCRIPTOR_RANGE1()
```

Явное объявление · строки 999–999

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910650"></a>

## CD3DX12_DESCRIPTOR_RANGE1::CD3DX12_DESCRIPTOR_RANGE1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1000 · function

```
CD3DX12_DESCRIPTOR_RANGE1::CD3DX12_DESCRIPTOR_RANGE1(const D3D12_DESCRIPTOR_RANGE1 & o)
```

AST · строки 1000–1001

```
1001 Инициализирует — : D3D12_DESCRIPTOR_RANGE1(o)
1001 Пустое тело функции.
```

<a id="sym-1910651"></a>

## CD3DX12_DESCRIPTOR_RANGE1::CD3DX12_DESCRIPTOR_RANGE1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1002 · function

```
CD3DX12_DESCRIPTOR_RANGE1::CD3DX12_DESCRIPTOR_RANGE1(D3D12_DESCRIPTOR_RANGE_TYPE rangeType,UINT numDescriptors,UINT baseShaderRegister,UINT registerSpace=0,D3D12_DESCRIPTOR_RANGE_FLAGS flags=D3D12_DESCRIPTOR_RANGE_FLAG_NONE,UINT offsetInDescriptorsFromTableStart=D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND)
```

Передаёт управление Init с аргументами rangeType, numDescriptors, baseShaderRegister, registerSpace, flags, offsetInDescriptorsFromTableStart. Сам вызов записан как отдельная инструкция.

AST · строки 1002–1010

```
1008 Вызывает Init(rangeType, numDescriptors, baseShaderRegister, registerSpace, flags, offsetInDescriptorsFromTableStart)
```

<a id="sym-1910652"></a>

## CD3DX12_DESCRIPTOR_RANGE1::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1013 · function

```
void CD3DX12_DESCRIPTOR_RANGE1::Init(D3D12_DESCRIPTOR_RANGE_TYPE rangeType,UINT numDescriptors,UINT baseShaderRegister,UINT registerSpace=0,D3D12_DESCRIPTOR_RANGE_FLAGS flags=D3D12_DESCRIPTOR_RANGE_FLAG_NONE,UINT offsetInDescriptorsFromTableStart=D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND)
```

Передаёт управление Init с аргументами *this, rangeType, numDescriptors, baseShaderRegister, registerSpace, flags, offsetInDescriptorsFromTableStart. Сам вызов записан как отдельная инструкция.

AST · строки 1013–1020

```
1018 Вызывает Init(*this, rangeType, numDescriptors, baseShaderRegister, registerSpace, flags, offsetInDescriptorsFromTableStart)
```

<a id="sym-1910653"></a>

## CD3DX12_DESCRIPTOR_RANGE1::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1023 · function

```
void CD3DX12_DESCRIPTOR_RANGE1::Init(_Out_ D3D12_DESCRIPTOR_RANGE1 & range,D3D12_DESCRIPTOR_RANGE_TYPE rangeType,UINT numDescriptors,UINT baseShaderRegister,UINT registerSpace=0,D3D12_DESCRIPTOR_RANGE_FLAGS flags=D3D12_DESCRIPTOR_RANGE_FLAG_NONE,UINT offsetInDescriptorsFromTableStart=D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND)
```

AST · строки 1023–1035

```
1029 Записывает в range.RangeType значение rangeType
1030 Записывает в range.NumDescriptors значение numDescriptors
1031 Записывает в range.BaseShaderRegister значение baseShaderRegister
1032 Записывает в range.RegisterSpace значение registerSpace
1033 Записывает в range.Flags значение flags
1034 Записывает в range.OffsetInDescriptorsFromTableStart значение offsetInDescriptorsFromTableStart
```

<a id="sym-1910654"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE1::CD3DX12_ROOT_DESCRIPTOR_TABLE1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1040 · prototype

```
CD3DX12_ROOT_DESCRIPTOR_TABLE1::CD3DX12_ROOT_DESCRIPTOR_TABLE1()
```

Явное объявление · строки 1040–1040

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910655"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE1::CD3DX12_ROOT_DESCRIPTOR_TABLE1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1041 · function

```
CD3DX12_ROOT_DESCRIPTOR_TABLE1::CD3DX12_ROOT_DESCRIPTOR_TABLE1(const D3D12_ROOT_DESCRIPTOR_TABLE1 & o)
```

AST · строки 1041–1042

```
1042 Инициализирует — : D3D12_ROOT_DESCRIPTOR_TABLE1(o)
1042 Пустое тело функции.
```

<a id="sym-1910656"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE1::CD3DX12_ROOT_DESCRIPTOR_TABLE1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1043 · function

```
CD3DX12_ROOT_DESCRIPTOR_TABLE1::CD3DX12_ROOT_DESCRIPTOR_TABLE1(UINT numDescriptorRanges,_In_reads_opt_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE1 * _pDescriptorRanges)
```

Передаёт управление Init с аргументами numDescriptorRanges, _pDescriptorRanges. Сам вызов записан как отдельная инструкция.

AST · строки 1043–1048

```
1047 Вызывает Init(numDescriptorRanges, _pDescriptorRanges)
```

<a id="sym-1910657"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE1::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1050 · function

```
void CD3DX12_ROOT_DESCRIPTOR_TABLE1::Init(UINT numDescriptorRanges,_In_reads_opt_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE1 * _pDescriptorRanges)
```

Передаёт управление Init с аргументами *this, numDescriptorRanges, _pDescriptorRanges. Сам вызов записан как отдельная инструкция.

AST · строки 1050–1054

```
1053 Вызывает Init(*this, numDescriptorRanges, _pDescriptorRanges)
```

<a id="sym-1910658"></a>

## CD3DX12_ROOT_DESCRIPTOR_TABLE1::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1057 · function

```
void CD3DX12_ROOT_DESCRIPTOR_TABLE1::Init(_Out_ D3D12_ROOT_DESCRIPTOR_TABLE1 & rootDescriptorTable,UINT numDescriptorRanges,_In_reads_opt_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE1 * _pDescriptorRanges)
```

AST · строки 1057–1063

```
1061 Записывает в rootDescriptorTable.NumDescriptorRanges значение numDescriptorRanges
1062 Записывает в rootDescriptorTable.pDescriptorRanges значение _pDescriptorRanges
```

<a id="sym-1910659"></a>

## CD3DX12_ROOT_DESCRIPTOR1::CD3DX12_ROOT_DESCRIPTOR1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1068 · prototype

```
CD3DX12_ROOT_DESCRIPTOR1::CD3DX12_ROOT_DESCRIPTOR1()
```

Явное объявление · строки 1068–1068

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910660"></a>

## CD3DX12_ROOT_DESCRIPTOR1::CD3DX12_ROOT_DESCRIPTOR1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1069 · function

```
CD3DX12_ROOT_DESCRIPTOR1::CD3DX12_ROOT_DESCRIPTOR1(const D3D12_ROOT_DESCRIPTOR1 & o)
```

AST · строки 1069–1070

```
1070 Инициализирует — : D3D12_ROOT_DESCRIPTOR1(o)
1070 Пустое тело функции.
```

<a id="sym-1910661"></a>

## CD3DX12_ROOT_DESCRIPTOR1::CD3DX12_ROOT_DESCRIPTOR1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1071 · function

```
CD3DX12_ROOT_DESCRIPTOR1::CD3DX12_ROOT_DESCRIPTOR1(UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE)
```

Передаёт управление Init с аргументами shaderRegister, registerSpace, flags. Сам вызов записан как отдельная инструкция.

AST · строки 1071–1075

```
1074 Вызывает Init(shaderRegister, registerSpace, flags)
```

<a id="sym-1910662"></a>

## CD3DX12_ROOT_DESCRIPTOR1::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1078 · function

```
void CD3DX12_ROOT_DESCRIPTOR1::Init(UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE)
```

Передаёт управление Init с аргументами *this, shaderRegister, registerSpace, flags. Сам вызов записан как отдельная инструкция.

AST · строки 1078–1081

```
1080 Вызывает Init(*this, shaderRegister, registerSpace, flags)
```

<a id="sym-1910663"></a>

## CD3DX12_ROOT_DESCRIPTOR1::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1084 · function

```
void CD3DX12_ROOT_DESCRIPTOR1::Init(_Out_ D3D12_ROOT_DESCRIPTOR1 & table,UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE)
```

AST · строки 1084–1090

```
1087 Записывает в table.ShaderRegister значение shaderRegister
1088 Записывает в table.RegisterSpace значение registerSpace
1089 Записывает в table.Flags значение flags
```

<a id="sym-1910664"></a>

## CD3DX12_ROOT_PARAMETER1::CD3DX12_ROOT_PARAMETER1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1095 · prototype

```
CD3DX12_ROOT_PARAMETER1::CD3DX12_ROOT_PARAMETER1()
```

Явное объявление · строки 1095–1095

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910665"></a>

## CD3DX12_ROOT_PARAMETER1::CD3DX12_ROOT_PARAMETER1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1096 · function

```
CD3DX12_ROOT_PARAMETER1::CD3DX12_ROOT_PARAMETER1(const D3D12_ROOT_PARAMETER1 & o)
```

AST · строки 1096–1097

```
1097 Инициализирует — : D3D12_ROOT_PARAMETER1(o)
1097 Пустое тело функции.
```

<a id="sym-1910666"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsDescriptorTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1099 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsDescriptorTable(_Out_ D3D12_ROOT_PARAMETER1 & rootParam,UINT numDescriptorRanges,_In_reads_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE1 * pDescriptorRanges,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 1099–1108

```
1104 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
1105 Записывает в rootParam.ShaderVisibility значение visibility
1106 Вызывает CD3DX12_ROOT_DESCRIPTOR_TABLE1::Init( rootParam.DescriptorTable, numDescriptorRanges, pDescriptorRanges)
```

<a id="sym-1910667"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsConstants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1110 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsConstants(_Out_ D3D12_ROOT_PARAMETER1 & rootParam,UINT num32BitValues,UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 1110–1118

```
1114 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS
1115 Записывает в rootParam.ShaderVisibility значение visibility
1116 Вызывает CD3DX12_ROOT_CONSTANTS::Init(rootParam.Constants, num32BitValues, shaderRegister, registerSpace)
```

<a id="sym-1910668"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsConstantBufferView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1120 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsConstantBufferView(_Out_ D3D12_ROOT_PARAMETER1 & rootParam,UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 1120–1129

```
1125 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_CBV
1126 Записывает в rootParam.ShaderVisibility значение visibility
1127 Вызывает CD3DX12_ROOT_DESCRIPTOR1::Init(rootParam.Descriptor, shaderRegister, registerSpace, flags)
```

<a id="sym-1910669"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsShaderResourceView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1131 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsShaderResourceView(_Out_ D3D12_ROOT_PARAMETER1 & rootParam,UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 1131–1140

```
1136 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_SRV
1137 Записывает в rootParam.ShaderVisibility значение visibility
1138 Вызывает CD3DX12_ROOT_DESCRIPTOR1::Init(rootParam.Descriptor, shaderRegister, registerSpace, flags)
```

<a id="sym-1910670"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsUnorderedAccessView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1142 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsUnorderedAccessView(_Out_ D3D12_ROOT_PARAMETER1 & rootParam,UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

AST · строки 1142–1151

```
1147 Записывает в rootParam.ParameterType значение D3D12_ROOT_PARAMETER_TYPE_UAV
1148 Записывает в rootParam.ShaderVisibility значение visibility
1149 Вызывает CD3DX12_ROOT_DESCRIPTOR1::Init(rootParam.Descriptor, shaderRegister, registerSpace, flags)
```

<a id="sym-1910671"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsDescriptorTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1153 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsDescriptorTable(UINT numDescriptorRanges,_In_reads_ (numDescriptorRanges)const D3D12_DESCRIPTOR_RANGE1 * pDescriptorRanges,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsDescriptorTable с аргументами *this, numDescriptorRanges, pDescriptorRanges, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 1153–1160

```
1158 Вызывает InitAsDescriptorTable(*this, numDescriptorRanges, pDescriptorRanges, visibility)
```

<a id="sym-1910672"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsConstants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1162 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsConstants(UINT num32BitValues,UINT shaderRegister,UINT registerSpace=0,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsConstants с аргументами *this, num32BitValues, shaderRegister, registerSpace, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 1162–1167

```
1165 Вызывает InitAsConstants(*this, num32BitValues, shaderRegister, registerSpace, visibility)
```

<a id="sym-1910673"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsConstantBufferView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1169 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsConstantBufferView(UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsConstantBufferView с аргументами *this, shaderRegister, registerSpace, flags, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 1169–1175

```
1173 Вызывает InitAsConstantBufferView(*this, shaderRegister, registerSpace, flags, visibility)
```

<a id="sym-1910674"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsShaderResourceView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1177 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsShaderResourceView(UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsShaderResourceView с аргументами *this, shaderRegister, registerSpace, flags, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1183

```
1181 Вызывает InitAsShaderResourceView(*this, shaderRegister, registerSpace, flags, visibility)
```

<a id="sym-1910675"></a>

## CD3DX12_ROOT_PARAMETER1::InitAsUnorderedAccessView

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1185 · function

```
void CD3DX12_ROOT_PARAMETER1::InitAsUnorderedAccessView(UINT shaderRegister,UINT registerSpace=0,D3D12_ROOT_DESCRIPTOR_FLAGS flags=D3D12_ROOT_DESCRIPTOR_FLAG_NONE,D3D12_SHADER_VISIBILITY visibility=D3D12_SHADER_VISIBILITY_ALL)
```

Передаёт управление InitAsUnorderedAccessView с аргументами *this, shaderRegister, registerSpace, flags, visibility. Сам вызов записан как отдельная инструкция.

AST · строки 1185–1191

```
1189 Вызывает InitAsUnorderedAccessView(*this, shaderRegister, registerSpace, flags, visibility)
```

<a id="sym-1910676"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1197 · prototype

```
CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC()
```

Явное объявление · строки 1197–1197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910677"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1198 · function

```
CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC(const D3D12_VERSIONED_ROOT_SIGNATURE_DESC & o)
```

AST · строки 1198–1200

```
1200 Инициализирует — : D3D12_VERSIONED_ROOT_SIGNATURE_DESC(o)
1200 Пустое тело функции.
```

<a id="sym-1910678"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1201 · function

```
CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC(const D3D12_ROOT_SIGNATURE_DESC & o)
```

AST · строки 1201–1205

```
1203 Записывает в Version значение D3D_ROOT_SIGNATURE_VERSION_1_0
1204 Записывает в Desc_1_0 значение o
```

<a id="sym-1910679"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1206 · function

```
CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC(const D3D12_ROOT_SIGNATURE_DESC1 & o)
```

AST · строки 1206–1210

```
1208 Записывает в Version значение D3D_ROOT_SIGNATURE_VERSION_1_1
1209 Записывает в Desc_1_1 значение o
```

<a id="sym-1910680"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1211 · function

```
CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC(UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

Передаёт управление Init_1_0 с аргументами numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags. Сам вызов записан как отдельная инструкция.

AST · строки 1211–1220

```
1218 Вызывает Init_1_0(numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags)
```

<a id="sym-1910681"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1221 · function

```
CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC(UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER1 * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

Передаёт управление Init_1_1 с аргументами numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags. Сам вызов записан как отдельная инструкция.

AST · строки 1221–1230

```
1228 Вызывает Init_1_1(numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags)
```

<a id="sym-1910682"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1231 · function

```
CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC(CD3DX12_DEFAULT)
```

Передаёт управление Init_1_1 с аргументами 0, nullptr, 0, nullptr, D3D12_ROOT_SIGNATURE_FLAG_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 1231–1233

```
1232 Вызывает Init_1_1(0, nullptr, 0, nullptr, D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

<a id="sym-1910683"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1236 · function

```
void CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_0(UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

Передаёт управление Init_1_0 с аргументами *this, numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags. Сам вызов записан как отдельная инструкция.

AST · строки 1236–1245

```
1243 Вызывает Init_1_0(*this, numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags)
```

<a id="sym-1910684"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1248 · function

```
void CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_0(_Out_ D3D12_VERSIONED_ROOT_SIGNATURE_DESC & desc,UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

AST · строки 1248–1261

```
1255 Записывает в desc.Version значение D3D_ROOT_SIGNATURE_VERSION_1_0
1256 Записывает в desc.Desc_1_0.NumParameters значение numParameters
1257 Записывает в desc.Desc_1_0.pParameters значение _pParameters
1258 Записывает в desc.Desc_1_0.NumStaticSamplers значение numStaticSamplers
1259 Записывает в desc.Desc_1_0.pStaticSamplers значение _pStaticSamplers
1260 Записывает в desc.Desc_1_0.Flags значение flags
```

<a id="sym-1910685"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1264 · function

```
void CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_1(UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER1 * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

Передаёт управление Init_1_1 с аргументами *this, numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags. Сам вызов записан как отдельная инструкция.

AST · строки 1264–1273

```
1271 Вызывает Init_1_1(*this, numParameters, _pParameters, numStaticSamplers, _pStaticSamplers, flags)
```

<a id="sym-1910686"></a>

## CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1276 · function

```
void CD3DX12_VERSIONED_ROOT_SIGNATURE_DESC::Init_1_1(_Out_ D3D12_VERSIONED_ROOT_SIGNATURE_DESC & desc,UINT numParameters,_In_reads_opt_ (numParameters)const D3D12_ROOT_PARAMETER1 * _pParameters,UINT numStaticSamplers=0,_In_reads_opt_ (numStaticSamplers)const D3D12_STATIC_SAMPLER_DESC * _pStaticSamplers=nullptr,D3D12_ROOT_SIGNATURE_FLAGS flags=D3D12_ROOT_SIGNATURE_FLAG_NONE)
```

AST · строки 1276–1289

```
1283 Записывает в desc.Version значение D3D_ROOT_SIGNATURE_VERSION_1_1
1284 Записывает в desc.Desc_1_1.NumParameters значение numParameters
1285 Записывает в desc.Desc_1_1.pParameters значение _pParameters
1286 Записывает в desc.Desc_1_1.NumStaticSamplers значение numStaticSamplers
1287 Записывает в desc.Desc_1_1.pStaticSamplers значение _pStaticSamplers
1288 Записывает в desc.Desc_1_1.Flags значение flags
```

<a id="sym-1910687"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1294 · prototype

```
CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE()
```

Явное объявление · строки 1294–1294

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910688"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1295 · function

```
CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE(const D3D12_CPU_DESCRIPTOR_HANDLE & o)
```

AST · строки 1295–1296

```
1296 Инициализирует — : D3D12_CPU_DESCRIPTOR_HANDLE(o)
1296 Пустое тело функции.
```

<a id="sym-1910689"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1297 · function

```
CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE(CD3DX12_DEFAULT)
```

Выполняет присваивание ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1297–1297

```
1297 Записывает в ptr значение 0
```

<a id="sym-1910690"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1298 · function

```
CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE(_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & other,INT offsetScaledByIncrementSize)
```

Передаёт управление InitOffsetted с аргументами other, offsetScaledByIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1298–1301

```
1300 Вызывает InitOffsetted(other, offsetScaledByIncrementSize)
```

<a id="sym-1910691"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1302 · function

```
CD3DX12_CPU_DESCRIPTOR_HANDLE::CD3DX12_CPU_DESCRIPTOR_HANDLE(_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & other,INT offsetInDescriptors,UINT descriptorIncrementSize)
```

Передаёт управление InitOffsetted с аргументами other, offsetInDescriptors, descriptorIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1302–1306

```
1305 Вызывает InitOffsetted(other, offsetInDescriptors, descriptorIncrementSize)
```

<a id="sym-1910692"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::Offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1307 · function

```
CD3DX12_CPU_DESCRIPTOR_HANDLE & CD3DX12_CPU_DESCRIPTOR_HANDLE::Offset(INT offsetInDescriptors,UINT descriptorIncrementSize)
```

Границы Ctags · строки 1307–1312

```
1309 Записывает в ptr значение SIZE_T(INT64(ptr) + INT64(offsetInDescriptors) * INT64(descriptorIncrementSize))
1311 Возвращает *this
```

<a id="sym-1910693"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::Offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1313 · function

```
CD3DX12_CPU_DESCRIPTOR_HANDLE & CD3DX12_CPU_DESCRIPTOR_HANDLE::Offset(INT offsetScaledByIncrementSize)
```

Границы Ctags · строки 1313–1316

```
1314 Записывает в ptr значение SIZE_T(INT64(ptr) + INT64(offsetScaledByIncrementSize))
1315 Возвращает *this
```

<a id="sym-1910694"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1317 · function

```
bool CD3DX12_CPU_DESCRIPTOR_HANDLE::operator ==(_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & other) const
```

AST · строки 1317–1319

```
1318 Возвращает (ptr == other.ptr)
```

<a id="sym-1910695"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1320 · function

```
bool CD3DX12_CPU_DESCRIPTOR_HANDLE::operator !=(_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & other) const
```

AST · строки 1320–1322

```
1321 Возвращает (ptr != other.ptr)
```

<a id="sym-1910696"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1324 · function

```
CD3DX12_CPU_DESCRIPTOR_HANDLE & CD3DX12_CPU_DESCRIPTOR_HANDLE::operator =(const D3D12_CPU_DESCRIPTOR_HANDLE & other)
```

AST · строки 1324–1327

```
1325 Записывает в ptr значение other.ptr
1326 Возвращает *this
```

<a id="sym-1910697"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1329 · function

```
void CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted(_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & base,INT offsetScaledByIncrementSize)
```

Передаёт управление InitOffsetted с аргументами *this, base, offsetScaledByIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1329–1332

```
1331 Вызывает InitOffsetted(*this, base, offsetScaledByIncrementSize)
```

<a id="sym-1910698"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1334 · function

```
void CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted(_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & base,INT offsetInDescriptors,UINT descriptorIncrementSize)
```

Передаёт управление InitOffsetted с аргументами *this, base, offsetInDescriptors, descriptorIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1334–1338

```
1337 Вызывает InitOffsetted(*this, base, offsetInDescriptors, descriptorIncrementSize)
```

<a id="sym-1910699"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1340 · function

```
void CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted(_Out_ D3D12_CPU_DESCRIPTOR_HANDLE & handle,_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & base,INT offsetScaledByIncrementSize)
```

AST · строки 1340–1344

```
1343 Записывает в handle.ptr значение SIZE_T(INT64(base.ptr) + INT64(offsetScaledByIncrementSize))
```

<a id="sym-1910700"></a>

## CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1346 · function

```
void CD3DX12_CPU_DESCRIPTOR_HANDLE::InitOffsetted(_Out_ D3D12_CPU_DESCRIPTOR_HANDLE & handle,_In_ const D3D12_CPU_DESCRIPTOR_HANDLE & base,INT offsetInDescriptors,UINT descriptorIncrementSize)
```

AST · строки 1346–1352

```
1350 Записывает в handle.ptr значение SIZE_T(INT64(base.ptr) + INT64(offsetInDescriptors) * INT64(descriptorIncrementSize))
```

<a id="sym-1910701"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1357 · prototype

```
CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE()
```

Явное объявление · строки 1357–1357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910702"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1358 · function

```
CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE(const D3D12_GPU_DESCRIPTOR_HANDLE & o)
```

AST · строки 1358–1359

```
1359 Инициализирует — : D3D12_GPU_DESCRIPTOR_HANDLE(o)
1359 Пустое тело функции.
```

<a id="sym-1910703"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1360 · function

```
CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE(CD3DX12_DEFAULT)
```

Выполняет присваивание ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1360–1360

```
1360 Записывает в ptr значение 0
```

<a id="sym-1910704"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1361 · function

```
CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE(_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & other,INT offsetScaledByIncrementSize)
```

Передаёт управление InitOffsetted с аргументами other, offsetScaledByIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1361–1364

```
1363 Вызывает InitOffsetted(other, offsetScaledByIncrementSize)
```

<a id="sym-1910705"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1365 · function

```
CD3DX12_GPU_DESCRIPTOR_HANDLE::CD3DX12_GPU_DESCRIPTOR_HANDLE(_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & other,INT offsetInDescriptors,UINT descriptorIncrementSize)
```

Передаёт управление InitOffsetted с аргументами other, offsetInDescriptors, descriptorIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1365–1369

```
1368 Вызывает InitOffsetted(other, offsetInDescriptors, descriptorIncrementSize)
```

<a id="sym-1910706"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::Offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1370 · function

```
CD3DX12_GPU_DESCRIPTOR_HANDLE & CD3DX12_GPU_DESCRIPTOR_HANDLE::Offset(INT offsetInDescriptors,UINT descriptorIncrementSize)
```

Границы Ctags · строки 1370–1375

```
1372 Записывает в ptr значение UINT64(INT64(ptr) + INT64(offsetInDescriptors) * INT64(descriptorIncrementSize))
1374 Возвращает *this
```

<a id="sym-1910707"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::Offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1376 · function

```
CD3DX12_GPU_DESCRIPTOR_HANDLE & CD3DX12_GPU_DESCRIPTOR_HANDLE::Offset(INT offsetScaledByIncrementSize)
```

Границы Ctags · строки 1376–1379

```
1377 Записывает в ptr значение UINT64(INT64(ptr) + INT64(offsetScaledByIncrementSize))
1378 Возвращает *this
```

<a id="sym-1910708"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1380 · function

```
bool CD3DX12_GPU_DESCRIPTOR_HANDLE::operator ==(_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & other) const
```

AST · строки 1380–1382

```
1381 Возвращает (ptr == other.ptr)
```

<a id="sym-1910709"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1383 · function

```
bool CD3DX12_GPU_DESCRIPTOR_HANDLE::operator !=(_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & other) const
```

AST · строки 1383–1385

```
1384 Возвращает (ptr != other.ptr)
```

<a id="sym-1910710"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1387 · function

```
CD3DX12_GPU_DESCRIPTOR_HANDLE & CD3DX12_GPU_DESCRIPTOR_HANDLE::operator =(const D3D12_GPU_DESCRIPTOR_HANDLE & other)
```

AST · строки 1387–1390

```
1388 Записывает в ptr значение other.ptr
1389 Возвращает *this
```

<a id="sym-1910711"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1392 · function

```
void CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted(_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & base,INT offsetScaledByIncrementSize)
```

Передаёт управление InitOffsetted с аргументами *this, base, offsetScaledByIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1392–1395

```
1394 Вызывает InitOffsetted(*this, base, offsetScaledByIncrementSize)
```

<a id="sym-1910712"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1397 · function

```
void CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted(_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & base,INT offsetInDescriptors,UINT descriptorIncrementSize)
```

Передаёт управление InitOffsetted с аргументами *this, base, offsetInDescriptors, descriptorIncrementSize. Сам вызов записан как отдельная инструкция.

AST · строки 1397–1401

```
1400 Вызывает InitOffsetted(*this, base, offsetInDescriptors, descriptorIncrementSize)
```

<a id="sym-1910713"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1403 · function

```
void CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted(_Out_ D3D12_GPU_DESCRIPTOR_HANDLE & handle,_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & base,INT offsetScaledByIncrementSize)
```

AST · строки 1403–1407

```
1406 Записывает в handle.ptr значение UINT64(INT64(base.ptr) + INT64(offsetScaledByIncrementSize))
```

<a id="sym-1910714"></a>

## CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1409 · function

```
void CD3DX12_GPU_DESCRIPTOR_HANDLE::InitOffsetted(_Out_ D3D12_GPU_DESCRIPTOR_HANDLE & handle,_In_ const D3D12_GPU_DESCRIPTOR_HANDLE & base,INT offsetInDescriptors,UINT descriptorIncrementSize)
```

AST · строки 1409–1415

```
1413 Записывает в handle.ptr значение UINT64(INT64(base.ptr) + INT64(offsetInDescriptors) * INT64(descriptorIncrementSize))
```

<a id="sym-1910715"></a>

## D3D12CalcSubresource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1419 · function

```
UINT D3D12CalcSubresource(UINT MipSlice,UINT ArraySlice,UINT PlaneSlice,UINT MipLevels,UINT ArraySize)
```

AST · строки 1419–1423

```
1422 Возвращает MipSlice + ArraySlice * MipLevels + PlaneSlice * MipLevels * ArraySize
```

<a id="sym-1910716"></a>

## D3D12DecomposeSubresource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1427 · function

```
void D3D12DecomposeSubresource(UINT Subresource,UINT MipLevels,UINT ArraySize,_Out_ T & MipSlice,_Out_ U & ArraySlice,_Out_ V & PlaneSlice)
```

AST · строки 1427–1434

```
1431 Записывает в MipSlice значение static_cast<T>(Subresource % MipLevels)
1432 Записывает в ArraySlice значение static_cast<U>((Subresource / MipLevels) % ArraySize)
1433 Записывает в PlaneSlice значение static_cast<V>(Subresource / (MipLevels * ArraySize))
```

<a id="sym-1910717"></a>

## D3D12GetFormatPlaneCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1437 · function

```
UINT8 D3D12GetFormatPlaneCount(_In_ ID3D12Device * pDevice,DXGI_FORMAT Format)
```

AST · строки 1437–1445

```
1439 Объявляет — D3D12_FEATURE_DATA_FORMAT_INFO formatInfo = {Format, 0};
1440 Если (FAILED(pDevice->CheckFeatureSupport(D3D12_FEATURE_FORMAT_INFO, &formatInfo, sizeof(formatInfo))))
1442   Возвращает 0
1444 Возвращает formatInfo.PlaneCount
```

<a id="sym-1910718"></a>

## CD3DX12_RESOURCE_DESC::CD3DX12_RESOURCE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1449 · prototype

```
CD3DX12_RESOURCE_DESC::CD3DX12_RESOURCE_DESC()
```

Явное объявление · строки 1449–1449

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910719"></a>

## CD3DX12_RESOURCE_DESC::CD3DX12_RESOURCE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1450 · function

```
CD3DX12_RESOURCE_DESC::CD3DX12_RESOURCE_DESC(const D3D12_RESOURCE_DESC & o)
```

AST · строки 1450–1451

```
1451 Инициализирует — : D3D12_RESOURCE_DESC(o)
1451 Пустое тело функции.
```

<a id="sym-1910720"></a>

## CD3DX12_RESOURCE_DESC::CD3DX12_RESOURCE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1452 · function

```
CD3DX12_RESOURCE_DESC::CD3DX12_RESOURCE_DESC(D3D12_RESOURCE_DIMENSION dimension,UINT64 alignment,UINT64 width,UINT height,UINT16 depthOrArraySize,UINT16 mipLevels,DXGI_FORMAT format,UINT sampleCount,UINT sampleQuality,D3D12_TEXTURE_LAYOUT layout,D3D12_RESOURCE_FLAGS flags)
```

AST · строки 1452–1468

```
1457 Записывает в Dimension значение dimension
1458 Записывает в Alignment значение alignment
1459 Записывает в Width значение width
1460 Записывает в Height значение height
1461 Записывает в DepthOrArraySize значение depthOrArraySize
1462 Записывает в MipLevels значение mipLevels
1463 Записывает в Format значение format
1464 Записывает в SampleDesc.Count значение sampleCount
1465 Записывает в SampleDesc.Quality значение sampleQuality
1466 Записывает в Layout значение layout
1467 Записывает в Flags значение flags
```

<a id="sym-1910721"></a>

## CD3DX12_RESOURCE_DESC::Buffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1470 · function

```
CD3DX12_RESOURCE_DESC CD3DX12_RESOURCE_DESC::Buffer(const D3D12_RESOURCE_ALLOCATION_INFO & resAllocInfo,D3D12_RESOURCE_FLAGS flags=D3D12_RESOURCE_FLAG_NONE)
```

Возвращает результат CD3DX12_RESOURCE_DESC с аргументами  D3D12_RESOURCE_DIMENSION_BUFFER, resAllocInfo.Alignment, resAllocInfo.SizeInBytes, 1, 1, 1, DXGI_FORMAT_UNKNOWN, 1, 0, D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1470–1476

```
1472 Возвращает CD3DX12_RESOURCE_DESC( D3D12_RESOURCE_DIMENSION_BUFFER, resAllocInfo.Alignment, resAllocInfo.SizeInBytes, 1, 1, 1, DXGI_FORMAT_UNKNOWN, 1, 0, D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags)
```

<a id="sym-1910722"></a>

## CD3DX12_RESOURCE_DESC::Buffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1478 · function

```
CD3DX12_RESOURCE_DESC CD3DX12_RESOURCE_DESC::Buffer(UINT64 width,D3D12_RESOURCE_FLAGS flags=D3D12_RESOURCE_FLAG_NONE,UINT64 alignment=0)
```

Возвращает результат CD3DX12_RESOURCE_DESC с аргументами D3D12_RESOURCE_DIMENSION_BUFFER, alignment, width, 1, 1, 1, DXGI_FORMAT_UNKNOWN, 1, 0, D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1478–1483

```
1480 Возвращает CD3DX12_RESOURCE_DESC(D3D12_RESOURCE_DIMENSION_BUFFER, alignment, width, 1, 1, 1, DXGI_FORMAT_UNKNOWN, 1, 0, D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags)
```

<a id="sym-1910723"></a>

## CD3DX12_RESOURCE_DESC::Tex1D

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1485 · function

```
CD3DX12_RESOURCE_DESC CD3DX12_RESOURCE_DESC::Tex1D(DXGI_FORMAT format,UINT64 width,UINT16 arraySize=1,UINT16 mipLevels=0,D3D12_RESOURCE_FLAGS flags=D3D12_RESOURCE_FLAG_NONE,D3D12_TEXTURE_LAYOUT layout=D3D12_TEXTURE_LAYOUT_UNKNOWN,UINT64 alignment=0)
```

Возвращает результат CD3DX12_RESOURCE_DESC с аргументами D3D12_RESOURCE_DIMENSION_TEXTURE1D, alignment, width, 1, arraySize, mipLevels, format, 1, 0, layout, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1485–1493

```
1490 Возвращает CD3DX12_RESOURCE_DESC(D3D12_RESOURCE_DIMENSION_TEXTURE1D, alignment, width, 1, arraySize, mipLevels, format, 1, 0, layout, flags)
```

<a id="sym-1910724"></a>

## CD3DX12_RESOURCE_DESC::Tex2D

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1495 · function

```
CD3DX12_RESOURCE_DESC CD3DX12_RESOURCE_DESC::Tex2D(DXGI_FORMAT format,UINT64 width,UINT height,UINT16 arraySize=1,UINT16 mipLevels=0,UINT sampleCount=1,UINT sampleQuality=0,D3D12_RESOURCE_FLAGS flags=D3D12_RESOURCE_FLAG_NONE,D3D12_TEXTURE_LAYOUT layout=D3D12_TEXTURE_LAYOUT_UNKNOWN,UINT64 alignment=0)
```

Возвращает результат CD3DX12_RESOURCE_DESC с аргументами D3D12_RESOURCE_DIMENSION_TEXTURE2D, alignment, width, height, arraySize, mipLevels, format, sampleCount, sampleQuality, layout, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1495–1503

```
1500 Возвращает CD3DX12_RESOURCE_DESC(D3D12_RESOURCE_DIMENSION_TEXTURE2D, alignment, width, height, arraySize, mipLevels, format, sampleCount, sampleQuality, layout, flags)
```

<a id="sym-1910725"></a>

## CD3DX12_RESOURCE_DESC::Tex3D

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1505 · function

```
CD3DX12_RESOURCE_DESC CD3DX12_RESOURCE_DESC::Tex3D(DXGI_FORMAT format,UINT64 width,UINT height,UINT16 depth,UINT16 mipLevels=0,D3D12_RESOURCE_FLAGS flags=D3D12_RESOURCE_FLAG_NONE,D3D12_TEXTURE_LAYOUT layout=D3D12_TEXTURE_LAYOUT_UNKNOWN,UINT64 alignment=0)
```

Возвращает результат CD3DX12_RESOURCE_DESC с аргументами D3D12_RESOURCE_DIMENSION_TEXTURE3D, alignment, width, height, depth, mipLevels, format, 1, 0, layout, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1505–1513

```
1510 Возвращает CD3DX12_RESOURCE_DESC(D3D12_RESOURCE_DIMENSION_TEXTURE3D, alignment, width, height, depth, mipLevels, format, 1, 0, layout, flags)
```

<a id="sym-1910726"></a>

## CD3DX12_RESOURCE_DESC::Depth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1514 · function

```
UINT16 CD3DX12_RESOURCE_DESC::Depth() const
```

AST · строки 1514–1517

```
1515 Возвращает (Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D ? DepthOrArraySize : 1)
```

<a id="sym-1910727"></a>

## CD3DX12_RESOURCE_DESC::ArraySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1518 · function

```
UINT16 CD3DX12_RESOURCE_DESC::ArraySize() const
```

AST · строки 1518–1521

```
1519 Возвращает (Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE3D ? DepthOrArraySize : 1)
```

<a id="sym-1910728"></a>

## CD3DX12_RESOURCE_DESC::PlaneCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1522 · function

```
UINT8 CD3DX12_RESOURCE_DESC::PlaneCount(_In_ ID3D12Device * pDevice) const
```

Возвращает результат D3D12GetFormatPlaneCount с аргументами pDevice, Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1522–1524

```
1523 Возвращает D3D12GetFormatPlaneCount(pDevice, Format)
```

<a id="sym-1910729"></a>

## CD3DX12_RESOURCE_DESC::Subresources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1525 · function

```
UINT CD3DX12_RESOURCE_DESC::Subresources(_In_ ID3D12Device * pDevice) const
```

AST · строки 1525–1527

```
1526 Возвращает MipLevels * ArraySize() * PlaneCount(pDevice)
```

<a id="sym-1910730"></a>

## CD3DX12_RESOURCE_DESC::CalcSubresource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1528 · function

```
UINT CD3DX12_RESOURCE_DESC::CalcSubresource(UINT MipSlice,UINT ArraySlice,UINT PlaneSlice)
```

AST · строки 1528–1531

```
1529 Возвращает D3D12CalcSubresource(MipSlice, ArraySlice, PlaneSlice, MipLevels, ArraySize())
```

<a id="sym-1910731"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1533 · function

```
bool operator ==(const D3D12_RESOURCE_DESC & l,const D3D12_RESOURCE_DESC & r)
```

AST · строки 1533–1542

```
1535 Возвращает l.Dimension == r.Dimension && l.Alignment == r.Alignment && l.Width == r.Width && l.Height == r.Height && l.DepthOrArraySize == r.DepthOrArraySize && l.MipLevels == r.MipLevels && l.Format == r.Format && l.SampleDesc.Count == r.SampleDesc.Count && l.SampleDesc.Quality == r.SampleDesc.Quality && l.Layout == r.Layout && l.Flags == r.Flags
```

<a id="sym-1910732"></a>

## operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1543 · function

```
bool operator !=(const D3D12_RESOURCE_DESC & l,const D3D12_RESOURCE_DESC & r)
```

AST · строки 1543–1546

```
1545 Возвращает !(l == r)
```

<a id="sym-1910733"></a>

## CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1550 · prototype

```
CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC()
```

Явное объявление · строки 1550–1550

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910734"></a>

## CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1551 · function

```
CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC(const D3D12_VIEW_INSTANCING_DESC & o)
```

AST · строки 1551–1552

```
1552 Инициализирует — : D3D12_VIEW_INSTANCING_DESC(o)
1552 Пустое тело функции.
```

<a id="sym-1910735"></a>

## CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1553 · function

```
CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC(CD3DX12_DEFAULT)
```

AST · строки 1553–1557

```
1554 Записывает в ViewInstanceCount значение 0
1555 Записывает в pViewInstanceLocations значение nullptr
1556 Записывает в Flags значение D3D12_VIEW_INSTANCING_FLAG_NONE
```

<a id="sym-1910736"></a>

## CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1558 · function

```
CD3DX12_VIEW_INSTANCING_DESC::CD3DX12_VIEW_INSTANCING_DESC(UINT InViewInstanceCount,const D3D12_VIEW_INSTANCE_LOCATION * InViewInstanceLocations,D3D12_VIEW_INSTANCING_FLAGS InFlags)
```

AST · строки 1558–1565

```
1562 Записывает в ViewInstanceCount значение InViewInstanceCount
1563 Записывает в pViewInstanceLocations значение InViewInstanceLocations
1564 Записывает в Flags значение InFlags
```

<a id="sym-1910737"></a>

## MemcpySubresource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1570 · function

```
void MemcpySubresource(_In_ const D3D12_MEMCPY_DEST * pDest,_In_ const D3D12_SUBRESOURCE_DATA * pSrc,SIZE_T RowSizeInBytes,UINT NumRows,UINT NumSlices)
```

AST · строки 1570–1584

```
1574 Цикл — for (UINT z = 0; z < NumSlices; ++z)
1575   Объявляет — auto pDestSlice = reinterpret_cast<BYTE *>(pDest->pData) + pDest->SlicePitch * z;
1577   Объявляет — auto pSrcSlice = reinterpret_cast<const BYTE *>(pSrc->pData) + pSrc->SlicePitch * LONG_PTR(z);
1579   Цикл — for (UINT y = 0; y < NumRows; ++y)
1580     Вызывает memcpy(pDestSlice + pDest->RowPitch * y, pSrcSlice + pSrc->RowPitch * LONG_PTR(y), RowSizeInBytes)
```

<a id="sym-1910738"></a>

## Src

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1659 · prototype

```
CD3DX12_TEXTURE_COPY_LOCATION Src(pIntermediate,pLayouts[i])
```

Реализация для этой записи пока не установлена.

<a id="sym-1910739"></a>

## GetProcessHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1706 · prototype

```
HeapFree (,0,pMem) GetProcessHeap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1910740"></a>

## D3D12IsLayoutOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1740 · function

```
bool D3D12IsLayoutOpaque(D3D12_TEXTURE_LAYOUT Layout)
```

AST · строки 1740–1743

```
1741 Возвращает Layout == D3D12_TEXTURE_LAYOUT_UNKNOWN || Layout == D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE
```

<a id="sym-1910741"></a>

## CommandListCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1747 · function

```
ID3D12CommandList * const * CommandListCast(t_CommandListType * const * pp)
```

AST · строки 1747–1753

```
1752 Возвращает reinterpret_cast<ID3D12CommandList *const *>(pp)
```

<a id="sym-1910742"></a>

## D3DX12SerializeVersionedRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1761 · function

```
HRESULT D3DX12SerializeVersionedRootSignature(_In_ const D3D12_VERSIONED_ROOT_SIGNATURE_DESC * pRootSignatureDesc,D3D_ROOT_SIGNATURE_VERSION MaxVersion,_Outptr_ ID3DBlob ** ppBlob,_Always_ (_Outptr_opt_result_maybenull_)ID3DBlob ** ppErrorBlob)
```

AST · строки 1761–1894

```
1765 Если (ppErrorBlob != nullptr)
1766   Записывает в *ppErrorBlob значение nullptr
1769 Выбор ветви — switch (MaxVersion)
1770   Ветка D3D_ROOT_SIGNATURE_VERSION_1_0
1771     Выбор ветви — switch (pRootSignatureDesc->Version)
1772       Ветка D3D_ROOT_SIGNATURE_VERSION_1_0
1773         Возвращает D3D12SerializeRootSignature(&pRootSignatureDesc->Desc_1_0, D3D_ROOT_SIGNATURE_VERSION_1, ppBlob, ppErrorBlob)
1777       Ветка D3D_ROOT_SIGNATURE_VERSION_1_1
1778         Объявляет — HRESULT hr = S_OK;
1779         Объявляет — const D3D12_ROOT_SIGNATURE_DESC1 &desc_1_1 = pRootSignatureDesc->Desc_1_1;
1781         Объявляет — const SIZE_T ParametersSize = sizeof(D3D12_ROOT_PARAMETER) * desc_1_1.NumParameters;
1783         Объявляет — void *pParameters = (ParametersSize > 0) ? HeapAlloc(GetProcessHeap(), 0, ParametersSize) : nullptr;
1786         Если (ParametersSize > 0 && pParameters == nullptr)
1787           Записывает в hr значение E_OUTOFMEMORY
1789         Объявляет — auto pParameters_1_0 = reinterpret_cast<D3D12_ROOT_PARAMETER *>(pParameters);
1792         Если (SUCCEEDED(hr))
1793           Цикл — for (UINT n = 0; n < desc_1_1.NumParameters; n++)
1794             Вызывает __analysis_assume(ParametersSize == sizeof(D3D12_ROOT_PARAMETER) * desc_1_1.NumParameters)
1796             Записывает в pParameters_1_0[n].ParameterType значение desc_1_1.pParameters[n].ParameterType
1798             Записывает в pParameters_1_0[n].ShaderVisibility значение desc_1_1.pParameters[n].ShaderVisibility
1801             Выбор ветви — switch (desc_1_1.pParameters[n].ParameterType)
1802               Ветка D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS
1803                 Записывает в pParameters_1_0[n].Constants.Num32BitValues значение desc_1_1.pParameters[n].Constants.Num32BitValues
1805                 Записывает в pParameters_1_0[n].Constants.RegisterSpace значение desc_1_1.pParameters[n].Constants.RegisterSpace
1807                 Записывает в pParameters_1_0[n].Constants.ShaderRegister значение desc_1_1.pParameters[n].Constants.ShaderRegister
1809                 Выходит из ближайшего цикла или switch — break;
1811               Ветка D3D12_ROOT_PARAMETER_TYPE_CBV
1812               Ветка D3D12_ROOT_PARAMETER_TYPE_SRV
1813               Ветка D3D12_ROOT_PARAMETER_TYPE_UAV
1814                 Записывает в pParameters_1_0[n].Descriptor.RegisterSpace значение desc_1_1.pParameters[n].Descriptor.RegisterSpace
1816                 Записывает в pParameters_1_0[n].Descriptor.ShaderRegister значение desc_1_1.pParameters[n].Descriptor.ShaderRegister
1818                 Выходит из ближайшего цикла или switch — break;
1820               Ветка D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
1821                 Объявляет — const D3D12_ROOT_DESCRIPTOR_TABLE1 &table_1_1 = desc_1_1.pParameters[n].DescriptorTable;
1824                 Объявляет — const SIZE_T DescriptorRangesSize = sizeof(D3D12_DESCRIPTOR_RANGE) * table_1_1.NumDescriptorRanges;
1826                 Объявляет — void *pDescriptorRanges = (DescriptorRangesSize > 0 && SUCCEEDED(hr)) ? HeapAlloc(GetProcessHeap(), 0, DescriptorRangesSize) : nullptr;
1830                 Если (DescriptorRangesSize > 0 && pDescriptorRanges == nullptr)
1831                   Записывает в hr значение E_OUTOFMEMORY
1833                 Объявляет — auto pDescriptorRanges_1_0 = reinterpret_cast<D3D12_DESCRIPTOR_RANGE *>(pDescriptorRanges);
1836                 Если (SUCCEEDED(hr))
1837                   Цикл — for (UINT x = 0; x < table_1_1.NumDescriptorRanges; x++)
1838                     Вызывает __analysis_assume(DescriptorRangesSize == sizeof(D3D12_DESCRIPTOR_RANGE) * table_1_1.NumDescriptorRanges)
1841                     Записывает в pDescriptorRanges_1_0[x].BaseShaderRegister значение table_1_1.pDescriptorRanges[x].BaseShaderRegister
1843                     Записывает в pDescriptorRanges_1_0[x].NumDescriptors значение table_1_1.pDescriptorRanges[x].NumDescriptors
1845                     Записывает в pDescriptorRanges_1_0[x].OffsetInDescriptorsFromTableStart значение table_1_1.pDescriptorRanges[x] .OffsetInDescriptorsFromTableStart
1848                     Записывает в pDescriptorRanges_1_0[x].RangeType значение table_1_1.pDescriptorRanges[x].RangeType
1850                     Записывает в pDescriptorRanges_1_0[x].RegisterSpace значение table_1_1.pDescriptorRanges[x].RegisterSpace
1855                 Объявляет — D3D12_ROOT_DESCRIPTOR_TABLE &table_1_0 = pParameters_1_0[n].DescriptorTable;
1857                 Записывает в table_1_0.NumDescriptorRanges значение table_1_1.NumDescriptorRanges
1858                 Записывает в table_1_0.pDescriptorRanges значение pDescriptorRanges_1_0
1863         Если (SUCCEEDED(hr))
1864           Объявляет — CD3DX12_ROOT_SIGNATURE_DESC desc_1_0( desc_1_1.NumParameters, pParameters_1_0, desc_1_1.NumStaticSamplers, desc_1_1.pStaticSamplers, desc_1_1.Flags);
1867           Записывает в hr значение D3D12SerializeRootSignature( &desc_1_0, D3D_ROOT_SIGNATURE_VERSION_1, ppBlob, ppErrorBlob)
1871         Если (pParameters)
1872           Цикл — for (UINT n = 0; n < desc_1_1.NumParameters; n++)
1873             Если (desc_1_1.pParameters[n].ParameterType == D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE)
1875               Вызывает HeapFree( GetProcessHeap(), 0, reinterpret_cast<void *>(const_cast<D3D12_DESCRIPTOR_RANGE *>( pParameters_1_0[n].DescriptorTable.pDescriptorRanges)))
1881           Вызывает HeapFree(GetProcessHeap(), 0, pParameters)
1883         Возвращает hr
1886     Выходит из ближайшего цикла или switch — break;
1888   Ветка D3D_ROOT_SIGNATURE_VERSION_1_1
1889     Возвращает D3D12SerializeVersionedRootSignature(pRootSignatureDesc, ppBlob, ppErrorBlob)
1893 Возвращает E_INVALIDARG
```

<a id="sym-1910743"></a>

## CD3DX12_RT_FORMAT_ARRAY::CD3DX12_RT_FORMAT_ARRAY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1898 · prototype

```
CD3DX12_RT_FORMAT_ARRAY::CD3DX12_RT_FORMAT_ARRAY()
```

Явное объявление · строки 1898–1898

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910744"></a>

## CD3DX12_RT_FORMAT_ARRAY::CD3DX12_RT_FORMAT_ARRAY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1899 · function

```
CD3DX12_RT_FORMAT_ARRAY::CD3DX12_RT_FORMAT_ARRAY(const D3D12_RT_FORMAT_ARRAY & o)
```

AST · строки 1899–1900

```
1900 Инициализирует — : D3D12_RT_FORMAT_ARRAY(o)
1900 Пустое тело функции.
```

<a id="sym-1910745"></a>

## CD3DX12_RT_FORMAT_ARRAY::CD3DX12_RT_FORMAT_ARRAY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1901 · function

```
CD3DX12_RT_FORMAT_ARRAY::CD3DX12_RT_FORMAT_ARRAY(_In_reads_ (NumFormats)const DXGI_FORMAT * pFormats,UINT NumFormats)
```

AST · строки 1901–1907

```
1904 Записывает в NumRenderTargets значение NumFormats
1905 Вызывает memcpy(RTFormats, pFormats, sizeof(RTFormats))
```

<a id="sym-1910746"></a>

## DefaultSampleMask::operator UINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1918 · function

```
DefaultSampleMask::operator UINT()
```

Границы Ctags · строки 1918–1918

```
1918 Возвращает UINT_MAX
```

<a id="sym-1910747"></a>

## DefaultSampleDesc::operator DXGI_SAMPLE_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1921 · function

```
DefaultSampleDesc::operator DXGI_SAMPLE_DESC()
```

Границы Ctags · строки 1921–1921

```
1921 Возвращает DXGI_SAMPLE_DESC{1, 0}
```

<a id="sym-1910748"></a>

## CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1934 · function

```
CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT()
```

AST · строки 1934–1935

```
1935 Инициализирует — : _Type(Type), _Inner(DefaultArg())
1935 Пустое тело функции.
```

<a id="sym-1910749"></a>

## CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1936 · function

```
CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT(InnerStructType const & i)
```

AST · строки 1936–1937

```
1937 Инициализирует — : _Type(Type), _Inner(i)
1937 Пустое тело функции.
```

<a id="sym-1910750"></a>

## CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1938 · function

```
CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT & CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator =(InnerStructType const & i)
```

Границы Ctags · строки 1938–1942

```
1939 Записывает в _Type значение Type
1940 Записывает в _Inner значение i
1941 Возвращает *this
```

<a id="sym-1910751"></a>

## CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator InnerStructType const&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1943 · function

```
CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator InnerStructType const&() const
```

Границы Ctags · строки 1943–1943

```
1943 Возвращает _Inner
```

<a id="sym-1910752"></a>

## CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator InnerStructType&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1944 · function

```
CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator InnerStructType&()
```

Границы Ctags · строки 1944–1944

```
1944 Возвращает _Inner
```

<a id="sym-1910753"></a>

## CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1945 · function

```
InnerStructType * CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator &()
```

Применяет унарный оператор & к _Inner и возвращает результат.

AST · строки 1945–1945

```
1945 Возвращает &_Inner
```

<a id="sym-1910754"></a>

## CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 1946 · function

```
InnerStructType const * CD3DX12_PIPELINE_STATE_STREAM_SUBOBJECT::operator &() const
```

Применяет унарный оператор & к _Inner и возвращает результат.

AST · строки 1946–1946

```
1946 Возвращает &_Inner
```

<a id="sym-1910755"></a>

## ID3DX12PipelineParserCallbacks::FlagsCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2033 · function

```
void ID3DX12PipelineParserCallbacks::FlagsCb(D3D12_PIPELINE_STATE_FLAGS)
```

AST · строки 2033–2033

```
2033 Пустое тело функции.
```

<a id="sym-1910756"></a>

## ID3DX12PipelineParserCallbacks::NodeMaskCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2034 · function

```
void ID3DX12PipelineParserCallbacks::NodeMaskCb(UINT)
```

AST · строки 2034–2034

```
2034 Пустое тело функции.
```

<a id="sym-1910757"></a>

## ID3DX12PipelineParserCallbacks::RootSignatureCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2035 · function

```
void ID3DX12PipelineParserCallbacks::RootSignatureCb(ID3D12RootSignature *)
```

AST · строки 2035–2035

```
2035 Пустое тело функции.
```

<a id="sym-1910758"></a>

## ID3DX12PipelineParserCallbacks::InputLayoutCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2036 · function

```
void ID3DX12PipelineParserCallbacks::InputLayoutCb(const D3D12_INPUT_LAYOUT_DESC &)
```

AST · строки 2036–2036

```
2036 Пустое тело функции.
```

<a id="sym-1910759"></a>

## ID3DX12PipelineParserCallbacks::IBStripCutValueCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2037 · function

```
void ID3DX12PipelineParserCallbacks::IBStripCutValueCb(D3D12_INDEX_BUFFER_STRIP_CUT_VALUE)
```

AST · строки 2037–2037

```
2037 Пустое тело функции.
```

<a id="sym-1910760"></a>

## ID3DX12PipelineParserCallbacks::PrimitiveTopologyTypeCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2038 · function

```
void ID3DX12PipelineParserCallbacks::PrimitiveTopologyTypeCb(D3D12_PRIMITIVE_TOPOLOGY_TYPE)
```

AST · строки 2038–2038

```
2038 Пустое тело функции.
```

<a id="sym-1910761"></a>

## ID3DX12PipelineParserCallbacks::VSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2039 · function

```
void ID3DX12PipelineParserCallbacks::VSCb(const D3D12_SHADER_BYTECODE &)
```

AST · строки 2039–2039

```
2039 Пустое тело функции.
```

<a id="sym-1910762"></a>

## ID3DX12PipelineParserCallbacks::GSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2040 · function

```
void ID3DX12PipelineParserCallbacks::GSCb(const D3D12_SHADER_BYTECODE &)
```

AST · строки 2040–2040

```
2040 Пустое тело функции.
```

<a id="sym-1910763"></a>

## ID3DX12PipelineParserCallbacks::StreamOutputCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2041 · function

```
void ID3DX12PipelineParserCallbacks::StreamOutputCb(const D3D12_STREAM_OUTPUT_DESC &)
```

AST · строки 2041–2041

```
2041 Пустое тело функции.
```

<a id="sym-1910764"></a>

## ID3DX12PipelineParserCallbacks::HSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2042 · function

```
void ID3DX12PipelineParserCallbacks::HSCb(const D3D12_SHADER_BYTECODE &)
```

AST · строки 2042–2042

```
2042 Пустое тело функции.
```

<a id="sym-1910765"></a>

## ID3DX12PipelineParserCallbacks::DSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2043 · function

```
void ID3DX12PipelineParserCallbacks::DSCb(const D3D12_SHADER_BYTECODE &)
```

AST · строки 2043–2043

```
2043 Пустое тело функции.
```

<a id="sym-1910766"></a>

## ID3DX12PipelineParserCallbacks::PSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2044 · function

```
void ID3DX12PipelineParserCallbacks::PSCb(const D3D12_SHADER_BYTECODE &)
```

AST · строки 2044–2044

```
2044 Пустое тело функции.
```

<a id="sym-1910767"></a>

## ID3DX12PipelineParserCallbacks::CSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2045 · function

```
void ID3DX12PipelineParserCallbacks::CSCb(const D3D12_SHADER_BYTECODE &)
```

AST · строки 2045–2045

```
2045 Пустое тело функции.
```

<a id="sym-1910768"></a>

## ID3DX12PipelineParserCallbacks::BlendStateCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2046 · function

```
void ID3DX12PipelineParserCallbacks::BlendStateCb(const D3D12_BLEND_DESC &)
```

AST · строки 2046–2046

```
2046 Пустое тело функции.
```

<a id="sym-1910769"></a>

## ID3DX12PipelineParserCallbacks::DepthStencilStateCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2047 · function

```
void ID3DX12PipelineParserCallbacks::DepthStencilStateCb(const D3D12_DEPTH_STENCIL_DESC &)
```

AST · строки 2047–2047

```
2047 Пустое тело функции.
```

<a id="sym-1910770"></a>

## ID3DX12PipelineParserCallbacks::DepthStencilState1Cb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2048 · function

```
void ID3DX12PipelineParserCallbacks::DepthStencilState1Cb(const D3D12_DEPTH_STENCIL_DESC1 &)
```

AST · строки 2048–2048

```
2048 Пустое тело функции.
```

<a id="sym-1910771"></a>

## ID3DX12PipelineParserCallbacks::DSVFormatCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2049 · function

```
void ID3DX12PipelineParserCallbacks::DSVFormatCb(DXGI_FORMAT)
```

AST · строки 2049–2049

```
2049 Пустое тело функции.
```

<a id="sym-1910772"></a>

## ID3DX12PipelineParserCallbacks::RasterizerStateCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2050 · function

```
void ID3DX12PipelineParserCallbacks::RasterizerStateCb(const D3D12_RASTERIZER_DESC &)
```

AST · строки 2050–2050

```
2050 Пустое тело функции.
```

<a id="sym-1910773"></a>

## ID3DX12PipelineParserCallbacks::RTVFormatsCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2051 · function

```
void ID3DX12PipelineParserCallbacks::RTVFormatsCb(const D3D12_RT_FORMAT_ARRAY &)
```

AST · строки 2051–2051

```
2051 Пустое тело функции.
```

<a id="sym-1910774"></a>

## ID3DX12PipelineParserCallbacks::SampleDescCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2052 · function

```
void ID3DX12PipelineParserCallbacks::SampleDescCb(const DXGI_SAMPLE_DESC &)
```

AST · строки 2052–2052

```
2052 Пустое тело функции.
```

<a id="sym-1910775"></a>

## ID3DX12PipelineParserCallbacks::SampleMaskCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2053 · function

```
void ID3DX12PipelineParserCallbacks::SampleMaskCb(UINT)
```

AST · строки 2053–2053

```
2053 Пустое тело функции.
```

<a id="sym-1910776"></a>

## ID3DX12PipelineParserCallbacks::ViewInstancingCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2054 · function

```
void ID3DX12PipelineParserCallbacks::ViewInstancingCb(const D3D12_VIEW_INSTANCING_DESC &)
```

AST · строки 2054–2054

```
2054 Пустое тело функции.
```

<a id="sym-1910777"></a>

## ID3DX12PipelineParserCallbacks::CachedPSOCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2055 · function

```
void ID3DX12PipelineParserCallbacks::CachedPSOCb(const D3D12_CACHED_PIPELINE_STATE &)
```

AST · строки 2055–2055

```
2055 Пустое тело функции.
```

<a id="sym-1910778"></a>

## ID3DX12PipelineParserCallbacks::ErrorBadInputParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2058 · function

```
void ID3DX12PipelineParserCallbacks::ErrorBadInputParameter(UINT)
```

AST · строки 2058–2058

```
2058 Пустое тело функции.
```

<a id="sym-1910779"></a>

## ID3DX12PipelineParserCallbacks::ErrorDuplicateSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2059 · function

```
void ID3DX12PipelineParserCallbacks::ErrorDuplicateSubobject(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE)
```

AST · строки 2059–2060

```
2060 Пустое тело функции.
```

<a id="sym-1910780"></a>

## ID3DX12PipelineParserCallbacks::ErrorUnknownSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2061 · function

```
void ID3DX12PipelineParserCallbacks::ErrorUnknownSubobject(UINT)
```

AST · строки 2061–2061

```
2061 Пустое тело функции.
```

<a id="sym-1910781"></a>

## ID3DX12PipelineParserCallbacks::~ID3DX12PipelineParserCallbacks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2063 · prototype

```
ID3DX12PipelineParserCallbacks::~ID3DX12PipelineParserCallbacks()
```

Явное объявление · строки 2063–2063

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910782"></a>

## CD3DX12_PIPELINE_STATE_STREAM1::CD3DX12_PIPELINE_STATE_STREAM1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2069 · prototype

```
CD3DX12_PIPELINE_STATE_STREAM1::CD3DX12_PIPELINE_STATE_STREAM1()
```

Явное объявление · строки 2069–2069

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910783"></a>

## CD3DX12_PIPELINE_STATE_STREAM1::CD3DX12_PIPELINE_STATE_STREAM1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2070 · function

```
CD3DX12_PIPELINE_STATE_STREAM1::CD3DX12_PIPELINE_STATE_STREAM1(const D3D12_GRAPHICS_PIPELINE_STATE_DESC & Desc)
```

AST · строки 2070–2084

```
2071 Инициализирует — : Flags(Desc.Flags), NodeMask(Desc.NodeMask), pRootSignature(Desc.pRootSignature), InputLayout(Desc.InputLayout), IBStripCutValue(Desc.IBStripCutValue), PrimitiveTopologyType(Desc.PrimitiveTopologyType), VS(Desc.VS), GS(Desc.GS), StreamOutput(Desc.StreamOutput), HS(Desc.HS), DS(Desc.DS), PS(Desc.PS), BlendState(CD3DX12_BLEND_DESC(Desc.BlendState)), DepthStencilState(CD3DX12_DEPTH_STENCIL_DESC1(Desc.DepthStencilState)), DSVFormat(Desc.DSVFormat), RasterizerState(CD3DX12_RASTERIZER_DESC(Desc.RasterizerState)), RTVFormats( CD3DX12_RT_FORMAT_ARRAY(Desc.RTVFormats, Desc.NumRenderTargets)), SampleDesc(Desc.SampleDesc), SampleMask(Desc.SampleMask), CachedPSO(Desc.CachedPSO), ViewInstancingDesc(CD3DX12_VIEW_INSTANCING_DESC(CD3DX12_DEFAULT()))
2084 Пустое тело функции.
```

<a id="sym-1910784"></a>

## CD3DX12_PIPELINE_STATE_STREAM1::CD3DX12_PIPELINE_STATE_STREAM1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2085 · function

```
CD3DX12_PIPELINE_STATE_STREAM1::CD3DX12_PIPELINE_STATE_STREAM1(const D3D12_COMPUTE_PIPELINE_STATE_DESC & Desc)
```

AST · строки 2085–2091

```
2086 Инициализирует — : Flags(Desc.Flags), NodeMask(Desc.NodeMask), pRootSignature(Desc.pRootSignature), CS(CD3DX12_SHADER_BYTECODE(Desc.CS)), CachedPSO(Desc.CachedPSO)
2089 Записывает в static_cast<D3D12_DEPTH_STENCIL_DESC1 &>(DepthStencilState).DepthEnable значение false
```

<a id="sym-1910785"></a>

## CD3DX12_PIPELINE_STATE_STREAM1::GraphicsDescV0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2114 · function

```
D3D12_GRAPHICS_PIPELINE_STATE_DESC CD3DX12_PIPELINE_STATE_STREAM1::GraphicsDescV0() const
```

AST · строки 2114–2141

```
2115 Объявляет — D3D12_GRAPHICS_PIPELINE_STATE_DESC D;
2116 Записывает в D.Flags значение this->Flags
2117 Записывает в D.NodeMask значение this->NodeMask
2118 Записывает в D.pRootSignature значение this->pRootSignature
2119 Записывает в D.InputLayout значение this->InputLayout
2120 Записывает в D.IBStripCutValue значение this->IBStripCutValue
2121 Записывает в D.PrimitiveTopologyType значение this->PrimitiveTopologyType
2122 Записывает в D.VS значение this->VS
2123 Записывает в D.GS значение this->GS
2124 Записывает в D.StreamOutput значение this->StreamOutput
2125 Записывает в D.HS значение this->HS
2126 Записывает в D.DS значение this->DS
2127 Записывает в D.PS значение this->PS
2128 Записывает в D.BlendState значение this->BlendState
2129 Записывает в D.DepthStencilState значение CD3DX12_DEPTH_STENCIL_DESC1( D3D12_DEPTH_STENCIL_DESC1(this->DepthStencilState))
2131 Записывает в D.DSVFormat значение this->DSVFormat
2132 Записывает в D.RasterizerState значение this->RasterizerState
2133 Записывает в D.NumRenderTargets значение D3D12_RT_FORMAT_ARRAY(this->RTVFormats).NumRenderTargets
2135 Вызывает memcpy(D.RTVFormats, D3D12_RT_FORMAT_ARRAY(this->RTVFormats).RTFormats, sizeof(D.RTVFormats))
2137 Записывает в D.SampleDesc значение this->SampleDesc
2138 Записывает в D.SampleMask значение this->SampleMask
2139 Записывает в D.CachedPSO значение this->CachedPSO
2140 Возвращает D
```

<a id="sym-1910786"></a>

## CD3DX12_PIPELINE_STATE_STREAM1::ComputeDescV0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2142 · function

```
D3D12_COMPUTE_PIPELINE_STATE_DESC CD3DX12_PIPELINE_STATE_STREAM1::ComputeDescV0() const
```

AST · строки 2142–2150

```
2143 Объявляет — D3D12_COMPUTE_PIPELINE_STATE_DESC D;
2144 Записывает в D.Flags значение this->Flags
2145 Записывает в D.NodeMask значение this->NodeMask
2146 Записывает в D.pRootSignature значение this->pRootSignature
2147 Записывает в D.CS значение this->CS
2148 Записывает в D.CachedPSO значение this->CachedPSO
2149 Возвращает D
```

<a id="sym-1910787"></a>

## CD3DX12_PIPELINE_STATE_STREAM::CD3DX12_PIPELINE_STATE_STREAM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2156 · prototype

```
CD3DX12_PIPELINE_STATE_STREAM::CD3DX12_PIPELINE_STATE_STREAM()
```

Явное объявление · строки 2156–2156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1910788"></a>

## CD3DX12_PIPELINE_STATE_STREAM::CD3DX12_PIPELINE_STATE_STREAM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2157 · function

```
CD3DX12_PIPELINE_STATE_STREAM::CD3DX12_PIPELINE_STATE_STREAM(const D3D12_GRAPHICS_PIPELINE_STATE_DESC & Desc)
```

AST · строки 2157–2170

```
2158 Инициализирует — : Flags(Desc.Flags), NodeMask(Desc.NodeMask), pRootSignature(Desc.pRootSignature), InputLayout(Desc.InputLayout), IBStripCutValue(Desc.IBStripCutValue), PrimitiveTopologyType(Desc.PrimitiveTopologyType), VS(Desc.VS), GS(Desc.GS), StreamOutput(Desc.StreamOutput), HS(Desc.HS), DS(Desc.DS), PS(Desc.PS), BlendState(CD3DX12_BLEND_DESC(Desc.BlendState)), DepthStencilState(CD3DX12_DEPTH_STENCIL_DESC1(Desc.DepthStencilState)), DSVFormat(Desc.DSVFormat), RasterizerState(CD3DX12_RASTERIZER_DESC(Desc.RasterizerState)), RTVFormats( CD3DX12_RT_FORMAT_ARRAY(Desc.RTVFormats, Desc.NumRenderTargets)), SampleDesc(Desc.SampleDesc), SampleMask(Desc.SampleMask), CachedPSO(Desc.CachedPSO)
2170 Пустое тело функции.
```

<a id="sym-1910789"></a>

## CD3DX12_PIPELINE_STATE_STREAM::CD3DX12_PIPELINE_STATE_STREAM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2171 · function

```
CD3DX12_PIPELINE_STATE_STREAM::CD3DX12_PIPELINE_STATE_STREAM(const D3D12_COMPUTE_PIPELINE_STATE_DESC & Desc)
```

AST · строки 2171–2174

```
2172 Инициализирует — : Flags(Desc.Flags), NodeMask(Desc.NodeMask), pRootSignature(Desc.pRootSignature), CS(CD3DX12_SHADER_BYTECODE(Desc.CS)), CachedPSO(Desc.CachedPSO)
2174 Пустое тело функции.
```

<a id="sym-1910790"></a>

## CD3DX12_PIPELINE_STATE_STREAM::GraphicsDescV0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2196 · function

```
D3D12_GRAPHICS_PIPELINE_STATE_DESC CD3DX12_PIPELINE_STATE_STREAM::GraphicsDescV0() const
```

AST · строки 2196–2223

```
2197 Объявляет — D3D12_GRAPHICS_PIPELINE_STATE_DESC D;
2198 Записывает в D.Flags значение this->Flags
2199 Записывает в D.NodeMask значение this->NodeMask
2200 Записывает в D.pRootSignature значение this->pRootSignature
2201 Записывает в D.InputLayout значение this->InputLayout
2202 Записывает в D.IBStripCutValue значение this->IBStripCutValue
2203 Записывает в D.PrimitiveTopologyType значение this->PrimitiveTopologyType
2204 Записывает в D.VS значение this->VS
2205 Записывает в D.GS значение this->GS
2206 Записывает в D.StreamOutput значение this->StreamOutput
2207 Записывает в D.HS значение this->HS
2208 Записывает в D.DS значение this->DS
2209 Записывает в D.PS значение this->PS
2210 Записывает в D.BlendState значение this->BlendState
2211 Записывает в D.DepthStencilState значение CD3DX12_DEPTH_STENCIL_DESC1( D3D12_DEPTH_STENCIL_DESC1(this->DepthStencilState))
2213 Записывает в D.DSVFormat значение this->DSVFormat
2214 Записывает в D.RasterizerState значение this->RasterizerState
2215 Записывает в D.NumRenderTargets значение D3D12_RT_FORMAT_ARRAY(this->RTVFormats).NumRenderTargets
2217 Вызывает memcpy(D.RTVFormats, D3D12_RT_FORMAT_ARRAY(this->RTVFormats).RTFormats, sizeof(D.RTVFormats))
2219 Записывает в D.SampleDesc значение this->SampleDesc
2220 Записывает в D.SampleMask значение this->SampleMask
2221 Записывает в D.CachedPSO значение this->CachedPSO
2222 Возвращает D
```

<a id="sym-1910791"></a>

## CD3DX12_PIPELINE_STATE_STREAM::ComputeDescV0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2224 · function

```
D3D12_COMPUTE_PIPELINE_STATE_DESC CD3DX12_PIPELINE_STATE_STREAM::ComputeDescV0() const
```

AST · строки 2224–2232

```
2225 Объявляет — D3D12_COMPUTE_PIPELINE_STATE_DESC D;
2226 Записывает в D.Flags значение this->Flags
2227 Записывает в D.NodeMask значение this->NodeMask
2228 Записывает в D.pRootSignature значение this->pRootSignature
2229 Записывает в D.CS значение this->CS
2230 Записывает в D.CachedPSO значение this->CachedPSO
2231 Возвращает D
```

<a id="sym-1910792"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2238 · function

```
CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER()
```

AST · строки 2238–2246

```
2238 Инициализирует — : SeenDSS(false)
2240 Записывает в PipelineStream.PrimitiveTopologyType значение D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE
2244 Записывает в static_cast<D3D12_DEPTH_STENCIL_DESC1 &>(PipelineStream.DepthStencilState) .DepthEnable значение false
```

<a id="sym-1910793"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::FlagsCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2249 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::FlagsCb(D3D12_PIPELINE_STATE_FLAGS Flags)
```

Выполняет присваивание PipelineStream.Flags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2249–2251

```
2250 Записывает в PipelineStream.Flags значение Flags
```

<a id="sym-1910794"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::NodeMaskCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2252 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::NodeMaskCb(UINT NodeMask)
```

Выполняет присваивание PipelineStream.NodeMask из NodeMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2252–2254

```
2253 Записывает в PipelineStream.NodeMask значение NodeMask
```

<a id="sym-1910795"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::RootSignatureCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2255 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::RootSignatureCb(ID3D12RootSignature * pRootSignature)
```

Выполняет присваивание PipelineStream.pRootSignature из pRootSignature. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2255–2257

```
2256 Записывает в PipelineStream.pRootSignature значение pRootSignature
```

<a id="sym-1910796"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::InputLayoutCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2258 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::InputLayoutCb(const D3D12_INPUT_LAYOUT_DESC & InputLayout)
```

Выполняет присваивание PipelineStream.InputLayout из InputLayout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2258–2260

```
2259 Записывает в PipelineStream.InputLayout значение InputLayout
```

<a id="sym-1910797"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::IBStripCutValueCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2261 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::IBStripCutValueCb(D3D12_INDEX_BUFFER_STRIP_CUT_VALUE IBStripCutValue)
```

Выполняет присваивание PipelineStream.IBStripCutValue из IBStripCutValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2261–2264

```
2263 Записывает в PipelineStream.IBStripCutValue значение IBStripCutValue
```

<a id="sym-1910798"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::PrimitiveTopologyTypeCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2265 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::PrimitiveTopologyTypeCb(D3D12_PRIMITIVE_TOPOLOGY_TYPE PrimitiveTopologyType)
```

Выполняет присваивание PipelineStream.PrimitiveTopologyType из PrimitiveTopologyType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2265–2268

```
2267 Записывает в PipelineStream.PrimitiveTopologyType значение PrimitiveTopologyType
```

<a id="sym-1910799"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::VSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2269 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::VSCb(const D3D12_SHADER_BYTECODE & VS)
```

Выполняет присваивание PipelineStream.VS из VS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2269–2271

```
2270 Записывает в PipelineStream.VS значение VS
```

<a id="sym-1910800"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::GSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2272 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::GSCb(const D3D12_SHADER_BYTECODE & GS)
```

Выполняет присваивание PipelineStream.GS из GS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2272–2274

```
2273 Записывает в PipelineStream.GS значение GS
```

<a id="sym-1910801"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::StreamOutputCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2275 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::StreamOutputCb(const D3D12_STREAM_OUTPUT_DESC & StreamOutput)
```

Выполняет присваивание PipelineStream.StreamOutput из StreamOutput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2275–2277

```
2276 Записывает в PipelineStream.StreamOutput значение StreamOutput
```

<a id="sym-1910802"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::HSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2278 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::HSCb(const D3D12_SHADER_BYTECODE & HS)
```

Выполняет присваивание PipelineStream.HS из HS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2278–2280

```
2279 Записывает в PipelineStream.HS значение HS
```

<a id="sym-1910803"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2281 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DSCb(const D3D12_SHADER_BYTECODE & DS)
```

Выполняет присваивание PipelineStream.DS из DS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2281–2283

```
2282 Записывает в PipelineStream.DS значение DS
```

<a id="sym-1910804"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::PSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2284 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::PSCb(const D3D12_SHADER_BYTECODE & PS)
```

Выполняет присваивание PipelineStream.PS из PS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2284–2286

```
2285 Записывает в PipelineStream.PS значение PS
```

<a id="sym-1910805"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::CSCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2287 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::CSCb(const D3D12_SHADER_BYTECODE & CS)
```

Выполняет присваивание PipelineStream.CS из CS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2287–2289

```
2288 Записывает в PipelineStream.CS значение CS
```

<a id="sym-1910806"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::BlendStateCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2290 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::BlendStateCb(const D3D12_BLEND_DESC & BlendState)
```

AST · строки 2290–2292

```
2291 Записывает в PipelineStream.BlendState значение CD3DX12_BLEND_DESC(BlendState)
```

<a id="sym-1910807"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DepthStencilStateCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2293 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DepthStencilStateCb(const D3D12_DEPTH_STENCIL_DESC & DepthStencilState)
```

AST · строки 2293–2298

```
2295 Записывает в PipelineStream.DepthStencilState значение CD3DX12_DEPTH_STENCIL_DESC1(DepthStencilState)
2297 Записывает в SeenDSS значение true
```

<a id="sym-1910808"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DepthStencilState1Cb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2299 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DepthStencilState1Cb(const D3D12_DEPTH_STENCIL_DESC1 & DepthStencilState)
```

AST · строки 2299–2304

```
2301 Записывает в PipelineStream.DepthStencilState значение CD3DX12_DEPTH_STENCIL_DESC1(DepthStencilState)
2303 Записывает в SeenDSS значение true
```

<a id="sym-1910809"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DSVFormatCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2305 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::DSVFormatCb(DXGI_FORMAT DSVFormat)
```

AST · строки 2305–2312

```
2306 Записывает в PipelineStream.DSVFormat значение DSVFormat
2307 Если (!SeenDSS && DSVFormat != DXGI_FORMAT_UNKNOWN)
2309   Записывает в static_cast<D3D12_DEPTH_STENCIL_DESC1 &>(PipelineStream.DepthStencilState) .DepthEnable значение true
```

<a id="sym-1910810"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::RasterizerStateCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2314 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::RasterizerStateCb(const D3D12_RASTERIZER_DESC & RasterizerState)
```

AST · строки 2314–2316

```
2315 Записывает в PipelineStream.RasterizerState значение CD3DX12_RASTERIZER_DESC(RasterizerState)
```

<a id="sym-1910811"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::RTVFormatsCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2317 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::RTVFormatsCb(const D3D12_RT_FORMAT_ARRAY & RTVFormats)
```

Выполняет присваивание PipelineStream.RTVFormats из RTVFormats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2317–2319

```
2318 Записывает в PipelineStream.RTVFormats значение RTVFormats
```

<a id="sym-1910812"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::SampleDescCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2320 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::SampleDescCb(const DXGI_SAMPLE_DESC & SampleDesc)
```

Выполняет присваивание PipelineStream.SampleDesc из SampleDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2320–2322

```
2321 Записывает в PipelineStream.SampleDesc значение SampleDesc
```

<a id="sym-1910813"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::SampleMaskCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2323 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::SampleMaskCb(UINT SampleMask)
```

Выполняет присваивание PipelineStream.SampleMask из SampleMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2323–2325

```
2324 Записывает в PipelineStream.SampleMask значение SampleMask
```

<a id="sym-1910814"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::ViewInstancingCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2326 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::ViewInstancingCb(const D3D12_VIEW_INSTANCING_DESC & ViewInstancingDesc)
```

AST · строки 2326–2330

```
2328 Записывает в PipelineStream.ViewInstancingDesc значение CD3DX12_VIEW_INSTANCING_DESC(ViewInstancingDesc)
```

<a id="sym-1910815"></a>

## CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::CachedPSOCb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2331 · function

```
void CD3DX12_PIPELINE_STATE_STREAM_PARSE_HELPER::CachedPSOCb(const D3D12_CACHED_PIPELINE_STATE & CachedPSO)
```

Выполняет присваивание PipelineStream.CachedPSO из CachedPSO. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2331–2333

```
2332 Записывает в PipelineStream.CachedPSO значение CachedPSO
```

<a id="sym-1910816"></a>

## D3DX12GetBaseSubobjectType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2340 · function

```
D3D12_PIPELINE_STATE_SUBOBJECT_TYPE D3DX12GetBaseSubobjectType(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE SubobjectType)
```

AST · строки 2340–2347

```
2341 Выбор ветви — switch (SubobjectType)
2342   Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL1
2343     Возвращает D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL
2344   Ветка default
2345     Возвращает SubobjectType
```

<a id="sym-1910817"></a>

## D3DX12ParsePipelineStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2350 · function

```
HRESULT D3DX12ParsePipelineStream(const D3D12_PIPELINE_STATE_STREAM_DESC & Desc,ID3DX12PipelineParserCallbacks * pCallbacks)
```

AST · строки 2350–2535

```
2352 Если (pCallbacks == nullptr)
2353   Возвращает E_INVALIDARG
2356 Если (Desc.SizeInBytes == 0 || Desc.pPipelineStateSubobjectStream == nullptr)
2357   Вызывает pCallbacks->ErrorBadInputParameter(1)
2358   Возвращает E_INVALIDARG
2361 Объявляет — bool SubobjectSeen[D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MAX_VALID] = {};
2362 Цикл — for (SIZE_T CurOffset = 0, SizeOfSubobject = 0; CurOffset < Desc.SizeInBytes; CurOffset += SizeOfSubobject)
2364   Объявляет — BYTE *pStream = static_cast<BYTE *>(Desc.pPipelineStateSubobjectStream) + CurOffset;
2366   Объявляет — auto SubobjectType = *reinterpret_cast<D3D12_PIPELINE_STATE_SUBOBJECT_TYPE *>(pStream);
2368   Если (SubobjectType < 0 || SubobjectType >= D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MAX_VALID)
2370     Вызывает pCallbacks->ErrorUnknownSubobject(SubobjectType)
2371     Возвращает E_INVALIDARG
2373   Если (SubobjectSeen[D3DX12GetBaseSubobjectType(SubobjectType)])
2374     Вызывает pCallbacks->ErrorDuplicateSubobject(SubobjectType)
2375     Возвращает E_INVALIDARG
2377   Записывает в SubobjectSeen[SubobjectType] значение true
2378   Выбор ветви — switch (SubobjectType)
2379     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_ROOT_SIGNATURE
2380       Вызывает pCallbacks->RootSignatureCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::pRootSignature) *>( pStream))
2384       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::pRootSignature)
2385       Выходит из ближайшего цикла или switch — break;
2386     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_VS
2387       Вызывает pCallbacks->VSCb( *reinterpret_cast<decltype(CD3DX12_PIPELINE_STATE_STREAM::VS) *>( pStream))
2390       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::VS)
2391       Выходит из ближайшего цикла или switch — break;
2392     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PS
2393       Вызывает pCallbacks->PSCb( *reinterpret_cast<decltype(CD3DX12_PIPELINE_STATE_STREAM::PS) *>( pStream))
2396       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::PS)
2397       Выходит из ближайшего цикла или switch — break;
2398     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DS
2399       Вызывает pCallbacks->DSCb( *reinterpret_cast<decltype(CD3DX12_PIPELINE_STATE_STREAM::DS) *>( pStream))
2402       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::DS)
2403       Выходит из ближайшего цикла или switch — break;
2404     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_HS
2405       Вызывает pCallbacks->HSCb( *reinterpret_cast<decltype(CD3DX12_PIPELINE_STATE_STREAM::HS) *>( pStream))
2408       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::HS)
2409       Выходит из ближайшего цикла или switch — break;
2410     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_GS
2411       Вызывает pCallbacks->GSCb( *reinterpret_cast<decltype(CD3DX12_PIPELINE_STATE_STREAM::GS) *>( pStream))
2414       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::GS)
2415       Выходит из ближайшего цикла или switch — break;
2416     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_CS
2417       Вызывает pCallbacks->CSCb( *reinterpret_cast<decltype(CD3DX12_PIPELINE_STATE_STREAM::CS) *>( pStream))
2420       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::CS)
2421       Выходит из ближайшего цикла или switch — break;
2422     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_STREAM_OUTPUT
2423       Вызывает pCallbacks->StreamOutputCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::StreamOutput) *>( pStream))
2427       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::StreamOutput)
2428       Выходит из ближайшего цикла или switch — break;
2429     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_BLEND
2430       Вызывает pCallbacks->BlendStateCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::BlendState) *>(pStream))
2433       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::BlendState)
2434       Выходит из ближайшего цикла или switch — break;
2435     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_SAMPLE_MASK
2436       Вызывает pCallbacks->SampleMaskCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::SampleMask) *>(pStream))
2439       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::SampleMask)
2440       Выходит из ближайшего цикла или switch — break;
2441     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RASTERIZER
2442       Вызывает pCallbacks->RasterizerStateCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::RasterizerState) *>( pStream))
2446       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::RasterizerState)
2447       Выходит из ближайшего цикла или switch — break;
2448     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL
2449       Вызывает pCallbacks->DepthStencilStateCb( *reinterpret_cast<CD3DX12_PIPELINE_STATE_STREAM_DEPTH_STENCIL *>( pStream))
2452       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM_DEPTH_STENCIL)
2453       Выходит из ближайшего цикла или switch — break;
2454     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL1
2455       Вызывает pCallbacks->DepthStencilState1Cb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::DepthStencilState) *>( pStream))
2459       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::DepthStencilState)
2461       Выходит из ближайшего цикла или switch — break;
2462     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_INPUT_LAYOUT
2463       Вызывает pCallbacks->InputLayoutCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::InputLayout) *>(pStream))
2466       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::InputLayout)
2467       Выходит из ближайшего цикла или switch — break;
2468     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_IB_STRIP_CUT_VALUE
2469       Вызывает pCallbacks->IBStripCutValueCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::IBStripCutValue) *>( pStream))
2473       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::IBStripCutValue)
2474       Выходит из ближайшего цикла или switch — break;
2475     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PRIMITIVE_TOPOLOGY
2476       Вызывает pCallbacks->PrimitiveTopologyTypeCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::PrimitiveTopologyType) *>( pStream))
2480       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::PrimitiveTopologyType)
2482       Выходит из ближайшего цикла или switch — break;
2483     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RENDER_TARGET_FORMATS
2484       Вызывает pCallbacks->RTVFormatsCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::RTVFormats) *>(pStream))
2487       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::RTVFormats)
2488       Выходит из ближайшего цикла или switch — break;
2489     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL_FORMAT
2490       Вызывает pCallbacks->DSVFormatCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::DSVFormat) *>(pStream))
2493       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::DSVFormat)
2494       Выходит из ближайшего цикла или switch — break;
2495     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_SAMPLE_DESC
2496       Вызывает pCallbacks->SampleDescCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::SampleDesc) *>(pStream))
2499       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::SampleDesc)
2500       Выходит из ближайшего цикла или switch — break;
2501     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_NODE_MASK
2502       Вызывает pCallbacks->NodeMaskCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::NodeMask) *>(pStream))
2505       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::NodeMask)
2506       Выходит из ближайшего цикла или switch — break;
2507     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_CACHED_PSO
2508       Вызывает pCallbacks->CachedPSOCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM::CachedPSO) *>(pStream))
2511       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::CachedPSO)
2512       Выходит из ближайшего цикла или switch — break;
2513     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_FLAGS
2514       Вызывает pCallbacks->FlagsCb( *reinterpret_cast<decltype(CD3DX12_PIPELINE_STATE_STREAM::Flags) *>( pStream))
2517       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM::Flags)
2518       Выходит из ближайшего цикла или switch — break;
2519     Ветка D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_VIEW_INSTANCING
2520       Вызывает pCallbacks->ViewInstancingCb( *reinterpret_cast< decltype(CD3DX12_PIPELINE_STATE_STREAM1::ViewInstancingDesc) *>( pStream))
2524       Записывает в SizeOfSubobject значение sizeof(CD3DX12_PIPELINE_STATE_STREAM1::ViewInstancingDesc)
2526       Выходит из ближайшего цикла или switch — break;
2527     Ветка default
2528       Вызывает pCallbacks->ErrorUnknownSubobject(SubobjectType)
2529       Возвращает E_INVALIDARG
2530       Выходит из ближайшего цикла или switch — break;
2534 Возвращает S_OK
```

<a id="sym-1910818"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2538 · function

```
bool operator ==(const D3D12_CLEAR_VALUE & a,const D3D12_CLEAR_VALUE & b)
```

AST · строки 2538–2550

```
2539 Если (a.Format != b.Format)
2540   Возвращает false
2541 Если (a.Format == DXGI_FORMAT_D24_UNORM_S8_UINT || a.Format == DXGI_FORMAT_D16_UNORM || a.Format == DXGI_FORMAT_D32_FLOAT || a.Format == DXGI_FORMAT_D32_FLOAT_S8X24_UINT)
2544   Возвращает (a.DepthStencil.Depth == b.DepthStencil.Depth) && (a.DepthStencil.Stencil == b.DepthStencil.Stencil)
2546 Иначе
2547   Возвращает (a.Color[0] == b.Color[0]) && (a.Color[1] == b.Color[1]) && (a.Color[2] == b.Color[2]) && (a.Color[3] == b.Color[3])
```

<a id="sym-1910819"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2552 · function

```
bool operator ==(const D3D12_RENDER_PASS_BEGINNING_ACCESS_CLEAR_PARAMETERS & a,const D3D12_RENDER_PASS_BEGINNING_ACCESS_CLEAR_PARAMETERS & b)
```

Результат определяет оператор == для левого операнда a.ClearValue и правого операнда b.ClearValue.

AST · строки 2552–2555

```
2554 Возвращает a.ClearValue == b.ClearValue
```

<a id="sym-1910820"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2557 · function

```
bool operator ==(const D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS & a,const D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS & b)
```

AST · строки 2557–2572

```
2559 Если (a.pSrcResource != b.pSrcResource)
2560   Возвращает false
2561 Если (a.pDstResource != b.pDstResource)
2562   Возвращает false
2563 Если (a.SubresourceCount != b.SubresourceCount)
2564   Возвращает false
2565 Если (a.Format != b.Format)
2566   Возвращает false
2567 Если (a.ResolveMode != b.ResolveMode)
2568   Возвращает false
2569 Если (a.PreserveResolveSource != b.PreserveResolveSource)
2570   Возвращает false
2571 Возвращает true
```

<a id="sym-1910821"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2573 · function

```
bool operator ==(const D3D12_RENDER_PASS_BEGINNING_ACCESS & a,const D3D12_RENDER_PASS_BEGINNING_ACCESS & b)
```

AST · строки 2573–2581

```
2575 Если (a.Type != b.Type)
2576   Возвращает false
2577 Если (a.Type == D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_CLEAR && !(a.Clear == b.Clear))
2579   Возвращает false
2580 Возвращает true
```

<a id="sym-1910822"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2582 · function

```
bool operator ==(const D3D12_RENDER_PASS_ENDING_ACCESS & a,const D3D12_RENDER_PASS_ENDING_ACCESS & b)
```

AST · строки 2582–2590

```
2584 Если (a.Type != b.Type)
2585   Возвращает false
2586 Если (a.Type == D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_RESOLVE && !(a.Resolve == b.Resolve))
2588   Возвращает false
2589 Возвращает true
```

<a id="sym-1910823"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2591 · function

```
bool operator ==(const D3D12_RENDER_PASS_RENDER_TARGET_DESC & a,const D3D12_RENDER_PASS_RENDER_TARGET_DESC & b)
```

AST · строки 2591–2600

```
2593 Если (a.cpuDescriptor.ptr != b.cpuDescriptor.ptr)
2594   Возвращает false
2595 Если (!(a.BeginningAccess == b.BeginningAccess))
2596   Возвращает false
2597 Если (!(a.EndingAccess == b.EndingAccess))
2598   Возвращает false
2599 Возвращает true
```

<a id="sym-1910824"></a>

## operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2601 · function

```
bool operator ==(const D3D12_RENDER_PASS_DEPTH_STENCIL_DESC & a,const D3D12_RENDER_PASS_DEPTH_STENCIL_DESC & b)
```

AST · строки 2601–2614

```
2603 Если (a.cpuDescriptor.ptr != b.cpuDescriptor.ptr)
2604   Возвращает false
2605 Если (!(a.DepthBeginningAccess == b.DepthBeginningAccess))
2606   Возвращает false
2607 Если (!(a.StencilBeginningAccess == b.StencilBeginningAccess))
2608   Возвращает false
2609 Если (!(a.DepthEndingAccess == b.DepthEndingAccess))
2610   Возвращает false
2611 Если (!(a.StencilEndingAccess == b.StencilEndingAccess))
2612   Возвращает false
2613 Возвращает true
```

<a id="sym-1910825"></a>

## CD3DX12_STATE_OBJECT_DESC::CD3DX12_STATE_OBJECT_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2640 · function

```
CD3DX12_STATE_OBJECT_DESC::CD3DX12_STATE_OBJECT_DESC()
```

Передаёт управление Init с аргументами D3D12_STATE_OBJECT_TYPE_COLLECTION. Сам вызов записан как отдельная инструкция.

AST · строки 2640–2640

```
2640 Вызывает Init(D3D12_STATE_OBJECT_TYPE_COLLECTION)
```

<a id="sym-1910826"></a>

## CD3DX12_STATE_OBJECT_DESC::CD3DX12_STATE_OBJECT_DESC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2641 · function

```
CD3DX12_STATE_OBJECT_DESC::CD3DX12_STATE_OBJECT_DESC(D3D12_STATE_OBJECT_TYPE Type)
```

Передаёт управление Init с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 2641–2641

```
2641 Вызывает Init(Type)
```

<a id="sym-1910827"></a>

## CD3DX12_STATE_OBJECT_DESC::SetStateObjectType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2642 · function

```
void CD3DX12_STATE_OBJECT_DESC::SetStateObjectType(D3D12_STATE_OBJECT_TYPE Type)
```

Выполняет присваивание m_Desc.Type из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2642–2642

```
2642 Записывает в m_Desc.Type значение Type
```

<a id="sym-1910828"></a>

## CD3DX12_STATE_OBJECT_DESC::operator const D3D12_STATE_OBJECT_DESC&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2643 · function

```
CD3DX12_STATE_OBJECT_DESC::operator const D3D12_STATE_OBJECT_DESC&()
```

Границы Ctags · строки 2643–2677

```
2645 Вызывает m_RepointedAssociations.clear()
2646 Вызывает m_SubobjectArray.clear()
2647 Вызывает m_SubobjectArray.reserve(m_Desc.NumSubobjects)
2650 Цикл — for (auto Iter = m_SubobjectList.begin(); Iter != m_SubobjectList.end(); Iter++)
2652   Вызывает m_SubobjectArray.push_back(*Iter)
2655   Записывает в Iter->pSubobjectArrayLocation значение &m_SubobjectArray.back()
2659 Цикл — for (UINT i = 0; i < m_Desc.NumSubobjects; i++)
2660   Если (m_SubobjectArray[i].Type == D3D12_STATE_SUBOBJECT_TYPE_SUBOBJECT_TO_EXPORTS_ASSOCIATION)
2662     Объявляет — auto pOriginalSubobjectAssociation = reinterpret_cast<const D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION *>( m_SubobjectArray[i].pDesc);
2665     Объявляет — D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION Repointed = *pOriginalSubobjectAssociation;
2667     Объявляет — auto pWrapper = static_cast<const SUBOBJECT_WRAPPER *>( pOriginalSubobjectAssociation->pSubobjectToAssociate);
2669     Записывает в Repointed.pSubobjectToAssociate значение pWrapper->pSubobjectArrayLocation
2670     Вызывает m_RepointedAssociations.push_back(Repointed)
2671     Записывает в m_SubobjectArray[i].pDesc значение &m_RepointedAssociations.back()
2675 Записывает в m_Desc.pSubobjects значение m_Desc.NumSubobjects ? &m_SubobjectArray[0] : nullptr
2676 Возвращает m_Desc
```

<a id="sym-1910829"></a>

## CD3DX12_STATE_OBJECT_DESC::operator const D3D12_STATE_OBJECT_DESC*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2678 · function

```
CD3DX12_STATE_OBJECT_DESC::operator const D3D12_STATE_OBJECT_DESC*()
```

Границы Ctags · строки 2678–2681

```
2680 Возвращает &static_cast<const D3D12_STATE_OBJECT_DESC &>(*this)
```

<a id="sym-1910830"></a>

## CD3DX12_STATE_OBJECT_DESC::CreateSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2713 · function

```
T * CD3DX12_STATE_OBJECT_DESC::CreateSubobject()
```

AST · строки 2713–2717

```
2714 Объявляет — T *pSubobject = new T(*this);
2715 Вызывает m_OwnedSubobjectHelpers.emplace_back(pSubobject)
2716 Возвращает pSubobject
```

<a id="sym-1910831"></a>

## CD3DX12_STATE_OBJECT_DESC::TrackSubobject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2720 · function

```
D3D12_STATE_SUBOBJECT * CD3DX12_STATE_OBJECT_DESC::TrackSubobject(D3D12_STATE_SUBOBJECT_TYPE Type,void * pDesc)
```

AST · строки 2720–2729

```
2722 Объявляет — SUBOBJECT_WRAPPER Subobject;
2723 Записывает в Subobject.pSubobjectArrayLocation значение nullptr
2724 Записывает в Subobject.Type значение Type
2725 Записывает в Subobject.pDesc значение pDesc
2726 Вызывает m_SubobjectList.push_back(Subobject)
2727 Операция — m_Desc.NumSubobjects++
2728 Возвращает &m_SubobjectList.back()
```

<a id="sym-1910832"></a>

## CD3DX12_STATE_OBJECT_DESC::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2730 · function

```
void CD3DX12_STATE_OBJECT_DESC::Init(D3D12_STATE_OBJECT_TYPE Type)
```

AST · строки 2730–2737

```
2731 Вызывает SetStateObjectType(Type)
2732 Записывает в m_Desc.pSubobjects значение nullptr
2733 Записывает в m_Desc.NumSubobjects значение 0
2734 Вызывает m_SubobjectList.clear()
2735 Вызывает m_SubobjectArray.clear()
2736 Вызывает m_RepointedAssociations.clear()
```

<a id="sym-1910833"></a>

## CD3DX12_STATE_OBJECT_DESC::StringContainer::LocalCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2756 · function

```
LPCWSTR CD3DX12_STATE_OBJECT_DESC::StringContainer::LocalCopy(LPCWSTR string,bool bSingleString=false)
```

AST · строки 2756–2768

```
2757 Если (string)
2758   Если (bSingleString)
2759     Вызывает m_Strings.clear()
2760     Вызывает m_Strings.push_back(string)
2761   Иначе
2762     Вызывает m_Strings.push_back(string)
2764   Возвращает m_Strings.back().c_str()
2765 Иначе
2766   Возвращает nullptr
```

<a id="sym-1910834"></a>

## CD3DX12_STATE_OBJECT_DESC::StringContainer::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2769 · function

```
void CD3DX12_STATE_OBJECT_DESC::StringContainer::clear()
```

Передаёт управление m_Strings.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2769–2769

```
2769 Вызывает m_Strings.clear()
```

<a id="sym-1910835"></a>

## CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::SUBOBJECT_HELPER_BASE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2777 · function

```
CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::SUBOBJECT_HELPER_BASE()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2777–2777

```
2777 Вызывает Init()
```

<a id="sym-1910836"></a>

## CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::~SUBOBJECT_HELPER_BASE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2778 · function

```
CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::~SUBOBJECT_HELPER_BASE()
```

AST · строки 2778–2778

```
2778 Пустое тело функции.
```

<a id="sym-1910837"></a>

## CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2779 · prototype

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::Type() const
```

Явное объявление · строки 2779–2779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910838"></a>

## CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::AddToStateObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2780 · function

```
void CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::AddToStateObject(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 2780–2782

```
2781 Записывает в m_pSubobject значение ContainingStateObject.TrackSubobject(Type(), Data())
```

<a id="sym-1910839"></a>

## CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2785 · prototype

```
void * CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::Data()
```

Явное объявление · строки 2785–2785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1910840"></a>

## CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2786 · function

```
void CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE::Init()
```

Выполняет присваивание m_pSubobject из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2786–2786

```
2786 Записывает в m_pSubobject значение nullptr
```

<a id="sym-1910841"></a>

## CD3DX12_STATE_OBJECT_DESC::OWNED_HELPER::OWNED_HELPER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2796 · function

```
CD3DX12_STATE_OBJECT_DESC::OWNED_HELPER::OWNED_HELPER(const SUBOBJECT_HELPER_BASE * pHelper)
```

Выполняет присваивание m_pHelper из pHelper. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2796–2796

```
2796 Записывает в m_pHelper значение pHelper
```

<a id="sym-1910842"></a>

## CD3DX12_STATE_OBJECT_DESC::OWNED_HELPER::~OWNED_HELPER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2797 · function

```
CD3DX12_STATE_OBJECT_DESC::OWNED_HELPER::~OWNED_HELPER()
```

AST · строки 2797–2797

```
2797 Операция — delete m_pHelper
```

<a id="sym-1910843"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::CD3DX12_DXIL_LIBRARY_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2821 · function

```
CD3DX12_DXIL_LIBRARY_SUBOBJECT::CD3DX12_DXIL_LIBRARY_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2821–2821

```
2821 Вызывает Init()
```

<a id="sym-1910844"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::CD3DX12_DXIL_LIBRARY_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2822 · function

```
CD3DX12_DXIL_LIBRARY_SUBOBJECT::CD3DX12_DXIL_LIBRARY_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 2822–2826

```
2824 Вызывает Init()
2825 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910845"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::SetDXILLibrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2827 · function

```
void CD3DX12_DXIL_LIBRARY_SUBOBJECT::SetDXILLibrary(D3D12_SHADER_BYTECODE * pCode)
```

AST · строки 2827–2830

```
2828 Объявляет — static const D3D12_SHADER_BYTECODE Default = {};
2829 Записывает в m_Desc.DXILLibrary значение pCode ? *pCode : Default
```

<a id="sym-1910846"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::DefineExport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2831 · function

```
void CD3DX12_DXIL_LIBRARY_SUBOBJECT::DefineExport(LPCWSTR Name,LPCWSTR ExportToRename=nullptr,D3D12_EXPORT_FLAGS Flags=D3D12_EXPORT_FLAG_NONE)
```

AST · строки 2831–2841

```
2833 Объявляет — D3D12_EXPORT_DESC Export;
2834 Записывает в Export.Name значение m_Strings.LocalCopy(Name)
2835 Записывает в Export.ExportToRename значение m_Strings.LocalCopy(ExportToRename)
2836 Записывает в Export.Flags значение Flags
2837 Вызывает m_Exports.push_back(Export)
2838 Записывает в m_Desc.pExports значение &m_Exports[0]
2840 Записывает в m_Desc.NumExports значение static_cast<UINT>(m_Exports.size())
```

<a id="sym-1910847"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::DefineExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2842 · function

```
void CD3DX12_DXIL_LIBRARY_SUBOBJECT::DefineExports(LPCWSTR (& Exports)[N])
```

AST · строки 2842–2846

```
2843 Цикл — for (UINT i = 0; i < N; i++)
2844   Вызывает DefineExport(Exports[i])
```

<a id="sym-1910848"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::DefineExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2847 · function

```
void CD3DX12_DXIL_LIBRARY_SUBOBJECT::DefineExports(LPCWSTR * Exports,UINT N)
```

AST · строки 2847–2851

```
2848 Цикл — for (UINT i = 0; i < N; i++)
2849   Вызывает DefineExport(Exports[i])
```

<a id="sym-1910849"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2852 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_DXIL_LIBRARY_SUBOBJECT::Type() const
```

AST · строки 2852–2854

```
2853 Возвращает D3D12_STATE_SUBOBJECT_TYPE_DXIL_LIBRARY
```

<a id="sym-1910850"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2855 · function

```
CD3DX12_DXIL_LIBRARY_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 2855–2855

```
2855 Возвращает *m_pSubobject
```

<a id="sym-1910851"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::operator const D3D12_DXIL_LIBRARY_DESC&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2856 · function

```
CD3DX12_DXIL_LIBRARY_SUBOBJECT::operator const D3D12_DXIL_LIBRARY_DESC&() const
```

Границы Ctags · строки 2856–2856

```
2856 Возвращает m_Desc
```

<a id="sym-1910852"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2859 · function

```
void CD3DX12_DXIL_LIBRARY_SUBOBJECT::Init()
```

AST · строки 2859–2864

```
2860 Вызывает SUBOBJECT_HELPER_BASE::Init()
2861 Записывает в m_Desc значение {}
2862 Вызывает m_Strings.clear()
2863 Вызывает m_Exports.clear()
```

<a id="sym-1910853"></a>

## CD3DX12_DXIL_LIBRARY_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2865 · function

```
void * CD3DX12_DXIL_LIBRARY_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 2865–2865

```
2865 Возвращает &m_Desc
```

<a id="sym-1910854"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::CD3DX12_EXISTING_COLLECTION_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2875 · function

```
CD3DX12_EXISTING_COLLECTION_SUBOBJECT::CD3DX12_EXISTING_COLLECTION_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2875–2875

```
2875 Вызывает Init()
```

<a id="sym-1910855"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::CD3DX12_EXISTING_COLLECTION_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2876 · function

```
CD3DX12_EXISTING_COLLECTION_SUBOBJECT::CD3DX12_EXISTING_COLLECTION_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 2876–2880

```
2878 Вызывает Init()
2879 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910856"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::SetExistingCollection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2881 · function

```
void CD3DX12_EXISTING_COLLECTION_SUBOBJECT::SetExistingCollection(ID3D12StateObject * pExistingCollection)
```

AST · строки 2881–2884

```
2882 Записывает в m_Desc.pExistingCollection значение pExistingCollection
2883 Записывает в m_CollectionRef значение pExistingCollection
```

<a id="sym-1910857"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::DefineExport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2885 · function

```
void CD3DX12_EXISTING_COLLECTION_SUBOBJECT::DefineExport(LPCWSTR Name,LPCWSTR ExportToRename=nullptr,D3D12_EXPORT_FLAGS Flags=D3D12_EXPORT_FLAG_NONE)
```

AST · строки 2885–2895

```
2887 Объявляет — D3D12_EXPORT_DESC Export;
2888 Записывает в Export.Name значение m_Strings.LocalCopy(Name)
2889 Записывает в Export.ExportToRename значение m_Strings.LocalCopy(ExportToRename)
2890 Записывает в Export.Flags значение Flags
2891 Вызывает m_Exports.push_back(Export)
2892 Записывает в m_Desc.pExports значение &m_Exports[0]
2894 Записывает в m_Desc.NumExports значение static_cast<UINT>(m_Exports.size())
```

<a id="sym-1910858"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::DefineExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2896 · function

```
void CD3DX12_EXISTING_COLLECTION_SUBOBJECT::DefineExports(LPCWSTR (& Exports)[N])
```

AST · строки 2896–2900

```
2897 Цикл — for (UINT i = 0; i < N; i++)
2898   Вызывает DefineExport(Exports[i])
```

<a id="sym-1910859"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::DefineExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2901 · function

```
void CD3DX12_EXISTING_COLLECTION_SUBOBJECT::DefineExports(LPCWSTR * Exports,UINT N)
```

AST · строки 2901–2905

```
2902 Цикл — for (UINT i = 0; i < N; i++)
2903   Вызывает DefineExport(Exports[i])
```

<a id="sym-1910860"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2906 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_EXISTING_COLLECTION_SUBOBJECT::Type() const
```

AST · строки 2906–2908

```
2907 Возвращает D3D12_STATE_SUBOBJECT_TYPE_EXISTING_COLLECTION
```

<a id="sym-1910861"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2909 · function

```
CD3DX12_EXISTING_COLLECTION_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 2909–2909

```
2909 Возвращает *m_pSubobject
```

<a id="sym-1910862"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::operator const D3D12_EXISTING_COLLECTION_DESC&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2910 · function

```
CD3DX12_EXISTING_COLLECTION_SUBOBJECT::operator const D3D12_EXISTING_COLLECTION_DESC&() const
```

Границы Ctags · строки 2910–2910

```
2910 Возвращает m_Desc
```

<a id="sym-1910863"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2913 · function

```
void CD3DX12_EXISTING_COLLECTION_SUBOBJECT::Init()
```

AST · строки 2913–2919

```
2914 Вызывает SUBOBJECT_HELPER_BASE::Init()
2915 Записывает в m_Desc значение {}
2916 Записывает в m_CollectionRef значение nullptr
2917 Вызывает m_Strings.clear()
2918 Вызывает m_Exports.clear()
```

<a id="sym-1910864"></a>

## CD3DX12_EXISTING_COLLECTION_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2920 · function

```
void * CD3DX12_EXISTING_COLLECTION_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 2920–2920

```
2920 Возвращает &m_Desc
```

<a id="sym-1910865"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2931 · function

```
CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2931–2931

```
2931 Вызывает Init()
```

<a id="sym-1910866"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2932 · function

```
CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 2932–2936

```
2934 Вызывает Init()
2935 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910867"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::SetSubobjectToAssociate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2938 · function

```
void CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::SetSubobjectToAssociate(const D3D12_STATE_SUBOBJECT & SubobjectToAssociate)
```

AST · строки 2938–2940

```
2939 Записывает в m_Desc.pSubobjectToAssociate значение &SubobjectToAssociate
```

<a id="sym-1910868"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::AddExport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2941 · function

```
void CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::AddExport(LPCWSTR Export)
```

AST · строки 2941–2946

```
2942 Операция — m_Desc.NumExports++
2943 Вызывает m_Exports.push_back(m_Strings.LocalCopy(Export))
2944 Записывает в m_Desc.pExports значение &m_Exports[0]
```

<a id="sym-1910869"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::AddExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2947 · function

```
void CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::AddExports(LPCWSTR (& Exports)[N])
```

AST · строки 2947–2951

```
2948 Цикл — for (UINT i = 0; i < N; i++)
2949   Вызывает AddExport(Exports[i])
```

<a id="sym-1910870"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::AddExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2952 · function

```
void CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::AddExports(LPCWSTR * Exports,UINT N)
```

AST · строки 2952–2956

```
2953 Цикл — for (UINT i = 0; i < N; i++)
2954   Вызывает AddExport(Exports[i])
```

<a id="sym-1910871"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2957 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::Type() const
```

AST · строки 2957–2959

```
2958 Возвращает D3D12_STATE_SUBOBJECT_TYPE_SUBOBJECT_TO_EXPORTS_ASSOCIATION
```

<a id="sym-1910872"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2960 · function

```
CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 2960–2960

```
2960 Возвращает *m_pSubobject
```

<a id="sym-1910873"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::operator const D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2961 · function

```
CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::operator const D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION&() const
```

Границы Ctags · строки 2961–2963

```
2962 Возвращает m_Desc
```

<a id="sym-1910874"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2966 · function

```
void CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::Init()
```

AST · строки 2966–2971

```
2967 Вызывает SUBOBJECT_HELPER_BASE::Init()
2968 Записывает в m_Desc значение {}
2969 Вызывает m_Strings.clear()
2970 Вызывает m_Exports.clear()
```

<a id="sym-1910875"></a>

## CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2972 · function

```
void * CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 2972–2972

```
2972 Возвращает &m_Desc
```

<a id="sym-1910876"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2982 · function

```
CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2982–2982

```
2982 Вызывает Init()
```

<a id="sym-1910877"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2983 · function

```
CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 2983–2987

```
2985 Вызывает Init()
2986 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910878"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::SetSubobjectNameToAssociate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2988 · function

```
void CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::SetSubobjectNameToAssociate(LPCWSTR SubobjectToAssociate)
```

AST · строки 2988–2991

```
2989 Записывает в m_Desc.SubobjectToAssociate значение m_SubobjectName.LocalCopy(SubobjectToAssociate, true)
```

<a id="sym-1910879"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::AddExport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2992 · function

```
void CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::AddExport(LPCWSTR Export)
```

AST · строки 2992–2997

```
2993 Операция — m_Desc.NumExports++
2994 Вызывает m_Exports.push_back(m_Strings.LocalCopy(Export))
2995 Записывает в m_Desc.pExports значение &m_Exports[0]
```

<a id="sym-1910880"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::AddExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 2998 · function

```
void CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::AddExports(LPCWSTR (& Exports)[N])
```

AST · строки 2998–3002

```
2999 Цикл — for (UINT i = 0; i < N; i++)
3000   Вызывает AddExport(Exports[i])
```

<a id="sym-1910881"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::AddExports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3003 · function

```
void CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::AddExports(LPCWSTR * Exports,UINT N)
```

AST · строки 3003–3007

```
3004 Цикл — for (UINT i = 0; i < N; i++)
3005   Вызывает AddExport(Exports[i])
```

<a id="sym-1910882"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3008 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::Type() const
```

AST · строки 3008–3010

```
3009 Возвращает D3D12_STATE_SUBOBJECT_TYPE_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION
```

<a id="sym-1910883"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3011 · function

```
CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3011–3011

```
3011 Возвращает *m_pSubobject
```

<a id="sym-1910884"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::operator const D3D12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3012 · function

```
CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::operator const D3D12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION&() const
```

Границы Ctags · строки 3012–3014

```
3013 Возвращает m_Desc
```

<a id="sym-1910885"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3017 · function

```
void CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::Init()
```

AST · строки 3017–3023

```
3018 Вызывает SUBOBJECT_HELPER_BASE::Init()
3019 Записывает в m_Desc значение {}
3020 Вызывает m_Strings.clear()
3021 Вызывает m_SubobjectName.clear()
3022 Вызывает m_Exports.clear()
```

<a id="sym-1910886"></a>

## CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3024 · function

```
void * CD3DX12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 3024–3024

```
3024 Возвращает &m_Desc
```

<a id="sym-1910887"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::CD3DX12_HIT_GROUP_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3035 · function

```
CD3DX12_HIT_GROUP_SUBOBJECT::CD3DX12_HIT_GROUP_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3035–3035

```
3035 Вызывает Init()
```

<a id="sym-1910888"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::CD3DX12_HIT_GROUP_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3036 · function

```
CD3DX12_HIT_GROUP_SUBOBJECT::CD3DX12_HIT_GROUP_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 3036–3040

```
3038 Вызывает Init()
3039 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910889"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::SetHitGroupExport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3041 · function

```
void CD3DX12_HIT_GROUP_SUBOBJECT::SetHitGroupExport(LPCWSTR exportName)
```

AST · строки 3041–3043

```
3042 Записывает в m_Desc.HitGroupExport значение m_Strings[0].LocalCopy(exportName, true)
```

<a id="sym-1910890"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::SetHitGroupType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3044 · function

```
void CD3DX12_HIT_GROUP_SUBOBJECT::SetHitGroupType(D3D12_HIT_GROUP_TYPE Type)
```

Выполняет присваивание m_Desc.Type из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3044–3044

```
3044 Записывает в m_Desc.Type значение Type
```

<a id="sym-1910891"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::SetAnyHitShaderImport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3045 · function

```
void CD3DX12_HIT_GROUP_SUBOBJECT::SetAnyHitShaderImport(LPCWSTR importName)
```

AST · строки 3045–3047

```
3046 Записывает в m_Desc.AnyHitShaderImport значение m_Strings[1].LocalCopy(importName, true)
```

<a id="sym-1910892"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::SetClosestHitShaderImport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3048 · function

```
void CD3DX12_HIT_GROUP_SUBOBJECT::SetClosestHitShaderImport(LPCWSTR importName)
```

AST · строки 3048–3050

```
3049 Записывает в m_Desc.ClosestHitShaderImport значение m_Strings[2].LocalCopy(importName, true)
```

<a id="sym-1910893"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::SetIntersectionShaderImport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3051 · function

```
void CD3DX12_HIT_GROUP_SUBOBJECT::SetIntersectionShaderImport(LPCWSTR importName)
```

AST · строки 3051–3053

```
3052 Записывает в m_Desc.IntersectionShaderImport значение m_Strings[3].LocalCopy(importName, true)
```

<a id="sym-1910894"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3054 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_HIT_GROUP_SUBOBJECT::Type() const
```

AST · строки 3054–3056

```
3055 Возвращает D3D12_STATE_SUBOBJECT_TYPE_HIT_GROUP
```

<a id="sym-1910895"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3057 · function

```
CD3DX12_HIT_GROUP_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3057–3057

```
3057 Возвращает *m_pSubobject
```

<a id="sym-1910896"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::operator const D3D12_HIT_GROUP_DESC&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3058 · function

```
CD3DX12_HIT_GROUP_SUBOBJECT::operator const D3D12_HIT_GROUP_DESC&() const
```

Границы Ctags · строки 3058–3058

```
3058 Возвращает m_Desc
```

<a id="sym-1910897"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3061 · function

```
void CD3DX12_HIT_GROUP_SUBOBJECT::Init()
```

AST · строки 3061–3067

```
3062 Вызывает SUBOBJECT_HELPER_BASE::Init()
3063 Записывает в m_Desc значение {}
3064 Цикл — for (UINT i = 0; i < m_NumStrings; i++)
3065   Вызывает m_Strings[i].clear()
```

<a id="sym-1910898"></a>

## CD3DX12_HIT_GROUP_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3068 · function

```
void * CD3DX12_HIT_GROUP_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 3068–3068

```
3068 Возвращает &m_Desc
```

<a id="sym-1910899"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3079 · function

```
CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3079–3079

```
3079 Вызывает Init()
```

<a id="sym-1910900"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3080 · function

```
CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 3080–3084

```
3082 Вызывает Init()
3083 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910901"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Config

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3085 · function

```
void CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Config(UINT MaxPayloadSizeInBytes,UINT MaxAttributeSizeInBytes)
```

AST · строки 3085–3088

```
3086 Записывает в m_Desc.MaxPayloadSizeInBytes значение MaxPayloadSizeInBytes
3087 Записывает в m_Desc.MaxAttributeSizeInBytes значение MaxAttributeSizeInBytes
```

<a id="sym-1910902"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3089 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Type() const
```

AST · строки 3089–3091

```
3090 Возвращает D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_SHADER_CONFIG
```

<a id="sym-1910903"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3092 · function

```
CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3092–3092

```
3092 Возвращает *m_pSubobject
```

<a id="sym-1910904"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::operator const D3D12_RAYTRACING_SHADER_CONFIG&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3093 · function

```
CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::operator const D3D12_RAYTRACING_SHADER_CONFIG&() const
```

Границы Ctags · строки 3093–3093

```
3093 Возвращает m_Desc
```

<a id="sym-1910905"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3096 · function

```
void CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Init()
```

AST · строки 3096–3099

```
3097 Вызывает SUBOBJECT_HELPER_BASE::Init()
3098 Записывает в m_Desc значение {}
```

<a id="sym-1910906"></a>

## CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3100 · function

```
void * CD3DX12_RAYTRACING_SHADER_CONFIG_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 3100–3100

```
3100 Возвращает &m_Desc
```

<a id="sym-1910907"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3108 · function

```
CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3108–3108

```
3108 Вызывает Init()
```

<a id="sym-1910908"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3109 · function

```
CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 3109–3113

```
3111 Вызывает Init()
3112 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910909"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Config

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3114 · function

```
void CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Config(UINT MaxTraceRecursionDepth)
```

Выполняет присваивание m_Desc.MaxTraceRecursionDepth из MaxTraceRecursionDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3114–3116

```
3115 Записывает в m_Desc.MaxTraceRecursionDepth значение MaxTraceRecursionDepth
```

<a id="sym-1910910"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3117 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Type() const
```

AST · строки 3117–3119

```
3118 Возвращает D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_PIPELINE_CONFIG
```

<a id="sym-1910911"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3120 · function

```
CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3120–3120

```
3120 Возвращает *m_pSubobject
```

<a id="sym-1910912"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::operator const D3D12_RAYTRACING_PIPELINE_CONFIG&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3121 · function

```
CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::operator const D3D12_RAYTRACING_PIPELINE_CONFIG&() const
```

Границы Ctags · строки 3121–3121

```
3121 Возвращает m_Desc
```

<a id="sym-1910913"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3124 · function

```
void CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Init()
```

AST · строки 3124–3127

```
3125 Вызывает SUBOBJECT_HELPER_BASE::Init()
3126 Записывает в m_Desc значение {}
```

<a id="sym-1910914"></a>

## CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3128 · function

```
void * CD3DX12_RAYTRACING_PIPELINE_CONFIG_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 3128–3128

```
3128 Возвращает &m_Desc
```

<a id="sym-1910915"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3136 · function

```
CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3136–3136

```
3136 Вызывает Init()
```

<a id="sym-1910916"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3137 · function

```
CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 3137–3141

```
3139 Вызывает Init()
3140 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910917"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::SetRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3142 · function

```
void CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::SetRootSignature(ID3D12RootSignature * pRootSig)
```

Выполняет присваивание m_pRootSig из pRootSig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3142–3144

```
3143 Записывает в m_pRootSig значение pRootSig
```

<a id="sym-1910918"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3145 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::Type() const
```

AST · строки 3145–3147

```
3146 Возвращает D3D12_STATE_SUBOBJECT_TYPE_GLOBAL_ROOT_SIGNATURE
```

<a id="sym-1910919"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3148 · function

```
CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3148–3148

```
3148 Возвращает *m_pSubobject
```

<a id="sym-1910920"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::operator ID3D12RootSignature*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3149 · function

```
CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::operator ID3D12RootSignature*() const
```

Возвращает результат m_pRootSig.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3149–3149

```
3149 Возвращает m_pRootSig.Get()
```

<a id="sym-1910921"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3152 · function

```
void CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::Init()
```

AST · строки 3152–3155

```
3153 Вызывает SUBOBJECT_HELPER_BASE::Init()
3154 Записывает в m_pRootSig значение nullptr
```

<a id="sym-1910922"></a>

## CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3156 · function

```
void * CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT::Data()
```

Возвращает результат m_pRootSig.GetAddressOf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3156–3156

```
3156 Возвращает m_pRootSig.GetAddressOf()
```

<a id="sym-1910923"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3164 · function

```
CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3164–3164

```
3164 Вызывает Init()
```

<a id="sym-1910924"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3165 · function

```
CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 3165–3169

```
3167 Вызывает Init()
3168 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910925"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::SetRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3170 · function

```
void CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::SetRootSignature(ID3D12RootSignature * pRootSig)
```

Выполняет присваивание m_pRootSig из pRootSig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3170–3172

```
3171 Записывает в m_pRootSig значение pRootSig
```

<a id="sym-1910926"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3173 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::Type() const
```

AST · строки 3173–3175

```
3174 Возвращает D3D12_STATE_SUBOBJECT_TYPE_LOCAL_ROOT_SIGNATURE
```

<a id="sym-1910927"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3176 · function

```
CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3176–3176

```
3176 Возвращает *m_pSubobject
```

<a id="sym-1910928"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::operator ID3D12RootSignature*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3177 · function

```
CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::operator ID3D12RootSignature*() const
```

Возвращает результат m_pRootSig.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3177–3177

```
3177 Возвращает m_pRootSig.Get()
```

<a id="sym-1910929"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3180 · function

```
void CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::Init()
```

AST · строки 3180–3183

```
3181 Вызывает SUBOBJECT_HELPER_BASE::Init()
3182 Записывает в m_pRootSig значение nullptr
```

<a id="sym-1910930"></a>

## CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3184 · function

```
void * CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT::Data()
```

Возвращает результат m_pRootSig.GetAddressOf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3184–3184

```
3184 Возвращает m_pRootSig.GetAddressOf()
```

<a id="sym-1910931"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3192 · function

```
CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3192–3192

```
3192 Вызывает Init()
```

<a id="sym-1910932"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3193 · function

```
CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 3193–3197

```
3195 Вызывает Init()
3196 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910933"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::SetFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3198 · function

```
void CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::SetFlags(D3D12_STATE_OBJECT_FLAGS Flags)
```

Выполняет присваивание m_Desc.Flags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3198–3198

```
3198 Записывает в m_Desc.Flags значение Flags
```

<a id="sym-1910934"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3199 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::Type() const
```

AST · строки 3199–3201

```
3200 Возвращает D3D12_STATE_SUBOBJECT_TYPE_STATE_OBJECT_CONFIG
```

<a id="sym-1910935"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3202 · function

```
CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3202–3202

```
3202 Возвращает *m_pSubobject
```

<a id="sym-1910936"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::operator const D3D12_STATE_OBJECT_CONFIG&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3203 · function

```
CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::operator const D3D12_STATE_OBJECT_CONFIG&() const
```

Границы Ctags · строки 3203–3203

```
3203 Возвращает m_Desc
```

<a id="sym-1910937"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3206 · function

```
void CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::Init()
```

AST · строки 3206–3209

```
3207 Вызывает SUBOBJECT_HELPER_BASE::Init()
3208 Записывает в m_Desc значение {}
```

<a id="sym-1910938"></a>

## CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3210 · function

```
void * CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 3210–3210

```
3210 Возвращает &m_Desc
```

<a id="sym-1910939"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::CD3DX12_NODE_MASK_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3218 · function

```
CD3DX12_NODE_MASK_SUBOBJECT::CD3DX12_NODE_MASK_SUBOBJECT()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3218–3218

```
3218 Вызывает Init()
```

<a id="sym-1910940"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::CD3DX12_NODE_MASK_SUBOBJECT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3219 · function

```
CD3DX12_NODE_MASK_SUBOBJECT::CD3DX12_NODE_MASK_SUBOBJECT(CD3DX12_STATE_OBJECT_DESC & ContainingStateObject)
```

AST · строки 3219–3223

```
3221 Вызывает Init()
3222 Вызывает AddToStateObject(ContainingStateObject)
```

<a id="sym-1910941"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::SetNodeMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3224 · function

```
void CD3DX12_NODE_MASK_SUBOBJECT::SetNodeMask(UINT NodeMask)
```

Выполняет присваивание m_Desc.NodeMask из NodeMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3224–3224

```
3224 Записывает в m_Desc.NodeMask значение NodeMask
```

<a id="sym-1910942"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3225 · function

```
D3D12_STATE_SUBOBJECT_TYPE CD3DX12_NODE_MASK_SUBOBJECT::Type() const
```

AST · строки 3225–3227

```
3226 Возвращает D3D12_STATE_SUBOBJECT_TYPE_NODE_MASK
```

<a id="sym-1910943"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3228 · function

```
CD3DX12_NODE_MASK_SUBOBJECT::operator const D3D12_STATE_SUBOBJECT&() const
```

Границы Ctags · строки 3228–3228

```
3228 Возвращает *m_pSubobject
```

<a id="sym-1910944"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::operator const D3D12_NODE_MASK&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3229 · function

```
CD3DX12_NODE_MASK_SUBOBJECT::operator const D3D12_NODE_MASK&() const
```

Границы Ctags · строки 3229–3229

```
3229 Возвращает m_Desc
```

<a id="sym-1910945"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3232 · function

```
void CD3DX12_NODE_MASK_SUBOBJECT::Init()
```

AST · строки 3232–3235

```
3233 Вызывает SUBOBJECT_HELPER_BASE::Init()
3234 Записывает в m_Desc значение {}
```

<a id="sym-1910946"></a>

## CD3DX12_NODE_MASK_SUBOBJECT::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/d3dx12.h, строка 3236 · function

```
void * CD3DX12_NODE_MASK_SUBOBJECT::Data()
```

Применяет унарный оператор & к m_Desc и возвращает результат.

AST · строки 3236–3236

```
3236 Возвращает &m_Desc
```

<a id="sym-1910947"></a>

## raw_stream_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 24 · function

```
void raw_stream_ostream::write_impl(const char * Ptr,size_t Size)
```

AST · строки 24–27

```
25 Объявляет — ULONG cbWritten;
26 Вызывает IFT(m_pStream->Write(Ptr, Size, &cbWritten))
```

<a id="sym-1910948"></a>

## raw_stream_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 28 · function

```
uint64_t raw_stream_ostream::current_pos() const
```

Возвращает результат m_pStream->GetPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает m_pStream->GetPosition()
```

<a id="sym-1910949"></a>

## raw_stream_ostream::raw_stream_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 31 · function

```
raw_stream_ostream::raw_stream_ostream(hlsl::AbstractMemoryStream * pStream)
```

AST · строки 31–32

```
32 Инициализирует — : m_pStream(pStream)
32 Пустое тело функции.
```

<a id="sym-1910950"></a>

## raw_stream_ostream::~raw_stream_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 33 · function

```
raw_stream_ostream::~raw_stream_ostream()
```

Передаёт управление flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает flush()
```

<a id="sym-1910951"></a>

## __anon67a6bc6f0111::TranslateUtf8StringForOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 37 · function

```
HRESULT __anon67a6bc6f0111::TranslateUtf8StringForOutput(LPCSTR pStr,SIZE_T size,UINT32 codePage,IDxcBlobEncoding ** ppBlobEncoding)
```

AST с фрагментами · строки 37–49

```
39 Объявляет — CComPtr<IDxcBlobEncoding> pBlobEncoding;
40 Вызывает IFR(hlsl::DxcCreateBlobWithEncodingOnHeapCopy(pStr, size, DXC_CP_UTF8, &pBlobEncoding))
42 Если (codePage == DXC_CP_WIDE)
43   Объявляет — CComPtr<IDxcBlobWide> pBlobWide;
44   Вызывает IFT(hlsl::DxcGetBlobAsWide(pBlobEncoding, nullptr, &pBlobWide))
45   Записывает в pBlobEncoding значение pBlobWide
47 Записывает в *ppBlobEncoding значение pBlobEncoding.Detach()
48 Возвращает S_OK
```

<a id="sym-1910952"></a>

## __anon67a6bc6f0111::TranslateWideStringForOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 51 · function

```
HRESULT __anon67a6bc6f0111::TranslateWideStringForOutput(LPCWSTR pStr,SIZE_T size,UINT32 codePage,IDxcBlobEncoding ** ppBlobEncoding)
```

AST с фрагментами · строки 51–63

```
53 Объявляет — CComPtr<IDxcBlobEncoding> pBlobEncoding;
54 Вызывает IFR(hlsl::DxcCreateBlobWithEncodingOnHeapCopy(pStr, size, DXC_CP_WIDE, &pBlobEncoding))
56 Если (codePage == DXC_CP_UTF8)
57   Объявляет — CComPtr<IDxcBlobUtf8> pBlobUtf8;
58   Вызывает IFT(hlsl::DxcGetBlobAsUtf8(pBlobEncoding, nullptr, &pBlobUtf8))
59   Записывает в pBlobEncoding значение pBlobUtf8
61 Записывает в *ppBlobEncoding значение pBlobEncoding.Detach()
62 Возвращает S_OK
```

<a id="sym-1910953"></a>

## __anon67a6bc6f0111::TranslateStringBlobForOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 65 · function

```
HRESULT __anon67a6bc6f0111::TranslateStringBlobForOutput(IDxcBlob * pBlob,UINT32 codePage,IDxcBlobEncoding ** ppBlobEncoding)
```

AST · строки 65–83

```
67 Объявляет — CComPtr<IDxcBlobEncoding> pEncoding;
68 Вызывает IFR(pBlob->QueryInterface(&pEncoding))
69 Объявляет — BOOL known;
70 Объявляет — UINT32 inputCP;
71 Вызывает IFR(pEncoding->GetEncoding(&known, &inputCP))
72 Вызывает IFRBOOL(known, E_INVALIDARG)
73 Если (inputCP == DXC_CP_UTF8)
74   Возвращает TranslateUtf8StringForOutput((LPCSTR)pBlob->GetBufferPointer(), pBlob->GetBufferSize(), codePage, ppBlobEncoding)
77 Иначе
77   Если (inputCP == DXC_CP_WIDE)
78     Возвращает TranslateWideStringForOutput((LPCWSTR)pBlob->GetBufferPointer(), pBlob->GetBufferSize(), codePage, ppBlobEncoding)
82 Возвращает E_INVALIDARG
```

<a id="sym-1910954"></a>

## DxcGetOutputType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 94 · function

```
DxcOutputType DxcGetOutputType(DXC_OUT_KIND kind)
```

AST · строки 94–113

```
95 Выбор ветви — switch (kind)
96   Ветка DXC_OUT_OBJECT
97   Ветка DXC_OUT_PDB
98   Ветка DXC_OUT_SHADER_HASH
99   Ветка DXC_OUT_REFLECTION
100   Ветка DXC_OUT_ROOT_SIGNATURE
101     Возвращает DxcOutputType_Blob
102   Ветка DXC_OUT_ERRORS
103   Ветка DXC_OUT_DISASSEMBLY
104   Ветка DXC_OUT_HLSL
105   Ветка DXC_OUT_TEXT
106   Ветка DXC_OUT_REMARKS
107   Ветка DXC_OUT_TIME_REPORT
108   Ветка DXC_OUT_TIME_TRACE
109     Возвращает DxcOutputType_Text
110   Ветка default
111     Возвращает DxcOutputType_None
```

<a id="sym-1910955"></a>

## DxcOutputObject::SetObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 129 · function

```
HRESULT DxcOutputObject::SetObject(IUnknown * pUnknown,UINT32 codePage=DXC_CP_UTF8)
```

AST · строки 129–147

```
130 Вызывает DXASSERT_NOMSG(!object)
131 Если (!pUnknown)
132   Возвращает S_OK
133 Если (codePage && DxcGetOutputType(kind) == DxcOutputType_Text)
134   Объявляет — CComPtr<IDxcBlob> pBlob;
135   Вызывает IFR(pUnknown->QueryInterface(&pBlob))
136   Объявляет — CComPtr<IDxcBlobEncoding> pEncoding;
138   Если (FAILED(TranslateStringBlobForOutput(pBlob, codePage, &pEncoding)))
139     Вызывает IFR(TranslateUtf8StringForOutput((LPCSTR)pBlob->GetBufferPointer(), pBlob->GetBufferSize(), codePage, &pEncoding))
142   Записывает в object значение pEncoding
143 Иначе
144   Записывает в object значение pUnknown
146 Возвращает S_OK
```

<a id="sym-1910956"></a>

## DxcOutputObject::SetObjectData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 148 · function

```
HRESULT DxcOutputObject::SetObjectData(LPCVOID pData,SIZE_T size)
```

AST · строки 148–156

```
149 Вызывает DXASSERT_NOMSG(!object)
150 Если (!pData || !size)
151   Возвращает S_OK
152 Объявляет — IDxcBlob *pBlob;
153 Вызывает IFR(hlsl::DxcCreateBlobOnHeapCopy(pData, size, &pBlob))
154 Записывает в object значение pBlob
155 Возвращает S_OK
```

<a id="sym-1910957"></a>

## DxcOutputObject::SetString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 157 · function

```
HRESULT DxcOutputObject::SetString(UINT32 codePage,LPCWSTR pText,SIZE_T size=kAutoSize)
```

AST · строки 157–167

```
158 Вызывает DXASSERT_NOMSG(!object)
159 Если (!pText)
160   Возвращает S_OK
161 Если (size == kAutoSize)
162   Записывает в size значение wcslen(pText)
163 Объявляет — CComPtr<IDxcBlobEncoding> pBlobEncoding;
164 Вызывает IFR(TranslateWideStringForOutput(pText, size, codePage, &pBlobEncoding))
165 Записывает в object значение pBlobEncoding
166 Возвращает S_OK
```

<a id="sym-1910958"></a>

## DxcOutputObject::SetString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 168 · function

```
HRESULT DxcOutputObject::SetString(UINT32 codePage,LPCSTR pText,SIZE_T size=kAutoSize)
```

AST · строки 168–178

```
169 Вызывает DXASSERT_NOMSG(!object)
170 Если (!pText)
171   Возвращает S_OK
172 Если (size == kAutoSize)
173   Записывает в size значение strlen(pText)
174 Объявляет — CComPtr<IDxcBlobEncoding> pBlobEncoding;
175 Вызывает IFR(TranslateUtf8StringForOutput(pText, size, codePage, &pBlobEncoding))
176 Записывает в object значение pBlobEncoding
177 Возвращает S_OK
```

<a id="sym-1910959"></a>

## DxcOutputObject::SetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 179 · function

```
HRESULT DxcOutputObject::SetName(IDxcBlobWide * pName)
```

AST · строки 179–183

```
180 Вызывает DXASSERT_NOMSG(!name)
181 Записывает в name значение pName
182 Возвращает S_OK
```

<a id="sym-1910960"></a>

## DxcOutputObject::SetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 184 · function

```
HRESULT DxcOutputObject::SetName(LPCWSTR pName)
```

AST · строки 184–193

```
185 Вызывает DXASSERT_NOMSG(!name)
186 Если (!pName)
187   Возвращает S_OK
188 Объявляет — CComPtr<IDxcBlobEncoding> pBlobEncoding;
189 Вызывает IFR(hlsl::DxcCreateBlobWithEncodingOnHeapCopy( pName, (wcslen(pName) + 1) * sizeof(wchar_t), DXC_CP_WIDE, &pBlobEncoding))
192 Возвращает pBlobEncoding->QueryInterface(&name)
```

<a id="sym-1910961"></a>

## DxcOutputObject::SetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 194 · function

```
HRESULT DxcOutputObject::SetName(LPCSTR pName)
```

AST · строки 194–202

```
195 Вызывает DXASSERT_NOMSG(!name)
196 Если (!pName)
197   Возвращает S_OK
198 Объявляет — CComPtr<IDxcBlobEncoding> pBlobEncoding;
199 Вызывает IFR(TranslateUtf8StringForOutput(pName, strlen(pName) + 1, DXC_CP_WIDE, &pBlobEncoding))
201 Возвращает pBlobEncoding->QueryInterface(&name)
```

<a id="sym-1910962"></a>

## DxcOutputObject::SetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 203 · function

```
HRESULT DxcOutputObject::SetName(llvm::StringRef Name)
```

AST · строки 203–211

```
204 Вызывает DXASSERT_NOMSG(!name)
205 Если (Name.empty())
206   Возвращает S_OK
207 Объявляет — CComPtr<IDxcBlobEncoding> pBlobEncoding;
208 Вызывает IFR(TranslateUtf8StringForOutput(Name.data(), Name.size(), DXC_CP_WIDE, &pBlobEncoding))
210 Возвращает pBlobEncoding->QueryInterface(&name)
```

<a id="sym-1910963"></a>

## DxcOutputObject::StringOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 218 · function

```
DxcOutputObject DxcOutputObject::StringOutput(DXC_OUT_KIND kind,UINT32 codePage,DataTy pText,SIZE_T size,NameTy pName)
```

AST · строки 218–225

```
220 Объявляет — DxcOutputObject output;
221 Записывает в output.kind значение kind
222 Вызывает IFT(output.SetString(codePage, pText, size))
223 Вызывает IFT(output.SetName(pName))
224 Возвращает output
```

<a id="sym-1910964"></a>

## DxcOutputObject::StringOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 227 · function

```
DxcOutputObject DxcOutputObject::StringOutput(DXC_OUT_KIND kind,UINT32 codePage,DataTy pText,NameTy pName)
```

Возвращает результат StringOutput с аргументами kind, codePage, pText, kAutoSize, pName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает StringOutput(kind, codePage, pText, kAutoSize, pName)
```

<a id="sym-1910965"></a>

## DxcOutputObject::DataOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 232 · function

```
DxcOutputObject DxcOutputObject::DataOutput(DXC_OUT_KIND kind,LPCVOID pData,SIZE_T size,NameTy pName)
```

AST · строки 232–239

```
234 Объявляет — DxcOutputObject output;
235 Записывает в output.kind значение kind
236 Вызывает IFT(output.SetObjectData(pData, size))
237 Вызывает IFT(output.SetName(pName))
238 Возвращает output
```

<a id="sym-1910966"></a>

## DxcOutputObject::DataOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 241 · function

```
DxcOutputObject DxcOutputObject::DataOutput(DXC_OUT_KIND kind,IDxcBlob * pBlob,NameTy pName)
```

AST · строки 241–248

```
243 Объявляет — DxcOutputObject output;
244 Записывает в output.kind значение kind
245 Вызывает IFT(output.SetObject(pBlob))
246 Вызывает IFT(output.SetName(pName))
247 Возвращает output
```

<a id="sym-1910967"></a>

## DxcOutputObject::DataOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 249 · function

```
DxcOutputObject DxcOutputObject::DataOutput(DXC_OUT_KIND kind,IDxcBlob * pBlob)
```

Возвращает результат DataOutput с аргументами kind, pBlob, DxcOutNoName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает DataOutput(kind, pBlob, DxcOutNoName)
```

<a id="sym-1910968"></a>

## DxcOutputObject::DataOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 253 · function

```
DxcOutputObject DxcOutputObject::DataOutput(DXC_OUT_KIND kind,UINT32 codePage,IDxcBlob * pBlob,NameTy pName)
```

AST · строки 253–260

```
255 Объявляет — DxcOutputObject output;
256 Записывает в output.kind значение kind
257 Вызывает IFT(output.SetObject(pBlob, codePage))
258 Вызывает IFT(output.SetName(pName))
259 Возвращает output
```

<a id="sym-1910969"></a>

## DxcOutputObject::DataOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 261 · function

```
DxcOutputObject DxcOutputObject::DataOutput(DXC_OUT_KIND kind,UINT32 codePage,IDxcBlob * pBlob)
```

Возвращает результат DataOutput с аргументами kind, codePage, pBlob, DxcOutNoName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает DataOutput(kind, codePage, pBlob, DxcOutNoName)
```

<a id="sym-1910970"></a>

## DxcOutputObject::DataOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 265 · function

```
DxcOutputObject DxcOutputObject::DataOutput(DXC_OUT_KIND kind,UINT32 codePage,IUnknown * pBlob)
```

AST · строки 265–272

```
267 Объявляет — DxcOutputObject output;
268 Записывает в output.kind значение kind
269 Вызывает IFT(output.SetObject(pBlob, codePage))
270 Вызывает IFT(output.SetName(DxcOutNoName))
271 Возвращает output
```

<a id="sym-1910971"></a>

## DxcOutputObject::ErrorOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 275 · function

```
DxcOutputObject DxcOutputObject::ErrorOutput(UINT32 codePage,DataTy pText,SIZE_T size)
```

Возвращает результат StringOutput с аргументами DXC_OUT_ERRORS, codePage, pText, size, DxcOutNoName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает StringOutput(DXC_OUT_ERRORS, codePage, pText, size, DxcOutNoName)
```

<a id="sym-1910972"></a>

## DxcOutputObject::ErrorOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 280 · function

```
DxcOutputObject DxcOutputObject::ErrorOutput(UINT32 codePage,DataTy pText)
```

Возвращает результат StringOutput с аргументами DXC_OUT_ERRORS, codePage, pText, DxcOutNoName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–282

```
281 Возвращает StringOutput(DXC_OUT_ERRORS, codePage, pText, DxcOutNoName)
```

<a id="sym-1910973"></a>

## DxcOutputObject::ObjectOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 284 · function

```
DxcOutputObject DxcOutputObject::ObjectOutput(LPCVOID pData,SIZE_T size,NameTy pName)
```

Возвращает результат DataOutput с аргументами DXC_OUT_OBJECT, pData, size, pName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает DataOutput(DXC_OUT_OBJECT, pData, size, pName)
```

<a id="sym-1910974"></a>

## DxcOutputObject::ObjectOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 288 · function

```
DxcOutputObject DxcOutputObject::ObjectOutput(LPCVOID pData,SIZE_T size)
```

Возвращает результат DataOutput с аргументами DXC_OUT_OBJECT, pData, size, DxcOutNoName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–290

```
289 Возвращает DataOutput(DXC_OUT_OBJECT, pData, size, DxcOutNoName)
```

<a id="sym-1910975"></a>

## DxcExtraOutputs::DXC_MICROCOM_TM_REF_FIELDS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 300 · prototype

```
DxcExtraOutputs::DXC_MICROCOM_TM_REF_FIELDS()
```

[Одноимённые определения макроса](macros.md#macro-473)

<a id="sym-1910976"></a>

## DxcExtraOutputs::DXC_MICROCOM_TM_CTOR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 307 · function

```
DXC_MICROCOM_TM_ADDREF_RELEASE_IMPL () DxcExtraOutputs::DXC_MICROCOM_TM_CTOR(DxcExtraOutputs)
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 307–309

```
309 Вызывает Clear()
```

<a id="sym-1910977"></a>

## DxcExtraOutputs::QueryInterface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 311 · function

```
HRESULT STDMETHODCALLTYPE DxcExtraOutputs::QueryInterface(REFIID iid,void ** ppvObject)
```

AST · строки 311–314

```
313 Возвращает DoBasicQueryInterface<IDxcExtraOutputs>(this, iid, ppvObject)
```

<a id="sym-1910978"></a>

## DxcExtraOutputs::GetOutputCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 320 · function

```
UINT32 STDMETHODCALLTYPE DxcExtraOutputs::GetOutputCount()
```

AST · строки 320–320

```
320 Возвращает m_uCount
```

<a id="sym-1910979"></a>

## DxcExtraOutputs::GetOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 322 · function

```
HRESULT STDMETHODCALLTYPE DxcExtraOutputs::GetOutput(UINT32 uIndex,REFIID iid,void ** ppvObject,IDxcBlobWide ** ppOutputType,IDxcBlobWide ** ppOutputName)
```

AST · строки 322–349

```
326 Если (uIndex >= m_uCount)
327   Возвращает E_INVALIDARG
329 Объявляет — DxcExtraOutputObject *pObject = &m_Objects[uIndex];
331 Если (ppOutputType)
332   Записывает в *ppOutputType значение nullptr
333   Вызывает IFR(pObject->pType.CopyTo(ppOutputType))
336 Если (ppOutputName)
337   Записывает в *ppOutputName значение nullptr
338   Вызывает IFR(pObject->pName.CopyTo(ppOutputName))
341 Если (ppvObject)
342   Записывает в *ppvObject значение nullptr
343   Если (pObject->pObject)
344     Вызывает IFR(pObject->pObject->QueryInterface(iid, ppvObject))
348 Возвращает S_OK
```

<a id="sym-1910980"></a>

## DxcExtraOutputs::Clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 354 · function

```
void DxcExtraOutputs::Clear()
```

AST · строки 354–360

```
355 Записывает в m_uCount значение 0
356 Если (m_Objects)
357   Операция — delete[] m_Objects
358   Записывает в m_Objects значение nullptr
```

<a id="sym-1910981"></a>

## DxcExtraOutputs::SetOutputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 362 · function

```
void DxcExtraOutputs::SetOutputs(const llvm::ArrayRef<DxcExtraOutputObject> outputs)
```

AST · строки 362–371

```
363 Вызывает Clear()
365 Записывает в m_uCount значение outputs.size()
366 Если (m_uCount > 0)
367   Записывает в m_Objects значение new DxcExtraOutputObject[m_uCount]
368   Цикл — for (UINT32 i = 0; i < outputs.size(); i++)
369     Записывает в m_Objects[i] значение outputs[i]
```

<a id="sym-1910982"></a>

## DxcResult::DXC_MICROCOM_TM_REF_FIELDS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 376 · prototype

```
DxcResult::DXC_MICROCOM_TM_REF_FIELDS()
```

[Одноимённые определения макроса](macros.md#macro-473)

<a id="sym-1910983"></a>

## DxcResult::DXC_MICROCOM_TM_CTOR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 385 · function

```
DXC_MICROCOM_TM_ADDREF_RELEASE_IMPL () DxcResult::DXC_MICROCOM_TM_CTOR(DxcResult)
```

Границы Ctags · строки 385–391

```
389 Возвращает DoBasicQueryInterface<IDxcResult, IDxcOperationResult>(this, iid, ppvObject)
```

<a id="sym-1910984"></a>

## DxcResult::GetStatus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 397 · function

```
HRESULT STDMETHODCALLTYPE DxcResult::GetStatus(HRESULT * pStatus)
```

AST · строки 397–403

```
398 Если (pStatus == nullptr)
399   Возвращает E_INVALIDARG
401 Записывает в *pStatus значение m_status
402 Возвращает S_OK
```

<a id="sym-1910985"></a>

## DxcResult::GetResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 405 · function

```
HRESULT STDMETHODCALLTYPE DxcResult::GetResult(IDxcBlob ** ppResult)
```

AST · строки 405–413

```
406 Записывает в *ppResult значение nullptr
407 Если (m_resultType == DXC_OUT_NONE)
408   Возвращает S_OK
409 Объявляет — DxcOutputObject *pObject = Output(m_resultType);
410 Если (pObject && pObject->object)
411   Возвращает pObject->object->QueryInterface(ppResult)
412 Возвращает S_OK
```

<a id="sym-1910986"></a>

## DxcResult::GetErrorBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 416 · function

```
HRESULT STDMETHODCALLTYPE DxcResult::GetErrorBuffer(IDxcBlobEncoding ** ppErrors)
```

AST · строки 416–422

```
417 Записывает в *ppErrors значение nullptr
418 Объявляет — DxcOutputObject *pObject = Output(DXC_OUT_ERRORS);
419 Если (pObject && pObject->object)
420   Возвращает pObject->object->QueryInterface(ppErrors)
421 Возвращает S_OK
```

<a id="sym-1910987"></a>

## DxcResult::HasOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 428 · function

```
BOOL STDMETHODCALLTYPE DxcResult::HasOutput(DXC_OUT_KIND dxcOutKind)
```

AST · строки 428–432

```
429 Если (dxcOutKind <= DXC_OUT_NONE || (unsigned)dxcOutKind > kNumDxcOutputTypes)
430   Возвращает FALSE
431 Возвращает m_outputs[(unsigned)dxcOutKind - 1].kind != DXC_OUT_NONE
```

<a id="sym-1910988"></a>

## DxcResult::GetOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 433 · function

```
HRESULT STDMETHODCALLTYPE DxcResult::GetOutput(DXC_OUT_KIND dxcOutKind,REFIID iid,void ** ppvObject,IDxcBlobWide ** ppOutputName)
```

AST · строки 433–451

```
436 Если (ppvObject == nullptr)
437   Возвращает E_INVALIDARG
438 Если (dxcOutKind <= DXC_OUT_NONE || (unsigned)dxcOutKind > kNumDxcOutputTypes)
439   Возвращает E_INVALIDARG
440 Объявляет — DxcOutputObject &object = m_outputs[(unsigned)dxcOutKind - 1];
441 Если (object.kind == DXC_OUT_NONE)
442   Возвращает E_INVALIDARG
443 Записывает в *ppvObject значение nullptr
444 Если (ppOutputName)
445   Записывает в *ppOutputName значение nullptr
446 Вызывает IFR(object.object->QueryInterface(iid, ppvObject))
447 Если (ppOutputName && object.name)
448   Вызывает object.name.CopyTo(ppOutputName)
450 Возвращает S_OK
```

<a id="sym-1910989"></a>

## DxcResult::GetNumOutputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 453 · function

```
UINT32 DxcResult::GetNumOutputs()
```

AST · строки 453–460

```
454 Объявляет — UINT32 numOutputs = 0;
455 Цикл — for (unsigned i = 0; i < kNumDxcOutputTypes; ++i)
456   Если (m_outputs[i].kind != DXC_OUT_NONE)
457     Операция — numOutputs++
459 Возвращает numOutputs
```

<a id="sym-1910990"></a>

## DxcResult::GetOutputByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 461 · function

```
DXC_OUT_KIND DxcResult::GetOutputByIndex(UINT32 Index)
```

AST · строки 461–473

```
462 Если (!(Index < kNumDxcOutputTypes))
463   Возвращает DXC_OUT_NONE
464 Объявляет — UINT32 numOutputs = 0;
465 Объявляет — unsigned i = 0;
466 Цикл — for (; i < kNumDxcOutputTypes; ++i)
467   Если (Index == numOutputs)
468     Возвращает m_outputs[i].kind
469   Если (m_outputs[i].kind != DXC_OUT_NONE)
470     Операция — numOutputs++
472 Возвращает DXC_OUT_NONE
```

<a id="sym-1910991"></a>

## DxcResult::PrimaryOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 474 · function

```
DXC_OUT_KIND DxcResult::PrimaryOutput()
```

AST · строки 474–474

```
474 Возвращает m_resultType
```

<a id="sym-1910992"></a>

## DxcResult::SetEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 480 · function

```
HRESULT DxcResult::SetEncoding(UINT32 textEncoding)
```

AST · строки 480–486

```
481 Если (textEncoding != DXC_CP_ACP && textEncoding != DXC_CP_UTF8 && textEncoding != DXC_CP_WIDE)
483   Возвращает E_INVALIDARG
484 Записывает в m_textEncoding значение textEncoding
485 Возвращает S_OK
```

<a id="sym-1910993"></a>

## DxcResult::Output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 488 · function

```
DxcOutputObject * DxcResult::Output(DXC_OUT_KIND kind)
```

AST · строки 488–492

```
489 Если (kind <= DXC_OUT_NONE || (unsigned)kind > kNumDxcOutputTypes)
490   Возвращает nullptr
491 Возвращает &(m_outputs[(unsigned)kind - 1])
```

<a id="sym-1910994"></a>

## DxcResult::ClearOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 494 · function

```
HRESULT DxcResult::ClearOutput(DXC_OUT_KIND kind)
```

AST · строки 494–502

```
495 Если (kind <= DXC_OUT_NONE || (unsigned)kind > kNumDxcOutputTypes)
496   Возвращает E_INVALIDARG
497 Объявляет — DxcOutputObject &output = m_outputs[(unsigned)kind - 1];
498 Записывает в output.kind значение DXC_OUT_NONE
499 Вызывает output.object.Release()
500 Вызывает output.name.Release()
501 Возвращает S_OK
```

<a id="sym-1910995"></a>

## DxcResult::ClearAllOutputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 504 · function

```
void DxcResult::ClearAllOutputs()
```

AST · строки 504–507

```
505 Цикл — for (unsigned i = DXC_OUT_NONE + 1; i <= kNumDxcOutputTypes; i++)
506   Вызывает ClearOutput((DXC_OUT_KIND)(i))
```

<a id="sym-1910996"></a>

## DxcResult::SetStatusAndPrimaryResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 509 · function

```
HRESULT DxcResult::SetStatusAndPrimaryResult(HRESULT status,DXC_OUT_KIND resultType=DXC_OUT_NONE)
```

AST · строки 509–516

```
511 Если ((unsigned)resultType > kNumDxcOutputTypes)
512   Возвращает E_INVALIDARG
513 Записывает в m_status значение status
514 Записывает в m_resultType значение resultType
515 Возвращает S_OK
```

<a id="sym-1910997"></a>

## DxcResult::SetOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 519 · function

```
HRESULT DxcResult::SetOutput(const DxcOutputObject & output)
```

AST · строки 519–531

```
520 Если (output.kind <= DXC_OUT_NONE || (unsigned)output.kind > kNumDxcOutputTypes)
522   Возвращает E_INVALIDARG
523 Если (!output.object)
524   Возвращает E_INVALIDARG
525 Объявляет — DxcOutputObject &internalOutput = m_outputs[(unsigned)output.kind - 1];
527 Если (internalOutput.kind != DXC_OUT_NONE)
528   Возвращает E_INVALIDARG
529 Записывает в internalOutput значение output
530 Возвращает S_OK
```

<a id="sym-1910998"></a>

## DxcResult::SetOutputObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 534 · function

```
HRESULT DxcResult::SetOutputObject(DXC_OUT_KIND kind,IUnknown * pObject)
```

AST · строки 534–543

```
535 Если (kind <= DXC_OUT_NONE || (unsigned)kind > kNumDxcOutputTypes)
536   Возвращает E_INVALIDARG
537 Объявляет — DxcOutputObject &output = m_outputs[(unsigned)kind - 1];
538 Если (!pObject)
539   Записывает в kind значение DXC_OUT_NONE
540 Записывает в output.kind значение kind
541 Вызывает output.SetObject(pObject, m_textEncoding)
542 Возвращает S_OK
```

<a id="sym-1910999"></a>

## DxcResult::SetOutputString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 546 · function

```
HRESULT DxcResult::SetOutputString(DXC_OUT_KIND kind,StringTy pString,size_t size=kAutoSize)
```

AST · строки 546–556

```
548 Если (kind <= DXC_OUT_NONE || (unsigned)kind > kNumDxcOutputTypes)
549   Возвращает E_INVALIDARG
550 Объявляет — DxcOutputObject &output = m_outputs[(unsigned)kind - 1];
551 Если (!pString)
552   Записывает в kind значение DXC_OUT_NONE
553 Записывает в output.kind значение kind
554 Вызывает output.SetString(m_textEncoding, pString, size)
555 Возвращает S_OK
```

<a id="sym-1911000"></a>

## DxcResult::SetOutputName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/Support/dxcapi.impl.h, строка 560 · function

```
HRESULT DxcResult::SetOutputName(DXC_OUT_KIND kind,NameTy Name)
```

AST · строки 560–565

```
561 Если (kind <= DXC_OUT_NONE || (unsigned)kind > kNumDxcOutputTypes)
562   Возвращает E_INVALIDARG
563 Вызывает Output(kind)->SetName(Name)
564 Возвращает S_OK
```

