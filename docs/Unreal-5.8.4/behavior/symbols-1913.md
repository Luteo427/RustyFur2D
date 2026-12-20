# Записи 1912001–1913000

[По модулям](README.md) · [Предыдущий том](symbols-1912.md) · [Следующий том](symbols-1914.md)

<a id="sym-1912001"></a>

## LLVMMDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2129 · prototype

```
LLVMValueRef LLVMMDNode(LLVMValueRef * Vals,unsigned Count)
```

Комментарий исходника

```
Obtain a MDNode value from the global context.
```

<a id="sym-1912002"></a>

## LLVMGetMDString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2138 · prototype

```
const char * LLVMGetMDString(LLVMValueRef V,unsigned * Len)
```

Комментарий исходника

```
Obtain the underlying string from a MDString value.

@param V Instance to obtain string from.
@param Len Memory address which will hold length of returned string.
@return String data in MDString.
```

<a id="sym-1912003"></a>

## LLVMGetMDNodeNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2146 · prototype

```
unsigned LLVMGetMDNodeNumOperands(LLVMValueRef V)
```

Комментарий исходника

```
Obtain the number of operands from an MDNode value.

@param V MDNode to get number of operands from.
@return Number of operands of the MDNode.
```

<a id="sym-1912004"></a>

## LLVMGetMDNodeOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2159 · prototype

```
void LLVMGetMDNodeOperands(LLVMValueRef V,LLVMValueRef * Dest)
```

Комментарий исходника

```
Obtain the given MDNode's operands.

The passed LLVMValueRef pointer should point to enough memory to hold all of
the operands of the given MDNode (see LLVMGetMDNodeNumOperands) as
LLVMValueRefs. This memory will be populated with the LLVMValueRefs of the
MDNode's operands.

@param V MDNode to get the operands from.
@param Dest Destination array for operands.
```

<a id="sym-1912005"></a>

## LLVMBasicBlockAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2185 · prototype

```
LLVMValueRef LLVMBasicBlockAsValue(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Convert a basic block instance to a value type.
```

<a id="sym-1912006"></a>

## LLVMValueIsBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2190 · prototype

```
LLVMBool LLVMValueIsBasicBlock(LLVMValueRef Val)
```

Комментарий исходника

```
Determine whether an LLVMValueRef is itself a basic block.
```

<a id="sym-1912007"></a>

## LLVMValueAsBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2195 · prototype

```
LLVMBasicBlockRef LLVMValueAsBasicBlock(LLVMValueRef Val)
```

Комментарий исходника

```
Convert an LLVMValueRef to an LLVMBasicBlockRef instance.
```

<a id="sym-1912008"></a>

## LLVMGetBasicBlockParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2202 · prototype

```
LLVMValueRef LLVMGetBasicBlockParent(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Obtain the function to which a basic block belongs.

@see llvm::BasicBlock::getParent()
```

<a id="sym-1912009"></a>

## LLVMGetBasicBlockTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2214 · prototype

```
LLVMValueRef LLVMGetBasicBlockTerminator(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Obtain the terminator instruction for a basic block.

If the basic block does not have a terminator (it is not well-formed
if it doesn't), then NULL is returned.

The returned LLVMValueRef corresponds to a llvm::TerminatorInst.

@see llvm::BasicBlock::getTerminator()
```

<a id="sym-1912010"></a>

## LLVMCountBasicBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2221 · prototype

```
unsigned LLVMCountBasicBlocks(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the number of basic blocks in a function.

@param Fn Function value to operate on.
```

<a id="sym-1912011"></a>

## LLVMGetBasicBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2231 · prototype

```
void LLVMGetBasicBlocks(LLVMValueRef Fn,LLVMBasicBlockRef * BasicBlocks)
```

Комментарий исходника

```
Obtain all of the basic blocks in a function.

This operates on a function value. The BasicBlocks parameter is a
pointer to a pre-allocated array of LLVMBasicBlockRef of at least
LLVMCountBasicBlocks() in length. This array is populated with
LLVMBasicBlockRef instances.
```

<a id="sym-1912012"></a>

## LLVMGetFirstBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2241 · prototype

```
LLVMBasicBlockRef LLVMGetFirstBasicBlock(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the first basic block in a function.

The returned basic block can be used as an iterator. You will likely
eventually call into LLVMGetNextBasicBlock() with it.

@see llvm::Function::begin()
```

<a id="sym-1912013"></a>

## LLVMGetLastBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2248 · prototype

```
LLVMBasicBlockRef LLVMGetLastBasicBlock(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the last basic block in a function.

@see llvm::Function::end()
```

<a id="sym-1912014"></a>

## LLVMGetNextBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2253 · prototype

```
LLVMBasicBlockRef LLVMGetNextBasicBlock(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Advance a basic block iterator.
```

<a id="sym-1912015"></a>

## LLVMGetPreviousBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2258 · prototype

```
LLVMBasicBlockRef LLVMGetPreviousBasicBlock(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Go backwards in a basic block iterator.
```

<a id="sym-1912016"></a>

## LLVMGetEntryBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2266 · prototype

```
LLVMBasicBlockRef LLVMGetEntryBasicBlock(LLVMValueRef Fn)
```

Комментарий исходника

```
Obtain the basic block that corresponds to the entry point of a
function.

@see llvm::Function::getEntryBlock()
```

<a id="sym-1912017"></a>

## LLVMAppendBasicBlockInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2273 · prototype

```
LLVMBasicBlockRef LLVMAppendBasicBlockInContext(LLVMContextRef C,LLVMValueRef Fn,const char * Name)
```

Комментарий исходника

```
Append a basic block to the end of a function.

@see llvm::BasicBlock::Create()
```

<a id="sym-1912018"></a>

## LLVMAppendBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2283 · prototype

```
LLVMBasicBlockRef LLVMAppendBasicBlock(LLVMValueRef Fn,const char * Name)
```

Комментарий исходника

```
Append a basic block to the end of a function using the global
context.

@see llvm::BasicBlock::Create()
```

<a id="sym-1912019"></a>

## LLVMInsertBasicBlockInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2293 · prototype

```
LLVMBasicBlockRef LLVMInsertBasicBlockInContext(LLVMContextRef C,LLVMBasicBlockRef BB,const char * Name)
```

Комментарий исходника

```
Insert a basic block in a function before another basic block.

The function to add to is determined by the function of the
passed basic block.

@see llvm::BasicBlock::Create()
```

<a id="sym-1912020"></a>

## LLVMInsertBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2302 · prototype

```
LLVMBasicBlockRef LLVMInsertBasicBlock(LLVMBasicBlockRef InsertBeforeBB,const char * Name)
```

Комментарий исходника

```
Insert a basic block in a function using the global context.

@see llvm::BasicBlock::Create()
```

<a id="sym-1912021"></a>

## LLVMDeleteBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2313 · prototype

```
void LLVMDeleteBasicBlock(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Remove a basic block from a function and delete it.

This deletes the basic block from its containing function and deletes
the basic block itself.

@see llvm::BasicBlock::eraseFromParent()
```

<a id="sym-1912022"></a>

## LLVMRemoveBasicBlockFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2323 · prototype

```
void LLVMRemoveBasicBlockFromParent(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Remove a basic block from a function.

This deletes the basic block from its containing function but keep
the basic block alive.

@see llvm::BasicBlock::removeFromParent()
```

<a id="sym-1912023"></a>

## LLVMMoveBasicBlockBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2330 · prototype

```
void LLVMMoveBasicBlockBefore(LLVMBasicBlockRef BB,LLVMBasicBlockRef MovePos)
```

Комментарий исходника

```
Move a basic block to before another one.

@see llvm::BasicBlock::moveBefore()
```

<a id="sym-1912024"></a>

## LLVMMoveBasicBlockAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2337 · prototype

```
void LLVMMoveBasicBlockAfter(LLVMBasicBlockRef BB,LLVMBasicBlockRef MovePos)
```

Комментарий исходника

```
Move a basic block to after another one.

@see llvm::BasicBlock::moveAfter()
```

<a id="sym-1912025"></a>

## LLVMGetFirstInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2345 · prototype

```
LLVMValueRef LLVMGetFirstInstruction(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Obtain the first instruction in a basic block.

The returned LLVMValueRef corresponds to a llvm::Instruction
instance.
```

<a id="sym-1912026"></a>

## LLVMGetLastInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2352 · prototype

```
LLVMValueRef LLVMGetLastInstruction(LLVMBasicBlockRef BB)
```

Комментарий исходника

```
Obtain the last instruction in a basic block.

The returned LLVMValueRef corresponds to an LLVM:Instruction.
```

<a id="sym-1912027"></a>

## LLVMHasMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2378 · prototype

```
int LLVMHasMetadata(LLVMValueRef Val)
```

Комментарий исходника

```
Determine whether an instruction has any metadata attached.
```

<a id="sym-1912028"></a>

## LLVMGetMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2383 · prototype

```
LLVMValueRef LLVMGetMetadata(LLVMValueRef Val,unsigned KindID)
```

Комментарий исходника

```
Return metadata associated with an instruction value.
```

<a id="sym-1912029"></a>

## LLVMSetMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2388 · prototype

```
void LLVMSetMetadata(LLVMValueRef Val,unsigned KindID,LLVMValueRef Node)
```

Комментарий исходника

```
Set metadata associated with an instruction value.
```

<a id="sym-1912030"></a>

## LLVMGetInstructionParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2395 · prototype

```
LLVMBasicBlockRef LLVMGetInstructionParent(LLVMValueRef Inst)
```

Комментарий исходника

```
Obtain the basic block to which an instruction belongs.

@see llvm::Instruction::getParent()
```

<a id="sym-1912031"></a>

## LLVMGetNextInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2405 · prototype

```
LLVMValueRef LLVMGetNextInstruction(LLVMValueRef Inst)
```

Комментарий исходника

```
Obtain the instruction that occurs after the one specified.

The next instruction will be from the same basic block.

If this is the last instruction in a basic block, NULL will be
returned.
```

<a id="sym-1912032"></a>

## LLVMGetPreviousInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2413 · prototype

```
LLVMValueRef LLVMGetPreviousInstruction(LLVMValueRef Inst)
```

Комментарий исходника

```
Obtain the instruction that occurred before this one.

If the instruction is the first instruction in a basic block, NULL
will be returned.
```

<a id="sym-1912033"></a>

## LLVMInstructionEraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2423 · prototype

```
void LLVMInstructionEraseFromParent(LLVMValueRef Inst)
```

Комментарий исходника

```
Remove and delete an instruction.

The instruction specified is removed from its containing building
block and then deleted.

@see llvm::Instruction::eraseFromParent()
```

<a id="sym-1912034"></a>

## LLVMGetInstructionOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2430 · prototype

```
LLVMOpcode LLVMGetInstructionOpcode(LLVMValueRef Inst)
```

Комментарий исходника

```
Obtain the code opcode for an individual instruction.

@see llvm::Instruction::getOpCode()
```

<a id="sym-1912035"></a>

## LLVMGetICmpPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2440 · prototype

```
LLVMIntPredicate LLVMGetICmpPredicate(LLVMValueRef Inst)
```

Комментарий исходника

```
Obtain the predicate of an instruction.

This is only valid for instructions that correspond to llvm::ICmpInst
or llvm::ConstantExpr whose opcode is llvm::Instruction::ICmp.

@see llvm::ICmpInst::getPredicate()
```

<a id="sym-1912036"></a>

## LLVMGetFCmpPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2450 · prototype

```
LLVMRealPredicate LLVMGetFCmpPredicate(LLVMValueRef Inst)
```

Комментарий исходника

```
Obtain the float predicate of an instruction.

This is only valid for instructions that correspond to llvm::FCmpInst
or llvm::ConstantExpr whose opcode is llvm::Instruction::FCmp.

@see llvm::FCmpInst::getPredicate()
```

<a id="sym-1912037"></a>

## LLVMInstructionClone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2460 · prototype

```
LLVMValueRef LLVMInstructionClone(LLVMValueRef Inst)
```

Комментарий исходника

```
Create a copy of 'this' instruction that is identical in all ways
except the following:
  * The instruction has no parent
  * The instruction has no name

@see llvm::Instruction::clone()
```

<a id="sym-1912038"></a>

## LLVMSetInstructionCallConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2481 · prototype

```
void LLVMSetInstructionCallConv(LLVMValueRef Instr,unsigned CC)
```

Комментарий исходника

```
Set the calling convention for a call instruction.

This expects an LLVMValueRef that corresponds to a llvm::CallInst or
llvm::InvokeInst.

@see llvm::CallInst::setCallingConv()
@see llvm::InvokeInst::setCallingConv()
```

<a id="sym-1912039"></a>

## LLVMGetInstructionCallConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2491 · prototype

```
unsigned LLVMGetInstructionCallConv(LLVMValueRef Instr)
```

Комментарий исходника

```
Obtain the calling convention for a call instruction.

This is the opposite of LLVMSetInstructionCallConv(). Reads its
usage.

@see LLVMSetInstructionCallConv()
```

<a id="sym-1912040"></a>

## LLVMAddInstrAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2494 · prototype

```
void LLVMAddInstrAttribute(LLVMValueRef Instr,unsigned index,LLVMAttribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912041"></a>

## LLVMRemoveInstrAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2495 · prototype

```
void LLVMRemoveInstrAttribute(LLVMValueRef Instr,unsigned index,LLVMAttribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912042"></a>

## LLVMSetInstrParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2497 · prototype

```
void LLVMSetInstrParamAlignment(LLVMValueRef Instr,unsigned index,unsigned align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912043"></a>

## LLVMIsTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2507 · prototype

```
LLVMBool LLVMIsTailCall(LLVMValueRef CallInst)
```

Комментарий исходника

```
Obtain whether a call instruction is a tail call.

This only works on llvm::CallInst instructions.

@see llvm::CallInst::isTailCall()
```

<a id="sym-1912044"></a>

## LLVMSetTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2516 · prototype

```
void LLVMSetTailCall(LLVMValueRef CallInst,LLVMBool IsTailCall)
```

Комментарий исходника

```
Set whether a call instruction is a tail call.

This only works on llvm::CallInst instructions.

@see llvm::CallInst::setTailCall()
```

<a id="sym-1912045"></a>

## LLVMGetNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2536 · prototype

```
unsigned LLVMGetNumSuccessors(LLVMValueRef Term)
```

Комментарий исходника

```
Return the number of successors that this terminator has.

@see llvm::TerminatorInst::getNumSuccessors
```

<a id="sym-1912046"></a>

## LLVMGetSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2543 · prototype

```
LLVMBasicBlockRef LLVMGetSuccessor(LLVMValueRef Term,unsigned i)
```

Комментарий исходника

```
Return the specified successor.

@see llvm::TerminatorInst::getSuccessor
```

<a id="sym-1912047"></a>

## LLVMSetSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2550 · prototype

```
void LLVMSetSuccessor(LLVMValueRef Term,unsigned i,LLVMBasicBlockRef block)
```

Комментарий исходника

```
Update the specified successor to point at the provided block.

@see llvm::TerminatorInst::setSuccessor
```

<a id="sym-1912048"></a>

## LLVMIsConditional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2559 · prototype

```
LLVMBool LLVMIsConditional(LLVMValueRef Branch)
```

Комментарий исходника

```
Return if a branch is conditional.

This only works on llvm::BranchInst instructions.

@see llvm::BranchInst::isConditional
```

<a id="sym-1912049"></a>

## LLVMGetCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2568 · prototype

```
LLVMValueRef LLVMGetCondition(LLVMValueRef Branch)
```

Комментарий исходника

```
Return the condition of a branch instruction.

This only works on llvm::BranchInst instructions.

@see llvm::BranchInst::getCondition
```

<a id="sym-1912050"></a>

## LLVMSetCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2577 · prototype

```
void LLVMSetCondition(LLVMValueRef Branch,LLVMValueRef Cond)
```

Комментарий исходника

```
Set the condition of a branch instruction.

This only works on llvm::BranchInst instructions.

@see llvm::BranchInst::setCondition
```

<a id="sym-1912051"></a>

## LLVMGetSwitchDefaultDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2586 · prototype

```
LLVMBasicBlockRef LLVMGetSwitchDefaultDest(LLVMValueRef SwitchInstr)
```

Комментарий исходника

```
Obtain the default destination basic block of a switch instruction.

This only works on llvm::SwitchInst instructions.

@see llvm::SwitchInst::getDefaultDest()
```

<a id="sym-1912052"></a>

## LLVMAddIncoming

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2604 · prototype

```
void LLVMAddIncoming(LLVMValueRef PhiNode,LLVMValueRef * IncomingValues,LLVMBasicBlockRef * IncomingBlocks,unsigned Count)
```

Комментарий исходника

```
Add an incoming value to the end of a PHI list.
```

<a id="sym-1912053"></a>

## LLVMCountIncoming

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2610 · prototype

```
unsigned LLVMCountIncoming(LLVMValueRef PhiNode)
```

Комментарий исходника

```
Obtain the number of incoming basic blocks to a PHI node.
```

<a id="sym-1912054"></a>

## LLVMGetIncomingValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2615 · prototype

```
LLVMValueRef LLVMGetIncomingValue(LLVMValueRef PhiNode,unsigned Index)
```

Комментарий исходника

```
Obtain an incoming value to a PHI node as an LLVMValueRef.
```

<a id="sym-1912055"></a>

## LLVMGetIncomingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2620 · prototype

```
LLVMBasicBlockRef LLVMGetIncomingBlock(LLVMValueRef PhiNode,unsigned Index)
```

Комментарий исходника

```
Obtain an incoming value to a PHI node as an LLVMBasicBlockRef.
```

<a id="sym-1912056"></a>

## LLVMCreateBuilderInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2643 · prototype

```
LLVMBuilderRef LLVMCreateBuilderInContext(LLVMContextRef C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912057"></a>

## LLVMCreateBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2644 · prototype

```
LLVMBuilderRef LLVMCreateBuilder(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912058"></a>

## LLVMPositionBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2645 · prototype

```
void LLVMPositionBuilder(LLVMBuilderRef Builder,LLVMBasicBlockRef Block,LLVMValueRef Instr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912059"></a>

## LLVMPositionBuilderBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2647 · prototype

```
void LLVMPositionBuilderBefore(LLVMBuilderRef Builder,LLVMValueRef Instr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912060"></a>

## LLVMPositionBuilderAtEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2648 · prototype

```
void LLVMPositionBuilderAtEnd(LLVMBuilderRef Builder,LLVMBasicBlockRef Block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912061"></a>

## LLVMGetInsertBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2649 · prototype

```
LLVMBasicBlockRef LLVMGetInsertBlock(LLVMBuilderRef Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912062"></a>

## LLVMClearInsertionPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2650 · prototype

```
void LLVMClearInsertionPosition(LLVMBuilderRef Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912063"></a>

## LLVMInsertIntoBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2651 · prototype

```
void LLVMInsertIntoBuilder(LLVMBuilderRef Builder,LLVMValueRef Instr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912064"></a>

## LLVMInsertIntoBuilderWithName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2652 · prototype

```
void LLVMInsertIntoBuilderWithName(LLVMBuilderRef Builder,LLVMValueRef Instr,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912065"></a>

## LLVMDisposeBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2654 · prototype

```
void LLVMDisposeBuilder(LLVMBuilderRef Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912066"></a>

## LLVMSetCurrentDebugLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2657 · prototype

```
void LLVMSetCurrentDebugLocation(LLVMBuilderRef Builder,LLVMValueRef L)
```

Комментарий исходника

```
Metadata
```

<a id="sym-1912067"></a>

## LLVMGetCurrentDebugLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2658 · prototype

```
LLVMValueRef LLVMGetCurrentDebugLocation(LLVMBuilderRef Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912068"></a>

## LLVMSetInstDebugLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2659 · prototype

```
void LLVMSetInstDebugLocation(LLVMBuilderRef Builder,LLVMValueRef Inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912069"></a>

## LLVMBuildRetVoid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2662 · prototype

```
LLVMValueRef LLVMBuildRetVoid(LLVMBuilderRef)
```

Комментарий исходника

```
Terminators
```

<a id="sym-1912070"></a>

## LLVMBuildRet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2663 · prototype

```
LLVMValueRef LLVMBuildRet(LLVMBuilderRef,LLVMValueRef V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912071"></a>

## LLVMBuildAggregateRet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2664 · prototype

```
LLVMValueRef LLVMBuildAggregateRet(LLVMBuilderRef,LLVMValueRef * RetVals,unsigned N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912072"></a>

## LLVMBuildBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2666 · prototype

```
LLVMValueRef LLVMBuildBr(LLVMBuilderRef,LLVMBasicBlockRef Dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912073"></a>

## LLVMBuildCondBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2667 · prototype

```
LLVMValueRef LLVMBuildCondBr(LLVMBuilderRef,LLVMValueRef If,LLVMBasicBlockRef Then,LLVMBasicBlockRef Else)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912074"></a>

## LLVMBuildSwitch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2669 · prototype

```
LLVMValueRef LLVMBuildSwitch(LLVMBuilderRef,LLVMValueRef V,LLVMBasicBlockRef Else,unsigned NumCases)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912075"></a>

## LLVMBuildIndirectBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2671 · prototype

```
LLVMValueRef LLVMBuildIndirectBr(LLVMBuilderRef B,LLVMValueRef Addr,unsigned NumDests)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912076"></a>

## LLVMBuildInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2673 · prototype

```
LLVMValueRef LLVMBuildInvoke(LLVMBuilderRef,LLVMValueRef Fn,LLVMValueRef * Args,unsigned NumArgs,LLVMBasicBlockRef Then,LLVMBasicBlockRef Catch,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912077"></a>

## LLVMBuildLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2677 · prototype

```
LLVMValueRef LLVMBuildLandingPad(LLVMBuilderRef B,LLVMTypeRef Ty,unsigned NumClauses,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912078"></a>

## LLVMBuildResume

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2679 · prototype

```
LLVMValueRef LLVMBuildResume(LLVMBuilderRef B,LLVMValueRef Exn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912079"></a>

## LLVMBuildUnreachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2680 · prototype

```
LLVMValueRef LLVMBuildUnreachable(LLVMBuilderRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912080"></a>

## LLVMAddCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2683 · prototype

```
void LLVMAddCase(LLVMValueRef Switch,LLVMValueRef OnVal,LLVMBasicBlockRef Dest)
```

Комментарий исходника

```
Add a case to the switch instruction
```

<a id="sym-1912081"></a>

## LLVMAddDestination

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2687 · prototype

```
void LLVMAddDestination(LLVMValueRef IndirectBr,LLVMBasicBlockRef Dest)
```

Комментарий исходника

```
Add a destination to the indirectbr instruction
```

<a id="sym-1912082"></a>

## LLVMAddClause

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2690 · prototype

```
void LLVMAddClause(LLVMValueRef LandingPad,LLVMValueRef ClauseVal)
```

Комментарий исходника

```
Add a catch or filter clause to the landingpad instruction
```

<a id="sym-1912083"></a>

## LLVMSetCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2693 · prototype

```
void LLVMSetCleanup(LLVMValueRef LandingPad,LLVMBool Val)
```

Комментарий исходника

```
Set the 'cleanup' flag in the landingpad instruction
```

<a id="sym-1912084"></a>

## LLVMBuildAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2696 · prototype

```
LLVMValueRef LLVMBuildAdd(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Комментарий исходника

```
Arithmetic
```

<a id="sym-1912085"></a>

## LLVMBuildNSWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2698 · prototype

```
LLVMValueRef LLVMBuildNSWAdd(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912086"></a>

## LLVMBuildNUWAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2700 · prototype

```
LLVMValueRef LLVMBuildNUWAdd(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912087"></a>

## LLVMBuildFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2702 · prototype

```
LLVMValueRef LLVMBuildFAdd(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912088"></a>

## LLVMBuildSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2704 · prototype

```
LLVMValueRef LLVMBuildSub(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912089"></a>

## LLVMBuildNSWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2706 · prototype

```
LLVMValueRef LLVMBuildNSWSub(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912090"></a>

## LLVMBuildNUWSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2708 · prototype

```
LLVMValueRef LLVMBuildNUWSub(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912091"></a>

## LLVMBuildFSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2710 · prototype

```
LLVMValueRef LLVMBuildFSub(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912092"></a>

## LLVMBuildMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2712 · prototype

```
LLVMValueRef LLVMBuildMul(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912093"></a>

## LLVMBuildNSWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2714 · prototype

```
LLVMValueRef LLVMBuildNSWMul(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912094"></a>

## LLVMBuildNUWMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2716 · prototype

```
LLVMValueRef LLVMBuildNUWMul(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912095"></a>

## LLVMBuildFMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2718 · prototype

```
LLVMValueRef LLVMBuildFMul(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912096"></a>

## LLVMBuildUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2720 · prototype

```
LLVMValueRef LLVMBuildUDiv(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912097"></a>

## LLVMBuildSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2722 · prototype

```
LLVMValueRef LLVMBuildSDiv(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912098"></a>

## LLVMBuildExactSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2724 · prototype

```
LLVMValueRef LLVMBuildExactSDiv(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912099"></a>

## LLVMBuildFDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2726 · prototype

```
LLVMValueRef LLVMBuildFDiv(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912100"></a>

## LLVMBuildURem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2728 · prototype

```
LLVMValueRef LLVMBuildURem(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912101"></a>

## LLVMBuildSRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2730 · prototype

```
LLVMValueRef LLVMBuildSRem(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912102"></a>

## LLVMBuildFRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2732 · prototype

```
LLVMValueRef LLVMBuildFRem(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912103"></a>

## LLVMBuildShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2734 · prototype

```
LLVMValueRef LLVMBuildShl(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912104"></a>

## LLVMBuildLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2736 · prototype

```
LLVMValueRef LLVMBuildLShr(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912105"></a>

## LLVMBuildAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2738 · prototype

```
LLVMValueRef LLVMBuildAShr(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912106"></a>

## LLVMBuildAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2740 · prototype

```
LLVMValueRef LLVMBuildAnd(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912107"></a>

## LLVMBuildOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2742 · prototype

```
LLVMValueRef LLVMBuildOr(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912108"></a>

## LLVMBuildXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2744 · prototype

```
LLVMValueRef LLVMBuildXor(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912109"></a>

## LLVMBuildBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2746 · prototype

```
LLVMValueRef LLVMBuildBinOp(LLVMBuilderRef B,LLVMOpcode Op,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912110"></a>

## LLVMBuildNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2749 · prototype

```
LLVMValueRef LLVMBuildNeg(LLVMBuilderRef,LLVMValueRef V,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912111"></a>

## LLVMBuildNSWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2750 · prototype

```
LLVMValueRef LLVMBuildNSWNeg(LLVMBuilderRef B,LLVMValueRef V,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912112"></a>

## LLVMBuildNUWNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2752 · prototype

```
LLVMValueRef LLVMBuildNUWNeg(LLVMBuilderRef B,LLVMValueRef V,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912113"></a>

## LLVMBuildFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2754 · prototype

```
LLVMValueRef LLVMBuildFNeg(LLVMBuilderRef,LLVMValueRef V,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912114"></a>

## LLVMBuildNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2755 · prototype

```
LLVMValueRef LLVMBuildNot(LLVMBuilderRef,LLVMValueRef V,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912115"></a>

## LLVMBuildMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2758 · prototype

```
LLVMValueRef LLVMBuildMalloc(LLVMBuilderRef,LLVMTypeRef Ty,const char * Name)
```

Комментарий исходника

```
Memory
```

<a id="sym-1912116"></a>

## LLVMBuildArrayMalloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2759 · prototype

```
LLVMValueRef LLVMBuildArrayMalloc(LLVMBuilderRef,LLVMTypeRef Ty,LLVMValueRef Val,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912117"></a>

## LLVMBuildAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2761 · prototype

```
LLVMValueRef LLVMBuildAlloca(LLVMBuilderRef,LLVMTypeRef Ty,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912118"></a>

## LLVMBuildArrayAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2762 · prototype

```
LLVMValueRef LLVMBuildArrayAlloca(LLVMBuilderRef,LLVMTypeRef Ty,LLVMValueRef Val,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912119"></a>

## LLVMBuildFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2764 · prototype

```
LLVMValueRef LLVMBuildFree(LLVMBuilderRef,LLVMValueRef PointerVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912120"></a>

## LLVMBuildLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2765 · prototype

```
LLVMValueRef LLVMBuildLoad(LLVMBuilderRef,LLVMValueRef PointerVal,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912121"></a>

## LLVMBuildStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2767 · prototype

```
LLVMValueRef LLVMBuildStore(LLVMBuilderRef,LLVMValueRef Val,LLVMValueRef Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912122"></a>

## LLVMBuildGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2768 · prototype

```
LLVMValueRef LLVMBuildGEP(LLVMBuilderRef B,LLVMValueRef Pointer,LLVMValueRef * Indices,unsigned NumIndices,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912123"></a>

## LLVMBuildInBoundsGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2771 · prototype

```
LLVMValueRef LLVMBuildInBoundsGEP(LLVMBuilderRef B,LLVMValueRef Pointer,LLVMValueRef * Indices,unsigned NumIndices,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912124"></a>

## LLVMBuildStructGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2774 · prototype

```
LLVMValueRef LLVMBuildStructGEP(LLVMBuilderRef B,LLVMValueRef Pointer,unsigned Idx,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912125"></a>

## LLVMBuildGlobalString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2776 · prototype

```
LLVMValueRef LLVMBuildGlobalString(LLVMBuilderRef B,const char * Str,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912126"></a>

## LLVMBuildGlobalStringPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2778 · prototype

```
LLVMValueRef LLVMBuildGlobalStringPtr(LLVMBuilderRef B,const char * Str,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912127"></a>

## LLVMGetVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2780 · prototype

```
LLVMBool LLVMGetVolatile(LLVMValueRef MemoryAccessInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912128"></a>

## LLVMSetVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2781 · prototype

```
void LLVMSetVolatile(LLVMValueRef MemoryAccessInst,LLVMBool IsVolatile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912129"></a>

## LLVMBuildTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2784 · prototype

```
LLVMValueRef LLVMBuildTrunc(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Комментарий исходника

```
Casts
```

<a id="sym-1912130"></a>

## LLVMBuildZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2786 · prototype

```
LLVMValueRef LLVMBuildZExt(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912131"></a>

## LLVMBuildSExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2788 · prototype

```
LLVMValueRef LLVMBuildSExt(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912132"></a>

## LLVMBuildFPToUI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2790 · prototype

```
LLVMValueRef LLVMBuildFPToUI(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912133"></a>

## LLVMBuildFPToSI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2792 · prototype

```
LLVMValueRef LLVMBuildFPToSI(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912134"></a>

## LLVMBuildUIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2794 · prototype

```
LLVMValueRef LLVMBuildUIToFP(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912135"></a>

## LLVMBuildSIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2796 · prototype

```
LLVMValueRef LLVMBuildSIToFP(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912136"></a>

## LLVMBuildFPTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2798 · prototype

```
LLVMValueRef LLVMBuildFPTrunc(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912137"></a>

## LLVMBuildFPExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2800 · prototype

```
LLVMValueRef LLVMBuildFPExt(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912138"></a>

## LLVMBuildPtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2802 · prototype

```
LLVMValueRef LLVMBuildPtrToInt(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912139"></a>

## LLVMBuildIntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2804 · prototype

```
LLVMValueRef LLVMBuildIntToPtr(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912140"></a>

## LLVMBuildBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2806 · prototype

```
LLVMValueRef LLVMBuildBitCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912141"></a>

## LLVMBuildAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2808 · prototype

```
LLVMValueRef LLVMBuildAddrSpaceCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912142"></a>

## LLVMBuildZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2810 · prototype

```
LLVMValueRef LLVMBuildZExtOrBitCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912143"></a>

## LLVMBuildSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2812 · prototype

```
LLVMValueRef LLVMBuildSExtOrBitCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912144"></a>

## LLVMBuildTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2814 · prototype

```
LLVMValueRef LLVMBuildTruncOrBitCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912145"></a>

## LLVMBuildCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2816 · prototype

```
LLVMValueRef LLVMBuildCast(LLVMBuilderRef B,LLVMOpcode Op,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912146"></a>

## LLVMBuildPointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2818 · prototype

```
LLVMValueRef LLVMBuildPointerCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912147"></a>

## LLVMBuildIntCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2820 · prototype

```
LLVMValueRef LLVMBuildIntCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912148"></a>

## LLVMBuildFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2822 · prototype

```
LLVMValueRef LLVMBuildFPCast(LLVMBuilderRef,LLVMValueRef Val,LLVMTypeRef DestTy,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912149"></a>

## LLVMBuildICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2826 · prototype

```
LLVMValueRef LLVMBuildICmp(LLVMBuilderRef,LLVMIntPredicate Op,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Комментарий исходника

```
Comparisons
```

<a id="sym-1912150"></a>

## LLVMBuildFCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2829 · prototype

```
LLVMValueRef LLVMBuildFCmp(LLVMBuilderRef,LLVMRealPredicate Op,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912151"></a>

## LLVMBuildPhi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2834 · prototype

```
LLVMValueRef LLVMBuildPhi(LLVMBuilderRef,LLVMTypeRef Ty,const char * Name)
```

Комментарий исходника

```
Miscellaneous instructions
```

<a id="sym-1912152"></a>

## LLVMBuildCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2835 · prototype

```
LLVMValueRef LLVMBuildCall(LLVMBuilderRef,LLVMValueRef Fn,LLVMValueRef * Args,unsigned NumArgs,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912153"></a>

## LLVMBuildSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2838 · prototype

```
LLVMValueRef LLVMBuildSelect(LLVMBuilderRef,LLVMValueRef If,LLVMValueRef Then,LLVMValueRef Else,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912154"></a>

## LLVMBuildVAArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2841 · prototype

```
LLVMValueRef LLVMBuildVAArg(LLVMBuilderRef,LLVMValueRef List,LLVMTypeRef Ty,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912155"></a>

## LLVMBuildExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2843 · prototype

```
LLVMValueRef LLVMBuildExtractElement(LLVMBuilderRef,LLVMValueRef VecVal,LLVMValueRef Index,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912156"></a>

## LLVMBuildInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2845 · prototype

```
LLVMValueRef LLVMBuildInsertElement(LLVMBuilderRef,LLVMValueRef VecVal,LLVMValueRef EltVal,LLVMValueRef Index,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912157"></a>

## LLVMBuildShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2848 · prototype

```
LLVMValueRef LLVMBuildShuffleVector(LLVMBuilderRef,LLVMValueRef V1,LLVMValueRef V2,LLVMValueRef Mask,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912158"></a>

## LLVMBuildExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2851 · prototype

```
LLVMValueRef LLVMBuildExtractValue(LLVMBuilderRef,LLVMValueRef AggVal,unsigned Index,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912159"></a>

## LLVMBuildInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2853 · prototype

```
LLVMValueRef LLVMBuildInsertValue(LLVMBuilderRef,LLVMValueRef AggVal,LLVMValueRef EltVal,unsigned Index,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912160"></a>

## LLVMBuildIsNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2857 · prototype

```
LLVMValueRef LLVMBuildIsNull(LLVMBuilderRef,LLVMValueRef Val,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912161"></a>

## LLVMBuildIsNotNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2859 · prototype

```
LLVMValueRef LLVMBuildIsNotNull(LLVMBuilderRef,LLVMValueRef Val,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912162"></a>

## LLVMBuildPtrDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2861 · prototype

```
LLVMValueRef LLVMBuildPtrDiff(LLVMBuilderRef,LLVMValueRef LHS,LLVMValueRef RHS,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912163"></a>

## LLVMBuildFence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2863 · prototype

```
LLVMValueRef LLVMBuildFence(LLVMBuilderRef B,LLVMAtomicOrdering ordering,LLVMBool singleThread,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912164"></a>

## LLVMBuildAtomicRMW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2865 · prototype

```
LLVMValueRef LLVMBuildAtomicRMW(LLVMBuilderRef B,LLVMAtomicRMWBinOp op,LLVMValueRef PTR,LLVMValueRef Val,LLVMAtomicOrdering ordering,LLVMBool singleThread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912165"></a>

## LLVMCreateModuleProviderForExistingModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2885 · prototype

```
LLVMModuleProviderRef LLVMCreateModuleProviderForExistingModule(LLVMModuleRef M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912166"></a>

## LLVMDisposeModuleProvider

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2890 · prototype

```
void LLVMDisposeModuleProvider(LLVMModuleProviderRef M)
```

Комментарий исходника

```
Destroys the module M.
```

<a id="sym-1912167"></a>

## LLVMCreateMemoryBufferWithContentsOfFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2902 · prototype

```
LLVMBool LLVMCreateMemoryBufferWithContentsOfFile(const char * Path,LLVMMemoryBufferRef * OutMemBuf,char ** OutMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912168"></a>

## LLVMCreateMemoryBufferWithSTDIN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2905 · prototype

```
LLVMBool LLVMCreateMemoryBufferWithSTDIN(LLVMMemoryBufferRef * OutMemBuf,char ** OutMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912169"></a>

## LLVMCreateMemoryBufferWithMemoryRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2907 · prototype

```
LLVMMemoryBufferRef LLVMCreateMemoryBufferWithMemoryRange(const char * InputData,size_t InputDataLength,const char * BufferName,LLVMBool RequiresNullTerminator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912170"></a>

## LLVMCreateMemoryBufferWithMemoryRangeCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2911 · prototype

```
LLVMMemoryBufferRef LLVMCreateMemoryBufferWithMemoryRangeCopy(const char * InputData,size_t InputDataLength,const char * BufferName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912171"></a>

## LLVMGetBufferStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2914 · prototype

```
const char * LLVMGetBufferStart(LLVMMemoryBufferRef MemBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912172"></a>

## LLVMGetBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2915 · prototype

```
size_t LLVMGetBufferSize(LLVMMemoryBufferRef MemBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912173"></a>

## LLVMDisposeMemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2916 · prototype

```
void LLVMDisposeMemoryBuffer(LLVMMemoryBufferRef MemBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912174"></a>

## LLVMGetGlobalPassRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2930 · prototype

```
LLVMPassRegistryRef LLVMGetGlobalPassRegistry(void)
```

Комментарий исходника

```
Return the global pass registry, for use with initialization functions.
@see llvm::PassRegistry::getPassRegistry
```

<a id="sym-1912175"></a>

## LLVMCreatePassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2945 · prototype

```
LLVMPassManagerRef LLVMCreatePassManager(void)
```

Комментарий исходника

```
Constructs a new whole-module pass pipeline. This type of pipeline is
suitable for link-time optimization and whole-module transformations.
@see llvm::PassManager::PassManager
```

<a id="sym-1912176"></a>

## LLVMCreateFunctionPassManagerForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2951 · prototype

```
LLVMPassManagerRef LLVMCreateFunctionPassManagerForModule(LLVMModuleRef M)
```

Комментарий исходника

```
Constructs a new function-by-function pass pipeline over the module
provider. It does not take ownership of the module provider. This type of
pipeline is suitable for code generation and JIT compilation tasks.
@see llvm::FunctionPassManager::FunctionPassManager
```

<a id="sym-1912177"></a>

## LLVMCreateFunctionPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2954 · prototype

```
LLVMPassManagerRef LLVMCreateFunctionPassManager(LLVMModuleProviderRef MP)
```

Комментарий исходника

```
Deprecated: Use LLVMCreateFunctionPassManagerForModule instead.
```

<a id="sym-1912178"></a>

## LLVMRunPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2960 · prototype

```
LLVMBool LLVMRunPassManager(LLVMPassManagerRef PM,LLVMModuleRef M)
```

Комментарий исходника

```
Initializes, executes on the provided module, and finalizes all of the
passes scheduled in the pass manager. Returns 1 if any of the passes
modified the module, 0 otherwise.
@see llvm::PassManager::run(Module&)
```

<a id="sym-1912179"></a>

## LLVMInitializeFunctionPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2965 · prototype

```
LLVMBool LLVMInitializeFunctionPassManager(LLVMPassManagerRef FPM)
```

Комментарий исходника

```
Initializes all of the function passes scheduled in the function pass
manager. Returns 1 if any of the passes modified the module, 0 otherwise.
@see llvm::FunctionPassManager::doInitialization
```

<a id="sym-1912180"></a>

## LLVMRunFunctionPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2971 · prototype

```
LLVMBool LLVMRunFunctionPassManager(LLVMPassManagerRef FPM,LLVMValueRef F)
```

Комментарий исходника

```
Executes all of the function passes scheduled in the function pass manager
on the provided function. Returns 1 if any of the passes modified the
function, false otherwise.
@see llvm::FunctionPassManager::run(Function&)
```

<a id="sym-1912181"></a>

## LLVMFinalizeFunctionPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2976 · prototype

```
LLVMBool LLVMFinalizeFunctionPassManager(LLVMPassManagerRef FPM)
```

Комментарий исходника

```
Finalizes all of the function passes scheduled in in the function pass
manager. Returns 1 if any of the passes modified the module, 0 otherwise.
@see llvm::FunctionPassManager::doFinalization
```

<a id="sym-1912182"></a>

## LLVMDisposePassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2981 · prototype

```
void LLVMDisposePassManager(LLVMPassManagerRef PM)
```

Комментарий исходника

```
Frees the memory of a pass pipeline. For function pipelines, does not free
the module provider.
@see llvm::PassManagerBase::~PassManagerBase.
```

<a id="sym-1912183"></a>

## LLVMStartMultithreaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 2998 · prototype

```
LLVMBool LLVMStartMultithreaded(void)
```

Комментарий исходника

```
Deprecated: Multi-threading can only be enabled/disabled with the compile
time define LLVM_ENABLE_THREADS.  This function always returns
LLVMIsMultithreaded().
```

<a id="sym-1912184"></a>

## LLVMStopMultithreaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 3002 · prototype

```
void LLVMStopMultithreaded(void)
```

Комментарий исходника

```
Deprecated: Multi-threading can only be enabled/disabled with the compile
time define LLVM_ENABLE_THREADS.
```

<a id="sym-1912185"></a>

## LLVMIsMultithreaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Core.h, строка 3006 · prototype

```
LLVMBool LLVMIsMultithreaded(void)
```

Комментарий исходника

```
Check whether LLVM is executing in thread-safe mode or not.
@see llvm::llvm_is_multithreaded
```

<a id="sym-1912186"></a>

## LLVMCreateDisasm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Disassembler.h, строка 181 · prototype

```
LLVMDisasmContextRef LLVMCreateDisasm(const char * TripleName,void * DisInfo,int TagType,LLVMOpInfoCallback GetOpInfo,LLVMSymbolLookupCallback SymbolLookUp)
```

Комментарий исходника

```
Create a disassembler for the TripleName.  Symbolic disassembly is supported
by passing a block of information in the DisInfo parameter and specifying the
TagType and callback functions as described above.  These can all be passed
as NULL.  If successful, this returns a disassembler context.  If not, it
returns NULL. This function is equivalent to calling
LLVMCreateDisasmCPUFeatures() with an empty CPU name and feature set.
```

<a id="sym-1912187"></a>

## LLVMCreateDisasmCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Disassembler.h, строка 193 · prototype

```
LLVMDisasmContextRef LLVMCreateDisasmCPU(const char * Triple,const char * CPU,void * DisInfo,int TagType,LLVMOpInfoCallback GetOpInfo,LLVMSymbolLookupCallback SymbolLookUp)
```

Комментарий исходника

```
Create a disassembler for the TripleName and a specific CPU.  Symbolic
disassembly is supported by passing a block of information in the DisInfo
parameter and specifying the TagType and callback functions as described
above.  These can all be passed * as NULL.  If successful, this returns a
disassembler context.  If not, it returns NULL. This function is equivalent
to calling LLVMCreateDisasmCPUFeatures() with an empty feature set.
```

<a id="sym-1912188"></a>

## LLVMCreateDisasmCPUFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Disassembler.h, строка 206 · prototype

```
LLVMDisasmContextRef LLVMCreateDisasmCPUFeatures(const char * Triple,const char * CPU,const char * Features,void * DisInfo,int TagType,LLVMOpInfoCallback GetOpInfo,LLVMSymbolLookupCallback SymbolLookUp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912189"></a>

## LLVMSetDisasmOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Disassembler.h, строка 215 · prototype

```
int LLVMSetDisasmOptions(LLVMDisasmContextRef DC,uint64_t Options)
```

Комментарий исходника

```
Set the disassembler's options.  Returns 1 if it can set the Options and 0
otherwise.
```

<a id="sym-1912190"></a>

## LLVMDisasmDispose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Disassembler.h, строка 231 · prototype

```
void LLVMDisasmDispose(LLVMDisasmContextRef DC)
```

Комментарий исходника

```
Dispose of a disassembler context.
```

<a id="sym-1912191"></a>

## LLVMDisasmInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Disassembler.h, строка 243 · prototype

```
size_t LLVMDisasmInstruction(LLVMDisasmContextRef DC,uint8_t * Bytes,uint64_t BytesSize,uint64_t PC,char * OutString,size_t OutStringSize)
```

Комментарий исходника

```
Disassemble a single instruction using the disassembler context specified in
the parameter DC.  The bytes of the instruction are specified in the
parameter Bytes, and contains at least BytesSize number of bytes.  The
instruction is at the address specified by the PC parameter.  If a valid
instruction can be disassembled, its string is returned indirectly in
OutString whose size is specified in the parameter OutStringSize.  This
function returns the number of bytes in the instruction or zero if there was
no valid instruction.
```

<a id="sym-1912192"></a>

## LLVMLinkInMCJIT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 37 · prototype

```
void LLVMLinkInMCJIT(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912193"></a>

## LLVMLinkInInterpreter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 38 · prototype

```
void LLVMLinkInInterpreter(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912194"></a>

## LLVMCreateGenericValueOfInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 54 · prototype

```
LLVMGenericValueRef LLVMCreateGenericValueOfInt(LLVMTypeRef Ty,unsigned long long N,LLVMBool IsSigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912195"></a>

## LLVMCreateGenericValueOfPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 58 · prototype

```
LLVMGenericValueRef LLVMCreateGenericValueOfPointer(void * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912196"></a>

## LLVMCreateGenericValueOfFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 60 · prototype

```
LLVMGenericValueRef LLVMCreateGenericValueOfFloat(LLVMTypeRef Ty,double N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912197"></a>

## LLVMGenericValueIntWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 62 · prototype

```
unsigned LLVMGenericValueIntWidth(LLVMGenericValueRef GenValRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912198"></a>

## LLVMGenericValueToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 64 · prototype

```
unsigned long long LLVMGenericValueToInt(LLVMGenericValueRef GenVal,LLVMBool IsSigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912199"></a>

## LLVMGenericValueToPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 67 · prototype

```
void * LLVMGenericValueToPointer(LLVMGenericValueRef GenVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912200"></a>

## LLVMGenericValueToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 69 · prototype

```
double LLVMGenericValueToFloat(LLVMTypeRef TyRef,LLVMGenericValueRef GenVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912201"></a>

## LLVMDisposeGenericValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 71 · prototype

```
void LLVMDisposeGenericValue(LLVMGenericValueRef GenVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912202"></a>

## LLVMCreateExecutionEngineForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 75 · prototype

```
LLVMBool LLVMCreateExecutionEngineForModule(LLVMExecutionEngineRef * OutEE,LLVMModuleRef M,char ** OutError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912203"></a>

## LLVMCreateInterpreterForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 79 · prototype

```
LLVMBool LLVMCreateInterpreterForModule(LLVMExecutionEngineRef * OutInterp,LLVMModuleRef M,char ** OutError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912204"></a>

## LLVMCreateJITCompilerForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 83 · prototype

```
LLVMBool LLVMCreateJITCompilerForModule(LLVMExecutionEngineRef * OutJIT,LLVMModuleRef M,unsigned OptLevel,char ** OutError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912205"></a>

## LLVMInitializeMCJITCompilerOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 88 · prototype

```
void LLVMInitializeMCJITCompilerOptions(struct LLVMMCJITCompilerOptions * Options,size_t SizeOfOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912206"></a>

## LLVMCreateMCJITCompilerForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 108 · prototype

```
LLVMBool LLVMCreateMCJITCompilerForModule(LLVMExecutionEngineRef * OutJIT,LLVMModuleRef M,struct LLVMMCJITCompilerOptions * Options,size_t SizeOfOptions,char ** OutError)
```

Комментарий исходника

```
Create an MCJIT execution engine for a module, with the given options. It is
the responsibility of the caller to ensure that all fields in Options up to
the given SizeOfOptions are initialized. It is correct to pass a smaller
value of SizeOfOptions that omits some fields. The canonical way of using
this is:

LLVMMCJITCompilerOptions options;
LLVMInitializeMCJITCompilerOptions(&options, sizeof(options));
... fill in those options you care about
LLVMCreateMCJITCompilerForModule(&jit, mod, &options, sizeof(options),
                                 &error);

Note that this is also correct, though possibly suboptimal:

LLVMCreateMCJITCompilerForModule(&jit, mod, 0, 0, &error);
```

<a id="sym-1912207"></a>

## LLVMCreateExecutionEngine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 114 · prototype

```
LLVMBool LLVMCreateExecutionEngine(LLVMExecutionEngineRef * OutEE,LLVMModuleProviderRef MP,char ** OutError)
```

Комментарий исходника

```
Deprecated: Use LLVMCreateExecutionEngineForModule instead.
```

<a id="sym-1912208"></a>

## LLVMCreateInterpreter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 119 · prototype

```
LLVMBool LLVMCreateInterpreter(LLVMExecutionEngineRef * OutInterp,LLVMModuleProviderRef MP,char ** OutError)
```

Комментарий исходника

```
Deprecated: Use LLVMCreateInterpreterForModule instead.
```

<a id="sym-1912209"></a>

## LLVMCreateJITCompiler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 124 · prototype

```
LLVMBool LLVMCreateJITCompiler(LLVMExecutionEngineRef * OutJIT,LLVMModuleProviderRef MP,unsigned OptLevel,char ** OutError)
```

Комментарий исходника

```
Deprecated: Use LLVMCreateJITCompilerForModule instead.
```

<a id="sym-1912210"></a>

## LLVMDisposeExecutionEngine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 129 · prototype

```
void LLVMDisposeExecutionEngine(LLVMExecutionEngineRef EE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912211"></a>

## LLVMRunStaticConstructors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 131 · prototype

```
void LLVMRunStaticConstructors(LLVMExecutionEngineRef EE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912212"></a>

## LLVMRunStaticDestructors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 133 · prototype

```
void LLVMRunStaticDestructors(LLVMExecutionEngineRef EE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912213"></a>

## LLVMRunFunctionAsMain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 135 · prototype

```
int LLVMRunFunctionAsMain(LLVMExecutionEngineRef EE,LLVMValueRef F,unsigned ArgC,const char * const * ArgV,const char * const * EnvP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912214"></a>

## LLVMRunFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 139 · prototype

```
LLVMGenericValueRef LLVMRunFunction(LLVMExecutionEngineRef EE,LLVMValueRef F,unsigned NumArgs,LLVMGenericValueRef * Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912215"></a>

## LLVMFreeMachineCodeForFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 143 · prototype

```
void LLVMFreeMachineCodeForFunction(LLVMExecutionEngineRef EE,LLVMValueRef F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912216"></a>

## LLVMAddModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 145 · prototype

```
void LLVMAddModule(LLVMExecutionEngineRef EE,LLVMModuleRef M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912217"></a>

## LLVMAddModuleProvider

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 148 · prototype

```
void LLVMAddModuleProvider(LLVMExecutionEngineRef EE,LLVMModuleProviderRef MP)
```

Комментарий исходника

```
Deprecated: Use LLVMAddModule instead.
```

<a id="sym-1912218"></a>

## LLVMRemoveModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 150 · prototype

```
LLVMBool LLVMRemoveModule(LLVMExecutionEngineRef EE,LLVMModuleRef M,LLVMModuleRef * OutMod,char ** OutError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912219"></a>

## LLVMRemoveModuleProvider

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 154 · prototype

```
LLVMBool LLVMRemoveModuleProvider(LLVMExecutionEngineRef EE,LLVMModuleProviderRef MP,LLVMModuleRef * OutMod,char ** OutError)
```

Комментарий исходника

```
Deprecated: Use LLVMRemoveModule instead.
```

<a id="sym-1912220"></a>

## LLVMFindFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 158 · prototype

```
LLVMBool LLVMFindFunction(LLVMExecutionEngineRef EE,const char * Name,LLVMValueRef * OutFn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912221"></a>

## LLVMRecompileAndRelinkFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 161 · prototype

```
void * LLVMRecompileAndRelinkFunction(LLVMExecutionEngineRef EE,LLVMValueRef Fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912222"></a>

## LLVMGetExecutionEngineTargetData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 164 · prototype

```
LLVMTargetDataRef LLVMGetExecutionEngineTargetData(LLVMExecutionEngineRef EE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912223"></a>

## LLVMGetExecutionEngineTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 166 · prototype

```
LLVMTargetMachineRef LLVMGetExecutionEngineTargetMachine(LLVMExecutionEngineRef EE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912224"></a>

## LLVMAddGlobalMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 168 · prototype

```
void LLVMAddGlobalMapping(LLVMExecutionEngineRef EE,LLVMValueRef Global,void * Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912225"></a>

## LLVMGetPointerToGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 171 · prototype

```
void * LLVMGetPointerToGlobal(LLVMExecutionEngineRef EE,LLVMValueRef Global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912226"></a>

## LLVMGetGlobalValueAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 173 · prototype

```
uint64_t LLVMGetGlobalValueAddress(LLVMExecutionEngineRef EE,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912227"></a>

## LLVMGetFunctionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 175 · prototype

```
uint64_t LLVMGetFunctionAddress(LLVMExecutionEngineRef EE,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912228"></a>

## LLVMCreateSimpleMCJITMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 200 · prototype

```
LLVMMCJITMemoryManagerRef LLVMCreateSimpleMCJITMemoryManager(void * Opaque,LLVMMemoryManagerAllocateCodeSectionCallback AllocateCodeSection,LLVMMemoryManagerAllocateDataSectionCallback AllocateDataSection,LLVMMemoryManagerFinalizeMemoryCallback FinalizeMemory,LLVMMemoryManagerDestroyCallback Destroy)
```

Комментарий исходника

```
Create a simple custom MCJIT memory manager. This memory manager can
intercept allocations in a module-oblivious way. This will return NULL
if any of the passed functions are NULL.

@param Opaque An opaque client object to pass back to the callbacks.
@param AllocateCodeSection Allocate a block of memory for executable code.
@param AllocateDataSection Allocate a block of memory for data.
@param FinalizeMemory Set page permissions and flush cache. Return 0 on
  success, 1 on error.
```

<a id="sym-1912229"></a>

## LLVMDisposeMCJITMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/ExecutionEngine.h, строка 207 · prototype

```
void LLVMDisposeMCJITMemoryManager(LLVMMCJITMemoryManagerRef MM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912230"></a>

## LLVMParseIRInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/IRReader.h, строка 32 · prototype

```
LLVMBool LLVMParseIRInContext(LLVMContextRef ContextRef,LLVMMemoryBufferRef MemBuf,LLVMModuleRef * OutM,char ** OutMessage)
```

Комментарий исходника

```
Read LLVM IR from a memory buffer and convert it into an in-memory Module
object. Returns 0 on success.
Optionally returns a human-readable description of any errors that
occurred during parsing IR. OutMessage must be disposed with
LLVMDisposeMessage.

@see llvm::ParseIR()
```

<a id="sym-1912231"></a>

## LLVMInitializeCore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 34 · prototype

```
void LLVMInitializeCore(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912232"></a>

## LLVMInitializeTransformUtils

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 35 · prototype

```
void LLVMInitializeTransformUtils(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912233"></a>

## LLVMInitializeScalarOpts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 36 · prototype

```
void LLVMInitializeScalarOpts(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912234"></a>

## LLVMInitializeObjCARCOpts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 37 · prototype

```
void LLVMInitializeObjCARCOpts(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912235"></a>

## LLVMInitializeVectorization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 38 · prototype

```
void LLVMInitializeVectorization(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912236"></a>

## LLVMInitializeInstCombine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 39 · prototype

```
void LLVMInitializeInstCombine(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912237"></a>

## LLVMInitializeIPO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 40 · prototype

```
void LLVMInitializeIPO(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912238"></a>

## LLVMInitializeInstrumentation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 41 · prototype

```
void LLVMInitializeInstrumentation(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912239"></a>

## LLVMInitializeAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 42 · prototype

```
void LLVMInitializeAnalysis(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912240"></a>

## LLVMInitializeIPA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 43 · prototype

```
void LLVMInitializeIPA(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912241"></a>

## LLVMInitializeCodeGen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 44 · prototype

```
void LLVMInitializeCodeGen(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912242"></a>

## LLVMInitializeTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Initialization.h, строка 45 · prototype

```
void LLVMInitializeTarget(LLVMPassRegistryRef R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912243"></a>

## llvm_create_optimizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/LinkTimeOptimizer.h, строка 53 · prototype

```
llvm_lto_t llvm_create_optimizer(void)
```

Комментарий исходника

```
This provides C interface to initialize link time optimizer. This allows
linker to use dlopen() interface to dynamically load LinkTimeOptimizer.
extern "C" helps, because dlopen() interface uses name to find the symbol.
```

<a id="sym-1912244"></a>

## llvm_destroy_optimizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/LinkTimeOptimizer.h, строка 54 · prototype

```
void llvm_destroy_optimizer(llvm_lto_t lto)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912245"></a>

## llvm_read_object_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/LinkTimeOptimizer.h, строка 56 · prototype

```
llvm_lto_status_t llvm_read_object_file(llvm_lto_t lto,const char * input_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912246"></a>

## llvm_optimize_modules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/LinkTimeOptimizer.h, строка 58 · prototype

```
llvm_lto_status_t llvm_optimize_modules(llvm_lto_t lto,const char * output_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912247"></a>

## LLVMLinkModules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Linker.h, строка 38 · prototype

```
LLVMBool LLVMLinkModules(LLVMModuleRef Dest,LLVMModuleRef Src,LLVMLinkerMode Unused,char ** OutMessage)
```

Комментарий исходника

```
Links the source module into the destination module, taking ownership
of the source module away from the caller. Optionally returns a
human-readable description of any errors that occurred in linking.
OutMessage must be disposed with LLVMDisposeMessage. The return value
is true if an error occurred, false otherwise.

Note that the linker mode parameter \p Unused is no longer used, and has
no effect.
```

<a id="sym-1912248"></a>

## LLVMCreateObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 43 · prototype

```
LLVMObjectFileRef LLVMCreateObjectFile(LLVMMemoryBufferRef MemBuf)
```

Комментарий исходника

```
ObjectFile creation
```

<a id="sym-1912249"></a>

## LLVMDisposeObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 44 · prototype

```
void LLVMDisposeObjectFile(LLVMObjectFileRef ObjectFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912250"></a>

## LLVMGetSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 47 · prototype

```
LLVMSectionIteratorRef LLVMGetSections(LLVMObjectFileRef ObjectFile)
```

Комментарий исходника

```
ObjectFile Section iterators
```

<a id="sym-1912251"></a>

## LLVMDisposeSectionIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 48 · prototype

```
void LLVMDisposeSectionIterator(LLVMSectionIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912252"></a>

## LLVMIsSectionIteratorAtEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 49 · prototype

```
LLVMBool LLVMIsSectionIteratorAtEnd(LLVMObjectFileRef ObjectFile,LLVMSectionIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912253"></a>

## LLVMMoveToNextSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 51 · prototype

```
void LLVMMoveToNextSection(LLVMSectionIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912254"></a>

## LLVMMoveToContainingSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 52 · prototype

```
void LLVMMoveToContainingSection(LLVMSectionIteratorRef Sect,LLVMSymbolIteratorRef Sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912255"></a>

## LLVMGetSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 56 · prototype

```
LLVMSymbolIteratorRef LLVMGetSymbols(LLVMObjectFileRef ObjectFile)
```

Комментарий исходника

```
ObjectFile Symbol iterators
```

<a id="sym-1912256"></a>

## LLVMDisposeSymbolIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 57 · prototype

```
void LLVMDisposeSymbolIterator(LLVMSymbolIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912257"></a>

## LLVMIsSymbolIteratorAtEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 58 · prototype

```
LLVMBool LLVMIsSymbolIteratorAtEnd(LLVMObjectFileRef ObjectFile,LLVMSymbolIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912258"></a>

## LLVMMoveToNextSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 60 · prototype

```
void LLVMMoveToNextSymbol(LLVMSymbolIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912259"></a>

## LLVMGetSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 63 · prototype

```
const char * LLVMGetSectionName(LLVMSectionIteratorRef SI)
```

Комментарий исходника

```
SectionRef accessors
```

<a id="sym-1912260"></a>

## LLVMGetSectionSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 64 · prototype

```
uint64_t LLVMGetSectionSize(LLVMSectionIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912261"></a>

## LLVMGetSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 65 · prototype

```
const char * LLVMGetSectionContents(LLVMSectionIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912262"></a>

## LLVMGetSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 66 · prototype

```
uint64_t LLVMGetSectionAddress(LLVMSectionIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912263"></a>

## LLVMGetSectionContainsSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 67 · prototype

```
LLVMBool LLVMGetSectionContainsSymbol(LLVMSectionIteratorRef SI,LLVMSymbolIteratorRef Sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912264"></a>

## LLVMGetRelocations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 71 · prototype

```
LLVMRelocationIteratorRef LLVMGetRelocations(LLVMSectionIteratorRef Section)
```

Комментарий исходника

```
Section Relocation iterators
```

<a id="sym-1912265"></a>

## LLVMDisposeRelocationIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 72 · prototype

```
void LLVMDisposeRelocationIterator(LLVMRelocationIteratorRef RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912266"></a>

## LLVMIsRelocationIteratorAtEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 73 · prototype

```
LLVMBool LLVMIsRelocationIteratorAtEnd(LLVMSectionIteratorRef Section,LLVMRelocationIteratorRef RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912267"></a>

## LLVMMoveToNextRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 75 · prototype

```
void LLVMMoveToNextRelocation(LLVMRelocationIteratorRef RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912268"></a>

## LLVMGetSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 79 · prototype

```
const char * LLVMGetSymbolName(LLVMSymbolIteratorRef SI)
```

Комментарий исходника

```
SymbolRef accessors
```

<a id="sym-1912269"></a>

## LLVMGetSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 80 · prototype

```
uint64_t LLVMGetSymbolAddress(LLVMSymbolIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912270"></a>

## LLVMGetSymbolSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 81 · prototype

```
uint64_t LLVMGetSymbolSize(LLVMSymbolIteratorRef SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912271"></a>

## LLVMGetRelocationOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 84 · prototype

```
uint64_t LLVMGetRelocationOffset(LLVMRelocationIteratorRef RI)
```

Комментарий исходника

```
RelocationRef accessors
```

<a id="sym-1912272"></a>

## LLVMGetRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 85 · prototype

```
LLVMSymbolIteratorRef LLVMGetRelocationSymbol(LLVMRelocationIteratorRef RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912273"></a>

## LLVMGetRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 86 · prototype

```
uint64_t LLVMGetRelocationType(LLVMRelocationIteratorRef RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912274"></a>

## LLVMGetRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 89 · prototype

```
const char * LLVMGetRelocationTypeName(LLVMRelocationIteratorRef RI)
```

Комментарий исходника

```
NOTE: Caller takes ownership of returned string of the two
following functions.
```

<a id="sym-1912275"></a>

## LLVMGetRelocationValueString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Object.h, строка 90 · prototype

```
const char * LLVMGetRelocationValueString(LLVMRelocationIteratorRef RI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912276"></a>

## LLVMLoadLibraryPermanently

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Support.h, строка 48 · prototype

```
LLVMBool LLVMLoadLibraryPermanently(const char * Filename)
```

Комментарий исходника

```
This function permanently loads the dynamic library at the given path.
It is safe to call this function multiple times for the same library.

@see sys::DynamicLibrary::LoadLibraryPermanently()
```

<a id="sym-1912277"></a>

## LLVMParseCommandLineOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Support.h, строка 58 · prototype

```
void LLVMParseCommandLineOptions(int argc,const char * const * argv,const char * Overview)
```

Комментарий исходника

```
This function parses the given arguments using the LLVM command line parser.
Note that the only stable thing about this function is its signature; you
cannot rely on any particular set of command line arguments being interpreted
the same way across LLVM versions.

@see llvm::cl::ParseCommandLineOptions()
```

<a id="sym-1912278"></a>

## LLVMSearchForAddressOfSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Support.h, строка 68 · prototype

```
void * LLVMSearchForAddressOfSymbol(const char * symbolName)
```

Комментарий исходника

```
This function will search through all previously loaded dynamic
libraries for the symbol \p symbolName. If it is found, the address of
that symbol is returned. If not, null is returned.

@see sys::DynamicLibrary::SearchForAddressOfSymbol()
```

<a id="sym-1912279"></a>

## LLVMAddSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Support.h, строка 77 · prototype

```
void LLVMAddSymbol(const char * symbolName,void * symbolValue)
```

Комментарий исходника

```
This functions permanently adds the symbol \p symbolName with the
value \p symbolValue.  These symbols are searched before any
libraries.

@see sys::DynamicLibrary::AddSymbol()
```

<a id="sym-1912280"></a>

## LLVMInitializeAllTargetInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 81 · function

```
void LLVMInitializeAllTargetInfos(void)
```

AST · строки 81–85

```
82 Операция — #define LLVM_TARGET(TargetName) LLVMInitialize##TargetName##TargetInfo();
83 Операция — #include "llvm/Config/Targets.def"
84 Операция — #undef LLVM_TARGET /* Explicit undef to make SWIG happier */
```

<a id="sym-1912281"></a>

## LLVMInitializeAllTargets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 90 · function

```
void LLVMInitializeAllTargets(void)
```

AST · строки 90–94

```
91 Операция — #define LLVM_TARGET(TargetName) LLVMInitialize##TargetName##Target();
92 Операция — #include "llvm/Config/Targets.def"
93 Операция — #undef LLVM_TARGET /* Explicit undef to make SWIG happier */
```

<a id="sym-1912282"></a>

## LLVMInitializeAllTargetMCs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 99 · function

```
void LLVMInitializeAllTargetMCs(void)
```

AST · строки 99–103

```
100 Операция — #define LLVM_TARGET(TargetName) LLVMInitialize##TargetName##TargetMC();
101 Операция — #include "llvm/Config/Targets.def"
102 Операция — #undef LLVM_TARGET /* Explicit undef to make SWIG happier */
```

<a id="sym-1912283"></a>

## LLVMInitializeAllAsmPrinters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 108 · function

```
void LLVMInitializeAllAsmPrinters(void)
```

AST · строки 108–112

```
109 Операция — #define LLVM_ASM_PRINTER(TargetName) LLVMInitialize##TargetName##AsmPrinter();
110 Операция — #include "llvm/Config/AsmPrinters.def"
111 Операция — #undef LLVM_ASM_PRINTER /* Explicit undef to make SWIG happier */
```

<a id="sym-1912284"></a>

## LLVMInitializeAllAsmParsers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 117 · function

```
void LLVMInitializeAllAsmParsers(void)
```

AST · строки 117–121

```
118 Операция — #define LLVM_ASM_PARSER(TargetName) LLVMInitialize##TargetName##AsmParser();
119 Операция — #include "llvm/Config/AsmParsers.def"
120 Операция — #undef LLVM_ASM_PARSER /* Explicit undef to make SWIG happier */
```

<a id="sym-1912285"></a>

## LLVMInitializeAllDisassemblers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 126 · function

```
void LLVMInitializeAllDisassemblers(void)
```

AST · строки 126–131

```
127 Операция — #define LLVM_DISASSEMBLER(TargetName) \ LLVMInitialize##TargetName##Disassembler();
129 Операция — #include "llvm/Config/Disassemblers.def"
130 Операция — #undef LLVM_DISASSEMBLER /* Explicit undef to make SWIG happier */
```

<a id="sym-1912286"></a>

## LLVMInitializeNativeTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 136 · function

```
LLVMBool LLVMInitializeNativeTarget(void)
```

AST · строки 136–146

```
138 Ветка препроцессора — #ifdef LLVM_NATIVE_TARGET
139   Вызывает LLVM_NATIVE_TARGETINFO()
140   Вызывает LLVM_NATIVE_TARGET()
141   Вызывает LLVM_NATIVE_TARGETMC()
142   Возвращает 0
143   Ветка препроцессора — #else
144     Возвращает 1
```

<a id="sym-1912287"></a>

## LLVMInitializeNativeAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 151 · function

```
LLVMBool LLVMInitializeNativeAsmParser(void)
```

AST · строки 151–158

```
152 Ветка препроцессора — #ifdef LLVM_NATIVE_ASMPARSER
153   Вызывает LLVM_NATIVE_ASMPARSER()
154   Возвращает 0
155   Ветка препроцессора — #else
156     Возвращает 1
```

<a id="sym-1912288"></a>

## LLVMInitializeNativeAsmPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 163 · function

```
LLVMBool LLVMInitializeNativeAsmPrinter(void)
```

AST · строки 163–170

```
164 Ветка препроцессора — #ifdef LLVM_NATIVE_ASMPRINTER
165   Вызывает LLVM_NATIVE_ASMPRINTER()
166   Возвращает 0
167   Ветка препроцессора — #else
168     Возвращает 1
```

<a id="sym-1912289"></a>

## LLVMInitializeNativeDisassembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 175 · function

```
LLVMBool LLVMInitializeNativeDisassembler(void)
```

AST · строки 175–182

```
176 Ветка препроцессора — #ifdef LLVM_NATIVE_DISASSEMBLER
177   Вызывает LLVM_NATIVE_DISASSEMBLER()
178   Возвращает 0
179   Ветка препроцессора — #else
180     Возвращает 1
```

<a id="sym-1912290"></a>

## LLVMCreateTargetData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 188 · prototype

```
LLVMTargetDataRef LLVMCreateTargetData(const char * StringRep)
```

Комментарий исходника

```
Creates target data from a target layout string.
See the constructor llvm::DataLayout::DataLayout.
```

<a id="sym-1912291"></a>

## LLVMAddTargetData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 193 · prototype

```
void LLVMAddTargetData(LLVMTargetDataRef TD,LLVMPassManagerRef PM)
```

Комментарий исходника

```
Adds target data information to a pass manager. This does not take ownership
of the target data.
See the method llvm::PassManagerBase::add.
```

<a id="sym-1912292"></a>

## LLVMAddTargetLibraryInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 198 · prototype

```
void LLVMAddTargetLibraryInfo(LLVMTargetLibraryInfoRef TLI,LLVMPassManagerRef PM)
```

Комментарий исходника

```
Adds target library information to a pass manager. This does not take
ownership of the target library info.
See the method llvm::PassManagerBase::add.
```

<a id="sym-1912293"></a>

## LLVMCopyStringRepOfTargetData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 204 · prototype

```
char * LLVMCopyStringRepOfTargetData(LLVMTargetDataRef TD)
```

Комментарий исходника

```
Converts target data to a target layout string. The string must be disposed
with LLVMDisposeMessage.
See the constructor llvm::DataLayout::DataLayout.
```

<a id="sym-1912294"></a>

## LLVMByteOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 209 · prototype

```
enum:LLVMByteOrdering LLVMByteOrder(LLVMTargetDataRef TD)
```

Комментарий исходника

```
Returns the byte order of a target, either LLVMBigEndian or
LLVMLittleEndian.
See the method llvm::DataLayout::isLittleEndian.
```

<a id="sym-1912295"></a>

## LLVMPointerSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 213 · prototype

```
unsigned LLVMPointerSize(LLVMTargetDataRef TD)
```

Комментарий исходника

```
Returns the pointer size in bytes for a target.
See the method llvm::DataLayout::getPointerSize.
```

<a id="sym-1912296"></a>

## LLVMPointerSizeForAS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 218 · prototype

```
unsigned LLVMPointerSizeForAS(LLVMTargetDataRef TD,unsigned AS)
```

Комментарий исходника

```
Returns the pointer size in bytes for a target for a specified
address space.
See the method llvm::DataLayout::getPointerSize.
```

<a id="sym-1912297"></a>

## LLVMIntPtrType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 222 · prototype

```
LLVMTypeRef LLVMIntPtrType(LLVMTargetDataRef TD)
```

Комментарий исходника

```
Returns the integer type that is the same size as a pointer on a target.
See the method llvm::DataLayout::getIntPtrType.
```

<a id="sym-1912298"></a>

## LLVMIntPtrTypeForAS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 227 · prototype

```
LLVMTypeRef LLVMIntPtrTypeForAS(LLVMTargetDataRef TD,unsigned AS)
```

Комментарий исходника

```
Returns the integer type that is the same size as a pointer on a target.
This version allows the address space to be specified.
See the method llvm::DataLayout::getIntPtrType.
```

<a id="sym-1912299"></a>

## LLVMIntPtrTypeInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 231 · prototype

```
LLVMTypeRef LLVMIntPtrTypeInContext(LLVMContextRef C,LLVMTargetDataRef TD)
```

Комментарий исходника

```
Returns the integer type that is the same size as a pointer on a target.
See the method llvm::DataLayout::getIntPtrType.
```

<a id="sym-1912300"></a>

## LLVMIntPtrTypeForASInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 236 · prototype

```
LLVMTypeRef LLVMIntPtrTypeForASInContext(LLVMContextRef C,LLVMTargetDataRef TD,unsigned AS)
```

Комментарий исходника

```
Returns the integer type that is the same size as a pointer on a target.
This version allows the address space to be specified.
See the method llvm::DataLayout::getIntPtrType.
```

<a id="sym-1912301"></a>

## LLVMSizeOfTypeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 241 · prototype

```
unsigned long long LLVMSizeOfTypeInBits(LLVMTargetDataRef TD,LLVMTypeRef Ty)
```

Комментарий исходника

```
Computes the size of a type in bytes for a target.
See the method llvm::DataLayout::getTypeSizeInBits.
```

<a id="sym-1912302"></a>

## LLVMStoreSizeOfType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 245 · prototype

```
unsigned long long LLVMStoreSizeOfType(LLVMTargetDataRef TD,LLVMTypeRef Ty)
```

Комментарий исходника

```
Computes the storage size of a type in bytes for a target.
See the method llvm::DataLayout::getTypeStoreSize.
```

<a id="sym-1912303"></a>

## LLVMABISizeOfType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 249 · prototype

```
unsigned long long LLVMABISizeOfType(LLVMTargetDataRef TD,LLVMTypeRef Ty)
```

Комментарий исходника

```
Computes the ABI size of a type in bytes for a target.
See the method llvm::DataLayout::getTypeAllocSize.
```

<a id="sym-1912304"></a>

## LLVMABIAlignmentOfType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 253 · prototype

```
unsigned LLVMABIAlignmentOfType(LLVMTargetDataRef TD,LLVMTypeRef Ty)
```

Комментарий исходника

```
Computes the ABI alignment of a type in bytes for a target.
See the method llvm::DataLayout::getTypeABISize.
```

<a id="sym-1912305"></a>

## LLVMCallFrameAlignmentOfType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 257 · prototype

```
unsigned LLVMCallFrameAlignmentOfType(LLVMTargetDataRef TD,LLVMTypeRef Ty)
```

Комментарий исходника

```
Computes the call frame alignment of a type in bytes for a target.
See the method llvm::DataLayout::getTypeABISize.
```

<a id="sym-1912306"></a>

## LLVMPreferredAlignmentOfType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 261 · prototype

```
unsigned LLVMPreferredAlignmentOfType(LLVMTargetDataRef TD,LLVMTypeRef Ty)
```

Комментарий исходника

```
Computes the preferred alignment of a type in bytes for a target.
See the method llvm::DataLayout::getTypeABISize.
```

<a id="sym-1912307"></a>

## LLVMPreferredAlignmentOfGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 265 · prototype

```
unsigned LLVMPreferredAlignmentOfGlobal(LLVMTargetDataRef TD,LLVMValueRef GlobalVar)
```

Комментарий исходника

```
Computes the preferred alignment of a global variable in bytes for a target.
See the method llvm::DataLayout::getPreferredAlignment.
```

<a id="sym-1912308"></a>

## LLVMElementAtOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 270 · prototype

```
unsigned LLVMElementAtOffset(LLVMTargetDataRef TD,LLVMTypeRef StructTy,unsigned long long Offset)
```

Комментарий исходника

```
Computes the structure element that contains the byte offset for a target.
See the method llvm::StructLayout::getElementContainingOffset.
```

<a id="sym-1912309"></a>

## LLVMOffsetOfElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 275 · prototype

```
unsigned long long LLVMOffsetOfElement(LLVMTargetDataRef TD,LLVMTypeRef StructTy,unsigned Element)
```

Комментарий исходника

```
Computes the byte offset of the indexed struct element for a target.
See the method llvm::StructLayout::getElementContainingOffset.
```

<a id="sym-1912310"></a>

## LLVMDisposeTargetData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Target.h, строка 280 · prototype

```
void LLVMDisposeTargetData(LLVMTargetDataRef TD)
```

Комментарий исходника

```
Deallocates a TargetData.
See the destructor llvm::DataLayout::~DataLayout.
```

<a id="sym-1912311"></a>

## LLVMGetFirstTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 60 · prototype

```
LLVMTargetRef LLVMGetFirstTarget(void)
```

Комментарий исходника

```
Returns the first llvm::Target in the registered targets list.
```

<a id="sym-1912312"></a>

## LLVMGetNextTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 62 · prototype

```
LLVMTargetRef LLVMGetNextTarget(LLVMTargetRef T)
```

Комментарий исходника

```
Returns the next llvm::Target given a previous one (or null if there's none)
```

<a id="sym-1912313"></a>

## LLVMGetTargetFromName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 67 · prototype

```
LLVMTargetRef LLVMGetTargetFromName(const char * Name)
```

Комментарий исходника

```
Finds the target corresponding to the given name and stores it in \p T.
Returns 0 on success.
```

<a id="sym-1912314"></a>

## LLVMGetTargetFromTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 72 · prototype

```
LLVMBool LLVMGetTargetFromTriple(const char * Triple,LLVMTargetRef * T,char ** ErrorMessage)
```

Комментарий исходника

```
Finds the target corresponding to the given triple and stores it in \p T.
Returns 0 on success. Optionally returns any error in ErrorMessage.
Use LLVMDisposeMessage to dispose the message.
```

<a id="sym-1912315"></a>

## LLVMGetTargetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 78 · prototype

```
const char * LLVMGetTargetName(LLVMTargetRef T)
```

Комментарий исходника

```
Returns the name of a target. See llvm::Target::getName
```

<a id="sym-1912316"></a>

## LLVMGetTargetDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 81 · prototype

```
const char * LLVMGetTargetDescription(LLVMTargetRef T)
```

Комментарий исходника

```
Returns the description  of a target. See llvm::Target::getDescription
```

<a id="sym-1912317"></a>

## LLVMTargetHasJIT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 84 · prototype

```
LLVMBool LLVMTargetHasJIT(LLVMTargetRef T)
```

Комментарий исходника

```
Returns if the target has a JIT
```

<a id="sym-1912318"></a>

## LLVMTargetHasTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 87 · prototype

```
LLVMBool LLVMTargetHasTargetMachine(LLVMTargetRef T)
```

Комментарий исходника

```
Returns if the target has a TargetMachine associated
```

<a id="sym-1912319"></a>

## LLVMTargetHasAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 90 · prototype

```
LLVMBool LLVMTargetHasAsmBackend(LLVMTargetRef T)
```

Комментарий исходника

```
Returns if the target as an ASM backend (required for emitting output)
```

<a id="sym-1912320"></a>

## LLVMCreateTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 94 · prototype

```
LLVMTargetMachineRef LLVMCreateTargetMachine(LLVMTargetRef T,const char * Triple,const char * CPU,const char * Features,LLVMCodeGenOptLevel Level,LLVMRelocMode Reloc,LLVMCodeModel CodeModel)
```

Комментарий исходника

```
Creates a new llvm::TargetMachine. See llvm::Target::createTargetMachine
```

<a id="sym-1912321"></a>

## LLVMDisposeTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 100 · prototype

```
void LLVMDisposeTargetMachine(LLVMTargetMachineRef T)
```

Комментарий исходника

```
Dispose the LLVMTargetMachineRef instance generated by
LLVMCreateTargetMachine.
```

<a id="sym-1912322"></a>

## LLVMGetTargetMachineTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 103 · prototype

```
LLVMTargetRef LLVMGetTargetMachineTarget(LLVMTargetMachineRef T)
```

Комментарий исходника

```
Returns the Target used in a TargetMachine
```

<a id="sym-1912323"></a>

## LLVMGetTargetMachineTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 108 · prototype

```
char * LLVMGetTargetMachineTriple(LLVMTargetMachineRef T)
```

Комментарий исходника

```
Returns the triple used creating this target machine. See
llvm::TargetMachine::getTriple. The result needs to be disposed with
LLVMDisposeMessage.
```

<a id="sym-1912324"></a>

## LLVMGetTargetMachineCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 113 · prototype

```
char * LLVMGetTargetMachineCPU(LLVMTargetMachineRef T)
```

Комментарий исходника

```
Returns the cpu used creating this target machine. See
llvm::TargetMachine::getCPU. The result needs to be disposed with
LLVMDisposeMessage.
```

<a id="sym-1912325"></a>

## LLVMGetTargetMachineFeatureString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 118 · prototype

```
char * LLVMGetTargetMachineFeatureString(LLVMTargetMachineRef T)
```

Комментарий исходника

```
Returns the feature string used creating this target machine. See
llvm::TargetMachine::getFeatureString. The result needs to be disposed with
LLVMDisposeMessage.
```

<a id="sym-1912326"></a>

## LLVMGetTargetMachineData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 121 · prototype

```
LLVMTargetDataRef LLVMGetTargetMachineData(LLVMTargetMachineRef T)
```

Комментарий исходника

```
Deprecated: use LLVMGetDataLayout(LLVMModuleRef M) instead.
```

<a id="sym-1912327"></a>

## LLVMSetTargetMachineAsmVerbosity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 124 · prototype

```
void LLVMSetTargetMachineAsmVerbosity(LLVMTargetMachineRef T,LLVMBool VerboseAsm)
```

Комментарий исходника

```
Set the target machine's ASM verbosity.
```

<a id="sym-1912328"></a>

## LLVMTargetMachineEmitToFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 130 · prototype

```
LLVMBool LLVMTargetMachineEmitToFile(LLVMTargetMachineRef T,LLVMModuleRef M,char * Filename,LLVMCodeGenFileType codegen,char ** ErrorMessage)
```

Комментарий исходника

```
Emits an asm or object file for the given module to the filename. This
wraps several c++ only classes (among them a file stream). Returns any
error in ErrorMessage. Use LLVMDisposeMessage to dispose the message.
```

<a id="sym-1912329"></a>

## LLVMTargetMachineEmitToMemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 135 · prototype

```
LLVMBool LLVMTargetMachineEmitToMemoryBuffer(LLVMTargetMachineRef T,LLVMModuleRef M,LLVMCodeGenFileType codegen,char ** ErrorMessage,LLVMMemoryBufferRef * OutMemBuf)
```

Комментарий исходника

```
Compile the LLVM IR stored in \p M and store the result in \p OutMemBuf.
```

<a id="sym-1912330"></a>

## LLVMGetDefaultTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 142 · prototype

```
char * LLVMGetDefaultTargetTriple(void)
```

Комментарий исходника

```
Get a triple for the host machine as a string. The result needs to be
disposed with LLVMDisposeMessage.
```

<a id="sym-1912331"></a>

## LLVMAddAnalysisPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/TargetMachine.h, строка 145 · prototype

```
void LLVMAddAnalysisPasses(LLVMTargetMachineRef T,LLVMPassManagerRef PM)
```

Комментарий исходника

```
Adds the target-specific analysis passes to the pass manager.
```

<a id="sym-1912332"></a>

## LLVMAddArgumentPromotionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 32 · prototype

```
void LLVMAddArgumentPromotionPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createArgumentPromotionPass function.
```

<a id="sym-1912333"></a>

## LLVMAddConstantMergePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 35 · prototype

```
void LLVMAddConstantMergePass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createConstantMergePass function.
```

<a id="sym-1912334"></a>

## LLVMAddDeadArgEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 38 · prototype

```
void LLVMAddDeadArgEliminationPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createDeadArgEliminationPass function.
```

<a id="sym-1912335"></a>

## LLVMAddFunctionAttrsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 41 · prototype

```
void LLVMAddFunctionAttrsPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createFunctionAttrsPass function.
```

<a id="sym-1912336"></a>

## LLVMAddFunctionInliningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 44 · prototype

```
void LLVMAddFunctionInliningPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createFunctionInliningPass function.
```

<a id="sym-1912337"></a>

## LLVMAddAlwaysInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 47 · prototype

```
void LLVMAddAlwaysInlinerPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createAlwaysInlinerPass function.
```

<a id="sym-1912338"></a>

## LLVMAddGlobalDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 50 · prototype

```
void LLVMAddGlobalDCEPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createGlobalDCEPass function.
```

<a id="sym-1912339"></a>

## LLVMAddGlobalOptimizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 53 · prototype

```
void LLVMAddGlobalOptimizerPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createGlobalOptimizerPass function.
```

<a id="sym-1912340"></a>

## LLVMAddIPConstantPropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 56 · prototype

```
void LLVMAddIPConstantPropagationPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createIPConstantPropagationPass function.
```

<a id="sym-1912341"></a>

## LLVMAddPruneEHPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 59 · prototype

```
void LLVMAddPruneEHPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createPruneEHPass function.
```

<a id="sym-1912342"></a>

## LLVMAddIPSCCPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 62 · prototype

```
void LLVMAddIPSCCPPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createIPSCCPPass function.
```

<a id="sym-1912343"></a>

## LLVMAddInternalizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 65 · prototype

```
void LLVMAddInternalizePass(LLVMPassManagerRef,unsigned AllButMain)
```

Комментарий исходника

```
See llvm::createInternalizePass function.
```

<a id="sym-1912344"></a>

## LLVMAddStripDeadPrototypesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 68 · prototype

```
void LLVMAddStripDeadPrototypesPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createStripDeadPrototypesPass function.
```

<a id="sym-1912345"></a>

## LLVMAddStripSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/IPO.h, строка 71 · prototype

```
void LLVMAddStripSymbolsPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createStripSymbolsPass function.
```

<a id="sym-1912346"></a>

## LLVMPassManagerBuilderCreate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 33 · prototype

```
LLVMPassManagerBuilderRef LLVMPassManagerBuilderCreate(void)
```

Комментарий исходника

```
See llvm::PassManagerBuilder.
```

<a id="sym-1912347"></a>

## LLVMPassManagerBuilderDispose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 34 · prototype

```
void LLVMPassManagerBuilderDispose(LLVMPassManagerBuilderRef PMB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912348"></a>

## LLVMPassManagerBuilderSetOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 38 · prototype

```
void LLVMPassManagerBuilderSetOptLevel(LLVMPassManagerBuilderRef PMB,unsigned OptLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912349"></a>

## LLVMPassManagerBuilderSetSizeLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 43 · prototype

```
void LLVMPassManagerBuilderSetSizeLevel(LLVMPassManagerBuilderRef PMB,unsigned SizeLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912350"></a>

## LLVMPassManagerBuilderSetDisableUnitAtATime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 48 · prototype

```
void LLVMPassManagerBuilderSetDisableUnitAtATime(LLVMPassManagerBuilderRef PMB,LLVMBool Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912351"></a>

## LLVMPassManagerBuilderSetDisableUnrollLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 53 · prototype

```
void LLVMPassManagerBuilderSetDisableUnrollLoops(LLVMPassManagerBuilderRef PMB,LLVMBool Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912352"></a>

## LLVMPassManagerBuilderSetDisableSimplifyLibCalls

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 58 · prototype

```
void LLVMPassManagerBuilderSetDisableSimplifyLibCalls(LLVMPassManagerBuilderRef PMB,LLVMBool Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912353"></a>

## LLVMPassManagerBuilderUseInlinerWithThreshold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 63 · prototype

```
void LLVMPassManagerBuilderUseInlinerWithThreshold(LLVMPassManagerBuilderRef PMB,unsigned Threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912354"></a>

## LLVMPassManagerBuilderPopulateFunctionPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 68 · prototype

```
void LLVMPassManagerBuilderPopulateFunctionPassManager(LLVMPassManagerBuilderRef PMB,LLVMPassManagerRef PM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912355"></a>

## LLVMPassManagerBuilderPopulateModulePassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 73 · prototype

```
void LLVMPassManagerBuilderPopulateModulePassManager(LLVMPassManagerBuilderRef PMB,LLVMPassManagerRef PM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912356"></a>

## LLVMPassManagerBuilderPopulateLTOPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/PassManagerBuilder.h, строка 77 · prototype

```
void LLVMPassManagerBuilderPopulateLTOPassManager(LLVMPassManagerBuilderRef PMB,LLVMPassManagerRef PM,LLVMBool Internalize,LLVMBool RunInliner)
```

Комментарий исходника

```
See llvm::PassManagerBuilder::populateLTOPassManager.
```

<a id="sym-1912357"></a>

## LLVMAddAggressiveDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 36 · prototype

```
void LLVMAddAggressiveDCEPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createAggressiveDCEPass function.
```

<a id="sym-1912358"></a>

## LLVMAddBitTrackingDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 39 · prototype

```
void LLVMAddBitTrackingDCEPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createBitTrackingDCEPass function.
```

<a id="sym-1912359"></a>

## LLVMAddAlignmentFromAssumptionsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 42 · prototype

```
void LLVMAddAlignmentFromAssumptionsPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createAlignmentFromAssumptionsPass function.
```

<a id="sym-1912360"></a>

## LLVMAddCFGSimplificationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 45 · prototype

```
void LLVMAddCFGSimplificationPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createCFGSimplificationPass function.
```

<a id="sym-1912361"></a>

## LLVMAddDeadStoreEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 48 · prototype

```
void LLVMAddDeadStoreEliminationPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createDeadStoreEliminationPass function.
```

<a id="sym-1912362"></a>

## LLVMAddScalarizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 51 · prototype

```
void LLVMAddScalarizerPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createScalarizerPass function.
```

<a id="sym-1912363"></a>

## LLVMAddMergedLoadStoreMotionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 54 · prototype

```
void LLVMAddMergedLoadStoreMotionPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createMergedLoadStoreMotionPass function.
```

<a id="sym-1912364"></a>

## LLVMAddGVNPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 57 · prototype

```
void LLVMAddGVNPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createGVNPass function.
```

<a id="sym-1912365"></a>

## LLVMAddIndVarSimplifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 60 · prototype

```
void LLVMAddIndVarSimplifyPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createIndVarSimplifyPass function.
```

<a id="sym-1912366"></a>

## LLVMAddInstructionCombiningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 63 · prototype

```
void LLVMAddInstructionCombiningPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createInstructionCombiningPass function.
```

<a id="sym-1912367"></a>

## LLVMAddJumpThreadingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 66 · prototype

```
void LLVMAddJumpThreadingPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createJumpThreadingPass function.
```

<a id="sym-1912368"></a>

## LLVMAddLICMPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 69 · prototype

```
void LLVMAddLICMPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLICMPass function.
```

<a id="sym-1912369"></a>

## LLVMAddLoopDeletionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 72 · prototype

```
void LLVMAddLoopDeletionPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLoopDeletionPass function.
```

<a id="sym-1912370"></a>

## LLVMAddLoopIdiomPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 75 · prototype

```
void LLVMAddLoopIdiomPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLoopIdiomPass function
```

<a id="sym-1912371"></a>

## LLVMAddLoopRotatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 78 · prototype

```
void LLVMAddLoopRotatePass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLoopRotatePass function.
```

<a id="sym-1912372"></a>

## LLVMAddLoopRerollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 81 · prototype

```
void LLVMAddLoopRerollPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLoopRerollPass function.
```

<a id="sym-1912373"></a>

## LLVMAddLoopUnrollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 84 · prototype

```
void LLVMAddLoopUnrollPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLoopUnrollPass function.
```

<a id="sym-1912374"></a>

## LLVMAddLoopUnswitchPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 87 · prototype

```
void LLVMAddLoopUnswitchPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLoopUnswitchPass function.
```

<a id="sym-1912375"></a>

## LLVMAddMemCpyOptPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 90 · prototype

```
void LLVMAddMemCpyOptPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createMemCpyOptPass function.
```

<a id="sym-1912376"></a>

## LLVMAddPartiallyInlineLibCallsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 93 · prototype

```
void LLVMAddPartiallyInlineLibCallsPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createPartiallyInlineLibCallsPass function.
```

<a id="sym-1912377"></a>

## LLVMAddLowerSwitchPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 96 · prototype

```
void LLVMAddLowerSwitchPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLowerSwitchPass function.
```

<a id="sym-1912378"></a>

## LLVMAddPromoteMemoryToRegisterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 99 · prototype

```
void LLVMAddPromoteMemoryToRegisterPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createPromoteMemoryToRegisterPass function.
```

<a id="sym-1912379"></a>

## LLVMAddReassociatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 102 · prototype

```
void LLVMAddReassociatePass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createReassociatePass function.
```

<a id="sym-1912380"></a>

## LLVMAddSCCPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 105 · prototype

```
void LLVMAddSCCPPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createSCCPPass function.
```

<a id="sym-1912381"></a>

## LLVMAddScalarReplAggregatesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 108 · prototype

```
void LLVMAddScalarReplAggregatesPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createScalarReplAggregatesPass function.
```

<a id="sym-1912382"></a>

## LLVMAddScalarReplAggregatesPassSSA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 111 · prototype

```
void LLVMAddScalarReplAggregatesPassSSA(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createScalarReplAggregatesPass function.
```

<a id="sym-1912383"></a>

## LLVMAddScalarReplAggregatesPassWithThreshold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 114 · prototype

```
void LLVMAddScalarReplAggregatesPassWithThreshold(LLVMPassManagerRef PM,int Threshold)
```

Комментарий исходника

```
See llvm::createScalarReplAggregatesPass function.
```

<a id="sym-1912384"></a>

## LLVMAddSimplifyLibCallsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 118 · prototype

```
void LLVMAddSimplifyLibCallsPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createSimplifyLibCallsPass function.
```

<a id="sym-1912385"></a>

## LLVMAddTailCallEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 121 · prototype

```
void LLVMAddTailCallEliminationPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createTailCallEliminationPass function.
```

<a id="sym-1912386"></a>

## LLVMAddConstantPropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 124 · prototype

```
void LLVMAddConstantPropagationPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createConstantPropagationPass function.
```

<a id="sym-1912387"></a>

## LLVMAddDemoteMemoryToRegisterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 127 · prototype

```
void LLVMAddDemoteMemoryToRegisterPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::demotePromoteMemoryToRegisterPass function.
```

<a id="sym-1912388"></a>

## LLVMAddVerifierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 130 · prototype

```
void LLVMAddVerifierPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createVerifierPass function.
```

<a id="sym-1912389"></a>

## LLVMAddCorrelatedValuePropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 133 · prototype

```
void LLVMAddCorrelatedValuePropagationPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createCorrelatedValuePropagationPass function
```

<a id="sym-1912390"></a>

## LLVMAddEarlyCSEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 136 · prototype

```
void LLVMAddEarlyCSEPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createEarlyCSEPass function
```

<a id="sym-1912391"></a>

## LLVMAddLowerExpectIntrinsicPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 139 · prototype

```
void LLVMAddLowerExpectIntrinsicPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLowerExpectIntrinsicPass function
```

<a id="sym-1912392"></a>

## LLVMAddTypeBasedAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 142 · prototype

```
void LLVMAddTypeBasedAliasAnalysisPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createTypeBasedAliasAnalysisPass function
```

<a id="sym-1912393"></a>

## LLVMAddScopedNoAliasAAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 145 · prototype

```
void LLVMAddScopedNoAliasAAPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createScopedNoAliasAAPass function
```

<a id="sym-1912394"></a>

## LLVMAddBasicAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Scalar.h, строка 148 · prototype

```
void LLVMAddBasicAliasAnalysisPass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createBasicAliasAnalysisPass function
```

<a id="sym-1912395"></a>

## LLVMAddBBVectorizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Vectorize.h, строка 37 · prototype

```
void LLVMAddBBVectorizePass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createBBVectorizePass function.
```

<a id="sym-1912396"></a>

## LLVMAddLoopVectorizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Vectorize.h, строка 40 · prototype

```
void LLVMAddLoopVectorizePass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createLoopVectorizePass function.
```

<a id="sym-1912397"></a>

## LLVMAddSLPVectorizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/Transforms/Vectorize.h, строка 43 · prototype

```
void LLVMAddSLPVectorizePass(LLVMPassManagerRef PM)
```

Комментарий исходника

```
See llvm::createSLPVectorizerPass function.
```

<a id="sym-1912398"></a>

## lto_get_version

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 104 · prototype

```
const char * lto_get_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912399"></a>

## lto_get_error_message

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 113 · prototype

```
const char * lto_get_error_message(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912400"></a>

## lto_module_is_object_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 121 · prototype

```
lto_bool_t lto_module_is_object_file(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912401"></a>

## lto_module_is_object_file_for_target

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 130 · prototype

```
lto_bool_t lto_module_is_object_file_for_target(const char * path,const char * target_triple_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912402"></a>

## lto_module_is_object_file_in_memory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 140 · prototype

```
lto_bool_t lto_module_is_object_file_in_memory(const void * mem,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912403"></a>

## lto_module_is_object_file_in_memory_for_target

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 149 · prototype

```
lto_bool_t lto_module_is_object_file_in_memory_for_target(const void * mem,size_t length,const char * target_triple_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912404"></a>

## lto_module_create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 160 · prototype

```
lto_module_t lto_module_create(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912405"></a>

## lto_module_create_from_memory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 170 · prototype

```
lto_module_t lto_module_create_from_memory(const void * mem,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912406"></a>

## lto_module_create_from_memory_with_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 179 · prototype

```
lto_module_t lto_module_create_from_memory_with_path(const void * mem,size_t length,const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912407"></a>

## lto_module_create_in_local_context

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 194 · prototype

```
lto_module_t lto_module_create_in_local_context(const void * mem,size_t length,const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912408"></a>

## lto_module_create_in_codegen_context

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 208 · prototype

```
lto_module_t lto_module_create_in_codegen_context(const void * mem,size_t length,const char * path,lto_code_gen_t cg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912409"></a>

## lto_module_create_from_fd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 218 · prototype

```
lto_module_t lto_module_create_from_fd(int fd,const char * path,size_t file_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912410"></a>

## lto_module_create_from_fd_at_offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 227 · prototype

```
lto_module_t lto_module_create_from_fd_at_offset(int fd,const char * path,size_t file_size,size_t map_size,off_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912411"></a>

## lto_module_dispose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 237 · prototype

```
void lto_module_dispose(lto_module_t mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912412"></a>

## lto_module_get_target_triple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 245 · prototype

```
const char * lto_module_get_target_triple(lto_module_t mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912413"></a>

## lto_module_set_target_triple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 253 · prototype

```
void lto_module_set_target_triple(lto_module_t mod,const char * triple)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912414"></a>

## lto_module_get_num_symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 262 · prototype

```
unsigned int lto_module_get_num_symbols(lto_module_t mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912415"></a>

## lto_module_get_symbol_name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 271 · prototype

```
const char * lto_module_get_symbol_name(lto_module_t mod,unsigned int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912416"></a>

## lto_module_get_symbol_attribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 280 · prototype

```
lto_symbol_attributes lto_module_get_symbol_attribute(lto_module_t mod,unsigned int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912417"></a>

## lto_module_get_linkeropts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 292 · prototype

```
const char * lto_module_get_linkeropts(lto_module_t mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912418"></a>

## lto_codegen_set_diagnostic_handler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 326 · prototype

```
void lto_codegen_set_diagnostic_handler(lto_code_gen_t,lto_diagnostic_handler_t,void *)
```

Комментарий исходника

```
Set a diagnostic handler and the related context (void *).
This is more general than lto_get_error_message, as the diagnostic handler
can be called at anytime within lto.

\since LTO_API_VERSION=7
```

<a id="sym-1912419"></a>

## lto_codegen_create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 340 · prototype

```
lto_code_gen_t lto_codegen_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912420"></a>

## lto_codegen_create_in_local_context

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 352 · prototype

```
lto_code_gen_t lto_codegen_create_in_local_context(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912421"></a>

## lto_codegen_dispose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 361 · prototype

```
void lto_codegen_dispose(lto_code_gen_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912422"></a>

## lto_codegen_add_module

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 374 · prototype

```
lto_bool_t lto_codegen_add_module(lto_code_gen_t cg,lto_module_t mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912423"></a>

## lto_codegen_set_module

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 385 · prototype

```
void lto_codegen_set_module(lto_code_gen_t cg,lto_module_t mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912424"></a>

## lto_codegen_set_debug_model

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 394 · prototype

```
lto_bool_t lto_codegen_set_debug_model(lto_code_gen_t cg,lto_debug_model)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912425"></a>

## lto_codegen_set_pic_model

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 404 · prototype

```
lto_bool_t lto_codegen_set_pic_model(lto_code_gen_t cg,lto_codegen_model)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912426"></a>

## lto_codegen_set_cpu

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 413 · prototype

```
void lto_codegen_set_cpu(lto_code_gen_t cg,const char * cpu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912427"></a>

## lto_codegen_set_assembler_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 423 · prototype

```
void lto_codegen_set_assembler_path(lto_code_gen_t cg,const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912428"></a>

## lto_codegen_set_assembler_args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 431 · prototype

```
void lto_codegen_set_assembler_args(lto_code_gen_t cg,const char ** args,int nargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912429"></a>

## lto_codegen_add_must_preserve_symbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 442 · prototype

```
void lto_codegen_add_must_preserve_symbol(lto_code_gen_t cg,const char * symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912430"></a>

## lto_codegen_write_merged_modules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 452 · prototype

```
lto_bool_t lto_codegen_write_merged_modules(lto_code_gen_t cg,const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912431"></a>

## lto_codegen_compile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 467 · prototype

```
const void * lto_codegen_compile(lto_code_gen_t cg,size_t * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912432"></a>

## lto_codegen_compile_to_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 479 · prototype

```
lto_bool_t lto_codegen_compile_to_file(lto_code_gen_t cg,const char ** name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912433"></a>

## lto_codegen_optimize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 487 · prototype

```
lto_bool_t lto_codegen_optimize(lto_code_gen_t cg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912434"></a>

## lto_codegen_compile_optimized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 502 · prototype

```
const void * lto_codegen_compile_optimized(lto_code_gen_t cg,size_t * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912435"></a>

## lto_api_version

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 510 · prototype

```
unsigned int lto_api_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912436"></a>

## lto_codegen_debug_options

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 518 · prototype

```
void lto_codegen_debug_options(lto_code_gen_t cg,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912437"></a>

## lto_initialize_disassembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 527 · prototype

```
void lto_initialize_disassembler(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912438"></a>

## lto_codegen_set_should_internalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 536 · prototype

```
void lto_codegen_set_should_internalize(lto_code_gen_t cg,lto_bool_t ShouldInternalize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912439"></a>

## lto_codegen_set_should_embed_uselists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm-c/lto.h, строка 548 · prototype

```
void lto_codegen_set_should_embed_uselists(lto_code_gen_t cg,lto_bool_t ShouldEmbedUselists)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912440"></a>

## llvm::APFloat::semanticsPrecision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 144 · prototype

```
unsigned int llvm::APFloat::semanticsPrecision(const fltSemantics &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912441"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 191 · prototype

```
llvm::APFloat::APFloat(const fltSemantics &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912442"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 192 · prototype

```
llvm::APFloat::APFloat(const fltSemantics &,StringRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912443"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 193 · prototype

```
llvm::APFloat::APFloat(const fltSemantics &,integerPart)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912444"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 194 · prototype

```
llvm::APFloat::APFloat(const fltSemantics &,uninitializedTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912445"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 195 · prototype

```
llvm::APFloat::APFloat(const fltSemantics &,const APInt &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912446"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 196 · prototype

```
llvm::APFloat::APFloat(double d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912447"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 197 · prototype

```
llvm::APFloat::APFloat(float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912448"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 198 · prototype

```
llvm::APFloat::APFloat(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912449"></a>

## llvm::APFloat::APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 199 · prototype

```
llvm::APFloat::APFloat(APFloat &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912450"></a>

## llvm::APFloat::~APFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 200 · prototype

```
llvm::APFloat::~APFloat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912451"></a>

## llvm::APFloat::needsCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 205 · function

```
bool llvm::APFloat::needsCleanup() const
```

AST · строки 205–205

```
205 Возвращает partCount() > 1
```

<a id="sym-1912452"></a>

## llvm::APFloat::getZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 213 · function

```
APFloat llvm::APFloat::getZero(const fltSemantics & Sem,bool Negative=false)
```

AST · строки 213–217

```
214 Объявляет — APFloat Val(Sem, uninitialized);
215 Вызывает Val.makeZero(Negative)
216 Возвращает Val
```

<a id="sym-1912453"></a>

## llvm::APFloat::getInf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 222 · function

```
APFloat llvm::APFloat::getInf(const fltSemantics & Sem,bool Negative=false)
```

AST · строки 222–226

```
223 Объявляет — APFloat Val(Sem, uninitialized);
224 Вызывает Val.makeInf(Negative)
225 Возвращает Val
```

<a id="sym-1912454"></a>

## llvm::APFloat::getNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 233 · function

```
APFloat llvm::APFloat::getNaN(const fltSemantics & Sem,bool Negative=false,unsigned type=0)
```

AST · строки 233–241

```
235 Если (type)
236   Объявляет — APInt fill(64, type);
237   Возвращает getQNaN(Sem, Negative, &fill)
238 Иначе
239   Возвращает getQNaN(Sem, Negative, nullptr)
```

<a id="sym-1912455"></a>

## llvm::APFloat::getQNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 244 · function

```
APFloat llvm::APFloat::getQNaN(const fltSemantics & Sem,bool Negative=false,const APInt * payload=nullptr)
```

Возвращает результат makeNaN с аргументами Sem, false, Negative, payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает makeNaN(Sem, false, Negative, payload)
```

<a id="sym-1912456"></a>

## llvm::APFloat::getSNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 250 · function

```
APFloat llvm::APFloat::getSNaN(const fltSemantics & Sem,bool Negative=false,const APInt * payload=nullptr)
```

Возвращает результат makeNaN с аргументами Sem, true, Negative, payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает makeNaN(Sem, true, Negative, payload)
```

<a id="sym-1912457"></a>

## llvm::APFloat::getLargest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 258 · prototype

```
APFloat llvm::APFloat::getLargest(const fltSemantics & Sem,bool Negative=false)
```

Комментарий исходника

```
Returns the largest finite number in the given semantics.

\param Negative - True iff the number should be negative
```

<a id="sym-1912458"></a>

## llvm::APFloat::getSmallest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 264 · prototype

```
APFloat llvm::APFloat::getSmallest(const fltSemantics & Sem,bool Negative=false)
```

Комментарий исходника

```
Returns the smallest (by magnitude) finite number in the given semantics.
Might be denormalized, which implies a relative loss of precision.

\param Negative - True iff the number should be negative
```

<a id="sym-1912459"></a>

## llvm::APFloat::getSmallestNormalized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 270 · prototype

```
APFloat llvm::APFloat::getSmallestNormalized(const fltSemantics & Sem,bool Negative=false)
```

Комментарий исходника

```
Returns the smallest (by magnitude) normalized finite number in the given
semantics.

\param Negative - True iff the number should be negative
```

<a id="sym-1912460"></a>

## llvm::APFloat::getAllOnesValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 277 · prototype

```
APFloat llvm::APFloat::getAllOnesValue(unsigned BitWidth,bool isIEEE=false)
```

Комментарий исходника

```
Returns a float which is bitcasted from an all one value int.

\param BitWidth - Select float type
\param isIEEE   - If 128 bit number, select between PPC and IEEE
```

<a id="sym-1912461"></a>

## llvm::APFloat::getSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 281 · prototype

```
unsigned llvm::APFloat::getSizeInBits(const fltSemantics & Sem)
```

Комментарий исходника

```
Returns the size of the floating point number (in bits) in the given
semantics.
```

<a id="sym-1912462"></a>

## llvm::APFloat::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 287 · prototype

```
void llvm::APFloat::Profile(FoldingSetNodeID & NID) const
```

Комментарий исходника

```
Used to insert APFloat objects, or objects that contain APFloat objects,
into FoldingSets.
```

<a id="sym-1912463"></a>

## llvm::APFloat::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 292 · prototype

```
opStatus llvm::APFloat::add(const APFloat &,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912464"></a>

## llvm::APFloat::subtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 293 · prototype

```
opStatus llvm::APFloat::subtract(const APFloat &,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912465"></a>

## llvm::APFloat::multiply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 294 · prototype

```
opStatus llvm::APFloat::multiply(const APFloat &,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912466"></a>

## llvm::APFloat::divide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 295 · prototype

```
opStatus llvm::APFloat::divide(const APFloat &,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912467"></a>

## llvm::APFloat::remainder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 297 · prototype

```
opStatus llvm::APFloat::remainder(const APFloat &)
```

Комментарий исходника

```
IEEE remainder.
```

<a id="sym-1912468"></a>

## llvm::APFloat::mod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 299 · prototype

```
opStatus llvm::APFloat::mod(const APFloat &,roundingMode)
```

Комментарий исходника

```
C fmod, or llvm frem.
```

<a id="sym-1912469"></a>

## llvm::APFloat::fusedMultiplyAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 300 · prototype

```
opStatus llvm::APFloat::fusedMultiplyAdd(const APFloat &,const APFloat &,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912470"></a>

## llvm::APFloat::roundToIntegral

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 301 · prototype

```
opStatus llvm::APFloat::roundToIntegral(roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912471"></a>

## llvm::APFloat::next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 303 · prototype

```
opStatus llvm::APFloat::next(bool nextDown)
```

Комментарий исходника

```
IEEE-754R 5.3.1: nextUp/nextDown.
```

<a id="sym-1912472"></a>

## llvm::APFloat::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 307 · function

```
APFloat llvm::APFloat::operator +(const APFloat & RHS) const
```

AST · строки 307–311

```
308 Объявляет — APFloat Result = *this;
309 Вызывает Result.add(RHS, rmNearestTiesToEven)
310 Возвращает Result
```

<a id="sym-1912473"></a>

## llvm::APFloat::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 315 · function

```
APFloat llvm::APFloat::operator -(const APFloat & RHS) const
```

AST · строки 315–319

```
316 Объявляет — APFloat Result = *this;
317 Вызывает Result.subtract(RHS, rmNearestTiesToEven)
318 Возвращает Result
```

<a id="sym-1912474"></a>

## llvm::APFloat::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 323 · function

```
APFloat llvm::APFloat::operator *(const APFloat & RHS) const
```

AST · строки 323–327

```
324 Объявляет — APFloat Result = *this;
325 Вызывает Result.multiply(RHS, rmNearestTiesToEven)
326 Возвращает Result
```

<a id="sym-1912475"></a>

## llvm::APFloat::operator /

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 331 · function

```
APFloat llvm::APFloat::operator /(const APFloat & RHS) const
```

AST · строки 331–335

```
332 Объявляет — APFloat Result = *this;
333 Вызывает Result.divide(RHS, rmNearestTiesToEven)
334 Возвращает Result
```

<a id="sym-1912476"></a>

## llvm::APFloat::changeSign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 342 · prototype

```
void llvm::APFloat::changeSign()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912477"></a>

## llvm::APFloat::clearSign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 343 · prototype

```
void llvm::APFloat::clearSign()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912478"></a>

## llvm::APFloat::copySign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 344 · prototype

```
void llvm::APFloat::copySign(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912479"></a>

## llvm::APFloat::copySign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 348 · function

```
APFloat llvm::APFloat::copySign(APFloat Value,const APFloat & Sign)
```

AST · строки 348–351

```
349 Вызывает Value.copySign(Sign)
350 Возвращает Value
```

<a id="sym-1912480"></a>

## llvm::APFloat::convert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 358 · prototype

```
opStatus llvm::APFloat::convert(const fltSemantics &,roundingMode,bool *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912481"></a>

## llvm::APFloat::convertToInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 359 · prototype

```
opStatus llvm::APFloat::convertToInteger(integerPart *,unsigned int,bool,roundingMode,bool *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912482"></a>

## llvm::APFloat::convertToInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 361 · prototype

```
opStatus llvm::APFloat::convertToInteger(APSInt &,roundingMode,bool *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912483"></a>

## llvm::APFloat::convertFromAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 362 · prototype

```
opStatus llvm::APFloat::convertFromAPInt(const APInt &,bool,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912484"></a>

## llvm::APFloat::convertFromSignExtendedInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 363 · prototype

```
opStatus llvm::APFloat::convertFromSignExtendedInteger(const integerPart *,unsigned int,bool,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912485"></a>

## llvm::APFloat::convertFromZeroExtendedInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 365 · prototype

```
opStatus llvm::APFloat::convertFromZeroExtendedInteger(const integerPart *,unsigned int,bool,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912486"></a>

## llvm::APFloat::convertFromString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 367 · prototype

```
opStatus llvm::APFloat::convertFromString(StringRef,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912487"></a>

## llvm::APFloat::bitcastToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 368 · prototype

```
APInt llvm::APFloat::bitcastToAPInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912488"></a>

## llvm::APFloat::convertToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 369 · prototype

```
double llvm::APFloat::convertToDouble() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912489"></a>

## llvm::APFloat::convertToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 370 · prototype

```
float llvm::APFloat::convertToFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912490"></a>

## llvm::APFloat::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 377 · prototype

```
bool llvm::APFloat::operator ==(const APFloat &) const
```

Явное объявление · строки 377–377

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1912491"></a>

## llvm::APFloat::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 381 · prototype

```
cmpResult llvm::APFloat::compare(const APFloat &) const
```

Комментарий исходника

```
IEEE comparison with another floating point number (NaNs compare
unordered, 0==-0).
```

<a id="sym-1912492"></a>

## llvm::APFloat::bitwiseIsEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 384 · prototype

```
bool llvm::APFloat::bitwiseIsEqual(const APFloat &) const
```

Комментарий исходника

```
Bitwise comparison for equality (QNaNs compare equal, 0!=-0).
```

<a id="sym-1912493"></a>

## llvm::APFloat::isNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 401 · function

```
bool llvm::APFloat::isNegative() const
```

AST · строки 401–401

```
401 Возвращает sign
```

<a id="sym-1912494"></a>

## llvm::APFloat::isNormal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 407 · function

```
bool llvm::APFloat::isNormal() const
```

AST · строки 407–407

```
407 Возвращает !isDenormal() && isFiniteNonZero()
```

<a id="sym-1912495"></a>

## llvm::APFloat::isFinite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 413 · function

```
bool llvm::APFloat::isFinite() const
```

AST · строки 413–413

```
413 Возвращает !isNaN() && !isInfinity()
```

<a id="sym-1912496"></a>

## llvm::APFloat::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 416 · function

```
bool llvm::APFloat::isZero() const
```

Результат определяет оператор == для левого операнда category и правого операнда fcZero.

AST · строки 416–416

```
416 Возвращает category == fcZero
```

<a id="sym-1912497"></a>

## llvm::APFloat::isDenormal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 420 · prototype

```
bool llvm::APFloat::isDenormal() const
```

Комментарий исходника

```
IEEE-754R isSubnormal(): Returns true if and only if the float is a
denormal.
```

<a id="sym-1912498"></a>

## llvm::APFloat::isInfinity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 423 · function

```
bool llvm::APFloat::isInfinity() const
```

Результат определяет оператор == для левого операнда category и правого операнда fcInfinity.

AST · строки 423–423

```
423 Возвращает category == fcInfinity
```

<a id="sym-1912499"></a>

## llvm::APFloat::isNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 426 · function

```
bool llvm::APFloat::isNaN() const
```

Результат определяет оператор == для левого операнда category и правого операнда fcNaN.

AST · строки 426–426

```
426 Возвращает category == fcNaN
```

<a id="sym-1912500"></a>

## llvm::APFloat::isSignaling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 429 · prototype

```
bool llvm::APFloat::isSignaling() const
```

Комментарий исходника

```
Returns true if and only if the float is a signaling NaN.
```

<a id="sym-1912501"></a>

## llvm::APFloat::getCategory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 436 · function

```
fltCategory llvm::APFloat::getCategory() const
```

AST · строки 436–436

```
436 Возвращает category
```

<a id="sym-1912502"></a>

## llvm::APFloat::getSemantics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 437 · function

```
const fltSemantics & llvm::APFloat::getSemantics() const
```

Границы Ctags · строки 437–437

```
437 Возвращает *semantics
```

<a id="sym-1912503"></a>

## llvm::APFloat::isNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 438 · function

```
bool llvm::APFloat::isNonZero() const
```

Результат определяет оператор != для левого операнда category и правого операнда fcZero.

AST · строки 438–438

```
438 Возвращает category != fcZero
```

<a id="sym-1912504"></a>

## llvm::APFloat::isFiniteNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 439 · function

```
bool llvm::APFloat::isFiniteNonZero() const
```

AST · строки 439–439

```
439 Возвращает isFinite() && !isZero()
```

<a id="sym-1912505"></a>

## llvm::APFloat::isPosZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 440 · function

```
bool llvm::APFloat::isPosZero() const
```

AST · строки 440–440

```
440 Возвращает isZero() && !isNegative()
```

<a id="sym-1912506"></a>

## llvm::APFloat::isNegZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 441 · function

```
bool llvm::APFloat::isNegZero() const
```

AST · строки 441–441

```
441 Возвращает isZero() && isNegative()
```

<a id="sym-1912507"></a>

## llvm::APFloat::isSmallest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 445 · prototype

```
bool llvm::APFloat::isSmallest() const
```

Комментарий исходника

```
Returns true if and only if the number has the smallest possible non-zero
magnitude in the current semantics.
```

<a id="sym-1912508"></a>

## llvm::APFloat::isLargest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 449 · prototype

```
bool llvm::APFloat::isLargest() const
```

Комментарий исходника

```
Returns true if and only if the number has the largest possible finite
magnitude in the current semantics.
```

<a id="sym-1912509"></a>

## llvm::APFloat::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 453 · prototype

```
APFloat & llvm::APFloat::operator =(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912510"></a>

## llvm::APFloat::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 454 · prototype

```
APFloat & llvm::APFloat::operator =(APFloat &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912511"></a>

## llvm::APFloat::toString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 487 · prototype

```
void llvm::APFloat::toString(SmallVectorImpl<char> & Str,unsigned FormatPrecision=0,unsigned FormatMaxPadding=3) const
```

Комментарий исходника

```
Converts this value into a decimal string.

\param FormatPrecision The maximum number of digits of
precision to output.  If there are fewer digits available,
zero padding will not be used unless the value is
integral and small enough to be expressed in
FormatPrecision digits.  0 means to use the natural
precision of the number.
\param FormatMaxPadding The maximum number of zeros to
consider inserting before falling back to scientific
notation.  0 means to always use scientific notation.

Number       Precision    MaxPadding      Result
------       ---------    ----------      ------
1.01E+4              5             2       10100
1.01E+4              4             2       1.01E+4
1.01E+4              5             1       1.01E+4
1.01E-2              5             2       0.0101
1.01E-2              4             2       0.0101
1.01E-2              4             1       1.01E-2
```

<a id="sym-1912512"></a>

## llvm::APFloat::getExactInverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 492 · prototype

```
bool llvm::APFloat::getExactInverse(APFloat * inv) const
```

Комментарий исходника

```
If this value has an exact multiplicative inverse, store it in inv and
return true.
```

<a id="sym-1912513"></a>

## llvm::ilogb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 510 · function

```
int llvm::ilogb(const APFloat & Arg)
```

AST · строки 510–519

```
511 Если (Arg.isNaN())
512   Возвращает IEK_NaN
513 Если (Arg.isZero())
514   Возвращает IEK_Zero
515 Если (Arg.isInfinity())
516   Возвращает IEK_Inf
518 Возвращает Arg.exponent
```

<a id="sym-1912514"></a>

## llvm::APFloat::significandParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 529 · prototype

```
integerPart * llvm::APFloat::significandParts()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912515"></a>

## llvm::APFloat::significandParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 530 · prototype

```
const integerPart * llvm::APFloat::significandParts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912516"></a>

## llvm::APFloat::partCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 531 · prototype

```
unsigned int llvm::APFloat::partCount() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 205](symbols-1913.md#sym-1912451)

<a id="sym-1912517"></a>

## llvm::APFloat::addSignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 538 · prototype

```
integerPart llvm::APFloat::addSignificand(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912518"></a>

## llvm::APFloat::subtractSignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 539 · prototype

```
integerPart llvm::APFloat::subtractSignificand(const APFloat &,integerPart)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912519"></a>

## llvm::APFloat::addOrSubtractSignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 540 · prototype

```
lostFraction llvm::APFloat::addOrSubtractSignificand(const APFloat &,bool subtract)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912520"></a>

## llvm::APFloat::multiplySignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 541 · prototype

```
lostFraction llvm::APFloat::multiplySignificand(const APFloat &,const APFloat *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912521"></a>

## llvm::APFloat::divideSignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 542 · prototype

```
lostFraction llvm::APFloat::divideSignificand(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912522"></a>

## llvm::APFloat::incrementSignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 543 · prototype

```
void llvm::APFloat::incrementSignificand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912523"></a>

## llvm::APFloat::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 544 · prototype

```
void llvm::APFloat::initialize(const fltSemantics *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912524"></a>

## llvm::APFloat::shiftSignificandLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 545 · prototype

```
void llvm::APFloat::shiftSignificandLeft(unsigned int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912525"></a>

## llvm::APFloat::shiftSignificandRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 546 · prototype

```
lostFraction llvm::APFloat::shiftSignificandRight(unsigned int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912526"></a>

## llvm::APFloat::significandLSB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 547 · prototype

```
unsigned int llvm::APFloat::significandLSB() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912527"></a>

## llvm::APFloat::significandMSB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 548 · prototype

```
unsigned int llvm::APFloat::significandMSB() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912528"></a>

## llvm::APFloat::zeroSignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 549 · prototype

```
void llvm::APFloat::zeroSignificand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912529"></a>

## llvm::APFloat::isSignificandAllOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 551 · prototype

```
bool llvm::APFloat::isSignificandAllOnes() const
```

Комментарий исходника

```
Return true if the significand excluding the integral bit is all ones.
```

<a id="sym-1912530"></a>

## llvm::APFloat::isSignificandAllZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 553 · prototype

```
bool llvm::APFloat::isSignificandAllZeros() const
```

Комментарий исходника

```
Return true if the significand excluding the integral bit is all zeros.
```

<a id="sym-1912531"></a>

## llvm::APFloat::addOrSubtractSpecials

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 560 · prototype

```
opStatus llvm::APFloat::addOrSubtractSpecials(const APFloat &,bool subtract)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912532"></a>

## llvm::APFloat::divideSpecials

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 561 · prototype

```
opStatus llvm::APFloat::divideSpecials(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912533"></a>

## llvm::APFloat::multiplySpecials

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 562 · prototype

```
opStatus llvm::APFloat::multiplySpecials(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912534"></a>

## llvm::APFloat::modSpecials

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 563 · prototype

```
opStatus llvm::APFloat::modSpecials(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912535"></a>

## llvm::APFloat::makeLargest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 570 · prototype

```
void llvm::APFloat::makeLargest(bool Neg=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912536"></a>

## llvm::APFloat::makeSmallest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 571 · prototype

```
void llvm::APFloat::makeSmallest(bool Neg=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912537"></a>

## llvm::APFloat::makeNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 572 · prototype

```
void llvm::APFloat::makeNaN(bool SNaN=false,bool Neg=false,const APInt * fill=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 246](symbols-1913.md#sym-1912455) · [строка 252](symbols-1913.md#sym-1912456)

<a id="sym-1912538"></a>

## llvm::APFloat::makeNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 574 · prototype

```
APFloat llvm::APFloat::makeNaN(const fltSemantics & Sem,bool SNaN,bool Negative,const APInt * fill)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 246](symbols-1913.md#sym-1912455) · [строка 252](symbols-1913.md#sym-1912456)

<a id="sym-1912539"></a>

## llvm::APFloat::makeInf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 576 · prototype

```
void llvm::APFloat::makeInf(bool Neg=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912540"></a>

## llvm::APFloat::makeZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 577 · prototype

```
void llvm::APFloat::makeZero(bool Neg=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912541"></a>

## llvm::APFloat::convertFromStringSpecials

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 584 · prototype

```
bool llvm::APFloat::convertFromStringSpecials(StringRef str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912542"></a>

## llvm::APFloat::normalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 585 · prototype

```
opStatus llvm::APFloat::normalize(roundingMode,lostFraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912543"></a>

## llvm::APFloat::addOrSubtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 586 · prototype

```
opStatus llvm::APFloat::addOrSubtract(const APFloat &,roundingMode,bool subtract)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912544"></a>

## llvm::APFloat::compareAbsoluteValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 587 · prototype

```
cmpResult llvm::APFloat::compareAbsoluteValue(const APFloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912545"></a>

## llvm::APFloat::handleOverflow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 588 · prototype

```
opStatus llvm::APFloat::handleOverflow(roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912546"></a>

## llvm::APFloat::roundAwayFromZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 589 · prototype

```
bool llvm::APFloat::roundAwayFromZero(roundingMode,lostFraction,unsigned int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912547"></a>

## llvm::APFloat::convertToSignExtendedInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 590 · prototype

```
opStatus llvm::APFloat::convertToSignExtendedInteger(integerPart *,unsigned int,bool,roundingMode,bool *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912548"></a>

## llvm::APFloat::convertFromUnsignedParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 592 · prototype

```
opStatus llvm::APFloat::convertFromUnsignedParts(const integerPart *,unsigned int,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912549"></a>

## llvm::APFloat::convertFromHexadecimalString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 594 · prototype

```
opStatus llvm::APFloat::convertFromHexadecimalString(StringRef,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912550"></a>

## llvm::APFloat::convertFromDecimalString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 595 · prototype

```
opStatus llvm::APFloat::convertFromDecimalString(StringRef,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912551"></a>

## llvm::APFloat::roundSignificandWithExponent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 604 · prototype

```
opStatus llvm::APFloat::roundSignificandWithExponent(const integerPart *,unsigned int,int,roundingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912552"></a>

## llvm::APFloat::convertHalfAPFloatToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 609 · prototype

```
APInt llvm::APFloat::convertHalfAPFloatToAPInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912553"></a>

## llvm::APFloat::convertFloatAPFloatToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 610 · prototype

```
APInt llvm::APFloat::convertFloatAPFloatToAPInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912554"></a>

## llvm::APFloat::convertDoubleAPFloatToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 611 · prototype

```
APInt llvm::APFloat::convertDoubleAPFloatToAPInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912555"></a>

## llvm::APFloat::convertQuadrupleAPFloatToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 612 · prototype

```
APInt llvm::APFloat::convertQuadrupleAPFloatToAPInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912556"></a>

## llvm::APFloat::convertF80LongDoubleAPFloatToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 613 · prototype

```
APInt llvm::APFloat::convertF80LongDoubleAPFloatToAPInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912557"></a>

## llvm::APFloat::convertPPCDoubleDoubleAPFloatToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 614 · prototype

```
APInt llvm::APFloat::convertPPCDoubleDoubleAPFloatToAPInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912558"></a>

## llvm::APFloat::initFromAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 615 · prototype

```
void llvm::APFloat::initFromAPInt(const fltSemantics * Sem,const APInt & api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912559"></a>

## llvm::APFloat::initFromHalfAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 616 · prototype

```
void llvm::APFloat::initFromHalfAPInt(const APInt & api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912560"></a>

## llvm::APFloat::initFromFloatAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 617 · prototype

```
void llvm::APFloat::initFromFloatAPInt(const APInt & api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912561"></a>

## llvm::APFloat::initFromDoubleAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 618 · prototype

```
void llvm::APFloat::initFromDoubleAPInt(const APInt & api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912562"></a>

## llvm::APFloat::initFromQuadrupleAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 619 · prototype

```
void llvm::APFloat::initFromQuadrupleAPInt(const APInt & api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912563"></a>

## llvm::APFloat::initFromF80LongDoubleAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 620 · prototype

```
void llvm::APFloat::initFromF80LongDoubleAPInt(const APInt & api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912564"></a>

## llvm::APFloat::initFromPPCDoubleDoubleAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 621 · prototype

```
void llvm::APFloat::initFromPPCDoubleDoubleAPInt(const APInt & api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912565"></a>

## llvm::APFloat::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 623 · prototype

```
void llvm::APFloat::assign(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912566"></a>

## llvm::APFloat::copySignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 624 · prototype

```
void llvm::APFloat::copySignificand(const APFloat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912567"></a>

## llvm::APFloat::freeSignificand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 625 · prototype

```
void llvm::APFloat::freeSignificand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912568"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 655 · prototype

```
hash_code llvm::hash_value(const APFloat & Arg)
```

Комментарий исходника

```
See friend declarations above.

These additional declarations are required in order to compile LLVM with IBM
xlC compiler.
```

<a id="sym-1912569"></a>

## llvm::scalbn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 656 · prototype

```
APFloat llvm::scalbn(APFloat X,int Exp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912570"></a>

## llvm::abs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 659 · function

```
APFloat llvm::abs(APFloat X)
```

AST · строки 659–662

```
660 Вызывает X.clearSign()
661 Возвращает X
```

<a id="sym-1912571"></a>

## llvm::minnum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 667 · function

```
LLVM_READONLY APFloat llvm::minnum(const APFloat & A,const APFloat & B)
```

AST · строки 667–673

```
668 Если (A.isNaN())
669   Возвращает B
670 Если (B.isNaN())
671   Возвращает A
672 Возвращает (B.compare(A) == APFloat::cmpLessThan) ? B : A
```

<a id="sym-1912572"></a>

## llvm::maxnum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APFloat.h, строка 678 · function

```
LLVM_READONLY APFloat llvm::maxnum(const APFloat & A,const APFloat & B)
```

AST · строки 678–684

```
679 Если (A.isNaN())
680   Возвращает B
681 Если (B.isNaN())
682   Возвращает A
683 Возвращает (A.compare(B) == APFloat::cmpLessThan) ? B : A
```

<a id="sym-1912573"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 99 · function

```
llvm::APInt::APInt(uint64_t * val,unsigned bits)
```

AST · строки 99–99

```
99 Инициализирует — : BitWidth(bits), pVal(val)
99 Пустое тело функции.
```

<a id="sym-1912574"></a>

## llvm::APInt::isSingleWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 104 · function

```
bool llvm::APInt::isSingleWord() const
```

Результат определяет оператор <= для левого операнда BitWidth и правого операнда APINT_BITS_PER_WORD.

AST · строки 104–104

```
104 Возвращает BitWidth <= APINT_BITS_PER_WORD
```

<a id="sym-1912575"></a>

## llvm::APInt::whichWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 109 · function

```
unsigned llvm::APInt::whichWord(unsigned bitPosition)
```

AST · строки 109–111

```
110 Возвращает bitPosition / APINT_BITS_PER_WORD
```

<a id="sym-1912576"></a>

## llvm::APInt::whichBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 117 · function

```
unsigned llvm::APInt::whichBit(unsigned bitPosition)
```

AST · строки 117–119

```
118 Возвращает bitPosition % APINT_BITS_PER_WORD
```

<a id="sym-1912577"></a>

## llvm::APInt::maskBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 127 · function

```
uint64_t llvm::APInt::maskBit(unsigned bitPosition)
```

AST · строки 127–129

```
128 Возвращает 1ULL << whichBit(bitPosition)
```

<a id="sym-1912578"></a>

## llvm::APInt::clearUnusedBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 137 · function

```
APInt & llvm::APInt::clearUnusedBits()
```

Границы Ctags · строки 137–153

```
139 Объявляет — unsigned wordBits = BitWidth % APINT_BITS_PER_WORD;
140 Если (wordBits == 0)
144   Возвращает *this
147 Объявляет — uint64_t mask = ~uint64_t(0ULL) >> (APINT_BITS_PER_WORD - wordBits);
148 Если (isSingleWord())
149   Обновляет VAL операцией &= с mask
150 Иначе
151   Обновляет pVal[getNumWords() - 1] операцией &= с mask
152 Возвращает *this
```

<a id="sym-1912579"></a>

## llvm::APInt::getWord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 157 · function

```
uint64_t llvm::APInt::getWord(unsigned bitPosition) const
```

AST · строки 157–159

```
158 Возвращает isSingleWord() ? VAL : pVal[whichWord(bitPosition)]
```

<a id="sym-1912580"></a>

## llvm::APInt::fromString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 173 · prototype

```
void llvm::APInt::fromString(unsigned numBits,StringRef str,uint8_t radix)
```

Комментарий исходника

```
\brief Convert a char array into an APInt

\param radix 2, 8, 10, 16, or 36
Converts a string into a number.  The string must be non-empty
and well-formed as a number of the given base. The bit-width
must be sufficient to hold the result.

This is used by the constructors that take string arguments.

StringRef::getAsInteger is superficially similar but (1) does
not assume that the string is well-formed and (2) grows the
result to hold the input.
```

<a id="sym-1912581"></a>

## llvm::APInt::divide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 181 · prototype

```
void llvm::APInt::divide(const APInt LHS,unsigned lhsWords,const APInt & RHS,unsigned rhsWords,APInt * Quotient,APInt * Remainder)
```

Комментарий исходника

```
\brief An internal division function for dividing APInts.

This is used by the toString method to divide by the radix. It simply
provides a more convenient form of divide for internal use since KnuthDiv
has specific constraints on its inputs. If those constraints are not met
then it provides a simpler form of divide.
```

<a id="sym-1912582"></a>

## llvm::APInt::initSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 185 · prototype

```
void llvm::APInt::initSlowCase(unsigned numBits,uint64_t val,bool isSigned)
```

Комментарий исходника

```
out-of-line slow case for inline constructor
```

<a id="sym-1912583"></a>

## llvm::APInt::initFromArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 188 · prototype

```
void llvm::APInt::initFromArray(ArrayRef<uint64_t> array)
```

Комментарий исходника

```
shared code between two array constructors
```

<a id="sym-1912584"></a>

## llvm::APInt::initSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 191 · prototype

```
void llvm::APInt::initSlowCase(const APInt & that)
```

Комментарий исходника

```
out-of-line slow case for inline copy constructor
```

<a id="sym-1912585"></a>

## llvm::APInt::shlSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 194 · prototype

```
APInt llvm::APInt::shlSlowCase(unsigned shiftAmt) const
```

Комментарий исходника

```
out-of-line slow case for shl
```

<a id="sym-1912586"></a>

## llvm::APInt::AndSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 197 · prototype

```
APInt llvm::APInt::AndSlowCase(const APInt & RHS) const
```

Комментарий исходника

```
out-of-line slow case for operator&
```

<a id="sym-1912587"></a>

## llvm::APInt::OrSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 200 · prototype

```
APInt llvm::APInt::OrSlowCase(const APInt & RHS) const
```

Комментарий исходника

```
out-of-line slow case for operator|
```

<a id="sym-1912588"></a>

## llvm::APInt::XorSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 203 · prototype

```
APInt llvm::APInt::XorSlowCase(const APInt & RHS) const
```

Комментарий исходника

```
out-of-line slow case for operator^
```

<a id="sym-1912589"></a>

## llvm::APInt::AssignSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 206 · prototype

```
APInt & llvm::APInt::AssignSlowCase(const APInt & RHS)
```

Комментарий исходника

```
out-of-line slow case for operator=
```

<a id="sym-1912590"></a>

## llvm::APInt::EqualSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 209 · prototype

```
bool llvm::APInt::EqualSlowCase(const APInt & RHS) const
```

Комментарий исходника

```
out-of-line slow case for operator==
```

<a id="sym-1912591"></a>

## llvm::APInt::EqualSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 212 · prototype

```
bool llvm::APInt::EqualSlowCase(uint64_t Val) const
```

Комментарий исходника

```
out-of-line slow case for operator==
```

<a id="sym-1912592"></a>

## llvm::APInt::countLeadingZerosSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 215 · prototype

```
unsigned llvm::APInt::countLeadingZerosSlowCase() const
```

Комментарий исходника

```
out-of-line slow case for countLeadingZeros
```

<a id="sym-1912593"></a>

## llvm::APInt::countTrailingOnesSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 218 · prototype

```
unsigned llvm::APInt::countTrailingOnesSlowCase() const
```

Комментарий исходника

```
out-of-line slow case for countTrailingOnes
```

<a id="sym-1912594"></a>

## llvm::APInt::countPopulationSlowCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 221 · prototype

```
unsigned llvm::APInt::countPopulationSlowCase() const
```

Комментарий исходника

```
out-of-line slow case for countPopulation
```

<a id="sym-1912595"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 237 · function

```
llvm::APInt::APInt(unsigned numBits,uint64_t val,bool isSigned=false)
```

AST · строки 237–245

```
238 Инициализирует — : BitWidth(numBits), VAL(0)
239 Вызывает assert(BitWidth && "bitwidth too small")
240 Если (isSingleWord())
241   Записывает в VAL значение val
242 Иначе
243   Вызывает initSlowCase(numBits, val, isSigned)
244 Вызывает clearUnusedBits()
```

<a id="sym-1912596"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 254 · prototype

```
llvm::APInt::APInt(unsigned numBits,ArrayRef<uint64_t> bigVal)
```

Комментарий исходника

```
\brief Construct an APInt of numBits width, initialized as bigVal[].

Note that bigVal.size() can be smaller or larger than the corresponding
bit width but any extraneous bits will be dropped.

\param numBits the bit width of the constructed APInt
\param bigVal a sequence of words to form the initial value of the APInt
```

<a id="sym-1912597"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 263 · prototype

```
llvm::APInt::APInt(unsigned numBits,unsigned numWords,const uint64_t bigVal[])
```

Комментарий исходника

```
Equivalent to APInt(numBits, ArrayRef<uint64_t>(bigVal, numWords)), but
deprecated because this constructor is prone to ambiguity with the
APInt(unsigned, uint64_t, bool) constructor.

If this overload is ever deleted, care should be taken to prevent calls
from being incorrectly captured by the APInt(unsigned, uint64_t, bool)
constructor.
```

<a id="sym-1912598"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 276 · prototype

```
llvm::APInt::APInt(unsigned numBits,StringRef str,uint8_t radix)
```

Комментарий исходника

```
\brief Construct an APInt from a string representation.

This constructor interprets the string \p str in the given radix. The
interpretation stops when the first character that is not suitable for the
radix is encountered, or the end of the string. Acceptable radix values
are 2, 8, 10, 16, and 36. It is an error for the value implied by the
string to require more bits than numBits.

\param numBits the bit width of the constructed APInt
\param str the string to be interpreted
\param radix the radix to use for the conversion
```

<a id="sym-1912599"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 280 · function

```
llvm::APInt::APInt(const APInt & that)
```

AST · строки 280–285

```
280 Инициализирует — : BitWidth(that.BitWidth), VAL(0)
281 Если (isSingleWord())
282   Записывает в VAL значение that.VAL
283 Иначе
284   Вызывает initSlowCase(that)
```

<a id="sym-1912600"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 288 · function

```
llvm::APInt::APInt(APInt && that)
```

AST · строки 288–290

```
288 Инициализирует — : BitWidth(that.BitWidth), VAL(that.VAL)
289 Записывает в that.BitWidth значение 0
```

<a id="sym-1912601"></a>

## llvm::APInt::~APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 293 · function

```
llvm::APInt::~APInt()
```

AST · строки 293–296

```
294 Если (needsCleanup())
295   Операция — delete[] pVal
```

<a id="sym-1912602"></a>

## llvm::APInt::APInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 302 · function

```
llvm::APInt::APInt()
```

AST · строки 302–302

```
302 Инициализирует — : BitWidth(1)
302 Пустое тело функции.
```

<a id="sym-1912603"></a>

## llvm::APInt::needsCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 305 · function

```
bool llvm::APInt::needsCleanup() const
```

AST · строки 305–305

```
305 Возвращает !isSingleWord()
```

<a id="sym-1912604"></a>

## llvm::APInt::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 309 · prototype

```
void llvm::APInt::Profile(FoldingSetNodeID & id) const
```

Комментарий исходника

```
Used to insert APInt objects, or objects that contain APInt objects, into
FoldingSets.
```

<a id="sym-1912605"></a>

## llvm::APInt::isNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 320 · function

```
bool llvm::APInt::isNegative() const
```

AST · строки 320–320

```
320 Возвращает (*this)[BitWidth - 1]
```

<a id="sym-1912606"></a>

## llvm::APInt::isNonNegative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 325 · function

```
bool llvm::APInt::isNonNegative() const
```

AST · строки 325–325

```
325 Возвращает !isNegative()
```

<a id="sym-1912607"></a>

## llvm::APInt::isStrictlyPositive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 333 · function

```
bool llvm::APInt::isStrictlyPositive() const
```

AST · строки 333–333

```
333 Возвращает isNonNegative() && !!*this
```

<a id="sym-1912608"></a>

## llvm::APInt::isAllOnesValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 338 · function

```
bool llvm::APInt::isAllOnesValue() const
```

AST · строки 338–342

```
339 Если (isSingleWord())
340   Возвращает VAL == ~integerPart(0) >> (APINT_BITS_PER_WORD - BitWidth)
341 Возвращает countPopulationSlowCase() == BitWidth
```

<a id="sym-1912609"></a>

## llvm::APInt::isMaxValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 348 · function

```
bool llvm::APInt::isMaxValue() const
```

Возвращает результат isAllOnesValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает isAllOnesValue()
```

<a id="sym-1912610"></a>

## llvm::APInt::isMaxSignedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 354 · function

```
bool llvm::APInt::isMaxSignedValue() const
```

AST · строки 354–356

```
355 Возвращает !isNegative() && countPopulation() == BitWidth - 1
```

<a id="sym-1912611"></a>

## llvm::APInt::isMinValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 362 · function

```
bool llvm::APInt::isMinValue() const
```

AST · строки 362–362

```
362 Возвращает !*this
```

<a id="sym-1912612"></a>

## llvm::APInt::isMinSignedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 368 · function

```
bool llvm::APInt::isMinSignedValue() const
```

AST · строки 368–370

```
369 Возвращает isNegative() && isPowerOf2()
```

<a id="sym-1912613"></a>

## llvm::APInt::isIntN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 373 · function

```
bool llvm::APInt::isIntN(unsigned N) const
```

AST · строки 373–376

```
374 Вызывает assert(N && "N == 0 ???")
375 Возвращает getActiveBits() <= N
```

<a id="sym-1912614"></a>

## llvm::APInt::isSignedIntN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 379 · function

```
bool llvm::APInt::isSignedIntN(unsigned N) const
```

AST · строки 379–382

```
380 Вызывает assert(N && "N == 0 ???")
381 Возвращает getMinSignedBits() <= N
```

<a id="sym-1912615"></a>

## llvm::APInt::isPowerOf2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 387 · function

```
bool llvm::APInt::isPowerOf2() const
```

AST · строки 387–391

```
388 Если (isSingleWord())
389   Возвращает isPowerOf2_64(VAL)
390 Возвращает countPopulationSlowCase() == 1
```

<a id="sym-1912616"></a>

## llvm::APInt::isSignBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 396 · function

```
bool llvm::APInt::isSignBit() const
```

Возвращает результат isMinSignedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает isMinSignedValue()
```

<a id="sym-1912617"></a>

## llvm::APInt::getBoolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 401 · function

```
bool llvm::APInt::getBoolValue() const
```

AST · строки 401–401

```
401 Возвращает !!*this
```

<a id="sym-1912618"></a>

## llvm::APInt::getLimitedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 405 · function

```
uint64_t llvm::APInt::getLimitedValue(uint64_t Limit=~0ULL) const
```

AST · строки 405–408

```
406 Возвращает (getActiveBits() > 64 || getZExtValue() > Limit) ? Limit : getZExtValue()
```

<a id="sym-1912619"></a>

## llvm::APInt::isSplat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 415 · prototype

```
bool llvm::APInt::isSplat(unsigned SplatSizeInBits) const
```

Комментарий исходника

```
\brief Check if the APInt consists of a repeated bit pattern.

e.g. 0x01010101 satisfies isSplat(8).
\param SplatSizeInBits The size of the pattern in bits. Must divide bit
width without remainder.
```

<a id="sym-1912620"></a>

## llvm::APInt::getMaxValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 422 · function

```
APInt llvm::APInt::getMaxValue(unsigned numBits)
```

Возвращает результат getAllOnesValue с аргументами numBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–424

```
423 Возвращает getAllOnesValue(numBits)
```

<a id="sym-1912621"></a>

## llvm::APInt::getSignedMaxValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 427 · function

```
APInt llvm::APInt::getSignedMaxValue(unsigned numBits)
```

AST · строки 427–431

```
428 Объявляет — APInt API = getAllOnesValue(numBits);
429 Вызывает API.clearBit(numBits - 1)
430 Возвращает API
```

<a id="sym-1912622"></a>

## llvm::APInt::getMinValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 434 · function

```
APInt llvm::APInt::getMinValue(unsigned numBits)
```

Возвращает результат APInt с аргументами numBits, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает APInt(numBits, 0)
```

<a id="sym-1912623"></a>

## llvm::APInt::getSignedMinValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 437 · function

```
APInt llvm::APInt::getSignedMinValue(unsigned numBits)
```

AST · строки 437–441

```
438 Объявляет — APInt API(numBits, 0);
439 Вызывает API.setBit(numBits - 1)
440 Возвращает API
```

<a id="sym-1912624"></a>

## llvm::APInt::getSignBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 447 · function

```
APInt llvm::APInt::getSignBit(unsigned BitWidth)
```

Возвращает результат getSignedMinValue с аргументами BitWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–449

```
448 Возвращает getSignedMinValue(BitWidth)
```

<a id="sym-1912625"></a>

## llvm::APInt::getAllOnesValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 454 · function

```
APInt llvm::APInt::getAllOnesValue(unsigned numBits)
```

Возвращает результат APInt с аргументами numBits, UINT64_MAX, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–456

```
455 Возвращает APInt(numBits, UINT64_MAX, true)
```

<a id="sym-1912626"></a>

## llvm::APInt::getNullValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 461 · function

```
APInt llvm::APInt::getNullValue(unsigned numBits)
```

Возвращает результат APInt с аргументами numBits, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает APInt(numBits, 0)
```

<a id="sym-1912627"></a>

## llvm::APInt::getHiBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 469 · prototype

```
APInt llvm::APInt::getHiBits(unsigned numBits) const
```

Комментарий исходника

```
\brief Compute an APInt containing numBits highbits from this APInt.

Get an APInt with the same BitWidth as this APInt, just zero mask
the low bits and right shift to the least significant bit.

\returns the high "numBits" bits of this APInt.
```

<a id="sym-1912628"></a>

## llvm::APInt::getLoBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 477 · prototype

```
APInt llvm::APInt::getLoBits(unsigned numBits) const
```

Комментарий исходника

```
\brief Compute an APInt containing numBits lowbits from this APInt.

Get an APInt with the same BitWidth as this APInt, just zero mask
the high bits.

\returns the low "numBits" bits of this APInt.
```

<a id="sym-1912629"></a>

## llvm::APInt::getOneBitSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 480 · function

```
APInt llvm::APInt::getOneBitSet(unsigned numBits,unsigned BitNo)
```

AST · строки 480–484

```
481 Объявляет — APInt Res(numBits, 0);
482 Вызывает Res.setBit(BitNo)
483 Возвращает Res
```

<a id="sym-1912630"></a>

## llvm::APInt::getBitsSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 499 · function

```
APInt llvm::APInt::getBitsSet(unsigned numBits,unsigned loBit,unsigned hiBit)
```

AST · строки 499–506

```
500 Вызывает assert(hiBit <= numBits && "hiBit out of range")
501 Вызывает assert(loBit < numBits && "loBit out of range")
502 Если (hiBit < loBit)
503   Возвращает getLowBitsSet(numBits, hiBit) | getHighBitsSet(numBits, numBits - loBit)
505 Возвращает getLowBitsSet(numBits, hiBit - loBit).shl(loBit)
```

<a id="sym-1912631"></a>

## llvm::APInt::getHighBitsSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 514 · function

```
APInt llvm::APInt::getHighBitsSet(unsigned numBits,unsigned hiBitsSet)
```

AST · строки 514–524

```
515 Вызывает assert(hiBitsSet <= numBits && "Too many bits to set!")
517 Если (hiBitsSet == 0)
518   Возвращает APInt(numBits, 0)
519 Объявляет — unsigned shiftAmt = numBits - hiBitsSet;
521 Если (numBits <= APINT_BITS_PER_WORD)
522   Возвращает APInt(numBits, ~0ULL << shiftAmt)
523 Возвращает getAllOnesValue(numBits).shl(shiftAmt)
```

<a id="sym-1912632"></a>

## llvm::APInt::getLowBitsSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 532 · function

```
APInt llvm::APInt::getLowBitsSet(unsigned numBits,unsigned loBitsSet)
```

AST · строки 532–543

```
533 Вызывает assert(loBitsSet <= numBits && "Too many bits to set!")
535 Если (loBitsSet == 0)
536   Возвращает APInt(numBits, 0)
537 Если (loBitsSet == APINT_BITS_PER_WORD)
538   Возвращает APInt(numBits, UINT64_MAX)
540 Если (loBitsSet <= APINT_BITS_PER_WORD)
541   Возвращает APInt(numBits, UINT64_MAX >> (APINT_BITS_PER_WORD - loBitsSet))
542 Возвращает getAllOnesValue(numBits).lshr(numBits - loBitsSet)
```

<a id="sym-1912633"></a>

## llvm::APInt::getSplat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 546 · function

```
APInt llvm::APInt::getSplat(unsigned NewLen,const APInt & V)
```

AST · строки 546–554

```
547 Вызывает assert(NewLen >= V.getBitWidth() && "Can't splat to smaller bit width!")
549 Объявляет — APInt Val = V.zextOrSelf(NewLen);
550 Цикл — for (unsigned I = V.getBitWidth(); I < NewLen; I <<= 1)
551   Обновляет Val операцией |= с Val << I
553 Возвращает Val
```

<a id="sym-1912634"></a>

## llvm::APInt::isSameValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 558 · function

```
bool llvm::APInt::isSameValue(const APInt & I1,const APInt & I2)
```

AST · строки 558–566

```
559 Если (I1.getBitWidth() == I2.getBitWidth())
560   Возвращает I1 == I2
562 Если (I1.getBitWidth() > I2.getBitWidth())
563   Возвращает I1 == I2.zext(I1.getBitWidth())
565 Возвращает I1.zext(I2.getBitWidth()) == I2
```

<a id="sym-1912635"></a>

## llvm::APInt::getRawData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 574 · function

```
const uint64_t * llvm::APInt::getRawData() const
```

AST · строки 574–578

```
575 Если (isSingleWord())
576   Возвращает &VAL
577 Возвращает &pVal[0]
```

<a id="sym-1912636"></a>

## llvm::APInt::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 587 · function

```
const APInt llvm::APInt::operator ++(int)
```

AST · строки 587–591

```
588 Объявляет — APInt API(*this);
589 Операция — ++(*this)
590 Возвращает API
```

<a id="sym-1912637"></a>

## llvm::APInt::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 596 · prototype

```
APInt & llvm::APInt::operator ++()
```

Комментарий исходника

```
\brief Prefix increment operator.

\returns *this incremented by one
```

<a id="sym-1912638"></a>

## llvm::APInt::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 601 · function

```
const APInt llvm::APInt::operator --(int)
```

AST · строки 601–605

```
602 Объявляет — APInt API(*this);
603 Операция — --(*this)
604 Возвращает API
```

<a id="sym-1912639"></a>

## llvm::APInt::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 610 · prototype

```
APInt & llvm::APInt::operator --()
```

Комментарий исходника

```
\brief Prefix decrement operator.

\returns *this decremented by one.
```

<a id="sym-1912640"></a>

## llvm::APInt::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 617 · function

```
APInt llvm::APInt::operator ~() const
```

AST · строки 617–621

```
618 Объявляет — APInt Result(*this);
619 Вызывает Result.flipAllBits()
620 Возвращает Result
```

<a id="sym-1912641"></a>

## llvm::APInt::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 628 · function

```
APInt llvm::APInt::operator -() const
```

AST · строки 628–628

```
628 Возвращает APInt(BitWidth, 0) - (*this)
```

<a id="sym-1912642"></a>

## llvm::APInt::operator !

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 635 · function

```
bool llvm::APInt::operator !() const
```

AST · строки 635–643

```
636 Если (isSingleWord())
637   Возвращает !VAL
639 Цикл — for (unsigned i = 0; i != getNumWords(); ++i)
640   Если (pVal[i])
641     Возвращает false
642 Возвращает true
```

<a id="sym-1912643"></a>

## llvm::APInt::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 652 · function

```
APInt & llvm::APInt::operator =(const APInt & RHS)
```

Границы Ctags · строки 652–661

```
654 Если (isSingleWord() && RHS.isSingleWord())
655   Записывает в VAL значение RHS.VAL
656   Записывает в BitWidth значение RHS.BitWidth
657   Возвращает clearUnusedBits()
660 Возвращает AssignSlowCase(RHS)
```

<a id="sym-1912644"></a>

## llvm::APInt::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 664 · function

```
APInt & llvm::APInt::operator =(APInt && that)
```

Границы Ctags · строки 664–685

```
665 Если (!isSingleWord())
669   Если (this == &that)
670     Возвращает *this
671   Операция — delete[] pVal
676 Вызывает memcpy(&VAL, &that.VAL, sizeof(uint64_t))
680 Объявляет — unsigned ThatBitWidth = that.BitWidth;
681 Записывает в that.BitWidth значение 0
682 Записывает в BitWidth значение ThatBitWidth
684 Возвращает *this
```

<a id="sym-1912645"></a>

## llvm::APInt::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 694 · prototype

```
APInt & llvm::APInt::operator =(uint64_t RHS)
```

Комментарий исходника

```
\brief Assignment operator.

The RHS value is assigned to *this. If the significant bits in RHS exceed
the bit width, the excess bits are truncated. If the bit width is larger
than 64, the value is zero filled in the unspecified high order bits.

\returns *this after assignment of RHS value.
```

<a id="sym-1912646"></a>

## llvm::APInt::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 702 · prototype

```
APInt & llvm::APInt::operator &=(const APInt & RHS)
```

Комментарий исходника

```
\brief Bitwise AND assignment operator.

Performs a bitwise AND operation on this APInt and RHS. The result is
assigned to *this.

\returns *this after ANDing with RHS.
```

<a id="sym-1912647"></a>

## llvm::APInt::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 710 · prototype

```
APInt & llvm::APInt::operator |=(const APInt & RHS)
```

Комментарий исходника

```
\brief Bitwise OR assignment operator.

Performs a bitwise OR operation on this APInt and RHS. The result is
assigned *this;

\returns *this after ORing with RHS.
```

<a id="sym-1912648"></a>

## llvm::APInt::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 717 · function

```
APInt & llvm::APInt::operator |=(uint64_t RHS)
```

Границы Ctags · строки 717–725

```
718 Если (isSingleWord())
719   Обновляет VAL операцией |= с RHS
720   Вызывает clearUnusedBits()
721 Иначе
722   Обновляет pVal[0] операцией |= с RHS
724 Возвращает *this
```

<a id="sym-1912649"></a>

## llvm::APInt::operator ^=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 733 · prototype

```
APInt & llvm::APInt::operator ^=(const APInt & RHS)
```

Комментарий исходника

```
\brief Bitwise XOR assignment operator.

Performs a bitwise XOR operation on this APInt and RHS. The result is
assigned to *this.

\returns *this after XORing with RHS.
```

<a id="sym-1912650"></a>

## llvm::APInt::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 740 · prototype

```
APInt & llvm::APInt::operator *=(const APInt & RHS)
```

Комментарий исходника

```
\brief Multiplication assignment operator.

Multiplies this APInt by RHS and assigns the result to *this.

\returns *this
```

<a id="sym-1912651"></a>

## llvm::APInt::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 747 · prototype

```
APInt & llvm::APInt::operator +=(const APInt & RHS)
```

Комментарий исходника

```
\brief Addition assignment operator.

Adds RHS to *this and assigns the result to *this.

\returns *this
```

<a id="sym-1912652"></a>

## llvm::APInt::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 754 · prototype

```
APInt & llvm::APInt::operator -=(const APInt & RHS)
```

Комментарий исходника

```
\brief Subtraction assignment operator.

Subtracts RHS from *this and assigns the result to *this.

\returns *this
```

<a id="sym-1912653"></a>

## llvm::APInt::operator <<=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 761 · function

```
APInt & llvm::APInt::operator <<=(unsigned shiftAmt)
```

Границы Ctags · строки 761–764

```
762 Записывает в *this значение shl(shiftAmt)
763 Возвращает *this
```

<a id="sym-1912654"></a>

## llvm::APInt::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 775 · function

```
APInt llvm::APInt::operator &(const APInt & RHS) const
```

AST · строки 775–780

```
776 Вызывает assert(BitWidth == RHS.BitWidth && "Bit widths must be the same")
777 Если (isSingleWord())
778   Возвращает APInt(getBitWidth(), VAL & RHS.VAL)
779 Возвращает AndSlowCase(RHS)
```

<a id="sym-1912655"></a>

## llvm::APInt::And

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 781 · function

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::And(const APInt & RHS) const
```

AST с фрагментами · строки 781–783

```
782 Возвращает this->operator&(RHS)
```

<a id="sym-1912656"></a>

## llvm::APInt::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 790 · function

```
APInt llvm::APInt::operator |(const APInt & RHS) const
```

AST · строки 790–795

```
791 Вызывает assert(BitWidth == RHS.BitWidth && "Bit widths must be the same")
792 Если (isSingleWord())
793   Возвращает APInt(getBitWidth(), VAL | RHS.VAL)
794 Возвращает OrSlowCase(RHS)
```

<a id="sym-1912657"></a>

## llvm::APInt::Or

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 803 · function

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::Or(const APInt & RHS) const
```

AST с фрагментами · строки 803–805

```
804 Возвращает this->operator|(RHS)
```

<a id="sym-1912658"></a>

## llvm::APInt::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 812 · function

```
APInt llvm::APInt::operator ^(const APInt & RHS) const
```

AST · строки 812–817

```
813 Вызывает assert(BitWidth == RHS.BitWidth && "Bit widths must be the same")
814 Если (isSingleWord())
815   Возвращает APInt(BitWidth, VAL ^ RHS.VAL)
816 Возвращает XorSlowCase(RHS)
```

<a id="sym-1912659"></a>

## llvm::APInt::Xor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 825 · function

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::Xor(const APInt & RHS) const
```

AST с фрагментами · строки 825–827

```
826 Возвращает this->operator^(RHS)
```

<a id="sym-1912660"></a>

## llvm::APInt::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 832 · prototype

```
APInt llvm::APInt::operator *(const APInt & RHS) const
```

Комментарий исходника

```
\brief Multiplication operator.

Multiplies this APInt by RHS and returns the result.
```

<a id="sym-1912661"></a>

## llvm::APInt::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 837 · prototype

```
APInt llvm::APInt::operator +(const APInt & RHS) const
```

Комментарий исходника

```
\brief Addition operator.

Adds RHS to this APInt and returns the result.
```

<a id="sym-1912662"></a>

## llvm::APInt::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 838 · function

```
APInt llvm::APInt::operator +(uint64_t RHS) const
```

AST · строки 838–838

```
838 Возвращает (*this) + APInt(BitWidth, RHS)
```

<a id="sym-1912663"></a>

## llvm::APInt::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 843 · prototype

```
APInt llvm::APInt::operator -(const APInt & RHS) const
```

Комментарий исходника

```
\brief Subtraction operator.

Subtracts RHS from this APInt and returns the result.
```

<a id="sym-1912664"></a>

## llvm::APInt::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 844 · function

```
APInt llvm::APInt::operator -(uint64_t RHS) const
```

AST · строки 844–844

```
844 Возвращает (*this) - APInt(BitWidth, RHS)
```

<a id="sym-1912665"></a>

## llvm::APInt::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 849 · function

```
APInt llvm::APInt::operator <<(unsigned Bits) const
```

Возвращает результат shl с аргументами Bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–849

```
849 Возвращает shl(Bits)
```

<a id="sym-1912666"></a>

## llvm::APInt::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 854 · function

```
APInt llvm::APInt::operator <<(const APInt & Bits) const
```

Возвращает результат shl с аргументами Bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–854

```
854 Возвращает shl(Bits)
```

<a id="sym-1912667"></a>

## llvm::APInt::ashr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 859 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::ashr(unsigned shiftAmt) const
```

Комментарий исходника

```
\brief Arithmetic right-shift function.

Arithmetic right-shift this APInt by shiftAmt.
```

<a id="sym-1912668"></a>

## llvm::APInt::lshr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 864 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::lshr(unsigned shiftAmt) const
```

Комментарий исходника

```
\brief Logical right-shift function.

Logical right-shift this APInt by shiftAmt.
```

<a id="sym-1912669"></a>

## llvm::APInt::shl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 869 · function

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::shl(unsigned shiftAmt) const
```

AST · строки 869–877

```
870 Вызывает assert(shiftAmt <= BitWidth && "Invalid shift amount")
871 Если (isSingleWord())
872   Если (shiftAmt >= BitWidth)
873     Возвращает APInt(BitWidth, 0)
874   Возвращает APInt(BitWidth, VAL << shiftAmt)
876 Возвращает shlSlowCase(shiftAmt)
```

<a id="sym-1912670"></a>

## llvm::APInt::rotl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 880 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::rotl(unsigned rotateAmt) const
```

[Одноимённые определения макроса](macros.md#macro-2338)

Комментарий исходника

```
\brief Rotate left by rotateAmt.
```

<a id="sym-1912671"></a>

## llvm::APInt::rotr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 883 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::rotr(unsigned rotateAmt) const
```

Комментарий исходника

```
\brief Rotate right by rotateAmt.
```

<a id="sym-1912672"></a>

## llvm::APInt::ashr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 888 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::ashr(const APInt & shiftAmt) const
```

Комментарий исходника

```
\brief Arithmetic right-shift function.

Arithmetic right-shift this APInt by shiftAmt.
```

<a id="sym-1912673"></a>

## llvm::APInt::lshr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 893 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::lshr(const APInt & shiftAmt) const
```

Комментарий исходника

```
\brief Logical right-shift function.

Logical right-shift this APInt by shiftAmt.
```

<a id="sym-1912674"></a>

## llvm::APInt::shl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 898 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::shl(const APInt & shiftAmt) const
```

Комментарий исходника

```
\brief Left-shift function.

Left-shift this APInt by shiftAmt.
```

<a id="sym-1912675"></a>

## llvm::APInt::rotl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 901 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::rotl(const APInt & rotateAmt) const
```

[Одноимённые определения макроса](macros.md#macro-2338)

Комментарий исходника

```
\brief Rotate left by rotateAmt.
```

<a id="sym-1912676"></a>

## llvm::APInt::rotr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 904 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::rotr(const APInt & rotateAmt) const
```

Комментарий исходника

```
\brief Rotate right by rotateAmt.
```

<a id="sym-1912677"></a>

## llvm::APInt::udiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 912 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::udiv(const APInt & RHS) const
```

Комментарий исходника

```
\brief Unsigned division operation.

Perform an unsigned divide operation on this APInt by RHS. Both this and
RHS are treated as unsigned quantities for purposes of this division.

\returns a new APInt value containing the division result
```

<a id="sym-1912678"></a>

## llvm::APInt::sdiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 917 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::sdiv(const APInt & RHS) const
```

Комментарий исходника

```
\brief Signed division function for APInt.

Signed divide this APInt by APInt RHS.
```

<a id="sym-1912679"></a>

## llvm::APInt::urem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 928 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::urem(const APInt & RHS) const
```

Комментарий исходника

```
\brief Unsigned remainder operation.

Perform an unsigned remainder operation on this APInt with RHS being the
divisor. Both this and RHS are treated as unsigned quantities for purposes
of this operation. Note that this is a true remainder operation and not a
modulo operation because the sign follows the sign of the dividend which
is *this.

\returns a new APInt value containing the remainder result
```

<a id="sym-1912680"></a>

## llvm::APInt::srem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 933 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::srem(const APInt & RHS) const
```

Комментарий исходника

```
\brief Function for signed remainder operation.

Signed remainder operation on APInt.
```

<a id="sym-1912681"></a>

## llvm::APInt::udivrem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 942 · prototype

```
void llvm::APInt::udivrem(const APInt & LHS,const APInt & RHS,APInt & Quotient,APInt & Remainder)
```

Комментарий исходника

```
\brief Dual division/remainder interface.

Sometimes it is convenient to divide two APInt values and obtain both the
quotient and remainder. This function does both operations in the same
computation making it a little more efficient. The pair of input arguments
may overlap with the pair of output arguments. It is safe to call
udivrem(X, Y, X, Y), for example.
```

<a id="sym-1912682"></a>

## llvm::APInt::sdivrem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 945 · prototype

```
void llvm::APInt::sdivrem(const APInt & LHS,const APInt & RHS,APInt & Quotient,APInt & Remainder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912683"></a>

## llvm::APInt::sadd_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 949 · prototype

```
APInt llvm::APInt::sadd_ov(const APInt & RHS,bool & Overflow) const
```

Комментарий исходника

```
Operations that return overflow indicators.
```

<a id="sym-1912684"></a>

## llvm::APInt::uadd_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 950 · prototype

```
APInt llvm::APInt::uadd_ov(const APInt & RHS,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912685"></a>

## llvm::APInt::ssub_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 951 · prototype

```
APInt llvm::APInt::ssub_ov(const APInt & RHS,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912686"></a>

## llvm::APInt::usub_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 952 · prototype

```
APInt llvm::APInt::usub_ov(const APInt & RHS,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912687"></a>

## llvm::APInt::sdiv_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 953 · prototype

```
APInt llvm::APInt::sdiv_ov(const APInt & RHS,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912688"></a>

## llvm::APInt::smul_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 954 · prototype

```
APInt llvm::APInt::smul_ov(const APInt & RHS,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912689"></a>

## llvm::APInt::umul_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 955 · prototype

```
APInt llvm::APInt::umul_ov(const APInt & RHS,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912690"></a>

## llvm::APInt::sshl_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 956 · prototype

```
APInt llvm::APInt::sshl_ov(const APInt & Amt,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912691"></a>

## llvm::APInt::ushl_ov

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 957 · prototype

```
APInt llvm::APInt::ushl_ov(const APInt & Amt,bool & Overflow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912692"></a>

## llvm::APInt::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 962 · function

```
bool llvm::APInt::operator [](unsigned bitPosition) const
```

AST · строки 962–967

```
963 Вызывает assert(bitPosition < getBitWidth() && "Bit position out of bounds!")
964 Возвращает (maskBit(bitPosition) & (isSingleWord() ? VAL : pVal[whichWord(bitPosition)])) != 0
```

<a id="sym-1912693"></a>

## llvm::APInt::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 977 · function

```
bool llvm::APInt::operator ==(const APInt & RHS) const
```

AST · строки 977–982

```
978 Вызывает assert(BitWidth == RHS.BitWidth && "Comparison requires equal bit widths")
979 Если (isSingleWord())
980   Возвращает VAL == RHS.VAL
981 Возвращает EqualSlowCase(RHS)
```

<a id="sym-1912694"></a>

## llvm::APInt::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 990 · function

```
bool llvm::APInt::operator ==(uint64_t Val) const
```

AST · строки 990–994

```
991 Если (isSingleWord())
992   Возвращает VAL == Val
993 Возвращает EqualSlowCase(Val)
```

<a id="sym-1912695"></a>

## llvm::APInt::eq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1002 · function

```
bool llvm::APInt::eq(const APInt & RHS) const
```

AST · строки 1002–1002

```
1002 Возвращает (*this) == RHS
```

<a id="sym-1912696"></a>

## llvm::APInt::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1010 · function

```
bool llvm::APInt::operator !=(const APInt & RHS) const
```

AST · строки 1010–1010

```
1010 Возвращает !((*this) == RHS)
```

<a id="sym-1912697"></a>

## llvm::APInt::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1018 · function

```
bool llvm::APInt::operator !=(uint64_t Val) const
```

AST · строки 1018–1018

```
1018 Возвращает !((*this) == Val)
```

<a id="sym-1912698"></a>

## llvm::APInt::ne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1026 · function

```
bool llvm::APInt::ne(const APInt & RHS) const
```

AST · строки 1026–1026

```
1026 Возвращает !((*this) == RHS)
```

<a id="sym-1912699"></a>

## llvm::APInt::ult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1034 · prototype

```
bool llvm::APInt::ult(const APInt & RHS) const
```

Комментарий исходника

```
\brief Unsigned less than comparison

Regards both *this and RHS as unsigned quantities and compares them for
the validity of the less-than relationship.

\returns true if *this < RHS when both are considered unsigned.
```

<a id="sym-1912700"></a>

## llvm::APInt::ult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1042 · function

```
bool llvm::APInt::ult(uint64_t RHS) const
```

AST · строки 1042–1044

```
1043 Возвращает getActiveBits() > 64 ? false : getZExtValue() < RHS
```

<a id="sym-1912701"></a>

## llvm::APInt::slt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1052 · prototype

```
bool llvm::APInt::slt(const APInt & RHS) const
```

Комментарий исходника

```
\brief Signed less than comparison

Regards both *this and RHS as signed quantities and compares them for
validity of the less-than relationship.

\returns true if *this < RHS when both are considered signed.
```

<a id="sym-1912702"></a>

## llvm::APInt::slt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1060 · function

```
bool llvm::APInt::slt(int64_t RHS) const
```

AST · строки 1060–1062

```
1061 Возвращает getMinSignedBits() > 64 ? isNegative() : getSExtValue() < RHS
```

<a id="sym-1912703"></a>

## llvm::APInt::ule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1070 · function

```
bool llvm::APInt::ule(const APInt & RHS) const
```

AST · строки 1070–1070

```
1070 Возвращает ult(RHS) || eq(RHS)
```

<a id="sym-1912704"></a>

## llvm::APInt::ule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1078 · function

```
bool llvm::APInt::ule(uint64_t RHS) const
```

AST · строки 1078–1078

```
1078 Возвращает !ugt(RHS)
```

<a id="sym-1912705"></a>

## llvm::APInt::sle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1086 · function

```
bool llvm::APInt::sle(const APInt & RHS) const
```

AST · строки 1086–1086

```
1086 Возвращает slt(RHS) || eq(RHS)
```

<a id="sym-1912706"></a>

## llvm::APInt::sle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1094 · function

```
bool llvm::APInt::sle(uint64_t RHS) const
```

AST · строки 1094–1094

```
1094 Возвращает !sgt(RHS)
```

<a id="sym-1912707"></a>

## llvm::APInt::ugt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1102 · function

```
bool llvm::APInt::ugt(const APInt & RHS) const
```

AST · строки 1102–1102

```
1102 Возвращает !ult(RHS) && !eq(RHS)
```

<a id="sym-1912708"></a>

## llvm::APInt::ugt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1110 · function

```
bool llvm::APInt::ugt(uint64_t RHS) const
```

AST · строки 1110–1112

```
1111 Возвращает getActiveBits() > 64 ? true : getZExtValue() > RHS
```

<a id="sym-1912709"></a>

## llvm::APInt::sgt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1120 · function

```
bool llvm::APInt::sgt(const APInt & RHS) const
```

AST · строки 1120–1120

```
1120 Возвращает !slt(RHS) && !eq(RHS)
```

<a id="sym-1912710"></a>

## llvm::APInt::sgt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1128 · function

```
bool llvm::APInt::sgt(int64_t RHS) const
```

AST · строки 1128–1130

```
1129 Возвращает getMinSignedBits() > 64 ? !isNegative() : getSExtValue() > RHS
```

<a id="sym-1912711"></a>

## llvm::APInt::uge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1138 · function

```
bool llvm::APInt::uge(const APInt & RHS) const
```

AST · строки 1138–1138

```
1138 Возвращает !ult(RHS)
```

<a id="sym-1912712"></a>

## llvm::APInt::uge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1146 · function

```
bool llvm::APInt::uge(uint64_t RHS) const
```

AST · строки 1146–1146

```
1146 Возвращает !ult(RHS)
```

<a id="sym-1912713"></a>

## llvm::APInt::sge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1154 · function

```
bool llvm::APInt::sge(const APInt & RHS) const
```

AST · строки 1154–1154

```
1154 Возвращает !slt(RHS)
```

<a id="sym-1912714"></a>

## llvm::APInt::sge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1162 · function

```
bool llvm::APInt::sge(int64_t RHS) const
```

AST · строки 1162–1162

```
1162 Возвращает !slt(RHS)
```

<a id="sym-1912715"></a>

## llvm::APInt::intersects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1166 · function

```
bool llvm::APInt::intersects(const APInt & RHS) const
```

AST · строки 1166–1166

```
1166 Возвращает (*this & RHS) != 0
```

<a id="sym-1912716"></a>

## llvm::APInt::trunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1176 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::trunc(unsigned width) const
```

Комментарий исходника

```
\brief Truncate to new width.

Truncate the APInt to a specified width. It is an error to specify a width
that is greater than or equal to the current width.
```

<a id="sym-1912717"></a>

## llvm::APInt::sext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1184 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::sext(unsigned width) const
```

Комментарий исходника

```
\brief Sign extend to a new width.

This operation sign extends the APInt to a new width. If the high order
bit is set, the fill on the left will be done with 1 bits, otherwise zero.
It is an error to specify a width that is less than or equal to the
current width.
```

<a id="sym-1912718"></a>

## llvm::APInt::zext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1191 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::zext(unsigned width) const
```

Комментарий исходника

```
\brief Zero extend to a new width.

This operation zero extends the APInt to a new width. The high order bits
are filled with 0 bits.  It is an error to specify a width that is less
than or equal to the current width.
```

<a id="sym-1912719"></a>

## llvm::APInt::sextOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1197 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::sextOrTrunc(unsigned width) const
```

Комментарий исходника

```
\brief Sign extend or truncate to width

Make this APInt have the bit width given by \p width. The value is sign
extended, truncated, or left alone to make it that width.
```

<a id="sym-1912720"></a>

## llvm::APInt::zextOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1203 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::zextOrTrunc(unsigned width) const
```

Комментарий исходника

```
\brief Zero extend or truncate to width

Make this APInt have the bit width given by \p width. The value is zero
extended, truncated, or left alone to make it that width.
```

<a id="sym-1912721"></a>

## llvm::APInt::sextOrSelf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1209 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::sextOrSelf(unsigned width) const
```

Комментарий исходника

```
\brief Sign extend or truncate to width

Make this APInt have the bit width given by \p width. The value is sign
extended, or left alone to make it that width.
```

<a id="sym-1912722"></a>

## llvm::APInt::zextOrSelf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1215 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::zextOrSelf(unsigned width) const
```

Комментарий исходника

```
\brief Zero extend or truncate to width

Make this APInt have the bit width given by \p width. The value is zero
extended, or left alone to make it that width.
```

<a id="sym-1912723"></a>

## llvm::APInt::setAllBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1222 · function

```
void llvm::APInt::setAllBits()
```

AST · строки 1222–1232

```
1223 Если (isSingleWord())
1224   Записывает в VAL значение UINT64_MAX
1225 Иначе
1227   Цикл — for (unsigned i = 0; i < getNumWords(); ++i)
1228     Записывает в pVal[i] значение UINT64_MAX
1231 Вызывает clearUnusedBits()
```

<a id="sym-1912724"></a>

## llvm::APInt::setBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1237 · prototype

```
void llvm::APInt::setBit(unsigned bitPosition)
```

Комментарий исходника

```
\brief Set a given bit to 1.

Set the given bit to 1 whose position is given as "bitPosition".
```

<a id="sym-1912725"></a>

## llvm::APInt::clearAllBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1240 · function

```
void llvm::APInt::clearAllBits()
```

AST · строки 1240–1245

```
1241 Если (isSingleWord())
1242   Записывает в VAL значение 0
1243 Иначе
1244   Вызывает memset(pVal, 0, getNumWords() * APINT_WORD_SIZE)
```

<a id="sym-1912726"></a>

## llvm::APInt::clearBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1250 · prototype

```
void llvm::APInt::clearBit(unsigned bitPosition)
```

Комментарий исходника

```
\brief Set a given bit to 0.

Set the given bit to 0 whose position is given as "bitPosition".
```

<a id="sym-1912727"></a>

## llvm::APInt::flipAllBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1253 · function

```
void llvm::APInt::flipAllBits()
```

AST · строки 1253–1261

```
1254 Если (isSingleWord())
1255   Обновляет VAL операцией ^= с UINT64_MAX
1256 Иначе
1257   Цикл — for (unsigned i = 0; i < getNumWords(); ++i)
1258     Обновляет pVal[i] операцией ^= с UINT64_MAX
1260 Вызывает clearUnusedBits()
```

<a id="sym-1912728"></a>

## llvm::APInt::flipBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1267 · prototype

```
void llvm::APInt::flipBit(unsigned bitPosition)
```

Комментарий исходника

```
\brief Toggles a given bit to its opposite value.

Toggle a given bit to its opposite value whose position is given
as "bitPosition".
```

<a id="sym-1912729"></a>

## llvm::APInt::getBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1274 · function

```
unsigned llvm::APInt::getBitWidth() const
```

AST · строки 1274–1274

```
1274 Возвращает BitWidth
```

<a id="sym-1912730"></a>

## llvm::APInt::getNumWords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1281 · function

```
unsigned llvm::APInt::getNumWords() const
```

Возвращает результат getNumWords с аргументами BitWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1281–1281

```
1281 Возвращает getNumWords(BitWidth)
```

<a id="sym-1912731"></a>

## llvm::APInt::getNumWords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1289 · function

```
unsigned llvm::APInt::getNumWords(unsigned BitWidth)
```

AST · строки 1289–1291

```
1290 Возвращает ((uint64_t)BitWidth + APINT_BITS_PER_WORD - 1) / APINT_BITS_PER_WORD
```

<a id="sym-1912732"></a>

## llvm::APInt::getActiveBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1298 · function

```
unsigned llvm::APInt::getActiveBits() const
```

AST · строки 1298–1298

```
1298 Возвращает BitWidth - countLeadingZeros()
```

<a id="sym-1912733"></a>

## llvm::APInt::getActiveWords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1304 · function

```
unsigned llvm::APInt::getActiveWords() const
```

AST · строки 1304–1307

```
1305 Объявляет — unsigned numActiveBits = getActiveBits();
1306 Возвращает numActiveBits ? whichWord(numActiveBits - 1) + 1 : 1
```

<a id="sym-1912734"></a>

## llvm::APInt::getMinSignedBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1317 · function

```
unsigned llvm::APInt::getMinSignedBits() const
```

AST · строки 1317–1321

```
1318 Если (isNegative())
1319   Возвращает BitWidth - countLeadingOnes() + 1
1320 Возвращает getActiveBits() + 1
```

<a id="sym-1912735"></a>

## llvm::APInt::getZExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1328 · function

```
uint64_t llvm::APInt::getZExtValue() const
```

AST · строки 1328–1333

```
1329 Если (isSingleWord())
1330   Возвращает VAL
1331 Вызывает assert(getActiveBits() <= 64 && "Too many bits for uint64_t")
1332 Возвращает pVal[0]
```

<a id="sym-1912736"></a>

## llvm::APInt::getSExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1340 · function

```
int64_t llvm::APInt::getSExtValue() const
```

AST · строки 1340–1346

```
1341 Если (isSingleWord())
1342   Возвращает int64_t(VAL << (APINT_BITS_PER_WORD - BitWidth)) >> (APINT_BITS_PER_WORD - BitWidth)
1344 Вызывает assert(getMinSignedBits() <= 64 && "Too many bits for int64_t")
1345 Возвращает int64_t(pVal[0])
```

<a id="sym-1912737"></a>

## llvm::APInt::getBitsNeeded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1352 · prototype

```
unsigned llvm::APInt::getBitsNeeded(StringRef str,uint8_t radix)
```

Комментарий исходника

```
\brief Get bits required for string value.

This method determines how many bits are required to hold the APInt
equivalent of the string given by \p str.
```

<a id="sym-1912738"></a>

## llvm::APInt::countLeadingZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1362 · function

```
unsigned llvm::APInt::countLeadingZeros() const
```

AST · строки 1362–1368

```
1363 Если (isSingleWord())
1364   Объявляет — unsigned unusedBits = APINT_BITS_PER_WORD - BitWidth;
1365   Возвращает llvm::countLeadingZeros(VAL) - unusedBits
1367 Возвращает countLeadingZerosSlowCase()
```

<a id="sym-1912739"></a>

## llvm::APInt::countLeadingOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1378 · prototype

```
unsigned llvm::APInt::countLeadingOnes() const
```

Комментарий исходника

```
\brief Count the number of leading one bits.

This function is an APInt version of the countLeadingOnes
functions in MathExtras.h. It counts the number of ones from the most
significant bit to the first zero bit.

\returns 0 if the high order bit is not set, otherwise returns the number
of 1 bits from the most significant to the least
```

<a id="sym-1912740"></a>

## llvm::APInt::getNumSignBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1382 · function

```
unsigned llvm::APInt::getNumSignBits() const
```

AST · строки 1382–1384

```
1383 Возвращает isNegative() ? countLeadingOnes() : countLeadingZeros()
```

<a id="sym-1912741"></a>

## llvm::APInt::countTrailingZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1394 · prototype

```
unsigned llvm::APInt::countTrailingZeros() const
```

Комментарий исходника

```
\brief Count the number of trailing zero bits.

This function is an APInt version of the countTrailingZeros
functions in MathExtras.h. It counts the number of zeros from the least
significant bit to the first set bit.

\returns BitWidth if the value is zero, otherwise returns the number of
zeros from the least significant bit to the first one bit.
```

<a id="sym-1912742"></a>

## llvm::APInt::countTrailingOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1404 · function

```
unsigned llvm::APInt::countTrailingOnes() const
```

AST · строки 1404–1408

```
1405 Если (isSingleWord())
1406   Возвращает llvm::countTrailingOnes(VAL)
1407 Возвращает countTrailingOnesSlowCase()
```

<a id="sym-1912743"></a>

## llvm::APInt::countPopulation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1416 · function

```
unsigned llvm::APInt::countPopulation() const
```

AST · строки 1416–1420

```
1417 Если (isSingleWord())
1418   Возвращает llvm::countPopulation(VAL)
1419 Возвращает countPopulationSlowCase()
```

<a id="sym-1912744"></a>

## llvm::APInt::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1425 · prototype

```
void llvm::APInt::print(raw_ostream & OS,bool isSigned) const
```

Комментарий исходника

```
@}
\name Conversion Functions
@{
```

<a id="sym-1912745"></a>

## llvm::APInt::toString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1429 · prototype

```
void llvm::APInt::toString(SmallVectorImpl<char> & Str,unsigned Radix,bool Signed,bool formatAsCLiteral=false) const
```

Комментарий исходника

```
Converts an APInt to a string and append it to Str.  Str is commonly a
SmallString.
```

<a id="sym-1912746"></a>

## llvm::APInt::toStringUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1434 · function

```
void llvm::APInt::toStringUnsigned(SmallVectorImpl<char> & Str,unsigned Radix=10) const
```

Передаёт управление toString с аргументами Str, Radix, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 1434–1436

```
1435 Вызывает toString(Str, Radix, false, false)
```

<a id="sym-1912747"></a>

## llvm::APInt::toStringSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1440 · function

```
void llvm::APInt::toStringSigned(SmallVectorImpl<char> & Str,unsigned Radix=10) const
```

Передаёт управление toString с аргументами Str, Radix, true, false. Сам вызов записан как отдельная инструкция.

AST · строки 1440–1442

```
1441 Вызывает toString(Str, Radix, true, false)
```

<a id="sym-1912748"></a>

## llvm::APInt::toString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1449 · prototype

```
std::string llvm::APInt::toString(unsigned Radix,bool Signed) const
```

Комментарий исходника

```
\brief Return the APInt as a std::string.

Note that this is an inefficient method.  It is better to pass in a
SmallVector/SmallString to the methods above to avoid thrashing the heap
for the string.
```

<a id="sym-1912749"></a>

## llvm::APInt::byteSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1452 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::byteSwap() const
```

Комментарий исходника

```
\returns a byte-swapped representation of this APInt Value.
```

<a id="sym-1912750"></a>

## llvm::APInt::roundToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1455 · prototype

```
double llvm::APInt::roundToDouble(bool isSigned) const
```

Комментарий исходника

```
\brief Converts this APInt to a double value.
```

<a id="sym-1912751"></a>

## llvm::APInt::roundToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1458 · function

```
double llvm::APInt::roundToDouble() const
```

Возвращает результат roundToDouble с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1458–1458

```
1458 Возвращает roundToDouble(false)
```

<a id="sym-1912752"></a>

## llvm::APInt::signedRoundToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1461 · function

```
double llvm::APInt::signedRoundToDouble() const
```

Возвращает результат roundToDouble с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1461–1461

```
1461 Возвращает roundToDouble(true)
```

<a id="sym-1912753"></a>

## llvm::APInt::bitsToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1468 · function

```
double llvm::APInt::bitsToDouble() const
```

AST · строки 1468–1475

```
1469 Объявляет — union { uint64_t I; double D; } T;
1473 Записывает в T.I значение (isSingleWord() ? VAL : pVal[0])
1474 Возвращает T.D
```

<a id="sym-1912754"></a>

## llvm::APInt::bitsToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1482 · function

```
float llvm::APInt::bitsToFloat() const
```

AST · строки 1482–1489

```
1483 Объявляет — union { unsigned I; float F; } T;
1487 Записывает в T.I значение unsigned((isSingleWord() ? VAL : pVal[0]))
1488 Возвращает T.F
```

<a id="sym-1912755"></a>

## llvm::APInt::doubleToBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1495 · function

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::doubleToBits(double V)
```

AST · строки 1495–1502

```
1496 Объявляет — union { uint64_t I; double D; } T;
1500 Записывает в T.D значение V
1501 Возвращает APInt(sizeof T * CHAR_BIT, T.I)
```

<a id="sym-1912756"></a>

## llvm::APInt::floatToBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1508 · function

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::floatToBits(float V)
```

AST · строки 1508–1515

```
1509 Объявляет — union { unsigned I; float F; } T;
1513 Записывает в T.F значение V
1514 Возвращает APInt(sizeof T * CHAR_BIT, T.I)
```

<a id="sym-1912757"></a>

## llvm::APInt::logBase2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1522 · function

```
unsigned llvm::APInt::logBase2() const
```

AST · строки 1522–1522

```
1522 Возвращает BitWidth - 1 - countLeadingZeros()
```

<a id="sym-1912758"></a>

## llvm::APInt::ceilLogBase2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1525 · function

```
unsigned llvm::APInt::ceilLogBase2() const
```

AST · строки 1525–1527

```
1526 Возвращает BitWidth - (*this - 1).countLeadingZeros()
```

<a id="sym-1912759"></a>

## llvm::APInt::nearestLogBase2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1538 · function

```
unsigned llvm::APInt::nearestLogBase2() const
```

AST · строки 1538–1556

```
1542 Если (BitWidth == 1)
1543   Возвращает VAL - 1
1546 Если (!getBoolValue())
1547   Возвращает UINT32_MAX
1554 Объявляет — unsigned lg = logBase2();
1555 Возвращает lg + unsigned((*this)[lg - 1])
```

<a id="sym-1912760"></a>

## llvm::APInt::exactLogBase2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1560 · function

```
int32_t llvm::APInt::exactLogBase2() const
```

AST · строки 1560–1564

```
1561 Если (!isPowerOf2())
1562   Возвращает -1
1563 Возвращает logBase2()
```

<a id="sym-1912761"></a>

## llvm::APInt::sqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1567 · prototype

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::sqrt() const
```

Комментарий исходника

```
\brief Compute the square root
```

<a id="sym-1912762"></a>

## llvm::APInt::abs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1572 · function

```
APInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APInt::abs() const
```

AST · строки 1572–1576

```
1573 Если (isNegative())
1574   Возвращает -(*this)
1575 Возвращает *this
```

<a id="sym-1912763"></a>

## llvm::APInt::multiplicativeInverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1579 · prototype

```
APInt llvm::APInt::multiplicativeInverse(const APInt & modulo) const
```

Комментарий исходника

```
\returns the multiplicative inverse for a given modulo.
```

<a id="sym-1912764"></a>

## llvm::APInt::magic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1587 · prototype

```
ms llvm::APInt::magic() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912765"></a>

## llvm::APInt::magicu

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1591 · prototype

```
mu llvm::APInt::magicu(unsigned LeadingZeros=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1912766"></a>

## llvm::APInt::tcSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1605 · prototype

```
void llvm::APInt::tcSet(integerPart *,integerPart,unsigned int)
```

Комментарий исходника

```
Sets the least significant part of a bignum to the input value, and zeroes
out higher parts.
```

<a id="sym-1912767"></a>

## llvm::APInt::tcAssign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1608 · prototype

```
void llvm::APInt::tcAssign(integerPart *,const integerPart *,unsigned int)
```

Комментарий исходника

```
Assign one bignum to another.
```

<a id="sym-1912768"></a>

## llvm::APInt::tcIsZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1611 · prototype

```
bool llvm::APInt::tcIsZero(const integerPart *,unsigned int)
```

Комментарий исходника

```
Returns true if a bignum is zero, false otherwise.
```

<a id="sym-1912769"></a>

## llvm::APInt::tcExtractBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1614 · prototype

```
int llvm::APInt::tcExtractBit(const integerPart *,unsigned int bit)
```

Комментарий исходника

```
Extract the given bit of a bignum; returns 0 or 1.  Zero-based.
```

<a id="sym-1912770"></a>

## llvm::APInt::tcExtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1620 · prototype

```
void llvm::APInt::tcExtract(integerPart *,unsigned int dstCount,const integerPart *,unsigned int srcBits,unsigned int srcLSB)
```

Комментарий исходника

```
Copy the bit vector of width srcBITS from SRC, starting at bit srcLSB, to
DST, of dstCOUNT parts, such that the bit srcLSB becomes the least
significant bit of DST.  All high bits above srcBITS in DST are
zero-filled.
```

<a id="sym-1912771"></a>

## llvm::APInt::tcSetBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1625 · prototype

```
void llvm::APInt::tcSetBit(integerPart *,unsigned int bit)
```

Комментарий исходника

```
Set the given bit of a bignum.  Zero-based.
```

<a id="sym-1912772"></a>

## llvm::APInt::tcClearBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1628 · prototype

```
void llvm::APInt::tcClearBit(integerPart *,unsigned int bit)
```

Комментарий исходника

```
Clear the given bit of a bignum.  Zero-based.
```

<a id="sym-1912773"></a>

## llvm::APInt::tcLSB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1632 · prototype

```
unsigned int llvm::APInt::tcLSB(const integerPart *,unsigned int)
```

Комментарий исходника

```
Returns the bit number of the least or most significant set bit of a
number.  If the input number has no bits set -1U is returned.
```

<a id="sym-1912774"></a>

## llvm::APInt::tcMSB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1633 · prototype

```
unsigned int llvm::APInt::tcMSB(const integerPart * parts,unsigned int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912775"></a>

## llvm::APInt::tcNegate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1636 · prototype

```
void llvm::APInt::tcNegate(integerPart *,unsigned int)
```

Комментарий исходника

```
Negate a bignum in-place.
```

<a id="sym-1912776"></a>

## llvm::APInt::tcAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1639 · prototype

```
integerPart llvm::APInt::tcAdd(integerPart *,const integerPart *,integerPart carry,unsigned)
```

Комментарий исходника

```
DST += RHS + CARRY where CARRY is zero or one.  Returns the carry flag.
```

<a id="sym-1912777"></a>

## llvm::APInt::tcSubtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1643 · prototype

```
integerPart llvm::APInt::tcSubtract(integerPart *,const integerPart *,integerPart carry,unsigned)
```

Комментарий исходника

```
DST -= RHS + CARRY where CARRY is zero or one. Returns the carry flag.
```

<a id="sym-1912778"></a>

## llvm::APInt::tcMultiplyPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1656 · prototype

```
int llvm::APInt::tcMultiplyPart(integerPart * dst,const integerPart * src,integerPart multiplier,integerPart carry,unsigned int srcParts,unsigned int dstParts,bool add)
```

Комментарий исходника

```
DST += SRC * MULTIPLIER + PART   if add is true
DST  = SRC * MULTIPLIER + PART   if add is false

Requires 0 <= DSTPARTS <= SRCPARTS + 1.  If DST overlaps SRC they must
start at the same point, i.e. DST == SRC.

If DSTPARTS == SRC_PARTS + 1 no overflow occurs and zero is returned.
Otherwise DST is filled with the least significant DSTPARTS parts of the
result, and if all of the omitted higher parts were zero return zero,
otherwise overflow occurred and return one.
```

<a id="sym-1912779"></a>

## llvm::APInt::tcMultiply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1665 · prototype

```
int llvm::APInt::tcMultiply(integerPart *,const integerPart *,const integerPart *,unsigned)
```

Комментарий исходника

```
DST = LHS * RHS, where DST has the same width as the operands and is
filled with the least significant parts of the result.  Returns one if
overflow occurred, otherwise zero.  DST must be disjoint from both
operands.
```

<a id="sym-1912780"></a>

## llvm::APInt::tcFullMultiply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1671 · prototype

```
unsigned int llvm::APInt::tcFullMultiply(integerPart *,const integerPart *,const integerPart *,unsigned,unsigned)
```

Комментарий исходника

```
DST = LHS * RHS, where DST has width the sum of the widths of the
operands.  No overflow occurs.  DST must be disjoint from both
operands. Returns the number of parts required to hold the result.
```

<a id="sym-1912781"></a>

## llvm::APInt::tcDivide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1683 · prototype

```
int llvm::APInt::tcDivide(integerPart * lhs,const integerPart * rhs,integerPart * remainder,integerPart * scratch,unsigned int parts)
```

Комментарий исходника

```
If RHS is zero LHS and REMAINDER are left unchanged, return one.
Otherwise set LHS to LHS / RHS with the fractional part discarded, set
REMAINDER to the remainder, return zero.  i.e.

OLD_LHS = RHS * LHS + REMAINDER

SCRATCH is a bignum of the same size as the operands and result for use by
the routine; its contents need not be initialized and are destroyed.  LHS,
REMAINDER and SCRATCH must be distinct.
```

<a id="sym-1912782"></a>

## llvm::APInt::tcShiftLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1689 · prototype

```
void llvm::APInt::tcShiftLeft(integerPart *,unsigned int parts,unsigned int count)
```

Комментарий исходника

```
Shift a bignum left COUNT bits.  Shifted in bits are zero.  There are no
restrictions on COUNT.
```

<a id="sym-1912783"></a>

## llvm::APInt::tcShiftRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1694 · prototype

```
void llvm::APInt::tcShiftRight(integerPart *,unsigned int parts,unsigned int count)
```

Комментарий исходника

```
Shift a bignum right COUNT bits.  Shifted in bits are zero.  There are no
restrictions on COUNT.
```

<a id="sym-1912784"></a>

## llvm::APInt::tcAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1698 · prototype

```
void llvm::APInt::tcAnd(integerPart *,const integerPart *,unsigned int)
```

Комментарий исходника

```
The obvious AND, OR and XOR and complement operations.
```

<a id="sym-1912785"></a>

## llvm::APInt::tcOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1699 · prototype

```
void llvm::APInt::tcOr(integerPart *,const integerPart *,unsigned int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912786"></a>

## llvm::APInt::tcXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1700 · prototype

```
void llvm::APInt::tcXor(integerPart *,const integerPart *,unsigned int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912787"></a>

## llvm::APInt::tcComplement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1701 · prototype

```
void llvm::APInt::tcComplement(integerPart *,unsigned int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1912788"></a>

## llvm::APInt::tcCompare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1704 · prototype

```
int llvm::APInt::tcCompare(const integerPart *,const integerPart *,unsigned int)
```

Комментарий исходника

```
Comparison (unsigned) of two bignums.
```

<a id="sym-1912789"></a>

## llvm::APInt::tcIncrement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1707 · prototype

```
integerPart llvm::APInt::tcIncrement(integerPart *,unsigned int)
```

Комментарий исходника

```
Increment a bignum in-place.  Return the carry flag.
```

<a id="sym-1912790"></a>

## llvm::APInt::tcDecrement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1710 · prototype

```
integerPart llvm::APInt::tcDecrement(integerPart *,unsigned int)
```

Комментарий исходника

```
Decrement a bignum in-place.  Return the borrow flag.
```

<a id="sym-1912791"></a>

## llvm::APInt::tcSetLeastSignificantBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1713 · prototype

```
void llvm::APInt::tcSetLeastSignificantBits(integerPart *,unsigned int,unsigned int bits)
```

Комментарий исходника

```
Set the least significant BITS and clear the rest.
```

<a id="sym-1912792"></a>

## llvm::APInt::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1717 · prototype

```
void llvm::APInt::dump() const
```

Комментарий исходника

```
\brief debug method
```

<a id="sym-1912793"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1735 · function

```
bool llvm::operator ==(uint64_t V1,const APInt & V2)
```

Результат определяет оператор == для левого операнда V2 и правого операнда V1.

AST · строки 1735–1735

```
1735 Возвращает V2 == V1
```

<a id="sym-1912794"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1737 · function

```
bool llvm::operator !=(uint64_t V1,const APInt & V2)
```

Результат определяет оператор != для левого операнда V2 и правого операнда V1.

AST · строки 1737–1737

```
1737 Возвращает V2 != V1
```

<a id="sym-1912795"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1739 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const APInt & I)
```

Границы Ctags · строки 1739–1742

```
1740 Вызывает I.print(OS, true)
1741 Возвращает OS
```

<a id="sym-1912796"></a>

## llvm::APIntOps::smin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1747 · function

```
APInt llvm::APIntOps::smin(const APInt & A,const APInt & B)
```

AST · строки 1747–1747

```
1747 Возвращает A.slt(B) ? A : B
```

<a id="sym-1912797"></a>

## llvm::APIntOps::smax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1750 · function

```
APInt llvm::APIntOps::smax(const APInt & A,const APInt & B)
```

AST · строки 1750–1750

```
1750 Возвращает A.sgt(B) ? A : B
```

<a id="sym-1912798"></a>

## llvm::APIntOps::umin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1753 · function

```
APInt llvm::APIntOps::umin(const APInt & A,const APInt & B)
```

AST · строки 1753–1753

```
1753 Возвращает A.ult(B) ? A : B
```

<a id="sym-1912799"></a>

## llvm::APIntOps::umax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1756 · function

```
APInt llvm::APIntOps::umax(const APInt & A,const APInt & B)
```

AST · строки 1756–1756

```
1756 Возвращает A.ugt(B) ? A : B
```

<a id="sym-1912800"></a>

## llvm::APIntOps::isIntN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1759 · function

```
bool llvm::APIntOps::isIntN(unsigned N,const APInt & APIVal)
```

Возвращает результат APIVal.isIntN с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1759–1759

```
1759 Возвращает APIVal.isIntN(N)
```

<a id="sym-1912801"></a>

## llvm::APIntOps::isSignedIntN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1762 · function

```
bool llvm::APIntOps::isSignedIntN(unsigned N,const APInt & APIVal)
```

Возвращает результат APIVal.isSignedIntN с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1762–1764

```
1763 Возвращает APIVal.isSignedIntN(N)
```

<a id="sym-1912802"></a>

## llvm::APIntOps::isMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1768 · function

```
bool llvm::APIntOps::isMask(unsigned numBits,const APInt & APIVal)
```

AST · строки 1768–1771

```
1769 Возвращает numBits <= APIVal.getBitWidth() && APIVal == APInt::getLowBitsSet(APIVal.getBitWidth(), numBits)
```

<a id="sym-1912803"></a>

## llvm::APIntOps::isShiftedMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1775 · function

```
bool llvm::APIntOps::isShiftedMask(unsigned numBits,const APInt & APIVal)
```

AST · строки 1775–1777

```
1776 Возвращает isMask(numBits, (APIVal - APInt(numBits, 1)) | APIVal)
```

<a id="sym-1912804"></a>

## llvm::APIntOps::byteSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1780 · function

```
APInt llvm::APIntOps::byteSwap(const APInt & APIVal)
```

Возвращает результат APIVal.byteSwap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1780–1780

```
1780 Возвращает APIVal.byteSwap()
```

<a id="sym-1912805"></a>

## llvm::APIntOps::logBase2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1783 · function

```
unsigned llvm::APIntOps::logBase2(const APInt & APIVal)
```

Возвращает результат APIVal.logBase2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1783–1783

```
1783 Возвращает APIVal.logBase2()
```

<a id="sym-1912806"></a>

## llvm::APIntOps::GreatestCommonDivisor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1791 · prototype

```
APInt llvm::APIntOps::GreatestCommonDivisor(const APInt & Val1,const APInt & Val2)
```

Комментарий исходника

```
\brief Compute GCD of two APInt values.

This function returns the greatest common divisor of the two APInt values
using Euclid's algorithm.

\returns the greatest common divisor of Val1 and Val2
```

<a id="sym-1912807"></a>

## llvm::APIntOps::RoundAPIntToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1796 · function

```
double llvm::APIntOps::RoundAPIntToDouble(const APInt & APIVal)
```

Возвращает результат APIVal.roundToDouble без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1796–1798

```
1797 Возвращает APIVal.roundToDouble()
```

<a id="sym-1912808"></a>

## llvm::APIntOps::RoundSignedAPIntToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1803 · function

```
double llvm::APIntOps::RoundSignedAPIntToDouble(const APInt & APIVal)
```

Возвращает результат APIVal.signedRoundToDouble без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1803–1805

```
1804 Возвращает APIVal.signedRoundToDouble()
```

<a id="sym-1912809"></a>

## llvm::APIntOps::RoundAPIntToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1808 · function

```
float llvm::APIntOps::RoundAPIntToFloat(const APInt & APIVal)
```

AST · строки 1808–1810

```
1809 Возвращает float(RoundAPIntToDouble(APIVal))
```

<a id="sym-1912810"></a>

## llvm::APIntOps::RoundSignedAPIntToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1815 · function

```
float llvm::APIntOps::RoundSignedAPIntToFloat(const APInt & APIVal)
```

AST · строки 1815–1817

```
1816 Возвращает float(APIVal.signedRoundToDouble())
```

<a id="sym-1912811"></a>

## llvm::APIntOps::RoundDoubleToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1822 · prototype

```
APInt llvm::APIntOps::RoundDoubleToAPInt(double Double,unsigned width)
```

Комментарий исходника

```
\brief Converts the given double value into a APInt.

This function convert a double value to an APInt value.
```

<a id="sym-1912812"></a>

## llvm::APIntOps::RoundFloatToAPInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1827 · function

```
APInt llvm::APIntOps::RoundFloatToAPInt(float Float,unsigned width)
```

AST · строки 1827–1829

```
1828 Возвращает RoundDoubleToAPInt(double(Float), width)
```

<a id="sym-1912813"></a>

## llvm::APIntOps::ashr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1834 · function

```
APInt llvm::APIntOps::ashr(const APInt & LHS,unsigned shiftAmt)
```

Возвращает результат LHS.ashr с аргументами shiftAmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1834–1836

```
1835 Возвращает LHS.ashr(shiftAmt)
```

<a id="sym-1912814"></a>

## llvm::APIntOps::lshr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1841 · function

```
APInt llvm::APIntOps::lshr(const APInt & LHS,unsigned shiftAmt)
```

Возвращает результат LHS.lshr с аргументами shiftAmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1841–1843

```
1842 Возвращает LHS.lshr(shiftAmt)
```

<a id="sym-1912815"></a>

## llvm::APIntOps::shl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1848 · function

```
APInt llvm::APIntOps::shl(const APInt & LHS,unsigned shiftAmt)
```

Возвращает результат LHS.shl с аргументами shiftAmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1848–1850

```
1849 Возвращает LHS.shl(shiftAmt)
```

<a id="sym-1912816"></a>

## llvm::APIntOps::sdiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1855 · function

```
APInt llvm::APIntOps::sdiv(const APInt & LHS,const APInt & RHS)
```

Возвращает результат LHS.sdiv с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1855–1855

```
1855 Возвращает LHS.sdiv(RHS)
```

<a id="sym-1912817"></a>

## llvm::APIntOps::udiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1860 · function

```
APInt llvm::APIntOps::udiv(const APInt & LHS,const APInt & RHS)
```

Возвращает результат LHS.udiv с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1860–1860

```
1860 Возвращает LHS.udiv(RHS)
```

<a id="sym-1912818"></a>

## llvm::APIntOps::srem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1865 · function

```
APInt llvm::APIntOps::srem(const APInt & LHS,const APInt & RHS)
```

Возвращает результат LHS.srem с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1865–1865

```
1865 Возвращает LHS.srem(RHS)
```

<a id="sym-1912819"></a>

## llvm::APIntOps::urem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1870 · function

```
APInt llvm::APIntOps::urem(const APInt & LHS,const APInt & RHS)
```

Возвращает результат LHS.urem с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1870–1870

```
1870 Возвращает LHS.urem(RHS)
```

<a id="sym-1912820"></a>

## llvm::APIntOps::mul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1875 · function

```
APInt llvm::APIntOps::mul(const APInt & LHS,const APInt & RHS)
```

AST · строки 1875–1875

```
1875 Возвращает LHS * RHS
```

<a id="sym-1912821"></a>

## llvm::APIntOps::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1880 · function

```
APInt llvm::APIntOps::add(const APInt & LHS,const APInt & RHS)
```

AST · строки 1880–1880

```
1880 Возвращает LHS + RHS
```

<a id="sym-1912822"></a>

## llvm::APIntOps::sub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1885 · function

```
APInt llvm::APIntOps::sub(const APInt & LHS,const APInt & RHS)
```

AST · строки 1885–1885

```
1885 Возвращает LHS - RHS
```

<a id="sym-1912823"></a>

## llvm::APIntOps::And

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1891 · function

```
APInt llvm::APIntOps::And(const APInt & LHS,const APInt & RHS)
```

AST · строки 1891–1891

```
1891 Возвращает LHS & RHS
```

<a id="sym-1912824"></a>

## llvm::APIntOps::Or

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1896 · function

```
APInt llvm::APIntOps::Or(const APInt & LHS,const APInt & RHS)
```

AST · строки 1896–1896

```
1896 Возвращает LHS | RHS
```

<a id="sym-1912825"></a>

## llvm::APIntOps::Xor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1901 · function

```
APInt llvm::APIntOps::Xor(const APInt & LHS,const APInt & RHS)
```

AST · строки 1901–1901

```
1901 Возвращает LHS ^ RHS
```

<a id="sym-1912826"></a>

## llvm::APIntOps::Not

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1906 · function

```
APInt llvm::APIntOps::Not(const APInt & APIVal)
```

AST · строки 1906–1906

```
1906 Возвращает ~APIVal
```

<a id="sym-1912827"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APInt.h, строка 1912 · prototype

```
hash_code llvm::hash_value(const APInt & Arg)
```

Комментарий исходника

```
See friend declaration above. This additional declaration is required in
order to compile LLVM with IBM xlC compiler.
```

<a id="sym-1912828"></a>

## llvm::APSInt::APSInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 26 · function

```
llvm::APSInt::APSInt()
```

AST · строки 26–26

```
26 Инициализирует — : IsUnsigned(false)
26 Пустое тело функции.
```

<a id="sym-1912829"></a>

## llvm::APSInt::APSInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 30 · function

```
llvm::APSInt::APSInt(uint32_t BitWidth,bool isUnsigned=true)
```

AST · строки 30–31

```
31 Инициализирует — : APInt(BitWidth, 0), IsUnsigned(isUnsigned)
31 Пустое тело функции.
```

<a id="sym-1912830"></a>

## llvm::APSInt::APSInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 33 · function

```
llvm::APSInt::APSInt(APInt I,bool isUnsigned=true)
```

AST · строки 33–34

```
34 Инициализирует — : APInt(std::move(I)), IsUnsigned(isUnsigned)
34 Пустое тело функции.
```

<a id="sym-1912831"></a>

## llvm::APSInt::APSInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 43 · prototype

```
llvm::APSInt::APSInt(StringRef Str)
```

Комментарий исходника

```
Construct an APSInt from a string representation.

This constructor interprets the string \p Str using the radix of 10.
The interpretation stops at the end of the string. The bit width of the
constructed APSInt is determined automatically.

\param Str the string to be interpreted.
```

<a id="sym-1912832"></a>

## llvm::APSInt::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 45 · function

```
APSInt & llvm::APSInt::operator =(APInt RHS)
```

Границы Ctags · строки 45–49

```
47 Вызывает APInt::operator=(std::move(RHS))
48 Возвращает *this
```

<a id="sym-1912833"></a>

## llvm::APSInt::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 51 · function

```
APSInt & llvm::APSInt::operator =(uint64_t RHS)
```

Границы Ctags · строки 51–55

```
53 Вызывает APInt::operator=(RHS)
54 Возвращает *this
```

<a id="sym-1912834"></a>

## llvm::APSInt::isSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 58 · function

```
bool llvm::APSInt::isSigned() const
```

Возвращает результат применения оператора ! к IsUnsigned.

AST · строки 58–58

```
58 Возвращает !IsUnsigned
```

<a id="sym-1912835"></a>

## llvm::APSInt::isUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 59 · function

```
bool llvm::APSInt::isUnsigned() const
```

AST · строки 59–59

```
59 Возвращает IsUnsigned
```

<a id="sym-1912836"></a>

## llvm::APSInt::setIsUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 60 · function

```
void llvm::APSInt::setIsUnsigned(bool Val)
```

Выполняет присваивание IsUnsigned из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в IsUnsigned значение Val
```

<a id="sym-1912837"></a>

## llvm::APSInt::setIsSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 61 · function

```
void llvm::APSInt::setIsSigned(bool Val)
```

AST · строки 61–61

```
61 Записывает в IsUnsigned значение !Val
```

<a id="sym-1912838"></a>

## llvm::APSInt::toString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 64 · function

```
void llvm::APSInt::toString(SmallVectorImpl<char> & Str,unsigned Radix=10) const
```

AST · строки 64–66

```
65 Вызывает APInt::toString(Str, Radix, isSigned())
```

<a id="sym-1912839"></a>

## llvm::APSInt::toString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 69 · function

```
std::string llvm::APSInt::toString(unsigned Radix) const
```

AST · строки 69–71

```
70 Возвращает APInt::toString(Radix, isSigned())
```

<a id="sym-1912840"></a>

## llvm::APSInt::getExtValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 75 · function

```
int64_t llvm::APSInt::getExtValue() const
```

AST · строки 75–78

```
76 Вызывает assert(getMinSignedBits() <= 64 && "Too many bits for int64_t")
77 Возвращает isSigned() ? getSExtValue() : getZExtValue()
```

<a id="sym-1912841"></a>

## llvm::APSInt::trunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 80 · function

```
APSInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APSInt::trunc(uint32_t width) const
```

AST · строки 80–82

```
81 Возвращает APSInt(APInt::trunc(width), IsUnsigned)
```

<a id="sym-1912842"></a>

## llvm::APSInt::extend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 84 · function

```
APSInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APSInt::extend(uint32_t width) const
```

AST · строки 84–89

```
85 Если (IsUnsigned)
86   Возвращает APSInt(zext(width), IsUnsigned)
87 Иначе
88   Возвращает APSInt(sext(width), IsUnsigned)
```

<a id="sym-1912843"></a>

## llvm::APSInt::extOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 91 · function

```
APSInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APSInt::extOrTrunc(uint32_t width) const
```

AST · строки 91–96

```
92 Если (IsUnsigned)
93   Возвращает APSInt(zextOrTrunc(width), IsUnsigned)
94 Иначе
95   Возвращает APSInt(sextOrTrunc(width), IsUnsigned)
```

<a id="sym-1912844"></a>

## llvm::APSInt::operator %=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 98 · function

```
const APSInt & llvm::APSInt::operator %=(const APSInt & RHS)
```

Границы Ctags · строки 98–105

```
99 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
100 Если (IsUnsigned)
101   Записывает в *this значение urem(RHS)
102 Иначе
103   Записывает в *this значение srem(RHS)
104 Возвращает *this
```

<a id="sym-1912845"></a>

## llvm::APSInt::operator /=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 106 · function

```
const APSInt & llvm::APSInt::operator /=(const APSInt & RHS)
```

Границы Ctags · строки 106–113

```
107 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
108 Если (IsUnsigned)
109   Записывает в *this значение udiv(RHS)
110 Иначе
111   Записывает в *this значение sdiv(RHS)
112 Возвращает *this
```

<a id="sym-1912846"></a>

## llvm::APSInt::operator %

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 114 · function

```
APSInt llvm::APSInt::operator %(const APSInt & RHS) const
```

AST · строки 114–117

```
115 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
116 Возвращает IsUnsigned ? APSInt(urem(RHS), true) : APSInt(srem(RHS), false)
```

<a id="sym-1912847"></a>

## llvm::APSInt::operator /

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 118 · function

```
APSInt llvm::APSInt::operator /(const APSInt & RHS) const
```

AST · строки 118–121

```
119 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
120 Возвращает IsUnsigned ? APSInt(udiv(RHS), true) : APSInt(sdiv(RHS), false)
```

<a id="sym-1912848"></a>

## llvm::APSInt::operator >>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 123 · function

```
APSInt llvm::APSInt::operator >>(unsigned Amt) const
```

AST · строки 123–125

```
124 Возвращает IsUnsigned ? APSInt(lshr(Amt), true) : APSInt(ashr(Amt), false)
```

<a id="sym-1912849"></a>

## llvm::APSInt::operator >>=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 126 · function

```
APSInt & llvm::APSInt::operator >>=(unsigned Amt)
```

Границы Ctags · строки 126–129

```
127 Записывает в *this значение *this >> Amt
128 Возвращает *this
```

<a id="sym-1912850"></a>

## llvm::APSInt::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 131 · function

```
bool llvm::APSInt::operator <(const APSInt & RHS) const
```

AST · строки 131–134

```
132 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
133 Возвращает IsUnsigned ? ult(RHS) : slt(RHS)
```

<a id="sym-1912851"></a>

## llvm::APSInt::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 135 · function

```
bool llvm::APSInt::operator >(const APSInt & RHS) const
```

AST · строки 135–138

```
136 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
137 Возвращает IsUnsigned ? ugt(RHS) : sgt(RHS)
```

<a id="sym-1912852"></a>

## llvm::APSInt::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 139 · function

```
bool llvm::APSInt::operator <=(const APSInt & RHS) const
```

AST · строки 139–142

```
140 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
141 Возвращает IsUnsigned ? ule(RHS) : sle(RHS)
```

<a id="sym-1912853"></a>

## llvm::APSInt::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 143 · function

```
bool llvm::APSInt::operator >=(const APSInt & RHS) const
```

AST · строки 143–146

```
144 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
145 Возвращает IsUnsigned ? uge(RHS) : sge(RHS)
```

<a id="sym-1912854"></a>

## llvm::APSInt::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 147 · function

```
bool llvm::APSInt::operator ==(const APSInt & RHS) const
```

AST · строки 147–150

```
148 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
149 Возвращает eq(RHS)
```

<a id="sym-1912855"></a>

## llvm::APSInt::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 151 · function

```
bool llvm::APSInt::operator !=(const APSInt & RHS) const
```

AST · строки 151–153

```
152 Возвращает !((*this) == RHS)
```

<a id="sym-1912856"></a>

## llvm::APSInt::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 155 · function

```
bool llvm::APSInt::operator ==(int64_t RHS) const
```

AST · строки 155–157

```
156 Возвращает compareValues(*this, get(RHS)) == 0
```

<a id="sym-1912857"></a>

## llvm::APSInt::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 158 · function

```
bool llvm::APSInt::operator !=(int64_t RHS) const
```

AST · строки 158–160

```
159 Возвращает compareValues(*this, get(RHS)) != 0
```

<a id="sym-1912858"></a>

## llvm::APSInt::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 161 · function

```
bool llvm::APSInt::operator <=(int64_t RHS) const
```

AST · строки 161–163

```
162 Возвращает compareValues(*this, get(RHS)) <= 0
```

<a id="sym-1912859"></a>

## llvm::APSInt::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 164 · function

```
bool llvm::APSInt::operator >=(int64_t RHS) const
```

AST · строки 164–166

```
165 Возвращает compareValues(*this, get(RHS)) >= 0
```

<a id="sym-1912860"></a>

## llvm::APSInt::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 167 · function

```
bool llvm::APSInt::operator <(int64_t RHS) const
```

AST · строки 167–169

```
168 Возвращает compareValues(*this, get(RHS)) < 0
```

<a id="sym-1912861"></a>

## llvm::APSInt::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 170 · function

```
bool llvm::APSInt::operator >(int64_t RHS) const
```

AST · строки 170–172

```
171 Возвращает compareValues(*this, get(RHS)) > 0
```

<a id="sym-1912862"></a>

## llvm::APSInt::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 177 · function

```
APSInt llvm::APSInt::operator <<(unsigned Bits) const
```

AST · строки 177–179

```
178 Возвращает APSInt(static_cast<const APInt&>(*this) << Bits, IsUnsigned)
```

<a id="sym-1912863"></a>

## llvm::APSInt::operator <<=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 180 · function

```
APSInt & llvm::APSInt::operator <<=(unsigned Amt)
```

Границы Ctags · строки 180–183

```
181 Записывает в *this значение *this << Amt
182 Возвращает *this
```

<a id="sym-1912864"></a>

## llvm::APSInt::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 185 · function

```
APSInt & llvm::APSInt::operator ++()
```

Границы Ctags · строки 185–188

```
186 Операция — ++(static_cast<APInt&>(*this))
187 Возвращает *this
```

<a id="sym-1912865"></a>

## llvm::APSInt::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 189 · function

```
APSInt & llvm::APSInt::operator --()
```

Границы Ctags · строки 189–192

```
190 Операция — --(static_cast<APInt&>(*this))
191 Возвращает *this
```

<a id="sym-1912866"></a>

## llvm::APSInt::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 193 · function

```
APSInt llvm::APSInt::operator ++(int)
```

AST · строки 193–195

```
194 Возвращает APSInt(++static_cast<APInt&>(*this), IsUnsigned)
```

<a id="sym-1912867"></a>

## llvm::APSInt::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 196 · function

```
APSInt llvm::APSInt::operator --(int)
```

AST · строки 196–198

```
197 Возвращает APSInt(--static_cast<APInt&>(*this), IsUnsigned)
```

<a id="sym-1912868"></a>

## llvm::APSInt::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 199 · function

```
APSInt llvm::APSInt::operator -() const
```

AST · строки 199–201

```
200 Возвращает APSInt(-static_cast<const APInt&>(*this), IsUnsigned)
```

<a id="sym-1912869"></a>

## llvm::APSInt::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 202 · function

```
APSInt & llvm::APSInt::operator +=(const APSInt & RHS)
```

Границы Ctags · строки 202–206

```
203 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
204 Обновляет static_cast<APInt&>(*this) операцией += с RHS
205 Возвращает *this
```

<a id="sym-1912870"></a>

## llvm::APSInt::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 207 · function

```
APSInt & llvm::APSInt::operator -=(const APSInt & RHS)
```

Границы Ctags · строки 207–211

```
208 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
209 Обновляет static_cast<APInt&>(*this) операцией -= с RHS
210 Возвращает *this
```

<a id="sym-1912871"></a>

## llvm::APSInt::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 212 · function

```
APSInt & llvm::APSInt::operator *=(const APSInt & RHS)
```

Границы Ctags · строки 212–216

```
213 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
214 Обновляет static_cast<APInt&>(*this) операцией *= с RHS
215 Возвращает *this
```

<a id="sym-1912872"></a>

## llvm::APSInt::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 217 · function

```
APSInt & llvm::APSInt::operator &=(const APSInt & RHS)
```

Границы Ctags · строки 217–221

```
218 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
219 Обновляет static_cast<APInt&>(*this) операцией &= с RHS
220 Возвращает *this
```

<a id="sym-1912873"></a>

## llvm::APSInt::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 222 · function

```
APSInt & llvm::APSInt::operator |=(const APSInt & RHS)
```

Границы Ctags · строки 222–226

```
223 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
224 Обновляет static_cast<APInt&>(*this) операцией |= с RHS
225 Возвращает *this
```

<a id="sym-1912874"></a>

## llvm::APSInt::operator ^=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 227 · function

```
APSInt & llvm::APSInt::operator ^=(const APSInt & RHS)
```

Границы Ctags · строки 227–231

```
228 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
229 Обновляет static_cast<APInt&>(*this) операцией ^= с RHS
230 Возвращает *this
```

<a id="sym-1912875"></a>

## llvm::APSInt::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 233 · function

```
APSInt llvm::APSInt::operator &(const APSInt & RHS) const
```

AST · строки 233–236

```
234 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
235 Возвращает APSInt(static_cast<const APInt&>(*this) & RHS, IsUnsigned)
```

<a id="sym-1912876"></a>

## llvm::APSInt::And

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 237 · function

```
APSInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APSInt::And(const APSInt & RHS) const
```

AST с фрагментами · строки 237–239

```
238 Возвращает this->operator&(RHS)
```

<a id="sym-1912877"></a>

## llvm::APSInt::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 241 · function

```
APSInt llvm::APSInt::operator |(const APSInt & RHS) const
```

AST · строки 241–244

```
242 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
243 Возвращает APSInt(static_cast<const APInt&>(*this) | RHS, IsUnsigned)
```

<a id="sym-1912878"></a>

## llvm::APSInt::Or

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 245 · function

```
APSInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APSInt::Or(const APSInt & RHS) const
```

AST с фрагментами · строки 245–247

```
246 Возвращает this->operator|(RHS)
```

<a id="sym-1912879"></a>

## llvm::APSInt::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 250 · function

```
APSInt llvm::APSInt::operator ^(const APSInt & RHS) const
```

AST · строки 250–253

```
251 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
252 Возвращает APSInt(static_cast<const APInt&>(*this) ^ RHS, IsUnsigned)
```

<a id="sym-1912880"></a>

## llvm::APSInt::Xor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 254 · function

```
APSInt LLVM_ATTRIBUTE_UNUSED_RESULT llvm::APSInt::Xor(const APSInt & RHS) const
```

AST с фрагментами · строки 254–256

```
255 Возвращает this->operator^(RHS)
```

<a id="sym-1912881"></a>

## llvm::APSInt::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 258 · function

```
APSInt llvm::APSInt::operator *(const APSInt & RHS) const
```

AST · строки 258–261

```
259 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
260 Возвращает APSInt(static_cast<const APInt&>(*this) * RHS, IsUnsigned)
```

<a id="sym-1912882"></a>

## llvm::APSInt::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 262 · function

```
APSInt llvm::APSInt::operator +(const APSInt & RHS) const
```

AST · строки 262–265

```
263 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
264 Возвращает APSInt(static_cast<const APInt&>(*this) + RHS, IsUnsigned)
```

<a id="sym-1912883"></a>

## llvm::APSInt::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 266 · function

```
APSInt llvm::APSInt::operator -(const APSInt & RHS) const
```

AST · строки 266–269

```
267 Вызывает assert(IsUnsigned == RHS.IsUnsigned && "Signedness mismatch!")
268 Возвращает APSInt(static_cast<const APInt&>(*this) - RHS, IsUnsigned)
```

<a id="sym-1912884"></a>

## llvm::APSInt::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 270 · function

```
APSInt llvm::APSInt::operator ~() const
```

AST · строки 270–272

```
271 Возвращает APSInt(~static_cast<const APInt&>(*this), IsUnsigned)
```

<a id="sym-1912885"></a>

## llvm::APSInt::getMaxValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 276 · function

```
APSInt llvm::APSInt::getMaxValue(uint32_t numBits,bool Unsigned)
```

AST · строки 276–279

```
277 Возвращает APSInt(Unsigned ? APInt::getMaxValue(numBits) : APInt::getSignedMaxValue(numBits), Unsigned)
```

<a id="sym-1912886"></a>

## llvm::APSInt::getMinValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 283 · function

```
APSInt llvm::APSInt::getMinValue(uint32_t numBits,bool Unsigned)
```

AST · строки 283–286

```
284 Возвращает APSInt(Unsigned ? APInt::getMinValue(numBits) : APInt::getSignedMinValue(numBits), Unsigned)
```

<a id="sym-1912887"></a>

## llvm::APSInt::isSameValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 290 · function

```
bool llvm::APSInt::isSameValue(const APSInt & I1,const APSInt & I2)
```

AST · строки 290–292

```
291 Возвращает !compareValues(I1, I2)
```

<a id="sym-1912888"></a>

## llvm::APSInt::compareValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 295 · function

```
int llvm::APSInt::compareValues(const APSInt & I1,const APSInt & I2)
```

AST · строки 295–318

```
296 Если (I1.getBitWidth() == I2.getBitWidth() && I1.isSigned() == I2.isSigned())
297   Возвращает I1 == I2 ? 0 : I1 > I2 ? 1 : -1
300 Если (I1.getBitWidth() > I2.getBitWidth())
301   Возвращает compareValues(I1, I2.extend(I1.getBitWidth()))
302 Иначе
302   Если (I2.getBitWidth() > I1.getBitWidth())
303     Возвращает compareValues(I1.extend(I2.getBitWidth()), I2)
307 Если (I1.isSigned())
308   Вызывает assert(!I2.isSigned() && "Expected signed mismatch")
309   Если (I1.isNegative())
310     Возвращает -1
311 Иначе
312   Вызывает assert(I2.isSigned() && "Expected signed mismatch")
313   Если (I2.isNegative())
314     Возвращает 1
317 Возвращает I1.eq(I2) ? 0 : I1.ugt(I2) ? 1 : -1
```

<a id="sym-1912889"></a>

## llvm::APSInt::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 320 · function

```
APSInt llvm::APSInt::get(int64_t X)
```

AST · строки 320–320

```
320 Возвращает APSInt(APInt(64, X), false)
```

<a id="sym-1912890"></a>

## llvm::APSInt::getUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 321 · function

```
APSInt llvm::APSInt::getUnsigned(uint64_t X)
```

AST · строки 321–321

```
321 Возвращает APSInt(APInt(64, X), true)
```

<a id="sym-1912891"></a>

## llvm::APSInt::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 325 · prototype

```
void llvm::APSInt::Profile(FoldingSetNodeID & ID) const
```

Комментарий исходника

```
Profile - Used to insert APSInt objects, or objects that contain APSInt
objects, into FoldingSets.
```

<a id="sym-1912892"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 328 · function

```
bool llvm::operator ==(int64_t V1,const APSInt & V2)
```

Результат определяет оператор == для левого операнда V2 и правого операнда V1.

AST · строки 328–328

```
328 Возвращает V2 == V1
```

<a id="sym-1912893"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 329 · function

```
bool llvm::operator !=(int64_t V1,const APSInt & V2)
```

Результат определяет оператор != для левого операнда V2 и правого операнда V1.

AST · строки 329–329

```
329 Возвращает V2 != V1
```

<a id="sym-1912894"></a>

## llvm::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 330 · function

```
bool llvm::operator <=(int64_t V1,const APSInt & V2)
```

Результат определяет оператор >= для левого операнда V2 и правого операнда V1.

AST · строки 330–330

```
330 Возвращает V2 >= V1
```

<a id="sym-1912895"></a>

## llvm::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 331 · function

```
bool llvm::operator >=(int64_t V1,const APSInt & V2)
```

Результат определяет оператор <= для левого операнда V2 и правого операнда V1.

AST · строки 331–331

```
331 Возвращает V2 <= V1
```

<a id="sym-1912896"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 332 · function

```
bool llvm::operator <(int64_t V1,const APSInt & V2)
```

Результат определяет оператор > для левого операнда V2 и правого операнда V1.

AST · строки 332–332

```
332 Возвращает V2 > V1
```

<a id="sym-1912897"></a>

## llvm::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 333 · function

```
bool llvm::operator >(int64_t V1,const APSInt & V2)
```

Результат определяет оператор < для левого операнда V2 и правого операнда V1.

AST · строки 333–333

```
333 Возвращает V2 < V1
```

<a id="sym-1912898"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/APSInt.h, строка 335 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const APSInt & I)
```

Границы Ctags · строки 335–338

```
336 Вызывает I.print(OS, I.isSigned())
337 Возвращает OS
```

<a id="sym-1912899"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 51 · function

```
llvm::ArrayRef::ArrayRef()
```

AST · строки 51–51

```
51 Инициализирует — : Data(nullptr), Length(0)
51 Пустое тело функции.
```

<a id="sym-1912900"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 54 · function

```
llvm::ArrayRef::ArrayRef(NoneType)
```

AST · строки 54–54

```
54 Инициализирует — : Data(nullptr), Length(0)
54 Пустое тело функции.
```

<a id="sym-1912901"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 57 · function

```
llvm::ArrayRef::ArrayRef(const T & OneElt)
```

AST · строки 57–58

```
58 Инициализирует — : Data(&OneElt), Length(1)
58 Пустое тело функции.
```

<a id="sym-1912902"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 61 · function

```
llvm::ArrayRef::ArrayRef(const T * data,size_t length)
```

AST · строки 61–62

```
62 Инициализирует — : Data(data), Length(length)
62 Пустое тело функции.
```

<a id="sym-1912903"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 65 · function

```
llvm::ArrayRef::ArrayRef(const T * begin,const T * end)
```

AST · строки 65–66

```
66 Инициализирует — : Data(begin), Length(end - begin)
66 Пустое тело функции.
```

<a id="sym-1912904"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 72 · function

```
llvm::ArrayRef::ArrayRef(const SmallVectorTemplateCommon<T,U> & Vec)
```

AST · строки 72–74

```
73 Инициализирует — : Data(Vec.data()), Length(Vec.size())
73 Пустое тело функции.
```

<a id="sym-1912905"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 78 · function

```
llvm::ArrayRef::ArrayRef(const std::vector<T,A> & Vec)
```

AST · строки 78–79

```
79 Инициализирует — : Data(Vec.data()), Length(Vec.size())
79 Пустое тело функции.
```

<a id="sym-1912906"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 83 · function

```
LLVM_CONSTEXPR llvm::ArrayRef::ArrayRef(const T (& Arr)[N])
```

Границы Ctags · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-1912907"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 94 · function

```
llvm::ArrayRef::ArrayRef(const std::initializer_list<T> & Vec)
```

AST · строки 94–96

```
95 Инициализирует — : Data(Vec.begin() == Vec.end() ? (T*)0 : Vec.begin()), Length(Vec.size())
96 Пустое тело функции.
```

<a id="sym-1912908"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 104 · function

```
llvm::ArrayRef::ArrayRef(const ArrayRef<U * > & A,typename std::enable_if<std::is_convertible<U * const *,T const * >::value>::type * =0)
```

AST · строки 104–107

```
107 Инициализирует — : Data(A.data()), Length(A.size())
107 Пустое тело функции.
```

<a id="sym-1912909"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 113 · function

```
llvm::ArrayRef::ArrayRef(const SmallVectorTemplateCommon<U *,DummyT> & Vec,typename std::enable_if<std::is_convertible<U * const *,T const * >::value>::type * =0)
```

AST · строки 113–118

```
117 Инициализирует — : Data(Vec.data()), Length(Vec.size())
117 Пустое тело функции.
```

<a id="sym-1912910"></a>

## llvm::ArrayRef::ArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 123 · function

```
llvm::ArrayRef::ArrayRef(const std::vector<U *,A> & Vec,typename std::enable_if<std::is_convertible<U * const *,T const * >::value>::type * =0)
```

AST · строки 123–126

```
126 Инициализирует — : Data(Vec.data()), Length(Vec.size())
126 Пустое тело функции.
```

<a id="sym-1912911"></a>

## llvm::ArrayRef::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 132 · function

```
iterator llvm::ArrayRef::begin() const
```

AST · строки 132–132

```
132 Возвращает Data
```

<a id="sym-1912912"></a>

## llvm::ArrayRef::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 133 · function

```
iterator llvm::ArrayRef::end() const
```

AST · строки 133–133

```
133 Возвращает Data + Length
```

<a id="sym-1912913"></a>

## llvm::ArrayRef::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 135 · function

```
reverse_iterator llvm::ArrayRef::rbegin() const
```

AST · строки 135–135

```
135 Возвращает reverse_iterator(end())
```

<a id="sym-1912914"></a>

## llvm::ArrayRef::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 136 · function

```
reverse_iterator llvm::ArrayRef::rend() const
```

AST · строки 136–136

```
136 Возвращает reverse_iterator(begin())
```

<a id="sym-1912915"></a>

## llvm::ArrayRef::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 139 · function

```
bool llvm::ArrayRef::empty() const
```

Результат определяет оператор == для левого операнда Length и правого операнда 0.

AST · строки 139–139

```
139 Возвращает Length == 0
```

<a id="sym-1912916"></a>

## llvm::ArrayRef::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 141 · function

```
const T * llvm::ArrayRef::data() const
```

AST · строки 141–141

```
141 Возвращает Data
```

<a id="sym-1912917"></a>

## llvm::ArrayRef::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 144 · function

```
size_t llvm::ArrayRef::size() const
```

AST · строки 144–144

```
144 Возвращает Length
```

<a id="sym-1912918"></a>

## llvm::ArrayRef::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 147 · function

```
const T & llvm::ArrayRef::front() const
```

Границы Ctags · строки 147–150

```
148 Вызывает assert(!empty())
149 Возвращает Data[0]
```

<a id="sym-1912919"></a>

## llvm::ArrayRef::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 153 · function

```
const T & llvm::ArrayRef::back() const
```

Границы Ctags · строки 153–156

```
154 Вызывает assert(!empty())
155 Возвращает Data[Length-1]
```

<a id="sym-1912920"></a>

## llvm::ArrayRef::copy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 159 · function

```
ArrayRef<T> llvm::ArrayRef::copy(Allocator & A)
```

AST · строки 159–163

```
160 Объявляет — T *Buff = A.template Allocate<T>(Length);
161 Вызывает std::copy(begin(), end(), Buff)
162 Возвращает ArrayRef<T>(Buff, Length)
```

<a id="sym-1912921"></a>

## llvm::ArrayRef::equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 166 · function

```
bool llvm::ArrayRef::equals(ArrayRef RHS) const
```

AST · строки 166–172

```
167 Если (Length != RHS.Length)
168   Возвращает false
169 Если (Length == 0)
170   Возвращает true
171 Возвращает std::equal(begin(), end(), RHS.begin())
```

<a id="sym-1912922"></a>

## llvm::ArrayRef::slice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 175 · function

```
ArrayRef<T> llvm::ArrayRef::slice(unsigned N) const
```

AST · строки 175–178

```
176 Вызывает assert(N <= size() && "Invalid specifier")
177 Возвращает ArrayRef<T>(data()+N, size()-N)
```

<a id="sym-1912923"></a>

## llvm::ArrayRef::slice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 182 · function

```
ArrayRef<T> llvm::ArrayRef::slice(unsigned N,unsigned M) const
```

AST · строки 182–185

```
183 Вызывает assert(N+M <= size() && "Invalid specifier")
184 Возвращает ArrayRef<T>(data()+N, M)
```

<a id="sym-1912924"></a>

## llvm::ArrayRef::drop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 188 · function

```
ArrayRef<T> llvm::ArrayRef::drop_back(unsigned N=1) const
```

AST · строки 188–191

```
189 Вызывает assert(size() >= N && "Dropping more elements than exist")
190 Возвращает slice(0, size() - N)
```

<a id="sym-1912925"></a>

## llvm::ArrayRef::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 196 · function

```
const T & llvm::ArrayRef::operator [](size_t Index) const
```

Границы Ctags · строки 196–199

```
197 Вызывает assert(Index < Length && "Invalid index!")
198 Возвращает Data[Index]
```

<a id="sym-1912926"></a>

## llvm::ArrayRef::vec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 204 · function

```
std::vector<T> llvm::ArrayRef::vec() const
```

AST · строки 204–206

```
205 Возвращает std::vector<T>(Data, Data+Length)
```

<a id="sym-1912927"></a>

## llvm::ArrayRef::operator std::vector<T>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 211 · function

```
llvm::ArrayRef::operator std::vector<T>() const
```

Границы Ctags · строки 211–213

```
212 Возвращает std::vector<T>(Data, Data+Length)
```

<a id="sym-1912928"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 238 · function

```
llvm::MutableArrayRef::MutableArrayRef()
```

AST · строки 238–238

```
238 Инициализирует — : ArrayRef<T>()
238 Пустое тело функции.
```

<a id="sym-1912929"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 241 · function

```
llvm::MutableArrayRef::MutableArrayRef(NoneType)
```

AST · строки 241–241

```
241 Инициализирует — : ArrayRef<T>()
241 Пустое тело функции.
```

<a id="sym-1912930"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 244 · function

```
llvm::MutableArrayRef::MutableArrayRef(T & OneElt)
```

AST · строки 244–244

```
244 Инициализирует — : ArrayRef<T>(OneElt)
244 Пустое тело функции.
```

<a id="sym-1912931"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 247 · function

```
llvm::MutableArrayRef::MutableArrayRef(T * data,size_t length)
```

AST · строки 247–248

```
248 Инициализирует — : ArrayRef<T>(data, length)
248 Пустое тело функции.
```

<a id="sym-1912932"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 251 · function

```
llvm::MutableArrayRef::MutableArrayRef(T * begin,T * end)
```

AST · строки 251–251

```
251 Инициализирует — : ArrayRef<T>(begin, end)
251 Пустое тело функции.
```

<a id="sym-1912933"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 254 · function

```
llvm::MutableArrayRef::MutableArrayRef(SmallVectorImpl<T> & Vec)
```

AST · строки 254–255

```
255 Инициализирует — : ArrayRef<T>(Vec)
255 Пустое тело функции.
```

<a id="sym-1912934"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 258 · function

```
llvm::MutableArrayRef::MutableArrayRef(std::vector<T> & Vec)
```

AST · строки 258–259

```
259 Инициализирует — : ArrayRef<T>(Vec)
259 Пустое тело функции.
```

<a id="sym-1912935"></a>

## llvm::MutableArrayRef::MutableArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 263 · function

```
LLVM_CONSTEXPR llvm::MutableArrayRef::MutableArrayRef(T (& Arr)[N])
```

Границы Ctags · строки 263–264

```
264 Пустое тело функции.
```

<a id="sym-1912936"></a>

## llvm::MutableArrayRef::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 266 · function

```
T * llvm::MutableArrayRef::data() const
```

AST · строки 266–266

```
266 Возвращает const_cast<T*>(ArrayRef<T>::data())
```

<a id="sym-1912937"></a>

## llvm::MutableArrayRef::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 268 · function

```
iterator llvm::MutableArrayRef::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает data()
```

<a id="sym-1912938"></a>

## llvm::MutableArrayRef::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 269 · function

```
iterator llvm::MutableArrayRef::end() const
```

AST · строки 269–269

```
269 Возвращает data() + this->size()
```

<a id="sym-1912939"></a>

## llvm::MutableArrayRef::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 271 · function

```
reverse_iterator llvm::MutableArrayRef::rbegin() const
```

AST · строки 271–271

```
271 Возвращает reverse_iterator(end())
```

<a id="sym-1912940"></a>

## llvm::MutableArrayRef::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 272 · function

```
reverse_iterator llvm::MutableArrayRef::rend() const
```

AST · строки 272–272

```
272 Возвращает reverse_iterator(begin())
```

<a id="sym-1912941"></a>

## llvm::MutableArrayRef::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 275 · function

```
T & llvm::MutableArrayRef::front() const
```

Границы Ctags · строки 275–278

```
276 Вызывает assert(!this->empty())
277 Возвращает data()[0]
```

<a id="sym-1912942"></a>

## llvm::MutableArrayRef::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 281 · function

```
T & llvm::MutableArrayRef::back() const
```

Границы Ctags · строки 281–284

```
282 Вызывает assert(!this->empty())
283 Возвращает data()[this->size()-1]
```

<a id="sym-1912943"></a>

## llvm::MutableArrayRef::slice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 287 · function

```
MutableArrayRef<T> llvm::MutableArrayRef::slice(unsigned N) const
```

AST · строки 287–290

```
288 Вызывает assert(N <= this->size() && "Invalid specifier")
289 Возвращает MutableArrayRef<T>(data()+N, this->size()-N)
```

<a id="sym-1912944"></a>

## llvm::MutableArrayRef::slice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 294 · function

```
MutableArrayRef<T> llvm::MutableArrayRef::slice(unsigned N,unsigned M) const
```

AST · строки 294–297

```
295 Вызывает assert(N+M <= this->size() && "Invalid specifier")
296 Возвращает MutableArrayRef<T>(data()+N, M)
```

<a id="sym-1912945"></a>

## llvm::MutableArrayRef::drop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 299 · function

```
MutableArrayRef<T> llvm::MutableArrayRef::drop_back(unsigned N) const
```

AST · строки 299–302

```
300 Вызывает assert(this->size() >= N && "Dropping more elements than exist")
301 Возвращает slice(0, this->size() - N)
```

<a id="sym-1912946"></a>

## llvm::MutableArrayRef::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 307 · function

```
T & llvm::MutableArrayRef::operator [](size_t Index) const
```

Границы Ctags · строки 307–310

```
308 Вызывает assert(Index < this->size() && "Invalid index!")
309 Возвращает data()[Index]
```

<a id="sym-1912947"></a>

## llvm::makeArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 318 · function

```
ArrayRef<T> llvm::makeArrayRef(const T & OneElt)
```

AST · строки 318–320

```
319 Возвращает OneElt
```

<a id="sym-1912948"></a>

## llvm::makeArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 324 · function

```
ArrayRef<T> llvm::makeArrayRef(const T * data,size_t length)
```

AST · строки 324–326

```
325 Возвращает ArrayRef<T>(data, length)
```

<a id="sym-1912949"></a>

## llvm::makeArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 330 · function

```
ArrayRef<T> llvm::makeArrayRef(const T * begin,const T * end)
```

AST · строки 330–332

```
331 Возвращает ArrayRef<T>(begin, end)
```

<a id="sym-1912950"></a>

## llvm::makeArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 336 · function

```
ArrayRef<T> llvm::makeArrayRef(const SmallVectorImpl<T> & Vec)
```

AST · строки 336–338

```
337 Возвращает Vec
```

<a id="sym-1912951"></a>

## llvm::makeArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 342 · function

```
ArrayRef<T> llvm::makeArrayRef(const SmallVector<T,N> & Vec)
```

AST · строки 342–344

```
343 Возвращает Vec
```

<a id="sym-1912952"></a>

## llvm::makeArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 348 · function

```
ArrayRef<T> llvm::makeArrayRef(const std::vector<T> & Vec)
```

AST · строки 348–350

```
349 Возвращает Vec
```

<a id="sym-1912953"></a>

## llvm::makeArrayRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 354 · function

```
ArrayRef<T> llvm::makeArrayRef(const T (& Arr)[N])
```

AST · строки 354–356

```
355 Возвращает ArrayRef<T>(Arr)
```

<a id="sym-1912954"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 363 · function

```
bool llvm::operator ==(ArrayRef<T> LHS,ArrayRef<T> RHS)
```

Возвращает результат LHS.equals с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–365

```
364 Возвращает LHS.equals(RHS)
```

<a id="sym-1912955"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ArrayRef.h, строка 368 · function

```
bool llvm::operator !=(ArrayRef<T> LHS,ArrayRef<T> RHS)
```

AST · строки 368–370

```
369 Возвращает !(LHS == RHS)
```

<a id="sym-1912956"></a>

## llvm::BitVector::reference::reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 48 · prototype

```
llvm::BitVector::reference::reference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1912957"></a>

## llvm::BitVector::reference::reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 51 · function

```
llvm::BitVector::reference::reference(BitVector & b,unsigned Idx)
```

AST · строки 51–54

```
52 Записывает в WordRef значение &b.Bits[Idx / BITWORD_SIZE]
53 Записывает в BitPos значение Idx % BITWORD_SIZE
```

<a id="sym-1912958"></a>

## llvm::BitVector::reference::reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 56 · prototype

```
llvm::BitVector::reference::reference(const reference &)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1912959"></a>

## llvm::BitVector::reference::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 58 · function

```
reference & llvm::BitVector::reference::operator =(reference t)
```

Границы Ctags · строки 58–61

```
59 Записывает в *this значение bool(t)
60 Возвращает *this
```

<a id="sym-1912960"></a>

## llvm::BitVector::reference::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 63 · function

```
reference & llvm::BitVector::reference::operator =(bool t)
```

Границы Ctags · строки 63–69

```
64 Если (t)
65   Обновляет *WordRef операцией |= с BitWord(1) << BitPos
66 Иначе
67   Обновляет *WordRef операцией &= с ~(BitWord(1) << BitPos)
68 Возвращает *this
```

<a id="sym-1912961"></a>

## llvm::BitVector::reference::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 71 · function

```
llvm::BitVector::reference::operator bool() const
```

Границы Ctags · строки 71–73

```
72 Возвращает ((*WordRef) & (BitWord(1) << BitPos)) ? true : false
```

<a id="sym-1912962"></a>

## llvm::BitVector::BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 78 · function

```
llvm::BitVector::BitVector()
```

AST · строки 78–80

```
78 Инициализирует — : Size(0), Capacity(0)
79 Записывает в Bits значение nullptr
```

<a id="sym-1912963"></a>

## llvm::BitVector::BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 84 · function

```
llvm::BitVector::BitVector(unsigned s,bool t=false)
```

AST · строки 84–90

```
84 Инициализирует — : Size(s)
85 Записывает в Capacity значение NumBitWords(s)
86 Записывает в Bits значение new BitWord[Capacity]
87 Вызывает init_words(Bits, Capacity, t)
88 Если (t)
89   Вызывает clear_unused_bits()
```

<a id="sym-1912964"></a>

## llvm::BitVector::BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 93 · function

```
llvm::BitVector::BitVector(const BitVector & RHS)
```

AST · строки 93–103

```
93 Инициализирует — : Size(RHS.size())
94 Если (Size == 0)
95   Записывает в Bits значение nullptr
96   Записывает в Capacity значение 0
97   Завершает вызов без значения
100 Записывает в Capacity значение NumBitWords(RHS.size())
101 Записывает в Bits значение new BitWord[Capacity]
102 Вызывает std::memcpy(Bits, RHS.Bits, Capacity * sizeof(BitWord))
```

<a id="sym-1912965"></a>

## llvm::BitVector::BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 105 · function

```
llvm::BitVector::BitVector(BitVector && RHS)
```

AST · строки 105–108

```
106 Инициализирует — : Bits(RHS.Bits), Size(RHS.Size), Capacity(RHS.Capacity)
107 Записывает в RHS.Bits значение nullptr
```

<a id="sym-1912966"></a>

## llvm::BitVector::~BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 110 · function

```
llvm::BitVector::~BitVector()
```

AST · строки 110–112

```
111 Операция — delete[] Bits
```

<a id="sym-1912967"></a>

## llvm::BitVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 115 · function

```
bool llvm::BitVector::empty() const
```

Результат определяет оператор == для левого операнда Size и правого операнда 0.

AST · строки 115–115

```
115 Возвращает Size == 0
```

<a id="sym-1912968"></a>

## llvm::BitVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 118 · function

```
size_type llvm::BitVector::size() const
```

AST · строки 118–118

```
118 Возвращает Size
```

<a id="sym-1912969"></a>

## llvm::BitVector::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 121 · function

```
size_type llvm::BitVector::count() const
```

AST · строки 121–126

```
122 Объявляет — unsigned NumBits = 0;
123 Цикл — for (unsigned i = 0; i < NumBitWords(size()); ++i)
124   Обновляет NumBits операцией += с countPopulation(Bits[i])
125 Возвращает NumBits
```

<a id="sym-1912970"></a>

## llvm::BitVector::any

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 129 · function

```
bool llvm::BitVector::any() const
```

AST · строки 129–134

```
130 Цикл — for (unsigned i = 0; i < NumBitWords(size()); ++i)
131   Если (Bits[i] != 0)
132     Возвращает true
133 Возвращает false
```

<a id="sym-1912971"></a>

## llvm::BitVector::all

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 137 · function

```
bool llvm::BitVector::all() const
```

AST · строки 137–147

```
138 Цикл — for (unsigned i = 0; i < Size / BITWORD_SIZE; ++i)
139   Если (Bits[i] != ~0UL)
140     Возвращает false
143 Если (unsigned Remainder = Size % BITWORD_SIZE)
144   Возвращает Bits[Size / BITWORD_SIZE] == (1UL << Remainder) - 1
146 Возвращает true
```

<a id="sym-1912972"></a>

## llvm::BitVector::none

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 150 · function

```
bool llvm::BitVector::none() const
```

AST · строки 150–152

```
151 Возвращает !any()
```

<a id="sym-1912973"></a>

## llvm::BitVector::find_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 156 · function

```
int llvm::BitVector::find_first() const
```

AST · строки 156–161

```
157 Цикл — for (unsigned i = 0; i < NumBitWords(size()); ++i)
158   Если (Bits[i] != 0)
159     Возвращает i * BITWORD_SIZE + countTrailingZeros(Bits[i])
160 Возвращает -1
```

<a id="sym-1912974"></a>

## llvm::BitVector::find_next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 165 · function

```
int llvm::BitVector::find_next(unsigned Prev) const
```

AST · строки 165–184

```
166 Операция — ++Prev
167 Если (Prev >= Size)
168   Возвращает -1
170 Объявляет — unsigned WordPos = Prev / BITWORD_SIZE;
171 Объявляет — unsigned BitPos = Prev % BITWORD_SIZE;
172 Объявляет — BitWord Copy = Bits[WordPos];
174 Обновляет Copy операцией &= с ~0UL << BitPos
176 Если (Copy != 0)
177   Возвращает WordPos * BITWORD_SIZE + countTrailingZeros(Copy)
180 Цикл — for (unsigned i = WordPos+1; i < NumBitWords(size()); ++i)
181   Если (Bits[i] != 0)
182     Возвращает i * BITWORD_SIZE + countTrailingZeros(Bits[i])
183 Возвращает -1
```

<a id="sym-1912975"></a>

## llvm::BitVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 187 · function

```
void llvm::BitVector::clear()
```

Выполняет присваивание Size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–189

```
188 Записывает в Size значение 0
```

<a id="sym-1912976"></a>

## llvm::BitVector::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 192 · function

```
void llvm::BitVector::resize(unsigned N,bool t=false)
```

AST · строки 192–210

```
193 Если (N > Capacity * BITWORD_SIZE)
194   Объявляет — unsigned OldCapacity = Capacity;
195   Вызывает grow(N)
196   Вызывает init_words(&Bits[OldCapacity], (Capacity-OldCapacity), t)
202 Если (N > Size)
203   Вызывает set_unused_bits(t)
206 Объявляет — unsigned OldSize = Size;
207 Записывает в Size значение N
208 Если (t || N < OldSize)
209   Вызывает clear_unused_bits()
```

<a id="sym-1912977"></a>

## llvm::BitVector::reserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 212 · function

```
void llvm::BitVector::reserve(unsigned N)
```

AST · строки 212–215

```
213 Если (N > Capacity * BITWORD_SIZE)
214   Вызывает grow(N)
```

<a id="sym-1912978"></a>

## llvm::BitVector::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 218 · function

```
BitVector & llvm::BitVector::set()
```

Границы Ctags · строки 218–222

```
219 Вызывает init_words(Bits, Capacity, true)
220 Вызывает clear_unused_bits()
221 Возвращает *this
```

<a id="sym-1912979"></a>

## llvm::BitVector::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 224 · function

```
BitVector & llvm::BitVector::set(unsigned Idx)
```

Границы Ctags · строки 224–228

```
225 Вызывает assert(Bits && "Bits never allocated")
226 Обновляет Bits[Idx / BITWORD_SIZE] операцией |= с BitWord(1) << (Idx % BITWORD_SIZE)
227 Возвращает *this
```

<a id="sym-1912980"></a>

## llvm::BitVector::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 231 · function

```
BitVector & llvm::BitVector::set(unsigned I,unsigned E)
```

Границы Ctags · строки 231–257

```
232 Вызывает assert(I <= E && "Attempted to set backwards range!")
233 Вызывает assert(E <= size() && "Attempted to set out-of-bounds range!")
235 Если (I == E)
235   Возвращает *this
237 Если (I / BITWORD_SIZE == E / BITWORD_SIZE)
238   Объявляет — BitWord EMask = 1UL << (E % BITWORD_SIZE);
239   Объявляет — BitWord IMask = 1UL << (I % BITWORD_SIZE);
240   Объявляет — BitWord Mask = EMask - IMask;
241   Обновляет Bits[I / BITWORD_SIZE] операцией |= с Mask
242   Возвращает *this
245 Объявляет — BitWord PrefixMask = ~0UL << (I % BITWORD_SIZE);
246 Обновляет Bits[I / BITWORD_SIZE] операцией |= с PrefixMask
247 Записывает в I значение RoundUpToAlignment(I, BITWORD_SIZE)
249 Цикл — for (; I + BITWORD_SIZE <= E; I += BITWORD_SIZE)
250   Записывает в Bits[I / BITWORD_SIZE] значение ~0UL
252 Объявляет — BitWord PostfixMask = (1UL << (E % BITWORD_SIZE)) - 1;
253 Если (I < E)
254   Обновляет Bits[I / BITWORD_SIZE] операцией |= с PostfixMask
256 Возвращает *this
```

<a id="sym-1912981"></a>

## llvm::BitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 259 · function

```
BitVector & llvm::BitVector::reset()
```

Границы Ctags · строки 259–262

```
260 Вызывает init_words(Bits, Capacity, false)
261 Возвращает *this
```

<a id="sym-1912982"></a>

## llvm::BitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 264 · function

```
BitVector & llvm::BitVector::reset(unsigned Idx)
```

Границы Ctags · строки 264–267

```
265 Обновляет Bits[Idx / BITWORD_SIZE] операцией &= с ~(BitWord(1) << (Idx % BITWORD_SIZE))
266 Возвращает *this
```

<a id="sym-1912983"></a>

## llvm::BitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 270 · function

```
BitVector & llvm::BitVector::reset(unsigned I,unsigned E)
```

Границы Ctags · строки 270–296

```
271 Вызывает assert(I <= E && "Attempted to reset backwards range!")
272 Вызывает assert(E <= size() && "Attempted to reset out-of-bounds range!")
274 Если (I == E)
274   Возвращает *this
276 Если (I / BITWORD_SIZE == E / BITWORD_SIZE)
277   Объявляет — BitWord EMask = 1UL << (E % BITWORD_SIZE);
278   Объявляет — BitWord IMask = 1UL << (I % BITWORD_SIZE);
279   Объявляет — BitWord Mask = EMask - IMask;
280   Обновляет Bits[I / BITWORD_SIZE] операцией &= с ~Mask
281   Возвращает *this
284 Объявляет — BitWord PrefixMask = ~0UL << (I % BITWORD_SIZE);
285 Обновляет Bits[I / BITWORD_SIZE] операцией &= с ~PrefixMask
286 Записывает в I значение RoundUpToAlignment(I, BITWORD_SIZE)
288 Цикл — for (; I + BITWORD_SIZE <= E; I += BITWORD_SIZE)
289   Записывает в Bits[I / BITWORD_SIZE] значение 0UL
291 Объявляет — BitWord PostfixMask = (1UL << (E % BITWORD_SIZE)) - 1;
292 Если (I < E)
293   Обновляет Bits[I / BITWORD_SIZE] операцией &= с ~PostfixMask
295 Возвращает *this
```

<a id="sym-1912984"></a>

## llvm::BitVector::flip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 298 · function

```
BitVector & llvm::BitVector::flip()
```

Границы Ctags · строки 298–303

```
299 Цикл — for (unsigned i = 0; i < NumBitWords(size()); ++i)
300   Записывает в Bits[i] значение ~Bits[i]
301 Вызывает clear_unused_bits()
302 Возвращает *this
```

<a id="sym-1912985"></a>

## llvm::BitVector::flip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 305 · function

```
BitVector & llvm::BitVector::flip(unsigned Idx)
```

Границы Ctags · строки 305–308

```
306 Обновляет Bits[Idx / BITWORD_SIZE] операцией ^= с BitWord(1) << (Idx % BITWORD_SIZE)
307 Возвращает *this
```

<a id="sym-1912986"></a>

## llvm::BitVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 311 · function

```
reference llvm::BitVector::operator [](unsigned Idx)
```

AST · строки 311–314

```
312 Вызывает assert (Idx < Size && "Out-of-bounds Bit access.")
313 Возвращает reference(*this, Idx)
```

<a id="sym-1912987"></a>

## llvm::BitVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 316 · function

```
bool llvm::BitVector::operator [](unsigned Idx) const
```

AST · строки 316–320

```
317 Вызывает assert (Idx < Size && "Out-of-bounds Bit access.")
318 Объявляет — BitWord Mask = BitWord(1) << (Idx % BITWORD_SIZE);
319 Возвращает (Bits[Idx / BITWORD_SIZE] & Mask) != 0
```

<a id="sym-1912988"></a>

## llvm::BitVector::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 322 · function

```
bool llvm::BitVector::test(unsigned Idx) const
```

AST · строки 322–324

```
323 Возвращает (*this)[Idx]
```

<a id="sym-1912989"></a>

## llvm::BitVector::anyCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 327 · function

```
bool llvm::BitVector::anyCommon(const BitVector & RHS) const
```

AST · строки 327–334

```
328 Объявляет — unsigned ThisWords = NumBitWords(size());
329 Объявляет — unsigned RHSWords = NumBitWords(RHS.size());
330 Цикл — for (unsigned i = 0, e = std::min(ThisWords, RHSWords); i != e; ++i)
331   Если (Bits[i] & RHS.Bits[i])
332     Возвращает true
333 Возвращает false
```

<a id="sym-1912990"></a>

## llvm::BitVector::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 337 · function

```
bool llvm::BitVector::operator ==(const BitVector & RHS) const
```

AST · строки 337–356

```
338 Объявляет — unsigned ThisWords = NumBitWords(size());
339 Объявляет — unsigned RHSWords = NumBitWords(RHS.size());
340 Объявляет — unsigned i;
341 Цикл — for (i = 0; i != std::min(ThisWords, RHSWords); ++i)
342   Если (Bits[i] != RHS.Bits[i])
343     Возвращает false
346 Если (i != ThisWords)
347   Цикл — for (; i != ThisWords; ++i)
348     Если (Bits[i])
349       Возвращает false
350 Иначе
350   Если (i != RHSWords)
351     Цикл — for (; i != RHSWords; ++i)
352       Если (RHS.Bits[i])
353         Возвращает false
355 Возвращает true
```

<a id="sym-1912991"></a>

## llvm::BitVector::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 358 · function

```
bool llvm::BitVector::operator !=(const BitVector & RHS) const
```

AST · строки 358–360

```
359 Возвращает !(*this == RHS)
```

<a id="sym-1912992"></a>

## llvm::BitVector::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 363 · function

```
BitVector & llvm::BitVector::operator &=(const BitVector & RHS)
```

Границы Ctags · строки 363–377

```
364 Объявляет — unsigned ThisWords = NumBitWords(size());
365 Объявляет — unsigned RHSWords = NumBitWords(RHS.size());
366 Объявляет — unsigned i;
367 Цикл — for (i = 0; i != std::min(ThisWords, RHSWords); ++i)
368   Обновляет Bits[i] операцией &= с RHS.Bits[i]
373 Цикл — for (; i != ThisWords; ++i)
374   Записывает в Bits[i] значение 0
376 Возвращает *this
```

<a id="sym-1912993"></a>

## llvm::BitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 380 · function

```
BitVector & llvm::BitVector::reset(const BitVector & RHS)
```

Границы Ctags · строки 380–387

```
381 Объявляет — unsigned ThisWords = NumBitWords(size());
382 Объявляет — unsigned RHSWords = NumBitWords(RHS.size());
383 Объявляет — unsigned i;
384 Цикл — for (i = 0; i != std::min(ThisWords, RHSWords); ++i)
385   Обновляет Bits[i] операцией &= с ~RHS.Bits[i]
386 Возвращает *this
```

<a id="sym-1912994"></a>

## llvm::BitVector::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 391 · function

```
bool llvm::BitVector::test(const BitVector & RHS) const
```

AST · строки 391–404

```
392 Объявляет — unsigned ThisWords = NumBitWords(size());
393 Объявляет — unsigned RHSWords = NumBitWords(RHS.size());
394 Объявляет — unsigned i;
395 Цикл — for (i = 0; i != std::min(ThisWords, RHSWords); ++i)
396   Если ((Bits[i] & ~RHS.Bits[i]) != 0)
397     Возвращает true
399 Цикл — for (; i != ThisWords ; ++i)
400   Если (Bits[i] != 0)
401     Возвращает true
403 Возвращает false
```

<a id="sym-1912995"></a>

## llvm::BitVector::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 406 · function

```
BitVector & llvm::BitVector::operator |=(const BitVector & RHS)
```

Границы Ctags · строки 406–412

```
407 Если (size() < RHS.size())
408   Вызывает resize(RHS.size())
409 Цикл — for (size_t i = 0, e = NumBitWords(RHS.size()); i != e; ++i)
410   Обновляет Bits[i] операцией |= с RHS.Bits[i]
411 Возвращает *this
```

<a id="sym-1912996"></a>

## llvm::BitVector::operator ^=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 414 · function

```
BitVector & llvm::BitVector::operator ^=(const BitVector & RHS)
```

Границы Ctags · строки 414–420

```
415 Если (size() < RHS.size())
416   Вызывает resize(RHS.size())
417 Цикл — for (size_t i = 0, e = NumBitWords(RHS.size()); i != e; ++i)
418   Обновляет Bits[i] операцией ^= с RHS.Bits[i]
419 Возвращает *this
```

<a id="sym-1912997"></a>

## llvm::BitVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 423 · function

```
const BitVector & llvm::BitVector::operator =(const BitVector & RHS)
```

Границы Ctags · строки 423–446

```
424 Если (this == &RHS)
424   Возвращает *this
426 Записывает в Size значение RHS.size()
427 Объявляет — unsigned RHSWords = NumBitWords(Size);
428 Если (Size <= Capacity * BITWORD_SIZE)
429   Если (Size)
430     Вызывает std::memcpy(Bits, RHS.Bits, RHSWords * sizeof(BitWord))
431   Вызывает clear_unused_bits()
432   Возвращает *this
436 Записывает в Capacity значение RHSWords
437 Вызывает assert(Capacity > 0 && "negative capacity?")
438 Объявляет — BitWord *NewBits = new BitWord[Capacity];
439 Вызывает std::memcpy(NewBits, RHS.Bits, Capacity * sizeof(BitWord))
442 Операция — delete[] Bits
443 Записывает в Bits значение NewBits
445 Возвращает *this
```

<a id="sym-1912998"></a>

## llvm::BitVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 448 · function

```
const BitVector & llvm::BitVector::operator =(BitVector && RHS)
```

Границы Ctags · строки 448–459

```
449 Если (this == &RHS)
449   Возвращает *this
451 Операция — delete[] Bits
452 Записывает в Bits значение RHS.Bits
453 Записывает в Size значение RHS.Size
454 Записывает в Capacity значение RHS.Capacity
456 Записывает в RHS.Bits значение nullptr
458 Возвращает *this
```

<a id="sym-1912999"></a>

## llvm::BitVector::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 461 · function

```
void llvm::BitVector::swap(BitVector & RHS)
```

AST · строки 461–465

```
462 Вызывает std::swap(Bits, RHS.Bits)
463 Вызывает std::swap(Size, RHS.Size)
464 Вызывает std::swap(Capacity, RHS.Capacity)
```

<a id="sym-1913000"></a>

## llvm::BitVector::setBitsInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 481 · function

```
void llvm::BitVector::setBitsInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 481–483

```
482 Вызывает applyMask<true, false>(Mask, MaskWords)
```

