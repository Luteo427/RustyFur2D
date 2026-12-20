# Записи 1927001–1928000

[По модулям](README.md) · [Предыдущий том](symbols-1927.md) · [Следующий том](symbols-1929.md)

<a id="sym-1927001"></a>

## llvm::Intrinsic::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 46 · prototype

```
std::string llvm::Intrinsic::getName(ID id,ArrayRef<Type * > Tys=None)
```

Комментарий исходника

```
Return the LLVM name for an intrinsic, such as "llvm.ppc.altivec.lvx".
```

<a id="sym-1927002"></a>

## llvm::Intrinsic::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 49 · prototype

```
FunctionType * llvm::Intrinsic::getType(LLVMContext & Context,ID id,ArrayRef<Type * > Tys=None)
```

Комментарий исходника

```
Return the function type for an intrinsic.
```

<a id="sym-1927003"></a>

## llvm::Intrinsic::isOverloaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 53 · prototype

```
bool llvm::Intrinsic::isOverloaded(ID id)
```

Комментарий исходника

```
Returns true if the intrinsic can be overloaded.
```

<a id="sym-1927004"></a>

## llvm::Intrinsic::isLeaf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 58 · prototype

```
bool llvm::Intrinsic::isLeaf(ID id)
```

Комментарий исходника

```
Returns true if the intrinsic is a leaf, i.e. it does not make any calls
itself.  Most intrinsics are leafs, the exceptions being the patchpoint
and statepoint intrinsics. These call (or invoke) their "target" argument.
```

<a id="sym-1927005"></a>

## llvm::Intrinsic::getAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 61 · prototype

```
AttributeSet llvm::Intrinsic::getAttributes(LLVMContext & C,ID id)
```

Комментарий исходника

```
Return the attributes for an intrinsic.
```

<a id="sym-1927006"></a>

## llvm::Intrinsic::getDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 70 · prototype

```
Function * llvm::Intrinsic::getDeclaration(Module * M,ID id,ArrayRef<Type * > Tys=None)
```

Комментарий исходника

```
Create or insert an LLVM Function declaration for an intrinsic, and return
it.

The Tys parameter is for intrinsics with overloaded types (e.g., those
using iAny, fAny, vAny, or iPTRAny).  For a declaration of an overloaded
intrinsic, Tys must provide exactly one type for each overloaded type in
the intrinsic.
```

<a id="sym-1927007"></a>

## llvm::Intrinsic::getIntrinsicForGCCBuiltin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 73 · prototype

```
ID llvm::Intrinsic::getIntrinsicForGCCBuiltin(const char * Prefix,const char * BuiltinName)
```

Комментарий исходника

```
Map a GCC builtin name to an intrinsic ID.
```

<a id="sym-1927008"></a>

## llvm::Intrinsic::getIntrinsicForMSBuiltin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 76 · prototype

```
ID llvm::Intrinsic::getIntrinsicForMSBuiltin(const char * Prefix,const char * BuiltinName)
```

Комментарий исходника

```
Map a MS builtin name to an intrinsic ID.
```

<a id="sym-1927009"></a>

## llvm::Intrinsic::IITDescriptor::getArgumentNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 104 · function

```
unsigned llvm::Intrinsic::IITDescriptor::getArgumentNumber() const
```

AST · строки 104–110

```
105 Вызывает assert(Kind == Argument || Kind == ExtendArgument || Kind == TruncArgument || Kind == HalfVecArgument || Kind == SameVecWidthArgument || Kind == PtrToArgument || Kind == VecOfPtrsToElt)
109 Возвращает Argument_Info >> 3
```

<a id="sym-1927010"></a>

## llvm::Intrinsic::IITDescriptor::getArgumentKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 111 · function

```
ArgKind llvm::Intrinsic::IITDescriptor::getArgumentKind() const
```

AST · строки 111–117

```
112 Вызывает assert(Kind == Argument || Kind == ExtendArgument || Kind == TruncArgument || Kind == HalfVecArgument || Kind == SameVecWidthArgument || Kind == PtrToArgument || Kind == VecOfPtrsToElt)
116 Возвращает (ArgKind)(Argument_Info & 7)
```

<a id="sym-1927011"></a>

## llvm::Intrinsic::IITDescriptor::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 119 · function

```
IITDescriptor llvm::Intrinsic::IITDescriptor::get(IITDescriptorKind K,unsigned Field)
```

AST · строки 119–122

```
120 Объявляет — IITDescriptor Result = { K, { Field } };
121 Возвращает Result
```

<a id="sym-1927012"></a>

## llvm::Intrinsic::getIntrinsicInfoTableEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Intrinsics.h, строка 127 · prototype

```
void llvm::Intrinsic::getIntrinsicInfoTableEntries(ID id,SmallVectorImpl<IITDescriptor> & T)
```

Комментарий исходника

```
Return the IIT table descriptor for the specified intrinsic into an array
of IITDescriptors.
```

<a id="sym-1927013"></a>

## llvm::LLVMContext::LLVMContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 44 · prototype

```
llvm::LLVMContext::LLVMContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927014"></a>

## llvm::LLVMContext::~LLVMContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 45 · prototype

```
llvm::LLVMContext::~LLVMContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927015"></a>

## llvm::LLVMContext::getMDKindID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 68 · prototype

```
unsigned llvm::LLVMContext::getMDKindID(StringRef Name) const
```

Комментарий исходника

```
getMDKindID - Return a unique non-zero ID for the specified metadata kind.
This ID is uniqued across modules in the current LLVMContext.
```

<a id="sym-1927016"></a>

## llvm::LLVMContext::findMDKindID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 72 · prototype

```
bool llvm::LLVMContext::findMDKindID(StringRef Name,unsigned * ID) const
```

Комментарий исходника

```
HLSL Change - Begin
Return a unique non-zero ID for the specified metadata kind if it exists.
```

<a id="sym-1927017"></a>

## llvm::LLVMContext::getMDKindNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 77 · prototype

```
void llvm::LLVMContext::getMDKindNames(SmallVectorImpl<StringRef> & Result) const
```

Комментарий исходника

```
getMDKindNames - Populate client supplied SmallVector with the name for
custom metadata IDs registered in this LLVMContext.
```

<a id="sym-1927018"></a>

## llvm::LLVMContext::setInlineAsmDiagnosticHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 99 · prototype

```
void llvm::LLVMContext::setInlineAsmDiagnosticHandler(InlineAsmDiagHandlerTy DiagHandler,void * DiagContext=nullptr)
```

Комментарий исходника

```
setInlineAsmDiagnosticHandler - This method sets a handler that is invoked
when problems with inline asm are detected by the backend.  The first
argument is a function pointer and the second is a context pointer that
gets passed into the DiagHandler.

LLVMContext doesn't take ownership or interpret either of these
pointers.
```

<a id="sym-1927019"></a>

## llvm::LLVMContext::getInlineAsmDiagnosticHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 104 · prototype

```
InlineAsmDiagHandlerTy llvm::LLVMContext::getInlineAsmDiagnosticHandler() const
```

Комментарий исходника

```
getInlineAsmDiagnosticHandler - Return the diagnostic handler set by
setInlineAsmDiagnosticHandler.
```

<a id="sym-1927020"></a>

## llvm::LLVMContext::getInlineAsmDiagnosticContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 108 · prototype

```
void * llvm::LLVMContext::getInlineAsmDiagnosticContext() const
```

Комментарий исходника

```
getInlineAsmDiagnosticContext - Return the diagnostic context set by
setInlineAsmDiagnosticHandler.
```

<a id="sym-1927021"></a>

## llvm::LLVMContext::setDiagnosticHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 118 · prototype

```
void llvm::LLVMContext::setDiagnosticHandler(DiagnosticHandlerTy DiagHandler,void * DiagContext=nullptr,bool RespectFilters=false)
```

Комментарий исходника

```
setDiagnosticHandler - This method sets a handler that is invoked
when the backend needs to report anything to the user.  The first
argument is a function pointer and the second is a context pointer that
gets passed into the DiagHandler.  The third argument should be set to
true if the handler only expects enabled diagnostics.

LLVMContext doesn't take ownership or interpret either of these
pointers.
```

<a id="sym-1927022"></a>

## llvm::LLVMContext::getDiagnosticHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 124 · prototype

```
DiagnosticHandlerTy llvm::LLVMContext::getDiagnosticHandler() const
```

Комментарий исходника

```
getDiagnosticHandler - Return the diagnostic handler set by
setDiagnosticHandler.
```

<a id="sym-1927023"></a>

## llvm::LLVMContext::getDiagnosticContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 128 · prototype

```
void * llvm::LLVMContext::getDiagnosticContext() const
```

Комментарий исходника

```
getDiagnosticContext - Return the diagnostic context set by
setDiagnosticContext.
```

<a id="sym-1927024"></a>

## llvm::LLVMContext::diagnose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 140 · prototype

```
void llvm::LLVMContext::diagnose(const DiagnosticInfo & DI)
```

Комментарий исходника

```
\brief Report a message to the currently installed diagnostic handler.

This function returns, in particular in the case of error reporting
(DI.Severity == \a DS_Error), so the caller should leave the compilation
process in a self-consistent state, even though the generated code
need not be correct.

The diagnostic message will be implicitly prefixed with a severity keyword
according to \p DI.getSeverity(), i.e., "error: " for \a DS_Error,
"warning: " for \a DS_Warning, and "note: " for \a DS_Note.
```

<a id="sym-1927025"></a>

## llvm::LLVMContext::setYieldCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 159 · prototype

```
void llvm::LLVMContext::setYieldCallback(YieldCallbackTy Callback,void * OpaqueHandle)
```

Комментарий исходника

```
\brief Registers a yield callback with the given context.

The yield callback function may be called by LLVM to transfer control back
to the client that invoked the LLVM compilation. This can be used to yield
control of the thread, or perform periodic work needed by the client.
There is no guaranteed frequency at which callbacks must occur; in fact,
the client is not guaranteed to ever receive this callback. It is at the
sole discretion of LLVM to do so and only if it can guarantee that
suspending the thread won't block any forward progress in other LLVM
contexts in the same process.

At a suspend point, the state of the current LLVM context is intentionally
undefined. No assumptions about it can or should be made. Only LLVM
context API calls that explicitly state that they can be used during a
yield callback are allowed to be used. Any other API calls into the
context are not supported until the yield callback function returns
control to LLVM. Other LLVM contexts are unaffected by this restriction.
```

<a id="sym-1927026"></a>

## llvm::LLVMContext::yield

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 166 · prototype

```
void llvm::LLVMContext::yield()
```

Комментарий исходника

```
\brief Calls the yield callback (if applicable).

This transfers control of the current thread back to the client, which may
suspend the current thread. Only call this method when LLVM doesn't hold
any global mutex or cannot block the execution in another LLVM context.
```

<a id="sym-1927027"></a>

## llvm::LLVMContext::emitError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 173 · prototype

```
void llvm::LLVMContext::emitError(unsigned LocCookie,const Twine & ErrorStr)
```

Комментарий исходника

```
emitError - Emit an error message to the currently installed error handler
with optional location information.  This function returns, so code should
be prepared to drop the erroneous construct on the floor and "not crash".
The generated code need not be correct.  The error message will be
implicitly prefixed with "error: " and should not end with a ".".
```

<a id="sym-1927028"></a>

## llvm::LLVMContext::emitError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 174 · prototype

```
void llvm::LLVMContext::emitError(const Instruction * I,const Twine & ErrorStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927029"></a>

## llvm::LLVMContext::emitError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 175 · prototype

```
void llvm::LLVMContext::emitError(const Twine & ErrorStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927030"></a>

## llvm::LLVMContext::emitWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 176 · prototype

```
void llvm::LLVMContext::emitWarning(const Twine & WarningStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927031"></a>

## llvm::LLVMContext::getOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 182 · function

```
ValT llvm::LLVMContext::getOption() const
```

AST · строки 182–184

```
183 Возвращает OptionRegistry::instance().template get<ValT, Base, Mem>()
```

<a id="sym-1927032"></a>

## llvm::LLVMContext::LLVMContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 187 · prototype

```
llvm::LLVMContext::LLVMContext(LLVMContext &)
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927033"></a>

## llvm::LLVMContext::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 188 · prototype

```
void llvm::LLVMContext::operator =(LLVMContext &)
```

Явное объявление · строки 188–188

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927034"></a>

## llvm::LLVMContext::addModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 192 · prototype

```
void llvm::LLVMContext::addModule(Module *)
```

Комментарий исходника

```
addModule - Register a module as being instantiated in this context.  If
the context is deleted, the module will be deleted as well.
```

<a id="sym-1927035"></a>

## llvm::LLVMContext::removeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 195 · prototype

```
void llvm::LLVMContext::removeModule(Module *)
```

Комментарий исходника

```
removeModule - Unregister a module from this context.
```

<a id="sym-1927036"></a>

## llvm::getGlobalContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 203 · prototype

```
LLVMContext & llvm::getGlobalContext()
```

Комментарий исходника

```
getGlobalContext - Returns a global context.  This is for LLVM clients that
only care about operating on a single thread.
```

<a id="sym-1927037"></a>

## llvm::DEFINE_SIMPLE_CONVERSION_FUNCTIONS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 206 · function

```
llvm::DEFINE_SIMPLE_CONVERSION_FUNCTIONS(LLVMContext,LLVMContextRef)
```

Границы Ctags · строки 206–212

```
211 Возвращает reinterpret_cast<LLVMContext**>(Tys)
```

<a id="sym-1927038"></a>

## llvm::wrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LLVMContext.h, строка 214 · function

```
LLVMContextRef * llvm::wrap(const LLVMContext ** Tys)
```

AST · строки 214–216

```
215 Возвращает reinterpret_cast<LLVMContextRef*>(const_cast<LLVMContext**>(Tys))
```

<a id="sym-1927039"></a>

## llvm::legacy::PassManagerBase::~PassManagerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 44 · prototype

```
llvm::legacy::PassManagerBase::~PassManagerBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927040"></a>

## llvm::legacy::PassManagerBase::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 51 · prototype

```
void llvm::legacy::PassManagerBase::add(Pass * P)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927041"></a>

## llvm::legacy::PassManager::PassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 60 · prototype

```
llvm::legacy::PassManager::PassManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927042"></a>

## llvm::legacy::PassManager::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 63 · prototype

```
void llvm::legacy::PassManager::add(Pass * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927043"></a>

## llvm::legacy::PassManager::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 67 · prototype

```
bool llvm::legacy::PassManager::run(Module & M)
```

Комментарий исходника

```
run - Execute all of the passes scheduled for execution.  Keep track of
whether any of the passes modifies the module, and if so, return true.
```

<a id="sym-1927044"></a>

## llvm::legacy::FunctionPassManager::FunctionPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 80 · prototype

```
llvm::legacy::FunctionPassManager::FunctionPassManager(Module * M)
```

Комментарий исходника

```
FunctionPassManager ctor - This initializes the pass manager.  It needs,
but does not take ownership of, the specified Module.
```

<a id="sym-1927045"></a>

## llvm::legacy::FunctionPassManager::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 83 · prototype

```
void llvm::legacy::FunctionPassManager::add(Pass * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927046"></a>

## llvm::legacy::FunctionPassManager::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 89 · prototype

```
bool llvm::legacy::FunctionPassManager::run(Function & F)
```

Комментарий исходника

```
run - Execute all of the passes scheduled for execution.  Keep
track of whether any of the passes modifies the function, and if
so, return true.
```

<a id="sym-1927047"></a>

## llvm::legacy::FunctionPassManager::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 93 · prototype

```
bool llvm::legacy::FunctionPassManager::doInitialization()
```

Комментарий исходника

```
doInitialization - Run all of the initializers for the function passes.
```

<a id="sym-1927048"></a>

## llvm::legacy::FunctionPassManager::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManager.h, строка 97 · prototype

```
bool llvm::legacy::FunctionPassManager::doFinalization()
```

Комментарий исходника

```
doFinalization - Run all of the finalizers for the function passes.
```

<a id="sym-1927049"></a>

## llvm::PassManagerPrettyStackEntry::PassManagerPrettyStackEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 123 · function

```
llvm::PassManagerPrettyStackEntry::PassManagerPrettyStackEntry(Pass * p)
```

AST · строки 123–124

```
124 Инициализирует — : P(p), V(nullptr), M(nullptr)
124 Пустое тело функции.
```

<a id="sym-1927050"></a>

## llvm::PassManagerPrettyStackEntry::PassManagerPrettyStackEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 125 · function

```
llvm::PassManagerPrettyStackEntry::PassManagerPrettyStackEntry(Pass * p,Value & v)
```

AST · строки 125–126

```
126 Инициализирует — : P(p), V(&v), M(nullptr)
126 Пустое тело функции.
```

<a id="sym-1927051"></a>

## llvm::PassManagerPrettyStackEntry::PassManagerPrettyStackEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 127 · function

```
llvm::PassManagerPrettyStackEntry::PassManagerPrettyStackEntry(Pass * p,Module & m)
```

AST · строки 127–128

```
128 Инициализирует — : P(p), V(nullptr), M(&m)
128 Пустое тело функции.
```

<a id="sym-1927052"></a>

## llvm::PassManagerPrettyStackEntry::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 131 · prototype

```
void llvm::PassManagerPrettyStackEntry::print(raw_ostream & OS) const
```

Комментарий исходника

```
print - Emit information about this stack frame to OS.
```

<a id="sym-1927053"></a>

## llvm::PMStack::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 148 · function

```
iterator llvm::PMStack::begin() const
```

Возвращает результат S.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает S.rbegin()
```

<a id="sym-1927054"></a>

## llvm::PMStack::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 149 · function

```
iterator llvm::PMStack::end() const
```

Возвращает результат S.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает S.rend()
```

<a id="sym-1927055"></a>

## llvm::PMStack::pop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 151 · prototype

```
void llvm::PMStack::pop()
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-1927056"></a>

## llvm::PMStack::top

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 152 · function

```
PMDataManager * llvm::PMStack::top() const
```

Возвращает результат S.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает S.back()
```

<a id="sym-1927057"></a>

## llvm::PMStack::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 153 · prototype

```
void llvm::PMStack::push(PMDataManager * PM)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1927058"></a>

## llvm::PMStack::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 154 · function

```
bool llvm::PMStack::empty() const
```

Возвращает результат S.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает S.empty()
```

<a id="sym-1927059"></a>

## llvm::PMStack::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 156 · prototype

```
void llvm::PMStack::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927060"></a>

## llvm::PMTopLevelManager::PMTopLevelManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 170 · prototype

```
llvm::PMTopLevelManager::PMTopLevelManager(PMDataManager * PMDM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927061"></a>

## llvm::PMTopLevelManager::getNumContainedManagers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 172 · function

```
unsigned llvm::PMTopLevelManager::getNumContainedManagers() const
```

AST · строки 172–174

```
173 Возвращает (unsigned)PassManagers.size()
```

<a id="sym-1927062"></a>

## llvm::PMTopLevelManager::initializeAllAnalysisInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 176 · prototype

```
void llvm::PMTopLevelManager::initializeAllAnalysisInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927063"></a>

## llvm::PMTopLevelManager::getAsPMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 179 · prototype

```
PMDataManager * llvm::PMTopLevelManager::getAsPMDataManager()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927064"></a>

## llvm::PMTopLevelManager::getTopLevelPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 180 · prototype

```
PassManagerType llvm::PMTopLevelManager::getTopLevelPassManagerType()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927065"></a>

## llvm::PMTopLevelManager::schedulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 191 · prototype

```
void llvm::PMTopLevelManager::schedulePass(Pass * P)
```

Комментарий исходника

```
Schedule pass P for execution. Make sure that passes required by
P are run before P is run. Update analysis info maintained by
the manager. Remove dead passes. This is a recursive function.
```

<a id="sym-1927066"></a>

## llvm::PMTopLevelManager::setLastUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 194 · prototype

```
void llvm::PMTopLevelManager::setLastUser(ArrayRef<Pass * > AnalysisPasses,Pass * P)
```

Комментарий исходника

```
Set pass P as the last user of the given analysis passes.
```

<a id="sym-1927067"></a>

## llvm::PMTopLevelManager::collectLastUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 197 · prototype

```
void llvm::PMTopLevelManager::collectLastUses(SmallVectorImpl<Pass * > & LastUses,Pass * P)
```

Комментарий исходника

```
Collect passes whose last user is P
```

<a id="sym-1927068"></a>

## llvm::PMTopLevelManager::findAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 202 · prototype

```
Pass * llvm::PMTopLevelManager::findAnalysisPass(AnalysisID AID)
```

Комментарий исходника

```
Find the pass that implements Analysis AID. Search immutable
passes and all pass managers. If desired pass is not found
then return NULL.
```

<a id="sym-1927069"></a>

## llvm::PMTopLevelManager::findAnalysisPassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 205 · prototype

```
const PassInfo * llvm::PMTopLevelManager::findAnalysisPassInfo(AnalysisID AID) const
```

Комментарий исходника

```
Retrieve the PassInfo for an analysis.
```

<a id="sym-1927070"></a>

## llvm::PMTopLevelManager::findAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 208 · prototype

```
AnalysisUsage * llvm::PMTopLevelManager::findAnalysisUsage(Pass * P)
```

Комментарий исходника

```
Find analysis usage information for the pass P.
```

<a id="sym-1927071"></a>

## llvm::PMTopLevelManager::~PMTopLevelManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 210 · prototype

```
llvm::PMTopLevelManager::~PMTopLevelManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927072"></a>

## llvm::PMTopLevelManager::addImmutablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 213 · function

```
void llvm::PMTopLevelManager::addImmutablePass(ImmutablePass * P)
```

AST · строки 213–216

```
214 Вызывает P->initializePass()
215 Вызывает ImmutablePasses.push_back(P)
```

<a id="sym-1927073"></a>

## llvm::PMTopLevelManager::getImmutablePasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 218 · function

```
SmallVectorImpl<ImmutablePass * > & llvm::PMTopLevelManager::getImmutablePasses()
```

Границы Ctags · строки 218–220

```
219 Возвращает ImmutablePasses
```

<a id="sym-1927074"></a>

## llvm::PMTopLevelManager::addPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 222 · function

```
void llvm::PMTopLevelManager::addPassManager(PMDataManager * Manager)
```

Передаёт управление PassManagers.push_back с аргументами Manager. Сам вызов записан как отдельная инструкция.

AST · строки 222–224

```
223 Вызывает PassManagers.push_back(Manager)
```

<a id="sym-1927075"></a>

## llvm::PMTopLevelManager::addIndirectPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 228 · function

```
void llvm::PMTopLevelManager::addIndirectPassManager(PMDataManager * Manager)
```

Передаёт управление IndirectPassManagers.push_back с аргументами Manager. Сам вызов записан как отдельная инструкция.

AST · строки 228–230

```
229 Вызывает IndirectPassManagers.push_back(Manager)
```

<a id="sym-1927076"></a>

## llvm::PMTopLevelManager::dumpPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 233 · prototype

```
void llvm::PMTopLevelManager::dumpPasses() const
```

Комментарий исходника

```
Print passes managed by this top level manager.
```

<a id="sym-1927077"></a>

## llvm::PMTopLevelManager::dumpArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 234 · prototype

```
void llvm::PMTopLevelManager::dumpArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927078"></a>

## llvm::PMDataManager::PMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 281 · function

```
llvm::PMDataManager::PMDataManager()
```

AST · строки 281–283

```
281 Инициализирует — : TPM(nullptr), Depth(0)
282 Вызывает initializeAnalysisInfo()
```

<a id="sym-1927079"></a>

## llvm::PMDataManager::~PMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 285 · prototype

```
llvm::PMDataManager::~PMDataManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927080"></a>

## llvm::PMDataManager::getAsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 287 · prototype

```
Pass * llvm::PMDataManager::getAsPass()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927081"></a>

## llvm::PMDataManager::recordAvailableAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 290 · prototype

```
void llvm::PMDataManager::recordAvailableAnalysis(Pass * P)
```

Комментарий исходника

```
Augment AvailableAnalysis by adding analysis made available by pass P.
```

<a id="sym-1927082"></a>

## llvm::PMDataManager::verifyPreservedAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 293 · prototype

```
void llvm::PMDataManager::verifyPreservedAnalysis(Pass * P)
```

Комментарий исходника

```
verifyPreservedAnalysis -- Verify analysis presreved by pass P.
```

<a id="sym-1927083"></a>

## llvm::PMDataManager::removeNotPreservedAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 296 · prototype

```
void llvm::PMDataManager::removeNotPreservedAnalysis(Pass * P)
```

Комментарий исходника

```
Remove Analysis that is not preserved by the pass
```

<a id="sym-1927084"></a>

## llvm::PMDataManager::removeDeadPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 299 · prototype

```
void llvm::PMDataManager::removeDeadPasses(Pass * P,StringRef Msg,enum PassDebuggingString)
```

Комментарий исходника

```
Remove dead passes used by P.
```

<a id="sym-1927085"></a>

## llvm::PMDataManager::freePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 303 · prototype

```
void llvm::PMDataManager::freePass(Pass * P,StringRef Msg,enum PassDebuggingString)
```

Комментарий исходника

```
Remove P.
```

<a id="sym-1927086"></a>

## llvm::PMDataManager::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 308 · prototype

```
void llvm::PMDataManager::add(Pass * P,bool ProcessAnalysis=true)
```

Комментарий исходника

```
Add pass P into the PassVector. Update
AvailableAnalysis appropriately if ProcessAnalysis is true.
```

<a id="sym-1927087"></a>

## llvm::PMDataManager::addLowerLevelRequiredPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 313 · prototype

```
void llvm::PMDataManager::addLowerLevelRequiredPass(Pass * P,Pass * RequiredPass)
```

Комментарий исходника

```
Add RequiredPass into list of lower level passes required by pass P.
RequiredPass is run on the fly by Pass Manager when P requests it
through getAnalysis interface.
```

<a id="sym-1927088"></a>

## llvm::PMDataManager::getOnTheFlyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 315 · prototype

```
Pass * llvm::PMDataManager::getOnTheFlyPass(Pass * P,AnalysisID PI,Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927089"></a>

## llvm::PMDataManager::initializeAnalysisInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 318 · function

```
void llvm::PMDataManager::initializeAnalysisInfo()
```

AST · строки 318–322

```
319 Вызывает AvailableAnalysis.clear()
320 Цикл — for (unsigned i = 0; i < PMT_Last; ++i)
321   Записывает в InheritedAnalysis[i] значение nullptr
```

<a id="sym-1927090"></a>

## llvm::PMDataManager::preserveHigherLevelAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 326 · prototype

```
bool llvm::PMDataManager::preserveHigherLevelAnalysis(Pass * P)
```

Комментарий исходника

```
Return true if P preserves high level analysis used by other
passes that are managed by this manager.
```

<a id="sym-1927091"></a>

## llvm::PMDataManager::collectRequiredAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 332 · prototype

```
void llvm::PMDataManager::collectRequiredAnalysis(SmallVectorImpl<Pass * > & RequiredPasses,SmallVectorImpl<AnalysisID> & ReqPassNotAvailable,Pass * P)
```

Комментарий исходника

```
Populate RequiredPasses with analysis pass that are required by
pass P and are available. Populate ReqPassNotAvailable with analysis
pass that are required by pass P but are not available.
```

<a id="sym-1927092"></a>

## llvm::PMDataManager::initializeAnalysisImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 340 · prototype

```
void llvm::PMDataManager::initializeAnalysisImpl(Pass * P)
```

Комментарий исходника

```
All Required analyses should be available to the pass as it runs!  Here
we fill in the AnalysisImpls member of the pass so that it can
successfully use the getAnalysis() method to retrieve the
implementations it needs.
```

<a id="sym-1927093"></a>

## llvm::PMDataManager::findAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 344 · prototype

```
Pass * llvm::PMDataManager::findAnalysisPass(AnalysisID AID,bool Direction)
```

Комментарий исходника

```
Find the pass that implements Analysis AID. If desired pass is not found
then return NULL.
```

<a id="sym-1927094"></a>

## llvm::PMDataManager::getTopLevelManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 347 · function

```
PMTopLevelManager * llvm::PMDataManager::getTopLevelManager()
```

AST · строки 347–347

```
347 Возвращает TPM
```

<a id="sym-1927095"></a>

## llvm::PMDataManager::setTopLevelManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 348 · function

```
void llvm::PMDataManager::setTopLevelManager(PMTopLevelManager * T)
```

Выполняет присваивание TPM из T. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 348–348

```
348 Записывает в TPM значение T
```

<a id="sym-1927096"></a>

## llvm::PMDataManager::getDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 350 · function

```
unsigned llvm::PMDataManager::getDepth() const
```

AST · строки 350–350

```
350 Возвращает Depth
```

<a id="sym-1927097"></a>

## llvm::PMDataManager::setDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 351 · function

```
void llvm::PMDataManager::setDepth(unsigned newDepth)
```

Выполняет присваивание Depth из newDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–351

```
351 Записывает в Depth значение newDepth
```

<a id="sym-1927098"></a>

## llvm::PMDataManager::dumpLastUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 354 · prototype

```
void llvm::PMDataManager::dumpLastUses(Pass * P,unsigned Offset) const
```

Комментарий исходника

```
Print routines used by debug-pass
```

<a id="sym-1927099"></a>

## llvm::PMDataManager::dumpPassArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 355 · prototype

```
void llvm::PMDataManager::dumpPassArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927100"></a>

## llvm::PMDataManager::dumpPassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 356 · prototype

```
void llvm::PMDataManager::dumpPassInfo(Pass * P,enum PassDebuggingString S1,enum PassDebuggingString S2,StringRef Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927101"></a>

## llvm::PMDataManager::dumpRequiredSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 358 · prototype

```
void llvm::PMDataManager::dumpRequiredSet(const Pass * P) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927102"></a>

## llvm::PMDataManager::dumpPreservedSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 359 · prototype

```
void llvm::PMDataManager::dumpPreservedSet(const Pass * P) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927103"></a>

## llvm::PMDataManager::getNumContainedPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 361 · function

```
unsigned llvm::PMDataManager::getNumContainedPasses() const
```

AST · строки 361–363

```
362 Возвращает (unsigned)PassVector.size()
```

<a id="sym-1927104"></a>

## llvm::PMDataManager::getPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 365 · function

```
PassManagerType llvm::PMDataManager::getPassManagerType() const
```

AST · строки 365–368

```
366 Вызывает assert ( 0 && "Invalid use of getPassManagerType")
367 Возвращает PMT_Unknown
```

<a id="sym-1927105"></a>

## llvm::PMDataManager::getAvailableAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 370 · function

```
DenseMap<AnalysisID,Pass * > * llvm::PMDataManager::getAvailableAnalysis()
```

Применяет унарный оператор & к AvailableAnalysis и возвращает результат.

AST · строки 370–372

```
371 Возвращает &AvailableAnalysis
```

<a id="sym-1927106"></a>

## llvm::PMDataManager::populateInheritedAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 375 · function

```
void llvm::PMDataManager::populateInheritedAnalysis(PMStack & PMS)
```

AST · строки 375–380

```
376 Объявляет — unsigned Index = 0;
377 Цикл — for (PMStack::iterator I = PMS.begin(), E = PMS.end(); I != E; ++I)
379   Записывает в InheritedAnalysis[Index++] значение (*I)->getAvailableAnalysis()
```

<a id="sym-1927107"></a>

## llvm::PMDataManager::isPassDebuggingExecutionsOrMore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 397 · prototype

```
bool llvm::PMDataManager::isPassDebuggingExecutionsOrMore() const
```

Комментарий исходника

```
isPassDebuggingExecutionsOrMore - Return true if -debug-pass=Executions
or higher is specified.
```

<a id="sym-1927108"></a>

## llvm::PMDataManager::dumpAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 400 · prototype

```
void llvm::PMDataManager::dumpAnalysisUsage(StringRef Msg,const Pass * P,const AnalysisUsage::VectorType & Set) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927109"></a>

## llvm::FPPassManager::FPPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 426 · function

```
llvm::FPPassManager::FPPassManager()
```

AST · строки 426–427

```
427 Инициализирует — : ModulePass(ID), PMDataManager()
427 Пустое тело функции.
```

<a id="sym-1927110"></a>

## llvm::FPPassManager::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 431 · prototype

```
bool llvm::FPPassManager::runOnFunction(Function & F)
```

Комментарий исходника

```
run - Execute all of the passes scheduled for execution.  Keep track of
whether any of the passes modifies the module, and if so, return true.
```

<a id="sym-1927111"></a>

## llvm::FPPassManager::runOnModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 432 · prototype

```
bool llvm::FPPassManager::runOnModule(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927112"></a>

## llvm::FPPassManager::cleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 435 · prototype

```
void llvm::FPPassManager::cleanup()
```

Комментарий исходника

```
cleanup - After running all passes, clean up pass manager cache.
```

<a id="sym-1927113"></a>

## llvm::FPPassManager::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 444 · prototype

```
bool llvm::FPPassManager::doInitialization(Module & M)
```

Комментарий исходника

```
doInitialization - Run all of the initializers for the function passes.
```

<a id="sym-1927114"></a>

## llvm::FPPassManager::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 453 · prototype

```
bool llvm::FPPassManager::doFinalization(Module & M)
```

Комментарий исходника

```
doFinalization - Run all of the finalizers for the function passes.
```

<a id="sym-1927115"></a>

## llvm::FPPassManager::getAsPMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 455 · function

```
PMDataManager * llvm::FPPassManager::getAsPMDataManager()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 455–455

```
455 Возвращает this
```

<a id="sym-1927116"></a>

## llvm::FPPassManager::getAsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 456 · function

```
Pass * llvm::FPPassManager::getAsPass()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 456–456

```
456 Возвращает this
```

<a id="sym-1927117"></a>

## llvm::FPPassManager::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 459 · function

```
void llvm::FPPassManager::getAnalysisUsage(AnalysisUsage & Info) const
```

Передаёт управление Info.setPreservesAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 459–461

```
460 Вызывает Info.setPreservesAll()
```

<a id="sym-1927118"></a>

## llvm::FPPassManager::dumpPassStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 464 · prototype

```
void llvm::FPPassManager::dumpPassStructure(unsigned Offset)
```

Комментарий исходника

```
Print passes managed by this manager
```

<a id="sym-1927119"></a>

## llvm::FPPassManager::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 466 · function

```
StringRef llvm::FPPassManager::getPassName() const
```

AST · строки 466–468

```
467 Возвращает "Function Pass Manager"
```

<a id="sym-1927120"></a>

## llvm::FPPassManager::getContainedPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 470 · function

```
FunctionPass * llvm::FPPassManager::getContainedPass(unsigned N)
```

AST · строки 470–474

```
471 Вызывает assert ( N < PassVector.size() && "Pass number out of range!")
472 Объявляет — FunctionPass *FP = static_cast<FunctionPass *>(PassVector[N]);
473 Возвращает FP
```

<a id="sym-1927121"></a>

## llvm::FPPassManager::getPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 476 · function

```
PassManagerType llvm::FPPassManager::getPassManagerType() const
```

AST · строки 476–478

```
477 Возвращает PMT_FunctionPassManager
```

<a id="sym-1927122"></a>

## llvm::getPassTimer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassManagers.h, строка 481 · prototype

```
Timer * llvm::getPassTimer(Pass *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927123"></a>

## llvm::PassNameParser::PassNameParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 45 · prototype

```
llvm::PassNameParser::PassNameParser(cl::Option & O)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927124"></a>

## llvm::PassNameParser::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 48 · function

```
void llvm::PassNameParser::initialize()
```

AST · строки 48–53

```
49 Вызывает cl::parser<const PassInfo*>::initialize()
52 Вызывает enumeratePasses()
```

<a id="sym-1927125"></a>

## llvm::PassNameParser::ignorablePassImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 58 · function

```
bool llvm::PassNameParser::ignorablePassImpl(const PassInfo * P) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1927126"></a>

## llvm::PassNameParser::ignorablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 60 · function

```
bool llvm::PassNameParser::ignorablePass(const PassInfo * P) const
```

AST · строки 60–65

```
63 Возвращает P->getPassArgument() == nullptr || *P->getPassArgument() == 0 || P->getNormalCtor() == nullptr || ignorablePassImpl(P)
```

<a id="sym-1927127"></a>

## llvm::PassNameParser::passRegistered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 69 · function

```
void llvm::PassNameParser::passRegistered(const PassInfo * P)
```

AST · строки 69–77

```
70 Если (ignorablePass(P))
70   Завершает вызов без значения
71 Если (findOption(P->getPassArgument()) != getNumOptions())
72   Операция — errs() << "Two passes with the same argument (-" << P->getPassArgument() << ") attempted to be registered!\n"
74   Вызывает llvm_unreachable(nullptr)
76 Вызывает addLiteralOption(P->getPassArgument(), P, P->getPassName().data())
```

<a id="sym-1927128"></a>

## llvm::PassNameParser::passEnumerate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 78 · function

```
void llvm::PassNameParser::passEnumerate(const PassInfo * P)
```

Передаёт управление passRegistered с аргументами P. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает passRegistered(P)
```

<a id="sym-1927129"></a>

## llvm::PassNameParser::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 82 · function

```
void llvm::PassNameParser::printOptionInfo(const cl::Option & O,size_t GlobalWidth) const
```

AST · строки 82–86

```
83 Объявляет — PassNameParser *PNP = const_cast<PassNameParser*>(this);
84 Вызывает array_pod_sort(PNP->Values.begin(), PNP->Values.end(), ValLessThan)
85 Вызывает cl::parser<const PassInfo*>::printOptionInfo(O, GlobalWidth)
```

<a id="sym-1927130"></a>

## llvm::PassNameParser::ValLessThan

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 92 · function

```
int __cdecl llvm::PassNameParser::ValLessThan(const PassNameParser::OptionInfo * VT1,const PassNameParser::OptionInfo * VT2)
```

Возвращает результат std::strcmp с аргументами VT1->Name, VT2->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает std::strcmp(VT1->Name, VT2->Name)
```

<a id="sym-1927131"></a>

## llvm::FilteredPassNameParser::ignorablePassImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 110 · function

```
bool llvm::FilteredPassNameParser::ignorablePassImpl(const PassInfo * P) const
```

AST · строки 110–112

```
111 Возвращает !filter(*P)
```

<a id="sym-1927132"></a>

## llvm::PassArgFilter::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/LegacyPassNameParser.h, строка 134 · function

```
bool llvm::PassArgFilter::operator ()(const PassInfo & P) const
```

AST · строки 134–136

```
135 Возвращает (std::strstr(Args, P.getPassArgument()))
```

<a id="sym-1927133"></a>

## llvm::MDBuilder::MDBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 36 · function

```
llvm::MDBuilder::MDBuilder(LLVMContext & context)
```

AST · строки 36–36

```
36 Инициализирует — : Context(context)
36 Пустое тело функции.
```

<a id="sym-1927134"></a>

## llvm::MDBuilder::createString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 39 · prototype

```
MDString * llvm::MDBuilder::createString(StringRef Str)
```

Комментарий исходника

```
\brief Return the given string as metadata.
```

<a id="sym-1927135"></a>

## llvm::MDBuilder::createConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 42 · prototype

```
ConstantAsMetadata * llvm::MDBuilder::createConstant(Constant * C)
```

Комментарий исходника

```
\brief Return the given constant as metadata.
```

<a id="sym-1927136"></a>

## llvm::MDBuilder::createFPMath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 51 · prototype

```
MDNode * llvm::MDBuilder::createFPMath(float Accuracy)
```

Комментарий исходника

```
\brief Return metadata with the given settings.  The special value 0.0
for the Accuracy parameter indicates the default (maximal precision)
setting.
```

<a id="sym-1927137"></a>

## llvm::MDBuilder::createBranchWeights

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 58 · prototype

```
MDNode * llvm::MDBuilder::createBranchWeights(uint32_t TrueWeight,uint32_t FalseWeight)
```

Комментарий исходника

```
\brief Return metadata containing two branch weights.
```

<a id="sym-1927138"></a>

## llvm::MDBuilder::createBranchWeights

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 61 · prototype

```
MDNode * llvm::MDBuilder::createBranchWeights(ArrayRef<uint32_t> Weights)
```

Комментарий исходника

```
\brief Return metadata containing a number of branch weights.
```

<a id="sym-1927139"></a>

## llvm::MDBuilder::createFunctionEntryCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 64 · prototype

```
MDNode * llvm::MDBuilder::createFunctionEntryCount(uint64_t Count)
```

Комментарий исходника

```
Return metadata containing the entry count for a function.
```

<a id="sym-1927140"></a>

## llvm::MDBuilder::createRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 71 · prototype

```
MDNode * llvm::MDBuilder::createRange(const APInt & Lo,const APInt & Hi)
```

Комментарий исходника

```
\brief Return metadata describing the range [Lo, Hi).
```

<a id="sym-1927141"></a>

## llvm::MDBuilder::createRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 74 · prototype

```
MDNode * llvm::MDBuilder::createRange(Constant * Lo,Constant * Hi)
```

Комментарий исходника

```
\brief Return metadata describing the range [Lo, Hi).
```

<a id="sym-1927142"></a>

## llvm::MDBuilder::createAnonymousAARoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 84 · prototype

```
MDNode * llvm::MDBuilder::createAnonymousAARoot(StringRef Name=StringRef (),MDNode * Extra=nullptr)
```

Комментарий исходника

```
\brief Return metadata appropriate for a AA root node (scope or TBAA).
Each returned node is distinct from all other metadata and will never
be identified (uniqued) with anything else.
```

<a id="sym-1927143"></a>

## llvm::MDBuilder::createAnonymousTBAARoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 91 · function

```
MDNode * llvm::MDBuilder::createAnonymousTBAARoot()
```

Возвращает результат createAnonymousAARoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает createAnonymousAARoot()
```

<a id="sym-1927144"></a>

## llvm::MDBuilder::createAnonymousAliasScopeDomain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 98 · function

```
MDNode * llvm::MDBuilder::createAnonymousAliasScopeDomain(StringRef Name=StringRef ())
```

Возвращает результат createAnonymousAARoot с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает createAnonymousAARoot(Name)
```

<a id="sym-1927145"></a>

## llvm::MDBuilder::createAnonymousAliasScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 105 · function

```
MDNode * llvm::MDBuilder::createAnonymousAliasScope(MDNode * Domain,StringRef Name=StringRef ())
```

Возвращает результат createAnonymousAARoot с аргументами Name, Domain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает createAnonymousAARoot(Name, Domain)
```

<a id="sym-1927146"></a>

## llvm::MDBuilder::createTBAARoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 113 · prototype

```
MDNode * llvm::MDBuilder::createTBAARoot(StringRef Name)
```

Комментарий исходника

```
\brief Return metadata appropriate for a TBAA root node with the given
name.  This may be identified (uniqued) with other roots with the same
name.
```

<a id="sym-1927147"></a>

## llvm::MDBuilder::createAliasScopeDomain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 118 · prototype

```
MDNode * llvm::MDBuilder::createAliasScopeDomain(StringRef Name)
```

Комментарий исходника

```
\brief Return metadata appropriate for an alias scope domain node with
the given name. This may be identified (uniqued) with other roots with
the same name.
```

<a id="sym-1927148"></a>

## llvm::MDBuilder::createAliasScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 123 · prototype

```
MDNode * llvm::MDBuilder::createAliasScope(StringRef Name,MDNode * Domain)
```

Комментарий исходника

```
\brief Return metadata appropriate for an alias scope node with
the given name. This may be identified (uniqued) with other scopes with
the same name and domain.
```

<a id="sym-1927149"></a>

## llvm::MDBuilder::createTBAANode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 127 · prototype

```
MDNode * llvm::MDBuilder::createTBAANode(StringRef Name,MDNode * Parent,bool isConstant=false)
```

Комментарий исходника

```
\brief Return metadata for a non-root TBAA node with the given name,
parent in the TBAA tree, and value for 'pointsToConstantMemory'.
```

<a id="sym-1927150"></a>

## llvm::MDBuilder::TBAAStructField::TBAAStructField

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 134 · function

```
llvm::MDBuilder::TBAAStructField::TBAAStructField(uint64_t Offset,uint64_t Size,MDNode * TBAA)
```

AST · строки 134–135

```
134 Инициализирует — : Offset(Offset), Size(Size), TBAA(TBAA)
135 Пустое тело функции.
```

<a id="sym-1927151"></a>

## llvm::MDBuilder::createTBAAStructNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 140 · prototype

```
MDNode * llvm::MDBuilder::createTBAAStructNode(ArrayRef<TBAAStructField> Fields)
```

Комментарий исходника

```
\brief Return metadata for a tbaa.struct node with the given
struct field descriptions.
```

<a id="sym-1927152"></a>

## llvm::MDBuilder::createTBAAStructTypeNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 145 · prototype

```
MDNode * llvm::MDBuilder::createTBAAStructTypeNode(StringRef Name,ArrayRef<std::pair<MDNode *,uint64_t>> Fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927153"></a>

## llvm::MDBuilder::createTBAAScalarTypeNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 150 · prototype

```
MDNode * llvm::MDBuilder::createTBAAScalarTypeNode(StringRef Name,MDNode * Parent,uint64_t Offset=0)
```

Комментарий исходника

```
\brief Return metadata for a TBAA scalar type node with the
given name, an offset and a parent in the TBAA type DAG.
```

<a id="sym-1927154"></a>

## llvm::MDBuilder::createTBAAStructTagNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MDBuilder.h, строка 155 · prototype

```
MDNode * llvm::MDBuilder::createTBAAStructTagNode(MDNode * BaseType,MDNode * AccessType,uint64_t Offset,bool IsConstant=false)
```

Комментарий исходника

```
\brief Return metadata for a TBAA tag node with the given
base type, access type and offset relative to the base type.
```

<a id="sym-1927155"></a>

## llvm::Mangler::Mangler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Mangler.h, строка 36 · function

```
llvm::Mangler::Mangler()
```

AST · строки 36–36

```
36 Инициализирует — : NextAnonGlobalID(1)
36 Пустое тело функции.
```

<a id="sym-1927156"></a>

## llvm::Mangler::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Mangler.h, строка 41 · prototype

```
void llvm::Mangler::getNameWithPrefix(raw_ostream & OS,const GlobalValue * GV,bool CannotUsePrivateLabel) const
```

Комментарий исходника

```
Print the appropriate prefix and the specified global variable's name.
If the global variable doesn't have a name, this fills in a unique name
for the global.
```

<a id="sym-1927157"></a>

## llvm::Mangler::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Mangler.h, строка 43 · prototype

```
void llvm::Mangler::getNameWithPrefix(SmallVectorImpl<char> & OutName,const GlobalValue * GV,bool CannotUsePrivateLabel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927158"></a>

## llvm::Mangler::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Mangler.h, строка 48 · prototype

```
void llvm::Mangler::getNameWithPrefix(raw_ostream & OS,const Twine & GVName,const DataLayout & DL)
```

Комментарий исходника

```
Print the appropriate prefix and the specified name as the global variable
name. GVName must not be empty.
```

<a id="sym-1927159"></a>

## llvm::Mangler::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Mangler.h, строка 50 · prototype

```
void llvm::Mangler::getNameWithPrefix(SmallVectorImpl<char> & OutName,const Twine & GVName,const DataLayout & DL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927160"></a>

## llvm::Metadata::Metadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 93 · function

```
llvm::Metadata::Metadata(unsigned ID,StorageType Storage)
```

AST · строки 93–95

```
94 Инициализирует — : SubclassID(ID), Storage(Storage), SubclassData16(0), SubclassData32(0)
94 Пустое тело функции.
```

<a id="sym-1927161"></a>

## llvm::Metadata::~Metadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 96 · prototype

```
llvm::Metadata::~Metadata()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1927162"></a>

## llvm::Metadata::handleChangedOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 102 · function

```
void llvm::Metadata::handleChangedOperand(void *,Metadata *)
```

Передаёт управление llvm_unreachable с аргументами "Unimplemented in Metadata subclass". Сам вызов записан как отдельная инструкция.

AST · строки 102–104

```
103 Вызывает llvm_unreachable("Unimplemented in Metadata subclass")
```

<a id="sym-1927163"></a>

## llvm::Metadata::getMetadataID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 107 · function

```
unsigned llvm::Metadata::getMetadataID() const
```

AST · строки 107–107

```
107 Возвращает SubclassID
```

<a id="sym-1927164"></a>

## llvm::Metadata::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 118 · prototype

```
void llvm::Metadata::dump() const
```

Комментарий исходника

```
\brief User-friendly dump.

If \c M is provided, metadata nodes will be numbered canonically;
otherwise, pointer addresses are substituted.

Note: this uses an explicit overload instead of default arguments so that
the nullptr version is easy to call from a debugger.

@{
```

<a id="sym-1927165"></a>

## llvm::Metadata::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 119 · prototype

```
void llvm::Metadata::dump(const Module * M) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927166"></a>

## llvm::Metadata::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 129 · prototype

```
void llvm::Metadata::print(raw_ostream & OS,const Module * M=nullptr) const
```

Комментарий исходника

```
\brief Print.

Prints definition of \c this.

If \c M is provided, metadata nodes will be numbered canonically;
otherwise, pointer addresses are substituted.
@{
```

<a id="sym-1927167"></a>

## llvm::Metadata::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 130 · prototype

```
void llvm::Metadata::print(raw_ostream & OS,ModuleSlotTracker & MST,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927168"></a>

## llvm::Metadata::printAsOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 141 · prototype

```
void llvm::Metadata::printAsOperand(raw_ostream & OS,const Module * M=nullptr) const
```

Комментарий исходника

```
\brief Print as operand.

Prints reference of \c this.

If \c M is provided, metadata nodes will be numbered canonically;
otherwise, pointer addresses are substituted.
@{
```

<a id="sym-1927169"></a>

## llvm::Metadata::printAsOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 142 · prototype

```
void llvm::Metadata::printAsOperand(raw_ostream & OS,ModuleSlotTracker & MST,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927170"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 160 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const Metadata & MD)
```

Границы Ctags · строки 160–163

```
161 Вызывает MD.print(OS)
162 Возвращает OS
```

<a id="sym-1927171"></a>

## llvm::MetadataAsValue::MetadataAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 178 · prototype

```
llvm::MetadataAsValue::MetadataAsValue(Type * Ty,Metadata * MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927172"></a>

## llvm::MetadataAsValue::dropUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 182 · function

```
void llvm::MetadataAsValue::dropUse()
```

Выполняет присваивание MD из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в MD значение nullptr
```

<a id="sym-1927173"></a>

## llvm::MetadataAsValue::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 185 · prototype

```
MetadataAsValue * llvm::MetadataAsValue::get(LLVMContext & Context,Metadata * MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927174"></a>

## llvm::MetadataAsValue::getIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 186 · prototype

```
MetadataAsValue * llvm::MetadataAsValue::getIfExists(LLVMContext & Context,Metadata * MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927175"></a>

## llvm::MetadataAsValue::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 187 · function

```
Metadata * llvm::MetadataAsValue::getMetadata() const
```

AST · строки 187–187

```
187 Возвращает MD
```

<a id="sym-1927176"></a>

## llvm::MetadataAsValue::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 189 · function

```
bool llvm::MetadataAsValue::classof(const Value * V)
```

AST · строки 189–191

```
190 Возвращает V->getValueID() == MetadataAsValueVal
```

<a id="sym-1927177"></a>

## llvm::MetadataAsValue::handleChangedMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 194 · prototype

```
void llvm::MetadataAsValue::handleChangedMetadata(Metadata * MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927178"></a>

## llvm::MetadataAsValue::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 195 · prototype

```
void llvm::MetadataAsValue::track()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927179"></a>

## llvm::MetadataAsValue::untrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 196 · prototype

```
void llvm::MetadataAsValue::untrack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927180"></a>

## llvm::ReplaceableMetadataImpl::ReplaceableMetadataImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 216 · function

```
llvm::ReplaceableMetadataImpl::ReplaceableMetadataImpl(LLVMContext & Context)
```

AST · строки 216–217

```
217 Инициализирует — : Context(Context), NextIndex(0)
217 Пустое тело функции.
```

<a id="sym-1927181"></a>

## llvm::ReplaceableMetadataImpl::~ReplaceableMetadataImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 218 · function

```
llvm::ReplaceableMetadataImpl::~ReplaceableMetadataImpl()
```

AST · строки 218–220

```
219 Вызывает assert(UseMap.empty() && "Cannot destroy in-use replaceable metadata")
```

<a id="sym-1927182"></a>

## llvm::ReplaceableMetadataImpl::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 222 · function

```
LLVMContext & llvm::ReplaceableMetadataImpl::getContext() const
```

Границы Ctags · строки 222–222

```
222 Возвращает Context
```

<a id="sym-1927183"></a>

## llvm::ReplaceableMetadataImpl::replaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 227 · prototype

```
void llvm::ReplaceableMetadataImpl::replaceAllUsesWith(Metadata * MD)
```

Комментарий исходника

```
\brief Replace all uses of this with MD.

Replace all uses of this with \c MD, which is allowed to be null.
```

<a id="sym-1927184"></a>

## llvm::ReplaceableMetadataImpl::resolveAllUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 234 · prototype

```
void llvm::ReplaceableMetadataImpl::resolveAllUses(bool ResolveUsers=true)
```

Комментарий исходника

```
\brief Resolve all uses of this.

Resolve all uses of this, turning off RAUW permanently.  If \c
ResolveUsers, call \a MDNode::resolve() on any users whose last operand
is resolved.
```

<a id="sym-1927185"></a>

## llvm::ReplaceableMetadataImpl::addRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 237 · prototype

```
void llvm::ReplaceableMetadataImpl::addRef(void * Ref,OwnerTy Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927186"></a>

## llvm::ReplaceableMetadataImpl::dropRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 238 · prototype

```
void llvm::ReplaceableMetadataImpl::dropRef(void * Ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927187"></a>

## llvm::ReplaceableMetadataImpl::moveRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 239 · prototype

```
void llvm::ReplaceableMetadataImpl::moveRef(void * Ref,void * New,const Metadata & MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927188"></a>

## llvm::ReplaceableMetadataImpl::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 241 · prototype

```
ReplaceableMetadataImpl * llvm::ReplaceableMetadataImpl::get(Metadata & MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927189"></a>

## llvm::ValueAsMetadata::dropUsers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 259 · function

```
void llvm::ValueAsMetadata::dropUsers()
```

Передаёт управление ReplaceableMetadataImpl::resolveAllUses с аргументами /* ResolveUsers */ false. Сам вызов записан как отдельная инструкция.

AST · строки 259–261

```
260 Вызывает ReplaceableMetadataImpl::resolveAllUses(/* ResolveUsers */ false)
```

<a id="sym-1927190"></a>

## llvm::ValueAsMetadata::ValueAsMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 264 · function

```
llvm::ValueAsMetadata::ValueAsMetadata(unsigned ID,Value * V)
```

AST · строки 264–267

```
265 Инициализирует — : Metadata(ID, Uniqued), ReplaceableMetadataImpl(V->getContext()), V(V)
266 Вызывает assert(V && "Expected valid value")
```

<a id="sym-1927191"></a>

## llvm::ValueAsMetadata::~ValueAsMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 268 · prototype

```
llvm::ValueAsMetadata::~ValueAsMetadata()
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1927192"></a>

## llvm::ValueAsMetadata::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 271 · prototype

```
ValueAsMetadata * llvm::ValueAsMetadata::get(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927193"></a>

## llvm::ValueAsMetadata::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 272 · function

```
ConstantAsMetadata * llvm::ValueAsMetadata::getConstant(Value * C)
```

AST · строки 272–274

```
273 Возвращает cast<ConstantAsMetadata>(get(C))
```

<a id="sym-1927194"></a>

## llvm::ValueAsMetadata::getLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 275 · function

```
LocalAsMetadata * llvm::ValueAsMetadata::getLocal(Value * Local)
```

AST · строки 275–277

```
276 Возвращает cast<LocalAsMetadata>(get(Local))
```

<a id="sym-1927195"></a>

## llvm::ValueAsMetadata::getIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 279 · prototype

```
ValueAsMetadata * llvm::ValueAsMetadata::getIfExists(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927196"></a>

## llvm::ValueAsMetadata::getConstantIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 280 · function

```
ConstantAsMetadata * llvm::ValueAsMetadata::getConstantIfExists(Value * C)
```

AST · строки 280–282

```
281 Возвращает cast_or_null<ConstantAsMetadata>(getIfExists(C))
```

<a id="sym-1927197"></a>

## llvm::ValueAsMetadata::getLocalIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 283 · function

```
LocalAsMetadata * llvm::ValueAsMetadata::getLocalIfExists(Value * Local)
```

AST · строки 283–285

```
284 Возвращает cast_or_null<LocalAsMetadata>(getIfExists(Local))
```

<a id="sym-1927198"></a>

## llvm::ValueAsMetadata::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 287 · function

```
Value * llvm::ValueAsMetadata::getValue() const
```

AST · строки 287–287

```
287 Возвращает V
```

<a id="sym-1927199"></a>

## llvm::ValueAsMetadata::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 288 · function

```
Type * llvm::ValueAsMetadata::getType() const
```

Возвращает результат V->getType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает V->getType()
```

<a id="sym-1927200"></a>

## llvm::ValueAsMetadata::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 289 · function

```
LLVMContext & llvm::ValueAsMetadata::getContext() const
```

Возвращает результат V->getContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 289–289

```
289 Возвращает V->getContext()
```

<a id="sym-1927201"></a>

## llvm::ValueAsMetadata::handleDeletion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 291 · prototype

```
void llvm::ValueAsMetadata::handleDeletion(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927202"></a>

## llvm::ValueAsMetadata::handleRAUW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 292 · prototype

```
void llvm::ValueAsMetadata::handleRAUW(Value * From,Value * To)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927203"></a>

## llvm::ValueAsMetadata::replaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 300 · function

```
void llvm::ValueAsMetadata::replaceAllUsesWith(Metadata * MD)
```

Передаёт управление ReplaceableMetadataImpl::replaceAllUsesWith с аргументами MD. Сам вызов записан как отдельная инструкция.

AST · строки 300–302

```
301 Вызывает ReplaceableMetadataImpl::replaceAllUsesWith(MD)
```

<a id="sym-1927204"></a>

## llvm::ValueAsMetadata::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 305 · function

```
bool llvm::ValueAsMetadata::classof(const Metadata * MD)
```

AST · строки 305–308

```
306 Возвращает MD->getMetadataID() == LocalAsMetadataKind || MD->getMetadataID() == ConstantAsMetadataKind
```

<a id="sym-1927205"></a>

## llvm::ConstantAsMetadata::ConstantAsMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 314 · function

```
llvm::ConstantAsMetadata::ConstantAsMetadata(Constant * C)
```

AST · строки 314–315

```
315 Инициализирует — : ValueAsMetadata(ConstantAsMetadataKind, C)
315 Пустое тело функции.
```

<a id="sym-1927206"></a>

## llvm::ConstantAsMetadata::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 318 · function

```
ConstantAsMetadata * llvm::ConstantAsMetadata::get(Constant * C)
```

Возвращает результат ValueAsMetadata::getConstant с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–320

```
319 Возвращает ValueAsMetadata::getConstant(C)
```

<a id="sym-1927207"></a>

## llvm::ConstantAsMetadata::getIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 321 · function

```
ConstantAsMetadata * llvm::ConstantAsMetadata::getIfExists(Constant * C)
```

Возвращает результат ValueAsMetadata::getConstantIfExists с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–323

```
322 Возвращает ValueAsMetadata::getConstantIfExists(C)
```

<a id="sym-1927208"></a>

## llvm::ConstantAsMetadata::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 325 · function

```
Constant * llvm::ConstantAsMetadata::getValue() const
```

AST · строки 325–327

```
326 Возвращает cast<Constant>(ValueAsMetadata::getValue())
```

<a id="sym-1927209"></a>

## llvm::ConstantAsMetadata::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 329 · function

```
bool llvm::ConstantAsMetadata::classof(const Metadata * MD)
```

AST · строки 329–331

```
330 Возвращает MD->getMetadataID() == ConstantAsMetadataKind
```

<a id="sym-1927210"></a>

## llvm::LocalAsMetadata::LocalAsMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 337 · function

```
llvm::LocalAsMetadata::LocalAsMetadata(Value * Local)
```

AST · строки 337–340

```
338 Инициализирует — : ValueAsMetadata(LocalAsMetadataKind, Local)
339 Вызывает assert(!isa<Constant>(Local) && "Expected local value")
```

<a id="sym-1927211"></a>

## llvm::LocalAsMetadata::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 343 · function

```
LocalAsMetadata * llvm::LocalAsMetadata::get(Value * Local)
```

Возвращает результат ValueAsMetadata::getLocal с аргументами Local. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–345

```
344 Возвращает ValueAsMetadata::getLocal(Local)
```

<a id="sym-1927212"></a>

## llvm::LocalAsMetadata::getIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 346 · function

```
LocalAsMetadata * llvm::LocalAsMetadata::getIfExists(Value * Local)
```

Возвращает результат ValueAsMetadata::getLocalIfExists с аргументами Local. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–348

```
347 Возвращает ValueAsMetadata::getLocalIfExists(Local)
```

<a id="sym-1927213"></a>

## llvm::LocalAsMetadata::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 350 · function

```
bool llvm::LocalAsMetadata::classof(const Metadata * MD)
```

AST · строки 350–352

```
351 Возвращает MD->getMetadataID() == LocalAsMetadataKind
```

<a id="sym-1927214"></a>

## llvm::mdconst::detail::make

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 406 · prototype

```
T & llvm::mdconst::detail::make()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927215"></a>

## llvm::mdconst::detail::HasDereference::hasDereference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 413 · prototype

```
Yes & llvm::mdconst::detail::HasDereference::hasDereference(SFINAE<sizeof (static_cast<V> (* make<U> ()))> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927216"></a>

## llvm::mdconst::detail::HasDereference::hasDereference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 414 · prototype

```
No & llvm::mdconst::detail::HasDereference::hasDereference(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927217"></a>

## llvm::mdconst::hasa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 435 · function

```
std::enable_if<detail::IsValidPointer<X,Y>::value,bool>::type llvm::mdconst::hasa(Y && MD)
```

AST · строки 435–440

```
436 Вызывает assert(MD && "Null pointer sent into hasa")
437 Если (auto *V = dyn_cast<ConstantAsMetadata>(MD))
438   Возвращает isa<X>(V->getValue())
439 Возвращает false
```

<a id="sym-1927218"></a>

## llvm::mdconst::hasa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 444 · function

```
std::enable_if<detail::IsValidReference<X,Y &>::value,bool>::type llvm::mdconst::hasa(Y & MD)
```

Возвращает результат hasa с аргументами &MD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–446

```
445 Возвращает hasa(&MD)
```

<a id="sym-1927219"></a>

## llvm::mdconst::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 453 · function

```
std::enable_if<detail::IsValidPointer<X,Y>::value,X * >::type llvm::mdconst::extract(Y && MD)
```

AST · строки 453–455

```
454 Возвращает cast<X>(cast<ConstantAsMetadata>(MD)->getValue())
```

<a id="sym-1927220"></a>

## llvm::mdconst::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 459 · function

```
std::enable_if<detail::IsValidReference<X,Y &>::value,X * >::type llvm::mdconst::extract(Y & MD)
```

Возвращает результат extract с аргументами &MD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–461

```
460 Возвращает extract(&MD)
```

<a id="sym-1927221"></a>

## llvm::mdconst::extract_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 469 · function

```
std::enable_if<detail::IsValidPointer<X,Y>::value,X * >::type llvm::mdconst::extract_or_null(Y && MD)
```

AST · строки 469–473

```
470 Если (auto *V = cast_or_null<ConstantAsMetadata>(MD))
471   Возвращает cast<X>(V->getValue())
472 Возвращает nullptr
```

<a id="sym-1927222"></a>

## llvm::mdconst::dyn_extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 482 · function

```
std::enable_if<detail::IsValidPointer<X,Y>::value,X * >::type llvm::mdconst::dyn_extract(Y && MD)
```

AST · строки 482–486

```
483 Если (auto *V = dyn_cast<ConstantAsMetadata>(MD))
484   Возвращает dyn_cast<X>(V->getValue())
485 Возвращает nullptr
```

<a id="sym-1927223"></a>

## llvm::mdconst::dyn_extract_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 495 · function

```
std::enable_if<detail::IsValidPointer<X,Y>::value,X * >::type llvm::mdconst::dyn_extract_or_null(Y && MD)
```

AST · строки 495–499

```
496 Если (auto *V = dyn_cast_or_null<ConstantAsMetadata>(MD))
497   Возвращает dyn_cast<X>(V->getValue())
498 Возвращает nullptr
```

<a id="sym-1927224"></a>

## llvm::MDString::MDString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 511 · prototype

```
llvm::MDString::MDString(const MDString &)
```

Явное объявление · строки 511–511

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927225"></a>

## llvm::MDString::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 512 · prototype

```
MDString & llvm::MDString::operator =(MDString &&)
```

Явное объявление · строки 512–512

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927226"></a>

## llvm::MDString::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 513 · prototype

```
MDString & llvm::MDString::operator =(const MDString &)
```

Явное объявление · строки 513–513

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927227"></a>

## llvm::MDString::MDString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 516 · function

```
llvm::MDString::MDString()
```

AST · строки 516–516

```
516 Инициализирует — : Metadata(MDStringKind, Uniqued), Entry(nullptr)
516 Пустое тело функции.
```

<a id="sym-1927228"></a>

## llvm::MDString::MDString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 517 · function

```
llvm::MDString::MDString(MDString &&)
```

AST · строки 517–517

```
517 Инициализирует — : Metadata(MDStringKind, Uniqued)
517 Пустое тело функции.
```

<a id="sym-1927229"></a>

## llvm::MDString::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 520 · prototype

```
MDString * llvm::MDString::get(LLVMContext & Context,StringRef Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927230"></a>

## llvm::MDString::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 521 · function

```
MDString * llvm::MDString::get(LLVMContext & Context,const char * Str)
```

AST · строки 521–523

```
522 Возвращает get(Context, Str ? StringRef(Str) : StringRef())
```

<a id="sym-1927231"></a>

## llvm::MDString::getString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 525 · prototype

```
StringRef llvm::MDString::getString() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 532](symbols-1928.md#sym-1927233) · [строка 535](symbols-1928.md#sym-1927234) · [строка 537](symbols-1928.md#sym-1927235) · [строка 538](symbols-1928.md#sym-1927236)

<a id="sym-1927232"></a>

## llvm::MDString::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 527 · function

```
unsigned llvm::MDString::getLength() const
```

AST · строки 527–527

```
527 Возвращает (unsigned)getString().size()
```

<a id="sym-1927233"></a>

## llvm::MDString::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 532 · function

```
iterator llvm::MDString::begin() const
```

AST · строки 532–532

```
532 Возвращает getString().begin()
```

<a id="sym-1927234"></a>

## llvm::MDString::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 535 · function

```
iterator llvm::MDString::end() const
```

AST · строки 535–535

```
535 Возвращает getString().end()
```

<a id="sym-1927235"></a>

## llvm::MDString::bytes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 537 · function

```
const unsigned char * llvm::MDString::bytes_begin() const
```

AST · строки 537–537

```
537 Возвращает getString().bytes_begin()
```

<a id="sym-1927236"></a>

## llvm::MDString::bytes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 538 · function

```
const unsigned char * llvm::MDString::bytes_end() const
```

AST · строки 538–538

```
538 Возвращает getString().bytes_end()
```

<a id="sym-1927237"></a>

## llvm::MDString::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 541 · function

```
bool llvm::MDString::classof(const Metadata * MD)
```

AST · строки 541–543

```
542 Возвращает MD->getMetadataID() == MDStringKind
```

<a id="sym-1927238"></a>

## llvm::AAMDNodes::AAMDNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 549 · function

```
llvm::AAMDNodes::AAMDNodes(MDNode * T=nullptr,MDNode * S=nullptr,MDNode * N=nullptr)
```

AST · строки 549–551

```
551 Инициализирует — : TBAA(T), Scope(S), NoAlias(N)
551 Пустое тело функции.
```

<a id="sym-1927239"></a>

## llvm::AAMDNodes::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 553 · function

```
bool llvm::AAMDNodes::operator ==(const AAMDNodes & A) const
```

AST · строки 553–555

```
554 Возвращает TBAA == A.TBAA && Scope == A.Scope && NoAlias == A.NoAlias
```

<a id="sym-1927240"></a>

## llvm::AAMDNodes::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 557 · function

```
bool llvm::AAMDNodes::operator !=(const AAMDNodes & A) const
```

AST · строки 557–557

```
557 Возвращает !(*this == A)
```

<a id="sym-1927241"></a>

## llvm::AAMDNodes::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 559 · function

```
llvm::AAMDNodes::operator bool() const
```

Границы Ctags · строки 559–559

```
559 Возвращает TBAA || Scope || NoAlias
```

<a id="sym-1927242"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 574 · function

```
AAMDNodes llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 574–576

```
575 Возвращает AAMDNodes(DenseMapInfo<MDNode *>::getEmptyKey(), 0, 0)
```

<a id="sym-1927243"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 577 · function

```
AAMDNodes llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 577–579

```
578 Возвращает AAMDNodes(DenseMapInfo<MDNode *>::getTombstoneKey(), 0, 0)
```

<a id="sym-1927244"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 580 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const AAMDNodes & Val)
```

AST · строки 580–584

```
581 Возвращает DenseMapInfo<MDNode *>::getHashValue(Val.TBAA) ^ DenseMapInfo<MDNode *>::getHashValue(Val.Scope) ^ DenseMapInfo<MDNode *>::getHashValue(Val.NoAlias)
```

<a id="sym-1927245"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 585 · function

```
bool llvm::DenseMapInfo::isEqual(const AAMDNodes & LHS,const AAMDNodes & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 585–587

```
586 Возвращает LHS == RHS
```

<a id="sym-1927246"></a>

## llvm::MDOperand::MDOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 598 · prototype

```
llvm::MDOperand::MDOperand(MDOperand &&)
```

Явное объявление · строки 598–598

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927247"></a>

## llvm::MDOperand::MDOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 599 · prototype

```
llvm::MDOperand::MDOperand(const MDOperand &)
```

Явное объявление · строки 599–599

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927248"></a>

## llvm::MDOperand::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 600 · prototype

```
MDOperand & llvm::MDOperand::operator =(MDOperand &&)
```

Явное объявление · строки 600–600

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927249"></a>

## llvm::MDOperand::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 601 · prototype

```
MDOperand & llvm::MDOperand::operator =(const MDOperand &)
```

Явное объявление · строки 601–601

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927250"></a>

## llvm::MDOperand::MDOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 606 · function

```
llvm::MDOperand::MDOperand()
```

AST · строки 606–606

```
606 Инициализирует — : MD(nullptr)
606 Пустое тело функции.
```

<a id="sym-1927251"></a>

## llvm::MDOperand::~MDOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 607 · function

```
llvm::MDOperand::~MDOperand()
```

Передаёт управление untrack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 607–607

```
607 Вызывает untrack()
```

<a id="sym-1927252"></a>

## llvm::MDOperand::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 609 · function

```
Metadata * llvm::MDOperand::get() const
```

AST · строки 609–609

```
609 Возвращает MD
```

<a id="sym-1927253"></a>

## llvm::MDOperand::operator Metadata*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 610 · function

```
llvm::MDOperand::operator Metadata*() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 610–610

```
610 Возвращает get()
```

<a id="sym-1927254"></a>

## llvm::MDOperand::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 611 · function

```
Metadata * llvm::MDOperand::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–611

```
611 Возвращает get()
```

<a id="sym-1927255"></a>

## llvm::MDOperand::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 612 · function

```
Metadata & llvm::MDOperand::operator *() const
```

Границы Ctags · строки 612–612

```
612 Возвращает *get()
```

<a id="sym-1927256"></a>

## llvm::MDOperand::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 614 · function

```
void llvm::MDOperand::reset()
```

AST · строки 614–617

```
615 Вызывает untrack()
616 Записывает в MD значение nullptr
```

<a id="sym-1927257"></a>

## llvm::MDOperand::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 618 · function

```
void llvm::MDOperand::reset(Metadata * MD,Metadata * Owner)
```

AST · строки 618–622

```
619 Вызывает untrack()
620 Записывает в this->MD значение MD
621 Вызывает track(Owner)
```

<a id="sym-1927258"></a>

## llvm::MDOperand::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 625 · function

```
void llvm::MDOperand::track(Metadata * Owner)
```

AST · строки 625–632

```
626 Если (MD)
627   Если (Owner)
628     Вызывает MetadataTracking::track(this, *MD, *Owner)
629   Иначе
630     Вызывает MetadataTracking::track(MD)
```

<a id="sym-1927259"></a>

## llvm::MDOperand::untrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 633 · function

```
void llvm::MDOperand::untrack()
```

AST · строки 633–637

```
634 Вызывает assert(static_cast<void *>(this) == &MD && "Expected same address")
635 Если (MD)
636   Вызывает MetadataTracking::untrack(MD)
```

<a id="sym-1927260"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 642 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(MDOperand & MD)
```

Возвращает результат MD.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–642

```
642 Возвращает MD.get()
```

<a id="sym-1927261"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 647 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const MDOperand & MD)
```

Возвращает результат MD.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–647

```
647 Возвращает MD.get()
```

<a id="sym-1927262"></a>

## llvm::ContextAndReplaceableUses::ContextAndReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 657 · prototype

```
llvm::ContextAndReplaceableUses::ContextAndReplaceableUses()
```

Явное объявление · строки 657–657

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927263"></a>

## llvm::ContextAndReplaceableUses::ContextAndReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 658 · prototype

```
llvm::ContextAndReplaceableUses::ContextAndReplaceableUses(ContextAndReplaceableUses &&)
```

Явное объявление · строки 658–658

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927264"></a>

## llvm::ContextAndReplaceableUses::ContextAndReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 659 · prototype

```
llvm::ContextAndReplaceableUses::ContextAndReplaceableUses(const ContextAndReplaceableUses &)
```

Явное объявление · строки 659–659

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927265"></a>

## llvm::ContextAndReplaceableUses::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 660 · prototype

```
ContextAndReplaceableUses & llvm::ContextAndReplaceableUses::operator =(ContextAndReplaceableUses &&)
```

Явное объявление · строки 660–660

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927266"></a>

## llvm::ContextAndReplaceableUses::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 662 · prototype

```
ContextAndReplaceableUses & llvm::ContextAndReplaceableUses::operator =(const ContextAndReplaceableUses &)
```

Явное объявление · строки 662–662

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927267"></a>

## llvm::ContextAndReplaceableUses::ContextAndReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 665 · function

```
llvm::ContextAndReplaceableUses::ContextAndReplaceableUses(LLVMContext & Context)
```

AST · строки 665–665

```
665 Инициализирует — : Ptr(&Context)
665 Пустое тело функции.
```

<a id="sym-1927268"></a>

## llvm::ContextAndReplaceableUses::ContextAndReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 666 · function

```
llvm::ContextAndReplaceableUses::ContextAndReplaceableUses(std::unique_ptr<ReplaceableMetadataImpl> ReplaceableUses)
```

AST · строки 666–670

```
668 Инициализирует — : Ptr(ReplaceableUses.release())
669 Вызывает assert(getReplaceableUses() && "Expected non-null replaceable uses")
```

<a id="sym-1927269"></a>

## llvm::ContextAndReplaceableUses::~ContextAndReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 671 · function

```
llvm::ContextAndReplaceableUses::~ContextAndReplaceableUses()
```

AST · строки 671–671

```
671 Операция — delete getReplaceableUses()
```

<a id="sym-1927270"></a>

## llvm::ContextAndReplaceableUses::operator LLVMContext&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 673 · function

```
llvm::ContextAndReplaceableUses::operator LLVMContext&()
```

Возвращает результат getContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 673–673

```
673 Возвращает getContext()
```

<a id="sym-1927271"></a>

## llvm::ContextAndReplaceableUses::hasReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 676 · function

```
bool llvm::ContextAndReplaceableUses::hasReplaceableUses() const
```

AST · строки 676–678

```
677 Возвращает Ptr.is<ReplaceableMetadataImpl *>()
```

<a id="sym-1927272"></a>

## llvm::ContextAndReplaceableUses::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 679 · function

```
LLVMContext & llvm::ContextAndReplaceableUses::getContext() const
```

Границы Ctags · строки 679–683

```
680 Если (hasReplaceableUses())
681   Возвращает getReplaceableUses()->getContext()
682 Возвращает *Ptr.get<LLVMContext *>()
```

<a id="sym-1927273"></a>

## llvm::ContextAndReplaceableUses::getReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 684 · function

```
ReplaceableMetadataImpl * llvm::ContextAndReplaceableUses::getReplaceableUses() const
```

AST · строки 684–688

```
685 Если (hasReplaceableUses())
686   Возвращает Ptr.get<ReplaceableMetadataImpl *>()
687 Возвращает nullptr
```

<a id="sym-1927274"></a>

## llvm::ContextAndReplaceableUses::makeReplaceable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 695 · function

```
void llvm::ContextAndReplaceableUses::makeReplaceable(std::unique_ptr<ReplaceableMetadataImpl> ReplaceableUses)
```

AST · строки 695–701

```
696 Вызывает assert(ReplaceableUses && "Expected non-null replaceable uses")
697 Вызывает assert(&ReplaceableUses->getContext() == &getContext() && "Expected same context")
699 Операция — delete getReplaceableUses()
700 Записывает в Ptr значение ReplaceableUses.release()
```

<a id="sym-1927275"></a>

## llvm::ContextAndReplaceableUses::takeReplaceableUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 706 · function

```
std::unique_ptr<ReplaceableMetadataImpl> llvm::ContextAndReplaceableUses::takeReplaceableUses()
```

AST · строки 706–712

```
707 Вызывает assert(hasReplaceableUses() && "Expected to own replaceable uses")
708 Объявляет — std::unique_ptr<ReplaceableMetadataImpl> ReplaceableUses( getReplaceableUses());
710 Записывает в Ptr значение &ReplaceableUses->getContext()
711 Возвращает ReplaceableUses
```

<a id="sym-1927276"></a>

## llvm::TempMDNodeDeleter::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 716 · prototype

```
void llvm::TempMDNodeDeleter::operator ()(MDNode * Node) const
```

[Разбор связанной реализации](symbols-1928.md#sym-1927359)

<a id="sym-1927277"></a>

## llvm::MDNode::MDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 744 · prototype

```
llvm::MDNode::MDNode(const MDNode &)
```

Явное объявление · строки 744–744

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927278"></a>

## llvm::MDNode::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 745 · prototype

```
void llvm::MDNode::operator =(const MDNode &)
```

Явное объявление · строки 745–745

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927279"></a>

## llvm::MDNode::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 746 · prototype

```
void * llvm::MDNode::operator new(size_t)
```

Явное объявление · строки 746–746

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927280"></a>

## llvm::MDNode::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 754 · prototype

```
void * llvm::MDNode::operator new(size_t Size,unsigned NumOps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927281"></a>

## llvm::MDNode::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 755 · prototype

```
void llvm::MDNode::operator delete(void * Mem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927282"></a>

## llvm::MDNode::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 758 · function

```
void llvm::MDNode::operator delete(void * Mem,unsigned)
```

AST · строки 758–761

```
760 Вызывает MDNode::operator delete(Mem)
```

<a id="sym-1927283"></a>

## llvm::MDNode::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 764 · function

```
void llvm::MDNode::operator delete(void *,unsigned,bool)
```

Передаёт управление llvm_unreachable с аргументами "Constructor throws?". Сам вызов записан как отдельная инструкция.

AST · строки 764–766

```
765 Вызывает llvm_unreachable("Constructor throws?")
```

<a id="sym-1927284"></a>

## llvm::MDNode::MDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 768 · prototype

```
llvm::MDNode::MDNode(LLVMContext & Context,unsigned ID,StorageType Storage,ArrayRef<Metadata * > Ops1,ArrayRef<Metadata * > Ops2=None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927285"></a>

## llvm::MDNode::~MDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 770 · prototype

```
llvm::MDNode::~MDNode()
```

Явное объявление · строки 770–770

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1927286"></a>

## llvm::MDNode::dropAllReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 772 · prototype

```
void llvm::MDNode::dropAllReferences()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927287"></a>

## llvm::MDNode::mutable_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 774 · function

```
MDOperand * llvm::MDNode::mutable_begin()
```

AST · строки 774–774

```
774 Возвращает mutable_end() - NumOperands
```

<a id="sym-1927288"></a>

## llvm::MDNode::mutable_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 775 · function

```
MDOperand * llvm::MDNode::mutable_end()
```

AST · строки 775–775

```
775 Возвращает reinterpret_cast<MDOperand *>(this)
```

<a id="sym-1927289"></a>

## llvm::MDNode::mutable_operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 778 · function

```
mutable_op_range llvm::MDNode::mutable_operands()
```

AST · строки 778–780

```
779 Возвращает mutable_op_range(mutable_begin(), mutable_end())
```

<a id="sym-1927290"></a>

## llvm::MDNode::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 783 · prototype

```
MDTuple * llvm::MDNode::get(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

[Разбор связанной реализации](symbols-1928.md#sym-1927355)

<a id="sym-1927291"></a>

## llvm::MDNode::getIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 784 · prototype

```
MDTuple * llvm::MDNode::getIfExists(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

[Разбор связанной реализации](symbols-1928.md#sym-1927356)

<a id="sym-1927292"></a>

## llvm::MDNode::getDistinct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 786 · prototype

```
MDTuple * llvm::MDNode::getDistinct(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

[Разбор связанной реализации](symbols-1928.md#sym-1927357)

<a id="sym-1927293"></a>

## llvm::MDNode::getTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 788 · prototype

```
TempMDTuple llvm::MDNode::getTemporary(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

[Разбор связанной реализации](symbols-1928.md#sym-1927358)

<a id="sym-1927294"></a>

## llvm::MDNode::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 792 · prototype

```
TempMDNode llvm::MDNode::clone() const
```

Комментарий исходника

```
\brief Create a (temporary) clone of this.
```

<a id="sym-1927295"></a>

## llvm::MDNode::deleteTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 798 · prototype

```
void llvm::MDNode::deleteTemporary(MDNode * N)
```

Комментарий исходника

```
\brief Deallocate a node created by getTemporary.

Calls \c replaceAllUsesWith(nullptr) before deleting, so any remaining
references will be reset.
```

<a id="sym-1927296"></a>

## llvm::MDNode::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 800 · function

```
LLVMContext & llvm::MDNode::getContext() const
```

Возвращает результат Context.getContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 800–800

```
800 Возвращает Context.getContext()
```

<a id="sym-1927297"></a>

## llvm::MDNode::replaceOperandWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 803 · prototype

```
void llvm::MDNode::replaceOperandWith(unsigned I,Metadata * New)
```

Комментарий исходника

```
\brief Replace a specific operand.
```

<a id="sym-1927298"></a>

## llvm::MDNode::isResolved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 816 · function

```
bool llvm::MDNode::isResolved() const
```

AST · строки 816–816

```
816 Возвращает !Context.hasReplaceableUses()
```

<a id="sym-1927299"></a>

## llvm::MDNode::isUniqued

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 818 · function

```
bool llvm::MDNode::isUniqued() const
```

Результат определяет оператор == для левого операнда Storage и правого операнда Uniqued.

AST · строки 818–818

```
818 Возвращает Storage == Uniqued
```

<a id="sym-1927300"></a>

## llvm::MDNode::isDistinct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 819 · function

```
bool llvm::MDNode::isDistinct() const
```

Результат определяет оператор == для левого операнда Storage и правого операнда Distinct.

AST · строки 819–819

```
819 Возвращает Storage == Distinct
```

<a id="sym-1927301"></a>

## llvm::MDNode::isTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 820 · function

```
bool llvm::MDNode::isTemporary() const
```

Результат определяет оператор == для левого операнда Storage и правого операнда Temporary.

AST · строки 820–820

```
820 Возвращает Storage == Temporary
```

<a id="sym-1927302"></a>

## llvm::MDNode::replaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 825 · function

```
void llvm::MDNode::replaceAllUsesWith(Metadata * MD)
```

AST · строки 825–829

```
826 Вызывает assert(isTemporary() && "Expected temporary node")
827 Вызывает assert(!isResolved() && "Expected RAUW support")
828 Вызывает Context.getReplaceableUses()->replaceAllUsesWith(MD)
```

<a id="sym-1927303"></a>

## llvm::MDNode::resolveCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 837 · prototype

```
void llvm::MDNode::resolveCycles()
```

Комментарий исходника

```
\brief Resolve cycles.

Once all forward declarations have been resolved, force cycles to be
resolved.

\pre No operands (or operands' operands, etc.) have \a isTemporary().
```

<a id="sym-1927304"></a>

## llvm::MDNode::replaceWithPermanent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 845 · function

```
std::enable_if<std::is_base_of<MDNode,T>::value,T * >::type llvm::MDNode::replaceWithPermanent(std::unique_ptr<T,TempMDNodeDeleter> N)
```

AST · строки 845–847

```
846 Возвращает cast<T>(N.release()->replaceWithPermanentImpl())
```

<a id="sym-1927305"></a>

## llvm::MDNode::replaceWithUniqued

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 857 · function

```
std::enable_if<std::is_base_of<MDNode,T>::value,T * >::type llvm::MDNode::replaceWithUniqued(std::unique_ptr<T,TempMDNodeDeleter> N)
```

AST · строки 857–859

```
858 Возвращает cast<T>(N.release()->replaceWithUniquedImpl())
```

<a id="sym-1927306"></a>

## llvm::MDNode::replaceWithDistinct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 867 · function

```
std::enable_if<std::is_base_of<MDNode,T>::value,T * >::type llvm::MDNode::replaceWithDistinct(std::unique_ptr<T,TempMDNodeDeleter> N)
```

AST · строки 867–869

```
868 Возвращает cast<T>(N.release()->replaceWithDistinctImpl())
```

<a id="sym-1927307"></a>

## llvm::MDNode::replaceWithPermanentImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 872 · prototype

```
MDNode * llvm::MDNode::replaceWithPermanentImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927308"></a>

## llvm::MDNode::replaceWithUniquedImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 873 · prototype

```
MDNode * llvm::MDNode::replaceWithUniquedImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927309"></a>

## llvm::MDNode::replaceWithDistinctImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 874 · prototype

```
MDNode * llvm::MDNode::replaceWithDistinctImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927310"></a>

## llvm::MDNode::setOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 880 · prototype

```
void llvm::MDNode::setOperand(unsigned I,Metadata * New)
```

Комментарий исходника

```
\brief Set an operand.

Sets the operand directly, without worrying about uniquing.
```

<a id="sym-1927311"></a>

## llvm::MDNode::storeDistinctInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 882 · prototype

```
void llvm::MDNode::storeDistinctInContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927312"></a>

## llvm::MDNode::storeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 884 · prototype

```
T * llvm::MDNode::storeImpl(T * N,StorageType Storage,StoreT & Store)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927313"></a>

## llvm::MDNode::handleChangedOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 887 · prototype

```
void llvm::MDNode::handleChangedOperand(void * Ref,Metadata * New)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927314"></a>

## llvm::MDNode::resolve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 889 · prototype

```
void llvm::MDNode::resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927315"></a>

## llvm::MDNode::resolveAfterOperandChange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 890 · prototype

```
void llvm::MDNode::resolveAfterOperandChange(Metadata * Old,Metadata * New)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927316"></a>

## llvm::MDNode::decrementUnresolvedOperandCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 891 · prototype

```
void llvm::MDNode::decrementUnresolvedOperandCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927317"></a>

## llvm::MDNode::countUnresolvedOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 892 · prototype

```
unsigned llvm::MDNode::countUnresolvedOperands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927318"></a>

## llvm::MDNode::makeUniqued

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 899 · prototype

```
void llvm::MDNode::makeUniqued()
```

Комментарий исходника

```
\brief Mutate this to be "uniqued".

Mutate this so that \a isUniqued().
\pre \a isTemporary().
\pre already added to uniquing set.
```

<a id="sym-1927319"></a>

## llvm::MDNode::makeDistinct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 905 · prototype

```
void llvm::MDNode::makeDistinct()
```

Комментарий исходника

```
\brief Mutate this to be "distinct".

Mutate this so that \a isDistinct().
\pre \a isTemporary().
```

<a id="sym-1927320"></a>

## llvm::MDNode::deleteAsSubclass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 908 · prototype

```
void llvm::MDNode::deleteAsSubclass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927321"></a>

## llvm::MDNode::uniquify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 910 · prototype

```
MDNode * llvm::MDNode::uniquify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927322"></a>

## llvm::MDNode::eraseFromStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 911 · prototype

```
void llvm::MDNode::eraseFromStore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927323"></a>

## llvm::MDNode::dispatchRecalculateHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 915 · function

```
void llvm::MDNode::dispatchRecalculateHash(NodeTy * N,std::true_type)
```

Передаёт управление N->recalculateHash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 915–917

```
916 Вызывает N->recalculateHash()
```

<a id="sym-1927324"></a>

## llvm::MDNode::dispatchRecalculateHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 919 · function

```
void llvm::MDNode::dispatchRecalculateHash(NodeTy * N,std::false_type)
```

AST · строки 919–919

```
919 Пустое тело функции.
```

<a id="sym-1927325"></a>

## llvm::MDNode::dispatchResetHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 921 · function

```
void llvm::MDNode::dispatchResetHash(NodeTy * N,std::true_type)
```

Передаёт управление N->setHash с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 921–923

```
922 Вызывает N->setHash(0)
```

<a id="sym-1927326"></a>

## llvm::MDNode::dispatchResetHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 925 · function

```
void llvm::MDNode::dispatchResetHash(NodeTy * N,std::false_type)
```

AST · строки 925–925

```
925 Пустое тело функции.
```

<a id="sym-1927327"></a>

## llvm::MDNode::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 931 · function

```
op_iterator llvm::MDNode::op_begin() const
```

AST · строки 931–933

```
932 Возвращает const_cast<MDNode *>(this)->mutable_begin()
```

<a id="sym-1927328"></a>

## llvm::MDNode::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 934 · function

```
op_iterator llvm::MDNode::op_end() const
```

AST · строки 934–936

```
935 Возвращает const_cast<MDNode *>(this)->mutable_end()
```

<a id="sym-1927329"></a>

## llvm::MDNode::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 937 · function

```
op_range llvm::MDNode::operands() const
```

AST · строки 937–937

```
937 Возвращает op_range(op_begin(), op_end())
```

<a id="sym-1927330"></a>

## llvm::MDNode::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 939 · function

```
const MDOperand & llvm::MDNode::getOperand(unsigned I) const
```

Границы Ctags · строки 939–942

```
940 Вызывает assert(I < NumOperands && "Out of range")
941 Возвращает op_begin()[I]
```

<a id="sym-1927331"></a>

## llvm::MDNode::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 945 · function

```
unsigned llvm::MDNode::getNumOperands() const
```

AST · строки 945–945

```
945 Возвращает NumOperands
```

<a id="sym-1927332"></a>

## llvm::MDNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 948 · function

```
bool llvm::MDNode::classof(const Metadata * MD)
```

AST · строки 948–963

```
950 Возвращает MD->getMetadataID() >= MDTupleKind && MD->getMetadataID() <= DIImportedEntityKind
952 Ветка препроцессора — #if 0 // Compiles to a jump table instead of range check
953   Выбор ветви — switch (MD->getMetadataID())
954     Ветка default
955       Возвращает false
956     Операция — #define HANDLE_MDNODE_LEAF(CLASS) \ case CLASS##Kind: \ return true;
959     Операция — #include "llvm/IR/Metadata.def"
```

<a id="sym-1927333"></a>

## llvm::MDNode::isTBAAVtableAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 966 · prototype

```
bool llvm::MDNode::isTBAAVtableAccess() const
```

Комментарий исходника

```
\brief Check whether MDNode is a vtable access.
```

<a id="sym-1927334"></a>

## llvm::MDNode::concatenate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 969 · prototype

```
MDNode * llvm::MDNode::concatenate(MDNode * A,MDNode * B)
```

Комментарий исходника

```
\brief Methods for metadata merging.
```

<a id="sym-1927335"></a>

## llvm::MDNode::intersect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 970 · prototype

```
MDNode * llvm::MDNode::intersect(MDNode * A,MDNode * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927336"></a>

## llvm::MDNode::getMostGenericTBAA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 971 · prototype

```
MDNode * llvm::MDNode::getMostGenericTBAA(MDNode * A,MDNode * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927337"></a>

## llvm::MDNode::getMostGenericFPMath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 972 · prototype

```
MDNode * llvm::MDNode::getMostGenericFPMath(MDNode * A,MDNode * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927338"></a>

## llvm::MDNode::getMostGenericRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 973 · prototype

```
MDNode * llvm::MDNode::getMostGenericRange(MDNode * A,MDNode * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927339"></a>

## llvm::MDNode::getMostGenericAliasScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 974 · prototype

```
MDNode * llvm::MDNode::getMostGenericAliasScope(MDNode * A,MDNode * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927340"></a>

## llvm::MDNode::printAsBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 977 · prototype

```
void llvm::MDNode::printAsBody(raw_ostream & OS,const Module * M=nullptr) const
```

Комментарий исходника

```
\brief Methods to print body of node, ie. without the '<addr> = ' prefix
```

<a id="sym-1927341"></a>

## llvm::MDNode::printAsBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 978 · prototype

```
void llvm::MDNode::printAsBody(raw_ostream & OS,ModuleSlotTracker & MST,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927342"></a>

## llvm::MDTuple::MDTuple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 989 · function

```
llvm::MDTuple::MDTuple(LLVMContext & C,StorageType Storage,unsigned Hash,ArrayRef<Metadata * > Vals)
```

AST · строки 989–993

```
991 Инициализирует — : MDNode(C, MDTupleKind, Storage, Vals)
992 Вызывает setHash(Hash)
```

<a id="sym-1927343"></a>

## llvm::MDTuple::~MDTuple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 994 · function

```
llvm::MDTuple::~MDTuple()
```

Передаёт управление dropAllReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 994–994

```
994 Вызывает dropAllReferences()
```

<a id="sym-1927344"></a>

## llvm::MDTuple::setHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 996 · function

```
void llvm::MDTuple::setHash(unsigned Hash)
```

Выполняет присваивание SubclassData32 из Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 996–996

```
996 Записывает в SubclassData32 значение Hash
```

<a id="sym-1927345"></a>

## llvm::MDTuple::recalculateHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 997 · prototype

```
void llvm::MDTuple::recalculateHash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927346"></a>

## llvm::MDTuple::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 999 · prototype

```
MDTuple * llvm::MDTuple::getImpl(LLVMContext & Context,ArrayRef<Metadata * > MDs,StorageType Storage,bool ShouldCreate=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1012](symbols-1928.md#sym-1927349) · [строка 1015](symbols-1928.md#sym-1927350) · [строка 1022](symbols-1928.md#sym-1927351)

<a id="sym-1927347"></a>

## llvm::MDTuple::cloneImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1002 · function

```
TempMDTuple llvm::MDTuple::cloneImpl() const
```

AST · строки 1002–1005

```
1003 Возвращает getTemporary(getContext(), SmallVector<Metadata *, 4>(op_begin(), op_end()))
```

<a id="sym-1927348"></a>

## llvm::MDTuple::getHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1009 · function

```
unsigned llvm::MDTuple::getHash() const
```

AST · строки 1009–1009

```
1009 Возвращает SubclassData32
```

<a id="sym-1927349"></a>

## llvm::MDTuple::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1011 · function

```
MDTuple * llvm::MDTuple::get(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

Возвращает результат getImpl с аргументами Context, MDs, Uniqued. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1011–1013

```
1012 Возвращает getImpl(Context, MDs, Uniqued)
```

<a id="sym-1927350"></a>

## llvm::MDTuple::getIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1014 · function

```
MDTuple * llvm::MDTuple::getIfExists(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

Возвращает результат getImpl с аргументами Context, MDs, Uniqued, /* ShouldCreate */ false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1014–1016

```
1015 Возвращает getImpl(Context, MDs, Uniqued, /* ShouldCreate */ false)
```

<a id="sym-1927351"></a>

## llvm::MDTuple::getDistinct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1021 · function

```
MDTuple * llvm::MDTuple::getDistinct(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

Возвращает результат getImpl с аргументами Context, MDs, Distinct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1023

```
1022 Возвращает getImpl(Context, MDs, Distinct)
```

<a id="sym-1927352"></a>

## llvm::MDTuple::getTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1030 · function

```
TempMDTuple llvm::MDTuple::getTemporary(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

AST · строки 1030–1033

```
1032 Возвращает TempMDTuple(getImpl(Context, MDs, Temporary))
```

<a id="sym-1927353"></a>

## llvm::MDTuple::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1036 · function

```
TempMDTuple llvm::MDTuple::clone() const
```

Возвращает результат cloneImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1036

```
1036 Возвращает cloneImpl()
```

<a id="sym-1927354"></a>

## llvm::MDTuple::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1038 · function

```
bool llvm::MDTuple::classof(const Metadata * MD)
```

AST · строки 1038–1040

```
1039 Возвращает MD->getMetadataID() == MDTupleKind
```

<a id="sym-1927355"></a>

## llvm::MDNode::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1043 · function

```
MDTuple * llvm::MDNode::get(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

Возвращает результат MDTuple::get с аргументами Context, MDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1045

```
1044 Возвращает MDTuple::get(Context, MDs)
```

<a id="sym-1927356"></a>

## llvm::MDNode::getIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1046 · function

```
MDTuple * llvm::MDNode::getIfExists(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

Возвращает результат MDTuple::getIfExists с аргументами Context, MDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1048

```
1047 Возвращает MDTuple::getIfExists(Context, MDs)
```

<a id="sym-1927357"></a>

## llvm::MDNode::getDistinct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1049 · function

```
MDTuple * llvm::MDNode::getDistinct(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

Возвращает результат MDTuple::getDistinct с аргументами Context, MDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1051

```
1050 Возвращает MDTuple::getDistinct(Context, MDs)
```

<a id="sym-1927358"></a>

## llvm::MDNode::getTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1052 · function

```
TempMDTuple llvm::MDNode::getTemporary(LLVMContext & Context,ArrayRef<Metadata * > MDs)
```

Возвращает результат MDTuple::getTemporary с аргументами Context, MDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1055

```
1054 Возвращает MDTuple::getTemporary(Context, MDs)
```

<a id="sym-1927359"></a>

## llvm::TempMDNodeDeleter::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1057 · function

```
void llvm::TempMDNodeDeleter::operator ()(MDNode * Node) const
```

Передаёт управление MDNode::deleteTemporary с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1059

```
1058 Вызывает MDNode::deleteTemporary(Node)
```

<a id="sym-1927360"></a>

## llvm::TypedMDOperandIterator::TypedMDOperandIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1076 · prototype

```
llvm::TypedMDOperandIterator::TypedMDOperandIterator()
```

Явное объявление · строки 1076–1076

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1927361"></a>

## llvm::TypedMDOperandIterator::TypedMDOperandIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1077 · function

```
llvm::TypedMDOperandIterator::TypedMDOperandIterator(MDNode::op_iterator I)
```

AST · строки 1077–1077

```
1077 Инициализирует — : I(I)
1077 Пустое тело функции.
```

<a id="sym-1927362"></a>

## llvm::TypedMDOperandIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1078 · function

```
T * llvm::TypedMDOperandIterator::operator *() const
```

AST · строки 1078–1078

```
1078 Возвращает cast_or_null<T>(*I)
```

<a id="sym-1927363"></a>

## llvm::TypedMDOperandIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1079 · function

```
TypedMDOperandIterator & llvm::TypedMDOperandIterator::operator ++()
```

Границы Ctags · строки 1079–1082

```
1080 Операция — ++I
1081 Возвращает *this
```

<a id="sym-1927364"></a>

## llvm::TypedMDOperandIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1083 · function

```
TypedMDOperandIterator llvm::TypedMDOperandIterator::operator ++(int)
```

AST · строки 1083–1087

```
1084 Объявляет — TypedMDOperandIterator Temp(*this);
1085 Операция — ++I
1086 Возвращает Temp
```

<a id="sym-1927365"></a>

## llvm::TypedMDOperandIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1088 · function

```
bool llvm::TypedMDOperandIterator::operator ==(const TypedMDOperandIterator & X) const
```

Результат определяет оператор == для левого операнда I и правого операнда X.I.

AST · строки 1088–1088

```
1088 Возвращает I == X.I
```

<a id="sym-1927366"></a>

## llvm::TypedMDOperandIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1089 · function

```
bool llvm::TypedMDOperandIterator::operator !=(const TypedMDOperandIterator & X) const
```

Результат определяет оператор != для левого операнда I и правого операнда X.I.

AST · строки 1089–1089

```
1089 Возвращает I != X.I
```

<a id="sym-1927367"></a>

## llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1100 · prototype

```
llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper()
```

Явное объявление · строки 1100–1100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1927368"></a>

## llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1101 · function

```
llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper(const MDTuple * N)
```

AST · строки 1101–1101

```
1101 Инициализирует — : N(N)
1101 Пустое тело функции.
```

<a id="sym-1927369"></a>

## llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1104 · function

```
llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper(const MDTupleTypedArrayWrapper<U> & Other,typename std::enable_if<std::is_convertible<U *,T * >::value>::type * =nullptr)
```

AST · строки 1104–1108

```
1108 Инициализирует — : N(Other.get())
1108 Пустое тело функции.
```

<a id="sym-1927370"></a>

## llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1111 · function

```
llvm::MDTupleTypedArrayWrapper::MDTupleTypedArrayWrapper(const MDTupleTypedArrayWrapper<U> & Other,typename std::enable_if<!std::is_convertible<U *,T * >::value>::type * =nullptr)
```

AST · строки 1111–1115

```
1115 Инициализирует — : N(Other.get())
1115 Пустое тело функции.
```

<a id="sym-1927371"></a>

## llvm::MDTupleTypedArrayWrapper::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1117 · function

```
llvm::MDTupleTypedArrayWrapper::operator bool() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1117–1117

```
1117 Возвращает get()
```

<a id="sym-1927372"></a>

## llvm::MDTupleTypedArrayWrapper::operator MDTuple*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1118 · function

```
llvm::MDTupleTypedArrayWrapper::operator MDTuple*() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1118–1118

```
1118 Возвращает get()
```

<a id="sym-1927373"></a>

## llvm::MDTupleTypedArrayWrapper::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1120 · function

```
MDTuple * llvm::MDTupleTypedArrayWrapper::get() const
```

AST · строки 1120–1120

```
1120 Возвращает const_cast<MDTuple *>(N)
```

<a id="sym-1927374"></a>

## llvm::MDTupleTypedArrayWrapper::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1121 · function

```
MDTuple * llvm::MDTupleTypedArrayWrapper::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1121–1121

```
1121 Возвращает get()
```

<a id="sym-1927375"></a>

## llvm::MDTupleTypedArrayWrapper::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1122 · function

```
MDTuple & llvm::MDTupleTypedArrayWrapper::operator *() const
```

Границы Ctags · строки 1122–1122

```
1122 Возвращает *get()
```

<a id="sym-1927376"></a>

## llvm::MDTupleTypedArrayWrapper::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1125 · function

```
unsigned llvm::MDTupleTypedArrayWrapper::size() const
```

AST · строки 1125–1125

```
1125 Возвращает N ? N->getNumOperands() : 0u
```

<a id="sym-1927377"></a>

## llvm::MDTupleTypedArrayWrapper::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1126 · function

```
T * llvm::MDTupleTypedArrayWrapper::operator [](unsigned I) const
```

AST · строки 1126–1126

```
1126 Возвращает cast_or_null<T>(N->getOperand(I))
```

<a id="sym-1927378"></a>

## llvm::MDTupleTypedArrayWrapper::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1130 · function

```
iterator llvm::MDTupleTypedArrayWrapper::begin() const
```

AST · строки 1130–1130

```
1130 Возвращает N ? iterator(N->op_begin()) : iterator()
```

<a id="sym-1927379"></a>

## llvm::MDTupleTypedArrayWrapper::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1131 · function

```
iterator llvm::MDTupleTypedArrayWrapper::end() const
```

AST · строки 1131–1131

```
1131 Возвращает N ? iterator(N->op_end()) : iterator()
```

<a id="sym-1927380"></a>

## llvm::NamedMDNode::NamedMDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1150 · prototype

```
llvm::NamedMDNode::NamedMDNode(const NamedMDNode &)
```

Явное объявление · строки 1150–1150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927381"></a>

## llvm::NamedMDNode::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1156 · function

```
void llvm::NamedMDNode::setParent(Module * M)
```

Выполняет присваивание Parent из M. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1156–1156

```
1156 Записывает в Parent значение M
```

<a id="sym-1927382"></a>

## llvm::NamedMDNode::NamedMDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1158 · prototype

```
llvm::NamedMDNode::NamedMDNode(const Twine & N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927383"></a>

## llvm::NamedMDNode::op_iterator_impl::op_iterator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1164 · function

```
llvm::NamedMDNode::op_iterator_impl::op_iterator_impl(const NamedMDNode * N,unsigned i)
```

AST · строки 1164–1164

```
1164 Инициализирует — : Node(N), Idx(i)
1164 Пустое тело функции.
```

<a id="sym-1927384"></a>

## llvm::NamedMDNode::op_iterator_impl::op_iterator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1175 · function

```
llvm::NamedMDNode::op_iterator_impl::op_iterator_impl()
```

AST · строки 1175–1175

```
1175 Инициализирует — : Node(nullptr), Idx(0)
1175 Пустое тело функции.
```

<a id="sym-1927385"></a>

## llvm::NamedMDNode::op_iterator_impl::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1177 · function

```
bool llvm::NamedMDNode::op_iterator_impl::operator ==(const op_iterator_impl & o) const
```

Результат определяет оператор == для левого операнда Idx и правого операнда o.Idx.

AST · строки 1177–1177

```
1177 Возвращает Idx == o.Idx
```

<a id="sym-1927386"></a>

## llvm::NamedMDNode::op_iterator_impl::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1178 · function

```
bool llvm::NamedMDNode::op_iterator_impl::operator !=(const op_iterator_impl & o) const
```

Результат определяет оператор != для левого операнда Idx и правого операнда o.Idx.

AST · строки 1178–1178

```
1178 Возвращает Idx != o.Idx
```

<a id="sym-1927387"></a>

## llvm::NamedMDNode::op_iterator_impl::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1179 · function

```
op_iterator_impl & llvm::NamedMDNode::op_iterator_impl::operator ++()
```

Границы Ctags · строки 1179–1182

```
1180 Операция — ++Idx
1181 Возвращает *this
```

<a id="sym-1927388"></a>

## llvm::NamedMDNode::op_iterator_impl::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1183 · function

```
op_iterator_impl llvm::NamedMDNode::op_iterator_impl::operator ++(int)
```

AST с фрагментами · строки 1183–1187

```
1184 Объявляет — op_iterator_impl tmp(*this);
1185 Фрагмент с неоднозначным синтаксисом — operator++()
1185 Операция — ;
1186 Возвращает tmp
```

<a id="sym-1927389"></a>

## llvm::NamedMDNode::op_iterator_impl::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1188 · function

```
op_iterator_impl & llvm::NamedMDNode::op_iterator_impl::operator --()
```

Границы Ctags · строки 1188–1191

```
1189 Операция — --Idx
1190 Возвращает *this
```

<a id="sym-1927390"></a>

## llvm::NamedMDNode::op_iterator_impl::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1192 · function

```
op_iterator_impl llvm::NamedMDNode::op_iterator_impl::operator --(int)
```

AST с фрагментами · строки 1192–1196

```
1193 Объявляет — op_iterator_impl tmp(*this);
1194 Фрагмент с неоднозначным синтаксисом — operator--()
1194 Операция — ;
1195 Возвращает tmp
```

<a id="sym-1927391"></a>

## llvm::NamedMDNode::op_iterator_impl::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1198 · function

```
T1 llvm::NamedMDNode::op_iterator_impl::operator *() const
```

Возвращает результат Node->getOperand с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1198

```
1198 Возвращает Node->getOperand(Idx)
```

<a id="sym-1927392"></a>

## llvm::NamedMDNode::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1203 · prototype

```
void llvm::NamedMDNode::eraseFromParent()
```

Комментарий исходника

```
\brief Drop all references and remove the node from parent module.
```

<a id="sym-1927393"></a>

## llvm::NamedMDNode::dropAllReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1206 · prototype

```
void llvm::NamedMDNode::dropAllReferences()
```

Комментарий исходника

```
\brief Remove all uses and clear node vector.
```

<a id="sym-1927394"></a>

## llvm::NamedMDNode::~NamedMDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1208 · prototype

```
llvm::NamedMDNode::~NamedMDNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927395"></a>

## llvm::NamedMDNode::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1211 · function

```
Module * llvm::NamedMDNode::getParent()
```

AST · строки 1211–1211

```
1211 Возвращает Parent
```

<a id="sym-1927396"></a>

## llvm::NamedMDNode::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1212 · function

```
const Module * llvm::NamedMDNode::getParent() const
```

AST · строки 1212–1212

```
1212 Возвращает Parent
```

<a id="sym-1927397"></a>

## llvm::NamedMDNode::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1214 · prototype

```
MDNode * llvm::NamedMDNode::getOperand(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927398"></a>

## llvm::NamedMDNode::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1215 · prototype

```
unsigned llvm::NamedMDNode::getNumOperands() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927399"></a>

## llvm::NamedMDNode::addOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1216 · prototype

```
void llvm::NamedMDNode::addOperand(MDNode * M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927400"></a>

## llvm::NamedMDNode::setOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1217 · prototype

```
void llvm::NamedMDNode::setOperand(unsigned I,MDNode * New)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927401"></a>

## llvm::NamedMDNode::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1218 · prototype

```
StringRef llvm::NamedMDNode::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927402"></a>

## llvm::NamedMDNode::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1219 · prototype

```
void llvm::NamedMDNode::print(raw_ostream & ROS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927403"></a>

## llvm::NamedMDNode::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1220 · prototype

```
void llvm::NamedMDNode::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927404"></a>

## llvm::NamedMDNode::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1226 · function

```
op_iterator llvm::NamedMDNode::op_begin()
```

Возвращает результат op_iterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1226

```
1226 Возвращает op_iterator(this, 0)
```

<a id="sym-1927405"></a>

## llvm::NamedMDNode::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1227 · function

```
op_iterator llvm::NamedMDNode::op_end()
```

AST · строки 1227–1227

```
1227 Возвращает op_iterator(this, getNumOperands())
```

<a id="sym-1927406"></a>

## llvm::NamedMDNode::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1230 · function

```
const_op_iterator llvm::NamedMDNode::op_begin() const
```

Возвращает результат const_op_iterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1230–1230

```
1230 Возвращает const_op_iterator(this, 0)
```

<a id="sym-1927407"></a>

## llvm::NamedMDNode::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1231 · function

```
const_op_iterator llvm::NamedMDNode::op_end() const
```

AST · строки 1231–1231

```
1231 Возвращает const_op_iterator(this, getNumOperands())
```

<a id="sym-1927408"></a>

## llvm::NamedMDNode::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1233 · function

```
iterator_range<op_iterator> llvm::NamedMDNode::operands()
```

AST · строки 1233–1235

```
1234 Возвращает iterator_range<op_iterator>(op_begin(), op_end())
```

<a id="sym-1927409"></a>

## llvm::NamedMDNode::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Metadata.h, строка 1236 · function

```
iterator_range<const_op_iterator> llvm::NamedMDNode::operands() const
```

AST · строки 1236–1238

```
1237 Возвращает iterator_range<const_op_iterator>(op_begin(), op_end())
```

<a id="sym-1927410"></a>

## llvm::MetadataTracking::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 44 · function

```
bool llvm::MetadataTracking::track(Metadata * & MD)
```

AST · строки 44–46

```
45 Возвращает track(&MD, *MD, static_cast<Metadata *>(nullptr))
```

<a id="sym-1927411"></a>

## llvm::MetadataTracking::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 53 · function

```
bool llvm::MetadataTracking::track(void * Ref,Metadata & MD,Metadata & Owner)
```

Возвращает результат track с аргументами Ref, MD, &Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает track(Ref, MD, &Owner)
```

<a id="sym-1927412"></a>

## llvm::MetadataTracking::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 62 · function

```
bool llvm::MetadataTracking::track(void * Ref,Metadata & MD,MetadataAsValue & Owner)
```

Возвращает результат track с аргументами Ref, MD, &Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает track(Ref, MD, &Owner)
```

<a id="sym-1927413"></a>

## llvm::MetadataTracking::untrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 69 · function

```
void llvm::MetadataTracking::untrack(Metadata * & MD)
```

Передаёт управление untrack с аргументами &MD, *MD. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает untrack(&MD, *MD)
```

<a id="sym-1927414"></a>

## llvm::MetadataTracking::untrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 70 · prototype

```
void llvm::MetadataTracking::untrack(void * Ref,Metadata & MD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927415"></a>

## llvm::MetadataTracking::retrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 80 · function

```
bool llvm::MetadataTracking::retrack(Metadata * & MD,Metadata * & New)
```

Возвращает результат retrack с аргументами &MD, *MD, &New. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает retrack(&MD, *MD, &New)
```

<a id="sym-1927416"></a>

## llvm::MetadataTracking::retrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 83 · prototype

```
bool llvm::MetadataTracking::retrack(void * Ref,Metadata & MD,void * New)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927417"></a>

## llvm::MetadataTracking::isReplaceable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 86 · prototype

```
bool llvm::MetadataTracking::isReplaceable(const Metadata & MD)
```

Комментарий исходника

```
\brief Check whether metadata is replaceable.
```

<a id="sym-1927418"></a>

## llvm::MetadataTracking::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/MetadataTracking.h, строка 94 · prototype

```
bool llvm::MetadataTracking::track(void * Ref,Metadata & MD,OwnerTy Owner)
```

Комментарий исходника

```
\brief Track a reference to metadata for an owner.

Generalized version of tracking.
```

<a id="sym-1927419"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 49 · function

```
Function * llvm::ilist_traits::createSentinel() const
```

AST · строки 49–51

```
50 Возвращает static_cast<Function*>(&Sentinel)
```

<a id="sym-1927420"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 52 · function

```
void llvm::ilist_traits::destroySentinel(Function *)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1927421"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 54 · function

```
Function * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает createSentinel()
```

<a id="sym-1927422"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 55 · function

```
Function * llvm::ilist_traits::ensureHead(Function *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает createSentinel()
```

<a id="sym-1927423"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 56 · function

```
void llvm::ilist_traits::noteHead(Function *,Function *)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1927424"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 65 · function

```
GlobalVariable * llvm::ilist_traits::createSentinel() const
```

AST · строки 65–67

```
66 Возвращает static_cast<GlobalVariable*>(&Sentinel)
```

<a id="sym-1927425"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 68 · function

```
void llvm::ilist_traits::destroySentinel(GlobalVariable *)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1927426"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 70 · function

```
GlobalVariable * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает createSentinel()
```

<a id="sym-1927427"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 71 · function

```
GlobalVariable * llvm::ilist_traits::ensureHead(GlobalVariable *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает createSentinel()
```

<a id="sym-1927428"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 72 · function

```
void llvm::ilist_traits::noteHead(GlobalVariable *,GlobalVariable *)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1927429"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 80 · function

```
GlobalAlias * llvm::ilist_traits::createSentinel() const
```

AST · строки 80–82

```
81 Возвращает static_cast<GlobalAlias*>(&Sentinel)
```

<a id="sym-1927430"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 83 · function

```
void llvm::ilist_traits::destroySentinel(GlobalAlias *)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1927431"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 85 · function

```
GlobalAlias * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает createSentinel()
```

<a id="sym-1927432"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 86 · function

```
GlobalAlias * llvm::ilist_traits::ensureHead(GlobalAlias *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает createSentinel()
```

<a id="sym-1927433"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 87 · function

```
void llvm::ilist_traits::noteHead(GlobalAlias *,GlobalAlias *)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1927434"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 96 · function

```
NamedMDNode * llvm::ilist_traits::createSentinel() const
```

AST · строки 96–98

```
97 Возвращает static_cast<NamedMDNode*>(&Sentinel)
```

<a id="sym-1927435"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 99 · function

```
void llvm::ilist_traits::destroySentinel(NamedMDNode *)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1927436"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 101 · function

```
NamedMDNode * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает createSentinel()
```

<a id="sym-1927437"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 102 · function

```
NamedMDNode * llvm::ilist_traits::ensureHead(NamedMDNode *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает createSentinel()
```

<a id="sym-1927438"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 103 · function

```
void llvm::ilist_traits::noteHead(NamedMDNode *,NamedMDNode *)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1927439"></a>

## llvm::ilist_traits::addNodeToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 104 · function

```
void llvm::ilist_traits::addNodeToList(NamedMDNode *)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1927440"></a>

## llvm::ilist_traits::removeNodeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 105 · function

```
void llvm::ilist_traits::removeNodeFromList(NamedMDNode *)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1927441"></a>

## llvm::Module::isValidModFlagBehavior

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 200 · prototype

```
bool llvm::Module::isValidModFlagBehavior(Metadata * MD,ModFlagBehavior & MFB)
```

Комментарий исходника

```
Checks if Metadata represents a valid ModFlagBehavior, and stores the
converted result in MFB.
```

<a id="sym-1927442"></a>

## llvm::Module::ModuleFlagEntry::ModuleFlagEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 206 · function

```
llvm::Module::ModuleFlagEntry::ModuleFlagEntry(ModFlagBehavior B,MDString * K,Metadata * V)
```

AST · строки 206–207

```
207 Инициализирует — : Behavior(B), Key(K), Val(V)
207 Пустое тело функции.
```

<a id="sym-1927443"></a>

## llvm::Module::Module

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 244 · prototype

```
llvm::Module::Module(StringRef ModuleID,LLVMContext & C)
```

Комментарий исходника

```
The Module constructor. Note that there is no default constructor. You
must provide a name for the module upon construction.
```

<a id="sym-1927444"></a>

## llvm::Module::~Module

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 246 · prototype

```
llvm::Module::~Module()
```

Комментарий исходника

```
The module destructor. This will dropAllReferences.
```

<a id="sym-1927445"></a>

## llvm::Module::getModuleIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 254 · function

```
const std::string & llvm::Module::getModuleIdentifier() const
```

Границы Ctags · строки 254–254

```
254 Возвращает ModuleID
```

<a id="sym-1927446"></a>

## llvm::Module::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 260 · function

```
StringRef llvm::Module::getName() const
```

AST · строки 260–260

```
260 Возвращает ModuleID
```

<a id="sym-1927447"></a>

## llvm::Module::getDataLayoutStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 264 · function

```
const std::string & llvm::Module::getDataLayoutStr() const
```

Возвращает результат DL.getStringRepresentation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–266

```
265 Возвращает DL.getStringRepresentation()
```

<a id="sym-1927448"></a>

## llvm::Module::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 269 · prototype

```
const DataLayout & llvm::Module::getDataLayout() const
```

Комментарий исходника

```
Get the data layout for the module's target platform.
```

<a id="sym-1927449"></a>

## llvm::Module::getTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 273 · function

```
const std::string & llvm::Module::getTargetTriple() const
```

Границы Ctags · строки 273–273

```
273 Возвращает TargetTriple
```

<a id="sym-1927450"></a>

## llvm::Module::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 277 · function

```
LLVMContext & llvm::Module::getContext() const
```

Границы Ctags · строки 277–277

```
277 Возвращает Context
```

<a id="sym-1927451"></a>

## llvm::Module::getModuleInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 281 · function

```
const std::string & llvm::Module::getModuleInlineAsm() const
```

Границы Ctags · строки 281–281

```
281 Возвращает GlobalScopeAsm
```

<a id="sym-1927452"></a>

## llvm::Module::createRNG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 292 · prototype

```
RandomNumberGenerator * llvm::Module::createRNG(const Pass * P) const
```

Комментарий исходника

```
Get a RandomNumberGenerator salted for use with this module. The
RNG can be seeded via -rng-seed=<uint64> and is salted with the
ModuleID and the provided pass salt. The returned RNG should not
be shared across threads or passes.

A unique RNG per pass ensures a reproducible random stream even
when other randomness consuming passes are added or removed. In
addition, the random stream will be reproducible across LLVM
versions when the pass does not change.
```

<a id="sym-1927453"></a>

## llvm::Module::setModuleIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 299 · function

```
void llvm::Module::setModuleIdentifier(StringRef ID)
```

Выполняет присваивание ModuleID из ID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–299

```
299 Записывает в ModuleID значение ID
```

<a id="sym-1927454"></a>

## llvm::Module::setDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 302 · prototype

```
void llvm::Module::setDataLayout(StringRef Desc)
```

Комментарий исходника

```
Set the data layout
```

<a id="sym-1927455"></a>

## llvm::Module::setDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 303 · prototype

```
void llvm::Module::setDataLayout(const DataLayout & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927456"></a>

## llvm::Module::setTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 306 · function

```
void llvm::Module::setTargetTriple(StringRef T)
```

Выполняет присваивание TargetTriple из T. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–306

```
306 Записывает в TargetTriple значение T
```

<a id="sym-1927457"></a>

## llvm::Module::setModuleInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 310 · function

```
void llvm::Module::setModuleInlineAsm(StringRef Asm)
```

AST · строки 310–315

```
311 Записывает в GlobalScopeAsm значение Asm
312 Если (!GlobalScopeAsm.empty() && GlobalScopeAsm[GlobalScopeAsm.size()-1] != '\n')
314   Обновляет GlobalScopeAsm операцией += с '\n'
```

<a id="sym-1927458"></a>

## llvm::Module::appendModuleInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 319 · function

```
void llvm::Module::appendModuleInlineAsm(StringRef Asm)
```

AST · строки 319–324

```
320 Обновляет GlobalScopeAsm операцией += с Asm
321 Если (!GlobalScopeAsm.empty() && GlobalScopeAsm[GlobalScopeAsm.size()-1] != '\n')
323   Обновляет GlobalScopeAsm операцией += с '\n'
```

<a id="sym-1927459"></a>

## llvm::Module::getNamedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 333 · prototype

```
GlobalValue * llvm::Module::getNamedValue(StringRef Name) const
```

Комментарий исходника

```
Return the global value in the module with the specified name, of
arbitrary type. This method returns null if a global with the specified
name is not found.
```

<a id="sym-1927460"></a>

## llvm::Module::getMDKindID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 337 · prototype

```
unsigned llvm::Module::getMDKindID(StringRef Name) const
```

Комментарий исходника

```
Return a unique non-zero ID for the specified metadata kind. This ID is
uniqued across modules in the current LLVMContext.
```

<a id="sym-1927461"></a>

## llvm::Module::getMDKindNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 341 · prototype

```
void llvm::Module::getMDKindNames(SmallVectorImpl<StringRef> & Result) const
```

Комментарий исходника

```
Populate client supplied SmallVector with the name for custom metadata IDs
registered in this LLVMContext.
```

<a id="sym-1927462"></a>

## llvm::Module::getTypeByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 345 · prototype

```
StructType * llvm::Module::getTypeByName(StringRef Name) const
```

Комментарий исходника

```
Return the type with the specified name, or null if there is none by that
name.
```

<a id="sym-1927463"></a>

## llvm::Module::getIdentifiedStructTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 347 · prototype

```
std::vector<StructType * > llvm::Module::getIdentifiedStructTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927464"></a>

## llvm::Module::getOrInsertFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 362 · prototype

```
Constant * llvm::Module::getOrInsertFunction(StringRef Name,FunctionType * T,AttributeSet AttributeList)
```

Комментарий исходника

```
Look up the specified function in the module symbol table. Four
possibilities:
1. If it does not exist, add a prototype for the function and return it.
2. If it exists, and has a local linkage, the existing function is
renamed and a new one is inserted.
3. Otherwise, if the existing function has the correct prototype, return
the existing function.
4. Finally, the function exists but has the wrong prototype: return the
function with a constantexpr cast to the right prototype.
```

<a id="sym-1927465"></a>

## llvm::Module::getOrInsertFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 365 · prototype

```
Constant * llvm::Module::getOrInsertFunction(StringRef Name,FunctionType * T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927466"></a>

## llvm::Module::getOrInsertFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 373 · prototype

```
Constant * llvm::Module::getOrInsertFunction(StringRef Name,AttributeSet AttributeList,Type * RetTy,...)
```

Комментарий исходника

```
Look up the specified function in the module symbol table. If it does not
exist, add a prototype for the function and return it. This function
guarantees to return a constant of pointer to the specified function type
or a ConstantExpr BitCast of that type if the named function has a
different type. This version of the method takes a null terminated list of
function arguments, which makes it easier for clients to use.
```

<a id="sym-1927467"></a>

## llvm::Module::getOrInsertFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 378 · prototype

```
Constant * llvm::Module::getOrInsertFunction(StringRef Name,Type * RetTy,...)
```

Комментарий исходника

```
Same as above, but without the attributes.
```

<a id="sym-1927468"></a>

## llvm::Module::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 383 · prototype

```
Function * llvm::Module::getFunction(StringRef Name) const
```

Комментарий исходника

```
Look up the specified function in the module symbol table. If it does not
exist, return null.
```

<a id="sym-1927469"></a>

## llvm::Module::getGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 393 · function

```
GlobalVariable * llvm::Module::getGlobalVariable(StringRef Name) const
```

Возвращает результат getGlobalVariable с аргументами Name, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–395

```
394 Возвращает getGlobalVariable(Name, false)
```

<a id="sym-1927470"></a>

## llvm::Module::getGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 397 · function

```
GlobalVariable * llvm::Module::getGlobalVariable(StringRef Name,bool AllowInternal) const
```

AST · строки 397–399

```
398 Возвращает const_cast<Module *>(this)->getGlobalVariable(Name, AllowInternal)
```

<a id="sym-1927471"></a>

## llvm::Module::getGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 401 · prototype

```
GlobalVariable * llvm::Module::getGlobalVariable(StringRef Name,bool AllowInternal=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 407](symbols-1928.md#sym-1927472)

<a id="sym-1927472"></a>

## llvm::Module::getNamedGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 406 · function

```
GlobalVariable * llvm::Module::getNamedGlobal(StringRef Name)
```

Возвращает результат getGlobalVariable с аргументами Name, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–408

```
407 Возвращает getGlobalVariable(Name, true)
```

<a id="sym-1927473"></a>

## llvm::Module::getNamedGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 409 · function

```
const GlobalVariable * llvm::Module::getNamedGlobal(StringRef Name) const
```

AST · строки 409–411

```
410 Возвращает const_cast<Module *>(this)->getNamedGlobal(Name)
```

<a id="sym-1927474"></a>

## llvm::Module::getOrInsertGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 419 · prototype

```
Constant * llvm::Module::getOrInsertGlobal(StringRef Name,Type * Ty)
```

Комментарий исходника

```
Look up the specified global in the module symbol table.
1. If it does not exist, add a declaration of the global and return it.
2. Else, the global exists but has the wrong type: return the function
with a constantexpr cast to the right type.
3. Finally, if the existing global is the correct declaration, return
the existing global.
```

<a id="sym-1927475"></a>

## llvm::Module::getNamedAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 428 · prototype

```
GlobalAlias * llvm::Module::getNamedAlias(StringRef Name) const
```

Комментарий исходника

```
Return the global alias in the module with the specified name, of
arbitrary type. This method returns null if a global with the specified
name is not found.
```

<a id="sym-1927476"></a>

## llvm::Module::getNamedMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 436 · prototype

```
NamedMDNode * llvm::Module::getNamedMetadata(const Twine & Name) const
```

Комментарий исходника

```
Return the first NamedMDNode in the module with the specified name. This
method returns null if a NamedMDNode with the specified name is not found.
```

<a id="sym-1927477"></a>

## llvm::Module::getOrInsertNamedMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 441 · prototype

```
NamedMDNode * llvm::Module::getOrInsertNamedMetadata(StringRef Name)
```

Комментарий исходника

```
Return the named MDNode in the module with the specified name. This method
returns a new NamedMDNode if a NamedMDNode with the specified name is not
found.
```

<a id="sym-1927478"></a>

## llvm::Module::eraseNamedMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 444 · prototype

```
void llvm::Module::eraseNamedMetadata(NamedMDNode * NMD)
```

Комментарий исходника

```
Remove the given NamedMDNode from this module and delete it.
```

<a id="sym-1927479"></a>

## llvm::Module::getOrInsertComdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 452 · prototype

```
Comdat * llvm::Module::getOrInsertComdat(StringRef Name)
```

Комментарий исходника

```
Return the Comdat in the module with the specified name. It is created
if it didn't already exist.
```

<a id="sym-1927480"></a>

## llvm::Module::getModuleFlagsMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 459 · prototype

```
void llvm::Module::getModuleFlagsMetadata(SmallVectorImpl<ModuleFlagEntry> & Flags) const
```

Комментарий исходника

```
Returns the module flags in the provided vector.
```

<a id="sym-1927481"></a>

## llvm::Module::getModuleFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 463 · prototype

```
Metadata * llvm::Module::getModuleFlag(StringRef Key) const
```

Комментарий исходника

```
Return the corresponding value if Key appears in module flags, otherwise
return null.
```

<a id="sym-1927482"></a>

## llvm::Module::getModuleFlagsMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 467 · prototype

```
NamedMDNode * llvm::Module::getModuleFlagsMetadata() const
```

Комментарий исходника

```
Returns the NamedMDNode in the module that represents module-level flags.
This method returns null if there are no module-level flags.
```

<a id="sym-1927483"></a>

## llvm::Module::getOrInsertModuleFlagsMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 472 · prototype

```
NamedMDNode * llvm::Module::getOrInsertModuleFlagsMetadata()
```

Комментарий исходника

```
Returns the NamedMDNode in the module that represents module-level flags.
If module-level flags aren't found, it creates the named metadata that
contains them.
```

<a id="sym-1927484"></a>

## llvm::Module::addModuleFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 476 · prototype

```
void llvm::Module::addModuleFlag(ModFlagBehavior Behavior,StringRef Key,Metadata * Val)
```

Комментарий исходника

```
Add a module-level flag to the module-level flags metadata. It will create
the module-level flags named metadata if it doesn't already exist.
```

<a id="sym-1927485"></a>

## llvm::Module::addModuleFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 477 · prototype

```
void llvm::Module::addModuleFlag(ModFlagBehavior Behavior,StringRef Key,Constant * Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927486"></a>

## llvm::Module::addModuleFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 478 · prototype

```
void llvm::Module::addModuleFlag(ModFlagBehavior Behavior,StringRef Key,uint32_t Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927487"></a>

## llvm::Module::addModuleFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 479 · prototype

```
void llvm::Module::addModuleFlag(MDNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927488"></a>

## llvm::Module::setMaterializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 492 · prototype

```
void llvm::Module::setMaterializer(GVMaterializer * GVM)
```

Комментарий исходника

```
Sets the GVMaterializer to GVM. This module must not yet have a
Materializer. To reset the materializer for a module that already has one,
call MaterializeAllPermanently first. Destroying this module will destroy
its materializer without materializing any more GlobalValues. Without
destroying the Module, there is no way to detach or destroy a materializer
without materializing all the GVs it controls, to avoid leaving orphan
unmaterialized GVs.
```

<a id="sym-1927489"></a>

## llvm::Module::getMaterializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 494 · function

```
GVMaterializer * llvm::Module::getMaterializer() const
```

Возвращает результат Materializer.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает Materializer.get()
```

<a id="sym-1927490"></a>

## llvm::Module::isDematerializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 498 · prototype

```
bool llvm::Module::isDematerializable(const GlobalValue * GV) const
```

Комментарий исходника

```
Returns true if this GV was loaded from this Module's GVMaterializer and
the GVMaterializer knows how to dematerialize the GV.
```

<a id="sym-1927491"></a>

## llvm::Module::materialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 503 · prototype

```
std::error_code llvm::Module::materialize(GlobalValue * GV)
```

Комментарий исходника

```
Make sure the GlobalValue is fully read. If the module is corrupt, this
returns true and fills in the optional string with information about the
problem. If successful, this returns false.
```

<a id="sym-1927492"></a>

## llvm::Module::dematerialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 507 · prototype

```
void llvm::Module::dematerialize(GlobalValue * GV)
```

Комментарий исходника

```
If the GlobalValue is read in, and if the GVMaterializer supports it,
release the memory for the function, and set it up to be materialized
lazily. If !isDematerializable(), this method is a no-op.
```

<a id="sym-1927493"></a>

## llvm::Module::materializeAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 510 · prototype

```
std::error_code llvm::Module::materializeAll()
```

Комментарий исходника

```
Make sure all GlobalValues in this Module are fully read.
```

<a id="sym-1927494"></a>

## llvm::Module::materializeAllPermanently

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 515 · prototype

```
std::error_code llvm::Module::materializeAllPermanently()
```

Комментарий исходника

```
Make sure all GlobalValues in this Module are fully read and clear the
Materializer. If the module is corrupt, this DOES NOT clear the old
Materializer.
```

<a id="sym-1927495"></a>

## llvm::Module::materializeMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 517 · prototype

```
std::error_code llvm::Module::materializeMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927496"></a>

## llvm::Module::materializeSelectNamedMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 518 · prototype

```
std::error_code llvm::Module::materializeSelectNamedMetadata(ArrayRef<StringRef> NamedMetadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927497"></a>

## llvm::Module::getGlobalList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 525 · function

```
const GlobalListType & llvm::Module::getGlobalList() const
```

Границы Ctags · строки 525–525

```
525 Возвращает GlobalList
```

<a id="sym-1927498"></a>

## llvm::Module::getGlobalList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 527 · function

```
GlobalListType & llvm::Module::getGlobalList()
```

Границы Ctags · строки 527–527

```
527 Возвращает GlobalList
```

<a id="sym-1927499"></a>

## llvm::Module::getSublistAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 528 · function

```
GlobalListType Module::* llvm::Module::getSublistAccess(GlobalVariable *)
```

Применяет унарный оператор & к Module::GlobalList и возвращает результат.

Границы Ctags · строки 528–530

```
529 Возвращает &Module::GlobalList
```

<a id="sym-1927500"></a>

## llvm::Module::getFunctionList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 532 · function

```
const FunctionListType & llvm::Module::getFunctionList() const
```

Границы Ctags · строки 532–532

```
532 Возвращает FunctionList
```

<a id="sym-1927501"></a>

## llvm::Module::getFunctionList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 534 · function

```
FunctionListType & llvm::Module::getFunctionList()
```

Границы Ctags · строки 534–534

```
534 Возвращает FunctionList
```

<a id="sym-1927502"></a>

## llvm::Module::getSublistAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 535 · function

```
FunctionListType Module::* llvm::Module::getSublistAccess(Function *)
```

Применяет унарный оператор & к Module::FunctionList и возвращает результат.

Границы Ctags · строки 535–537

```
536 Возвращает &Module::FunctionList
```

<a id="sym-1927503"></a>

## llvm::Module::getAliasList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 539 · function

```
const AliasListType & llvm::Module::getAliasList() const
```

Границы Ctags · строки 539–539

```
539 Возвращает AliasList
```

<a id="sym-1927504"></a>

## llvm::Module::getAliasList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 541 · function

```
AliasListType & llvm::Module::getAliasList()
```

Границы Ctags · строки 541–541

```
541 Возвращает AliasList
```

<a id="sym-1927505"></a>

## llvm::Module::getSublistAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 542 · function

```
AliasListType Module::* llvm::Module::getSublistAccess(GlobalAlias *)
```

Применяет унарный оператор & к Module::AliasList и возвращает результат.

Границы Ctags · строки 542–544

```
543 Возвращает &Module::AliasList
```

<a id="sym-1927506"></a>

## llvm::Module::getNamedMDList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 546 · function

```
const NamedMDListType & llvm::Module::getNamedMDList() const
```

Границы Ctags · строки 546–546

```
546 Возвращает NamedMDList
```

<a id="sym-1927507"></a>

## llvm::Module::getNamedMDList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 548 · function

```
NamedMDListType & llvm::Module::getNamedMDList()
```

Границы Ctags · строки 548–548

```
548 Возвращает NamedMDList
```

<a id="sym-1927508"></a>

## llvm::Module::getSublistAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 549 · function

```
NamedMDListType Module::* llvm::Module::getSublistAccess(NamedMDNode *)
```

Применяет унарный оператор & к Module::NamedMDList и возвращает результат.

Границы Ctags · строки 549–551

```
550 Возвращает &Module::NamedMDList
```

<a id="sym-1927509"></a>

## llvm::Module::getValueSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 553 · function

```
const ValueSymbolTable & llvm::Module::getValueSymbolTable() const
```

Границы Ctags · строки 553–553

```
553 Возвращает *ValSymTab
```

<a id="sym-1927510"></a>

## llvm::Module::getValueSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 555 · function

```
ValueSymbolTable & llvm::Module::getValueSymbolTable()
```

Границы Ctags · строки 555–555

```
555 Возвращает *ValSymTab
```

<a id="sym-1927511"></a>

## llvm::Module::getComdatSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 557 · function

```
const ComdatSymTabType & llvm::Module::getComdatSymbolTable() const
```

Границы Ctags · строки 557–557

```
557 Возвращает ComdatSymTab
```

<a id="sym-1927512"></a>

## llvm::Module::getComdatSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 559 · function

```
ComdatSymTabType & llvm::Module::getComdatSymbolTable()
```

Границы Ctags · строки 559–559

```
559 Возвращает ComdatSymTab
```

<a id="sym-1927513"></a>

## llvm::Module::global_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 565 · function

```
global_iterator llvm::Module::global_begin()
```

Возвращает результат GlobalList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–565

```
565 Возвращает GlobalList.begin()
```

<a id="sym-1927514"></a>

## llvm::Module::global_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 566 · function

```
const_global_iterator llvm::Module::global_begin() const
```

Возвращает результат GlobalList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–566

```
566 Возвращает GlobalList.begin()
```

<a id="sym-1927515"></a>

## llvm::Module::global_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 567 · function

```
global_iterator llvm::Module::global_end()
```

Возвращает результат GlobalList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–567

```
567 Возвращает GlobalList.end()
```

<a id="sym-1927516"></a>

## llvm::Module::global_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 568 · function

```
const_global_iterator llvm::Module::global_end() const
```

Возвращает результат GlobalList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–568

```
568 Возвращает GlobalList.end()
```

<a id="sym-1927517"></a>

## llvm::Module::global_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 569 · function

```
bool llvm::Module::global_empty() const
```

Возвращает результат GlobalList.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает GlobalList.empty()
```

<a id="sym-1927518"></a>

## llvm::Module::globals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 571 · function

```
iterator_range<global_iterator> llvm::Module::globals()
```

AST · строки 571–573

```
572 Возвращает iterator_range<global_iterator>(global_begin(), global_end())
```

<a id="sym-1927519"></a>

## llvm::Module::globals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 574 · function

```
iterator_range<const_global_iterator> llvm::Module::globals() const
```

AST · строки 574–576

```
575 Возвращает iterator_range<const_global_iterator>(global_begin(), global_end())
```

<a id="sym-1927520"></a>

## llvm::Module::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 582 · function

```
iterator llvm::Module::begin()
```

Возвращает результат FunctionList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–582

```
582 Возвращает FunctionList.begin()
```

<a id="sym-1927521"></a>

## llvm::Module::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 583 · function

```
const_iterator llvm::Module::begin() const
```

Возвращает результат FunctionList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–583

```
583 Возвращает FunctionList.begin()
```

<a id="sym-1927522"></a>

## llvm::Module::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 584 · function

```
iterator llvm::Module::end()
```

Возвращает результат FunctionList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–584

```
584 Возвращает FunctionList.end()
```

<a id="sym-1927523"></a>

## llvm::Module::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 585 · function

```
const_iterator llvm::Module::end() const
```

Возвращает результат FunctionList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–585

```
585 Возвращает FunctionList.end()
```

<a id="sym-1927524"></a>

## llvm::Module::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 586 · function

```
reverse_iterator llvm::Module::rbegin()
```

Возвращает результат FunctionList.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–586

```
586 Возвращает FunctionList.rbegin()
```

<a id="sym-1927525"></a>

## llvm::Module::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 587 · function

```
const_reverse_iterator llvm::Module::rbegin() const
```

Возвращает результат FunctionList.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает FunctionList.rbegin()
```

<a id="sym-1927526"></a>

## llvm::Module::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 588 · function

```
reverse_iterator llvm::Module::rend()
```

Возвращает результат FunctionList.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–588

```
588 Возвращает FunctionList.rend()
```

<a id="sym-1927527"></a>

## llvm::Module::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 589 · function

```
const_reverse_iterator llvm::Module::rend() const
```

Возвращает результат FunctionList.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–589

```
589 Возвращает FunctionList.rend()
```

<a id="sym-1927528"></a>

## llvm::Module::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 590 · function

```
size_t llvm::Module::size() const
```

Возвращает результат FunctionList.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–590

```
590 Возвращает FunctionList.size()
```

<a id="sym-1927529"></a>

## llvm::Module::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 591 · function

```
bool llvm::Module::empty() const
```

Возвращает результат FunctionList.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–591

```
591 Возвращает FunctionList.empty()
```

<a id="sym-1927530"></a>

## llvm::Module::functions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 593 · function

```
iterator_range<iterator> llvm::Module::functions()
```

AST · строки 593–595

```
594 Возвращает iterator_range<iterator>(begin(), end())
```

<a id="sym-1927531"></a>

## llvm::Module::functions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 596 · function

```
iterator_range<const_iterator> llvm::Module::functions() const
```

AST · строки 596–598

```
597 Возвращает iterator_range<const_iterator>(begin(), end())
```

<a id="sym-1927532"></a>

## llvm::Module::alias_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 604 · function

```
alias_iterator llvm::Module::alias_begin()
```

Возвращает результат AliasList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–604

```
604 Возвращает AliasList.begin()
```

<a id="sym-1927533"></a>

## llvm::Module::alias_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 605 · function

```
const_alias_iterator llvm::Module::alias_begin() const
```

Возвращает результат AliasList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–605

```
605 Возвращает AliasList.begin()
```

<a id="sym-1927534"></a>

## llvm::Module::alias_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 606 · function

```
alias_iterator llvm::Module::alias_end()
```

Возвращает результат AliasList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–606

```
606 Возвращает AliasList.end()
```

<a id="sym-1927535"></a>

## llvm::Module::alias_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 607 · function

```
const_alias_iterator llvm::Module::alias_end() const
```

Возвращает результат AliasList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–607

```
607 Возвращает AliasList.end()
```

<a id="sym-1927536"></a>

## llvm::Module::alias_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 608 · function

```
size_t llvm::Module::alias_size() const
```

Возвращает результат AliasList.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–608

```
608 Возвращает AliasList.size()
```

<a id="sym-1927537"></a>

## llvm::Module::alias_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 609 · function

```
bool llvm::Module::alias_empty() const
```

Возвращает результат AliasList.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–609

```
609 Возвращает AliasList.empty()
```

<a id="sym-1927538"></a>

## llvm::Module::aliases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 611 · function

```
iterator_range<alias_iterator> llvm::Module::aliases()
```

AST · строки 611–613

```
612 Возвращает iterator_range<alias_iterator>(alias_begin(), alias_end())
```

<a id="sym-1927539"></a>

## llvm::Module::aliases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 614 · function

```
iterator_range<const_alias_iterator> llvm::Module::aliases() const
```

AST · строки 614–616

```
615 Возвращает iterator_range<const_alias_iterator>(alias_begin(), alias_end())
```

<a id="sym-1927540"></a>

## llvm::Module::named_metadata_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 622 · function

```
named_metadata_iterator llvm::Module::named_metadata_begin()
```

Возвращает результат NamedMDList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–622

```
622 Возвращает NamedMDList.begin()
```

<a id="sym-1927541"></a>

## llvm::Module::named_metadata_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 623 · function

```
const_named_metadata_iterator llvm::Module::named_metadata_begin() const
```

Возвращает результат NamedMDList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–625

```
624 Возвращает NamedMDList.begin()
```

<a id="sym-1927542"></a>

## llvm::Module::named_metadata_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 627 · function

```
named_metadata_iterator llvm::Module::named_metadata_end()
```

Возвращает результат NamedMDList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–627

```
627 Возвращает NamedMDList.end()
```

<a id="sym-1927543"></a>

## llvm::Module::named_metadata_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 628 · function

```
const_named_metadata_iterator llvm::Module::named_metadata_end() const
```

Возвращает результат NamedMDList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–630

```
629 Возвращает NamedMDList.end()
```

<a id="sym-1927544"></a>

## llvm::Module::named_metadata_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 632 · function

```
size_t llvm::Module::named_metadata_size() const
```

Возвращает результат NamedMDList.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–632

```
632 Возвращает NamedMDList.size()
```

<a id="sym-1927545"></a>

## llvm::Module::named_metadata_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 633 · function

```
bool llvm::Module::named_metadata_empty() const
```

Возвращает результат NamedMDList.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–633

```
633 Возвращает NamedMDList.empty()
```

<a id="sym-1927546"></a>

## llvm::Module::named_metadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 635 · function

```
iterator_range<named_metadata_iterator> llvm::Module::named_metadata()
```

AST · строки 635–638

```
636 Возвращает iterator_range<named_metadata_iterator>(named_metadata_begin(), named_metadata_end())
```

<a id="sym-1927547"></a>

## llvm::Module::named_metadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 639 · function

```
iterator_range<const_named_metadata_iterator> llvm::Module::named_metadata() const
```

AST · строки 639–642

```
640 Возвращает iterator_range<const_named_metadata_iterator>(named_metadata_begin(), named_metadata_end())
```

<a id="sym-1927548"></a>

## llvm::Module::dropTriviallyDeadConstantArrays

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 651 · prototype

```
void llvm::Module::dropTriviallyDeadConstantArrays()
```

Комментарий исходника

```
Destroy ConstantArrays in LLVMContext if they are not used.
ConstantArrays constructed during linking can cause quadratic memory
explosion. Releasing all unused constants can cause a 20% LTO compile-time
slowdown for a large application.

NOTE: Constants are currently owned by LLVMContext. This can then only
be called where all uses of the LLVMContext are understood.
```

<a id="sym-1927549"></a>

## llvm::Module::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 661 · prototype

```
void llvm::Module::print(raw_ostream & OS,AssemblyAnnotationWriter * AAW,bool ShouldPreserveUseListOrder=false) const
```

Комментарий исходника

```
Print the module to an output stream with an optional
AssemblyAnnotationWriter.  If \c ShouldPreserveUseListOrder, then include
uselistorder directives so that use-lists can be recreated when reading
the assembly.
```

<a id="sym-1927550"></a>

## llvm::Module::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 665 · prototype

```
LLVM_DUMP_METHOD void llvm::Module::dump() const
```

Комментарий исходника

```
Dump the module to stderr (for debugging).
```

<a id="sym-1927551"></a>

## llvm::Module::dropAllReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 673 · prototype

```
void llvm::Module::dropAllReferences()
```

Комментарий исходника

```
This function causes all the subinstructions to "let go" of all references
that they are maintaining.  This allows one to 'delete' a whole class at
a time, even though there may be circular references... first all
references are dropped, and all use counts go to zero.  Then everything
is delete'd for real.  Note that no operations are valid on an object
that has "dropped all references", except operator delete.
```

<a id="sym-1927552"></a>

## llvm::Module::getDwarfVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 680 · prototype

```
unsigned llvm::Module::getDwarfVersion() const
```

Комментарий исходника

```
\brief Returns the Dwarf Version by checking module flags.
```

<a id="sym-1927553"></a>

## llvm::Module::getPICLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 687 · prototype

```
PICLevel::Level llvm::Module::getPICLevel() const
```

Комментарий исходника

```
\brief Returns the PIC level (small or large model)
```

<a id="sym-1927554"></a>

## llvm::Module::setPICLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 690 · prototype

```
void llvm::Module::setPICLevel(PICLevel::Level PL)
```

Комментарий исходника

```
\brief Set the PIC level (small or large model)
```

<a id="sym-1927555"></a>

## llvm::Module::CallRemoveGlobalHook

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 697 · function

```
void llvm::Module::CallRemoveGlobalHook(llvm::GlobalObject * G)
```

AST · строки 697–699

```
698 Если (pfnRemoveGlobal)
698   Вызывает (*pfnRemoveGlobal)(this, G)
```

<a id="sym-1927556"></a>

## llvm::Module::HasHLModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 700 · function

```
bool llvm::Module::HasHLModule() const
```

Результат определяет оператор != для левого операнда TheHLModule и правого операнда nullptr.

AST · строки 700–700

```
700 Возвращает TheHLModule != nullptr
```

<a id="sym-1927557"></a>

## llvm::Module::SetHLModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 701 · function

```
void llvm::Module::SetHLModule(hlsl::HLModule * pValue)
```

Выполняет присваивание TheHLModule из pValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 701–701

```
701 Записывает в TheHLModule значение pValue
```

<a id="sym-1927558"></a>

## llvm::Module::GetHLModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 702 · function

```
hlsl::HLModule & llvm::Module::GetHLModule() const
```

Границы Ctags · строки 702–702

```
702 Возвращает *TheHLModule
```

<a id="sym-1927559"></a>

## llvm::Module::GetOrCreateHLModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 703 · prototype

```
hlsl::HLModule & llvm::Module::GetOrCreateHLModule(bool skipInit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927560"></a>

## llvm::Module::ResetHLModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 705 · function

```
void llvm::Module::ResetHLModule()
```

AST · строки 705–705

```
705 Если (pfnResetHLModule)
705   Вызывает (*pfnResetHLModule)(this)
```

<a id="sym-1927561"></a>

## llvm::Module::HasDxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 706 · function

```
bool llvm::Module::HasDxilModule() const
```

Результат определяет оператор != для левого операнда TheDxilModule и правого операнда nullptr.

AST · строки 706–706

```
706 Возвращает TheDxilModule != nullptr
```

<a id="sym-1927562"></a>

## llvm::Module::SetDxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 707 · function

```
void llvm::Module::SetDxilModule(hlsl::DxilModule * pValue)
```

Выполняет присваивание TheDxilModule из pValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 707–707

```
707 Записывает в TheDxilModule значение pValue
```

<a id="sym-1927563"></a>

## llvm::Module::GetDxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 708 · function

```
hlsl::DxilModule & llvm::Module::GetDxilModule() const
```

Границы Ctags · строки 708–708

```
708 Возвращает *TheDxilModule
```

<a id="sym-1927564"></a>

## llvm::Module::GetOrCreateDxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 709 · prototype

```
hlsl::DxilModule & llvm::Module::GetOrCreateDxilModule(bool skipInit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927565"></a>

## llvm::Module::ResetDxilModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 711 · function

```
void llvm::Module::ResetDxilModule()
```

AST · строки 711–711

```
711 Если (pfnResetDxilModule)
711   Вызывает (*pfnResetDxilModule)(this)
```

<a id="sym-1927566"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 716 · function

```
raw_ostream & llvm::operator <<(raw_ostream & O,const Module & M)
```

Границы Ctags · строки 716–719

```
717 Вызывает M.print(O, nullptr)
718 Возвращает O
```

<a id="sym-1927567"></a>

## llvm::DEFINE_SIMPLE_CONVERSION_FUNCTIONS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Module.h, строка 722 · function

```
llvm::DEFINE_SIMPLE_CONVERSION_FUNCTIONS(Module,LLVMModuleRef)
```

Границы Ctags · строки 722–729

```
728 Возвращает reinterpret_cast<Module*>(MP)
```

<a id="sym-1927568"></a>

## llvm::ModuleSlotTracker::ModuleSlotTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ModuleSlotTracker.h, строка 39 · prototype

```
llvm::ModuleSlotTracker::ModuleSlotTracker(SlotTracker & Machine,const Module * M,const Function * F=nullptr)
```

Комментарий исходника

```
Wrap a preinitialized SlotTracker.
```

<a id="sym-1927569"></a>

## llvm::ModuleSlotTracker::ModuleSlotTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ModuleSlotTracker.h, строка 49 · prototype

```
llvm::ModuleSlotTracker::ModuleSlotTracker(const Module * M,bool ShouldInitializeAllMetadata=true)
```

Комментарий исходника

```
Construct a slot tracker from a module.

If \a M is \c nullptr, uses a null slot tracker.  Otherwise, initializes
a slot tracker, and initializes all metadata slots.  \c
ShouldInitializeAllMetadata defaults to true because this is expected to
be shared between multiple callers, and otherwise MDNode references will
not match up.
```

<a id="sym-1927570"></a>

## llvm::ModuleSlotTracker::~ModuleSlotTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ModuleSlotTracker.h, строка 53 · prototype

```
llvm::ModuleSlotTracker::~ModuleSlotTracker()
```

Комментарий исходника

```
Destructor to clean up storage.
```

<a id="sym-1927571"></a>

## llvm::ModuleSlotTracker::getMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ModuleSlotTracker.h, строка 55 · function

```
SlotTracker * llvm::ModuleSlotTracker::getMachine() const
```

AST · строки 55–55

```
55 Возвращает Machine
```

<a id="sym-1927572"></a>

## llvm::ModuleSlotTracker::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ModuleSlotTracker.h, строка 56 · function

```
const Module * llvm::ModuleSlotTracker::getModule() const
```

AST · строки 56–56

```
56 Возвращает M
```

<a id="sym-1927573"></a>

## llvm::ModuleSlotTracker::getCurrentFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ModuleSlotTracker.h, строка 57 · function

```
const Function * llvm::ModuleSlotTracker::getCurrentFunction() const
```

AST · строки 57–57

```
57 Возвращает F
```

<a id="sym-1927574"></a>

## llvm::ModuleSlotTracker::incorporateFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ModuleSlotTracker.h, строка 63 · prototype

```
void llvm::ModuleSlotTracker::incorporateFunction(const Function & F)
```

Комментарий исходника

```
Incorporate the given function.

Purge the currently incorporated function and incorporate \c F.  If \c F
is currently incorporated, this is a no-op.
```

<a id="sym-1927575"></a>

## llvm::NoFolder::NoFolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 34 · function

```
llvm::NoFolder::NoFolder()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1927576"></a>

## llvm::NoFolder::CreateAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 40 · function

```
Instruction * llvm::NoFolder::CreateAdd(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 40–46

```
42 Объявляет — BinaryOperator *BO = BinaryOperator::CreateAdd(LHS, RHS);
43 Если (HasNUW)
43   Вызывает BO->setHasNoUnsignedWrap()
44 Если (HasNSW)
44   Вызывает BO->setHasNoSignedWrap()
45 Возвращает BO
```

<a id="sym-1927577"></a>

## llvm::NoFolder::CreateNSWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 47 · function

```
Instruction * llvm::NoFolder::CreateNSWAdd(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateNSWAdd с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает BinaryOperator::CreateNSWAdd(LHS, RHS)
```

<a id="sym-1927578"></a>

## llvm::NoFolder::CreateNUWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 50 · function

```
Instruction * llvm::NoFolder::CreateNUWAdd(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateNUWAdd с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает BinaryOperator::CreateNUWAdd(LHS, RHS)
```

<a id="sym-1927579"></a>

## llvm::NoFolder::CreateFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 53 · function

```
Instruction * llvm::NoFolder::CreateFAdd(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateFAdd с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает BinaryOperator::CreateFAdd(LHS, RHS)
```

<a id="sym-1927580"></a>

## llvm::NoFolder::CreateSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 56 · function

```
Instruction * llvm::NoFolder::CreateSub(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 56–62

```
58 Объявляет — BinaryOperator *BO = BinaryOperator::CreateSub(LHS, RHS);
59 Если (HasNUW)
59   Вызывает BO->setHasNoUnsignedWrap()
60 Если (HasNSW)
60   Вызывает BO->setHasNoSignedWrap()
61 Возвращает BO
```

<a id="sym-1927581"></a>

## llvm::NoFolder::CreateNSWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 63 · function

```
Instruction * llvm::NoFolder::CreateNSWSub(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateNSWSub с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает BinaryOperator::CreateNSWSub(LHS, RHS)
```

<a id="sym-1927582"></a>

## llvm::NoFolder::CreateNUWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 66 · function

```
Instruction * llvm::NoFolder::CreateNUWSub(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateNUWSub с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает BinaryOperator::CreateNUWSub(LHS, RHS)
```

<a id="sym-1927583"></a>

## llvm::NoFolder::CreateFSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 69 · function

```
Instruction * llvm::NoFolder::CreateFSub(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateFSub с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает BinaryOperator::CreateFSub(LHS, RHS)
```

<a id="sym-1927584"></a>

## llvm::NoFolder::CreateMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 72 · function

```
Instruction * llvm::NoFolder::CreateMul(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 72–78

```
74 Объявляет — BinaryOperator *BO = BinaryOperator::CreateMul(LHS, RHS);
75 Если (HasNUW)
75   Вызывает BO->setHasNoUnsignedWrap()
76 Если (HasNSW)
76   Вызывает BO->setHasNoSignedWrap()
77 Возвращает BO
```

<a id="sym-1927585"></a>

## llvm::NoFolder::CreateNSWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 79 · function

```
Instruction * llvm::NoFolder::CreateNSWMul(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateNSWMul с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает BinaryOperator::CreateNSWMul(LHS, RHS)
```

<a id="sym-1927586"></a>

## llvm::NoFolder::CreateNUWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 82 · function

```
Instruction * llvm::NoFolder::CreateNUWMul(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateNUWMul с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает BinaryOperator::CreateNUWMul(LHS, RHS)
```

<a id="sym-1927587"></a>

## llvm::NoFolder::CreateFMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 85 · function

```
Instruction * llvm::NoFolder::CreateFMul(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateFMul с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает BinaryOperator::CreateFMul(LHS, RHS)
```

<a id="sym-1927588"></a>

## llvm::NoFolder::CreateUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 88 · function

```
Instruction * llvm::NoFolder::CreateUDiv(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 88–93

```
90 Если (!isExact)
91   Возвращает BinaryOperator::CreateUDiv(LHS, RHS)
92 Возвращает BinaryOperator::CreateExactUDiv(LHS, RHS)
```

<a id="sym-1927589"></a>

## llvm::NoFolder::CreateExactUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 94 · function

```
Instruction * llvm::NoFolder::CreateExactUDiv(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateExactUDiv с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–96

```
95 Возвращает BinaryOperator::CreateExactUDiv(LHS, RHS)
```

<a id="sym-1927590"></a>

## llvm::NoFolder::CreateSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 97 · function

```
Instruction * llvm::NoFolder::CreateSDiv(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 97–102

```
99 Если (!isExact)
100   Возвращает BinaryOperator::CreateSDiv(LHS, RHS)
101 Возвращает BinaryOperator::CreateExactSDiv(LHS, RHS)
```

<a id="sym-1927591"></a>

## llvm::NoFolder::CreateExactSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 103 · function

```
Instruction * llvm::NoFolder::CreateExactSDiv(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateExactSDiv с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает BinaryOperator::CreateExactSDiv(LHS, RHS)
```

<a id="sym-1927592"></a>

## llvm::NoFolder::CreateFDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 106 · function

```
Instruction * llvm::NoFolder::CreateFDiv(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateFDiv с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–108

```
107 Возвращает BinaryOperator::CreateFDiv(LHS, RHS)
```

<a id="sym-1927593"></a>

## llvm::NoFolder::CreateURem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 109 · function

```
Instruction * llvm::NoFolder::CreateURem(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateURem с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–111

```
110 Возвращает BinaryOperator::CreateURem(LHS, RHS)
```

<a id="sym-1927594"></a>

## llvm::NoFolder::CreateSRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 112 · function

```
Instruction * llvm::NoFolder::CreateSRem(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateSRem с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–114

```
113 Возвращает BinaryOperator::CreateSRem(LHS, RHS)
```

<a id="sym-1927595"></a>

## llvm::NoFolder::CreateFRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 115 · function

```
Instruction * llvm::NoFolder::CreateFRem(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateFRem с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–117

```
116 Возвращает BinaryOperator::CreateFRem(LHS, RHS)
```

<a id="sym-1927596"></a>

## llvm::NoFolder::CreateShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 118 · function

```
Instruction * llvm::NoFolder::CreateShl(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 118–124

```
120 Объявляет — BinaryOperator *BO = BinaryOperator::CreateShl(LHS, RHS);
121 Если (HasNUW)
121   Вызывает BO->setHasNoUnsignedWrap()
122 Если (HasNSW)
122   Вызывает BO->setHasNoSignedWrap()
123 Возвращает BO
```

<a id="sym-1927597"></a>

## llvm::NoFolder::CreateLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 125 · function

```
Instruction * llvm::NoFolder::CreateLShr(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 125–130

```
127 Если (!isExact)
128   Возвращает BinaryOperator::CreateLShr(LHS, RHS)
129 Возвращает BinaryOperator::CreateExactLShr(LHS, RHS)
```

<a id="sym-1927598"></a>

## llvm::NoFolder::CreateAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 131 · function

```
Instruction * llvm::NoFolder::CreateAShr(Constant * LHS,Constant * RHS,bool isExact=false) const
```

AST · строки 131–136

```
133 Если (!isExact)
134   Возвращает BinaryOperator::CreateAShr(LHS, RHS)
135 Возвращает BinaryOperator::CreateExactAShr(LHS, RHS)
```

<a id="sym-1927599"></a>

## llvm::NoFolder::CreateAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 137 · function

```
Instruction * llvm::NoFolder::CreateAnd(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateAnd с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает BinaryOperator::CreateAnd(LHS, RHS)
```

<a id="sym-1927600"></a>

## llvm::NoFolder::CreateOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 140 · function

```
Instruction * llvm::NoFolder::CreateOr(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateOr с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает BinaryOperator::CreateOr(LHS, RHS)
```

<a id="sym-1927601"></a>

## llvm::NoFolder::CreateXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 143 · function

```
Instruction * llvm::NoFolder::CreateXor(Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::CreateXor с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–145

```
144 Возвращает BinaryOperator::CreateXor(LHS, RHS)
```

<a id="sym-1927602"></a>

## llvm::NoFolder::CreateBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 147 · function

```
Instruction * llvm::NoFolder::CreateBinOp(Instruction::BinaryOps Opc,Constant * LHS,Constant * RHS) const
```

Возвращает результат BinaryOperator::Create с аргументами Opc, LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает BinaryOperator::Create(Opc, LHS, RHS)
```

<a id="sym-1927603"></a>

## llvm::NoFolder::CreateNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 156 · function

```
Instruction * llvm::NoFolder::CreateNeg(Constant * C,bool HasNUW=false,bool HasNSW=false) const
```

AST · строки 156–162

```
158 Объявляет — BinaryOperator *BO = BinaryOperator::CreateNeg(C);
159 Если (HasNUW)
159   Вызывает BO->setHasNoUnsignedWrap()
160 Если (HasNSW)
160   Вызывает BO->setHasNoSignedWrap()
161 Возвращает BO
```

<a id="sym-1927604"></a>

## llvm::NoFolder::CreateNSWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 163 · function

```
Instruction * llvm::NoFolder::CreateNSWNeg(Constant * C) const
```

Возвращает результат BinaryOperator::CreateNSWNeg с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает BinaryOperator::CreateNSWNeg(C)
```

<a id="sym-1927605"></a>

## llvm::NoFolder::CreateNUWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 166 · function

```
Instruction * llvm::NoFolder::CreateNUWNeg(Constant * C) const
```

Возвращает результат BinaryOperator::CreateNUWNeg с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает BinaryOperator::CreateNUWNeg(C)
```

<a id="sym-1927606"></a>

## llvm::NoFolder::CreateFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 169 · function

```
Instruction * llvm::NoFolder::CreateFNeg(Constant * C) const
```

Возвращает результат BinaryOperator::CreateFNeg с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает BinaryOperator::CreateFNeg(C)
```

<a id="sym-1927607"></a>

## llvm::NoFolder::CreateNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 172 · function

```
Instruction * llvm::NoFolder::CreateNot(Constant * C) const
```

Возвращает результат BinaryOperator::CreateNot с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает BinaryOperator::CreateNot(C)
```

<a id="sym-1927608"></a>

## llvm::NoFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 180 · function

```
Constant * llvm::NoFolder::CreateGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList) const
```

Возвращает результат ConstantExpr::getGetElementPtr с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает ConstantExpr::getGetElementPtr(Ty, C, IdxList)
```

<a id="sym-1927609"></a>

## llvm::NoFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 184 · function

```
Constant * llvm::NoFolder::CreateGetElementPtr(Type * Ty,Constant * C,Constant * Idx) const
```

Возвращает результат ConstantExpr::getGetElementPtr с аргументами Ty, C, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–189

```
188 Возвращает ConstantExpr::getGetElementPtr(Ty, C, Idx)
```

<a id="sym-1927610"></a>

## llvm::NoFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 190 · function

```
Instruction * llvm::NoFolder::CreateGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList) const
```

Возвращает результат GetElementPtrInst::Create с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GetElementPtrInst::Create(Ty, C, IdxList)
```

<a id="sym-1927611"></a>

## llvm::NoFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 195 · function

```
Constant * llvm::NoFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList) const
```

Возвращает результат ConstantExpr::getInBoundsGetElementPtr с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает ConstantExpr::getInBoundsGetElementPtr(Ty, C, IdxList)
```

<a id="sym-1927612"></a>

## llvm::NoFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 199 · function

```
Constant * llvm::NoFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,Constant * Idx) const
```

Возвращает результат ConstantExpr::getInBoundsGetElementPtr с аргументами Ty, C, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–205

```
204 Возвращает ConstantExpr::getInBoundsGetElementPtr(Ty, C, Idx)
```

<a id="sym-1927613"></a>

## llvm::NoFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 206 · function

```
Instruction * llvm::NoFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList) const
```

Возвращает результат GetElementPtrInst::CreateInBounds с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает GetElementPtrInst::CreateInBounds(Ty, C, IdxList)
```

<a id="sym-1927614"></a>

## llvm::NoFolder::CreateCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 215 · function

```
Instruction * llvm::NoFolder::CreateCast(Instruction::CastOps Op,Constant * C,Type * DestTy) const
```

Возвращает результат CastInst::Create с аргументами Op, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает CastInst::Create(Op, C, DestTy)
```

<a id="sym-1927615"></a>

## llvm::NoFolder::CreatePointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 219 · function

```
Instruction * llvm::NoFolder::CreatePointerCast(Constant * C,Type * DestTy) const
```

Возвращает результат CastInst::CreatePointerCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–221

```
220 Возвращает CastInst::CreatePointerCast(C, DestTy)
```

<a id="sym-1927616"></a>

## llvm::NoFolder::CreateIntCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 222 · function

```
Instruction * llvm::NoFolder::CreateIntCast(Constant * C,Type * DestTy,bool isSigned) const
```

Возвращает результат CastInst::CreateIntegerCast с аргументами C, DestTy, isSigned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает CastInst::CreateIntegerCast(C, DestTy, isSigned)
```

<a id="sym-1927617"></a>

## llvm::NoFolder::CreateFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 226 · function

```
Instruction * llvm::NoFolder::CreateFPCast(Constant * C,Type * DestTy) const
```

Возвращает результат CastInst::CreateFPCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–228

```
227 Возвращает CastInst::CreateFPCast(C, DestTy)
```

<a id="sym-1927618"></a>

## llvm::NoFolder::CreateBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 230 · function

```
Instruction * llvm::NoFolder::CreateBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::BitCast, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–232

```
231 Возвращает CreateCast(Instruction::BitCast, C, DestTy)
```

<a id="sym-1927619"></a>

## llvm::NoFolder::CreateIntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 233 · function

```
Instruction * llvm::NoFolder::CreateIntToPtr(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::IntToPtr, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–235

```
234 Возвращает CreateCast(Instruction::IntToPtr, C, DestTy)
```

<a id="sym-1927620"></a>

## llvm::NoFolder::CreatePtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 236 · function

```
Instruction * llvm::NoFolder::CreatePtrToInt(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::PtrToInt, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–238

```
237 Возвращает CreateCast(Instruction::PtrToInt, C, DestTy)
```

<a id="sym-1927621"></a>

## llvm::NoFolder::CreateZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 239 · function

```
Instruction * llvm::NoFolder::CreateZExtOrBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат CastInst::CreateZExtOrBitCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–241

```
240 Возвращает CastInst::CreateZExtOrBitCast(C, DestTy)
```

<a id="sym-1927622"></a>

## llvm::NoFolder::CreateSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 242 · function

```
Instruction * llvm::NoFolder::CreateSExtOrBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат CastInst::CreateSExtOrBitCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–244

```
243 Возвращает CastInst::CreateSExtOrBitCast(C, DestTy)
```

<a id="sym-1927623"></a>

## llvm::NoFolder::CreateTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 246 · function

```
Instruction * llvm::NoFolder::CreateTruncOrBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат CastInst::CreateTruncOrBitCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает CastInst::CreateTruncOrBitCast(C, DestTy)
```

<a id="sym-1927624"></a>

## llvm::NoFolder::CreateICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 254 · function

```
Instruction * llvm::NoFolder::CreateICmp(CmpInst::Predicate P,Constant * LHS,Constant * RHS) const
```

AST · строки 254–257

```
256 Возвращает new ICmpInst(P, LHS, RHS)
```

<a id="sym-1927625"></a>

## llvm::NoFolder::CreateFCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 258 · function

```
Instruction * llvm::NoFolder::CreateFCmp(CmpInst::Predicate P,Constant * LHS,Constant * RHS) const
```

AST · строки 258–261

```
260 Возвращает new FCmpInst(P, LHS, RHS)
```

<a id="sym-1927626"></a>

## llvm::NoFolder::CreateSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 267 · function

```
Instruction * llvm::NoFolder::CreateSelect(Constant * C,Constant * True,Constant * False) const
```

Возвращает результат SelectInst::Create с аргументами C, True, False. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает SelectInst::Create(C, True, False)
```

<a id="sym-1927627"></a>

## llvm::NoFolder::CreateExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 272 · function

```
Instruction * llvm::NoFolder::CreateExtractElement(Constant * Vec,Constant * Idx) const
```

Возвращает результат ExtractElementInst::Create с аргументами Vec, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–274

```
273 Возвращает ExtractElementInst::Create(Vec, Idx)
```

<a id="sym-1927628"></a>

## llvm::NoFolder::CreateInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 276 · function

```
Instruction * llvm::NoFolder::CreateInsertElement(Constant * Vec,Constant * NewElt,Constant * Idx) const
```

Возвращает результат InsertElementInst::Create с аргументами Vec, NewElt, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает InsertElementInst::Create(Vec, NewElt, Idx)
```

<a id="sym-1927629"></a>

## llvm::NoFolder::CreateShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 281 · function

```
Instruction * llvm::NoFolder::CreateShuffleVector(Constant * V1,Constant * V2,Constant * Mask) const
```

AST · строки 281–284

```
283 Возвращает new ShuffleVectorInst(V1, V2, Mask)
```

<a id="sym-1927630"></a>

## llvm::NoFolder::CreateExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 286 · function

```
Instruction * llvm::NoFolder::CreateExtractValue(Constant * Agg,ArrayRef<unsigned> IdxList) const
```

Возвращает результат ExtractValueInst::Create с аргументами Agg, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает ExtractValueInst::Create(Agg, IdxList)
```

<a id="sym-1927631"></a>

## llvm::NoFolder::CreateInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/NoFolder.h, строка 291 · function

```
Instruction * llvm::NoFolder::CreateInsertValue(Constant * Agg,Constant * Val,ArrayRef<unsigned> IdxList) const
```

Возвращает результат InsertValueInst::Create с аргументами Agg, Val, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает InsertValueInst::Create(Agg, Val, IdxList)
```

<a id="sym-1927632"></a>

## llvm::FixedNumOperandTraits::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 32 · function

```
Use * llvm::FixedNumOperandTraits::op_begin(SubClass * U)
```

AST · строки 32–34

```
33 Возвращает reinterpret_cast<Use*>(U) - ARITY
```

<a id="sym-1927633"></a>

## llvm::FixedNumOperandTraits::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 35 · function

```
Use * llvm::FixedNumOperandTraits::op_end(SubClass * U)
```

AST · строки 35–37

```
36 Возвращает reinterpret_cast<Use*>(U)
```

<a id="sym-1927634"></a>

## llvm::FixedNumOperandTraits::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 38 · function

```
unsigned llvm::FixedNumOperandTraits::operands(const User *)
```

AST · строки 38–40

```
39 Возвращает ARITY
```

<a id="sym-1927635"></a>

## llvm::OptionalOperandTraits::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 52 · function

```
unsigned llvm::OptionalOperandTraits::operands(const User * U)
```

Возвращает результат U->getNumOperands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает U->getNumOperands()
```

<a id="sym-1927636"></a>

## llvm::VariadicOperandTraits::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 67 · function

```
Use * llvm::VariadicOperandTraits::op_begin(SubClass * U)
```

AST · строки 67–69

```
68 Возвращает reinterpret_cast<Use*>(U) - static_cast<User*>(U)->getNumOperands()
```

<a id="sym-1927637"></a>

## llvm::VariadicOperandTraits::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 70 · function

```
Use * llvm::VariadicOperandTraits::op_end(SubClass * U)
```

AST · строки 70–72

```
71 Возвращает reinterpret_cast<Use*>(U)
```

<a id="sym-1927638"></a>

## llvm::VariadicOperandTraits::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 73 · function

```
unsigned llvm::VariadicOperandTraits::operands(const User * U)
```

Возвращает результат U->getNumOperands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает U->getNumOperands()
```

<a id="sym-1927639"></a>

## llvm::HungoffOperandTraits::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 95 · function

```
Use * llvm::HungoffOperandTraits::op_begin(User * U)
```

Возвращает результат U->getOperandList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает U->getOperandList()
```

<a id="sym-1927640"></a>

## llvm::HungoffOperandTraits::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 98 · function

```
Use * llvm::HungoffOperandTraits::op_end(User * U)
```

AST · строки 98–100

```
99 Возвращает U->getOperandList() + U->getNumOperands()
```

<a id="sym-1927641"></a>

## llvm::HungoffOperandTraits::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/OperandTraits.h, строка 101 · function

```
unsigned llvm::HungoffOperandTraits::operands(const User * U)
```

Возвращает результат U->getNumOperands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает U->getNumOperands()
```

<a id="sym-1927642"></a>

## llvm::Operator::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 36 · prototype

```
void * llvm::Operator::operator new(size_t,unsigned)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927643"></a>

## llvm::Operator::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 37 · prototype

```
void * llvm::Operator::operator new(size_t s)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927644"></a>

## llvm::Operator::Operator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 38 · prototype

```
llvm::Operator::Operator()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927645"></a>

## llvm::Operator::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 48 · function

```
unsigned llvm::Operator::getOpcode() const
```

AST · строки 48–52

```
49 Если (const Instruction *I = dyn_cast<Instruction>(this))
50   Возвращает I->getOpcode()
51 Возвращает cast<ConstantExpr>(this)->getOpcode()
```

<a id="sym-1927646"></a>

## llvm::Operator::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 56 · function

```
unsigned llvm::Operator::getOpcode(const Value * V)
```

AST · строки 56–62

```
57 Если (const Instruction *I = dyn_cast<Instruction>(V))
58   Возвращает I->getOpcode()
59 Если (const ConstantExpr *CE = dyn_cast<ConstantExpr>(V))
60   Возвращает CE->getOpcode()
61 Возвращает Instruction::UserOp1
```

<a id="sym-1927647"></a>

## llvm::Operator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 64 · function

```
bool llvm::Operator::classof(const Instruction *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1927648"></a>

## llvm::Operator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 65 · function

```
bool llvm::Operator::classof(const ConstantExpr *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-1927649"></a>

## llvm::Operator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 66 · function

```
bool llvm::Operator::classof(const Value * V)
```

AST · строки 66–68

```
67 Возвращает isa<Instruction>(V) || isa<ConstantExpr>(V)
```

<a id="sym-1927650"></a>

## llvm::OverflowingBinaryOperator::setHasNoUnsignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 84 · function

```
void llvm::OverflowingBinaryOperator::setHasNoUnsignedWrap(bool B)
```

AST · строки 84–87

```
85 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~NoUnsignedWrap) | (B ? NoUnsignedWrap : 0)
```

<a id="sym-1927651"></a>

## llvm::OverflowingBinaryOperator::setHasNoSignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 88 · function

```
void llvm::OverflowingBinaryOperator::setHasNoSignedWrap(bool B)
```

AST · строки 88–91

```
89 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~NoSignedWrap) | (B ? NoSignedWrap : 0)
```

<a id="sym-1927652"></a>

## llvm::OverflowingBinaryOperator::hasNoUnsignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 96 · function

```
bool llvm::OverflowingBinaryOperator::hasNoUnsignedWrap() const
```

AST · строки 96–98

```
97 Возвращает SubclassOptionalData & NoUnsignedWrap
```

<a id="sym-1927653"></a>

## llvm::OverflowingBinaryOperator::hasNoSignedWrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 102 · function

```
bool llvm::OverflowingBinaryOperator::hasNoSignedWrap() const
```

AST · строки 102–104

```
103 Возвращает (SubclassOptionalData & NoSignedWrap) != 0
```

<a id="sym-1927654"></a>

## llvm::OverflowingBinaryOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 106 · function

```
bool llvm::OverflowingBinaryOperator::classof(const Instruction * I)
```

AST · строки 106–111

```
107 Возвращает I->getOpcode() == Instruction::Add || I->getOpcode() == Instruction::Sub || I->getOpcode() == Instruction::Mul || I->getOpcode() == Instruction::Shl
```

<a id="sym-1927655"></a>

## llvm::OverflowingBinaryOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 112 · function

```
bool llvm::OverflowingBinaryOperator::classof(const ConstantExpr * CE)
```

AST · строки 112–117

```
113 Возвращает CE->getOpcode() == Instruction::Add || CE->getOpcode() == Instruction::Sub || CE->getOpcode() == Instruction::Mul || CE->getOpcode() == Instruction::Shl
```

<a id="sym-1927656"></a>

## llvm::OverflowingBinaryOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 118 · function

```
bool llvm::OverflowingBinaryOperator::classof(const Value * V)
```

AST · строки 118–121

```
119 Возвращает (isa<Instruction>(V) && classof(cast<Instruction>(V))) || (isa<ConstantExpr>(V) && classof(cast<ConstantExpr>(V)))
```

<a id="sym-1927657"></a>

## llvm::PossiblyExactOperator::setIsExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 135 · function

```
void llvm::PossiblyExactOperator::setIsExact(bool B)
```

AST · строки 135–137

```
136 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~IsExact) | (B ? IsExact : 0)
```

<a id="sym-1927658"></a>

## llvm::PossiblyExactOperator::isExact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 141 · function

```
bool llvm::PossiblyExactOperator::isExact() const
```

AST · строки 141–143

```
142 Возвращает SubclassOptionalData & IsExact
```

<a id="sym-1927659"></a>

## llvm::PossiblyExactOperator::isPossiblyExactOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 145 · function

```
bool llvm::PossiblyExactOperator::isPossiblyExactOpcode(unsigned OpC)
```

AST · строки 145–150

```
146 Возвращает OpC == Instruction::SDiv || OpC == Instruction::UDiv || OpC == Instruction::AShr || OpC == Instruction::LShr
```

<a id="sym-1927660"></a>

## llvm::PossiblyExactOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 151 · function

```
bool llvm::PossiblyExactOperator::classof(const ConstantExpr * CE)
```

AST · строки 151–153

```
152 Возвращает isPossiblyExactOpcode(CE->getOpcode())
```

<a id="sym-1927661"></a>

## llvm::PossiblyExactOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 154 · function

```
bool llvm::PossiblyExactOperator::classof(const Instruction * I)
```

AST · строки 154–156

```
155 Возвращает isPossiblyExactOpcode(I->getOpcode())
```

<a id="sym-1927662"></a>

## llvm::PossiblyExactOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 157 · function

```
bool llvm::PossiblyExactOperator::classof(const Value * V)
```

AST · строки 157–160

```
158 Возвращает (isa<Instruction>(V) && classof(cast<Instruction>(V))) || (isa<ConstantExpr>(V) && classof(cast<ConstantExpr>(V)))
```

<a id="sym-1927663"></a>

## llvm::FastMathFlags::FastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 168 · function

```
llvm::FastMathFlags::FastMathFlags(unsigned F)
```

AST · строки 168–168

```
168 Инициализирует — : Flags(F)
168 Пустое тело функции.
```

<a id="sym-1927664"></a>

## llvm::FastMathFlags::FastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 179 · function

```
llvm::FastMathFlags::FastMathFlags()
```

AST · строки 179–180

```
179 Инициализирует — : Flags(0)
180 Пустое тело функции.
```

<a id="sym-1927665"></a>

## llvm::FastMathFlags::any

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 183 · function

```
bool llvm::FastMathFlags::any() const
```

Результат определяет оператор != для левого операнда Flags и правого операнда 0.

AST · строки 183–183

```
183 Возвращает Flags != 0
```

<a id="sym-1927666"></a>

## llvm::FastMathFlags::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 186 · function

```
void llvm::FastMathFlags::clear()
```

Выполняет присваивание Flags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–186

```
186 Записывает в Flags значение 0
```

<a id="sym-1927667"></a>

## llvm::FastMathFlags::noNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 189 · function

```
bool llvm::FastMathFlags::noNaNs() const
```

AST · строки 189–189

```
189 Возвращает 0 != (Flags & NoNaNs)
```

<a id="sym-1927668"></a>

## llvm::FastMathFlags::noInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 190 · function

```
bool llvm::FastMathFlags::noInfs() const
```

AST · строки 190–190

```
190 Возвращает 0 != (Flags & NoInfs)
```

<a id="sym-1927669"></a>

## llvm::FastMathFlags::noSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 191 · function

```
bool llvm::FastMathFlags::noSignedZeros() const
```

AST · строки 191–191

```
191 Возвращает 0 != (Flags & NoSignedZeros)
```

<a id="sym-1927670"></a>

## llvm::FastMathFlags::allowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 192 · function

```
bool llvm::FastMathFlags::allowReciprocal() const
```

AST · строки 192–192

```
192 Возвращает 0 != (Flags & AllowReciprocal)
```

<a id="sym-1927671"></a>

## llvm::FastMathFlags::unsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 193 · function

```
bool llvm::FastMathFlags::unsafeAlgebra() const
```

AST · строки 193–193

```
193 Возвращает 0 != (Flags & UnsafeAlgebra)
```

<a id="sym-1927672"></a>

## llvm::FastMathFlags::setNoNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 196 · function

```
void llvm::FastMathFlags::setNoNaNs()
```

AST · строки 196–196

```
196 Обновляет Flags операцией |= с NoNaNs
```

<a id="sym-1927673"></a>

## llvm::FastMathFlags::setNoInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 197 · function

```
void llvm::FastMathFlags::setNoInfs()
```

AST · строки 197–197

```
197 Обновляет Flags операцией |= с NoInfs
```

<a id="sym-1927674"></a>

## llvm::FastMathFlags::setNoSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 198 · function

```
void llvm::FastMathFlags::setNoSignedZeros()
```

AST · строки 198–198

```
198 Обновляет Flags операцией |= с NoSignedZeros
```

<a id="sym-1927675"></a>

## llvm::FastMathFlags::setAllowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 199 · function

```
void llvm::FastMathFlags::setAllowReciprocal()
```

AST · строки 199–199

```
199 Обновляет Flags операцией |= с AllowReciprocal
```

<a id="sym-1927676"></a>

## llvm::FastMathFlags::setUnsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 200 · function

```
void llvm::FastMathFlags::setUnsafeAlgebra()
```

AST · строки 200–206

```
201 Обновляет Flags операцией |= с UnsafeAlgebra
202 Вызывает setNoNaNs()
203 Вызывает setNoInfs()
204 Вызывает setNoSignedZeros()
205 Вызывает setAllowReciprocal()
```

<a id="sym-1927677"></a>

## llvm::FastMathFlags::setUnsafeAlgebraHLSL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 208 · function

```
void llvm::FastMathFlags::setUnsafeAlgebraHLSL()
```

AST · строки 208–214

```
209 Обновляет Flags операцией |= с UnsafeAlgebra
211 Вызывает setNoInfs()
212 Вызывает setNoSignedZeros()
213 Вызывает setAllowReciprocal()
```

<a id="sym-1927678"></a>

## llvm::FastMathFlags::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 217 · function

```
void llvm::FastMathFlags::operator &=(const FastMathFlags & OtherFlags)
```

AST · строки 217–219

```
218 Обновляет Flags операцией &= с OtherFlags.Flags
```

<a id="sym-1927679"></a>

## llvm::FPMathOperator::setHasUnsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 229 · function

```
void llvm::FPMathOperator::setHasUnsafeAlgebra(bool B)
```

AST · строки 229–241

```
230 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~FastMathFlags::UnsafeAlgebra) | (B ? FastMathFlags::UnsafeAlgebra : 0)
235 Если (B)
236   Вызывает setHasNoNaNs(true)
237   Вызывает setHasNoInfs(true)
238   Вызывает setHasNoSignedZeros(true)
239   Вызывает setHasAllowReciprocal(true)
```

<a id="sym-1927680"></a>

## llvm::FPMathOperator::setHasNoNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 242 · function

```
void llvm::FPMathOperator::setHasNoNaNs(bool B)
```

AST · строки 242–246

```
243 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~FastMathFlags::NoNaNs) | (B ? FastMathFlags::NoNaNs : 0)
```

<a id="sym-1927681"></a>

## llvm::FPMathOperator::setHasNoInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 247 · function

```
void llvm::FPMathOperator::setHasNoInfs(bool B)
```

AST · строки 247–251

```
248 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~FastMathFlags::NoInfs) | (B ? FastMathFlags::NoInfs : 0)
```

<a id="sym-1927682"></a>

## llvm::FPMathOperator::setHasNoSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 252 · function

```
void llvm::FPMathOperator::setHasNoSignedZeros(bool B)
```

AST · строки 252–256

```
253 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~FastMathFlags::NoSignedZeros) | (B ? FastMathFlags::NoSignedZeros : 0)
```

<a id="sym-1927683"></a>

## llvm::FPMathOperator::setHasAllowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 257 · function

```
void llvm::FPMathOperator::setHasAllowReciprocal(bool B)
```

AST · строки 257–261

```
258 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~FastMathFlags::AllowReciprocal) | (B ? FastMathFlags::AllowReciprocal : 0)
```

<a id="sym-1927684"></a>

## llvm::FPMathOperator::setFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 265 · function

```
void llvm::FPMathOperator::setFastMathFlags(FastMathFlags FMF)
```

AST · строки 265–267

```
266 Обновляет SubclassOptionalData операцией |= с FMF.Flags
```

<a id="sym-1927685"></a>

## llvm::FPMathOperator::copyFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 271 · function

```
void llvm::FPMathOperator::copyFastMathFlags(FastMathFlags FMF)
```

Выполняет присваивание SubclassOptionalData из FMF.Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–273

```
272 Записывает в SubclassOptionalData значение FMF.Flags
```

<a id="sym-1927686"></a>

## llvm::FPMathOperator::hasUnsafeAlgebra

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 278 · function

```
bool llvm::FPMathOperator::hasUnsafeAlgebra() const
```

AST · строки 278–280

```
279 Возвращает (SubclassOptionalData & FastMathFlags::UnsafeAlgebra) != 0
```

<a id="sym-1927687"></a>

## llvm::FPMathOperator::hasNoNaNs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 284 · function

```
bool llvm::FPMathOperator::hasNoNaNs() const
```

AST · строки 284–286

```
285 Возвращает (SubclassOptionalData & FastMathFlags::NoNaNs) != 0
```

<a id="sym-1927688"></a>

## llvm::FPMathOperator::hasNoInfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 290 · function

```
bool llvm::FPMathOperator::hasNoInfs() const
```

AST · строки 290–292

```
291 Возвращает (SubclassOptionalData & FastMathFlags::NoInfs) != 0
```

<a id="sym-1927689"></a>

## llvm::FPMathOperator::hasNoSignedZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 296 · function

```
bool llvm::FPMathOperator::hasNoSignedZeros() const
```

AST · строки 296–298

```
297 Возвращает (SubclassOptionalData & FastMathFlags::NoSignedZeros) != 0
```

<a id="sym-1927690"></a>

## llvm::FPMathOperator::hasAllowReciprocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 302 · function

```
bool llvm::FPMathOperator::hasAllowReciprocal() const
```

AST · строки 302–304

```
303 Возвращает (SubclassOptionalData & FastMathFlags::AllowReciprocal) != 0
```

<a id="sym-1927691"></a>

## llvm::FPMathOperator::getFastMathFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 307 · function

```
FastMathFlags llvm::FPMathOperator::getFastMathFlags() const
```

Возвращает результат FastMathFlags с аргументами SubclassOptionalData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–309

```
308 Возвращает FastMathFlags(SubclassOptionalData)
```

<a id="sym-1927692"></a>

## llvm::FPMathOperator::getFPAccuracy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 314 · prototype

```
float llvm::FPMathOperator::getFPAccuracy() const
```

Комментарий исходника

```
\brief Get the maximum error permitted by this operation in ULPs.  An
accuracy of 0.0 means that the operation should be performed with the
default precision.
```

<a id="sym-1927693"></a>

## llvm::FPMathOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 316 · function

```
bool llvm::FPMathOperator::classof(const Instruction * I)
```

AST · строки 316–319

```
317 Возвращает I->getType()->isFPOrFPVectorTy() || I->getOpcode() == Instruction::FCmp
```

<a id="sym-1927694"></a>

## llvm::FPMathOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 320 · function

```
bool llvm::FPMathOperator::classof(const Value * V)
```

AST · строки 320–322

```
321 Возвращает isa<Instruction>(V) && classof(cast<Instruction>(V))
```

<a id="sym-1927695"></a>

## llvm::ConcreteOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 330 · function

```
bool llvm::ConcreteOperator::classof(const Instruction * I)
```

AST · строки 330–332

```
331 Возвращает I->getOpcode() == Opc
```

<a id="sym-1927696"></a>

## llvm::ConcreteOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 333 · function

```
bool llvm::ConcreteOperator::classof(const ConstantExpr * CE)
```

AST · строки 333–335

```
334 Возвращает CE->getOpcode() == Opc
```

<a id="sym-1927697"></a>

## llvm::ConcreteOperator::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 336 · function

```
bool llvm::ConcreteOperator::classof(const Value * V)
```

AST · строки 336–339

```
337 Возвращает (isa<Instruction>(V) && classof(cast<Instruction>(V))) || (isa<ConstantExpr>(V) && classof(cast<ConstantExpr>(V)))
```

<a id="sym-1927698"></a>

## llvm::GEPOperator::setIsInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 381 · function

```
void llvm::GEPOperator::setIsInBounds(bool B)
```

AST · строки 381–384

```
382 Записывает в SubclassOptionalData значение (SubclassOptionalData & ~IsInBounds) | (B * IsInBounds)
```

<a id="sym-1927699"></a>

## llvm::GEPOperator::isInBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 388 · function

```
bool llvm::GEPOperator::isInBounds() const
```

AST · строки 388–390

```
389 Возвращает SubclassOptionalData & IsInBounds
```

<a id="sym-1927700"></a>

## llvm::GEPOperator::idx_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 392 · function

```
op_iterator llvm::GEPOperator::idx_begin()
```

AST · строки 392–392

```
392 Возвращает op_begin()+1
```

<a id="sym-1927701"></a>

## llvm::GEPOperator::idx_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 393 · function

```
const_op_iterator llvm::GEPOperator::idx_begin() const
```

AST · строки 393–393

```
393 Возвращает op_begin()+1
```

<a id="sym-1927702"></a>

## llvm::GEPOperator::idx_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 394 · function

```
op_iterator llvm::GEPOperator::idx_end()
```

Возвращает результат op_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает op_end()
```

<a id="sym-1927703"></a>

## llvm::GEPOperator::idx_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 395 · function

```
const_op_iterator llvm::GEPOperator::idx_end() const
```

Возвращает результат op_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает op_end()
```

<a id="sym-1927704"></a>

## llvm::GEPOperator::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 397 · function

```
Value * llvm::GEPOperator::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–399

```
398 Возвращает getOperand(0)
```

<a id="sym-1927705"></a>

## llvm::GEPOperator::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 400 · function

```
const Value * llvm::GEPOperator::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–402

```
401 Возвращает getOperand(0)
```

<a id="sym-1927706"></a>

## llvm::GEPOperator::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 403 · function

```
unsigned llvm::GEPOperator::getPointerOperandIndex()
```

AST · строки 403–405

```
404 Возвращает 0U
```

<a id="sym-1927707"></a>

## llvm::GEPOperator::getPointerOperandType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 408 · function

```
Type * llvm::GEPOperator::getPointerOperandType() const
```

AST · строки 408–410

```
409 Возвращает getPointerOperand()->getType()
```

<a id="sym-1927708"></a>

## llvm::GEPOperator::getSourceElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 412 · prototype

```
Type * llvm::GEPOperator::getSourceElementType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1927709"></a>

## llvm::GEPOperator::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 415 · function

```
unsigned llvm::GEPOperator::getPointerAddressSpace() const
```

AST · строки 415–417

```
416 Возвращает getPointerOperandType()->getPointerAddressSpace()
```

<a id="sym-1927710"></a>

## llvm::GEPOperator::getNumIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 419 · function

```
unsigned llvm::GEPOperator::getNumIndices() const
```

AST · строки 419–421

```
420 Возвращает getNumOperands() - 1
```

<a id="sym-1927711"></a>

## llvm::GEPOperator::hasIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 423 · function

```
bool llvm::GEPOperator::hasIndices() const
```

AST · строки 423–425

```
424 Возвращает getNumOperands() > 1
```

<a id="sym-1927712"></a>

## llvm::GEPOperator::hasAllZeroIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 430 · function

```
bool llvm::GEPOperator::hasAllZeroIndices() const
```

AST · строки 430–438

```
431 Цикл — for (const_op_iterator I = idx_begin(), E = idx_end(); I != E; ++I)
432   Если (ConstantInt *C = dyn_cast<ConstantInt>(I))
433     Если (C->isZero())
434       Переходит к следующей итерации — continue;
435   Возвращает false
437 Возвращает true
```

<a id="sym-1927713"></a>

## llvm::GEPOperator::hasAllConstantIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 443 · function

```
bool llvm::GEPOperator::hasAllConstantIndices() const
```

AST · строки 443–449

```
444 Цикл — for (const_op_iterator I = idx_begin(), E = idx_end(); I != E; ++I)
445   Если (!isa<ConstantInt>(I))
446     Возвращает false
448 Возвращает true
```

<a id="sym-1927714"></a>

## llvm::GEPOperator::accumulateConstantOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 459 · prototype

```
bool llvm::GEPOperator::accumulateConstantOffset(const DataLayout & DL,APInt & Offset) const
```

Комментарий исходника

```
\brief Accumulate the constant address offset of this GEP if possible.

This routine accepts an APInt into which it will accumulate the constant
offset of this GEP if the GEP is in fact constant. If the GEP is not
all-constant, it returns false and the value of the offset APInt is
undefined (it is *not* preserved!). The APInt passed into this routine
must be at exactly as wide as the IntPtr type for the address space of the
base GEP pointer.
```

<a id="sym-1927715"></a>

## llvm::PtrToIntOperator::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 468 · function

```
Value * llvm::PtrToIntOperator::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–470

```
469 Возвращает getOperand(0)
```

<a id="sym-1927716"></a>

## llvm::PtrToIntOperator::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 471 · function

```
const Value * llvm::PtrToIntOperator::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–473

```
472 Возвращает getOperand(0)
```

<a id="sym-1927717"></a>

## llvm::PtrToIntOperator::getPointerOperandIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 474 · function

```
unsigned llvm::PtrToIntOperator::getPointerOperandIndex()
```

AST · строки 474–476

```
475 Возвращает 0U
```

<a id="sym-1927718"></a>

## llvm::PtrToIntOperator::getPointerOperandType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 479 · function

```
Type * llvm::PtrToIntOperator::getPointerOperandType() const
```

AST · строки 479–481

```
480 Возвращает getPointerOperand()->getType()
```

<a id="sym-1927719"></a>

## llvm::PtrToIntOperator::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 484 · function

```
unsigned llvm::PtrToIntOperator::getPointerAddressSpace() const
```

AST · строки 484–486

```
485 Возвращает cast<PointerType>(getPointerOperandType())->getAddressSpace()
```

<a id="sym-1927720"></a>

## llvm::BitCastOperator::getSrcTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 495 · function

```
Type * llvm::BitCastOperator::getSrcTy() const
```

AST · строки 495–497

```
496 Возвращает getOperand(0)->getType()
```

<a id="sym-1927721"></a>

## llvm::BitCastOperator::getDestTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 499 · function

```
Type * llvm::BitCastOperator::getDestTy() const
```

Возвращает результат getType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–501

```
500 Возвращает getType()
```

<a id="sym-1927722"></a>

## llvm::AddrSpaceCastOperator::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 511 · function

```
Value * llvm::AddrSpaceCastOperator::getPointerOperand()
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–511

```
511 Возвращает getOperand(0)
```

<a id="sym-1927723"></a>

## llvm::AddrSpaceCastOperator::getPointerOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 513 · function

```
const Value * llvm::AddrSpaceCastOperator::getPointerOperand() const
```

Возвращает результат getOperand с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–513

```
513 Возвращает getOperand(0)
```

<a id="sym-1927724"></a>

## llvm::AddrSpaceCastOperator::getSrcAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 515 · function

```
unsigned llvm::AddrSpaceCastOperator::getSrcAddressSpace() const
```

AST · строки 515–517

```
516 Возвращает getPointerOperand()->getType()->getPointerAddressSpace()
```

<a id="sym-1927725"></a>

## llvm::AddrSpaceCastOperator::getDestAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Operator.h, строка 519 · function

```
unsigned llvm::AddrSpaceCastOperator::getDestAddressSpace() const
```

AST · строки 519–521

```
520 Возвращает getType()->getPointerAddressSpace()
```

<a id="sym-1927726"></a>

## llvm::PreservedAnalyses::PreservedAnalyses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 73 · function

```
llvm::PreservedAnalyses::PreservedAnalyses()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1927727"></a>

## llvm::PreservedAnalyses::PreservedAnalyses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 74 · function

```
llvm::PreservedAnalyses::PreservedAnalyses(const PreservedAnalyses & Arg)
```

AST · строки 74–75

```
75 Инициализирует — : PreservedPassIDs(Arg.PreservedPassIDs)
75 Пустое тело функции.
```

<a id="sym-1927728"></a>

## llvm::PreservedAnalyses::PreservedAnalyses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 76 · function

```
llvm::PreservedAnalyses::PreservedAnalyses(PreservedAnalyses && Arg)
```

AST · строки 76–77

```
77 Инициализирует — : PreservedPassIDs(std::move(Arg.PreservedPassIDs))
77 Пустое тело функции.
```

<a id="sym-1927729"></a>

## llvm::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 78 · function

```
void llvm::swap(PreservedAnalyses & LHS,PreservedAnalyses & RHS)
```

AST · строки 78–81

```
79 Объявляет — using std::swap;
80 Вызывает swap(LHS.PreservedPassIDs, RHS.PreservedPassIDs)
```

<a id="sym-1927730"></a>

## llvm::PreservedAnalyses::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 82 · function

```
PreservedAnalyses & llvm::PreservedAnalyses::operator =(PreservedAnalyses RHS)
```

Границы Ctags · строки 82–85

```
83 Вызывает swap(*this, RHS)
84 Возвращает *this
```

<a id="sym-1927731"></a>

## llvm::PreservedAnalyses::none

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 88 · function

```
PreservedAnalyses llvm::PreservedAnalyses::none()
```

Возвращает результат PreservedAnalyses без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает PreservedAnalyses()
```

<a id="sym-1927732"></a>

## llvm::PreservedAnalyses::all

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 91 · function

```
PreservedAnalyses llvm::PreservedAnalyses::all()
```

AST · строки 91–95

```
92 Объявляет — PreservedAnalyses PA;
93 Вызывает PA.PreservedPassIDs.insert((void *)AllPassesID)
94 Возвращает PA
```

<a id="sym-1927733"></a>

## llvm::PreservedAnalyses::preserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 98 · function

```
void llvm::PreservedAnalyses::preserve()
```

AST · строки 98–98

```
98 Вызывает preserve(PassT::ID())
```

<a id="sym-1927734"></a>

## llvm::PreservedAnalyses::preserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 101 · function

```
void llvm::PreservedAnalyses::preserve(void * PassID)
```

AST · строки 101–104

```
102 Если (!areAllPreserved())
103   Вызывает PreservedPassIDs.insert(PassID)
```

<a id="sym-1927735"></a>

## llvm::PreservedAnalyses::intersect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 110 · function

```
void llvm::PreservedAnalyses::intersect(const PreservedAnalyses & Arg)
```

AST · строки 110–120

```
111 Если (Arg.areAllPreserved())
112   Завершает вызов без значения
113 Если (areAllPreserved())
114   Записывает в PreservedPassIDs значение Arg.PreservedPassIDs
115   Завершает вызов без значения
117 Перебор — for (void *P : PreservedPassIDs)
118   Если (!Arg.PreservedPassIDs.count(P))
119     Вызывает PreservedPassIDs.erase(P)
```

<a id="sym-1927736"></a>

## llvm::PreservedAnalyses::intersect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 126 · function

```
void llvm::PreservedAnalyses::intersect(PreservedAnalyses && Arg)
```

AST · строки 126–136

```
127 Если (Arg.areAllPreserved())
128   Завершает вызов без значения
129 Если (areAllPreserved())
130   Записывает в PreservedPassIDs значение std::move(Arg.PreservedPassIDs)
131   Завершает вызов без значения
133 Перебор — for (void *P : PreservedPassIDs)
134   Если (!Arg.PreservedPassIDs.count(P))
135     Вызывает PreservedPassIDs.erase(P)
```

<a id="sym-1927737"></a>

## llvm::PreservedAnalyses::preserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 139 · function

```
bool llvm::PreservedAnalyses::preserved() const
```

AST · строки 139–141

```
140 Возвращает preserved(PassT::ID())
```

<a id="sym-1927738"></a>

## llvm::PreservedAnalyses::preserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 145 · function

```
bool llvm::PreservedAnalyses::preserved(void * PassID) const
```

AST · строки 145–148

```
146 Возвращает PreservedPassIDs.count((void *)AllPassesID) || PreservedPassIDs.count(PassID)
```

<a id="sym-1927739"></a>

## llvm::PreservedAnalyses::areAllPreserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 154 · function

```
bool llvm::PreservedAnalyses::areAllPreserved() const
```

AST · строки 154–156

```
155 Возвращает PreservedPassIDs.count((void *)AllPassesID)
```

<a id="sym-1927740"></a>

## llvm::PassManager::PassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 185 · function

```
llvm::PassManager::PassManager(bool DebugLogging=false)
```

AST · строки 185–185

```
185 Инициализирует — : DebugLogging(DebugLogging)
185 Пустое тело функции.
```

<a id="sym-1927741"></a>

## llvm::PassManager::PassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 188 · function

```
llvm::PassManager::PassManager(PassManager && Arg)
```

AST · строки 188–190

```
189 Инициализирует — : Passes(std::move(Arg.Passes)), DebugLogging(std::move(Arg.DebugLogging))
190 Пустое тело функции.
```

<a id="sym-1927742"></a>

## llvm::PassManager::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 191 · function

```
PassManager & llvm::PassManager::operator =(PassManager && RHS)
```

Границы Ctags · строки 191–195

```
192 Записывает в Passes значение std::move(RHS.Passes)
193 Записывает в DebugLogging значение std::move(RHS.DebugLogging)
194 Возвращает *this
```

<a id="sym-1927743"></a>

## llvm::PassManager::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 198 · function

```
PreservedAnalyses llvm::PassManager::run(IRUnitT & IR,AnalysisManager<IRUnitT> * AM=nullptr)
```

AST · строки 198–233

```
199 Объявляет — PreservedAnalyses PA = PreservedAnalyses::all();
201 Если (DebugLogging)
202   Операция — dbgs() << "Starting pass manager run.\n"
204 Цикл — for (unsigned Idx = 0, Size = Passes.size(); Idx != Size; ++Idx)
205   Если (DebugLogging)
206     Операция — dbgs() << "Running pass: " << Passes[Idx]->name() << "\n"
208   Объявляет — PreservedAnalyses PassPA = Passes[Idx]->run(IR, AM);
215   Если (AM)
216     Записывает в PassPA значение AM->invalidate(IR, std::move(PassPA))
220   Вызывает PA.intersect(std::move(PassPA))
229 Если (DebugLogging)
230   Операция — dbgs() << "Finished pass manager run.\n"
232 Возвращает PA
```

<a id="sym-1927744"></a>

## llvm::PassManager::addPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 235 · function

```
void llvm::PassManager::addPass(PassT Pass)
```

AST · строки 235–238

```
236 Операция — typedef detail::PassModel<IRUnitT, PassT> PassModelT;
237 Вызывает Passes.emplace_back(new PassModelT(std::move(Pass)))
```

<a id="sym-1927745"></a>

## llvm::PassManager::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 240 · function

```
StringRef llvm::PassManager::name()
```

AST · строки 240–240

```
240 Возвращает "PassManager"
```

<a id="sym-1927746"></a>

## llvm::PassManager::PassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 245 · prototype

```
llvm::PassManager::PassManager(const PassManager &)
```

Явное объявление · строки 245–245

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927747"></a>

## llvm::PassManager::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 246 · prototype

```
PassManager & llvm::PassManager::operator =(const PassManager &)
```

Явное объявление · строки 246–246

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927748"></a>

## llvm::detail::AnalysisManagerBase::derived_this

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 280 · function

```
DerivedT * llvm::detail::AnalysisManagerBase::derived_this()
```

AST · строки 280–280

```
280 Возвращает static_cast<DerivedT *>(this)
```

<a id="sym-1927749"></a>

## llvm::detail::AnalysisManagerBase::derived_this

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 281 · function

```
const DerivedT * llvm::detail::AnalysisManagerBase::derived_this() const
```

AST · строки 281–283

```
282 Возвращает static_cast<const DerivedT *>(this)
```

<a id="sym-1927750"></a>

## llvm::detail::AnalysisManagerBase::AnalysisManagerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 285 · prototype

```
llvm::detail::AnalysisManagerBase::AnalysisManagerBase(const AnalysisManagerBase &)
```

Явное объявление · строки 285–285

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927751"></a>

## llvm::detail::AnalysisManagerBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 287 · prototype

```
AnalysisManagerBase & llvm::detail::AnalysisManagerBase::operator =(const AnalysisManagerBase &)
```

Явное объявление · строки 287–287

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927752"></a>

## llvm::detail::AnalysisManagerBase::AnalysisManagerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 298 · function

```
llvm::detail::AnalysisManagerBase::AnalysisManagerBase()
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1927753"></a>

## llvm::detail::AnalysisManagerBase::AnalysisManagerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 299 · function

```
llvm::detail::AnalysisManagerBase::AnalysisManagerBase(AnalysisManagerBase && Arg)
```

AST · строки 299–300

```
300 Инициализирует — : AnalysisPasses(std::move(Arg.AnalysisPasses))
300 Пустое тело функции.
```

<a id="sym-1927754"></a>

## llvm::detail::AnalysisManagerBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 301 · function

```
AnalysisManagerBase & llvm::detail::AnalysisManagerBase::operator =(AnalysisManagerBase && RHS)
```

Границы Ctags · строки 301–304

```
302 Записывает в AnalysisPasses значение std::move(RHS.AnalysisPasses)
303 Возвращает *this
```

<a id="sym-1927755"></a>

## llvm::detail::AnalysisManagerBase::getResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 311 · function

```
PassT::Result & llvm::detail::AnalysisManagerBase::getResult(IRUnitT & IR)
```

Границы Ctags · строки 311–320

```
312 Вызывает assert(AnalysisPasses.count(PassT::ID()) && "This analysis pass was not registered prior to being queried")
315 Объявляет — ResultConceptT &ResultConcept = derived_this()->getResultImpl(PassT::ID(), IR);
317 Операция — typedef detail::AnalysisResultModel<IRUnitT, PassT, typename PassT::Result> ResultModelT;
319 Возвращает static_cast<ResultModelT &>(ResultConcept).Result
```

<a id="sym-1927756"></a>

## llvm::detail::AnalysisManagerBase::getCachedResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 328 · function

```
PassT::Result * llvm::detail::AnalysisManagerBase::getCachedResult(IRUnitT & IR) const
```

AST · строки 328–340

```
329 Вызывает assert(AnalysisPasses.count(PassT::ID()) && "This analysis pass was not registered prior to being queried")
332 Объявляет — ResultConceptT *ResultConcept = derived_this()->getCachedResultImpl(PassT::ID(), IR);
334 Если (!ResultConcept)
335   Возвращает nullptr
337 Операция — typedef detail::AnalysisResultModel<IRUnitT, PassT, typename PassT::Result> ResultModelT;
339 Возвращает &static_cast<ResultModelT *>(ResultConcept)->Result
```

<a id="sym-1927757"></a>

## llvm::detail::AnalysisManagerBase::registerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 347 · function

```
void llvm::detail::AnalysisManagerBase::registerPass(PassT Pass)
```

AST · строки 347–352

```
348 Вызывает assert(!AnalysisPasses.count(PassT::ID()) && "Registered the same analysis pass twice!")
350 Операция — typedef detail::AnalysisPassModel<IRUnitT, PassT> PassModelT;
351 Вызывает AnalysisPasses[PassT::ID()].reset(new PassModelT(std::move(Pass)))
```

<a id="sym-1927758"></a>

## llvm::detail::AnalysisManagerBase::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 357 · function

```
void llvm::detail::AnalysisManagerBase::invalidate(IRUnitT & IR)
```

AST · строки 357–361

```
358 Вызывает assert(AnalysisPasses.count(PassT::ID()) && "This analysis pass was not registered prior to being invalidated")
360 Вызывает derived_this()->invalidateImpl(PassT::ID(), IR)
```

<a id="sym-1927759"></a>

## llvm::detail::AnalysisManagerBase::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 370 · function

```
PreservedAnalyses llvm::detail::AnalysisManagerBase::invalidate(IRUnitT & IR,PreservedAnalyses PA)
```

AST · строки 370–372

```
371 Возвращает derived_this()->invalidateImpl(IR, std::move(PA))
```

<a id="sym-1927760"></a>

## llvm::detail::AnalysisManagerBase::lookupPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 376 · function

```
PassConceptT & llvm::detail::AnalysisManagerBase::lookupPass(void * PassID)
```

Границы Ctags · строки 376–381

```
377 Объявляет — typename AnalysisPassMapT::iterator PI = AnalysisPasses.find(PassID);
378 Вызывает assert(PI != AnalysisPasses.end() && "Analysis passes must be registered prior to being queried!")
380 Возвращает *PI->second
```

<a id="sym-1927761"></a>

## llvm::detail::AnalysisManagerBase::lookupPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 384 · function

```
const PassConceptT & llvm::detail::AnalysisManagerBase::lookupPass(void * PassID) const
```

Границы Ctags · строки 384–389

```
385 Объявляет — typename AnalysisPassMapT::const_iterator PI = AnalysisPasses.find(PassID);
386 Вызывает assert(PI != AnalysisPasses.end() && "Analysis passes must be registered prior to being queried!")
388 Возвращает *PI->second
```

<a id="sym-1927762"></a>

## llvm::AnalysisManager::AnalysisManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 422 · function

```
llvm::AnalysisManager::AnalysisManager(bool DebugLogging=false)
```

AST · строки 422–422

```
422 Инициализирует — : DebugLogging(DebugLogging)
422 Пустое тело функции.
```

<a id="sym-1927763"></a>

## llvm::AnalysisManager::AnalysisManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 426 · function

```
llvm::AnalysisManager::AnalysisManager(AnalysisManager && Arg)
```

AST · строки 426–429

```
427 Инициализирует — : BaseT(std::move(static_cast<BaseT &>(Arg))), AnalysisResults(std::move(Arg.AnalysisResults)), DebugLogging(std::move(Arg.DebugLogging))
429 Пустое тело функции.
```

<a id="sym-1927764"></a>

## llvm::AnalysisManager::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 430 · function

```
AnalysisManager & llvm::AnalysisManager::operator =(AnalysisManager && RHS)
```

Границы Ctags · строки 430–435

```
431 Вызывает BaseT::operator=(std::move(static_cast<BaseT &>(RHS)))
432 Записывает в AnalysisResults значение std::move(RHS.AnalysisResults)
433 Записывает в DebugLogging значение std::move(RHS.DebugLogging)
434 Возвращает *this
```

<a id="sym-1927765"></a>

## llvm::AnalysisManager::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 438 · function

```
bool llvm::AnalysisManager::empty() const
```

AST · строки 438–443

```
439 Вызывает assert(AnalysisResults.empty() == AnalysisResultLists.empty() && "The storage and index of analysis results disagree on how many " "there are!")
442 Возвращает AnalysisResults.empty()
```

<a id="sym-1927766"></a>

## llvm::AnalysisManager::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 451 · function

```
void llvm::AnalysisManager::clear()
```

AST · строки 451–454

```
452 Вызывает AnalysisResults.clear()
453 Вызывает AnalysisResultLists.clear()
```

<a id="sym-1927767"></a>

## llvm::AnalysisManager::AnalysisManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 457 · prototype

```
llvm::AnalysisManager::AnalysisManager(const AnalysisManager &)
```

Явное объявление · строки 457–457

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1927768"></a>

## llvm::AnalysisManager::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 458 · prototype

```
AnalysisManager & llvm::AnalysisManager::operator =(const AnalysisManager &)
```

Явное объявление · строки 458–458

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1927769"></a>

## llvm::AnalysisManager::getResultImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 461 · function

```
ResultConceptT & llvm::AnalysisManager::getResultImpl(void * PassID,IRUnitT & IR)
```

Границы Ctags с фрагментами · строки 461–485

```
462 Объявляет — typename AnalysisResultMapT::iterator RI;
463 Объявляет — bool Inserted;
464 Записывает в std::tie(RI, Inserted) значение AnalysisResults.insert(std::make_pair( std::make_pair(PassID, &IR), typename AnalysisResultListT::iterator()))
469 Если (Inserted)
470   Объявляет — auto &P = this->lookupPass(PassID);
471   Если (DebugLogging)
472     Операция — dbgs() << "Running analysis: " << P.name() << "\n"
473   Объявляет — AnalysisResultListT &ResultList = AnalysisResultLists[&IR];
474   Вызывает ResultList.emplace_back(PassID, P.run(IR, this))
478   Записывает в RI значение AnalysisResults.find(std::make_pair(PassID, &IR))
479   Вызывает assert(RI != AnalysisResults.end() && "we just inserted it!")
481   Записывает в RI->second значение std::prev(ResultList.end())
484 Возвращает *RI->second->second
```

<a id="sym-1927770"></a>

## llvm::AnalysisManager::getCachedResultImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 488 · function

```
ResultConceptT * llvm::AnalysisManager::getCachedResultImpl(void * PassID,IRUnitT & IR) const
```

AST · строки 488–492

```
489 Объявляет — typename AnalysisResultMapT::const_iterator RI = AnalysisResults.find(std::make_pair(PassID, &IR));
491 Возвращает RI == AnalysisResults.end() ? nullptr : &*RI->second->second
```

<a id="sym-1927771"></a>

## llvm::AnalysisManager::invalidateImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 495 · function

```
void llvm::AnalysisManager::invalidateImpl(void * PassID,IRUnitT & IR)
```

AST · строки 495–506

```
496 Объявляет — typename AnalysisResultMapT::iterator RI = AnalysisResults.find(std::make_pair(PassID, &IR));
498 Если (RI == AnalysisResults.end())
499   Завершает вызов без значения
501 Если (DebugLogging)
502   Операция — dbgs() << "Invalidating analysis: " << this->lookupPass(PassID).name() << "\n"
504 Вызывает AnalysisResultLists[&IR].erase(RI->second)
505 Вызывает AnalysisResults.erase(RI)
```

<a id="sym-1927772"></a>

## llvm::AnalysisManager::invalidateImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 509 · function

```
PreservedAnalyses llvm::AnalysisManager::invalidateImpl(IRUnitT & IR,PreservedAnalyses PA)
```

AST · строки 509–553

```
511 Если (PA.areAllPreserved())
512   Возвращает PA
514 Если (DebugLogging)
515   Операция — dbgs() << "Invalidating all non-preserved analyses for: " << IR.getName() << "\n"
520 Объявляет — SmallVector<void *, 8> InvalidatedPassIDs;
521 Объявляет — AnalysisResultListT &ResultsList = AnalysisResultLists[&IR];
522 Цикл — for (typename AnalysisResultListT::iterator I = ResultsList.begin(), E = ResultsList.end(); I != E;)
525   Объявляет — void *PassID = I->first;
530   Если (I->second->invalidate(IR, PA))
531     Если (DebugLogging)
532       Операция — dbgs() << "Invalidating analysis: " << this->lookupPass(PassID).name() << "\n"
535     Вызывает InvalidatedPassIDs.push_back(I->first)
536     Записывает в I значение ResultsList.erase(I)
537   Иначе
538     Операция — ++I
544   Вызывает PA.preserve(PassID)
546 Цикл с условием — while (!InvalidatedPassIDs.empty())
547   Вызывает AnalysisResults.erase( std::make_pair(InvalidatedPassIDs.pop_back_val(), &IR))
549 Если (ResultsList.empty())
550   Вызывает AnalysisResultLists.erase(&IR)
552 Возвращает PA
```

<a id="sym-1927773"></a>

## llvm::FunctionAnalysisManagerModuleProxy::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 604 · function

```
void * llvm::FunctionAnalysisManagerModuleProxy::ID()
```

AST · строки 604–604

```
604 Возвращает (void *)&PassID
```

<a id="sym-1927774"></a>

## llvm::FunctionAnalysisManagerModuleProxy::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 606 · function

```
StringRef llvm::FunctionAnalysisManagerModuleProxy::name()
```

AST · строки 606–606

```
606 Возвращает "FunctionAnalysisManagerModuleProxy"
```

<a id="sym-1927775"></a>

## llvm::FunctionAnalysisManagerModuleProxy::FunctionAnalysisManagerModuleProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 608 · function

```
llvm::FunctionAnalysisManagerModuleProxy::FunctionAnalysisManagerModuleProxy(FunctionAnalysisManager & FAM)
```

AST · строки 608–609

```
609 Инициализирует — : FAM(&FAM)
609 Пустое тело функции.
```

<a id="sym-1927776"></a>

## llvm::FunctionAnalysisManagerModuleProxy::FunctionAnalysisManagerModuleProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 612 · function

```
llvm::FunctionAnalysisManagerModuleProxy::FunctionAnalysisManagerModuleProxy(const FunctionAnalysisManagerModuleProxy & Arg)
```

AST · строки 612–614

```
614 Инициализирует — : FAM(Arg.FAM)
614 Пустое тело функции.
```

<a id="sym-1927777"></a>

## llvm::FunctionAnalysisManagerModuleProxy::FunctionAnalysisManagerModuleProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 615 · function

```
llvm::FunctionAnalysisManagerModuleProxy::FunctionAnalysisManagerModuleProxy(FunctionAnalysisManagerModuleProxy && Arg)
```

AST · строки 615–616

```
616 Инициализирует — : FAM(std::move(Arg.FAM))
616 Пустое тело функции.
```

<a id="sym-1927778"></a>

## llvm::FunctionAnalysisManagerModuleProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 618 · function

```
FunctionAnalysisManagerModuleProxy & llvm::FunctionAnalysisManagerModuleProxy::operator =(FunctionAnalysisManagerModuleProxy RHS)
```

AST · строки 618–621

```
619 Вызывает std::swap(FAM, RHS.FAM)
620 Возвращает *this
```

<a id="sym-1927779"></a>

## llvm::FunctionAnalysisManagerModuleProxy::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 632 · prototype

```
Result llvm::FunctionAnalysisManagerModuleProxy::run(Module & M)
```

Комментарий исходника

```
\brief Run the analysis pass and create our proxy result object.

This doesn't do any interesting work, it is primarily used to insert our
proxy result object into the module analysis cache so that we can proxy
invalidation to the function analysis manager.

In debug builds, it will also assert that the analysis manager is empty
as no queries should arrive at the function analysis manager prior to
this analysis being requested.
```

<a id="sym-1927780"></a>

## llvm::FunctionAnalysisManagerModuleProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 646 · function

```
llvm::FunctionAnalysisManagerModuleProxy::Result::Result(FunctionAnalysisManager & FAM)
```

AST · строки 646–646

```
646 Инициализирует — : FAM(&FAM)
646 Пустое тело функции.
```

<a id="sym-1927781"></a>

## llvm::FunctionAnalysisManagerModuleProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 649 · function

```
llvm::FunctionAnalysisManagerModuleProxy::Result::Result(const Result & Arg)
```

AST · строки 649–649

```
649 Инициализирует — : FAM(Arg.FAM)
649 Пустое тело функции.
```

<a id="sym-1927782"></a>

## llvm::FunctionAnalysisManagerModuleProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 650 · function

```
llvm::FunctionAnalysisManagerModuleProxy::Result::Result(Result && Arg)
```

AST · строки 650–650

```
650 Инициализирует — : FAM(std::move(Arg.FAM))
650 Пустое тело функции.
```

<a id="sym-1927783"></a>

## llvm::FunctionAnalysisManagerModuleProxy::Result::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 651 · function

```
Result & llvm::FunctionAnalysisManagerModuleProxy::Result::operator =(Result RHS)
```

Границы Ctags · строки 651–654

```
652 Вызывает std::swap(FAM, RHS.FAM)
653 Возвращает *this
```

<a id="sym-1927784"></a>

## llvm::FunctionAnalysisManagerModuleProxy::Result::~Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 655 · prototype

```
llvm::FunctionAnalysisManagerModuleProxy::Result::~Result()
```

Реализация для этой записи пока не установлена.

<a id="sym-1927785"></a>

## llvm::FunctionAnalysisManagerModuleProxy::Result::getManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 658 · function

```
FunctionAnalysisManager & llvm::FunctionAnalysisManagerModuleProxy::Result::getManager()
```

Границы Ctags · строки 658–658

```
658 Возвращает *FAM
```

<a id="sym-1927786"></a>

## llvm::FunctionAnalysisManagerModuleProxy::Result::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 670 · prototype

```
bool llvm::FunctionAnalysisManagerModuleProxy::Result::invalidate(Module & M,const PreservedAnalyses & PA)
```

Комментарий исходника

```
\brief Handler for invalidation of the module.

If this analysis itself is preserved, then we assume that the set of \c
Function objects in the \c Module hasn't changed and thus we don't need
to invalidate *all* cached data associated with a \c Function* in the \c
FunctionAnalysisManager.

Regardless of whether this analysis is marked as preserved, all of the
analyses in the \c FunctionAnalysisManager are potentially invalidated
based on the set of preserved analyses.
```

<a id="sym-1927787"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 693 · function

```
llvm::ModuleAnalysisManagerFunctionProxy::Result::Result(const ModuleAnalysisManager & MAM)
```

AST · строки 693–693

```
693 Инициализирует — : MAM(&MAM)
693 Пустое тело функции.
```

<a id="sym-1927788"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 696 · function

```
llvm::ModuleAnalysisManagerFunctionProxy::Result::Result(const Result & Arg)
```

AST · строки 696–696

```
696 Инициализирует — : MAM(Arg.MAM)
696 Пустое тело функции.
```

<a id="sym-1927789"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 697 · function

```
llvm::ModuleAnalysisManagerFunctionProxy::Result::Result(Result && Arg)
```

AST · строки 697–697

```
697 Инициализирует — : MAM(std::move(Arg.MAM))
697 Пустое тело функции.
```

<a id="sym-1927790"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::Result::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 698 · function

```
Result & llvm::ModuleAnalysisManagerFunctionProxy::Result::operator =(Result RHS)
```

Границы Ctags · строки 698–701

```
699 Вызывает std::swap(MAM, RHS.MAM)
700 Возвращает *this
```

<a id="sym-1927791"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::Result::getManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 703 · function

```
const ModuleAnalysisManager & llvm::ModuleAnalysisManagerFunctionProxy::Result::getManager() const
```

Границы Ctags · строки 703–703

```
703 Возвращает *MAM
```

<a id="sym-1927792"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::Result::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 706 · function

```
bool llvm::ModuleAnalysisManagerFunctionProxy::Result::invalidate(Function &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 706–706

```
706 Возвращает false
```

<a id="sym-1927793"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 712 · function

```
void * llvm::ModuleAnalysisManagerFunctionProxy::ID()
```

AST · строки 712–712

```
712 Возвращает (void *)&PassID
```

<a id="sym-1927794"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 714 · function

```
StringRef llvm::ModuleAnalysisManagerFunctionProxy::name()
```

AST · строки 714–714

```
714 Возвращает "ModuleAnalysisManagerFunctionProxy"
```

<a id="sym-1927795"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::ModuleAnalysisManagerFunctionProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 716 · function

```
llvm::ModuleAnalysisManagerFunctionProxy::ModuleAnalysisManagerFunctionProxy(const ModuleAnalysisManager & MAM)
```

AST · строки 716–717

```
717 Инициализирует — : MAM(&MAM)
717 Пустое тело функции.
```

<a id="sym-1927796"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::ModuleAnalysisManagerFunctionProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 720 · function

```
llvm::ModuleAnalysisManagerFunctionProxy::ModuleAnalysisManagerFunctionProxy(const ModuleAnalysisManagerFunctionProxy & Arg)
```

AST · строки 720–722

```
722 Инициализирует — : MAM(Arg.MAM)
722 Пустое тело функции.
```

<a id="sym-1927797"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::ModuleAnalysisManagerFunctionProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 723 · function

```
llvm::ModuleAnalysisManagerFunctionProxy::ModuleAnalysisManagerFunctionProxy(ModuleAnalysisManagerFunctionProxy && Arg)
```

AST · строки 723–724

```
724 Инициализирует — : MAM(std::move(Arg.MAM))
724 Пустое тело функции.
```

<a id="sym-1927798"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 726 · function

```
ModuleAnalysisManagerFunctionProxy & llvm::ModuleAnalysisManagerFunctionProxy::operator =(ModuleAnalysisManagerFunctionProxy RHS)
```

AST · строки 726–729

```
727 Вызывает std::swap(MAM, RHS.MAM)
728 Возвращает *this
```

<a id="sym-1927799"></a>

## llvm::ModuleAnalysisManagerFunctionProxy::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 734 · function

```
Result llvm::ModuleAnalysisManagerFunctionProxy::run(Function &)
```

Возвращает результат Result с аргументами *MAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–734

```
734 Возвращает Result(*MAM)
```

<a id="sym-1927800"></a>

## llvm::ModuleToFunctionPassAdaptor::ModuleToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 766 · function

```
llvm::ModuleToFunctionPassAdaptor::ModuleToFunctionPassAdaptor(FunctionPassT Pass)
```

AST · строки 766–767

```
767 Инициализирует — : Pass(std::move(Pass))
767 Пустое тело функции.
```

<a id="sym-1927801"></a>

## llvm::ModuleToFunctionPassAdaptor::ModuleToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 770 · function

```
llvm::ModuleToFunctionPassAdaptor::ModuleToFunctionPassAdaptor(const ModuleToFunctionPassAdaptor & Arg)
```

AST · строки 770–771

```
771 Инициализирует — : Pass(Arg.Pass)
771 Пустое тело функции.
```

<a id="sym-1927802"></a>

## llvm::ModuleToFunctionPassAdaptor::ModuleToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 772 · function

```
llvm::ModuleToFunctionPassAdaptor::ModuleToFunctionPassAdaptor(ModuleToFunctionPassAdaptor && Arg)
```

AST · строки 772–773

```
773 Инициализирует — : Pass(std::move(Arg.Pass))
773 Пустое тело функции.
```

<a id="sym-1927803"></a>

## llvm::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 774 · function

```
void llvm::swap(ModuleToFunctionPassAdaptor & LHS,ModuleToFunctionPassAdaptor & RHS)
```

AST · строки 774–778

```
776 Объявляет — using std::swap;
777 Вызывает swap(LHS.Pass, RHS.Pass)
```

<a id="sym-1927804"></a>

## llvm::ModuleToFunctionPassAdaptor::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 779 · function

```
ModuleToFunctionPassAdaptor & llvm::ModuleToFunctionPassAdaptor::operator =(ModuleToFunctionPassAdaptor RHS)
```

Границы Ctags · строки 779–782

```
780 Вызывает swap(*this, RHS)
781 Возвращает *this
```

<a id="sym-1927805"></a>

## llvm::ModuleToFunctionPassAdaptor::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 785 · function

```
PreservedAnalyses llvm::ModuleToFunctionPassAdaptor::run(Module & M,ModuleAnalysisManager * AM)
```

AST · строки 785–817

```
786 Объявляет — FunctionAnalysisManager *FAM = nullptr;
787 Если (AM)
789   Записывает в FAM значение &AM->getResult<FunctionAnalysisManagerModuleProxy>(M).getManager()
791 Объявляет — PreservedAnalyses PA = PreservedAnalyses::all();
792 Перебор — for (Function &F : M)
793   Если (F.isDeclaration())
794     Переходит к следующей итерации — continue;
796   Объявляет — PreservedAnalyses PassPA = Pass.run(F, FAM);
803   Если (FAM)
804     Записывает в PassPA значение FAM->invalidate(F, std::move(PassPA))
808   Вызывает PA.intersect(std::move(PassPA))
815 Вызывает PA.preserve<FunctionAnalysisManagerModuleProxy>()
816 Возвращает PA
```

<a id="sym-1927806"></a>

## llvm::ModuleToFunctionPassAdaptor::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 819 · function

```
StringRef llvm::ModuleToFunctionPassAdaptor::name()
```

AST · строки 819–819

```
819 Возвращает "ModuleToFunctionPassAdaptor"
```

<a id="sym-1927807"></a>

## llvm::createModuleToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 829 · function

```
ModuleToFunctionPassAdaptor<FunctionPassT> llvm::createModuleToFunctionPassAdaptor(FunctionPassT Pass)
```

AST · строки 829–831

```
830 Возвращает ModuleToFunctionPassAdaptor<FunctionPassT>(std::move(Pass))
```

<a id="sym-1927808"></a>

## llvm::RequireAnalysisPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 845 · function

```
PreservedAnalyses llvm::RequireAnalysisPass::run(IRUnitT & Arg,AnalysisManager<IRUnitT> * AM)
```

AST · строки 845–850

```
846 Если (AM)
847   Операция — (void)AM->template getResult<AnalysisT>(Arg)
849 Возвращает PreservedAnalyses::all()
```

<a id="sym-1927809"></a>

## llvm::RequireAnalysisPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 852 · function

```
StringRef llvm::RequireAnalysisPass::name()
```

AST · строки 852–852

```
852 Возвращает "RequireAnalysisPass"
```

<a id="sym-1927810"></a>

## llvm::InvalidateAnalysisPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 868 · function

```
PreservedAnalyses llvm::InvalidateAnalysisPass::run(IRUnitT & Arg,AnalysisManager<IRUnitT> * AM)
```

AST · строки 868–875

```
869 Если (AM)
872   Операция — (void)AM->template invalidate<AnalysisT>(Arg)
874 Возвращает PreservedAnalyses::all()
```

<a id="sym-1927811"></a>

## llvm::InvalidateAnalysisPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 877 · function

```
StringRef llvm::InvalidateAnalysisPass::name()
```

AST · строки 877–877

```
877 Возвращает "InvalidateAnalysisPass"
```

<a id="sym-1927812"></a>

## llvm::InvalidateAllAnalysesPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 886 · function

```
PreservedAnalyses llvm::InvalidateAllAnalysesPass::run(IRUnitT & Arg)
```

Возвращает результат PreservedAnalyses::none без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–888

```
887 Возвращает PreservedAnalyses::none()
```

<a id="sym-1927813"></a>

## llvm::InvalidateAllAnalysesPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManager.h, строка 890 · function

```
StringRef llvm::InvalidateAllAnalysesPass::name()
```

AST · строки 890–890

```
890 Возвращает "InvalidateAllAnalysesPass"
```

<a id="sym-1927814"></a>

## llvm::detail::PassConcept::~PassConcept

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 36 · function

```
llvm::detail::PassConcept::~PassConcept()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1927815"></a>

## llvm::detail::PassConcept::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 43 · prototype

```
PreservedAnalyses llvm::detail::PassConcept::run(IRUnitT & IR,AnalysisManager<IRUnitT> * AM)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927816"></a>

## llvm::detail::PassConcept::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 46 · prototype

```
StringRef llvm::detail::PassConcept::name()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927817"></a>

## llvm::detail::PassRunAcceptsAnalysisManager::f

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 61 · prototype

```
SmallType llvm::detail::PassRunAcceptsAnalysisManager::f(Checker<T,& T::run> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927818"></a>

## llvm::detail::PassRunAcceptsAnalysisManager::f

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 62 · prototype

```
BigType llvm::detail::PassRunAcceptsAnalysisManager::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927819"></a>

## llvm::detail::PassModel::PassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 85 · function

```
llvm::detail::PassModel::PassModel(PassT Pass)
```

AST · строки 85–85

```
85 Инициализирует — : Pass(std::move(Pass))
85 Пустое тело функции.
```

<a id="sym-1927820"></a>

## llvm::detail::PassModel::PassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 88 · function

```
llvm::detail::PassModel::PassModel(const PassModel & Arg)
```

AST · строки 88–88

```
88 Инициализирует — : Pass(Arg.Pass)
88 Пустое тело функции.
```

<a id="sym-1927821"></a>

## llvm::detail::PassModel::PassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 89 · function

```
llvm::detail::PassModel::PassModel(PassModel && Arg)
```

AST · строки 89–89

```
89 Инициализирует — : Pass(std::move(Arg.Pass))
89 Пустое тело функции.
```

<a id="sym-1927822"></a>

## llvm::detail::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 90 · function

```
void llvm::detail::swap(PassModel & LHS,PassModel & RHS)
```

AST · строки 90–93

```
91 Объявляет — using std::swap;
92 Вызывает swap(LHS.Pass, RHS.Pass)
```

<a id="sym-1927823"></a>

## llvm::detail::PassModel::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 94 · function

```
PassModel & llvm::detail::PassModel::operator =(PassModel RHS)
```

Границы Ctags · строки 94–97

```
95 Вызывает swap(*this, RHS)
96 Возвращает *this
```

<a id="sym-1927824"></a>

## llvm::detail::PassModel::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 99 · function

```
PreservedAnalysesT llvm::detail::PassModel::run(IRUnitT & IR,AnalysisManager<IRUnitT> * AM)
```

Возвращает результат Pass.run с аргументами IR, AM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает Pass.run(IR, AM)
```

<a id="sym-1927825"></a>

## llvm::detail::PassModel::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 102 · function

```
StringRef llvm::detail::PassModel::name()
```

Возвращает результат PassT::name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает PassT::name()
```

<a id="sym-1927826"></a>

## llvm::detail::PassModel::PassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 111 · function

```
llvm::detail::PassModel::PassModel(PassT Pass)
```

AST · строки 111–111

```
111 Инициализирует — : Pass(std::move(Pass))
111 Пустое тело функции.
```

<a id="sym-1927827"></a>

## llvm::detail::PassModel::PassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 114 · function

```
llvm::detail::PassModel::PassModel(const PassModel & Arg)
```

AST · строки 114–114

```
114 Инициализирует — : Pass(Arg.Pass)
114 Пустое тело функции.
```

<a id="sym-1927828"></a>

## llvm::detail::PassModel::PassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 115 · function

```
llvm::detail::PassModel::PassModel(PassModel && Arg)
```

AST · строки 115–115

```
115 Инициализирует — : Pass(std::move(Arg.Pass))
115 Пустое тело функции.
```

<a id="sym-1927829"></a>

## llvm::detail::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 116 · function

```
void llvm::detail::swap(PassModel & LHS,PassModel & RHS)
```

AST · строки 116–119

```
117 Объявляет — using std::swap;
118 Вызывает swap(LHS.Pass, RHS.Pass)
```

<a id="sym-1927830"></a>

## llvm::detail::PassModel::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 120 · function

```
PassModel & llvm::detail::PassModel::operator =(PassModel RHS)
```

Границы Ctags · строки 120–123

```
121 Вызывает swap(*this, RHS)
122 Возвращает *this
```

<a id="sym-1927831"></a>

## llvm::detail::PassModel::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 125 · function

```
PreservedAnalysesT llvm::detail::PassModel::run(IRUnitT & IR,AnalysisManager<IRUnitT> * AM)
```

Возвращает результат Pass.run с аргументами IR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает Pass.run(IR)
```

<a id="sym-1927832"></a>

## llvm::detail::PassModel::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 128 · function

```
StringRef llvm::detail::PassModel::name()
```

Возвращает результат PassT::name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает PassT::name()
```

<a id="sym-1927833"></a>

## llvm::detail::AnalysisResultConcept::~AnalysisResultConcept

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 137 · function

```
llvm::detail::AnalysisResultConcept::~AnalysisResultConcept()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1927834"></a>

## llvm::detail::AnalysisResultConcept::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 149 · prototype

```
bool llvm::detail::AnalysisResultConcept::invalidate(IRUnitT & IR,const PreservedAnalyses & PA)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927835"></a>

## llvm::detail::ResultHasInvalidateMethod::f

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 163 · prototype

```
SmallType llvm::detail::ResultHasInvalidateMethod::f(Checker<T,& T::invalidate> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927836"></a>

## llvm::detail::ResultHasInvalidateMethod::f

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 164 · prototype

```
BigType llvm::detail::ResultHasInvalidateMethod::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1927837"></a>

## llvm::detail::AnalysisResultModel::AnalysisResultModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 188 · function

```
llvm::detail::AnalysisResultModel::AnalysisResultModel(ResultT Result)
```

AST · строки 188–188

```
188 Инициализирует — : Result(std::move(Result))
188 Пустое тело функции.
```

<a id="sym-1927838"></a>

## llvm::detail::AnalysisResultModel::AnalysisResultModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 191 · function

```
llvm::detail::AnalysisResultModel::AnalysisResultModel(const AnalysisResultModel & Arg)
```

AST · строки 191–191

```
191 Инициализирует — : Result(Arg.Result)
191 Пустое тело функции.
```

<a id="sym-1927839"></a>

## llvm::detail::AnalysisResultModel::AnalysisResultModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 192 · function

```
llvm::detail::AnalysisResultModel::AnalysisResultModel(AnalysisResultModel && Arg)
```

AST · строки 192–193

```
193 Инициализирует — : Result(std::move(Arg.Result))
193 Пустое тело функции.
```

<a id="sym-1927840"></a>

## llvm::detail::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 194 · function

```
void llvm::detail::swap(AnalysisResultModel & LHS,AnalysisResultModel & RHS)
```

AST · строки 194–197

```
195 Объявляет — using std::swap;
196 Вызывает swap(LHS.Result, RHS.Result)
```

<a id="sym-1927841"></a>

## llvm::detail::AnalysisResultModel::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 198 · function

```
AnalysisResultModel & llvm::detail::AnalysisResultModel::operator =(AnalysisResultModel RHS)
```

Границы Ctags · строки 198–201

```
199 Вызывает swap(*this, RHS)
200 Возвращает *this
```

<a id="sym-1927842"></a>

## llvm::detail::AnalysisResultModel::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 208 · function

```
bool llvm::detail::AnalysisResultModel::invalidate(IRUnitT &,const PreservedAnalysesT & PA)
```

AST · строки 208–210

```
209 Возвращает !PA.preserved(PassT::ID())
```

<a id="sym-1927843"></a>

## llvm::detail::AnalysisResultModel::AnalysisResultModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 221 · function

```
llvm::detail::AnalysisResultModel::AnalysisResultModel(ResultT Result)
```

AST · строки 221–221

```
221 Инициализирует — : Result(std::move(Result))
221 Пустое тело функции.
```

<a id="sym-1927844"></a>

## llvm::detail::AnalysisResultModel::AnalysisResultModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 224 · function

```
llvm::detail::AnalysisResultModel::AnalysisResultModel(const AnalysisResultModel & Arg)
```

AST · строки 224–224

```
224 Инициализирует — : Result(Arg.Result)
224 Пустое тело функции.
```

<a id="sym-1927845"></a>

## llvm::detail::AnalysisResultModel::AnalysisResultModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 225 · function

```
llvm::detail::AnalysisResultModel::AnalysisResultModel(AnalysisResultModel && Arg)
```

AST · строки 225–226

```
226 Инициализирует — : Result(std::move(Arg.Result))
226 Пустое тело функции.
```

<a id="sym-1927846"></a>

## llvm::detail::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 227 · function

```
void llvm::detail::swap(AnalysisResultModel & LHS,AnalysisResultModel & RHS)
```

AST · строки 227–230

```
228 Объявляет — using std::swap;
229 Вызывает swap(LHS.Result, RHS.Result)
```

<a id="sym-1927847"></a>

## llvm::detail::AnalysisResultModel::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 231 · function

```
AnalysisResultModel & llvm::detail::AnalysisResultModel::operator =(AnalysisResultModel RHS)
```

Границы Ctags · строки 231–234

```
232 Вызывает swap(*this, RHS)
233 Возвращает *this
```

<a id="sym-1927848"></a>

## llvm::detail::AnalysisResultModel::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 237 · function

```
bool llvm::detail::AnalysisResultModel::invalidate(IRUnitT & IR,const PreservedAnalysesT & PA)
```

Возвращает результат Result.invalidate с аргументами IR, PA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–239

```
238 Возвращает Result.invalidate(IR, PA)
```

<a id="sym-1927849"></a>

## llvm::detail::AnalysisPassConcept::~AnalysisPassConcept

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 249 · function

```
llvm::detail::AnalysisPassConcept::~AnalysisPassConcept()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1927850"></a>

## llvm::detail::AnalysisPassConcept::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 255 · prototype

```
std::unique_ptr<AnalysisResultConcept<IRUnitT>> llvm::detail::AnalysisPassConcept::run(IRUnitT & IR,AnalysisManager<IRUnitT> * AM)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927851"></a>

## llvm::detail::AnalysisPassConcept::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 258 · prototype

```
StringRef llvm::detail::AnalysisPassConcept::name()
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1927852"></a>

## llvm::detail::AnalysisPassModel::AnalysisPassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 275 · function

```
llvm::detail::AnalysisPassModel::AnalysisPassModel(PassT Pass)
```

AST · строки 275–275

```
275 Инициализирует — : Pass(std::move(Pass))
275 Пустое тело функции.
```

<a id="sym-1927853"></a>

## llvm::detail::AnalysisPassModel::AnalysisPassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 278 · function

```
llvm::detail::AnalysisPassModel::AnalysisPassModel(const AnalysisPassModel & Arg)
```

AST · строки 278–278

```
278 Инициализирует — : Pass(Arg.Pass)
278 Пустое тело функции.
```

<a id="sym-1927854"></a>

## llvm::detail::AnalysisPassModel::AnalysisPassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 279 · function

```
llvm::detail::AnalysisPassModel::AnalysisPassModel(AnalysisPassModel && Arg)
```

AST · строки 279–279

```
279 Инициализирует — : Pass(std::move(Arg.Pass))
279 Пустое тело функции.
```

<a id="sym-1927855"></a>

## llvm::detail::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 280 · function

```
void llvm::detail::swap(AnalysisPassModel & LHS,AnalysisPassModel & RHS)
```

AST · строки 280–283

```
281 Объявляет — using std::swap;
282 Вызывает swap(LHS.Pass, RHS.Pass)
```

<a id="sym-1927856"></a>

## llvm::detail::AnalysisPassModel::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 284 · function

```
AnalysisPassModel & llvm::detail::AnalysisPassModel::operator =(AnalysisPassModel RHS)
```

Границы Ctags · строки 284–287

```
285 Вызывает swap(*this, RHS)
286 Возвращает *this
```

<a id="sym-1927857"></a>

## llvm::detail::AnalysisPassModel::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 297 · function

```
std::unique_ptr<AnalysisResultConcept<IRUnitT>> llvm::detail::AnalysisPassModel::run(IRUnitT & IR,AnalysisManager<IRUnitT> * AM)
```

AST · строки 297–299

```
298 Возвращает make_unique<ResultModelT>(Pass.run(IR, AM))
```

<a id="sym-1927858"></a>

## llvm::detail::AnalysisPassModel::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 304 · function

```
StringRef llvm::detail::AnalysisPassModel::name()
```

Возвращает результат PassT::name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает PassT::name()
```

<a id="sym-1927859"></a>

## llvm::detail::AnalysisPassModel::AnalysisPassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 313 · function

```
llvm::detail::AnalysisPassModel::AnalysisPassModel(PassT Pass)
```

AST · строки 313–313

```
313 Инициализирует — : Pass(std::move(Pass))
313 Пустое тело функции.
```

<a id="sym-1927860"></a>

## llvm::detail::AnalysisPassModel::AnalysisPassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 316 · function

```
llvm::detail::AnalysisPassModel::AnalysisPassModel(const AnalysisPassModel & Arg)
```

AST · строки 316–316

```
316 Инициализирует — : Pass(Arg.Pass)
316 Пустое тело функции.
```

<a id="sym-1927861"></a>

## llvm::detail::AnalysisPassModel::AnalysisPassModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 317 · function

```
llvm::detail::AnalysisPassModel::AnalysisPassModel(AnalysisPassModel && Arg)
```

AST · строки 317–317

```
317 Инициализирует — : Pass(std::move(Arg.Pass))
317 Пустое тело функции.
```

<a id="sym-1927862"></a>

## llvm::detail::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 318 · function

```
void llvm::detail::swap(AnalysisPassModel & LHS,AnalysisPassModel & RHS)
```

AST · строки 318–321

```
319 Объявляет — using std::swap;
320 Вызывает swap(LHS.Pass, RHS.Pass)
```

<a id="sym-1927863"></a>

## llvm::detail::AnalysisPassModel::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 322 · function

```
AnalysisPassModel & llvm::detail::AnalysisPassModel::operator =(AnalysisPassModel RHS)
```

Границы Ctags · строки 322–325

```
323 Вызывает swap(*this, RHS)
324 Возвращает *this
```

<a id="sym-1927864"></a>

## llvm::detail::AnalysisPassModel::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 335 · function

```
std::unique_ptr<AnalysisResultConcept<IRUnitT>> llvm::detail::AnalysisPassModel::run(IRUnitT & IR,AnalysisManager<IRUnitT> *)
```

AST · строки 335–337

```
336 Возвращает make_unique<ResultModelT>(Pass.run(IR))
```

<a id="sym-1927865"></a>

## llvm::detail::AnalysisPassModel::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PassManagerInternal.h, строка 342 · function

```
StringRef llvm::detail::AnalysisPassModel::name()
```

Возвращает результат PassT::name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает PassT::name()
```

<a id="sym-1927866"></a>

## llvm::PatternMatch::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 41 · function

```
bool llvm::PatternMatch::match(Val * V,const Pattern & P)
```

AST · строки 41–43

```
42 Возвращает const_cast<Pattern &>(P).match(V)
```

<a id="sym-1927867"></a>

## llvm::PatternMatch::OneUse_match::OneUse_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 48 · function

```
llvm::PatternMatch::OneUse_match::OneUse_match(const SubPattern_t & SP)
```

AST · строки 48–48

```
48 Инициализирует — : SubPattern(SP)
48 Пустое тело функции.
```

<a id="sym-1927868"></a>

## llvm::PatternMatch::OneUse_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 50 · function

```
bool llvm::PatternMatch::OneUse_match::match(OpTy * V)
```

AST · строки 50–52

```
51 Возвращает V->hasOneUse() && SubPattern.match(V)
```

<a id="sym-1927869"></a>

## llvm::PatternMatch::m_OneUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 55 · function

```
OneUse_match<T> llvm::PatternMatch::m_OneUse(const T & SubPattern)
```

AST · строки 55–57

```
56 Возвращает SubPattern
```

<a id="sym-1927870"></a>

## llvm::PatternMatch::class_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 60 · function

```
bool llvm::PatternMatch::class_match::match(ITy * V)
```

AST · строки 60–60

```
60 Возвращает isa<Class>(V)
```

<a id="sym-1927871"></a>

## llvm::PatternMatch::m_Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 64 · function

```
class_match<Value> llvm::PatternMatch::m_Value()
```

AST · строки 64–64

```
64 Возвращает class_match<Value>()
```

<a id="sym-1927872"></a>

## llvm::PatternMatch::m_BinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 67 · function

```
class_match<BinaryOperator> llvm::PatternMatch::m_BinOp()
```

AST · строки 67–69

```
68 Возвращает class_match<BinaryOperator>()
```

<a id="sym-1927873"></a>

## llvm::PatternMatch::m_Cmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 72 · function

```
class_match<CmpInst> llvm::PatternMatch::m_Cmp()
```

AST · строки 72–72

```
72 Возвращает class_match<CmpInst>()
```

<a id="sym-1927874"></a>

## llvm::PatternMatch::m_ConstantInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 75 · function

```
class_match<ConstantInt> llvm::PatternMatch::m_ConstantInt()
```

AST · строки 75–77

```
76 Возвращает class_match<ConstantInt>()
```

<a id="sym-1927875"></a>

## llvm::PatternMatch::m_Undef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 80 · function

```
class_match<UndefValue> llvm::PatternMatch::m_Undef()
```

AST · строки 80–80

```
80 Возвращает class_match<UndefValue>()
```

<a id="sym-1927876"></a>

## llvm::PatternMatch::m_Constant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 83 · function

```
class_match<Constant> llvm::PatternMatch::m_Constant()
```

AST · строки 83–83

```
83 Возвращает class_match<Constant>()
```

<a id="sym-1927877"></a>

## llvm::PatternMatch::match_combine_or::match_combine_or

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 90 · function

```
llvm::PatternMatch::match_combine_or::match_combine_or(const LTy & Left,const RTy & Right)
```

AST · строки 90–90

```
90 Инициализирует — : L(Left), R(Right)
90 Пустое тело функции.
```

<a id="sym-1927878"></a>

## llvm::PatternMatch::match_combine_or::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 92 · function

```
bool llvm::PatternMatch::match_combine_or::match(ITy * V)
```

AST · строки 92–98

```
93 Если (L.match(V))
94   Возвращает true
95 Если (R.match(V))
96   Возвращает true
97 Возвращает false
```

<a id="sym-1927879"></a>

## llvm::PatternMatch::match_combine_and::match_combine_and

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 105 · function

```
llvm::PatternMatch::match_combine_and::match_combine_and(const LTy & Left,const RTy & Right)
```

AST · строки 105–105

```
105 Инициализирует — : L(Left), R(Right)
105 Пустое тело функции.
```

<a id="sym-1927880"></a>

## llvm::PatternMatch::match_combine_and::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 107 · function

```
bool llvm::PatternMatch::match_combine_and::match(ITy * V)
```

AST · строки 107–112

```
108 Если (L.match(V))
109   Если (R.match(V))
110     Возвращает true
111 Возвращает false
```

<a id="sym-1927881"></a>

## llvm::PatternMatch::m_CombineOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 117 · function

```
match_combine_or<LTy,RTy> llvm::PatternMatch::m_CombineOr(const LTy & L,const RTy & R)
```

AST · строки 117–119

```
118 Возвращает match_combine_or<LTy, RTy>(L, R)
```

<a id="sym-1927882"></a>

## llvm::PatternMatch::m_CombineAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 123 · function

```
match_combine_and<LTy,RTy> llvm::PatternMatch::m_CombineAnd(const LTy & L,const RTy & R)
```

AST · строки 123–125

```
124 Возвращает match_combine_and<LTy, RTy>(L, R)
```

<a id="sym-1927883"></a>

## llvm::PatternMatch::match_zero::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 128 · function

```
bool llvm::PatternMatch::match_zero::match(ITy * V)
```

AST · строки 128–132

```
129 Если (const auto *C = dyn_cast<Constant>(V))
130   Возвращает C->isNullValue()
131 Возвращает false
```

<a id="sym-1927884"></a>

## llvm::PatternMatch::m_Zero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 137 · function

```
match_zero llvm::PatternMatch::m_Zero()
```

Возвращает результат match_zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает match_zero()
```

<a id="sym-1927885"></a>

## llvm::PatternMatch::match_neg_zero::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 140 · function

```
bool llvm::PatternMatch::match_neg_zero::match(ITy * V)
```

AST · строки 140–144

```
141 Если (const auto *C = dyn_cast<Constant>(V))
142   Возвращает C->isNegativeZeroValue()
143 Возвращает false
```

<a id="sym-1927886"></a>

## llvm::PatternMatch::m_NegZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 151 · function

```
match_neg_zero llvm::PatternMatch::m_NegZero()
```

Возвращает результат match_neg_zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает match_neg_zero()
```

<a id="sym-1927887"></a>

## llvm::PatternMatch::m_AnyZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 156 · function

```
match_combine_or<match_zero,match_neg_zero> llvm::PatternMatch::m_AnyZero()
```

AST · строки 156–158

```
157 Возвращает m_CombineOr(m_Zero(), m_NegZero())
```

<a id="sym-1927888"></a>

## llvm::PatternMatch::apint_match::apint_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 162 · function

```
llvm::PatternMatch::apint_match::apint_match(const APInt * & R)
```

AST · строки 162–162

```
162 Инициализирует — : Res(R)
162 Пустое тело функции.
```

<a id="sym-1927889"></a>

## llvm::PatternMatch::apint_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 163 · function

```
bool llvm::PatternMatch::apint_match::match(ITy * V)
```

AST · строки 163–175

```
164 Если (auto *CI = dyn_cast<ConstantInt>(V))
165   Записывает в Res значение &CI->getValue()
166   Возвращает true
168 Если (V->getType()->isVectorTy())
169   Если (const auto *C = dyn_cast<Constant>(V))
170     Если (auto *CI = dyn_cast_or_null<ConstantInt>(C->getSplatValue()))
171       Записывает в Res значение &CI->getValue()
172       Возвращает true
174 Возвращает false
```

<a id="sym-1927890"></a>

## llvm::PatternMatch::m_APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 180 · function

```
apint_match llvm::PatternMatch::m_APInt(const APInt * & Res)
```

AST · строки 180–180

```
180 Возвращает Res
```

<a id="sym-1927891"></a>

## llvm::PatternMatch::constantint_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 183 · function

```
bool llvm::PatternMatch::constantint_match::match(ITy * V)
```

AST · строки 183–194

```
184 Если (const auto *CI = dyn_cast<ConstantInt>(V))
185   Объявляет — const APInt &CIV = CI->getValue();
186   Если (Val >= 0)
187     Возвращает CIV == static_cast<uint64_t>(Val)
191   Возвращает -CIV == -Val
193 Возвращает false
```

<a id="sym-1927892"></a>

## llvm::PatternMatch::m_ConstantInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 198 · function

```
constantint_match<Val> llvm::PatternMatch::m_ConstantInt()
```

AST · строки 198–200

```
199 Возвращает constantint_match<Val>()
```

<a id="sym-1927893"></a>

## llvm::PatternMatch::cst_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 205 · function

```
bool llvm::PatternMatch::cst_pred_ty::match(ITy * V)
```

AST · строки 205–213

```
206 Если (const auto *CI = dyn_cast<ConstantInt>(V))
207   Возвращает this->isValue(CI->getValue())
208 Если (V->getType()->isVectorTy())
209   Если (const auto *C = dyn_cast<Constant>(V))
210     Если (const auto *CI = dyn_cast_or_null<ConstantInt>(C->getSplatValue()))
211       Возвращает this->isValue(CI->getValue())
212 Возвращает false
```

<a id="sym-1927894"></a>

## llvm::PatternMatch::api_pred_ty::api_pred_ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 220 · function

```
llvm::PatternMatch::api_pred_ty::api_pred_ty(const APInt * & R)
```

AST · строки 220–220

```
220 Инициализирует — : Res(R)
220 Пустое тело функции.
```

<a id="sym-1927895"></a>

## llvm::PatternMatch::api_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 221 · function

```
bool llvm::PatternMatch::api_pred_ty::match(ITy * V)
```

AST · строки 221–236

```
222 Если (const auto *CI = dyn_cast<ConstantInt>(V))
223   Если (this->isValue(CI->getValue()))
224     Записывает в Res значение &CI->getValue()
225     Возвращает true
227 Если (V->getType()->isVectorTy())
228   Если (const auto *C = dyn_cast<Constant>(V))
229     Если (auto *CI = dyn_cast_or_null<ConstantInt>(C->getSplatValue()))
230       Если (this->isValue(CI->getValue()))
231         Записывает в Res значение &CI->getValue()
232         Возвращает true
235 Возвращает false
```

<a id="sym-1927896"></a>

## llvm::PatternMatch::is_one::isValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 240 · function

```
bool llvm::PatternMatch::is_one::isValue(const APInt & C)
```

Результат определяет оператор == для левого операнда C и правого операнда 1.

AST · строки 240–240

```
240 Возвращает C == 1
```

<a id="sym-1927897"></a>

## llvm::PatternMatch::m_One

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 244 · function

```
cst_pred_ty<is_one> llvm::PatternMatch::m_One()
```

AST · строки 244–244

```
244 Возвращает cst_pred_ty<is_one>()
```

<a id="sym-1927898"></a>

## llvm::PatternMatch::m_One

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 245 · function

```
api_pred_ty<is_one> llvm::PatternMatch::m_One(const APInt * & V)
```

AST · строки 245–245

```
245 Возвращает V
```

<a id="sym-1927899"></a>

## llvm::PatternMatch::is_all_ones::isValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 248 · function

```
bool llvm::PatternMatch::is_all_ones::isValue(const APInt & C)
```

Возвращает результат C.isAllOnesValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает C.isAllOnesValue()
```

<a id="sym-1927900"></a>

## llvm::PatternMatch::m_AllOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 252 · function

```
cst_pred_ty<is_all_ones> llvm::PatternMatch::m_AllOnes()
```

AST · строки 252–254

```
253 Возвращает cst_pred_ty<is_all_ones>()
```

<a id="sym-1927901"></a>

## llvm::PatternMatch::m_AllOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 255 · function

```
api_pred_ty<is_all_ones> llvm::PatternMatch::m_AllOnes(const APInt * & V)
```

AST · строки 255–255

```
255 Возвращает V
```

<a id="sym-1927902"></a>

## llvm::PatternMatch::is_sign_bit::isValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 258 · function

```
bool llvm::PatternMatch::is_sign_bit::isValue(const APInt & C)
```

Возвращает результат C.isSignBit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает C.isSignBit()
```

<a id="sym-1927903"></a>

## llvm::PatternMatch::m_SignBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 262 · function

```
cst_pred_ty<is_sign_bit> llvm::PatternMatch::m_SignBit()
```

AST · строки 262–264

```
263 Возвращает cst_pred_ty<is_sign_bit>()
```

<a id="sym-1927904"></a>

## llvm::PatternMatch::m_SignBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 265 · function

```
api_pred_ty<is_sign_bit> llvm::PatternMatch::m_SignBit(const APInt * & V)
```

AST · строки 265–265

```
265 Возвращает V
```

<a id="sym-1927905"></a>

## llvm::PatternMatch::is_power2::isValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 268 · function

```
bool llvm::PatternMatch::is_power2::isValue(const APInt & C)
```

Возвращает результат C.isPowerOf2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает C.isPowerOf2()
```

<a id="sym-1927906"></a>

## llvm::PatternMatch::m_Power2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 272 · function

```
cst_pred_ty<is_power2> llvm::PatternMatch::m_Power2()
```

AST · строки 272–272

```
272 Возвращает cst_pred_ty<is_power2>()
```

<a id="sym-1927907"></a>

## llvm::PatternMatch::m_Power2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 273 · function

```
api_pred_ty<is_power2> llvm::PatternMatch::m_Power2(const APInt * & V)
```

AST · строки 273–273

```
273 Возвращает V
```

<a id="sym-1927908"></a>

## llvm::PatternMatch::is_maxsignedvalue::isValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 276 · function

```
bool llvm::PatternMatch::is_maxsignedvalue::isValue(const APInt & C)
```

Возвращает результат C.isMaxSignedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает C.isMaxSignedValue()
```

<a id="sym-1927909"></a>

## llvm::PatternMatch::m_MaxSignedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 279 · function

```
cst_pred_ty<is_maxsignedvalue> llvm::PatternMatch::m_MaxSignedValue()
```

AST · строки 279–279

```
279 Возвращает cst_pred_ty<is_maxsignedvalue>()
```

<a id="sym-1927910"></a>

## llvm::PatternMatch::m_MaxSignedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 280 · function

```
api_pred_ty<is_maxsignedvalue> llvm::PatternMatch::m_MaxSignedValue(const APInt * & V)
```

AST · строки 280–280

```
280 Возвращает V
```

<a id="sym-1927911"></a>

## llvm::PatternMatch::bind_ty::bind_ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 284 · function

```
llvm::PatternMatch::bind_ty::bind_ty(Class * & V)
```

AST · строки 284–284

```
284 Инициализирует — : VR(V)
284 Пустое тело функции.
```

<a id="sym-1927912"></a>

## llvm::PatternMatch::bind_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 286 · function

```
bool llvm::PatternMatch::bind_ty::match(ITy * V)
```

AST · строки 286–292

```
287 Если (auto *CV = dyn_cast<Class>(V))
288   Записывает в VR значение CV
289   Возвращает true
291 Возвращает false
```

<a id="sym-1927913"></a>

## llvm::PatternMatch::m_Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 296 · function

```
bind_ty<Value> llvm::PatternMatch::m_Value(Value * & V)
```

AST · строки 296–296

```
296 Возвращает V
```

<a id="sym-1927914"></a>

## llvm::PatternMatch::m_Instruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 299 · function

```
bind_ty<Instruction> llvm::PatternMatch::m_Instruction(Instruction * & I)
```

AST · строки 299–299

```
299 Возвращает I
```

<a id="sym-1927915"></a>

## llvm::PatternMatch::m_BinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 302 · function

```
bind_ty<BinaryOperator> llvm::PatternMatch::m_BinOp(BinaryOperator * & I)
```

AST · строки 302–302

```
302 Возвращает I
```

<a id="sym-1927916"></a>

## llvm::PatternMatch::m_ConstantInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 305 · function

```
bind_ty<ConstantInt> llvm::PatternMatch::m_ConstantInt(ConstantInt * & CI)
```

AST · строки 305–305

```
305 Возвращает CI
```

<a id="sym-1927917"></a>

## llvm::PatternMatch::m_Constant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 308 · function

```
bind_ty<Constant> llvm::PatternMatch::m_Constant(Constant * & C)
```

AST · строки 308–308

```
308 Возвращает C
```

<a id="sym-1927918"></a>

## llvm::PatternMatch::m_ConstantFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 311 · function

```
bind_ty<ConstantFP> llvm::PatternMatch::m_ConstantFP(ConstantFP * & C)
```

AST · строки 311–311

```
311 Возвращает C
```

<a id="sym-1927919"></a>

## llvm::PatternMatch::specificval_ty::specificval_ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 316 · function

```
llvm::PatternMatch::specificval_ty::specificval_ty(const Value * V)
```

AST · строки 316–316

```
316 Инициализирует — : Val(V)
316 Пустое тело функции.
```

<a id="sym-1927920"></a>

## llvm::PatternMatch::specificval_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 318 · function

```
bool llvm::PatternMatch::specificval_ty::match(ITy * V)
```

Результат определяет оператор == для левого операнда V и правого операнда Val.

AST · строки 318–318

```
318 Возвращает V == Val
```

<a id="sym-1927921"></a>

## llvm::PatternMatch::m_Specific

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 322 · function

```
specificval_ty llvm::PatternMatch::m_Specific(const Value * V)
```

AST · строки 322–322

```
322 Возвращает V
```

<a id="sym-1927922"></a>

## llvm::PatternMatch::specific_fpval::specific_fpval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 328 · function

```
llvm::PatternMatch::specific_fpval::specific_fpval(double V)
```

AST · строки 328–328

```
328 Инициализирует — : Val(V)
328 Пустое тело функции.
```

<a id="sym-1927923"></a>

## llvm::PatternMatch::specific_fpval::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 330 · function

```
bool llvm::PatternMatch::specific_fpval::match(ITy * V)
```

AST · строки 330–338

```
331 Если (const auto *CFP = dyn_cast<ConstantFP>(V))
332   Возвращает CFP->isExactlyValue(Val)
333 Если (V->getType()->isVectorTy())
334   Если (const auto *C = dyn_cast<Constant>(V))
335     Если (auto *CFP = dyn_cast_or_null<ConstantFP>(C->getSplatValue()))
336       Возвращает CFP->isExactlyValue(Val)
337 Возвращает false
```

<a id="sym-1927924"></a>

## llvm::PatternMatch::m_SpecificFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 343 · function

```
specific_fpval llvm::PatternMatch::m_SpecificFP(double V)
```

Возвращает результат specific_fpval с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает specific_fpval(V)
```

<a id="sym-1927925"></a>

## llvm::PatternMatch::m_FPOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 346 · function

```
specific_fpval llvm::PatternMatch::m_FPOne()
```

Возвращает результат m_SpecificFP с аргументами 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает m_SpecificFP(1.0)
```

<a id="sym-1927926"></a>

## llvm::PatternMatch::bind_const_intval_ty::bind_const_intval_ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 350 · function

```
llvm::PatternMatch::bind_const_intval_ty::bind_const_intval_ty(uint64_t & V)
```

AST · строки 350–350

```
350 Инициализирует — : VR(V)
350 Пустое тело функции.
```

<a id="sym-1927927"></a>

## llvm::PatternMatch::bind_const_intval_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 352 · function

```
bool llvm::PatternMatch::bind_const_intval_ty::match(ITy * V)
```

AST · строки 352–359

```
353 Если (const auto *CV = dyn_cast<ConstantInt>(V))
354   Если (CV->getBitWidth() <= 64)
355     Записывает в VR значение CV->getZExtValue()
356     Возвращает true
358 Возвращает false
```

<a id="sym-1927928"></a>

## llvm::PatternMatch::specific_intval::specific_intval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 366 · function

```
llvm::PatternMatch::specific_intval::specific_intval(uint64_t V)
```

AST · строки 366–366

```
366 Инициализирует — : Val(V)
366 Пустое тело функции.
```

<a id="sym-1927929"></a>

## llvm::PatternMatch::specific_intval::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 368 · function

```
bool llvm::PatternMatch::specific_intval::match(ITy * V)
```

AST · строки 368–378

```
369 Объявляет — const auto *CI = dyn_cast<ConstantInt>(V);
370 Если (!CI && V->getType()->isVectorTy())
371   Если (const auto *C = dyn_cast<Constant>(V))
372     Записывает в CI значение dyn_cast_or_null<ConstantInt>(C->getSplatValue())
374 Если (CI && CI->getBitWidth() <= 64)
375   Возвращает CI->getZExtValue() == Val
377 Возвращает false
```

<a id="sym-1927930"></a>

## llvm::PatternMatch::m_SpecificInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 383 · function

```
specific_intval llvm::PatternMatch::m_SpecificInt(uint64_t V)
```

Возвращает результат specific_intval с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает specific_intval(V)
```

<a id="sym-1927931"></a>

## llvm::PatternMatch::m_ConstantInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 387 · function

```
bind_const_intval_ty llvm::PatternMatch::m_ConstantInt(uint64_t & V)
```

AST · строки 387–387

```
387 Возвращает V
```

<a id="sym-1927932"></a>

## llvm::PatternMatch::AnyBinaryOp_match::AnyBinaryOp_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 396 · function

```
llvm::PatternMatch::AnyBinaryOp_match::AnyBinaryOp_match(const LHS_t & LHS,const RHS_t & RHS)
```

AST · строки 396–396

```
396 Инициализирует — : L(LHS), R(RHS)
396 Пустое тело функции.
```

<a id="sym-1927933"></a>

## llvm::PatternMatch::AnyBinaryOp_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 398 · function

```
bool llvm::PatternMatch::AnyBinaryOp_match::match(OpTy * V)
```

AST · строки 398–402

```
399 Если (auto *I = dyn_cast<BinaryOperator>(V))
400   Возвращает L.match(I->getOperand(0)) && R.match(I->getOperand(1))
401 Возвращает false
```

<a id="sym-1927934"></a>

## llvm::PatternMatch::m_BinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 406 · function

```
AnyBinaryOp_match<LHS,RHS> llvm::PatternMatch::m_BinOp(const LHS & L,const RHS & R)
```

AST · строки 406–408

```
407 Возвращает AnyBinaryOp_match<LHS, RHS>(L, R)
```

<a id="sym-1927935"></a>

## llvm::PatternMatch::BinaryOp_match::BinaryOp_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 419 · function

```
llvm::PatternMatch::BinaryOp_match::BinaryOp_match(const LHS_t & LHS,const RHS_t & RHS)
```

AST · строки 419–419

```
419 Инициализирует — : L(LHS), R(RHS)
419 Пустое тело функции.
```

<a id="sym-1927936"></a>

## llvm::PatternMatch::BinaryOp_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 421 · function

```
bool llvm::PatternMatch::BinaryOp_match::match(OpTy * V)
```

AST · строки 421–430

```
422 Если (V->getValueID() == Value::InstructionVal + Opcode)
423   Объявляет — auto *I = cast<BinaryOperator>(V);
424   Возвращает L.match(I->getOperand(0)) && R.match(I->getOperand(1))
426 Если (auto *CE = dyn_cast<ConstantExpr>(V))
427   Возвращает CE->getOpcode() == Opcode && L.match(CE->getOperand(0)) && R.match(CE->getOperand(1))
429 Возвращает false
```

<a id="sym-1927937"></a>

## llvm::PatternMatch::m_Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 434 · function

```
BinaryOp_match<LHS,RHS,Instruction::Add> llvm::PatternMatch::m_Add(const LHS & L,const RHS & R)
```

AST · строки 434–437

```
436 Возвращает BinaryOp_match<LHS, RHS, Instruction::Add>(L, R)
```

<a id="sym-1927938"></a>

## llvm::PatternMatch::m_FAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 440 · function

```
BinaryOp_match<LHS,RHS,Instruction::FAdd> llvm::PatternMatch::m_FAdd(const LHS & L,const RHS & R)
```

AST · строки 440–443

```
442 Возвращает BinaryOp_match<LHS, RHS, Instruction::FAdd>(L, R)
```

<a id="sym-1927939"></a>

## llvm::PatternMatch::m_Sub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 446 · function

```
BinaryOp_match<LHS,RHS,Instruction::Sub> llvm::PatternMatch::m_Sub(const LHS & L,const RHS & R)
```

AST · строки 446–449

```
448 Возвращает BinaryOp_match<LHS, RHS, Instruction::Sub>(L, R)
```

<a id="sym-1927940"></a>

## llvm::PatternMatch::m_FSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 452 · function

```
BinaryOp_match<LHS,RHS,Instruction::FSub> llvm::PatternMatch::m_FSub(const LHS & L,const RHS & R)
```

AST · строки 452–455

```
454 Возвращает BinaryOp_match<LHS, RHS, Instruction::FSub>(L, R)
```

<a id="sym-1927941"></a>

## llvm::PatternMatch::m_Mul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 458 · function

```
BinaryOp_match<LHS,RHS,Instruction::Mul> llvm::PatternMatch::m_Mul(const LHS & L,const RHS & R)
```

AST · строки 458–461

```
460 Возвращает BinaryOp_match<LHS, RHS, Instruction::Mul>(L, R)
```

<a id="sym-1927942"></a>

## llvm::PatternMatch::m_FMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 464 · function

```
BinaryOp_match<LHS,RHS,Instruction::FMul> llvm::PatternMatch::m_FMul(const LHS & L,const RHS & R)
```

AST · строки 464–467

```
466 Возвращает BinaryOp_match<LHS, RHS, Instruction::FMul>(L, R)
```

<a id="sym-1927943"></a>

## llvm::PatternMatch::m_UDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 470 · function

```
BinaryOp_match<LHS,RHS,Instruction::UDiv> llvm::PatternMatch::m_UDiv(const LHS & L,const RHS & R)
```

AST · строки 470–473

```
472 Возвращает BinaryOp_match<LHS, RHS, Instruction::UDiv>(L, R)
```

<a id="sym-1927944"></a>

## llvm::PatternMatch::m_SDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 476 · function

```
BinaryOp_match<LHS,RHS,Instruction::SDiv> llvm::PatternMatch::m_SDiv(const LHS & L,const RHS & R)
```

AST · строки 476–479

```
478 Возвращает BinaryOp_match<LHS, RHS, Instruction::SDiv>(L, R)
```

<a id="sym-1927945"></a>

## llvm::PatternMatch::m_FDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 482 · function

```
BinaryOp_match<LHS,RHS,Instruction::FDiv> llvm::PatternMatch::m_FDiv(const LHS & L,const RHS & R)
```

AST · строки 482–485

```
484 Возвращает BinaryOp_match<LHS, RHS, Instruction::FDiv>(L, R)
```

<a id="sym-1927946"></a>

## llvm::PatternMatch::m_URem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 488 · function

```
BinaryOp_match<LHS,RHS,Instruction::URem> llvm::PatternMatch::m_URem(const LHS & L,const RHS & R)
```

AST · строки 488–491

```
490 Возвращает BinaryOp_match<LHS, RHS, Instruction::URem>(L, R)
```

<a id="sym-1927947"></a>

## llvm::PatternMatch::m_SRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 494 · function

```
BinaryOp_match<LHS,RHS,Instruction::SRem> llvm::PatternMatch::m_SRem(const LHS & L,const RHS & R)
```

AST · строки 494–497

```
496 Возвращает BinaryOp_match<LHS, RHS, Instruction::SRem>(L, R)
```

<a id="sym-1927948"></a>

## llvm::PatternMatch::m_FRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 500 · function

```
BinaryOp_match<LHS,RHS,Instruction::FRem> llvm::PatternMatch::m_FRem(const LHS & L,const RHS & R)
```

AST · строки 500–503

```
502 Возвращает BinaryOp_match<LHS, RHS, Instruction::FRem>(L, R)
```

<a id="sym-1927949"></a>

## llvm::PatternMatch::m_And

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 506 · function

```
BinaryOp_match<LHS,RHS,Instruction::And> llvm::PatternMatch::m_And(const LHS & L,const RHS & R)
```

AST · строки 506–509

```
508 Возвращает BinaryOp_match<LHS, RHS, Instruction::And>(L, R)
```

<a id="sym-1927950"></a>

## llvm::PatternMatch::m_Or

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 512 · function

```
BinaryOp_match<LHS,RHS,Instruction::Or> llvm::PatternMatch::m_Or(const LHS & L,const RHS & R)
```

AST · строки 512–515

```
514 Возвращает BinaryOp_match<LHS, RHS, Instruction::Or>(L, R)
```

<a id="sym-1927951"></a>

## llvm::PatternMatch::m_Xor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 518 · function

```
BinaryOp_match<LHS,RHS,Instruction::Xor> llvm::PatternMatch::m_Xor(const LHS & L,const RHS & R)
```

AST · строки 518–521

```
520 Возвращает BinaryOp_match<LHS, RHS, Instruction::Xor>(L, R)
```

<a id="sym-1927952"></a>

## llvm::PatternMatch::m_Shl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 524 · function

```
BinaryOp_match<LHS,RHS,Instruction::Shl> llvm::PatternMatch::m_Shl(const LHS & L,const RHS & R)
```

AST · строки 524–527

```
526 Возвращает BinaryOp_match<LHS, RHS, Instruction::Shl>(L, R)
```

<a id="sym-1927953"></a>

## llvm::PatternMatch::m_LShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 530 · function

```
BinaryOp_match<LHS,RHS,Instruction::LShr> llvm::PatternMatch::m_LShr(const LHS & L,const RHS & R)
```

AST · строки 530–533

```
532 Возвращает BinaryOp_match<LHS, RHS, Instruction::LShr>(L, R)
```

<a id="sym-1927954"></a>

## llvm::PatternMatch::m_AShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 536 · function

```
BinaryOp_match<LHS,RHS,Instruction::AShr> llvm::PatternMatch::m_AShr(const LHS & L,const RHS & R)
```

AST · строки 536–539

```
538 Возвращает BinaryOp_match<LHS, RHS, Instruction::AShr>(L, R)
```

<a id="sym-1927955"></a>

## llvm::PatternMatch::OverflowingBinaryOp_match::OverflowingBinaryOp_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 547 · function

```
llvm::PatternMatch::OverflowingBinaryOp_match::OverflowingBinaryOp_match(const LHS_t & LHS,const RHS_t & RHS)
```

AST · строки 547–548

```
548 Инициализирует — : L(LHS), R(RHS)
548 Пустое тело функции.
```

<a id="sym-1927956"></a>

## llvm::PatternMatch::OverflowingBinaryOp_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 550 · function

```
bool llvm::PatternMatch::OverflowingBinaryOp_match::match(OpTy * V)
```

AST · строки 550–563

```
551 Если (auto *Op = dyn_cast<OverflowingBinaryOperator>(V))
552   Если (Op->getOpcode() != Opcode)
553     Возвращает false
554   Если (WrapFlags & OverflowingBinaryOperator::NoUnsignedWrap && !Op->hasNoUnsignedWrap())
556     Возвращает false
557   Если (WrapFlags & OverflowingBinaryOperator::NoSignedWrap && !Op->hasNoSignedWrap())
559     Возвращает false
560   Возвращает L.match(Op->getOperand(0)) && R.match(Op->getOperand(1))
562 Возвращает false
```

<a id="sym-1927957"></a>

## llvm::PatternMatch::m_NSWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 569 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Add,OverflowingBinaryOperator::NoSignedWrap> llvm::PatternMatch::m_NSWAdd(const LHS & L,const RHS & R)
```

AST · строки 569–573

```
570 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Add, OverflowingBinaryOperator::NoSignedWrap>( L, R)
```

<a id="sym-1927958"></a>

## llvm::PatternMatch::m_NSWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 577 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Sub,OverflowingBinaryOperator::NoSignedWrap> llvm::PatternMatch::m_NSWSub(const LHS & L,const RHS & R)
```

AST · строки 577–581

```
578 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Sub, OverflowingBinaryOperator::NoSignedWrap>( L, R)
```

<a id="sym-1927959"></a>

## llvm::PatternMatch::m_NSWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 585 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Mul,OverflowingBinaryOperator::NoSignedWrap> llvm::PatternMatch::m_NSWMul(const LHS & L,const RHS & R)
```

AST · строки 585–589

```
586 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Mul, OverflowingBinaryOperator::NoSignedWrap>( L, R)
```

<a id="sym-1927960"></a>

## llvm::PatternMatch::m_NSWShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 593 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Shl,OverflowingBinaryOperator::NoSignedWrap> llvm::PatternMatch::m_NSWShl(const LHS & L,const RHS & R)
```

AST · строки 593–597

```
594 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Shl, OverflowingBinaryOperator::NoSignedWrap>( L, R)
```

<a id="sym-1927961"></a>

## llvm::PatternMatch::m_NUWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 602 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Add,OverflowingBinaryOperator::NoUnsignedWrap> llvm::PatternMatch::m_NUWAdd(const LHS & L,const RHS & R)
```

AST · строки 602–606

```
603 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Add, OverflowingBinaryOperator::NoUnsignedWrap>( L, R)
```

<a id="sym-1927962"></a>

## llvm::PatternMatch::m_NUWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 610 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Sub,OverflowingBinaryOperator::NoUnsignedWrap> llvm::PatternMatch::m_NUWSub(const LHS & L,const RHS & R)
```

AST · строки 610–614

```
611 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Sub, OverflowingBinaryOperator::NoUnsignedWrap>( L, R)
```

<a id="sym-1927963"></a>

## llvm::PatternMatch::m_NUWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 618 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Mul,OverflowingBinaryOperator::NoUnsignedWrap> llvm::PatternMatch::m_NUWMul(const LHS & L,const RHS & R)
```

AST · строки 618–622

```
619 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Mul, OverflowingBinaryOperator::NoUnsignedWrap>( L, R)
```

<a id="sym-1927964"></a>

## llvm::PatternMatch::m_NUWShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 626 · function

```
OverflowingBinaryOp_match<LHS,RHS,Instruction::Shl,OverflowingBinaryOperator::NoUnsignedWrap> llvm::PatternMatch::m_NUWShl(const LHS & L,const RHS & R)
```

AST · строки 626–630

```
627 Возвращает OverflowingBinaryOp_match<LHS, RHS, Instruction::Shl, OverflowingBinaryOperator::NoUnsignedWrap>( L, R)
```

<a id="sym-1927965"></a>

## llvm::PatternMatch::BinOp2_match::BinOp2_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 640 · function

```
llvm::PatternMatch::BinOp2_match::BinOp2_match(const LHS_t & LHS,const RHS_t & RHS)
```

AST · строки 640–640

```
640 Инициализирует — : L(LHS), R(RHS)
640 Пустое тело функции.
```

<a id="sym-1927966"></a>

## llvm::PatternMatch::BinOp2_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 642 · function

```
bool llvm::PatternMatch::BinOp2_match::match(OpTy * V)
```

AST · строки 642–652

```
643 Если (V->getValueID() == Value::InstructionVal + Opc1 || V->getValueID() == Value::InstructionVal + Opc2)
645   Объявляет — auto *I = cast<BinaryOperator>(V);
646   Возвращает L.match(I->getOperand(0)) && R.match(I->getOperand(1))
648 Если (auto *CE = dyn_cast<ConstantExpr>(V))
649   Возвращает (CE->getOpcode() == Opc1 || CE->getOpcode() == Opc2) && L.match(CE->getOperand(0)) && R.match(CE->getOperand(1))
651 Возвращает false
```

<a id="sym-1927967"></a>

## llvm::PatternMatch::m_Shr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 658 · function

```
BinOp2_match<LHS,RHS,Instruction::LShr,Instruction::AShr> llvm::PatternMatch::m_Shr(const LHS & L,const RHS & R)
```

AST · строки 658–660

```
659 Возвращает BinOp2_match<LHS, RHS, Instruction::LShr, Instruction::AShr>(L, R)
```

<a id="sym-1927968"></a>

## llvm::PatternMatch::m_LogicalShift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 665 · function

```
BinOp2_match<LHS,RHS,Instruction::LShr,Instruction::Shl> llvm::PatternMatch::m_LogicalShift(const LHS & L,const RHS & R)
```

AST · строки 665–667

```
666 Возвращает BinOp2_match<LHS, RHS, Instruction::LShr, Instruction::Shl>(L, R)
```

<a id="sym-1927969"></a>

## llvm::PatternMatch::m_IDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 672 · function

```
BinOp2_match<LHS,RHS,Instruction::SDiv,Instruction::UDiv> llvm::PatternMatch::m_IDiv(const LHS & L,const RHS & R)
```

AST · строки 672–674

```
673 Возвращает BinOp2_match<LHS, RHS, Instruction::SDiv, Instruction::UDiv>(L, R)
```

<a id="sym-1927970"></a>

## llvm::PatternMatch::Exact_match::Exact_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 682 · function

```
llvm::PatternMatch::Exact_match::Exact_match(const SubPattern_t & SP)
```

AST · строки 682–682

```
682 Инициализирует — : SubPattern(SP)
682 Пустое тело функции.
```

<a id="sym-1927971"></a>

## llvm::PatternMatch::Exact_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 684 · function

```
bool llvm::PatternMatch::Exact_match::match(OpTy * V)
```

AST · строки 684–688

```
685 Если (PossiblyExactOperator *PEO = dyn_cast<PossiblyExactOperator>(V))
686   Возвращает PEO->isExact() && SubPattern.match(V)
687 Возвращает false
```

<a id="sym-1927972"></a>

## llvm::PatternMatch::m_Exact

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 691 · function

```
Exact_match<T> llvm::PatternMatch::m_Exact(const T & SubPattern)
```

AST · строки 691–693

```
692 Возвращает SubPattern
```

<a id="sym-1927973"></a>

## llvm::PatternMatch::CmpClass_match::CmpClass_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 705 · function

```
llvm::PatternMatch::CmpClass_match::CmpClass_match(PredicateTy & Pred,const LHS_t & LHS,const RHS_t & RHS)
```

AST · строки 705–706

```
706 Инициализирует — : Predicate(Pred), L(LHS), R(RHS)
706 Пустое тело функции.
```

<a id="sym-1927974"></a>

## llvm::PatternMatch::CmpClass_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 708 · function

```
bool llvm::PatternMatch::CmpClass_match::match(OpTy * V)
```

AST · строки 708–715

```
709 Если (Class *I = dyn_cast<Class>(V))
710   Если (L.match(I->getOperand(0)) && R.match(I->getOperand(1)))
711     Записывает в Predicate значение I->getPredicate()
712     Возвращает true
714 Возвращает false
```

<a id="sym-1927975"></a>

## llvm::PatternMatch::m_Cmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 720 · function

```
CmpClass_match<LHS,RHS,CmpInst,CmpInst::Predicate> llvm::PatternMatch::m_Cmp(CmpInst::Predicate & Pred,const LHS & L,const RHS & R)
```

AST · строки 720–722

```
721 Возвращает CmpClass_match<LHS, RHS, CmpInst, CmpInst::Predicate>(Pred, L, R)
```

<a id="sym-1927976"></a>

## llvm::PatternMatch::m_ICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 726 · function

```
CmpClass_match<LHS,RHS,ICmpInst,ICmpInst::Predicate> llvm::PatternMatch::m_ICmp(ICmpInst::Predicate & Pred,const LHS & L,const RHS & R)
```

AST · строки 726–728

```
727 Возвращает CmpClass_match<LHS, RHS, ICmpInst, ICmpInst::Predicate>(Pred, L, R)
```

<a id="sym-1927977"></a>

## llvm::PatternMatch::m_FCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 732 · function

```
CmpClass_match<LHS,RHS,FCmpInst,FCmpInst::Predicate> llvm::PatternMatch::m_FCmp(FCmpInst::Predicate & Pred,const LHS & L,const RHS & R)
```

AST · строки 732–734

```
733 Возвращает CmpClass_match<LHS, RHS, FCmpInst, FCmpInst::Predicate>(Pred, L, R)
```

<a id="sym-1927978"></a>

## llvm::PatternMatch::SelectClass_match::SelectClass_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 746 · function

```
llvm::PatternMatch::SelectClass_match::SelectClass_match(const Cond_t & Cond,const LHS_t & LHS,const RHS_t & RHS)
```

AST · строки 746–747

```
747 Инициализирует — : C(Cond), L(LHS), R(RHS)
747 Пустое тело функции.
```

<a id="sym-1927979"></a>

## llvm::PatternMatch::SelectClass_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 749 · function

```
bool llvm::PatternMatch::SelectClass_match::match(OpTy * V)
```

AST · строки 749–754

```
750 Если (auto *I = dyn_cast<SelectInst>(V))
751   Возвращает C.match(I->getOperand(0)) && L.match(I->getOperand(1)) && R.match(I->getOperand(2))
753 Возвращает false
```

<a id="sym-1927980"></a>

## llvm::PatternMatch::m_Select

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 758 · function

```
SelectClass_match<Cond,LHS,RHS> llvm::PatternMatch::m_Select(const Cond & C,const LHS & L,const RHS & R)
```

AST · строки 758–761

```
760 Возвращает SelectClass_match<Cond, LHS, RHS>(C, L, R)
```

<a id="sym-1927981"></a>

## llvm::PatternMatch::m_SelectCst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 767 · function

```
SelectClass_match<Cond,constantint_match<L>,constantint_match<R>> llvm::PatternMatch::m_SelectCst(const Cond & C)
```

AST · строки 767–769

```
768 Возвращает m_Select(C, m_ConstantInt<L>(), m_ConstantInt<R>())
```

<a id="sym-1927982"></a>

## llvm::PatternMatch::CastClass_match::CastClass_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 778 · function

```
llvm::PatternMatch::CastClass_match::CastClass_match(const Op_t & OpMatch)
```

AST · строки 778–778

```
778 Инициализирует — : Op(OpMatch)
778 Пустое тело функции.
```

<a id="sym-1927983"></a>

## llvm::PatternMatch::CastClass_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 780 · function

```
bool llvm::PatternMatch::CastClass_match::match(OpTy * V)
```

AST · строки 780–784

```
781 Если (auto *O = dyn_cast<Operator>(V))
782   Возвращает O->getOpcode() == Opcode && Op.match(O->getOperand(0))
783 Возвращает false
```

<a id="sym-1927984"></a>

## llvm::PatternMatch::m_BitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 789 · function

```
CastClass_match<OpTy,Instruction::BitCast> llvm::PatternMatch::m_BitCast(const OpTy & Op)
```

AST · строки 789–791

```
790 Возвращает CastClass_match<OpTy, Instruction::BitCast>(Op)
```

<a id="sym-1927985"></a>

## llvm::PatternMatch::m_PtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 795 · function

```
CastClass_match<OpTy,Instruction::PtrToInt> llvm::PatternMatch::m_PtrToInt(const OpTy & Op)
```

AST · строки 795–797

```
796 Возвращает CastClass_match<OpTy, Instruction::PtrToInt>(Op)
```

<a id="sym-1927986"></a>

## llvm::PatternMatch::m_Trunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 801 · function

```
CastClass_match<OpTy,Instruction::Trunc> llvm::PatternMatch::m_Trunc(const OpTy & Op)
```

AST · строки 801–803

```
802 Возвращает CastClass_match<OpTy, Instruction::Trunc>(Op)
```

<a id="sym-1927987"></a>

## llvm::PatternMatch::m_SExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 807 · function

```
CastClass_match<OpTy,Instruction::SExt> llvm::PatternMatch::m_SExt(const OpTy & Op)
```

AST · строки 807–809

```
808 Возвращает CastClass_match<OpTy, Instruction::SExt>(Op)
```

<a id="sym-1927988"></a>

## llvm::PatternMatch::m_ZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 813 · function

```
CastClass_match<OpTy,Instruction::ZExt> llvm::PatternMatch::m_ZExt(const OpTy & Op)
```

AST · строки 813–815

```
814 Возвращает CastClass_match<OpTy, Instruction::ZExt>(Op)
```

<a id="sym-1927989"></a>

## llvm::PatternMatch::m_UIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 819 · function

```
CastClass_match<OpTy,Instruction::UIToFP> llvm::PatternMatch::m_UIToFP(const OpTy & Op)
```

AST · строки 819–821

```
820 Возвращает CastClass_match<OpTy, Instruction::UIToFP>(Op)
```

<a id="sym-1927990"></a>

## llvm::PatternMatch::m_SIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 825 · function

```
CastClass_match<OpTy,Instruction::SIToFP> llvm::PatternMatch::m_SIToFP(const OpTy & Op)
```

AST · строки 825–827

```
826 Возвращает CastClass_match<OpTy, Instruction::SIToFP>(Op)
```

<a id="sym-1927991"></a>

## llvm::PatternMatch::not_match::not_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 836 · function

```
llvm::PatternMatch::not_match::not_match(const LHS_t & LHS)
```

AST · строки 836–836

```
836 Инициализирует — : L(LHS)
836 Пустое тело функции.
```

<a id="sym-1927992"></a>

## llvm::PatternMatch::not_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 838 · function

```
bool llvm::PatternMatch::not_match::match(OpTy * V)
```

AST · строки 838–843

```
839 Если (auto *O = dyn_cast<Operator>(V))
840   Если (O->getOpcode() == Instruction::Xor)
841     Возвращает matchIfNot(O->getOperand(0), O->getOperand(1))
842 Возвращает false
```

<a id="sym-1927993"></a>

## llvm::PatternMatch::not_match::matchIfNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 846 · function

```
bool llvm::PatternMatch::not_match::matchIfNot(Value * LHS,Value * RHS)
```

AST · строки 846–851

```
847 Возвращает (isa<ConstantInt>(RHS) || isa<ConstantDataVector>(RHS) || // FIXME: Remove CV. isa<ConstantVector>(RHS)) && cast<Constant>(RHS)->isAllOnesValue() && L.match(LHS)
```

<a id="sym-1927994"></a>

## llvm::PatternMatch::m_Not

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 854 · function

```
not_match<LHS> llvm::PatternMatch::m_Not(const LHS & L)
```

AST · строки 854–854

```
854 Возвращает L
```

<a id="sym-1927995"></a>

## llvm::PatternMatch::neg_match::neg_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 859 · function

```
llvm::PatternMatch::neg_match::neg_match(const LHS_t & LHS)
```

AST · строки 859–859

```
859 Инициализирует — : L(LHS)
859 Пустое тело функции.
```

<a id="sym-1927996"></a>

## llvm::PatternMatch::neg_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 861 · function

```
bool llvm::PatternMatch::neg_match::match(OpTy * V)
```

AST · строки 861–866

```
862 Если (auto *O = dyn_cast<Operator>(V))
863   Если (O->getOpcode() == Instruction::Sub)
864     Возвращает matchIfNeg(O->getOperand(0), O->getOperand(1))
865 Возвращает false
```

<a id="sym-1927997"></a>

## llvm::PatternMatch::neg_match::matchIfNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 869 · function

```
bool llvm::PatternMatch::neg_match::matchIfNeg(Value * LHS,Value * RHS)
```

AST · строки 869–873

```
870 Возвращает ((isa<ConstantInt>(LHS) && cast<ConstantInt>(LHS)->isZero()) || isa<ConstantAggregateZero>(LHS)) && L.match(RHS)
```

<a id="sym-1927998"></a>

## llvm::PatternMatch::m_Neg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 877 · function

```
neg_match<LHS> llvm::PatternMatch::m_Neg(const LHS & L)
```

AST · строки 877–877

```
877 Возвращает L
```

<a id="sym-1927999"></a>

## llvm::PatternMatch::fneg_match::fneg_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 882 · function

```
llvm::PatternMatch::fneg_match::fneg_match(const LHS_t & LHS)
```

AST · строки 882–882

```
882 Инициализирует — : L(LHS)
882 Пустое тело функции.
```

<a id="sym-1928000"></a>

## llvm::PatternMatch::fneg_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 884 · function

```
bool llvm::PatternMatch::fneg_match::match(OpTy * V)
```

AST · строки 884–889

```
885 Если (auto *O = dyn_cast<Operator>(V))
886   Если (O->getOpcode() == Instruction::FSub)
887     Возвращает matchIfFNeg(O->getOperand(0), O->getOperand(1))
888 Возвращает false
```

