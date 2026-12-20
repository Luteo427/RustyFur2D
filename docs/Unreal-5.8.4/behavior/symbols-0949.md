# Записи 948001–949000

[По модулям](README.md) · [Предыдущий том](symbols-0948.md) · [Следующий том](symbols-0950.md)

<a id="sym-948001"></a>

## FRemoveUnusedOutputs::ProcessSimpleReturnType

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 657 · function

```
void FRemoveUnusedOutputs::ProcessSimpleReturnType(const TCHAR * TypeName,const TCHAR * Semantic,FOutputsBodyContext & BodyContext)
```

AST · строки 657–682

```
659 Объявляет — using namespace CrossCompiler::AST;
662 Объявляет — auto* MemberDeclaratorList = new(Allocator) FDeclaratorList(Allocator, SourceInfo);
663 Записывает в MemberDeclaratorList->Type значение MakeSimpleType(TypeName)
664 Объявляет — auto* MemberDeclaration = new(Allocator) FDeclaration(Allocator, SourceInfo);
665 Записывает в MemberDeclaration->Identifier значение FIdentifier::New(Allocator, TEXTVIEW("SimpleReturn"))
666 Записывает в MemberDeclaration->Semantic значение new(Allocator) FSemanticSpecifier(Allocator, Semantic, SourceInfo)
667 Вызывает MemberDeclaratorList->Declarations.Add(MemberDeclaration)
670 Вызывает check(BodyContext.NewReturnStruct)
671 Вызывает BodyContext.NewReturnStruct->Members.Add(MemberDeclaratorList)
674 Объявляет — FString MemberName = BodyContext.ReturnVariableName;
675 Обновляет MemberName операцией += с TEXT(".")
676 Обновляет MemberName операцией += с MemberDeclaration->Identifier->ToStringView()
677 Объявляет — auto* SimpleTypeMember = MakeIdentifierExpression(Allocator, *MemberName, SourceInfo);
680 Вызывает check(BodyContext.CallToOriginalFunction)
681 Записывает в BodyContext.CallExpression значение new(Allocator) FBinaryExpression(Allocator, EOperators::Assign, SimpleTypeMember, BodyContext.CallToOriginalFunction, SourceInfo)
```

<a id="sym-948002"></a>

## FRemoveUnusedOutputs::ProcessStructReturnType

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 684 · function

```
bool FRemoveUnusedOutputs::ProcessStructReturnType(CrossCompiler::AST::FStructSpecifier * StructSpecifier,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FOutputsBodyContext & BodyContext)
```

AST · строки 684–703

```
686 Объявляет — using namespace CrossCompiler::AST;
689 Объявляет — FString LocalStructVarName = TEXT("Local_");
690 Обновляет LocalStructVarName операцией += с StructSpecifier->Name
691 Объявляет — auto* LocalStructVariable = CreateLocalVariable(StructSpecifier->Name, *LocalStructVarName);
692 Вызывает BodyContext.PreInstructions.Add(LocalStructVariable)
695 Объявляет — auto* SimpleTypeMember = MakeIdentifierExpression(Allocator, *LocalStructVarName, SourceInfo);
698 Вызывает check(BodyContext.CallToOriginalFunction)
699 Записывает в BodyContext.CallExpression значение new(Allocator) FBinaryExpression(Allocator, EOperators::Assign, SimpleTypeMember, BodyContext.CallToOriginalFunction, SourceInfo)
702 Возвращает AddUsedOutputMembers(BodyContext.NewReturnStruct, BodyContext.ReturnVariableName, StructSpecifier, *LocalStructVarName, MiniSymbolTable, BodyContext)
```

<a id="sym-948003"></a>

## FRemoveUnusedOutputs::ProcessStructOutParameter

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 705 · function

```
bool FRemoveUnusedOutputs::ProcessStructOutParameter(CrossCompiler::AST::FParameterDeclarator * ParameterDeclarator,CrossCompiler::AST::FStructSpecifier * OriginalStructSpecifier,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FOutputsBodyContext & BodyContext)
```

AST · строки 705–719

```
708 Объявляет — FString LocalStructVarName = TEXT("Local_");
709 Обновляет LocalStructVarName операцией += с OriginalStructSpecifier->Name
710 Обновляет LocalStructVarName операцией += с TEXT("_OUT")
711 Объявляет — auto* LocalStructVariable = CreateLocalVariable(OriginalStructSpecifier->Name, *LocalStructVarName);
712 Вызывает BodyContext.PreInstructions.Add(LocalStructVariable)
715 Объявляет — auto* Parameter = MakeIdentifierExpression(Allocator, *LocalStructVarName, SourceInfo);
716 Вызывает BodyContext.CallToOriginalFunction->Expressions.Add(Parameter)
718 Возвращает AddUsedOutputMembers(BodyContext.NewReturnStruct, BodyContext.ReturnVariableName, OriginalStructSpecifier, *LocalStructVarName, MiniSymbolTable, BodyContext)
```

<a id="sym-948004"></a>

## FRemoveUnusedOutputs::ProcessOriginalParameters

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 721 · function

```
bool FRemoveUnusedOutputs::ProcessOriginalParameters(CrossCompiler::AST::FFunctionDefinition * EntryFunction,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FOutputsBodyContext & BodyContext)
```

AST · строки 721–770

```
723 Объявляет — using namespace CrossCompiler::AST;
724 Перебор — for (FNode* ParamNode : EntryFunction->Prototype->Parameters)
726   Объявляет — FParameterDeclarator* ParameterDeclarator = ParamNode->AsParameterDeclarator();
727   Вызывает check(ParameterDeclarator)
729   Если (ParameterDeclarator->Type->Qualifier.bOut)
731     Если (ParameterDeclarator->Semantic)
733       Вызывает ProcessSimpleOutParameter(ParameterDeclarator, BodyContext)
735     Иначе
738       Объявляет — FStructSpecifier* OriginalStructSpecifier = FindStructSpecifier(MiniSymbolTable, ParameterDeclarator->Type->Specifier->TypeName);
739       Если (OriginalStructSpecifier)
741         Если (!ProcessStructOutParameter(ParameterDeclarator, OriginalStructSpecifier, MiniSymbolTable, BodyContext))
743           Возвращает false
746       Иначе
746         Если (CheckSimpleVectorType(ParameterDeclarator->Type->Specifier->TypeName))
748           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Function %s with out parameter %s doesn't have a return semantic"), *EntryPoint, ParameterDeclarator->Identifier->GetData()))
749           Возвращает false
751         Иначе
753           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Invalid return type %s for out parameter %s for function %s"), ParameterDeclarator->Type->Specifier->TypeName, ParameterDeclarator->Identifier->GetData(), *EntryPoint))
754           Возвращает false
758   Иначе
761     Вызывает BodyContext.NewFunctionParameters.Add(ParameterDeclarator)
764     Объявляет — auto* Parameter = MakeIdentifierExpression(Allocator, ParameterDeclarator->Identifier, SourceInfo);
765     Вызывает BodyContext.CallToOriginalFunction->Expressions.Add(Parameter)
769 Возвращает true
```

<a id="sym-948005"></a>

## FRemoveUnusedOutputs::IsSemanticExempt

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 773 · function

```
bool FRemoveUnusedOutputs::IsSemanticExempt(const TCHAR * SemanticName) const
```

Возвращает результат IsSubstringInArray с аргументами Exceptions, SemanticName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает IsSubstringInArray(Exceptions, SemanticName)
```

<a id="sym-948006"></a>

## FRemoveUnusedOutputs::IsSemanticExempt

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 778 · function

```
bool FRemoveUnusedOutputs::IsSemanticExempt(const CrossCompiler::AST::FSemanticSpecifier * Semantic) const
```

AST · строки 778–781

```
780 Возвращает Semantic && IsSemanticExempt(Semantic->Semantic)
```

<a id="sym-948007"></a>

## FRemoveUnusedOutputs::IsSemanticUsed

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 783 · function

```
bool FRemoveUnusedOutputs::IsSemanticUsed(const TCHAR * SemanticName) const
```

AST · строки 783–799

```
785 Если (bLeaveAllUsed || IsStringInArray(UsedOutputs, SemanticName) || IsSemanticExempt(SemanticName))
787   Возвращает true
791 Если (!FCString::Stristr(SemanticName, TEXT("_centroid")))
793   Объявляет — FString Centroid = SemanticName;
794   Обновляет Centroid операцией += с "_centroid"
795   Возвращает IsStringInArray(UsedOutputs, SemanticName)
798 Возвращает false
```

<a id="sym-948008"></a>

## FRemoveUnusedOutputs::IsSemanticUsed

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 801 · function

```
bool FRemoveUnusedOutputs::IsSemanticUsed(const CrossCompiler::AST::FSemanticSpecifier * Semantic) const
```

AST · строки 801–804

```
803 Возвращает Semantic ? IsSemanticUsed(Semantic->Semantic) : false
```

<a id="sym-948009"></a>

## FRemoveUnusedOutputs::AddUsedOutputMembers

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 806 · function

```
bool FRemoveUnusedOutputs::AddUsedOutputMembers(CrossCompiler::AST::FStructSpecifier * DestStruct,const TCHAR * DestPrefix,CrossCompiler::AST::FStructSpecifier * SourceStruct,const TCHAR * SourcePrefix,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FBodyContext & BodyContext)
```

AST · строки 806–967

```
808 Объявляет — using namespace CrossCompiler::AST;
810 Перебор — for (auto* Member : SourceStruct->Members)
812   Объявляет — FDeclaratorList* MemberDeclarator = Member->AsDeclaratorList();
813   Если (MemberDeclarator)
815     Перебор — for (auto* DeclarationNode : MemberDeclarator->Declarations)
817       Объявляет — FDeclaration* MemberDeclaration = DeclarationNode->AsDeclaration();
818       Вызывает check(MemberDeclaration)
819       Если (MemberDeclaration->Semantic)
821         Если (MemberDeclaration->bIsArray)
823           Объявляет — uint32 ArrayLength = 0;
824           Если (!GetArrayLength(MemberDeclaration, ArrayLength))
826             Возвращает false
829           Объявляет — uint32 StartIndex = 0;
830           Объявляет — TCHAR* ElementSemanticPrefix = GetNonDigitSemanticPrefix(Allocator, MemberDeclaration->Semantic->Semantic, StartIndex);
831           Если (!ElementSemanticPrefix)
833             Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Member (%s) %s : %s is expected to have an indexed semantic!"), MemberDeclarator->Type->Specifier->TypeName, MemberDeclaration->Identifier->GetData(), MemberDeclaration->Semantic->Semantic))
837             Объявляет — auto* NewDeclaratorList = new(Allocator) FDeclaratorList(Allocator, MemberDeclarator->SourceInfo);
838             Записывает в NewDeclaratorList->Type значение CloneType(MemberDeclarator->Type)
839             Вызывает NewDeclaratorList->Declarations.Add(MemberDeclaration)
840             Вызывает DestStruct->Members.Add(NewDeclaratorList)
842             Вызывает CopyMember(MemberDeclaration, DestPrefix, SourcePrefix, BodyContext.PostInstructions)
844           Иначе
846             Цикл — for (uint32 Index = 0; Index < ArrayLength; ++Index)
848               Объявляет — TCHAR* ElementSemantic = MakeIndexedSemantic(Allocator, ElementSemanticPrefix, StartIndex + Index);
849               Если (IsSemanticUsed(ElementSemantic))
851                 Объявляет — auto* NewMemberDeclaration = new(Allocator) FDeclaration(Allocator, MemberDeclaration->SourceInfo);
852                 Записывает в NewMemberDeclaration->Semantic значение new(Allocator) FSemanticSpecifier(Allocator, ElementSemantic, MemberDeclaration->SourceInfo)
853                 Записывает в NewMemberDeclaration->Identifier значение FIdentifier::New(Allocator, FString::Printf(TEXT("%s_%d"), MemberDeclaration->Identifier->GetData(), Index))
856                 Объявляет — auto* NewDeclaratorList = new(Allocator) FDeclaratorList(Allocator, MemberDeclarator->SourceInfo);
857                 Записывает в NewDeclaratorList->Type значение CloneType(MemberDeclarator->Type)
858                 Вызывает NewDeclaratorList->Declarations.Add(NewMemberDeclaration)
859                 Вызывает DestStruct->Members.Add(NewDeclaratorList)
861                 Объявляет — FString LHSElement = FString::Printf(TEXT("%s.%s"), DestPrefix, NewMemberDeclaration->Identifier->GetData());
862                 Объявляет — FString RHSElement = FString::Printf(TEXT("%s.%s[%d]"), SourcePrefix, MemberDeclaration->Identifier->GetData(), Index);
864                 Объявляет — auto* LHS = MakeIdentifierExpression(Allocator, *LHSElement, SourceInfo);
865                 Объявляет — auto* RHS = MakeIdentifierExpression(Allocator, *RHSElement, SourceInfo);
866                 Объявляет — auto* Assignment = new(Allocator) FBinaryExpression(Allocator, EOperators::Assign, LHS, RHS, SourceInfo);
867                 Вызывает BodyContext.PostInstructions.Add(new(Allocator) FExpressionStatement(Allocator, Assignment, SourceInfo))
869               Иначе
871                 Вызывает RemovedSemantics.Add(ElementSemantic)
876         Иначе
876           Если (IsSemanticUsed(MemberDeclaration->Semantic))
879             Объявляет — auto* NewDeclaratorList = new(Allocator) FDeclaratorList(Allocator, MemberDeclarator->SourceInfo);
880             Записывает в NewDeclaratorList->Type значение CloneType(MemberDeclarator->Type)
881             Вызывает NewDeclaratorList->Declarations.Add(MemberDeclaration)
882             Вызывает DestStruct->Members.Add(NewDeclaratorList)
884             Вызывает CopyMember(MemberDeclaration, DestPrefix, SourcePrefix, BodyContext.PostInstructions)
886           Иначе
888             Вызывает RemovedSemantics.Add(MemberDeclaration->Semantic->Semantic)
891       Иначе
893         Если (!MemberDeclarator->Type || !MemberDeclarator->Type->Specifier || !MemberDeclarator->Type->Specifier->TypeName)
895           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Internal error tracking down nested type %s"), MemberDeclaration->Identifier->GetData()))
896           Возвращает false
900         Объявляет — FStructSpecifier* NestedStructSpecifier = FindStructSpecifier(MiniSymbolTable, MemberDeclarator->Type->Specifier->TypeName);
901         Если (!NestedStructSpecifier)
903           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Member (%s) %s is expected to have a semantic!"), MemberDeclarator->Type->Specifier->TypeName, MemberDeclaration->Identifier->GetData()))
904           Возвращает false
908         Объявляет — FString NewSourcePrefix = SourcePrefix;
909         Обновляет NewSourcePrefix операцией += с TEXT(".")
910         Обновляет NewSourcePrefix операцией += с MemberDeclaration->Identifier->ToStringView()
911         Вызывает AddUsedOutputMembers(DestStruct, DestPrefix, NestedStructSpecifier, *NewSourcePrefix, MiniSymbolTable, BodyContext)
915   Иначе
918     Вызывает DestStruct->Members.Add(Member)
919     Вызывает check(0)
951 Объявляет — auto IsMemberWithExemptSemantic = [this](FNode& Member) -> bool { CrossCompiler::AST::FDeclaratorList* MemberDeclList = Member.AsDeclaratorList(); checkf(MemberDeclList->Declarations.Num() == 1, TEXT("Destination structure for removed unused output interpolators must have exactly 1 member in its declaration list per statement, but %d are specified"), MemberDeclList->Declarations.Num()); CrossCompiler::AST::FDeclaration* MemberDecl = MemberDeclList->Declarations[0]->AsDeclaration(); return IsSemanticExempt(MemberDecl->Semantic); };
959 Вызывает DestStruct->Members.StableSort( [this, &IsMemberWithExemptSemantic](CrossCompiler::AST::FNode& LhsNode, CrossCompiler::AST::FNode& RhsNode) -> bool { return IsMemberWithExemptSemantic(LhsNode) < IsMemberWithExemptSemantic(RhsNode); } )
966 Возвращает true
```

<a id="sym-948010"></a>

## FRemoveUnusedOutputs::AddUsedOutputMembers::__anon9cf510a80102

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 952 · function

```
bool FRemoveUnusedOutputs::AddUsedOutputMembers::__anon9cf510a80102(FNode& Member)
```

Лямбда AST · строки 952–957

```
951 Захват лямбды — [this]
953 Объявляет — CrossCompiler::AST::FDeclaratorList* MemberDeclList = Member.AsDeclaratorList();
954 Вызывает checkf(MemberDeclList->Declarations.Num() == 1, TEXT("Destination structure for removed unused output interpolators must have exactly 1 member in its declaration list per statement, but %d are specified"), MemberDeclList->Declarations.Num())
955 Объявляет — CrossCompiler::AST::FDeclaration* MemberDecl = MemberDeclList->Declarations[0]->AsDeclaration();
956 Возвращает IsSemanticExempt(MemberDecl->Semantic)
```

<a id="sym-948011"></a>

## FRemoveUnusedOutputs::AddUsedOutputMembers::__anon9cf510a80202

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 961 · function

```
bool FRemoveUnusedOutputs::AddUsedOutputMembers::__anon9cf510a80202(CrossCompiler::AST::FNode& LhsNode, CrossCompiler::AST::FNode& RhsNode)
```

Лямбда AST · строки 961–963

```
960 Захват лямбды — [this, &IsMemberWithExemptSemantic]
962 Возвращает IsMemberWithExemptSemantic(LhsNode) < IsMemberWithExemptSemantic(RhsNode)
```

<a id="sym-948012"></a>

## UE::HlslParser::RemoveUnusedOutputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 973 · function

```
bool UE::HlslParser::RemoveUnusedOutputs(FString & InOutSourceCode,TConstArrayView<FStringView> InUsedOutputs,TConstArrayView<FStringView> InExceptions,TConstArrayView<FScopedDeclarations> InScopedDeclarations,FString & EntryPoint,TArray<FString> & OutErrors)
```

AST · строки 973–1016

```
980 Объявляет — FString DummyFilename(TEXT("/Engine/Private/RemoveUnusedOutputs.usf"));
981 Объявляет — FRemoveUnusedOutputs Data(InUsedOutputs, InExceptions);
982 Записывает в Data.EntryPoint значение EntryPoint
983 Объявляет — auto Lambda = [&Data](CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes) { Data.Allocator = Allocator; Data.RemoveUnusedOutputs(ASTNodes); };
988 Объявляет — CrossCompiler::FCompilerMessages Messages;
989 Если (!CrossCompiler::Parser::Parse(InOutSourceCode, DummyFilename, Messages, InScopedDeclarations, Lambda))
991   Вызывает Data.Errors.Add(FString(TEXT("RemoveUnusedOutputs: Failed to compile!")))
992   Записывает в OutErrors значение Data.Errors
993   Перебор — for (auto& Message : Messages.MessageList)
995     Вызывает OutErrors.Add(Message.Message)
997   Возвращает false
1000 Перебор — for (auto& Message : Messages.MessageList)
1002   Вызывает OutErrors.Add(Message.Message)
1005 Если (Data.bSuccess)
1007   Обновляет InOutSourceCode операцией += с (TCHAR)'\n'
1008   Обновляет InOutSourceCode операцией += с Data.GeneratedCode
1009   Записывает в EntryPoint значение Data.EntryPoint
1011   Возвращает true
1014 Записывает в OutErrors значение Data.Errors
1015 Возвращает false
```

<a id="sym-948013"></a>

## UE::HlslParser::RemoveUnusedOutputs::__anon9cf510a80302

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 984 · function

```
UE::HlslParser::RemoveUnusedOutputs::__anon9cf510a80302(CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes)
```

Лямбда AST · строки 984–987

```
983 Захват лямбды — [&Data]
985 Записывает в Data.Allocator значение Allocator
986 Вызывает Data.RemoveUnusedOutputs(ASTNodes)
```

<a id="sym-948014"></a>

## UE::HlslParser::RemoveUnusedOutputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1018 · function

```
bool UE::HlslParser::RemoveUnusedOutputs(FString & InOutSourceCode,const TArray<FString> & InUsedOutputs,const TArray<FString> & InExceptions,FString & EntryPoint,TArray<FString> & OutErrors)
```

AST · строки 1018–1023

```
1020 Объявляет — const TArray<FStringView> UsedOutputs(MakeArrayView(InUsedOutputs));
1021 Объявляет — const TArray<FStringView> Exceptions(MakeArrayView(InExceptions));
1022 Возвращает RemoveUnusedOutputs(InOutSourceCode, UsedOutputs, Exceptions, {}, EntryPoint, OutErrors)
```

<a id="sym-948015"></a>

## FRemoveUnusedInputs::FInputsBodyContext::FInputsBodyContext

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1038 · function

```
FRemoveUnusedInputs::FInputsBodyContext::FInputsBodyContext()
```

AST · строки 1038–1043

```
1038 Инициализирует — : NewInputStruct(nullptr), InputVariableName(TEXT("OptimizedInput")), InputTypeName(TEXT("FOptimizedInput"))
1042 Пустое тело функции.
```

<a id="sym-948016"></a>

## FRemoveUnusedInputs::FRemoveUnusedInputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1046 · function

```
FRemoveUnusedInputs::FRemoveUnusedInputs(const TConstArrayView<FStringView> InUsedInputs)
```

AST · строки 1046–1049

```
1046 Инициализирует — : UsedInputs(InUsedInputs)
1048 Пустое тело функции.
```

<a id="sym-948017"></a>

## FRemoveUnusedInputs::RemoveUnusedInputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1051 · function

```
void FRemoveUnusedInputs::RemoveUnusedInputs(CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)
```

AST · строки 1051–1103

```
1053 Объявляет — using namespace CrossCompiler::AST;
1056 Объявляет — TArray<FStructSpecifier*> MiniSymbolTable;
1057 Объявляет — FString Test;
1058 Объявляет — FFunctionDefinition* EntryFunction = FindEntryPointAndPopulateSymbolTable(ASTNodes, MiniSymbolTable, &Test);
1059 Если (!EntryFunction)
1061   Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnused: Unable to find entry point %s"), *EntryPoint))
1062   Записывает в bSuccess значение false
1063   Завершает вызов без значения
1066 Записывает в SourceInfo значение EntryFunction->SourceInfo
1068 Объявляет — FInputsBodyContext BodyContext;
1070 Записывает в BodyContext.NewInputStruct значение CreateNewStructSpecifier(BodyContext.InputTypeName, BodyContext.NewStructs)
1072 Если (!ProcessOriginalParameters(EntryFunction, MiniSymbolTable, BodyContext))
1074   Записывает в bSuccess значение false
1075   Завершает вызов без значения
1080 Если (EntryFunction->Body)
1082   Вызывает BodyContext.PostInstructions.Append(EntryFunction->Body->Statements)
1085 Объявляет — auto* Body = AddStatementsToBody(BodyContext, nullptr /*CallInstruction*/);
1087 Если (BodyContext.NewInputStruct->Members.Num() > 0)
1090   Объявляет — FParameterDeclarator* Declarator = new(Allocator) FParameterDeclarator(Allocator, SourceInfo);
1091   Записывает в Declarator->Type значение MakeSimpleType(BodyContext.InputTypeName)
1092   Записывает в Declarator->Identifier значение FIdentifier::New(Allocator, BodyContext.InputVariableName)
1093   Вызывает BodyContext.NewFunctionParameters.Add(Declarator)
1096 Объявляет — FFunctionDefinition* NewEntryFunction = CreateNewEntryFunction(Body, EntryFunction->Prototype->ReturnType, BodyContext.NewFunctionParameters, EntryFunction->Prototype->Attributes);
1097 Записывает в NewEntryFunction->Prototype->ReturnSemantic значение EntryFunction->Prototype->ReturnSemantic
1099 Вызывает WriteGeneratedInCode(NewEntryFunction, BodyContext.NewStructs, GeneratedCode)
1101 Записывает в EntryPoint значение NewEntryFunction->Prototype->Identifier->ToString()
1102 Записывает в bSuccess значение true
```

<a id="sym-948018"></a>

## FRemoveUnusedInputs::ProcessOriginalParameters

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1105 · function

```
bool FRemoveUnusedInputs::ProcessOriginalParameters(CrossCompiler::AST::FFunctionDefinition * EntryFunction,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FInputsBodyContext & BodyContext)
```

AST · строки 1105–1148

```
1107 Объявляет — using namespace CrossCompiler::AST;
1108 Перебор — for (FNode* ParamNode : EntryFunction->Prototype->Parameters)
1110   Объявляет — FParameterDeclarator* ParameterDeclarator = ParamNode->AsParameterDeclarator();
1111   Вызывает check(ParameterDeclarator)
1112   Если (!ParameterDeclarator->Type->Qualifier.bOut)
1114     Если (ParameterDeclarator->Semantic)
1116       Вызывает ProcessSimpleInParameter(ParameterDeclarator, BodyContext)
1118     Иначе
1121       Объявляет — FStructSpecifier* OriginalStructSpecifier = FindStructSpecifier(MiniSymbolTable, ParameterDeclarator->Type->Specifier->TypeName);
1122       Если (OriginalStructSpecifier)
1124         Если (!ProcessStructInParameter(ParameterDeclarator, OriginalStructSpecifier, MiniSymbolTable, BodyContext))
1126           Возвращает false
1129       Иначе
1129         Если (CheckSimpleVectorType(ParameterDeclarator->Type->Specifier->TypeName))
1131           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedInputs: Function %s with in parameter %s doesn't have a return semantic"), *EntryPoint, ParameterDeclarator->Identifier->GetData()))
1132           Возвращает false
1134         Иначе
1136           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedInputs: Invalid return type %s for in parameter %s for function %s"), ParameterDeclarator->Type->Specifier->TypeName, ParameterDeclarator->Identifier->GetData(), *EntryPoint))
1137           Возвращает false
1141   Иначе
1144     Вызывает BodyContext.NewFunctionParameters.Add(ParameterDeclarator)
1147 Возвращает true
```

<a id="sym-948019"></a>

## FRemoveUnusedInputs::ProcessStructInParameter

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1150 · function

```
bool FRemoveUnusedInputs::ProcessStructInParameter(CrossCompiler::AST::FParameterDeclarator * ParameterDeclarator,CrossCompiler::AST::FStructSpecifier * OriginalStructSpecifier,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FInputsBodyContext & BodyContext)
```

AST · строки 1150–1167

```
1152 Объявляет — using namespace CrossCompiler::AST;
1154 Объявляет — auto* Zero = new(Allocator) FExpression(Allocator, EOperators::Literal, SourceInfo);
1155 Записывает в Zero->LiteralType значение CrossCompiler::ELiteralType::Integer
1156 Записывает в Zero->Identifier значение FIdentifier::New(Allocator,TEXTVIEW("0"))
1157 Объявляет — auto* Initializer = new(Allocator) FUnaryExpression(Allocator, EOperators::TypeCast, Zero, SourceInfo);
1158 Записывает в Initializer->TypeSpecifier значение MakeSimpleType(OriginalStructSpecifier->Name)->Specifier
1163 Объявляет — auto* LocalStructVariable = CreateLocalVariable(OriginalStructSpecifier->Name, ParameterDeclarator->Identifier, Initializer);
1164 Вызывает BodyContext.PreInstructions.Add(LocalStructVariable)
1166 Возвращает AddUsedInputMembers(BodyContext.NewInputStruct, BodyContext.InputVariableName, OriginalStructSpecifier, ParameterDeclarator->Identifier->GetData(), MiniSymbolTable, BodyContext)
```

<a id="sym-948020"></a>

## FRemoveUnusedInputs::IsSemanticUsed

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1169 · function

```
bool FRemoveUnusedInputs::IsSemanticUsed(const TCHAR * SemanticName)
```

AST · строки 1169–1185

```
1171 Если (bLeaveAllUsed || IsStringInArray(UsedInputs, SemanticName))
1173   Возвращает true
1177 Если (!FCString::Stristr(SemanticName, TEXT("_centroid")))
1179   Объявляет — FString Centroid = SemanticName;
1180   Обновляет Centroid операцией += с "_centroid"
1181   Возвращает IsStringInArray(UsedInputs, SemanticName)
1184 Возвращает false
```

<a id="sym-948021"></a>

## FRemoveUnusedInputs::IsSemanticUsed

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1187 · function

```
bool FRemoveUnusedInputs::IsSemanticUsed(const CrossCompiler::AST::FSemanticSpecifier * Semantic)
```

AST · строки 1187–1190

```
1189 Возвращает Semantic ? IsSemanticUsed(Semantic->Semantic) : false
```

<a id="sym-948022"></a>

## FRemoveUnusedInputs::ProcessSimpleInParameter

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1192 · function

```
void FRemoveUnusedInputs::ProcessSimpleInParameter(CrossCompiler::AST::FParameterDeclarator * ParameterDeclarator,FInputsBodyContext & BodyContext)
```

AST · строки 1192–1233

```
1194 Объявляет — using namespace CrossCompiler::AST;
1196 Объявляет — FExpression* Initializer = nullptr;
1198 Объявляет — bool bRequiresToBeOnInputStruct = IsSemanticUsed(ParameterDeclarator->Semantic);
1199 Если (bRequiresToBeOnInputStruct)
1202   Объявляет — auto* MemberDeclaratorList = new(Allocator) FDeclaratorList(Allocator, SourceInfo);
1203   Записывает в MemberDeclaratorList->Type значение CloneType(ParameterDeclarator->Type)
1204   Объявляет — auto* MemberDeclaration = new(Allocator) FDeclaration(Allocator, SourceInfo);
1205   Записывает в MemberDeclaration->Identifier значение ParameterDeclarator->Identifier
1206   Записывает в MemberDeclaration->Semantic значение new(Allocator) FSemanticSpecifier(Allocator, ParameterDeclarator->Semantic->Semantic, SourceInfo)
1207   Вызывает MemberDeclaratorList->Declarations.Add(MemberDeclaration)
1210   Вызывает check(BodyContext.NewInputStruct)
1211   Вызывает BodyContext.NewInputStruct->Members.Add(MemberDeclaratorList)
1214   Объявляет — FString ParameterName = BodyContext.InputVariableName;
1215   Обновляет ParameterName операцией += с TEXT(".")
1216   Обновляет ParameterName операцией += с ParameterDeclarator->Identifier->ToStringView()
1217   Записывает в Initializer значение MakeIdentifierExpression(Allocator, *ParameterName, SourceInfo)
1219 Иначе
1222   Объявляет — auto* Zero = new(Allocator) FExpression(Allocator, EOperators::Literal, SourceInfo);
1223   Записывает в Zero->LiteralType значение CrossCompiler::ELiteralType::Integer
1224   Записывает в Zero->Identifier значение FIdentifier::New(Allocator, TEXTVIEW("0"))
1225   Записывает в Initializer значение new(Allocator) FUnaryExpression(Allocator, EOperators::TypeCast, Zero, SourceInfo)
1226   Записывает в Initializer->TypeSpecifier значение ParameterDeclarator->Type->Specifier
1228   Вызывает RemovedSemantics.Add(ParameterDeclarator->Semantic->Semantic)
1231 Объявляет — auto* LocalVar = CreateLocalVariable(ParameterDeclarator->Type->Specifier->TypeName, ParameterDeclarator->Identifier, Initializer);
1232 Вызывает BodyContext.PreInstructions.Add(LocalVar)
```

<a id="sym-948023"></a>

## FRemoveUnusedInputs::WriteGeneratedInCode

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1235 · function

```
void FRemoveUnusedInputs::WriteGeneratedInCode(CrossCompiler::AST::FFunctionDefinition * NewEntryFunction,TArray<CrossCompiler::AST::FStructSpecifier * > & NewStructs,FString & OutGeneratedCode)
```

AST · строки 1235–1269

```
1237 Объявляет — CrossCompiler::AST::FASTWriter Writer(OutGeneratedCode);
1238 Записывает в GeneratedCode значение TEXT("#line 1 \"RemoveUnusedInputs.usf\"\n// Generated Entry Point: ")
1239 Обновляет GeneratedCode операцией += с NewEntryFunction->Prototype->Identifier->ToStringView()
1240 Обновляет GeneratedCode операцией += с TEXT("\n")
1241 Если (UsedInputs.Num() > 0)
1243   Обновляет GeneratedCode операцией += с TEXT("// Requested UsedInputs:")
1244   Цикл — for (int32 Index = 0; Index < UsedInputs.Num(); ++Index)
1246     Обновляет GeneratedCode операцией += с (Index == 0) ? TEXT(" ") : TEXT(", ")
1247     Обновляет GeneratedCode операцией += с UsedInputs[Index]
1249   Обновляет GeneratedCode операцией += с TEXT("\n")
1251 Если (RemovedSemantics.Num() > 0)
1253   Обновляет GeneratedCode операцией += с TEXT("// Removed Inputs:")
1254   Цикл — for (int32 Index = 0; Index < RemovedSemantics.Num(); ++Index)
1256     Обновляет GeneratedCode операцией += с (Index == 0) ? TEXT(" ") : TEXT(", ")
1257     Обновляет GeneratedCode операцией += с RemovedSemantics[Index]
1259   Обновляет GeneratedCode операцией += с TEXT("\n")
1261 Перебор — for (auto* Struct : NewStructs)
1263   Объявляет — auto* Declarator = new(Allocator)CrossCompiler::AST::FDeclaratorList(Allocator, SourceInfo);
1264   Вызывает Declarator->Declarations.Add(Struct)
1265   Вызывает Declarator->Write(Writer)
1267 Вызывает NewEntryFunction->Write(Writer)
```

<a id="sym-948024"></a>

## FRemoveUnusedInputs::AddUsedInputMembers

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1271 · function

```
bool FRemoveUnusedInputs::AddUsedInputMembers(CrossCompiler::AST::FStructSpecifier * DestStruct,const TCHAR * DestPrefix,CrossCompiler::AST::FStructSpecifier * SourceStruct,const TCHAR * SourcePrefix,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FBodyContext & BodyContext)
```

AST · строки 1271–1398

```
1273 Объявляет — using namespace CrossCompiler::AST;
1275 Перебор — for (auto* Member : SourceStruct->Members)
1277   Объявляет — FDeclaratorList* MemberDeclarator = Member->AsDeclaratorList();
1278   Если (MemberDeclarator)
1280     Перебор — for (auto* DeclarationNode : MemberDeclarator->Declarations)
1282       Объявляет — FDeclaration* MemberDeclaration = DeclarationNode->AsDeclaration();
1283       Вызывает check(MemberDeclaration)
1284       Если (MemberDeclaration->Semantic)
1286         Если (MemberDeclaration->bIsArray)
1288           Объявляет — uint32 ArrayLength = 0;
1289           Если (!GetArrayLength(MemberDeclaration, ArrayLength))
1291             Возвращает false
1294           Объявляет — uint32 StartIndex = 0;
1295           Объявляет — TCHAR* ElementSemanticPrefix = GetNonDigitSemanticPrefix(Allocator, MemberDeclaration->Semantic->Semantic, StartIndex);
1296           Если (!ElementSemanticPrefix)
1298             Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedInputs: Member (%s) %s : %s is expected to have an indexed semantic!"), MemberDeclarator->Type->Specifier->TypeName, MemberDeclaration->Identifier->GetData(), MemberDeclaration->Semantic->Semantic))
1302             Объявляет — auto* NewDeclaratorList = new(Allocator) FDeclaratorList(Allocator, MemberDeclarator->SourceInfo);
1303             Записывает в NewDeclaratorList->Type значение CloneType(MemberDeclarator->Type)
1304             Вызывает NewDeclaratorList->Declarations.Add(MemberDeclaration)
1305             Вызывает DestStruct->Members.Add(NewDeclaratorList)
1308             Вызывает CopyMember(MemberDeclaration, SourcePrefix, DestPrefix, BodyContext.PreInstructions)
1310           Иначе
1312             Цикл — for (uint32 Index = 0; Index < ArrayLength; ++Index)
1314               Объявляет — TCHAR* ElementSemantic = MakeIndexedSemantic(Allocator, ElementSemanticPrefix, StartIndex + Index);
1315               Если (IsSemanticUsed(ElementSemantic))
1317                 Объявляет — auto* NewMemberDeclaration = new(Allocator) FDeclaration(Allocator, MemberDeclaration->SourceInfo);
1318                 Записывает в NewMemberDeclaration->Semantic значение new(Allocator) FSemanticSpecifier(Allocator, ElementSemantic, MemberDeclaration->SourceInfo)
1319                 Записывает в NewMemberDeclaration->Identifier значение FIdentifier::New(Allocator, FString::Printf(TEXT("%s_%d"), MemberDeclaration->Identifier->GetData(), Index))
1322                 Объявляет — auto* NewDeclaratorList = new(Allocator) FDeclaratorList(Allocator, MemberDeclarator->SourceInfo);
1323                 Записывает в NewDeclaratorList->Type значение CloneType(MemberDeclarator->Type)
1324                 Вызывает NewDeclaratorList->Declarations.Add(NewMemberDeclaration)
1325                 Вызывает DestStruct->Members.Add(NewDeclaratorList)
1327                 Объявляет — FString LHSElement = FString::Printf(TEXT("%s.%s[%d]"), SourcePrefix, MemberDeclaration->Identifier->GetData(), Index);
1328                 Объявляет — FString RHSElement = FString::Printf(TEXT("%s.%s"), DestPrefix, NewMemberDeclaration->Identifier->GetData());
1330                 Объявляет — auto* LHS = MakeIdentifierExpression(Allocator, *LHSElement, SourceInfo);
1331                 Объявляет — auto* RHS = MakeIdentifierExpression(Allocator, *RHSElement, SourceInfo);
1332                 Объявляет — auto* Assignment = new(Allocator) FBinaryExpression(Allocator, EOperators::Assign, LHS, RHS, SourceInfo);
1333                 Вызывает BodyContext.PreInstructions.Add(new(Allocator) FExpressionStatement(Allocator, Assignment, SourceInfo))
1335               Иначе
1337                 Вызывает RemovedSemantics.Add(ElementSemantic)
1342         Иначе
1342           Если (IsSemanticUsed(MemberDeclaration->Semantic))
1345             Объявляет — auto* NewDeclaratorList = new(Allocator) FDeclaratorList(Allocator, MemberDeclarator->SourceInfo);
1346             Записывает в NewDeclaratorList->Type значение CloneType(MemberDeclarator->Type)
1347             Вызывает NewDeclaratorList->Declarations.Add(MemberDeclaration)
1348             Вызывает DestStruct->Members.Add(NewDeclaratorList)
1351             Вызывает CopyMember(MemberDeclaration, SourcePrefix, DestPrefix, BodyContext.PreInstructions)
1353           Иначе
1365             Вызывает RemovedSemantics.Add(MemberDeclaration->Semantic->Semantic)
1368       Иначе
1370         Если (!MemberDeclarator->Type || !MemberDeclarator->Type->Specifier || !MemberDeclarator->Type->Specifier->TypeName)
1372           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedInputs: Internal error tracking down nested type %s"), MemberDeclaration->Identifier->GetData()))
1373           Возвращает false
1377         Объявляет — FStructSpecifier* NestedStructSpecifier = FindStructSpecifier(MiniSymbolTable, MemberDeclarator->Type->Specifier->TypeName);
1378         Если (!NestedStructSpecifier)
1380           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedInputs: Member (%s) %s is expected to have a semantic!"), MemberDeclarator->Type->Specifier->TypeName, MemberDeclaration->Identifier->GetData()))
1381           Возвращает false
1385         Объявляет — FString NewSourcePrefix = SourcePrefix;
1386         Обновляет NewSourcePrefix операцией += с TEXT(".")
1387         Обновляет NewSourcePrefix операцией += с MemberDeclaration->Identifier->ToStringView()
1388         Вызывает AddUsedInputMembers(DestStruct, DestPrefix, NestedStructSpecifier, *NewSourcePrefix, MiniSymbolTable, BodyContext)
1392   Иначе
1394     Вызывает check(0)
1397 Возвращает true
```

<a id="sym-948025"></a>

## UE::HlslParser::RemoveUnusedInputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1404 · function

```
bool UE::HlslParser::RemoveUnusedInputs(FString & InOutSourceCode,TConstArrayView<FStringView> InUsedInputs,TConstArrayView<FScopedDeclarations> InScopedDeclarations,FString & InOutEntryPoint,TArray<FString> & OutErrors)
```

AST · строки 1404–1451

```
1410 Объявляет — FString DummyFilename(TEXT("/Engine/Private/RemoveUnusedInputs.usf"));
1411 Объявляет — FRemoveUnusedInputs Data(InUsedInputs);
1412 Записывает в Data.EntryPoint значение InOutEntryPoint
1413 Объявляет — CrossCompiler::FCompilerMessages Messages;
1414 Объявляет — auto Lambda = [&Data](CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes) { Data.Allocator = Allocator; Data.RemoveUnusedInputs(ASTNodes); if (!Data.bSuccess) { int i = 0; ++i; } };
1424 Если (!CrossCompiler::Parser::Parse(InOutSourceCode, DummyFilename, Messages, InScopedDeclarations, Lambda))
1426   Вызывает Data.Errors.Add(FString(TEXT("RemoveUnusedInputs: Failed to compile!")))
1427   Записывает в OutErrors значение Data.Errors
1428   Перебор — for (auto& Message : Messages.MessageList)
1430     Вызывает OutErrors.Add(Message.Message)
1432   Возвращает false
1435 Перебор — for (auto& Message : Messages.MessageList)
1437   Вызывает OutErrors.Add(Message.Message)
1440 Если (Data.bSuccess)
1442   Обновляет InOutSourceCode операцией += с (TCHAR)'\n'
1443   Обновляет InOutSourceCode операцией += с Data.GeneratedCode
1444   Записывает в InOutEntryPoint значение Data.EntryPoint
1446   Возвращает true
1449 Записывает в OutErrors значение Data.Errors
1450 Возвращает false
```

<a id="sym-948026"></a>

## UE::HlslParser::RemoveUnusedInputs::__anon9cf510a80402

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1415 · function

```
UE::HlslParser::RemoveUnusedInputs::__anon9cf510a80402(CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes)
```

Лямбда AST · строки 1415–1423

```
1414 Захват лямбды — [&Data]
1416 Записывает в Data.Allocator значение Allocator
1417 Вызывает Data.RemoveUnusedInputs(ASTNodes)
1418 Если (!Data.bSuccess)
1420   Объявляет — int i = 0;
1421   Операция — ++i
```

<a id="sym-948027"></a>

## UE::HlslParser::RemoveUnusedInputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1453 · function

```
bool UE::HlslParser::RemoveUnusedInputs(FString & InOutSourceCode,const TArray<FString> & InInputs,FString & EntryPoint,TArray<FString> & OutErrors)
```

AST · строки 1453–1457

```
1455 Объявляет — const TArray<FStringView> Inputs(MakeArrayView(InInputs));
1456 Возвращает RemoveUnusedInputs(InOutSourceCode, Inputs, {}, EntryPoint, OutErrors)
```

<a id="sym-948028"></a>

## FFindEntryPointParameters::FFindEntryPointParameters

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1472 · function

```
FFindEntryPointParameters::FFindEntryPointParameters(const FStringView & EntryPoint,UE::HlslParser::EShaderParameterStorageClass SemanticsStorageClass)
```

AST · строки 1472–1478

```
1472 Инициализирует — : EntryPoint(EntryPoint), bFindOutputSemantics(SemanticsStorageClass == UE::HlslParser::EShaderParameterStorageClass::Output), bSuccess(false), Allocator(nullptr)
1477 Пустое тело функции.
```

<a id="sym-948029"></a>

## FFindEntryPointParameters::FindEntryPointAndPopulateSymbolTable

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1480 · function

```
CrossCompiler::AST::FFunctionDefinition * FFindEntryPointParameters::FindEntryPointAndPopulateSymbolTable(CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes,TArray<CrossCompiler::AST::FStructSpecifier * > & OutMiniSymbolTable)
```

AST · строки 1480–1508

```
1482 Объявляет — using namespace CrossCompiler::AST;
1483 Объявляет — FFunctionDefinition* EntryFunction = nullptr;
1484 Цикл — for (int32 Index = 0; Index < ASTNodes.Num(); ++Index)
1486   Объявляет — FNode* Node = ASTNodes[Index];
1487   Если (FDeclaratorList* DeclaratorList = Node->AsDeclaratorList())
1489     Если (FStructSpecifier* StructSpecifier = DeclaratorList->Type->Specifier->Structure)
1492       Если (StructSpecifier->Name)
1494         Вызывает OutMiniSymbolTable.Add(StructSpecifier)
1498   Иначе
1498     Если (FFunctionDefinition* FunctionDefinition = Node->AsFunctionDefinition())
1500       Если (FunctionDefinition->Prototype->Identifier->Equals(EntryPoint))
1502         Записывает в EntryFunction значение FunctionDefinition
1507 Возвращает EntryFunction
```

<a id="sym-948030"></a>

## FFindEntryPointParameters::FindStructSpecifier

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1510 · function

```
CrossCompiler::AST::FStructSpecifier * FFindEntryPointParameters::FindStructSpecifier(TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,const TCHAR * StructName)
```

AST · строки 1510–1520

```
1512 Перебор — for (auto* StructSpecifier : MiniSymbolTable)
1514   Если (!FCString::Strcmp(StructSpecifier->Name, StructName))
1516     Возвращает StructSpecifier
1519 Возвращает nullptr
```

<a id="sym-948031"></a>

## FFindEntryPointParameters::ProcessParameterSemantic

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1522 · function

```
bool FFindEntryPointParameters::ProcessParameterSemantic(CrossCompiler::AST::FSemanticSpecifier & SemanticSpecifier,const TCHAR * ParameterIdentifier,bool bIsOutput)
```

AST · строки 1522–1538

```
1524 Если (const TCHAR* SemanticName = SemanticSpecifier.Semantic)
1526   Если (bFindOutputSemantics == bIsOutput)
1528     Вызывает FoundSemantics.Add(SemanticName)
1530   Возвращает true
1532 Иначе
1534   Вызывает check(ParameterIdentifier)
1535   Вызывает Errors.Add(FString::Printf(TEXT("FindEntryPointParameters: Function %s with parameter %s doesn't have a valid semantic name"), *EntryPoint, ParameterIdentifier))
1536   Возвращает false
```

<a id="sym-948032"></a>

## FFindEntryPointParameters::ProcessStructParameterSemantics

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1540 · function

```
bool FFindEntryPointParameters::ProcessStructParameterSemantics(CrossCompiler::AST::FStructSpecifier & StructSpecifier,TArray<CrossCompiler::AST::FStructSpecifier * > & SymbolTable,bool bIsOutput)
```

AST · строки 1540–1582

```
1542 Объявляет — using namespace CrossCompiler::AST;
1543 Перебор — for (FNode* MemberNode : StructSpecifier.Members)
1545   Объявляет — FDeclaratorList* DeclList = MemberNode->AsDeclaratorList();
1546   Если (!DeclList)
1548     Переходит к следующей итерации — continue;
1550   Перебор — for (FNode* MemberNodeDecl : DeclList->Declarations)
1552     Если (FDeclaration* MemberDecl = MemberNodeDecl->AsDeclaration())
1554       Если (FSemanticSpecifier* Semantic = MemberDecl->Semantic)
1556         Если (!ProcessParameterSemantic(*Semantic, MemberDecl->Identifier->GetData(), bIsOutput))
1558           Возвращает false
1561       Иначе
1561         Если (FStructSpecifier* SubStructSpecifier = FindStructSpecifier(SymbolTable, DeclList->Type->Specifier->TypeName))
1563           Если (!ProcessStructParameterSemantics(*SubStructSpecifier, SymbolTable, bIsOutput))
1565             Возвращает false
1568         Иначе
1568           Если (CheckSimpleVectorType(DeclList->Type->Specifier->TypeName))
1570             Вызывает Errors.Add(FString::Printf(TEXT("FindEntryPointParameters: Function %s with parameter %s doesn't have a return semantic"), *EntryPoint, MemberDecl->Identifier->GetData()))
1571             Возвращает false
1573           Иначе
1575             Вызывает Errors.Add(FString::Printf(TEXT("FindEntryPointParameters: Invalid return type %s for parameter %s in function %s"), DeclList->Type->Specifier->TypeName, MemberDecl->Identifier->GetData(), *EntryPoint))
1576             Возвращает false
1581 Возвращает true
```

<a id="sym-948033"></a>

## FFindEntryPointParameters::ProcessFunctionParameters

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1584 · function

```
bool FFindEntryPointParameters::ProcessFunctionParameters(CrossCompiler::AST::FFunctionDefinition * EntryFunction,TArray<CrossCompiler::AST::FStructSpecifier * > & SymbolTable)
```

AST · строки 1584–1618

```
1586 Объявляет — using namespace CrossCompiler::AST;
1587 Перебор — for (FNode* ParamNode : EntryFunction->Prototype->Parameters)
1589   Объявляет — FParameterDeclarator* ParameterDeclarator = ParamNode->AsParameterDeclarator();
1590   Вызывает check(ParameterDeclarator)
1591   Объявляет — const bool bIsOutput = ParameterDeclarator->Type->Qualifier.bOut;
1592   Если (FSemanticSpecifier* Semantic = ParameterDeclarator->Semantic)
1594     Если (!ProcessParameterSemantic(*Semantic, ParameterDeclarator->Identifier->GetData(), bIsOutput))
1596       Возвращает false
1599   Иначе
1599     Если (FStructSpecifier* StructSpecifier = FindStructSpecifier(SymbolTable, ParameterDeclarator->Type->Specifier->TypeName))
1601       Если (!ProcessStructParameterSemantics(*StructSpecifier, SymbolTable, bIsOutput))
1603         Возвращает false
1606     Иначе
1606       Если (CheckSimpleVectorType(ParameterDeclarator->Type->Specifier->TypeName))
1608         Вызывает Errors.Add(FString::Printf(TEXT("FindEntryPointParameters: Function %s with parameter %s doesn't have a return semantic"), *EntryPoint, ParameterDeclarator->Identifier->GetData()))
1609         Возвращает false
1611       Иначе
1613         Вызывает Errors.Add(FString::Printf(TEXT("FindEntryPointParameters: Invalid return type %s for parameter %s in function %s"), ParameterDeclarator->Type->Specifier->TypeName, ParameterDeclarator->Identifier->GetData(), *EntryPoint))
1614         Возвращает false
1617 Возвращает true
```

<a id="sym-948034"></a>

## FFindEntryPointParameters::FindEntryPointParameters

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1620 · function

```
void FFindEntryPointParameters::FindEntryPointParameters(CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)
```

AST · строки 1620–1641

```
1622 Объявляет — using namespace CrossCompiler::AST;
1625 Объявляет — TArray<FStructSpecifier*> SymbolTable;
1626 Объявляет — FFunctionDefinition* EntryFunction = FindEntryPointAndPopulateSymbolTable(ASTNodes, SymbolTable);
1627 Если (!EntryFunction)
1629   Вызывает Errors.Add(FString::Printf(TEXT("FindEntryPointParameters: Unable to find entry point %s"), *EntryPoint))
1630   Записывает в bSuccess значение false
1631   Завершает вызов без значения
1634 Если (!ProcessFunctionParameters(EntryFunction, SymbolTable))
1636   Записывает в bSuccess значение false
1637   Завершает вызов без значения
1640 Записывает в bSuccess значение true
```

<a id="sym-948035"></a>

## UE::HlslParser::FindEntryPointParameters

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1647 · function

```
bool UE::HlslParser::FindEntryPointParameters(const FString & InSourceCode,const FString & InEntryPoint,EShaderParameterStorageClass ParameterStorageClass,TConstArrayView<FScopedDeclarations> InScopedDeclarations,TArray<FString> & OutParameterSemantics,TArray<FString> & OutErrors)
```

AST · строки 1647–1689

```
1655 Вызывает check(ParameterStorageClass == EShaderParameterStorageClass::Input || ParameterStorageClass == EShaderParameterStorageClass::Output)
1657 Объявляет — FString DummyFilename(TEXT("/Engine/Private/FindEntryPointParameters.usf"));
1658 Объявляет — FFindEntryPointParameters Data(InEntryPoint, ParameterStorageClass);
1659 Объявляет — auto ResultCallbackFunction = [&Data](CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes) -> void { Data.Allocator = Allocator; Data.FindEntryPointParameters(ASTNodes); };
1664 Объявляет — CrossCompiler::FCompilerMessages Messages;
1665 Если (!CrossCompiler::Parser::Parse(InSourceCode, DummyFilename, Messages, InScopedDeclarations, ResultCallbackFunction))
1667   Вызывает Data.Errors.Add(FString(TEXT("FindEntryPointParameters: Failed to parse HLSL source!")))
1668   Записывает в OutErrors значение MoveTemp(Data.Errors)
1669   Перебор — for (auto& Message : Messages.MessageList)
1671     Вызывает OutErrors.Add(Message.Message)
1673   Возвращает false
1676 Перебор — for (auto& Message : Messages.MessageList)
1678   Вызывает OutErrors.Add(Message.Message)
1681 Если (Data.bSuccess)
1683   Записывает в OutParameterSemantics значение MoveTemp(Data.FoundSemantics)
1684   Возвращает true
1687 Записывает в OutErrors значение MoveTemp(Data.Errors)
1688 Возвращает false
```

<a id="sym-948036"></a>

## UE::HlslParser::FindEntryPointParameters::__anon9cf510a80502

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1660 · function

```
void UE::HlslParser::FindEntryPointParameters::__anon9cf510a80502(CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes)
```

Лямбда AST · строки 1660–1663

```
1659 Захват лямбды — [&Data]
1661 Записывает в Data.Allocator значение Allocator
1662 Вызывает Data.FindEntryPointParameters(ASTNodes)
```

<a id="sym-948037"></a>

## UE::HlslParser::ForEachHlslIdentifier

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1691 · function

```
bool UE::HlslParser::ForEachHlslIdentifier(const FString & InSourceCode,const FString & InFilename,const TFunction<bool (FStringView)> & InIdentifierCallback)
```

AST · строки 1691–1717

```
1693 Объявляет — CrossCompiler::FCompilerMessages Messages;
1694 Объявляет — CrossCompiler::FHlslScanner Scanner(Messages);
1695 Если (!Scanner.Lex(InSourceCode, InFilename))
1697   Возвращает false
1700 Цикл с условием — while (Scanner.HasMoreTokens())
1702   Если (const CrossCompiler::FHlslToken* HlslToken = Scanner.GetCurrentToken())
1704     Если (HlslToken->Token == CrossCompiler::EHlslToken::Identifier)
1707       Если (!InIdentifierCallback(HlslToken->String))
1709         Выходит из ближайшего цикла или switch — break;
1713   Вызывает Scanner.Advance()
1716 Возвращает true
```

<a id="sym-948038"></a>

## FindFP16Type

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1727 · function

```
FStringView FindFP16Type(const FStringView TypeName)
```

AST · строки 1727–1741

```
1729 Объявляет — static const FStringView FloatTypes[9] = { TEXTVIEW("float"), TEXTVIEW("float2"), TEXTVIEW("float3"), TEXTVIEW("float4"), TEXTVIEW("float2x2"), TEXTVIEW("float3x3"), TEXTVIEW("float4x4"), TEXTVIEW("float3x4"), TEXTVIEW("float4x3") };
1730 Объявляет — static const FStringView HalfTypes[9] = { TEXTVIEW("half"), TEXTVIEW("half2"), TEXTVIEW("half3"), TEXTVIEW("half4"), TEXTVIEW("half2x2"), TEXTVIEW("half3x3"), TEXTVIEW("half4x4"), TEXTVIEW("half3x4"), TEXTVIEW("half4x3") };
1732 Цикл — for (int32 i = 0; i < 9; ++i)
1734   Если (TypeName.Equals(FloatTypes[i]))
1736     Возвращает HalfTypes[i]
1740 Возвращает {}
```

<a id="sym-948039"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1743 · function

```
void ConvertFromFP32ToFP16(const CrossCompiler::AST::FIdentifier * & IdentifierName,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1743–1749

```
1745 Объявляет — FStringView NewType = FindFP16Type(IdentifierName->ToStringView());
1746 Если (NewType.IsEmpty())
1746   Завершает вызов без значения
1747 Вызывает check(Allocator)
1748 Записывает в IdentifierName значение CrossCompiler::AST::FIdentifier::New(Allocator, NewType)
```

<a id="sym-948040"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1751 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FTypeSpecifier * Type,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1751–1757

```
1753 Объявляет — FStringView NewType = FindFP16Type(FStringView(Type->TypeName));
1754 Если (NewType.IsEmpty())
1754   Завершает вызов без значения
1755 Вызывает check(Allocator)
1756 Записывает в Type->TypeName значение Allocator->Strdup(NewType.GetData(), NewType.Len())
```

<a id="sym-948041"></a>

## ConvertFromFP32ToFP16Base

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1759 · prototype

```
void ConvertFromFP32ToFP16Base(CrossCompiler::AST::FNode * Node,CrossCompiler::FLinearAllocator * Allocator)
```

[Разбор связанной реализации](symbols-0949.md#sym-948052)

<a id="sym-948042"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1760 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FFunctionDefinition * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1760–1775

```
1762 Если (Node->Prototype->Identifier->Equals(TEXTVIEW("CalcSceneDepth")))
1764   Завершает вызов без значения
1766 Вызывает ConvertFromFP32ToFP16(Node->Prototype->ReturnType->Specifier, Allocator)
1767 Перебор — for (auto Elem : Node->Prototype->Parameters)
1769   Вызывает ConvertFromFP32ToFP16Base(Elem, Allocator)
1771 Перебор — for (auto Elem : Node->Body->Statements)
1773   Вызывает ConvertFromFP32ToFP16Base(Elem, Allocator)
```

<a id="sym-948043"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1778 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FParameterDeclarator * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1778–1788

```
1780 Если (Node->bIsArray)
1782   Если (!Node->Identifier->Equals(TEXTVIEW("MRT")))
1784     Завершает вызов без значения
1787 Вызывает ConvertFromFP32ToFP16(Node->Type->Specifier, Allocator)
```

<a id="sym-948044"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1790 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FDeclaratorList * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1790–1803

```
1792 Перебор — for (auto Elem : Node->Declarations)
1794   Если (Elem->AsDeclaration() && Elem->AsDeclaration()->bIsArray)
1796     Если (!Elem->AsDeclaration()->Identifier->Equals(TEXTVIEW("MRT")))
1798       Завершает вызов без значения
1802 Вызывает ConvertFromFP32ToFP16(Node->Type->Specifier, Allocator)
```

<a id="sym-948045"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1805 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FSelectionStatement * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1805–1815

```
1807 Если (Node->ThenStatement)
1809   Вызывает ConvertFromFP32ToFP16Base(Node->ThenStatement, Allocator)
1811 Если (Node->ElseStatement)
1813   Вызывает ConvertFromFP32ToFP16Base(Node->ElseStatement, Allocator)
```

<a id="sym-948046"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1817 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FIterationStatement * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1817–1831

```
1819 Если (Node->InitStatement)
1821   Вызывает ConvertFromFP32ToFP16Base(Node->InitStatement, Allocator)
1823 Если (Node->Condition)
1825   Вызывает ConvertFromFP32ToFP16Base(Node->Condition, Allocator)
1827 Если (Node->Body)
1829   Вызывает ConvertFromFP32ToFP16Base(Node->Body, Allocator)
```

<a id="sym-948047"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1833 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FCompoundStatement * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1833–1839

```
1835 Перебор — for (auto Statement : Node->Statements)
1837   Вызывает ConvertFromFP32ToFP16Base(Statement, Allocator)
```

<a id="sym-948048"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1841 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FSwitchStatement * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1841–1861

```
1843 Если (Node->Body == nullptr || Node->Body->CaseList == nullptr)
1845   Завершает вызов без значения
1847 Перебор — for (auto Elem : Node->Body->CaseList->Cases)
1849   Если (Elem == nullptr)
1851     Переходит к следующей итерации — continue;
1853   Перебор — for (auto Statement : Elem->Statements)
1855     Если (Statement)
1857       Вызывает ConvertFromFP32ToFP16Base(Statement, Allocator)
```

<a id="sym-948049"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1863 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FExpression * Expression,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1863–1893

```
1865 Если (Expression->Operator == CrossCompiler::AST::EOperators::Identifier)
1867   Вызывает ConvertFromFP32ToFP16(Expression->Identifier, Allocator)
1869 Если (Expression->Operator == CrossCompiler::AST::EOperators::TypeCast)
1871   Вызывает ConvertFromFP32ToFP16(Expression->TypeSpecifier, Allocator)
1873 Если (Expression->Operator == CrossCompiler::AST::EOperators::FieldSelection)
1875   Вызывает ConvertFromFP32ToFP16(Expression->Expressions[0], Allocator)
1877 Если (Expression->Operator == CrossCompiler::AST::EOperators::Assign)
1879   Вызывает ConvertFromFP32ToFP16(Expression->Expressions[0], Allocator)
1880   Вызывает ConvertFromFP32ToFP16(Expression->Expressions[1], Allocator)
1882 Если (Expression->Operator == CrossCompiler::AST::EOperators::FunctionCall)
1884   Если (Expression->Expressions[0])
1886     Вызывает ConvertFromFP32ToFP16(Expression->Expressions[0], Allocator)
1888   Перебор — for (auto SubExpression : Expression->Expressions)
1890     Вызывает ConvertFromFP32ToFP16(SubExpression, Allocator)
```

<a id="sym-948050"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1895 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FExpressionStatement * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1895–1902

```
1897 Если (Node->Expression == nullptr)
1899   Завершает вызов без значения
1901 Вызывает ConvertFromFP32ToFP16(Node->Expression, Allocator)
```

<a id="sym-948051"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1904 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FJumpStatement * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1904–1911

```
1906 Если (Node->OptionalExpression == nullptr)
1908   Завершает вызов без значения
1910 Вызывает ConvertFromFP32ToFP16(Node->OptionalExpression, Allocator)
```

<a id="sym-948052"></a>

## ConvertFromFP32ToFP16Base

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1913 · function

```
void ConvertFromFP32ToFP16Base(CrossCompiler::AST::FNode * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1913–1951

```
1915 Если (Node->AsFunctionDefinition())
1917   Вызывает ConvertFromFP32ToFP16(Node->AsFunctionDefinition(), Allocator)
1919 Если (Node->AsParameterDeclarator())
1921   Вызывает ConvertFromFP32ToFP16(Node->AsParameterDeclarator(), Allocator)
1923 Если (Node->AsDeclaratorList())
1925   Вызывает ConvertFromFP32ToFP16(Node->AsDeclaratorList(), Allocator)
1927 Если (Node->AsSelectionStatement())
1929   Вызывает ConvertFromFP32ToFP16(Node->AsSelectionStatement(), Allocator)
1931 Если (Node->AsSwitchStatement())
1933   Вызывает ConvertFromFP32ToFP16(Node->AsSwitchStatement(), Allocator)
1935 Если (Node->AsIterationStatement())
1937   Вызывает ConvertFromFP32ToFP16(Node->AsIterationStatement(), Allocator)
1939 Если (Node->AsCompoundStatement())
1941   Вызывает ConvertFromFP32ToFP16(Node->AsCompoundStatement(), Allocator)
1943 Если (Node->AsExpressionStatement())
1945   Вызывает ConvertFromFP32ToFP16(Node->AsExpressionStatement(), Allocator)
1947 Если (Node->AsJumpStatement())
1949   Вызывает ConvertFromFP32ToFP16(Node->AsJumpStatement(), Allocator)
```

<a id="sym-948053"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1953 · function

```
void ConvertFromFP32ToFP16(CrossCompiler::AST::FStructSpecifier * Node,CrossCompiler::FLinearAllocator * Allocator)
```

AST · строки 1953–1959

```
1955 Перебор — for (auto Member : Node->Members)
1957   Вызывает ConvertFromFP32ToFP16Base(Member, Allocator)
```

<a id="sym-948054"></a>

## HlslParserCallbackWrapperFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1961 · function

```
void HlslParserCallbackWrapperFP32ToFP16(void * CallbackData,CrossCompiler::FLinearAllocator * Allocator,CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)
```

AST · строки 1961–1994

```
1963 Объявляет — auto* ConvertData = (FConvertFP32ToFP16*)CallbackData;
1964 Объявляет — CrossCompiler::AST::FASTWriter writer(ConvertData->GeneratedCode);
1965 Объявляет — TMap<FString, bool> GlobalStructures;
1966 Перебор — for (auto Elem : ASTNodes)
1969   Если (Elem->AsParameterDeclarator())
1971     Вызывает GlobalStructures.Add(Elem->AsParameterDeclarator()->Type->Specifier->TypeName)
1973   Если (Elem->AsDeclaratorList())
1975     Вызывает GlobalStructures.Add(Elem->AsDeclaratorList()->Type->Specifier->TypeName)
1978 Перебор — for (auto Elem : ASTNodes)
1980   Если (Elem->AsFunctionDefinition())
1982     Вызывает ConvertFromFP32ToFP16(Elem->AsFunctionDefinition(), Allocator)
1984   Если (Elem->AsDeclaratorList() && Elem->AsDeclaratorList()->Type && Elem->AsDeclaratorList()->Type->Specifier->Structure)
1986     Если (!GlobalStructures.Contains(Elem->AsDeclaratorList()->Type->Specifier->Structure->Name))
1988       Вызывает ConvertFromFP32ToFP16(Elem->AsDeclaratorList()->Type->Specifier->Structure, Allocator)
1991   Вызывает Elem->Write(writer)
1993 Записывает в ConvertData->bSuccess значение true
```

<a id="sym-948055"></a>

## ConvertFromFP32ToFP16

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 1996 · function

```
bool ConvertFromFP32ToFP16(FString & InOutSourceCode,TArray<FString> & OutErrors)
```

AST · строки 1996–2025

```
1998 Объявляет — FString DummyFilename(TEXT("/Engine/Private/ConvertFP32ToFP16.usf"));
1999 Объявляет — CrossCompiler::FCompilerMessages Messages;
2000 Объявляет — FConvertFP32ToFP16 Data;
2001 Записывает в Data.Filename значение DummyFilename
2002 Записывает в Data.GeneratedCode значение ""
2003 Если (!CrossCompiler::Parser::Parse(InOutSourceCode, DummyFilename, Messages, {}, HlslParserCallbackWrapperFP32ToFP16, &Data))
2005   Вызывает OutErrors.Add(FString(TEXT("ConvertFP32ToFP16: Failed to compile!")))
2006   Перебор — for (auto& Message : Messages.MessageList)
2008     Вызывает OutErrors.Add(Message.Message)
2010   Возвращает false
2013 Перебор — for (auto& Message : Messages.MessageList)
2015   Вызывает OutErrors.Add(Message.Message)
2018 Если (Data.bSuccess)
2020   Записывает в InOutSourceCode значение Data.GeneratedCode
2021   Возвращает true
2024 Возвращает false
```

<a id="sym-948056"></a>

## UE::ShaderCompilerCommon::BuildDiagnosticsSourceInfoMsvc

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2029 · function

```
void UE::ShaderCompilerCommon::BuildDiagnosticsSourceInfoMsvc(TStringBuilder<1024> & DiagnosticsStringBuilder,const CrossCompiler::FSourceInfo & SourceInfo)
```

AST · строки 2029–2032

```
2031 Вызывает DiagnosticsStringBuilder.Appendf(TEXT("%s(%d,%d): "), SourceInfo.Filename != nullptr ? **SourceInfo.Filename : TEXT("<unknown>"), SourceInfo.Line, SourceInfo.Column)
```

<a id="sym-948057"></a>

## UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2034 · function

```
bool UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues(const FString & InSourceCode,TArray<FString> & OutErrors,const TCHAR * InSourceCodeFilename)
```

AST · строки 2034–2121

```
2036 Операция — struct FShaderValidationContext { TArray<FString> Errors; void Error(const FString& InMessage, const CrossCompiler::FSourceInfo* SourceInfo = nullptr) { if (SourceInfo) { TStringBuilder<1024> DiagnosticsStringBuilder; BuildDiagnosticsSourceInfoMsvc(DiagnosticsStringBuilder, *SourceInfo); Errors.Add(FString::Printf(TEXT("%s%s"), DiagnosticsStringBuilder.ToString(), *InMessage)); } else { Errors.Add(InMessage); } } void ValidateDeclarationIdentifier(const CrossCompiler::AST::FIdentifier* InIdentifier, const CrossCompiler::FSourceInfo* SourceInfo = nullptr) { // Validate identifier against fixed set of names that are known to cause problems with FXC if (InIdentifier->Equals(TEXTVIEW("sample"))) { Error(FString::Printf(TEXT("Identifier \"%s\" must not be used as parameter or declaration identifier. FXC (D3D11) will misinterpret it as interpolation qualifier type. Consider renaming it to \"Sample\"."), InIdentifier->GetData()), SourceInfo); } if (InIdentifier->Equals(TEXTVIEW("Buffer"))) { Error(FString::Printf(TEXT("Identifier \"%s\" must not be used as parameter or declaration identifier. FXC (D3D11) will misinterpret it as resource type. Consider adding the \"In\" or \"Out\" prefix."), InIdentifier->GetData()), SourceInfo); } } void ValidateFunctionDefinition(CrossCompiler::AST::FFunctionDefinition* FunctionDef) { check(FunctionDef->Prototype != nullptr); for (CrossCompiler::AST::FNode* Parameter : FunctionDef->Prototype->Parameters) { Validate(Parameter); } } void Validate(CrossCompiler::AST::FNode* Node) { check(Node); // Validate parameter and variable identifiers if (CrossCompiler::AST::FParameterDeclarator* ParameterDecl = Node->AsParameterDeclarator()) { ValidateDeclarationIdentifier(ParameterDecl->Identifier, &ParameterDecl->SourceInfo); } else if (CrossCompiler::AST::FDeclaration* Decl = Node->AsDeclaration()) { ValidateDeclarationIdentifier(Decl->Identifier, &Decl->SourceInfo); } else if (CrossCompiler::AST::FFunctionDefinition* FunctionDef = Node->AsFunctionDefinition()) { ValidateFunctionDefinition(FunctionDef); } } }
2095 Объявляет — FShaderValidationContext ValidationContext;
2097 Объявляет — auto ValidateASTLambda = [&ValidationContext](CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes) { for (CrossCompiler::AST::FNode* Node : ASTNodes) { ValidationContext.Validate(Node); } };
2105 Объявляет — CrossCompiler::FCompilerMessages Messages;
2106 Объявляет — const TCHAR* Filename = InSourceCodeFilename != nullptr ? InSourceCodeFilename : TEXT("ShaderValidation.Transient.usf");
2107 Если (!CrossCompiler::Parser::Parse(InSourceCode, Filename, Messages, {}, ValidateASTLambda))
2109   Вызывает OutErrors.Add(FString::Printf(TEXT("ValidateShaderAgainstKnownIssues: Failed to parse input file: %s"), Filename))
2110   Перебор — for (auto& Message : Messages.MessageList)
2112     Вызывает OutErrors.Add(Message.Message)
2114   Возвращает false
2118 Объявляет — const bool bSuccess = ValidationContext.Errors.IsEmpty();
2119 Записывает в OutErrors значение MoveTemp(ValidationContext.Errors)
2120 Возвращает bSuccess
```

<a id="sym-948058"></a>

## UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::Error

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2040 · function

```
void UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::Error(const FString & InMessage,const CrossCompiler::FSourceInfo * SourceInfo=nullptr)
```

AST · строки 2040–2052

```
2042 Если (SourceInfo)
2044   Объявляет — TStringBuilder<1024> DiagnosticsStringBuilder;
2045   Вызывает BuildDiagnosticsSourceInfoMsvc(DiagnosticsStringBuilder, *SourceInfo)
2046   Вызывает Errors.Add(FString::Printf(TEXT("%s%s"), DiagnosticsStringBuilder.ToString(), *InMessage))
2048 Иначе
2050   Вызывает Errors.Add(InMessage)
```

<a id="sym-948059"></a>

## UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::ValidateDeclarationIdentifier

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2054 · function

```
void UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::ValidateDeclarationIdentifier(const CrossCompiler::AST::FIdentifier * InIdentifier,const CrossCompiler::FSourceInfo * SourceInfo=nullptr)
```

AST · строки 2054–2065

```
2057 Если (InIdentifier->Equals(TEXTVIEW("sample")))
2059   Вызывает Error(FString::Printf(TEXT("Identifier \"%s\" must not be used as parameter or declaration identifier. FXC (D3D11) will misinterpret it as interpolation qualifier type. Consider renaming it to \"Sample\"."), InIdentifier->GetData()), SourceInfo)
2061 Если (InIdentifier->Equals(TEXTVIEW("Buffer")))
2063   Вызывает Error(FString::Printf(TEXT("Identifier \"%s\" must not be used as parameter or declaration identifier. FXC (D3D11) will misinterpret it as resource type. Consider adding the \"In\" or \"Out\" prefix."), InIdentifier->GetData()), SourceInfo)
```

<a id="sym-948060"></a>

## UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::ValidateFunctionDefinition

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2067 · function

```
void UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::ValidateFunctionDefinition(CrossCompiler::AST::FFunctionDefinition * FunctionDef)
```

AST · строки 2067–2074

```
2069 Вызывает check(FunctionDef->Prototype != nullptr)
2070 Перебор — for (CrossCompiler::AST::FNode* Parameter : FunctionDef->Prototype->Parameters)
2072   Вызывает Validate(Parameter)
```

<a id="sym-948061"></a>

## UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::Validate

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2076 · function

```
void UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::FShaderValidationContext::Validate(CrossCompiler::AST::FNode * Node)
```

AST · строки 2076–2092

```
2078 Вызывает check(Node)
2080 Если (CrossCompiler::AST::FParameterDeclarator* ParameterDecl = Node->AsParameterDeclarator())
2082   Вызывает ValidateDeclarationIdentifier(ParameterDecl->Identifier, &ParameterDecl->SourceInfo)
2084 Иначе
2084   Если (CrossCompiler::AST::FDeclaration* Decl = Node->AsDeclaration())
2086     Вызывает ValidateDeclarationIdentifier(Decl->Identifier, &Decl->SourceInfo)
2088   Иначе
2088     Если (CrossCompiler::AST::FFunctionDefinition* FunctionDef = Node->AsFunctionDefinition())
2090       Вызывает ValidateFunctionDefinition(FunctionDef)
```

<a id="sym-948062"></a>

## UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::__anon9cf510a80602

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2098 · function

```
UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues::__anon9cf510a80602(CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes)
```

Лямбда AST · строки 2098–2103

```
2097 Захват лямбды — [&ValidationContext]
2099 Перебор — for (CrossCompiler::AST::FNode* Node : ASTNodes)
2101   Вызывает ValidationContext.Validate(Node)
```

<a id="sym-948063"></a>

## VisitCompoundStatementChildren

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2124 · function

```
void VisitCompoundStatementChildren(CrossCompiler::AST::FCompoundStatement * InRoot,TFunction<void (CrossCompiler::AST::FNode * & Node)> Visitor)
```

AST · строки 2124–2194

```
2128 Объявляет — using namespace CrossCompiler::AST;
2130 Объявляет — TArray<FCompoundStatement*, TInlineAllocator<128>> Stack;
2131 Вызывает Stack.Push(InRoot)
2133 Объявляет — auto VisitAndConditionallyPushNode = [&Stack, &Visitor](FNode*& Node) { if (!Node) { return false; } bool bResult = false; if (FCompoundStatement* CompoundStatement = Node->AsCompoundStatement()) { Stack.Push(CompoundStatement); bResult = true; } Visitor(Node); return bResult; };
2152 Цикл с условием — while (!Stack.IsEmpty())
2154   Объявляет — FCompoundStatement* Node = Stack.Last();
2155   Вызывает Stack.Pop()
2157   Перебор — for (FNode*& ChildStatement : Node->Statements)
2159     Если (VisitAndConditionallyPushNode(ChildStatement))
2161       Переходит к следующей итерации — continue;
2164     Если (FSelectionStatement* SelectionStatement = ChildStatement->AsSelectionStatement())
2166       Цикл с условием — while (SelectionStatement)
2168         Вызывает VisitAndConditionallyPushNode(SelectionStatement->ThenStatement)
2169         Вызывает VisitAndConditionallyPushNode(SelectionStatement->ElseStatement)
2172         Записывает в SelectionStatement значение SelectionStatement->ElseStatement ? SelectionStatement->ElseStatement->AsSelectionStatement() : nullptr
2175     Иначе
2175       Если (FSwitchStatement* SwitchStatement = ChildStatement->AsSwitchStatement())
2177         Если (SwitchStatement->Body && SwitchStatement->Body->CaseList)
2179           Перебор — for (FCaseStatement* CaseStatement : SwitchStatement->Body->CaseList->Cases)
2181             Перебор — for (FNode*& CaseStatementChildNode : CaseStatement->Statements)
2183               Вызывает VisitAndConditionallyPushNode(CaseStatementChildNode)
2188       Иначе
2188         Если (FIterationStatement* IterationStatement = ChildStatement->AsIterationStatement())
2190           Вызывает VisitAndConditionallyPushNode(IterationStatement->Body)
```

<a id="sym-948064"></a>

## VisitCompoundStatementChildren::__anon9cf510a80702

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2134 · function

```
VisitCompoundStatementChildren::__anon9cf510a80702(FNode*& Node)
```

Лямбда AST · строки 2134–2150

```
2133 Захват лямбды — [&Stack, &Visitor]
2135 Если (!Node)
2137   Возвращает false
2140 Объявляет — bool bResult = false;
2141 Если (FCompoundStatement* CompoundStatement = Node->AsCompoundStatement())
2143   Вызывает Stack.Push(CompoundStatement)
2144   Записывает в bResult значение true
2147 Вызывает Visitor(Node)
2149 Возвращает bResult
```

<a id="sym-948065"></a>

## VisitFunctionIdentifiers

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2196 · function

```
void VisitFunctionIdentifiers(CrossCompiler::AST::FFunctionDefinition * FunctionDefinition,TFunction<void (CrossCompiler::AST::FIdentifier * Identifier)> ProcessIdentifier)
```

AST · строки 2196–2256

```
2200 Объявляет — using namespace CrossCompiler::AST;
2202 Объявляет — auto ProcessDeclaration = [&ProcessIdentifier](FDeclaration* DeclarationNode) { if (!DeclarationNode || !DeclarationNode->Identifier) { return; } ProcessIdentifier(DeclarationNode->Identifier); };
2212 Объявляет — auto ProcessDeclaratorList = [&ProcessDeclaration](FDeclaratorList* DeclaratorListNode) { for (FNode* InnerDeclarationNode : DeclaratorListNode->Declarations) { if (FDeclaration* InnerDeclaration = InnerDeclarationNode->AsDeclaration()) { ProcessDeclaration(InnerDeclaration); } } };
2223 Перебор — for (FNode* ParameterNode : FunctionDefinition->Prototype->Parameters)
2225   Объявляет — FParameterDeclarator* ParameterDeclarator = ParameterNode->AsParameterDeclarator();
2226   Если (!ParameterDeclarator)
2228     Переходит к следующей итерации — continue;
2231   Если (ParameterDeclarator->Identifier)
2233     Вызывает ProcessIdentifier(ParameterDeclarator->Identifier)
2237 Вызывает VisitCompoundStatementChildren(FunctionDefinition->Body, [&ProcessDeclaratorList, &ProcessDeclaration](FNode*& StatementNode) { if (FIterationStatement* IterationStatement = StatementNode->AsIterationStatement()) { FNode* InitStatementNode = IterationStatement->InitStatement; if (FDeclaratorList* DeclaratorListNode = InitStatementNode->AsDeclaratorList()) { ProcessDeclaratorList(DeclaratorListNode); } } else if (FDeclaration* Declaration = StatementNode->AsDeclaration()) { ProcessDeclaration(Declaration); } else if (FDeclaratorList* DeclaratorListNode = StatementNode->AsDeclaratorList()) { ProcessDeclaratorList(DeclaratorListNode); } })
```

<a id="sym-948066"></a>

## VisitFunctionIdentifiers::__anon9cf510a80802

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2203 · function

```
VisitFunctionIdentifiers::__anon9cf510a80802(FDeclaration* DeclarationNode)
```

Лямбда AST · строки 2203–2210

```
2202 Захват лямбды — [&ProcessIdentifier]
2204 Если (!DeclarationNode || !DeclarationNode->Identifier)
2206   Завершает вызов без значения
2209 Вызывает ProcessIdentifier(DeclarationNode->Identifier)
```

<a id="sym-948067"></a>

## VisitFunctionIdentifiers::__anon9cf510a80902

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2213 · function

```
VisitFunctionIdentifiers::__anon9cf510a80902(FDeclaratorList* DeclaratorListNode)
```

Лямбда AST · строки 2213–2221

```
2212 Захват лямбды — [&ProcessDeclaration]
2214 Перебор — for (FNode* InnerDeclarationNode : DeclaratorListNode->Declarations)
2216   Если (FDeclaration* InnerDeclaration = InnerDeclarationNode->AsDeclaration())
2218     Вызывает ProcessDeclaration(InnerDeclaration)
```

<a id="sym-948068"></a>

## VisitFunctionIdentifiers::__anon9cf510a80a02

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2238 · function

```
VisitFunctionIdentifiers::__anon9cf510a80a02(FNode*& StatementNode)
```

Лямбда AST · строки 2238–2255

```
2237 Захват лямбды — [&ProcessDeclaratorList, &ProcessDeclaration]
2239 Если (FIterationStatement* IterationStatement = StatementNode->AsIterationStatement())
2241   Объявляет — FNode* InitStatementNode = IterationStatement->InitStatement;
2242   Если (FDeclaratorList* DeclaratorListNode = InitStatementNode->AsDeclaratorList())
2244     Вызывает ProcessDeclaratorList(DeclaratorListNode)
2247 Иначе
2247   Если (FDeclaration* Declaration = StatementNode->AsDeclaration())
2249     Вызывает ProcessDeclaration(Declaration)
2251   Иначе
2251     Если (FDeclaratorList* DeclaratorListNode = StatementNode->AsDeclaratorList())
2253       Вызывает ProcessDeclaratorList(DeclaratorListNode)
```

<a id="sym-948069"></a>

## FormatSourceMessage

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2258 · function

```
FString FormatSourceMessage(const CrossCompiler::FSourceInfo & SourceInfo,const TCHAR * Message)
```

AST · строки 2258–2262

```
2260 Объявляет — const TCHAR* FileName = (SourceInfo.Filename && !SourceInfo.Filename->IsEmpty()) ? **SourceInfo.Filename : TEXT("<unknown>");
2261 Возвращает FString::Printf(TEXT("%s(%d,%d): %s\n"), FileName, SourceInfo.Line, SourceInfo.Column, Message)
```

<a id="sym-948070"></a>

## InlineFunction

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2264 · function

```
bool InlineFunction(FString & InOutSourceCode,FString & InOutEntryPoint,const FStringView FunctionToInline,TArray<FString> & OutErrors)
```

AST · строки 2264–2467

```
2266 Объявляет — using namespace CrossCompiler::AST;
2268 Объявляет — CrossCompiler::FNodeContainer ShaderNodes;
2270 Объявляет — CrossCompiler::FCompilerMessages CompilerMessages;
2271 Объявляет — TArray<UE::HlslParser::FScopedDeclarations> ScopedDeclarations;
2272 Если (!CrossCompiler::Parser::Parse(InOutSourceCode, TEXT("inliner.hlsl"), CompilerMessages, ScopedDeclarations, ShaderNodes))
2274   Перебор — for (const auto& Message : CompilerMessages.MessageList)
2276     Если (Message.bIsError)
2278       Вызывает OutErrors.Add(Message.Message)
2281   Возвращает false
2284 Объявляет — auto FindFirstFunctionByName = [&ShaderNodes](FStringView Name) -> FFunctionDefinition* { for (FNode* Node : ShaderNodes.Nodes) { FFunctionDefinition* FunctionDefinition = Node->AsFunctionDefinition(); if (FunctionDefinition && FunctionDefinition->Body && FunctionDefinition->Prototype->Identifier->Equals(Name)) { return FunctionDefinition; } } return nullptr; };
2298 Объявляет — FFunctionDefinition* EntryFunctionDefinition = FindFirstFunctionByName(InOutEntryPoint);
2299 Если (!EntryFunctionDefinition)
2301   Вызывает OutErrors.Add(TEXT("Could not find entry point function definition"))
2302   Возвращает false
2305 Объявляет — FFunctionDefinition* InlinedFunctionDefinition = FindFirstFunctionByName(FunctionToInline);
2306 Если (!InlinedFunctionDefinition || !InlinedFunctionDefinition->Body)
2308   Вызывает OutErrors.Add(TEXT("Could not find inlined function definition"))
2309   Возвращает false
2314 Объявляет — bool bInlinedFunctionCompatible = true;
2315 Вызывает VisitCompoundStatementChildren(InlinedFunctionDefinition->Body, [&bInlinedFunctionCompatible, &OutErrors] (FNode*& Node) { if (FJumpStatement* JumpStatement = Node->AsJumpStatement()) { if (JumpStatement->Type == EJumpType::Return) { OutErrors.Add(FormatSourceMessage(Node->SourceInfo, TEXT("Inlined functions may not have return statements. Out parameters must be used instead."))); bInlinedFunctionCompatible = false; } } })
2327 Если (!bInlinedFunctionCompatible)
2329   Возвращает false
2332 Объявляет — auto AddPrefixToIdentifier = [&ShaderNodes](FIdentifier* Identifier) { TStringBuilder<256> NewName; NewName << TEXT("INLINE_"); NewName << Identifier->ToStringView(); Identifier->Rename(&ShaderNodes.Allocator, NewName); };
2342 Вызывает VisitFunctionIdentifiers(InlinedFunctionDefinition, AddPrefixToIdentifier)
2344 Объявляет — CrossCompiler::FNodeContainer OutputNodes;
2346 Объявляет — auto AsCallToInlinedFunction = [&FunctionToInline](FNode* Statement) -> FExpressionStatement* { if (FExpressionStatement* ExpressionStatement = Statement->AsExpressionStatement()) { if (ExpressionStatement->Expression->Operator == EOperators::FunctionCall) { FFunctionExpression* FunctionExpression = static_cast<FFunctionExpression*>(ExpressionStatement->Expression); if (FunctionExpression->Callee->Identifier->Equals(FunctionToInline)) { return ExpressionStatement; } } } return nullptr; };
2363 Объявляет — const CrossCompiler::FSourceInfo SourceInfo;
2365 Объявляет — FFunctionDefinition* OutputFunction = OutputNodes.AllocNode<FFunctionDefinition>(SourceInfo);
2367 Объявляет — TStringBuilder<256> OptimizedEntryPoint;
2368 Операция — OptimizedEntryPoint << EntryFunctionDefinition->Prototype->Identifier->ToStringView()
2369 Операция — OptimizedEntryPoint << TEXTVIEW("__INLINED")
2371 Записывает в OutputFunction->Prototype значение EntryFunctionDefinition->Prototype
2372 Записывает в OutputFunction->Prototype->Identifier значение FIdentifier::New(&OutputNodes.Allocator, OptimizedEntryPoint)
2373 Записывает в OutputFunction->Body значение EntryFunctionDefinition->Body
2377 Вызывает VisitCompoundStatementChildren(OutputFunction->Body, [&bInlinedFunctionCompatible, &AsCallToInlinedFunction, &OutputNodes, &SourceInfo, InlinedFunctionDefinition] (FNode*& Node) { if (FExpressionStatement* CallExpressionStatement = AsCallToInlinedFunction(Node)) { FCompoundStatement* InlinedBody = OutputNodes.AllocNode<FCompoundStatement>(SourceInfo); const FExpression* CallExpression = CallExpressionStatement->Expression; // add declarations for function paramters const int32 NumParemeters = InlinedFunctionDefinition->Prototype->Parameters.Num(); const int32 NumProvidedParameters = CallExpression ? CallExpression->Expressions.Num() : 0; struct FOutParameter { FParameterDeclarator* Declarator = nullptr; FExpression* Expression = nullptr; }; TArray<FOutParameter> OutParameters; for (int32 ParamIndex = 0; ParamIndex < NumParemeters; ++ParamIndex) { FNode* FunParamNode = InlinedFunctionDefinition->Prototype->Parameters[ParamIndex]; FParameterDeclarator* FunParam = FunParamNode->AsParameterDeclarator(); check(FunParam); FDeclaration* LocalDeclaration = OutputNodes.AllocNode<FDeclaration>(SourceInfo); LocalDeclaration->Identifier = FunParam->Identifier; LocalDeclaration->Semantic = FunParam->Semantic; LocalDeclaration->bIsArray = FunParam->bIsArray; LocalDeclaration->ArraySize = FunParam->ArraySize; const bool bExclusiveOutParam = FunParam->Type->Qualifier.bOut && !FunParam->Type->Qualifier.bIn; FExpression* InitializerExpression = ParamIndex < NumProvidedParameters ? CallExpression->Expressions[ParamIndex] : LocalDeclaration->Initializer = FunParam->DefaultValue; if (!bExclusiveOutParam) { LocalDeclaration->Initializer = InitializerExpression; } FDeclaratorList* LocalDeclaratorList = OutputNodes.AllocNode<FDeclaratorList>(SourceInfo); LocalDeclaratorList->Type = OutputNodes.AllocNode<FFullySpecifiedType>(SourceInfo); LocalDeclaratorList->Type->Qualifier = FunParam->Type->Qualifier; // Clear in/out qualifiers when declaring the local LocalDeclaratorList->Type->Qualifier.bIn = 0; LocalDeclaratorList->Type->Qualifier.bOut = 0; LocalDeclaratorList->Type->Specifier = FunParam->Type->Specifier; // shallow clone LocalDeclaratorList->Declarations.Add(LocalDeclaration); InlinedBody->Statements.Add(LocalDeclaratorList); // Save the parameter description if (FunParam->Type->Qualifier.bOut) { FOutParameter OutParam; OutParam.Declarator = FunParam; OutParam.Expression = InitializerExpression; OutParameters.Add(OutParam); } } InlinedBody->Statements.Append(InlinedFunctionDefinition->Body->Statements); for (const FOutParameter& OutParam : OutParameters) { FExpression* RHS = OutputNodes.AllocNode<FExpression>(EOperators::Identifier, SourceInfo); RHS->Identifier = OutParam.Declarator->Identifier; FBinaryExpression* AssignmentExpression = OutputNodes.AllocNode<FBinaryExpression>(EOperators::Assign, OutParam.Expression, RHS, SourceInfo); FExpressionStatement* AssignmentStatement = OutputNodes.AllocNode<FExpressionStatement>(AssignmentExpression, SourceInfo); InlinedBody->Statements.Add(AssignmentStatement); } Node = InlinedBody; } })
2460 Объявляет — FASTWriter GeneratedCodeWriter(InOutSourceCode);
2462 Вызывает OutputFunction->Write(GeneratedCodeWriter)
2464 Записывает в InOutEntryPoint значение OptimizedEntryPoint
2466 Возвращает true
```

<a id="sym-948071"></a>

## InlineFunction::__anon9cf510a80b02

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2285 · function

```
FFunctionDefinition * InlineFunction::__anon9cf510a80b02(FStringView Name)
```

Лямбда AST · строки 2285–2296

```
2284 Захват лямбды — [&ShaderNodes]
2286 Перебор — for (FNode* Node : ShaderNodes.Nodes)
2288   Объявляет — FFunctionDefinition* FunctionDefinition = Node->AsFunctionDefinition();
2289   Если (FunctionDefinition && FunctionDefinition->Body && FunctionDefinition->Prototype->Identifier->Equals(Name))
2291     Возвращает FunctionDefinition
2295 Возвращает nullptr
```

<a id="sym-948072"></a>

## InlineFunction::__anon9cf510a80c02

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2316 · function

```
InlineFunction::__anon9cf510a80c02(FNode*& Node)
```

Лямбда AST · строки 2316–2325

```
2315 Захват лямбды — [&bInlinedFunctionCompatible, &OutErrors]
2317 Если (FJumpStatement* JumpStatement = Node->AsJumpStatement())
2319   Если (JumpStatement->Type == EJumpType::Return)
2321     Вызывает OutErrors.Add(FormatSourceMessage(Node->SourceInfo, TEXT("Inlined functions may not have return statements. Out parameters must be used instead.")))
2322     Записывает в bInlinedFunctionCompatible значение false
```

<a id="sym-948073"></a>

## InlineFunction::__anon9cf510a80d02

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2333 · function

```
InlineFunction::__anon9cf510a80d02(FIdentifier* Identifier)
```

Лямбда AST · строки 2333–2338

```
2332 Захват лямбды — [&ShaderNodes]
2334 Объявляет — TStringBuilder<256> NewName;
2335 Операция — NewName << TEXT("INLINE_")
2336 Операция — NewName << Identifier->ToStringView()
2337 Вызывает Identifier->Rename(&ShaderNodes.Allocator, NewName)
```

<a id="sym-948074"></a>

## InlineFunction::__anon9cf510a80e02

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2347 · function

```
FExpressionStatement * InlineFunction::__anon9cf510a80e02(FNode* Statement)
```

Лямбда AST · строки 2347–2361

```
2346 Захват лямбды — [&FunctionToInline]
2348 Если (FExpressionStatement* ExpressionStatement = Statement->AsExpressionStatement())
2350   Если (ExpressionStatement->Expression->Operator == EOperators::FunctionCall)
2352     Объявляет — FFunctionExpression* FunctionExpression = static_cast<FFunctionExpression*>(ExpressionStatement->Expression);
2353     Если (FunctionExpression->Callee->Identifier->Equals(FunctionToInline))
2355       Возвращает ExpressionStatement
2360 Возвращает nullptr
```

<a id="sym-948075"></a>

## InlineFunction::__anon9cf510a80f02

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2380 · function

```
InlineFunction::__anon9cf510a80f02(FNode*& Node)
```

Лямбда AST · строки 2380–2458

```
2378 Захват лямбды — [&bInlinedFunctionCompatible, &AsCallToInlinedFunction, &OutputNodes, &SourceInfo, InlinedFunctionDefinition]
2381 Если (FExpressionStatement* CallExpressionStatement = AsCallToInlinedFunction(Node))
2383   Объявляет — FCompoundStatement* InlinedBody = OutputNodes.AllocNode<FCompoundStatement>(SourceInfo);
2385   Объявляет — const FExpression* CallExpression = CallExpressionStatement->Expression;
2388   Объявляет — const int32 NumParemeters = InlinedFunctionDefinition->Prototype->Parameters.Num();
2389   Объявляет — const int32 NumProvidedParameters = CallExpression ? CallExpression->Expressions.Num() : 0;
2391   Операция — struct FOutParameter { FParameterDeclarator* Declarator = nullptr; FExpression* Expression = nullptr; }
2397   Объявляет — TArray<FOutParameter> OutParameters;
2399   Цикл — for (int32 ParamIndex = 0; ParamIndex < NumParemeters; ++ParamIndex)
2401     Объявляет — FNode* FunParamNode = InlinedFunctionDefinition->Prototype->Parameters[ParamIndex];
2402     Объявляет — FParameterDeclarator* FunParam = FunParamNode->AsParameterDeclarator();
2403     Вызывает check(FunParam)
2405     Объявляет — FDeclaration* LocalDeclaration = OutputNodes.AllocNode<FDeclaration>(SourceInfo);
2407     Записывает в LocalDeclaration->Identifier значение FunParam->Identifier
2408     Записывает в LocalDeclaration->Semantic значение FunParam->Semantic
2409     Записывает в LocalDeclaration->bIsArray значение FunParam->bIsArray
2410     Записывает в LocalDeclaration->ArraySize значение FunParam->ArraySize
2412     Объявляет — const bool bExclusiveOutParam = FunParam->Type->Qualifier.bOut && !FunParam->Type->Qualifier.bIn;
2414     Объявляет — FExpression* InitializerExpression = ParamIndex < NumProvidedParameters ? CallExpression->Expressions[ParamIndex] : LocalDeclaration->Initializer = FunParam->DefaultValue;
2418     Если (!bExclusiveOutParam)
2420       Записывает в LocalDeclaration->Initializer значение InitializerExpression
2423     Объявляет — FDeclaratorList* LocalDeclaratorList = OutputNodes.AllocNode<FDeclaratorList>(SourceInfo);
2424     Записывает в LocalDeclaratorList->Type значение OutputNodes.AllocNode<FFullySpecifiedType>(SourceInfo)
2425     Записывает в LocalDeclaratorList->Type->Qualifier значение FunParam->Type->Qualifier
2427     Записывает в LocalDeclaratorList->Type->Qualifier.bIn значение 0
2428     Записывает в LocalDeclaratorList->Type->Qualifier.bOut значение 0
2429     Записывает в LocalDeclaratorList->Type->Specifier значение FunParam->Type->Specifier
2431     Вызывает LocalDeclaratorList->Declarations.Add(LocalDeclaration)
2433     Вызывает InlinedBody->Statements.Add(LocalDeclaratorList)
2436     Если (FunParam->Type->Qualifier.bOut)
2438       Объявляет — FOutParameter OutParam;
2439       Записывает в OutParam.Declarator значение FunParam
2440       Записывает в OutParam.Expression значение InitializerExpression
2441       Вызывает OutParameters.Add(OutParam)
2445   Вызывает InlinedBody->Statements.Append(InlinedFunctionDefinition->Body->Statements)
2447   Перебор — for (const FOutParameter& OutParam : OutParameters)
2449     Объявляет — FExpression* RHS = OutputNodes.AllocNode<FExpression>(EOperators::Identifier, SourceInfo);
2450     Записывает в RHS->Identifier значение OutParam.Declarator->Identifier
2451     Объявляет — FBinaryExpression* AssignmentExpression = OutputNodes.AllocNode<FBinaryExpression>(EOperators::Assign, OutParam.Expression, RHS, SourceInfo);
2452     Объявляет — FExpressionStatement* AssignmentStatement = OutputNodes.AllocNode<FExpressionStatement>(AssignmentExpression, SourceInfo);
2453     Вызывает InlinedBody->Statements.Add(AssignmentStatement)
2456   Записывает в Node значение InlinedBody
```

<a id="sym-948076"></a>

## GenerateShaderCode

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2471 · function

```
void GenerateShaderCode(const CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes,FString & OutResult)
```

AST · строки 2471–2478

```
2473 Объявляет — CrossCompiler::AST::FASTWriter Writer(OutResult);
2474 Перебор — for (const CrossCompiler::AST::FNode* Node : ASTNodes)
2476   Вызывает Node->Write(Writer)
```

<a id="sym-948077"></a>

## GetShaderInputSemantics

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2480 · function

```
TArray<FString> GetShaderInputSemantics(const FString & ShaderSource,const FString & EntryPoint)
```

AST · строки 2480–2574

```
2482 Объявляет — TArray<FString> Result;
2484 Объявляет — CrossCompiler::FCompilerMessages CompilerMessages;
2485 Объявляет — TArray<UE::HlslParser::FScopedDeclarations> ScopedDeclarations;
2486 Вызывает CrossCompiler::Parser::Parse(ShaderSource, TEXT("shader.hlsl"), CompilerMessages, ScopedDeclarations, [&Result, &EntryPoint](CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes) { using namespace CrossCompiler::AST; struct FStructSemantic { const TCHAR* StructName = nullptr; const TCHAR* Semantic = nullptr; }; TArray<FStructSemantic> KnownStructSemantics; for (FNode* Node : ASTNodes) { if (FFunctionDefinition* FunctionDefinition = Node->AsFunctionDefinition()) { FFunction* Prototype = FunctionDefinition->Prototype; if (!Prototype || !Prototype->Identifier->Equals(EntryPoint)) { continue; } for (FNode* ParamNode : Prototype->Parameters) { FParameterDeclarator* ParamDeclarator = ParamNode->AsParameterDeclarator(); if (!ParamDeclarator) { continue; } if (ParamDeclarator->Semantic && ParamDeclarator->Semantic->Semantic) { Result.Add(FString(ParamDeclarator->Semantic->Semantic)); } else if (ParamDeclarator->Type && ParamDeclarator->Type->Specifier && ParamDeclarator->Type->Specifier->TypeName) { const TCHAR* TypeName = ParamDeclarator->Type->Specifier->TypeName; for (const FStructSemantic& Semantic : KnownStructSemantics) { if (!FCString::Strcmp(Semantic.StructName, TypeName)) { Result.Add(FString(Semantic.Semantic)); } } } } } else if (FDeclaratorList* DeclaratorList = Node->AsDeclaratorList()) { if (DeclaratorList->Type && DeclaratorList->Type->Specifier && DeclaratorList->Type->Specifier->Structure && DeclaratorList->Type->Specifier->Structure->Name) { auto Struct = DeclaratorList->Type->Specifier->Structure; for (FNode* StructMember : Struct->Members) { FDeclaratorList* MemberDeclaratorList = StructMember->AsDeclaratorList(); if (!MemberDeclaratorList) { continue; } for (FNode* MemberDeclarationNode : MemberDeclaratorList->Declarations) { FDeclaration* MemberDeclaration = MemberDeclarationNode->AsDeclaration(); if (!MemberDeclaration) { continue; } if (MemberDeclaration->Semantic && MemberDeclaration->Semantic->Semantic) { FStructSemantic Entry; Entry.StructName = DeclaratorList->Type->Specifier->Structure->Name; Entry.Semantic = MemberDeclaration->Semantic->Semantic; KnownStructSemantics.Add(Entry); } } } } } } })
2573 Возвращает Result
```

<a id="sym-948078"></a>

## GetShaderInputSemantics::__anon9cf510a81002

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2488 · function

```
GetShaderInputSemantics::__anon9cf510a81002(CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes)
```

Лямбда AST · строки 2488–2571

```
2487 Захват лямбды — [&Result, &EntryPoint]
2489 Объявляет — using namespace CrossCompiler::AST;
2491 Операция — struct FStructSemantic { const TCHAR* StructName = nullptr; const TCHAR* Semantic = nullptr; }
2497 Объявляет — TArray<FStructSemantic> KnownStructSemantics;
2499 Перебор — for (FNode* Node : ASTNodes)
2501   Если (FFunctionDefinition* FunctionDefinition = Node->AsFunctionDefinition())
2503     Объявляет — FFunction* Prototype = FunctionDefinition->Prototype;
2505     Если (!Prototype || !Prototype->Identifier->Equals(EntryPoint))
2507       Переходит к следующей итерации — continue;
2510     Перебор — for (FNode* ParamNode : Prototype->Parameters)
2512       Объявляет — FParameterDeclarator* ParamDeclarator = ParamNode->AsParameterDeclarator();
2513       Если (!ParamDeclarator)
2515         Переходит к следующей итерации — continue;
2518       Если (ParamDeclarator->Semantic && ParamDeclarator->Semantic->Semantic)
2520         Вызывает Result.Add(FString(ParamDeclarator->Semantic->Semantic))
2522       Иначе
2522         Если (ParamDeclarator->Type && ParamDeclarator->Type->Specifier && ParamDeclarator->Type->Specifier->TypeName)
2524           Объявляет — const TCHAR* TypeName = ParamDeclarator->Type->Specifier->TypeName;
2525           Перебор — for (const FStructSemantic& Semantic : KnownStructSemantics)
2527             Если (!FCString::Strcmp(Semantic.StructName, TypeName))
2529               Вызывает Result.Add(FString(Semantic.Semantic))
2535   Иначе
2535     Если (FDeclaratorList* DeclaratorList = Node->AsDeclaratorList())
2537       Если (DeclaratorList->Type && DeclaratorList->Type->Specifier && DeclaratorList->Type->Specifier->Structure && DeclaratorList->Type->Specifier->Structure->Name)
2542         Объявляет — auto Struct = DeclaratorList->Type->Specifier->Structure;
2543         Перебор — for (FNode* StructMember : Struct->Members)
2545           Объявляет — FDeclaratorList* MemberDeclaratorList = StructMember->AsDeclaratorList();
2546           Если (!MemberDeclaratorList)
2548             Переходит к следующей итерации — continue;
2551           Перебор — for (FNode* MemberDeclarationNode : MemberDeclaratorList->Declarations)
2553             Объявляет — FDeclaration* MemberDeclaration = MemberDeclarationNode->AsDeclaration();
2554             Если (!MemberDeclaration)
2556               Переходит к следующей итерации — continue;
2559             Если (MemberDeclaration->Semantic && MemberDeclaration->Semantic->Semantic)
2561               Объявляет — FStructSemantic Entry;
2562               Записывает в Entry.StructName значение DeclaratorList->Type->Specifier->Structure->Name
2563               Записывает в Entry.Semantic значение MemberDeclaration->Semantic->Semantic
2564               Вызывает KnownStructSemantics.Add(Entry)
```

<a id="sym-948079"></a>

## ADD_ERROR

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2595 · prototype

```
ADD_ERROR(Message)
```

[Одноимённые определения макроса](macros.md#macro-16)

<a id="sym-948080"></a>

## ADD_ERROR

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2628 · prototype

```
ADD_ERROR(Message)
```

[Одноимённые определения макроса](macros.md#macro-16)

<a id="sym-948081"></a>

## ADD_ERROR

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2662 · prototype

```
ADD_ERROR(Message)
```

[Одноимённые определения макроса](macros.md#macro-16)

<a id="sym-948082"></a>

## __anon9cf510a81102

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2722 · function

```
__anon9cf510a81102(CrossCompiler::FLinearAllocator* Allocator, CrossCompiler::TLinearArray<CrossCompiler::AST::FNode*>& ASTNodes)
```

Лямбда AST · строки 2722–2746

```
2721 Захват лямбды — [&Result, &EntryPoint]
2723 Объявляет — using namespace CrossCompiler::AST;
2725 Объявляет — auto ProcessIdentifier = [Allocator](FIdentifier* Identifier) { TStringBuilder<256> NewName; NewName << TEXT("Renamed_"); NewName << Identifier->ToStringView(); Identifier->Rename(Allocator, NewName); };
2734 Перебор — for (FNode* Node : ASTNodes)
2736   Объявляет — FFunctionDefinition* FunctionDefinition = Node->AsFunctionDefinition();
2737   Если (!FunctionDefinition || !FunctionDefinition->Body || !FunctionDefinition->Prototype->Identifier->Equals(EntryPoint))
2739     Переходит к следующей итерации — continue;
2742   Вызывает VisitFunctionIdentifiers(FunctionDefinition, ProcessIdentifier)
2745 Вызывает GenerateShaderCode(ASTNodes, Result)
```

<a id="sym-948083"></a>

## __anon9cf510a81102::__anon9cf510a81202

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 2726 · function

```
__anon9cf510a81102::__anon9cf510a81202(FIdentifier* Identifier)
```

Лямбда AST · строки 2726–2732

```
2725 Захват лямбды — [Allocator]
2727 Объявляет — TStringBuilder<256> NewName;
2728 Операция — NewName << TEXT("Renamed_")
2729 Операция — NewName << Identifier->ToStringView()
2731 Вызывает Identifier->Rename(Allocator, NewName)
```

<a id="sym-948084"></a>

## CrossCompiler::Memory::FPage::FPage

Source/Developer/HlslParser/Private/HlslUtils.h, строка 31 · function

```
CrossCompiler::Memory::FPage::FPage(SIZE_T Size)
```

AST · строки 31–37

```
33 Вызывает check(Size > 0)
34 Записывает в Begin значение new int8[Size]
35 Записывает в End значение Begin + Size
36 Записывает в Current значение Begin
```

<a id="sym-948085"></a>

## CrossCompiler::Memory::FPage::~FPage

Source/Developer/HlslParser/Private/HlslUtils.h, строка 39 · function

```
CrossCompiler::Memory::FPage::~FPage()
```

AST · строки 39–42

```
41 Операция — delete[] Begin
```

<a id="sym-948086"></a>

## CrossCompiler::Memory::FPage::AllocatePage

Source/Developer/HlslParser/Private/HlslUtils.h, строка 44 · prototype

```
FPage * CrossCompiler::Memory::FPage::AllocatePage(SIZE_T PageSize)
```

[Разбор связанной реализации](symbols-0948.md#sym-947973)

<a id="sym-948087"></a>

## CrossCompiler::Memory::FPage::FreePage

Source/Developer/HlslParser/Private/HlslUtils.h, строка 45 · prototype

```
void CrossCompiler::Memory::FPage::FreePage(FPage * Page)
```

[Разбор связанной реализации](symbols-0948.md#sym-947974)

<a id="sym-948088"></a>

## CrossCompiler::FLinearAllocator::UE_NONCOPYABLE

Source/Developer/HlslParser/Private/HlslUtils.h, строка 56 · prototype

```
CrossCompiler::FLinearAllocator::UE_NONCOPYABLE(FLinearAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-948089"></a>

## CrossCompiler::FLinearAllocator::FLinearAllocator

Source/Developer/HlslParser/Private/HlslUtils.h, строка 58 · function

```
CrossCompiler::FLinearAllocator::FLinearAllocator()
```

AST · строки 58–62

```
60 Объявляет — auto* Initial = Memory::FPage::AllocatePage(Memory::MinPageSize);
61 Вызывает Pages.Add(Initial)
```

<a id="sym-948090"></a>

## CrossCompiler::FLinearAllocator::~FLinearAllocator

Source/Developer/HlslParser/Private/HlslUtils.h, строка 64 · function

```
CrossCompiler::FLinearAllocator::~FLinearAllocator()
```

AST · строки 64–70

```
66 Перебор — for (auto* Page : Pages)
68   Вызывает Memory::FPage::FreePage(Page)
```

<a id="sym-948091"></a>

## CrossCompiler::FLinearAllocator::Alloc

Source/Developer/HlslParser/Private/HlslUtils.h, строка 72 · function

```
void * CrossCompiler::FLinearAllocator::Alloc(SIZE_T NumBytes)
```

AST · строки 72–85

```
74 Объявляет — auto* Page = Pages.Last();
75 Если (Page->Current + NumBytes > Page->End)
77   Объявляет — SIZE_T PageSize = FMath::Max<SIZE_T>(Memory::MinPageSize, NumBytes);
78   Записывает в Page значение Memory::FPage::AllocatePage(PageSize)
79   Вызывает Pages.Add(Page)
82 Объявляет — void* Ptr = Page->Current;
83 Обновляет Page->Current операцией += с NumBytes
84 Возвращает Ptr
```

<a id="sym-948092"></a>

## CrossCompiler::FLinearAllocator::Alloc

Source/Developer/HlslParser/Private/HlslUtils.h, строка 87 · function

```
void * CrossCompiler::FLinearAllocator::Alloc(SIZE_T NumBytes,SIZE_T Align)
```

AST · строки 87–93

```
89 Объявляет — void* Data = Alloc(NumBytes + Align - 1);
90 Объявляет — UPTRINT Address = (UPTRINT)Data;
91 Обновляет Address операцией += с (Align - (Address % (UPTRINT)Align)) % Align
92 Возвращает (void*)Address
```

<a id="sym-948093"></a>

## CrossCompiler::FLinearAllocator::Strdup

Source/Developer/HlslParser/Private/HlslUtils.h, строка 95 · function

```
TCHAR * CrossCompiler::FLinearAllocator::Strdup(const TCHAR * String,int32 Length=-1)
```

AST · строки 95–113

```
97 Если (!String)
99   Возвращает nullptr
102 Если (Length < 0)
104   Записывает в Length значение FCString::Strlen(String)
107 Объявляет — const auto Size = (Length + 1) * sizeof(TCHAR);
108 Объявляет — auto* Data = (TCHAR*)Alloc(Size, sizeof(TCHAR));
110 Вызывает FCString::Strncpy(Data, String, Length + 1)
112 Возвращает Data
```

<a id="sym-948094"></a>

## CrossCompiler::FLinearAllocator::Strdup

Source/Developer/HlslParser/Private/HlslUtils.h, строка 115 · function

```
TCHAR * CrossCompiler::FLinearAllocator::Strdup(const FStringView String)
```

AST · строки 115–118

```
117 Возвращает Strdup(String.GetData(), String.Len())
```

<a id="sym-948095"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::ForElementType

Source/Developer/HlslParser/Private/HlslUtils.h, строка 139 · function

```
CrossCompiler::FLinearAllocatorPolicy::ForElementType::ForElementType()
```

AST · строки 139–142

```
139 Инициализирует — : LinearAllocator(nullptr), Data(nullptr)
142 Пустое тело функции.
```

<a id="sym-948096"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::GetAllocation

Source/Developer/HlslParser/Private/HlslUtils.h, строка 145 · function

```
ElementType * CrossCompiler::FLinearAllocatorPolicy::ForElementType::GetAllocation() const
```

AST · строки 145–148

```
147 Возвращает Data
```

<a id="sym-948097"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::ResizeAllocation

Source/Developer/HlslParser/Private/HlslUtils.h, строка 149 · function

```
void CrossCompiler::FLinearAllocatorPolicy::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 149–166

```
151 Объявляет — void* OldData = Data;
152 Если (NewMax)
155   Записывает в Data значение (ElementType*)LinearAllocator->Alloc(NewMax * NumBytesPerElement, FMath::Max((uint32)sizeof(void*), (uint32)alignof(ElementType)) )
160   Если (OldData && CurrentNum)
162     Объявляет — const SizeType NumCopiedElements = FMath::Min(NewMax, CurrentNum);
163     Вызывает FMemory::Memcpy(Data, OldData, NumCopiedElements * NumBytesPerElement)
```

<a id="sym-948098"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::CalculateSlackReserve

Source/Developer/HlslParser/Private/HlslUtils.h, строка 167 · function

```
SizeType CrossCompiler::FLinearAllocatorPolicy::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, false)
```

<a id="sym-948099"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::CalculateSlackShrink

Source/Developer/HlslParser/Private/HlslUtils.h, строка 171 · function

```
SizeType CrossCompiler::FLinearAllocatorPolicy::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, false)
```

<a id="sym-948100"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::CalculateSlackGrow

Source/Developer/HlslParser/Private/HlslUtils.h, строка 175 · function

```
SizeType CrossCompiler::FLinearAllocatorPolicy::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, false)
```

<a id="sym-948101"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::GetAllocatedSize

Source/Developer/HlslParser/Private/HlslUtils.h, строка 180 · function

```
SIZE_T CrossCompiler::FLinearAllocatorPolicy::ForElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 180–183

```
182 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-948102"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::HasAllocation

Source/Developer/HlslParser/Private/HlslUtils.h, строка 185 · function

```
bool CrossCompiler::FLinearAllocatorPolicy::ForElementType::HasAllocation() const
```

AST · строки 185–188

```
187 Возвращает !!Data
```

<a id="sym-948103"></a>

## CrossCompiler::FLinearAllocatorPolicy::ForElementType::GetInitialCapacity

Source/Developer/HlslParser/Private/HlslUtils.h, строка 190 · function

```
SizeType CrossCompiler::FLinearAllocatorPolicy::ForElementType::GetInitialCapacity() const
```

AST · строки 190–193

```
192 Возвращает 0
```

<a id="sym-948104"></a>

## CrossCompiler::TLinearArray::TLinearArray

Source/Developer/HlslParser/Private/HlslUtils.h, строка 225 · function

```
CrossCompiler::TLinearArray::TLinearArray(FLinearAllocator * Allocator)
```

AST · строки 225–228

```
227 Записывает в TArray<TType, FLinearAllocatorPolicy>::AllocatorInstance.LinearAllocator значение Allocator
```

<a id="sym-948105"></a>

## CrossCompiler::FNodeContainer::UE_NONCOPYABLE

Source/Developer/HlslParser/Private/HlslUtils.h, строка 233 · prototype

```
CrossCompiler::FNodeContainer::UE_NONCOPYABLE(FNodeContainer)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-948106"></a>

## CrossCompiler::FNodeContainer::FNodeContainer

Source/Developer/HlslParser/Private/HlslUtils.h, строка 235 · function

```
CrossCompiler::FNodeContainer::FNodeContainer()
```

AST · строки 235–238

```
236 Инициализирует — : Nodes(&Allocator)
237 Пустое тело функции.
```

<a id="sym-948107"></a>

## CrossCompiler::FNodeContainer::AllocNode

Source/Developer/HlslParser/Private/HlslUtils.h, строка 241 · function

```
T * CrossCompiler::FNodeContainer::AllocNode(ArgsType &&...Args)
```

AST · строки 241–246

```
243 Операция — static_assert(std::is_base_of_v<CrossCompiler::AST::FNode, T>, "Type must inherit from CrossCompiler::AST::FNode");
244 Объявляет — T* Result = new(&Allocator) T(&Allocator, Forward<ArgsType>(Args)...);
245 Возвращает Result
```

<a id="sym-948108"></a>

## CrossCompiler::FSourceInfo::FSourceInfo

Source/Developer/HlslParser/Private/HlslUtils.h, строка 269 · function

```
CrossCompiler::FSourceInfo::FSourceInfo()
```

AST · строки 269–269

```
269 Инициализирует — : Filename(nullptr), Line(0), Column(0)
269 Пустое тело функции.
```

<a id="sym-948109"></a>

## CrossCompiler::FCompilerMessages::FMessage::FMessage

Source/Developer/HlslParser/Private/HlslUtils.h, строка 280 · function

```
CrossCompiler::FCompilerMessages::FMessage::FMessage(bool bInIsError,const FString & InMessage)
```

AST · строки 280–284

```
280 Инициализирует — : bIsError(bInIsError), Message(InMessage)
283 Пустое тело функции.
```

<a id="sym-948110"></a>

## CrossCompiler::FCompilerMessages::AddMessage

Source/Developer/HlslParser/Private/HlslUtils.h, строка 288 · function

```
void CrossCompiler::FCompilerMessages::AddMessage(bool bIsError,const FString & Message)
```

AST · строки 288–291

```
290 Объявляет — auto& NewMessage = MessageList.Emplace_GetRef(bIsError, Message);
```

<a id="sym-948111"></a>

## CrossCompiler::FCompilerMessages::SourceError

Source/Developer/HlslParser/Private/HlslUtils.h, строка 293 · function

```
void CrossCompiler::FCompilerMessages::SourceError(const FSourceInfo & SourceInfo,const TCHAR * String)
```

AST · строки 293–303

```
295 Если (SourceInfo.Filename)
297   Вызывает AddMessage(true, FString::Printf(TEXT("%s(%d,%d): %s\n"), **SourceInfo.Filename, SourceInfo.Line, SourceInfo.Column, String))
299 Иначе
301   Вызывает AddMessage(true, FString::Printf(TEXT("<unknown>(%d,%d): %s\n"), SourceInfo.Line, SourceInfo.Column, String))
```

<a id="sym-948112"></a>

## CrossCompiler::FCompilerMessages::SourceError

Source/Developer/HlslParser/Private/HlslUtils.h, строка 305 · function

```
void CrossCompiler::FCompilerMessages::SourceError(const TCHAR * String)
```

AST · строки 305–308

```
307 Вызывает AddMessage(true, FString::Printf(TEXT("%s\n"), String))
```

<a id="sym-948113"></a>

## CrossCompiler::FCompilerMessages::SourceWarning

Source/Developer/HlslParser/Private/HlslUtils.h, строка 310 · function

```
void CrossCompiler::FCompilerMessages::SourceWarning(const FSourceInfo & SourceInfo,const TCHAR * String)
```

AST · строки 310–320

```
312 Если (SourceInfo.Filename)
314   Вызывает AddMessage(false, FString::Printf(TEXT("%s(%d,%d): %s\n"), **SourceInfo.Filename, SourceInfo.Line, SourceInfo.Column, String))
316 Иначе
318   Вызывает AddMessage(false, FString::Printf(TEXT("<unknown>(%d,%d): %s\n"), SourceInfo.Line, SourceInfo.Column, String))
```

<a id="sym-948114"></a>

## CrossCompiler::FCompilerMessages::SourceWarning

Source/Developer/HlslParser/Private/HlslUtils.h, строка 322 · function

```
void CrossCompiler::FCompilerMessages::SourceWarning(const TCHAR * String)
```

AST · строки 322–325

```
324 Вызывает AddMessage(false, FString::Printf(TEXT("%s\n"), String))
```

<a id="sym-948115"></a>

## FAgentMessageChannel::FAgentMessageChannel

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 9 · function

```
FAgentMessageChannel::FAgentMessageChannel(TSharedPtr<FComputeChannel> InChannel)
```

AST · строки 9–18

```
10 Инициализирует — : ChannelBuffers(MoveTemp(InChannel)) , RequestData(0) , RequestSize(0) , MaxRequestSize(0) , ResponseType(EAgentMessageType::None) , ResponseData(nullptr) , ResponseLength(0)
17 Пустое тело функции.
```

<a id="sym-948116"></a>

## FAgentMessageChannel::~FAgentMessageChannel

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 20 · function

```
FAgentMessageChannel::~FAgentMessageChannel()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-948117"></a>

## FAgentMessageChannel::Close

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 24 · function

```
void FAgentMessageChannel::Close()
```

AST · строки 24–28

```
26 Вызывает CreateMessage(EAgentMessageType::None, 0)
27 Вызывает FlushMessage()
```

<a id="sym-948118"></a>

## FAgentMessageChannel::Ping

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 30 · function

```
void FAgentMessageChannel::Ping()
```

AST · строки 30–34

```
32 Вызывает CreateMessage(EAgentMessageType::Ping, 0)
33 Вызывает FlushMessage()
```

<a id="sym-948119"></a>

## FAgentMessageChannel::Exception

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 36 · function

```
void FAgentMessageChannel::Exception(const char * Description,const char * Trace)
```

AST · строки 36–42

```
38 Вызывает CreateMessage(EAgentMessageType::Exception, strlen(Description) + strlen(Trace) + 2)
39 Вызывает WriteString(Description)
40 Вызывает WriteString(Trace)
41 Вызывает FlushMessage()
```

<a id="sym-948120"></a>

## FAgentMessageChannel::Fork

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 44 · function

```
void FAgentMessageChannel::Fork(int ChannelId,int BufferSize)
```

AST · строки 44–50

```
46 Вызывает CreateMessage(EAgentMessageType::Fork, sizeof(int) + sizeof(int))
47 Вызывает WriteInt32(ChannelId)
48 Вызывает WriteInt32(BufferSize)
49 Вызывает FlushMessage()
```

<a id="sym-948121"></a>

## FAgentMessageChannel::Attach

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 52 · function

```
void FAgentMessageChannel::Attach()
```

AST · строки 52–56

```
54 Вызывает CreateMessage(EAgentMessageType::Attach, 0)
55 Вызывает FlushMessage()
```

<a id="sym-948122"></a>

## FAgentMessageChannel::UploadFiles

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 58 · function

```
void FAgentMessageChannel::UploadFiles(const char * Path,const char * Locator)
```

AST · строки 58–64

```
60 Вызывает CreateMessage(EAgentMessageType::WriteFiles, strlen(Path) + strlen(Locator) + 20)
61 Вызывает WriteString(Path)
62 Вызывает WriteString(Locator)
63 Вызывает FlushMessage()
```

<a id="sym-948123"></a>

## FAgentMessageChannel::DeleteFiles

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 66 · function

```
void FAgentMessageChannel::DeleteFiles(const char * const * Paths,size_t Count)
```

AST · строки 66–81

```
68 Объявляет — size_t RequiredSize = 10;
69 Цикл — for (size_t Idx = 0; Idx < Count; Idx++)
71   Обновляет RequiredSize операцией += с strlen(Paths[Idx]) + 10
74 Вызывает CreateMessage(EAgentMessageType::DeleteFiles, RequiredSize)
75 Вызывает WriteUnsignedVarInt(Count)
76 Цикл — for (size_t Idx = 0; Idx < Count; Idx++)
78   Вызывает WriteString(Paths[Idx])
80 Вызывает FlushMessage()
```

<a id="sym-948124"></a>

## FAgentMessageChannel::Execute

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 83 · function

```
void FAgentMessageChannel::Execute(const char * Exe,const char * const * Args,size_t NumArgs,const char * WorkingDir,const char * const * EnvVars,size_t NumEnvVars,EExecuteProcessFlags Flags)
```

AST · строки 83–129

```
85 Объявляет — size_t RequiredSize = 50 + strlen(Exe);
86 Цикл — for (size_t Idx = 0; Idx < NumArgs; Idx++)
88   Обновляет RequiredSize операцией += с strlen(Args[Idx]) + 10
90 Если (WorkingDir != nullptr)
92   Обновляет RequiredSize операцией += с strlen(WorkingDir) + 10
94 Цикл — for (size_t Idx = 0; Idx < NumEnvVars; Idx++)
96   Обновляет RequiredSize операцией += с strlen(EnvVars[Idx]) + 20
99 Вызывает CreateMessage(EAgentMessageType::ExecuteV2, RequiredSize)
100 Вызывает WriteString(Exe)
102 Вызывает WriteUnsignedVarInt(NumArgs)
103 Цикл — for (size_t Idx = 0; Idx < NumArgs; Idx++)
105   Вызывает WriteString(Args[Idx])
108 Вызывает WriteOptionalString(WorkingDir)
110 Вызывает WriteUnsignedVarInt(NumEnvVars)
111 Цикл — for (size_t Idx = 0; Idx < NumEnvVars; Idx++)
113   Объявляет — const char* EqualsPtr = strchr(EnvVars[Idx], '=');
114   Вызывает check(EqualsPtr != nullptr)
116   Вызывает WriteString(std::string_view(EnvVars[Idx], EqualsPtr - EnvVars[Idx]))
117   Если (*(EqualsPtr + 1) == 0)
119     Вызывает WriteOptionalString(nullptr)
121   Иначе
123     Вызывает WriteOptionalString(EqualsPtr + 1)
127 Вызывает WriteInt32((int)Flags)
128 Вызывает FlushMessage()
```

<a id="sym-948125"></a>

## FAgentMessageChannel::Blob

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 131 · function

```
void FAgentMessageChannel::Blob(const unsigned char * Data,size_t Length)
```

AST · строки 131–146

```
133 Объявляет — const size_t MaxChunkSize = ChannelBuffers->Writer.GetChunkMaxLength() - 128 - MessageHeaderLength;
134 Цикл — for (size_t ChunkOffset = 0; ChunkOffset < Length;)
136   Объявляет — size_t ChunkLength = std::min(Length - ChunkOffset, MaxChunkSize);
138   Вызывает CreateMessage(EAgentMessageType::ReadBlobResponse, ChunkLength + 128)
139   Вызывает WriteInt32((int)ChunkOffset)
140   Вызывает WriteInt32((int)Length)
141   Вызывает WriteFixedLengthBytes(Data + ChunkOffset, ChunkLength)
142   Вызывает FlushMessage()
144   Обновляет ChunkOffset операцией += с ChunkLength
```

<a id="sym-948126"></a>

## FAgentMessageChannel::Xor

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 148 · function

```
void FAgentMessageChannel::Xor(const unsigned char * Data,size_t Length,unsigned char Value)
```

AST · строки 148–154

```
150 Вызывает CreateMessage(EAgentMessageType::XorRequest, Length + 1)
151 Вызывает WriteFixedLengthBytes(Data, Length)
152 Вызывает WriteFixedLengthBytes(&Value, 1)
153 Вызывает FlushMessage()
```

<a id="sym-948127"></a>

## FAgentMessageChannel::ReadResponse

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 156 · function

```
EAgentMessageType FAgentMessageChannel::ReadResponse(int32 TimeoutMS,bool * bOutTimedOut)
```

AST · строки 156–179

```
158 Если (ResponseData)
160   Вызывает ChannelBuffers->Reader.AdvanceReadPosition(ResponseLength + MessageHeaderLength)
161   Записывает в ResponseData значение nullptr
162   Записывает в ResponseLength значение 0
165 Объявляет — const unsigned char* Header = ChannelBuffers->Reader.WaitToRead(MessageHeaderLength, TimeoutMS, bOutTimedOut);
166 Если (Header == nullptr)
168   Возвращает EAgentMessageType::None
170 Объявляет — unsigned int Length = *((unsigned int*)(Header + 1));
172 Записывает в Header значение ChannelBuffers->Reader.WaitToRead(MessageHeaderLength + Length, TimeoutMS, bOutTimedOut)
174 Записывает в ResponseType значение (EAgentMessageType)Header[0]
175 Записывает в ResponseData значение Header + MessageHeaderLength
176 Записывает в ResponseLength значение Length
178 Возвращает ResponseType
```

<a id="sym-948128"></a>

## FAgentMessageChannel::ReadException

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 181 · function

```
void FAgentMessageChannel::ReadException(AgentMessage::FException & Ex)
```

AST · строки 181–189

```
183 Вызывает check(ResponseType == EAgentMessageType::Exception)
185 Объявляет — const unsigned char* Pos = ResponseData;
186 Записывает в Ex.Message значение ReadString(&Pos)
187 Записывает в Ex.Description значение ReadString(&Pos)
188 Вызывает check(Pos == ResponseData + ResponseLength)
```

<a id="sym-948129"></a>

## FAgentMessageChannel::ReadExecuteResult

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 191 · function

```
int FAgentMessageChannel::ReadExecuteResult()
```

AST · строки 191–200

```
193 Вызывает check(ResponseType == EAgentMessageType::ExecuteResult)
195 Объявляет — const unsigned char* Pos = ResponseData;
196 Объявляет — int Result = ReadInt32(&Pos);
197 Вызывает check(Pos == ResponseData + ResponseLength)
199 Возвращает Result
```

<a id="sym-948130"></a>

## FAgentMessageChannel::ReadBlobRequest

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 202 · function

```
void FAgentMessageChannel::ReadBlobRequest(AgentMessage::FBlobRequest & Ex)
```

AST · строки 202–211

```
204 Вызывает check(ResponseType == EAgentMessageType::ReadBlob)
206 Объявляет — const unsigned char* Pos = ResponseData;
207 Записывает в Ex.Locator значение ReadString(&Pos)
208 Записывает в Ex.Offset значение (int)ReadUnsignedVarInt(&Pos)
209 Записывает в Ex.Length значение (int)ReadUnsignedVarInt(&Pos)
210 Вызывает check(Pos == ResponseData + ResponseLength)
```

<a id="sym-948131"></a>

## FAgentMessageChannel::CreateMessage

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 213 · function

```
void FAgentMessageChannel::CreateMessage(EAgentMessageType Type,size_t MaxLength)
```

AST · строки 213–218

```
215 Записывает в RequestData значение ChannelBuffers->Writer.WaitToWrite(MessageHeaderLength + MaxLength)
216 Записывает в RequestData[0] значение (unsigned char)Type
217 Записывает в MaxRequestSize значение MaxLength
```

<a id="sym-948132"></a>

## FAgentMessageChannel::FlushMessage

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 220 · function

```
void FAgentMessageChannel::FlushMessage()
```

AST · строки 220–227

```
222 Вызывает memcpy(&RequestData[1], &RequestSize, sizeof(int))
223 Вызывает ChannelBuffers->Writer.AdvanceWritePosition(MessageHeaderLength + RequestSize)
224 Записывает в RequestSize значение 0
225 Записывает в MaxRequestSize значение 0
226 Записывает в RequestData значение nullptr
```

<a id="sym-948133"></a>

## FAgentMessageChannel::WriteInt32

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 229 · function

```
void FAgentMessageChannel::WriteInt32(int Value)
```

AST · строки 229–232

```
231 Вызывает WriteFixedLengthBytes((const unsigned char*)&Value, sizeof(int))
```

<a id="sym-948134"></a>

## FAgentMessageChannel::ReadInt32

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 234 · function

```
int FAgentMessageChannel::ReadInt32(const unsigned char ** Pos)
```

AST · строки 234–240

```
236 Объявляет — int Value;
237 Вызывает memcpy(&Value, *Pos, sizeof(int))
238 Обновляет *Pos операцией += с sizeof(int)
239 Возвращает Value
```

<a id="sym-948135"></a>

## FAgentMessageChannel::WriteFixedLengthBytes

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 242 · function

```
void FAgentMessageChannel::WriteFixedLengthBytes(const unsigned char * Data,size_t Length)
```

AST · строки 242–247

```
244 Вызывает check(RequestSize + Length <= MaxRequestSize)
245 Вызывает memcpy(&RequestData[MessageHeaderLength + RequestSize], Data, Length)
246 Обновляет RequestSize операцией += с Length
```

<a id="sym-948136"></a>

## FAgentMessageChannel::ReadFixedLengthBytes

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 249 · function

```
const unsigned char * FAgentMessageChannel::ReadFixedLengthBytes(const unsigned char ** Pos,size_t Length)
```

AST · строки 249–254

```
251 Объявляет — const unsigned char* Data = *Pos;
252 Обновляет *Pos операцией += с Length
253 Возвращает Data
```

<a id="sym-948137"></a>

## FAgentMessageChannel::MeasureUnsignedVarInt

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 256 · function

```
size_t FAgentMessageChannel::MeasureUnsignedVarInt(size_t Value)
```

AST · строки 256–268

```
258 Вызывает check(Value == (unsigned int)Value)
260 Если (Value == 0)
262   Возвращает 1
264 Иначе
266   Возвращает (FHordePlatform::FloorLog2((unsigned int)Value) / 7) + 1
```

<a id="sym-948138"></a>

## FAgentMessageChannel::WriteUnsignedVarInt

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 270 · function

```
void FAgentMessageChannel::WriteUnsignedVarInt(size_t Value)
```

AST · строки 270–284

```
272 Объявляет — size_t ByteCount = MeasureUnsignedVarInt(Value);
273 Вызывает check(RequestSize + ByteCount <= MaxRequestSize)
275 Объявляет — unsigned char* Output = RequestData + MessageHeaderLength + RequestSize;
276 Цикл — for (size_t Idx = 1; Idx < ByteCount; Idx++)
278   Записывает в Output[ByteCount - Idx] значение (unsigned)Value
279   Обновляет Value операцией >>= с 8
281 Записывает в Output[0] значение (unsigned char)((0xff << (9 - (int)ByteCount)) | (unsigned char)Value)
283 Обновляет RequestSize операцией += с ByteCount
```

<a id="sym-948139"></a>

## FAgentMessageChannel::ReadUnsignedVarInt

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 286 · function

```
size_t FAgentMessageChannel::ReadUnsignedVarInt(const unsigned char ** Pos)
```

AST · строки 286–302

```
288 Объявляет — const unsigned char* Data = *Pos;
290 Объявляет — unsigned char FirstByte = Data[0];
291 Объявляет — size_t NumBytes = FHordePlatform::CountLeadingZeros(0xFF & (~(unsigned int)FirstByte)) + 1 - 24;
293 Объявляет — size_t value = (size_t)(FirstByte & (0xff >> NumBytes));
294 Цикл — for (size_t Idx = 1; Idx < NumBytes; Idx++)
296   Обновляет value операцией <<= с 8
297   Обновляет value операцией |= с Data[Idx]
300 Обновляет *Pos операцией += с NumBytes
301 Возвращает value
```

<a id="sym-948140"></a>

## FAgentMessageChannel::MeasureString

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 304 · function

```
size_t FAgentMessageChannel::MeasureString(const char * Text) const
```

AST · строки 304–308

```
306 Объявляет — size_t Length = strlen(Text);
307 Возвращает MeasureUnsignedVarInt(Length) + Length
```

<a id="sym-948141"></a>

## FAgentMessageChannel::WriteString

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 310 · function

```
void FAgentMessageChannel::WriteString(const char * Text)
```

AST · строки 310–315

```
312 Объявляет — size_t Length = strlen(Text);
313 Вызывает WriteUnsignedVarInt(Length)
314 Вызывает WriteFixedLengthBytes((const unsigned char*)Text, Length)
```

<a id="sym-948142"></a>

## FAgentMessageChannel::WriteString

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 317 · function

```
void FAgentMessageChannel::WriteString(const std::string_view & Text)
```

AST · строки 317–321

```
319 Вызывает WriteUnsignedVarInt(Text.size())
320 Вызывает WriteFixedLengthBytes((const unsigned char*)Text.data(), Text.size())
```

<a id="sym-948143"></a>

## FAgentMessageChannel::ReadString

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 323 · function

```
FUtf8StringView FAgentMessageChannel::ReadString(const unsigned char ** Pos)
```

AST · строки 323–328

```
325 Объявляет — size_t Length = ReadUnsignedVarInt(Pos);
326 Объявляет — const char* Start = (const char*)ReadFixedLengthBytes(Pos, Length);
327 Возвращает FUtf8StringView(Start, Length)
```

<a id="sym-948144"></a>

## FAgentMessageChannel::WriteOptionalString

Source/Developer/Horde/Private/Compute/AgentMessage.cpp, строка 330 · function

```
void FAgentMessageChannel::WriteOptionalString(const char * Text)
```

AST · строки 330–342

```
332 Если (Text == nullptr)
334   Вызывает WriteUnsignedVarInt(0)
336 Иначе
338   Объявляет — size_t Length = strlen(Text);
339   Вызывает WriteUnsignedVarInt(Length + 1)
340   Вызывает WriteFixedLengthBytes((const unsigned char*)Text, Length)
```

<a id="sym-948145"></a>

## FComputeBufferDetail::FChunkState::FChunkState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 33 · function

```
FComputeBufferDetail::FChunkState::FChunkState()
```

AST · строки 33–35

```
34 Инициализирует — : Value(0)
35 Пустое тело функции.
```

<a id="sym-948146"></a>

## FComputeBufferDetail::FChunkState::FChunkState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 37 · function

```
FComputeBufferDetail::FChunkState::FChunkState(long long InValue)
```

AST · строки 37–39

```
38 Инициализирует — : Value(InValue)
39 Пустое тело функции.
```

<a id="sym-948147"></a>

## FComputeBufferDetail::FChunkState::FChunkState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 42 · function

```
FComputeBufferDetail::FChunkState::FChunkState(EWriteState WriteState,int ReaderFlags,int Length)
```

AST · строки 42–44

```
43 Инициализирует — : Value((unsigned long long)Length | ((unsigned long long)ReaderFlags << 31) | ((unsigned long long)WriteState << 62))
44 Пустое тело функции.
```

<a id="sym-948148"></a>

## FComputeBufferDetail::FChunkState::GetLength

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 47 · function

```
int FComputeBufferDetail::FChunkState::GetLength() const
```

AST · строки 47–47

```
47 Возвращает (int)(Value & 0x7fffffff)
```

<a id="sym-948149"></a>

## FComputeBufferDetail::FChunkState::GetReaderFlags

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 50 · function

```
int FComputeBufferDetail::FChunkState::GetReaderFlags() const
```

AST · строки 50–50

```
50 Возвращает (int)((Value >> 31) & 0x7fffffff)
```

<a id="sym-948150"></a>

## FComputeBufferDetail::FChunkState::GetWriteState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 53 · function

```
EWriteState FComputeBufferDetail::FChunkState::GetWriteState() const
```

AST · строки 53–53

```
53 Возвращает (EWriteState)((unsigned long long)Value >> 62)
```

<a id="sym-948151"></a>

## FComputeBufferDetail::FChunkState::HasReaderFlag

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 56 · function

```
bool FComputeBufferDetail::FChunkState::HasReaderFlag(int ReaderIdx) const
```

AST · строки 56–56

```
56 Возвращает (Value & (1ULL << (31 + ReaderIdx))) != 0
```

<a id="sym-948152"></a>

## FComputeBufferDetail::FChunkStatePtr::FChunkStatePtr

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 70 · function

```
FComputeBufferDetail::FChunkStatePtr::FChunkStatePtr(volatile FChunkState * InChunkState)
```

AST · строки 70–72

```
71 Инициализирует — : State(InChunkState)
72 Пустое тело функции.
```

<a id="sym-948153"></a>

## FComputeBufferDetail::FChunkStatePtr::Get

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 75 · function

```
FChunkState FComputeBufferDetail::FChunkStatePtr::Get() const
```

AST · строки 75–78

```
77 Возвращает FChunkState(FPlatformAtomics::AtomicRead(&State->Value))
```

<a id="sym-948154"></a>

## FComputeBufferDetail::FChunkStatePtr::Set

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 81 · function

```
void FComputeBufferDetail::FChunkStatePtr::Set(FChunkState NewState)
```

Передаёт управление FPlatformAtomics::AtomicStore с аргументами &State->Value, NewState.Value. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает FPlatformAtomics::AtomicStore(&State->Value, NewState.Value)
```

<a id="sym-948155"></a>

## FComputeBufferDetail::FChunkStatePtr::TryUpdate

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 87 · function

```
bool FComputeBufferDetail::FChunkStatePtr::TryUpdate(FChunkState PrevState,FChunkState NextState)
```

AST · строки 87–90

```
89 Возвращает FPlatformAtomics::InterlockedCompareExchange(&State->Value, NextState.Value, PrevState.Value) == PrevState.Value
```

<a id="sym-948156"></a>

## FComputeBufferDetail::FChunkStatePtr::Append

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 93 · function

```
void FComputeBufferDetail::FChunkStatePtr::Append(long long Length)
```

Передаёт управление FPlatformAtomics::InterlockedAdd с аргументами &State->Value, Length. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FPlatformAtomics::InterlockedAdd(&State->Value, Length)
```

<a id="sym-948157"></a>

## FComputeBufferDetail::FChunkStatePtr::MarkComplete

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 99 · function

```
void FComputeBufferDetail::FChunkStatePtr::MarkComplete()
```

AST · строки 99–102

```
101 Вызывает FPlatformAtomics::InterlockedOr(&State->Value, FChunkState(EWriteState::Complete, 0, 0).Value)
```

<a id="sym-948158"></a>

## FComputeBufferDetail::FChunkStatePtr::StartReading

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 105 · function

```
void FComputeBufferDetail::FChunkStatePtr::StartReading(int ReaderIdx)
```

AST · строки 105–108

```
107 Вызывает FPlatformAtomics::InterlockedOr(&State->Value, FChunkState((EWriteState)0, 1 << ReaderIdx, 0).Value)
```

<a id="sym-948159"></a>

## FComputeBufferDetail::FChunkStatePtr::FinishReading

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 111 · function

```
void FComputeBufferDetail::FChunkStatePtr::FinishReading(int ReaderIdx)
```

AST · строки 111–114

```
113 Вызывает FPlatformAtomics::InterlockedAnd(&State->Value, ~FChunkState((EWriteState)0, 1 << ReaderIdx, 0).Value)
```

<a id="sym-948160"></a>

## FComputeBufferDetail::FChunkStatePtr::FinishWriting

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 117 · function

```
void FComputeBufferDetail::FChunkStatePtr::FinishWriting()
```

AST · строки 117–120

```
119 Вызывает FPlatformAtomics::InterlockedAnd(&State->Value, ~FChunkState(EWriteState::Writing, 0, 0).Value)
```

<a id="sym-948161"></a>

## FComputeBufferDetail::FReaderState::FReaderState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 130 · function

```
FComputeBufferDetail::FReaderState::FReaderState()
```

AST · строки 130–132

```
131 Инициализирует — : Value(0)
132 Пустое тело функции.
```

<a id="sym-948162"></a>

## FComputeBufferDetail::FReaderState::FReaderState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 134 · function

```
FComputeBufferDetail::FReaderState::FReaderState(long long InValue)
```

AST · строки 134–136

```
135 Инициализирует — : Value(InValue)
136 Пустое тело функции.
```

<a id="sym-948163"></a>

## FComputeBufferDetail::FReaderState::FReaderState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 138 · function

```
FComputeBufferDetail::FReaderState::FReaderState(int ChunkIdx,int Offset,int RefCount,bool Detached)
```

AST · строки 138–140

```
139 Инициализирует — : Value((long long)(unsigned int)Offset | ((long long)(unsigned int)ChunkIdx << 32) | ((long long)(unsigned int)RefCount << 40) | (long long)(Detached ? (1ULL << 63) : 0))
140 Пустое тело функции.
```

<a id="sym-948164"></a>

## FComputeBufferDetail::FReaderState::GetOffset

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 142 · function

```
int FComputeBufferDetail::FReaderState::GetOffset() const
```

AST · строки 142–145

```
144 Возвращает (int)(Value & 0xffffffff)
```

<a id="sym-948165"></a>

## FComputeBufferDetail::FReaderState::GetChunkIdx

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 147 · function

```
int FComputeBufferDetail::FReaderState::GetChunkIdx() const
```

AST · строки 147–150

```
149 Возвращает (int)((Value >> 32) & 0xff)
```

<a id="sym-948166"></a>

## FComputeBufferDetail::FReaderState::GetRefCount

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 152 · function

```
int FComputeBufferDetail::FReaderState::GetRefCount() const
```

AST · строки 152–155

```
154 Возвращает (int)((Value >> 40) & 0x7fff)
```

<a id="sym-948167"></a>

## FComputeBufferDetail::FReaderState::IsDetached

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 157 · function

```
bool FComputeBufferDetail::FReaderState::IsDetached() const
```

AST · строки 157–160

```
159 Возвращает (Value & (1ULL << 63)) != 0
```

<a id="sym-948168"></a>

## FComputeBufferDetail::FReaderStatePtr::FReaderStatePtr

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 175 · function

```
FComputeBufferDetail::FReaderStatePtr::FReaderStatePtr(volatile FReaderState * InReaderState)
```

AST · строки 175–177

```
176 Инициализирует — : State(InReaderState)
177 Пустое тело функции.
```

<a id="sym-948169"></a>

## FComputeBufferDetail::FReaderStatePtr::Get

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 180 · function

```
FReaderState FComputeBufferDetail::FReaderStatePtr::Get() const
```

AST · строки 180–183

```
182 Возвращает FReaderState(FPlatformAtomics::AtomicRead(&State->Value))
```

<a id="sym-948170"></a>

## FComputeBufferDetail::FReaderStatePtr::Set

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 186 · function

```
void FComputeBufferDetail::FReaderStatePtr::Set(FReaderState NewState)
```

Передаёт управление FPlatformAtomics::AtomicStore с аргументами &State->Value, NewState.Value. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает FPlatformAtomics::AtomicStore(&State->Value, NewState.Value)
```

<a id="sym-948171"></a>

## FComputeBufferDetail::FReaderStatePtr::TryUpdate

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 192 · function

```
bool FComputeBufferDetail::FReaderStatePtr::TryUpdate(FReaderState PrevState,FReaderState NextState)
```

AST · строки 192–195

```
194 Возвращает FPlatformAtomics::InterlockedCompareExchange(&State->Value, NextState.Value, PrevState.Value) == PrevState.Value
```

<a id="sym-948172"></a>

## FComputeBufferDetail::FWriterState::FWriterState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 205 · function

```
FComputeBufferDetail::FWriterState::FWriterState()
```

AST · строки 205–207

```
206 Инициализирует — : Value(0)
207 Пустое тело функции.
```

<a id="sym-948173"></a>

## FComputeBufferDetail::FWriterState::FWriterState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 209 · function

```
FComputeBufferDetail::FWriterState::FWriterState(long long InValue)
```

AST · строки 209–211

```
210 Инициализирует — : Value(InValue)
211 Пустое тело функции.
```

<a id="sym-948174"></a>

## FComputeBufferDetail::FWriterState::FWriterState

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 213 · function

```
FComputeBufferDetail::FWriterState::FWriterState(int ChunkIdx,int ReaderFlags,int RefCount,bool HasWrapped)
```

AST · строки 213–215

```
214 Инициализирует — : Value((long long)(unsigned int)ChunkIdx | ((long long)(unsigned int)ReaderFlags << 32) | ((long long)(unsigned int)RefCount << 48) | (HasWrapped ? (1ULL << 63) : 0))
215 Пустое тело функции.
```

<a id="sym-948175"></a>

## FComputeBufferDetail::FWriterState::GetChunkIdx

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 217 · function

```
int FComputeBufferDetail::FWriterState::GetChunkIdx() const
```

AST · строки 217–217

```
217 Возвращает Value & 0x7fffffff
```

<a id="sym-948176"></a>

## FComputeBufferDetail::FWriterState::GetReaderFlags

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 218 · function

```
int FComputeBufferDetail::FWriterState::GetReaderFlags() const
```

AST · строки 218–218

```
218 Возвращает ((unsigned long long)Value >> 32) & 0xffff
```

<a id="sym-948177"></a>

## FComputeBufferDetail::FWriterState::GetRefCount

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 219 · function

```
int FComputeBufferDetail::FWriterState::GetRefCount() const
```

AST · строки 219–219

```
219 Возвращает ((unsigned long long)Value >> 48) & 0x7fff
```

<a id="sym-948178"></a>

## FComputeBufferDetail::FWriterState::HasWrapped

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 220 · function

```
bool FComputeBufferDetail::FWriterState::HasWrapped() const
```

AST · строки 220–220

```
220 Возвращает (Value & (1ULL << 63)) != 0
```

<a id="sym-948179"></a>

## FComputeBufferDetail::FWriterStatePtr::FWriterStatePtr

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 235 · function

```
FComputeBufferDetail::FWriterStatePtr::FWriterStatePtr(volatile FWriterState * InState)
```

AST · строки 235–237

```
236 Инициализирует — : State(InState)
237 Пустое тело функции.
```

<a id="sym-948180"></a>

## FComputeBufferDetail::FWriterStatePtr::Get

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 239 · function

```
FWriterState FComputeBufferDetail::FWriterStatePtr::Get() const
```

AST · строки 239–242

```
241 Возвращает FWriterState(FPlatformAtomics::AtomicRead(&State->Value))
```

<a id="sym-948181"></a>

## FComputeBufferDetail::FWriterStatePtr::Set

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 244 · function

```
void FComputeBufferDetail::FWriterStatePtr::Set(FWriterState NewState)
```

Передаёт управление FPlatformAtomics::AtomicStore с аргументами &State->Value, NewState.Value. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает FPlatformAtomics::AtomicStore(&State->Value, NewState.Value)
```

<a id="sym-948182"></a>

## FComputeBufferDetail::FWriterStatePtr::TryUpdate

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 249 · function

```
bool FComputeBufferDetail::FWriterStatePtr::TryUpdate(FWriterState PrevValue,FWriterState NextValue)
```

AST · строки 249–252

```
251 Возвращает FPlatformAtomics::InterlockedCompareExchange(&State->Value, NextValue.Value, PrevValue.Value) == PrevValue.Value
```

<a id="sym-948183"></a>

## FComputeBufferDetail::FHeader::FHeader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 265 · function

```
FComputeBufferDetail::FHeader::FHeader(int InNumReaders,int InNumChunks,int InChunkLength)
```

AST · строки 265–276

```
266 Инициализирует — : NumReaders(InNumReaders) , NumChunks(InNumChunks) , ChunkLength(InChunkLength)
270 Операция — static_assert(sizeof(FWriterState) == sizeof(long long), "Incorrect size of FWriterState");
271 Операция — static_assert(sizeof(FReaderState) == sizeof(long long), "Incorrect size of FReaderState");
272 Операция — static_assert(sizeof(FChunkState) == sizeof(long long), "Incorrect size of FChunkState");
273 Операция — static_assert(sizeof(FHeader) == HeaderSize, "Incorrect size of FHeader");
275 Вызывает GetChunkStatePtr(0).Set(FChunkState(EWriteState::Writing, 0, 0))
```

<a id="sym-948184"></a>

## FComputeBufferDetail::FHeader::GetWriterStatePtr

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 278 · function

```
FWriterStatePtr FComputeBufferDetail::FHeader::GetWriterStatePtr()
```

Возвращает результат FWriterStatePtr с аргументами &Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает FWriterStatePtr(&Writer)
```

<a id="sym-948185"></a>

## FComputeBufferDetail::FHeader::GetReaderStatePtr

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 283 · function

```
FReaderStatePtr FComputeBufferDetail::FHeader::GetReaderStatePtr(int ReaderIdx)
```

Возвращает результат FReaderStatePtr с аргументами &Readers[ReaderIdx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает FReaderStatePtr(&Readers[ReaderIdx])
```

<a id="sym-948186"></a>

## FComputeBufferDetail::FHeader::GetChunkStatePtr

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 288 · function

```
FChunkStatePtr FComputeBufferDetail::FHeader::GetChunkStatePtr(int ChunkIdx)
```

Возвращает результат FChunkStatePtr с аргументами &Chunks[ChunkIdx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает FChunkStatePtr(&Chunks[ChunkIdx])
```

<a id="sym-948187"></a>

## FComputeBufferDetail::FComputeBufferDetail

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 309 · function

```
FComputeBufferDetail::FComputeBufferDetail(const char * InName)
```

AST · строки 309–318

```
310 Инициализирует — : Header(nullptr) , ChunkPtrs{ nullptr, } , RefCount(1)
314 Операция — static_assert(sizeof(FChunkStatePtr) == sizeof(long long), "Incorrect size of FChunkStatePtr; check union is declared correctly.");
315 Операция — static_assert(sizeof(FWriterStatePtr) == sizeof(long long), "Incorrect size of FWriterStatePtr; check union is declared correctly.");
317 Вызывает FCStringAnsi::Strncpy(Name, InName, FComputeBuffer::MaxNameLength)
```

<a id="sym-948188"></a>

## FComputeBufferDetail::~FComputeBufferDetail

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 320 · function

```
FComputeBufferDetail::~FComputeBufferDetail()
```

Выполняет присваивание Header из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–323

```
322 Записывает в Header значение nullptr
```

<a id="sym-948189"></a>

## FComputeBufferDetail::AddRef

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 325 · function

```
void FComputeBufferDetail::AddRef()
```

Передаёт управление FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-948190"></a>

## FComputeBufferDetail::Release

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 330 · function

```
void FComputeBufferDetail::Release()
```

AST · строки 330–336

```
332 Если (FPlatformAtomics::InterlockedDecrement(&RefCount) == 0)
334   Операция — delete this
```

<a id="sym-948191"></a>

## FComputeBufferDetail::CreateNew

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 338 · function

```
TUniquePtr<FComputeBufferDetail> FComputeBufferDetail::CreateNew(const FComputeBuffer::FParams & Params)
```

AST · строки 338–389

```
340 Объявляет — long long Capacity = sizeof(FHeader) + (Params.NumChunks * sizeof(unsigned int)) + (Params.NumChunks * Params.ChunkLength);
342 Объявляет — const char* Name = Params.Name;
344 Объявляет — char BaseNameBuffer[FComputeBuffer::MaxNameLength];
345 Если (Name == nullptr)
347   Вызывает FHordePlatform::CreateUniqueName(BaseNameBuffer, FComputeBuffer::MaxNameLength)
348   Записывает в Name значение BaseNameBuffer
351 Объявляет — char NameBuffer[FComputeBuffer::MaxNameLength];
352 Вызывает snprintf(NameBuffer, FComputeBuffer::MaxNameLength, "%s_M", Name)
354 Объявляет — TUniquePtr<FComputeBufferDetail> Detail = MakeUnique<FComputeBufferDetail>(Name);
355 Если (!Detail->MemoryMappedFile.Create(Params.Anonymous ? nullptr : NameBuffer, Capacity))
357   Вызывает checkf(false, TEXT("Failed to create memory mapped file %hs"), NameBuffer)
358   Возвращает nullptr
361 Объявляет — void* Pointer = Detail->MemoryMappedFile.GetPointer();
362 Если (Pointer == nullptr)
364   Вызывает checkf(false, TEXT("Failed to get pointer to memory mapping %hs"), NameBuffer)
365   Возвращает nullptr
368 Записывает в Detail->Header значение new(Pointer) FHeader(Params.NumReaders, Params.NumChunks, Params.ChunkLength)
370 Вызывает snprintf(NameBuffer, FComputeBuffer::MaxNameLength, "%s_W", Name)
371 Если (!Detail->WriterEvent.Create(Params.Anonymous ? nullptr : NameBuffer))
373   Вызывает checkf(false, TEXT("Failed to create writer event %hs in memory mapping"), NameBuffer)
374   Возвращает nullptr
377 Цикл — for (int ReaderIdx = 0; ReaderIdx < Detail->Header->NumReaders; ReaderIdx++)
379   Вызывает snprintf(NameBuffer, FComputeBuffer::MaxNameLength, "%s_R%d", Name, ReaderIdx)
380   Если (!Detail->ReaderEvents[ReaderIdx].Create(Params.Anonymous ? nullptr : NameBuffer))
382     Вызывает checkf(false, TEXT("Failed to create reader event %hs in memory mapping"), NameBuffer)
383     Возвращает nullptr
387 Вызывает InitShared(Detail.Get())
388 Возвращает Detail
```

<a id="sym-948192"></a>

## FComputeBufferDetail::OpenExisting

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 391 · function

```
TUniquePtr<FComputeBufferDetail> FComputeBufferDetail::OpenExisting(const char * Name)
```

AST · строки 391–425

```
393 Объявляет — char NameBuffer[FComputeBuffer::MaxNameLength];
394 Вызывает snprintf(NameBuffer, FComputeBuffer::MaxNameLength, "%s_M", Name)
396 Объявляет — TUniquePtr<FComputeBufferDetail> Detail = MakeUnique<FComputeBufferDetail>(Name);
397 Если (!Detail->MemoryMappedFile.OpenExisting(NameBuffer))
399   Возвращает nullptr
402 Записывает в Detail->Header значение (FHeader*)Detail->MemoryMappedFile.GetPointer()
403 Если (Detail->Header == nullptr)
405   Возвращает nullptr
408 Вызывает snprintf(NameBuffer, FComputeBuffer::MaxNameLength, "%s_W", Name)
409 Если (!Detail->WriterEvent.OpenExisting(NameBuffer))
411   Возвращает nullptr
414 Цикл — for (int ReaderIdx = 0; ReaderIdx < Detail->Header->NumReaders; ReaderIdx++)
416   Вызывает snprintf(NameBuffer, FComputeBuffer::MaxNameLength, "%s_R%d", Name, ReaderIdx)
417   Если (!Detail->ReaderEvents[ReaderIdx].OpenExisting(NameBuffer))
419     Возвращает nullptr
423 Вызывает InitShared(Detail.Get())
424 Возвращает Detail
```

<a id="sym-948193"></a>

## FComputeBufferDetail::CreateReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 427 · function

```
int FComputeBufferDetail::CreateReader()
```

AST · строки 427–460

```
429 Цикл — for(int ReaderIdx = 0; ReaderIdx < Header->NumReaders; ReaderIdx++)
431   Объявляет — FReaderStatePtr ReaderStatePtr = Header->GetReaderStatePtr(ReaderIdx);
432   Цикл — for (;;)
434     Объявляет — FReaderState ReaderState = ReaderStatePtr.Get();
435     Если (ReaderState.GetRefCount() > 0)
437       Выходит из ближайшего цикла или switch — break;
439     Если (ReaderStatePtr.TryUpdate(ReaderState, FReaderState(0, 0, 1, false)))
441       Объявляет — FWriterStatePtr WriterStatePtr = Header->GetWriterStatePtr();
442       Цикл — for (;;)
444         Объявляет — FWriterState WriterState = WriterStatePtr.Get();
445         Вызывает check(!WriterState.HasWrapped())
447         Если (WriterStatePtr.TryUpdate(WriterState, FWriterState(WriterState.GetChunkIdx(), WriterState.GetReaderFlags() | (1 << ReaderIdx), WriterState.GetRefCount(), WriterState.HasWrapped())))
449           Цикл — for (int WriteChunkIdx = 0; WriteChunkIdx <= WriterState.GetChunkIdx(); WriteChunkIdx++)
451             Вызывает Header->GetChunkStatePtr(WriteChunkIdx).StartReading(ReaderIdx)
453           Возвращает ReaderIdx
459 Возвращает -1
```

<a id="sym-948194"></a>

## FComputeBufferDetail::AddReaderRef

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 462 · function

```
void FComputeBufferDetail::AddReaderRef(int ReaderIdx)
```

AST · строки 462–475

```
464 Объявляет — FReaderStatePtr ReaderStatePtr = Header->GetReaderStatePtr(ReaderIdx);
465 Цикл — for (; ; )
467   Объявляет — FReaderState ReaderState = ReaderStatePtr.Get();
468   Вызывает check(ReaderState.GetRefCount() > 0)
470   Если (ReaderStatePtr.TryUpdate(ReaderState, FReaderState(ReaderState.GetChunkIdx(), ReaderState.GetOffset(), ReaderState.GetRefCount() + 1, ReaderState.IsDetached())))
472     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948195"></a>

## FComputeBufferDetail::ReleaseReaderRef

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 477 · function

```
void FComputeBufferDetail::ReleaseReaderRef(int ReaderIdx)
```

AST · строки 477–498

```
479 Объявляет — FReaderStatePtr ReaderStatePtr = Header->GetReaderStatePtr(ReaderIdx);
480 Цикл — for (; ; )
482   Объявляет — FReaderState ReaderState = ReaderStatePtr.Get();
483   Вызывает check(ReaderState.GetRefCount() > 0)
485   Если (ReaderState.GetRefCount() == 1)
487     Цикл — for (int Idx = 0; Idx < Header->NumChunks; Idx++)
489       Вызывает Header->GetChunkStatePtr(Idx).FinishReading(ReaderIdx)
493   Если (ReaderStatePtr.TryUpdate(ReaderState, FReaderState(ReaderState.GetChunkIdx(), ReaderState.GetOffset(), ReaderState.GetRefCount() - 1, ReaderState.IsDetached())))
495     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948196"></a>

## FComputeBufferDetail::CreateWriter

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 500 · function

```
void FComputeBufferDetail::CreateWriter()
```

AST · строки 500–523

```
502 Объявляет — FWriterStatePtr WriterStatePtr = Header->GetWriterStatePtr();
503 Цикл — for (; ; )
505   Объявляет — FWriterState WriterState = WriterStatePtr.Get();
506   Объявляет — int WriterStateRefCount = WriterState.GetRefCount();
507   Вызывает checkf(WriterStateRefCount == 0, TEXT("Attempting to CreateWriter with a non-zero WriterState refcount: %d"), WriterStateRefCount)
509   Если (WriterStatePtr.TryUpdate(WriterState, FWriterState(WriterState.GetChunkIdx(), WriterState.GetReaderFlags(), 1, WriterState.HasWrapped())))
511     Объявляет — FChunkStatePtr ChunkStatePtr = Header->GetChunkStatePtr(WriterState.GetChunkIdx());
512     Цикл — for (; ; )
514       Объявляет — FChunkState ChunkState = ChunkStatePtr.Get();
515       Если (ChunkStatePtr.TryUpdate(ChunkState, FChunkState(EWriteState::Writing, ChunkState.GetReaderFlags(), ChunkState.GetLength())))
517         Выходит из ближайшего цикла или switch — break;
520     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948197"></a>

## FComputeBufferDetail::AddWriterRef

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 525 · function

```
void FComputeBufferDetail::AddWriterRef()
```

AST · строки 525–538

```
527 Объявляет — FWriterStatePtr WriterStatePtr = Header->GetWriterStatePtr();
528 Цикл — for (; ; )
530   Объявляет — FWriterState WriterState = WriterStatePtr.Get();
531   Вызывает check(WriterState.GetRefCount() > 0)
533   Если (WriterStatePtr.TryUpdate(WriterState, FWriterState(WriterState.GetChunkIdx(), WriterState.GetReaderFlags(), WriterState.GetRefCount() + 1, WriterState.HasWrapped())))
535     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948198"></a>

## FComputeBufferDetail::ReleaseWriterRef

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 540 · function

```
void FComputeBufferDetail::ReleaseWriterRef()
```

AST · строки 540–558

```
542 Объявляет — FWriterStatePtr writerStatePtr = Header->GetWriterStatePtr();
543 Цикл — for (; ; )
545   Объявляет — FWriterState writerState = writerStatePtr.Get();
546   Вызывает check(writerState.GetRefCount() > 0)
548   Если (writerState.GetRefCount() == 1)
550     Вызывает MarkComplete()
553   Если (writerStatePtr.TryUpdate(writerState, FWriterState(writerState.GetChunkIdx(), writerState.GetReaderFlags(), writerState.GetRefCount() - 1, writerState.HasWrapped())))
555     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948199"></a>

## FComputeBufferDetail::IsComplete

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 560 · function

```
bool FComputeBufferDetail::IsComplete(int ReaderIdx) const
```

AST · строки 560–570

```
562 Объявляет — FReaderState ReaderState = Header->GetReaderStatePtr(ReaderIdx).Get();
563 Если (ReaderState.IsDetached())
565   Возвращает true
568 Объявляет — FChunkState ChunkState = Header->GetChunkStatePtr(ReaderState.GetChunkIdx()).Get();
569 Возвращает ChunkState.GetWriteState() == EWriteState::Complete && ReaderState.GetOffset() == ChunkState.GetLength()
```

<a id="sym-948200"></a>

## FComputeBufferDetail::DetachReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 572 · function

```
void FComputeBufferDetail::DetachReader(int ReaderIdx)
```

AST · строки 572–584

```
574 Объявляет — FReaderStatePtr ReaderStatePtr = Header->GetReaderStatePtr(ReaderIdx);
575 Цикл — for (; ; )
577   Объявляет — FReaderState ReaderState = ReaderStatePtr.Get();
578   Если (ReaderStatePtr.TryUpdate(ReaderState, FReaderState(ReaderState.GetChunkIdx(), ReaderState.GetOffset(), ReaderState.GetRefCount(), true)))
580     Вызывает ReaderEvents[ReaderIdx].Signal()
581     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948201"></a>

## FComputeBufferDetail::AdvanceReadPosition

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 586 · function

```
void FComputeBufferDetail::AdvanceReadPosition(int ReaderIdx,size_t Offset)
```

AST · строки 586–598

```
588 Объявляет — FReaderStatePtr ReaderStatePtr = Header->GetReaderStatePtr(ReaderIdx);
589 Цикл — for (; ; )
591   Объявляет — FReaderState ReaderState = ReaderStatePtr.Get();
592   Если (ReaderStatePtr.TryUpdate(ReaderState, FReaderState(ReaderState.GetChunkIdx(), ReaderState.GetOffset() + (int)Offset, ReaderState.GetRefCount(), ReaderState.IsDetached())))
594     Вызывает ReaderEvents[ReaderIdx].Signal()
595     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948202"></a>

## FComputeBufferDetail::GetMaxReadSize

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 600 · function

```
size_t FComputeBufferDetail::GetMaxReadSize(int ReaderIdx) const
```

AST · строки 600–619

```
602 Объявляет — FReaderState ReaderState = Header->GetReaderStatePtr(ReaderIdx).Get();
603 Если (ReaderState.IsDetached())
605   Возвращает 0
608 Объявляет — FChunkStatePtr ChunkStatePtr = Header->GetChunkStatePtr(ReaderState.GetChunkIdx());
609 Объявляет — FChunkState ChunkState = ChunkStatePtr.Get();
611 Если (ChunkState.HasReaderFlag(ReaderIdx))
613   Возвращает ChunkState.GetLength() - ReaderState.GetOffset()
615 Иначе
617   Возвращает 0
```

<a id="sym-948203"></a>

## FComputeBufferDetail::WaitToRead

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 621 · function

```
const unsigned char * FComputeBufferDetail::WaitToRead(int ReaderIdx,size_t MinSize,int TimeoutMs,bool * bOutHasTimedOut)
```

AST · строки 621–688

```
623 Цикл — for (; ; )
625   Объявляет — FReaderStatePtr ReaderStatePtr = Header->GetReaderStatePtr(ReaderIdx);
626   Объявляет — FReaderState ReaderState = ReaderStatePtr.Get();
627   Если (ReaderState.IsDetached())
629     Возвращает nullptr
632   Объявляет — FChunkStatePtr ChunkStatePtr = Header->GetChunkStatePtr(ReaderState.GetChunkIdx());
633   Объявляет — FChunkState ChunkState = ChunkStatePtr.Get();
635   Если (!ChunkState.HasReaderFlag(ReaderIdx))
638     Если (!ReaderEvents[ReaderIdx].Wait(TimeoutMs))
640       Если (bOutHasTimedOut)
642         Записывает в *bOutHasTimedOut значение true
644       Возвращает nullptr
647   Иначе
647     Если (ReaderState.GetOffset() + MinSize <= ChunkState.GetLength())
650       Возвращает ChunkPtrs[ReaderState.GetChunkIdx()] + ReaderState.GetOffset()
652     Иначе
652       Если (ChunkState.GetWriteState() == EWriteState::Writing)
655         Если (!ReaderEvents[ReaderIdx].Wait(TimeoutMs))
657           Если (bOutHasTimedOut)
659             Записывает в *bOutHasTimedOut значение true
661           Возвращает nullptr
664       Иначе
664         Если (ReaderState.GetOffset() < ChunkState.GetLength() || ChunkState.GetWriteState() == EWriteState::Complete)
667           Возвращает nullptr
669         Иначе
669           Если (ChunkState.GetWriteState() == EWriteState::MovedToNext)
672             Вызывает ChunkStatePtr.FinishReading(ReaderIdx)
673             Вызывает WriterEvent.Signal()
675             Объявляет — int NextChunkIdx = ReaderState.GetChunkIdx() + 1;
676             Если (NextChunkIdx == Header->NumChunks)
678               Записывает в NextChunkIdx значение 0
681             Вызывает ReaderStatePtr.TryUpdate(ReaderState, FReaderState(NextChunkIdx, 0, ReaderState.GetRefCount(), ReaderState.IsDetached()))
683           Иначе
685             Вызывает check(false)
```

<a id="sym-948204"></a>

## FComputeBufferDetail::MarkComplete

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 690 · function

```
bool FComputeBufferDetail::MarkComplete()
```

AST · строки 690–703

```
692 Объявляет — FWriterState WriterState = Header->GetWriterStatePtr().Get();
694 Объявляет — FChunkStatePtr ChunkStatePtr = Header->GetChunkStatePtr(WriterState.GetChunkIdx());
695 Если (ChunkStatePtr.Get().GetWriteState() != EWriteState::Complete)
697   Вызывает ChunkStatePtr.MarkComplete()
698   Вызывает SetAllReadEvents()
699   Возвращает true
702 Возвращает false
```

<a id="sym-948205"></a>

## FComputeBufferDetail::AdvanceWritePosition

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 705 · function

```
void FComputeBufferDetail::AdvanceWritePosition(size_t Size)
```

AST · строки 705–719

```
707 Если (Size > 0)
709   Объявляет — FWriterState WriterState = Header->GetWriterStatePtr().Get();
711   Объявляет — FChunkStatePtr ChunkStatePtr = Header->GetChunkStatePtr(WriterState.GetChunkIdx());
712   Объявляет — FChunkState ChunkState = ChunkStatePtr.Get();
714   Вызывает check(ChunkState.GetWriteState() == EWriteState::Writing)
715   Вызывает ChunkStatePtr.Append(Size)
717   Вызывает SetAllReadEvents()
```

<a id="sym-948206"></a>

## FComputeBufferDetail::GetMaxWriteSize

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 721 · function

```
size_t FComputeBufferDetail::GetMaxWriteSize() const
```

AST · строки 721–734

```
723 Объявляет — FWriterState WriterState = Header->GetWriterStatePtr().Get();
725 Объявляет — FChunkState ChunkState = Header->GetChunkStatePtr(WriterState.GetChunkIdx()).Get();
726 Если (ChunkState.GetWriteState() == EWriteState::Writing)
728   Возвращает Header->ChunkLength - ChunkState.GetLength()
730 Иначе
732   Возвращает 0
```

<a id="sym-948207"></a>

## FComputeBufferDetail::Write

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 736 · function

```
size_t FComputeBufferDetail::Write(const void * Buffer,size_t MaxSize,int TimeoutMs)
```

AST · строки 736–753

```
738 Объявляет — unsigned char* SendData = WaitToWrite(1, TimeoutMs);
739 Если (SendData == nullptr)
741   Возвращает 0
744 Объявляет — size_t SendSize = GetMaxWriteSize();
745 Если (MaxSize < SendSize)
747   Записывает в SendSize значение MaxSize
750 Вызывает memcpy(SendData, Buffer, SendSize)
751 Вызывает AdvanceWritePosition(SendSize)
752 Возвращает SendSize
```

<a id="sym-948208"></a>

## FComputeBufferDetail::WaitToWrite

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 755 · function

```
unsigned char * FComputeBufferDetail::WaitToWrite(size_t MinSize,int TimeoutMs)
```

AST · строки 755–817

```
757 Вызывает check(MinSize <= Header->ChunkLength)
760 Объявляет — FWriterState WriterState = Header->GetWriterStatePtr().Get();
761 Объявляет — int WriteChunkIdx = WriterState.GetChunkIdx();
763 Объявляет — FChunkStatePtr WriteChunkStatePtr = Header->GetChunkStatePtr(WriteChunkIdx);
766 Объявляет — FChunkState ChunkState = WriteChunkStatePtr.Get();
767 Если (ChunkState.GetWriteState() == EWriteState::Writing)
769   Объявляет — int Length = ChunkState.GetLength();
770   Если (Length + MinSize <= Header->ChunkLength)
772     Возвращает ChunkPtrs[WriteChunkIdx] + Length
775   Вызывает WriteChunkStatePtr.FinishWriting()
776   Вызывает SetAllReadEvents()
779 Если (ChunkState.GetWriteState() == EWriteState::Complete)
781   Возвращает nullptr
785 Объявляет — int NextWriteChunkIdx = WriteChunkIdx + 1;
786 Если (NextWriteChunkIdx == Header->NumChunks)
788   Записывает в NextWriteChunkIdx значение 0
792 Объявляет — FChunkStatePtr NextWriteChunkStatePtr = Header->GetChunkStatePtr(NextWriteChunkIdx);
793 Цикл — for (;;)
795   Объявляет — FChunkState NextWriteChunkState = NextWriteChunkStatePtr.Get();
796   Если (NextWriteChunkState.GetReaderFlags() != 0)
798     Если (!WriterEvent.Wait(TimeoutMs))
800       Возвращает nullptr
803   Иначе
803     Если (NextWriteChunkStatePtr.TryUpdate(NextWriteChunkState, FChunkState(EWriteState::Writing, WriterState.GetReaderFlags(), 0)))
805       Объявляет — FWriterStatePtr WriterStatePtr = Header->GetWriterStatePtr();
806       Если (WriterStatePtr.TryUpdate(WriterState, FWriterState(NextWriteChunkIdx, WriterState.GetReaderFlags(), WriterState.GetRefCount(), NextWriteChunkIdx == 0)))
808         Выходит из ближайшего цикла или switch — break;
810       Иначе
812         Записывает в WriterState значение WriterStatePtr.Get()
816 Возвращает ChunkPtrs[NextWriteChunkIdx]
```

<a id="sym-948209"></a>

## FComputeBufferDetail::InitShared

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 822 · function

```
void FComputeBufferDetail::InitShared(FComputeBufferDetail * Detail)
```

AST · строки 822–832

```
824 Объявляет — FHeader* Header = Detail->Header;
826 Объявляет — unsigned char* NextPtr = (unsigned char*)(Header + 1);
827 Цикл — for (int ChunkIdx = 0; ChunkIdx < Header->NumChunks; ChunkIdx++)
829   Записывает в Detail->ChunkPtrs[ChunkIdx] значение NextPtr
830   Обновляет NextPtr операцией += с Header->ChunkLength
```

<a id="sym-948210"></a>

## FComputeBufferDetail::SetAllReadEvents

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 834 · function

```
void FComputeBufferDetail::SetAllReadEvents()
```

AST · строки 834–840

```
836 Цикл — for (int Idx = 0; Idx < Header->NumReaders; Idx++)
838   Вызывает ReaderEvents[Idx].Signal()
```

<a id="sym-948211"></a>

## FComputeBuffer::FComputeBuffer

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 852 · function

```
FComputeBuffer::FComputeBuffer()
```

AST · строки 852–855

```
853 Инициализирует — : Detail(nullptr)
854 Пустое тело функции.
```

<a id="sym-948212"></a>

## FComputeBuffer::FComputeBuffer

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 857 · function

```
FComputeBuffer::FComputeBuffer(const FComputeBuffer & Other)
```

AST · строки 857–864

```
858 Инициализирует — : Detail(Other.Detail)
860 Если (Detail)
862   Вызывает Detail->AddRef()
```

<a id="sym-948213"></a>

## FComputeBuffer::FComputeBuffer

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 866 · function

```
FComputeBuffer::FComputeBuffer(FComputeBuffer && Other)
```

AST · строки 866–870

```
867 Инициализирует — : Detail(Other.Detail)
869 Записывает в Other.Detail значение nullptr
```

<a id="sym-948214"></a>

## FComputeBuffer::~FComputeBuffer

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 872 · function

```
FComputeBuffer::~FComputeBuffer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 872–875

```
874 Вызывает Close()
```

<a id="sym-948215"></a>

## FComputeBuffer::operator =

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 877 · function

```
FComputeBuffer & FComputeBuffer::operator =(const FComputeBuffer & Other)
```

Границы Ctags · строки 877–888

```
879 Вызывает Close()
881 Если (Other.Detail)
883   Записывает в Detail значение Other.Detail
884   Вызывает Detail->AddRef()
887 Возвращает *this
```

<a id="sym-948216"></a>

## FComputeBuffer::operator =

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 890 · function

```
FComputeBuffer & FComputeBuffer::operator =(FComputeBuffer && Other)
```

Границы Ctags · строки 890–898

```
892 Вызывает Close()
894 Записывает в Detail значение Other.Detail
895 Записывает в Other.Detail значение nullptr
897 Возвращает *this
```

<a id="sym-948217"></a>

## FComputeBuffer::CreateNew

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 900 · function

```
bool FComputeBuffer::CreateNew(const FParams & Params)
```

AST · строки 900–911

```
902 Вызывает Close()
904 Объявляет — TUniquePtr<FComputeBufferDetail> Buffer = FComputeBufferDetail::CreateNew(Params);
905 Если (Buffer)
907   Записывает в Detail значение Buffer.Release()
908   Возвращает true
910 Возвращает false
```

<a id="sym-948218"></a>

## FComputeBuffer::OpenExisting

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 913 · function

```
bool FComputeBuffer::OpenExisting(const char * Name)
```

AST · строки 913–924

```
915 Вызывает Close()
917 Объявляет — TUniquePtr<FComputeBufferDetail> Buffer = FComputeBufferDetail::OpenExisting(Name);
918 Если (Buffer)
920   Записывает в Detail значение Buffer.Release()
921   Возвращает true
923 Возвращает false
```

<a id="sym-948219"></a>

## FComputeBuffer::Close

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 926 · function

```
void FComputeBuffer::Close()
```

AST · строки 926–933

```
928 Если (Detail != nullptr)
930   Вызывает Detail->Release()
931   Записывает в Detail значение nullptr
```

<a id="sym-948220"></a>

## FComputeBuffer::CreateReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 935 · function

```
FComputeBufferReader FComputeBuffer::CreateReader()
```

AST · строки 935–940

```
937 Объявляет — int ReaderIdx = Detail->CreateReader();
938 Вызывает Detail->AddRef()
939 Возвращает FComputeBufferReader(Detail, ReaderIdx)
```

<a id="sym-948221"></a>

## FComputeBuffer::CreateWriter

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 942 · function

```
FComputeBufferWriter FComputeBuffer::CreateWriter()
```

AST · строки 942–947

```
944 Вызывает Detail->CreateWriter()
945 Вызывает Detail->AddRef()
946 Возвращает FComputeBufferWriter(Detail)
```

<a id="sym-948222"></a>

## FComputeBuffer::GetName

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 949 · function

```
const char * FComputeBuffer::GetName() const
```

AST · строки 949–952

```
951 Возвращает Detail->Name
```

<a id="sym-948223"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 961 · function

```
FComputeBufferReader::FComputeBufferReader()
```

AST · строки 961–965

```
962 Инициализирует — : Detail(nullptr) , ReaderIdx(0)
964 Пустое тело функции.
```

<a id="sym-948224"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 967 · function

```
FComputeBufferReader::FComputeBufferReader(const FComputeBufferReader & Other)
```

AST · строки 967–976

```
968 Инициализирует — : Detail(Other.Detail) , ReaderIdx(Other.ReaderIdx)
971 Если (Detail)
973   Вызывает Detail->AddRef()
974   Вызывает Detail->AddReaderRef(ReaderIdx)
```

<a id="sym-948225"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 978 · function

```
FComputeBufferReader::FComputeBufferReader(FComputeBufferReader && Other)
```

AST · строки 978–983

```
979 Инициализирует — : Detail(Other.Detail) , ReaderIdx(Other.ReaderIdx)
982 Записывает в Other.Detail значение nullptr
```

<a id="sym-948226"></a>

## FComputeBufferReader::~FComputeBufferReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 985 · function

```
FComputeBufferReader::~FComputeBufferReader()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 985–988

```
987 Вызывает Close()
```

<a id="sym-948227"></a>

## FComputeBufferReader::operator =

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 990 · function

```
FComputeBufferReader & FComputeBufferReader::operator =(const FComputeBufferReader & Other)
```

Границы Ctags · строки 990–1004

```
992 Вызывает Close()
994 Если (Other.Detail)
996   Записывает в Detail значение Other.Detail
997   Записывает в ReaderIdx значение Other.ReaderIdx
999   Вызывает Detail->AddRef()
1000   Вызывает Detail->AddReaderRef(ReaderIdx)
1003 Возвращает *this
```

<a id="sym-948228"></a>

## FComputeBufferReader::operator =

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1006 · function

```
FComputeBufferReader & FComputeBufferReader::operator =(FComputeBufferReader && Other)
```

Границы Ctags · строки 1006–1015

```
1008 Вызывает Close()
1010 Записывает в Detail значение Other.Detail
1011 Записывает в ReaderIdx значение Other.ReaderIdx
1013 Записывает в Other.Detail значение nullptr
1014 Возвращает *this
```

<a id="sym-948229"></a>

## FComputeBufferReader::Close

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1017 · function

```
void FComputeBufferReader::Close()
```

AST · строки 1017–1025

```
1019 Если (Detail != nullptr)
1021   Вызывает Detail->ReleaseReaderRef(ReaderIdx)
1022   Вызывает Detail->Release()
1023   Записывает в Detail значение nullptr
```

<a id="sym-948230"></a>

## FComputeBufferReader::Detach

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1027 · function

```
void FComputeBufferReader::Detach()
```

AST · строки 1027–1031

```
1029 Вызывает check(Detail)
1030 Вызывает Detail->DetachReader(ReaderIdx)
```

<a id="sym-948231"></a>

## FComputeBufferReader::IsComplete

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1033 · function

```
bool FComputeBufferReader::IsComplete() const
```

AST · строки 1033–1037

```
1035 Вызывает check(Detail)
1036 Возвращает Detail->IsComplete(ReaderIdx)
```

<a id="sym-948232"></a>

## FComputeBufferReader::AdvanceReadPosition

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1039 · function

```
void FComputeBufferReader::AdvanceReadPosition(size_t Size)
```

AST · строки 1039–1043

```
1041 Вызывает check(Detail)
1042 Вызывает Detail->AdvanceReadPosition(ReaderIdx, Size)
```

<a id="sym-948233"></a>

## FComputeBufferReader::GetMaxReadSize

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1045 · function

```
size_t FComputeBufferReader::GetMaxReadSize() const
```

AST · строки 1045–1049

```
1047 Вызывает check(Detail)
1048 Возвращает Detail->GetMaxReadSize(ReaderIdx)
```

<a id="sym-948234"></a>

## FComputeBufferReader::Read

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1051 · function

```
size_t FComputeBufferReader::Read(void * Buffer,size_t MaxSize,int TimeoutMs,bool * bOutTimedOut)
```

AST · строки 1051–1068

```
1053 Объявляет — const unsigned char* RecvData = WaitToRead(1, TimeoutMs, bOutTimedOut);
1054 Если (RecvData == nullptr)
1056   Возвращает 0
1059 Объявляет — size_t RecvSize = GetMaxReadSize();
1060 Если (MaxSize < RecvSize)
1062   Записывает в RecvSize значение MaxSize
1065 Вызывает memcpy(Buffer, RecvData, RecvSize)
1066 Вызывает AdvanceReadPosition(RecvSize)
1067 Возвращает RecvSize
```

<a id="sym-948235"></a>

## FComputeBufferReader::WaitToRead

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1070 · function

```
const unsigned char * FComputeBufferReader::WaitToRead(size_t MinSize,int TimeoutMs,bool * bOutTimedOut)
```

AST · строки 1070–1074

```
1072 Вызывает check(Detail)
1073 Возвращает Detail->WaitToRead(ReaderIdx, MinSize, TimeoutMs, bOutTimedOut)
```

<a id="sym-948236"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1076 · function

```
FComputeBufferReader::FComputeBufferReader(FComputeBufferDetail * InDetail,int InReaderIdx)
```

AST · строки 1076–1080

```
1077 Инициализирует — : Detail(InDetail) , ReaderIdx(InReaderIdx)
1079 Пустое тело функции.
```

<a id="sym-948237"></a>

## FComputeBufferReader::GetName

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1082 · function

```
const char * FComputeBufferReader::GetName() const
```

AST · строки 1082–1086

```
1084 Вызывает check(Detail)
1085 Возвращает Detail->Name
```

<a id="sym-948238"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1094 · function

```
FComputeBufferWriter::FComputeBufferWriter()
```

AST · строки 1094–1097

```
1095 Инициализирует — : Detail(nullptr)
1096 Пустое тело функции.
```

<a id="sym-948239"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1099 · function

```
FComputeBufferWriter::FComputeBufferWriter(const FComputeBufferWriter & Other)
```

AST · строки 1099–1107

```
1100 Инициализирует — : Detail(Other.Detail)
1102 Если (Detail)
1104   Вызывает Detail->AddRef()
1105   Вызывает Detail->AddWriterRef()
```

<a id="sym-948240"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1109 · function

```
FComputeBufferWriter::FComputeBufferWriter(FComputeBufferWriter && Other)
```

AST · строки 1109–1113

```
1110 Инициализирует — : Detail(Other.Detail)
1112 Записывает в Other.Detail значение nullptr
```

<a id="sym-948241"></a>

## FComputeBufferWriter::~FComputeBufferWriter

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1115 · function

```
FComputeBufferWriter::~FComputeBufferWriter()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1115–1118

```
1117 Вызывает Close()
```

<a id="sym-948242"></a>

## FComputeBufferWriter::operator =

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1120 · function

```
FComputeBufferWriter & FComputeBufferWriter::operator =(const FComputeBufferWriter & Other)
```

Границы Ctags · строки 1120–1132

```
1122 Вызывает Close()
1124 Если (Other.Detail)
1126   Записывает в Detail значение Other.Detail
1127   Вызывает Detail->AddWriterRef()
1128   Вызывает Detail->AddRef()
1131 Возвращает *this
```

<a id="sym-948243"></a>

## FComputeBufferWriter::operator =

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1134 · function

```
FComputeBufferWriter & FComputeBufferWriter::operator =(FComputeBufferWriter && Other)
```

Границы Ctags · строки 1134–1142

```
1136 Вызывает Close()
1138 Записывает в Detail значение Other.Detail
1139 Записывает в Other.Detail значение nullptr
1141 Возвращает *this
```

<a id="sym-948244"></a>

## FComputeBufferWriter::Close

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1145 · function

```
void FComputeBufferWriter::Close()
```

AST · строки 1145–1153

```
1147 Если (Detail != nullptr)
1149   Вызывает Detail->ReleaseWriterRef()
1150   Вызывает Detail->Release()
1151   Записывает в Detail значение nullptr
```

<a id="sym-948245"></a>

## FComputeBufferWriter::MarkComplete

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1155 · function

```
void FComputeBufferWriter::MarkComplete()
```

Передаёт управление Detail->MarkComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1158

```
1157 Вызывает Detail->MarkComplete()
```

<a id="sym-948246"></a>

## FComputeBufferWriter::AdvanceWritePosition

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1160 · function

```
void FComputeBufferWriter::AdvanceWritePosition(size_t Size)
```

Передаёт управление Detail->AdvanceWritePosition с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 1160–1163

```
1162 Вызывает Detail->AdvanceWritePosition(Size)
```

<a id="sym-948247"></a>

## FComputeBufferWriter::GetMaxWriteSize

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1165 · function

```
size_t FComputeBufferWriter::GetMaxWriteSize() const
```

Возвращает результат Detail->GetMaxWriteSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1168

```
1167 Возвращает Detail->GetMaxWriteSize()
```

<a id="sym-948248"></a>

## FComputeBufferWriter::GetChunkMaxLength

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1170 · function

```
size_t FComputeBufferWriter::GetChunkMaxLength() const
```

AST · строки 1170–1173

```
1172 Возвращает Detail->Header->ChunkLength
```

<a id="sym-948249"></a>

## FComputeBufferWriter::Write

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1175 · function

```
size_t FComputeBufferWriter::Write(const void * Buffer,size_t MaxSize,int TimeoutMs)
```

AST · строки 1175–1192

```
1177 Объявляет — unsigned char* SendData = WaitToWrite(1, TimeoutMs);
1178 Если (SendData == nullptr)
1180   Возвращает 0
1183 Объявляет — size_t SendSize = GetMaxWriteSize();
1184 Если (MaxSize < SendSize)
1186   Записывает в SendSize значение MaxSize
1189 Вызывает memcpy(SendData, Buffer, SendSize)
1190 Вызывает AdvanceWritePosition(SendSize)
1191 Возвращает SendSize
```

<a id="sym-948250"></a>

## FComputeBufferWriter::WaitToWrite

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1194 · function

```
unsigned char * FComputeBufferWriter::WaitToWrite(size_t MinSize,int TimeoutMs)
```

Возвращает результат Detail->WaitToWrite с аргументами MinSize, TimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1194–1197

```
1196 Возвращает Detail->WaitToWrite(MinSize, TimeoutMs)
```

<a id="sym-948251"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1199 · function

```
FComputeBufferWriter::FComputeBufferWriter(FComputeBufferDetail * InDetail)
```

AST · строки 1199–1202

```
1200 Инициализирует — : Detail(InDetail)
1201 Пустое тело функции.
```

<a id="sym-948252"></a>

## FComputeBufferWriter::GetName

Source/Developer/Horde/Private/Compute/ComputeBuffer.cpp, строка 1204 · function

```
const char * FComputeBufferWriter::GetName() const
```

AST · строки 1204–1207

```
1206 Возвращает Detail->Name
```

<a id="sym-948253"></a>

## FComputeChannel::FComputeChannel

Source/Developer/Horde/Private/Compute/ComputeChannel.cpp, строка 8 · function

```
FComputeChannel::FComputeChannel()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-948254"></a>

## FComputeChannel::FComputeChannel

Source/Developer/Horde/Private/Compute/ComputeChannel.cpp, строка 12 · function

```
FComputeChannel::FComputeChannel(FComputeBufferReader InReader,FComputeBufferWriter InWriter)
```

AST · строки 12–16

```
13 Инициализирует — : Reader(MoveTemp(InReader)) , Writer(MoveTemp(InWriter))
15 Пустое тело функции.
```

<a id="sym-948255"></a>

## FComputeChannel::~FComputeChannel

Source/Developer/Horde/Private/Compute/ComputeChannel.cpp, строка 18 · function

```
FComputeChannel::~FComputeChannel()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-948256"></a>

## FComputeChannel::IsValid

Source/Developer/Horde/Private/Compute/ComputeChannel.cpp, строка 22 · function

```
bool FComputeChannel::IsValid() const
```

Возвращает результат Reader.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Reader.IsValid()
```

<a id="sym-948257"></a>

## FComputeChannel::Send

Source/Developer/Horde/Private/Compute/ComputeChannel.cpp, строка 27 · function

```
size_t FComputeChannel::Send(const void * Data,size_t Size,int TimeoutMs)
```

Возвращает результат Writer.Write с аргументами Data, Size, TimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Writer.Write(Data, Size, TimeoutMs)
```

<a id="sym-948258"></a>

## FComputeChannel::Recv

Source/Developer/Horde/Private/Compute/ComputeChannel.cpp, строка 32 · function

```
size_t FComputeChannel::Recv(void * Data,size_t Size,int TimeoutMs)
```

Возвращает результат Reader.Read с аргументами Data, Size, TimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Reader.Read(Data, Size, TimeoutMs)
```

<a id="sym-948259"></a>

## FComputeChannel::MarkComplete

Source/Developer/Horde/Private/Compute/ComputeChannel.cpp, строка 37 · function

```
void FComputeChannel::MarkComplete()
```

Передаёт управление Writer.MarkComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Writer.MarkComplete()
```

<a id="sym-948260"></a>

## operator <<

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 44 · function

```
std::ostream & operator <<(std::ostream & os,const FFormatErrno &)
```

Границы Ctags · строки 44–48

```
46 Операция — os << "(errno=" << errno << ": " << strerror(errno) << ")"
47 Возвращает os
```

<a id="sym-948261"></a>

## FComputeEvent::FComputeEvent

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 53 · function

```
FComputeEvent::FComputeEvent()
```

AST · строки 53–57

```
54 Инициализирует — : Handle(nullptr) , Anonymous(false)
56 Пустое тело функции.
```

<a id="sym-948262"></a>

## FComputeEvent::~FComputeEvent

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 59 · function

```
FComputeEvent::~FComputeEvent()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Close()
```

<a id="sym-948263"></a>

## FComputeEvent::Create

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 64 · function

```
bool FComputeEvent::Create(const char * Name)
```

AST · строки 64–90

```
66 Вызывает Close()
68 Записывает в Anonymous значение Name == nullptr
70 Если (Anonymous)
72   Операция — new (&Handle) FEventRef()
73   Возвращает true
77 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
78   Записывает в Handle значение CreateEventA(NULL, false, false, Name)
79   Возвращает Handle != nullptr
80   Ветка препроцессора — #else
81     Объявляет — sem_t* Value = sem_open(Name, O_CREAT | O_EXCL, 0666, 1);
82     Если (Value != SEM_FAILED)
84       Записывает в Handle значение Value
85       Возвращает true
87     Вызывает checkf(false, TEXT("sem_open to create semaphore with name %hs failed (%hs)"), Name, strerror(errno))
88     Возвращает false
```

<a id="sym-948264"></a>

## FComputeEvent::OpenExisting

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 92 · function

```
bool FComputeEvent::OpenExisting(const char * Name)
```

AST · строки 92–111

```
94 Вызывает Close()
96 Вызывает check(Name)
97 Записывает в Anonymous значение false
99 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
100   Записывает в Handle значение OpenEventA(SYNCHRONIZE | EVENT_MODIFY_STATE, true, Name)
101   Возвращает Handle != nullptr
102   Ветка препроцессора — #else
103     Объявляет — sem_t* Value = sem_open(Name, 0);
104     Если (Value != SEM_FAILED)
106       Записывает в Handle значение Value
107       Возвращает true
109     Возвращает false
```

<a id="sym-948265"></a>

## FComputeEvent::Close

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 113 · function

```
void FComputeEvent::Close()
```

AST · строки 113–135

```
115 Если (Anonymous)
117   Вызывает ((FEventRef*)&Handle)->~FEventRef()
118   Записывает в Handle значение nullptr
119   Завершает вызов без значения
122 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
123   Если (Handle != nullptr)
125     Вызывает CloseHandle(Handle)
126     Записывает в Handle значение nullptr
128   Ветка препроцессора — #else
129     Если (Handle != nullptr)
131       Вызывает sem_close((sem_t*)Handle)
132       Записывает в Handle значение nullptr
```

<a id="sym-948266"></a>

## FComputeEvent::Signal

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 137 · function

```
void FComputeEvent::Signal()
```

AST · строки 137–150

```
139 Если (Anonymous)
141   Вызывает (*((FEventRef*)&Handle))->Trigger()
142   Завершает вызов без значения
145 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
146   Вызывает SetEvent(Handle)
147   Ветка препроцессора — #else
148     Вызывает sem_post((sem_t*)Handle)
```

<a id="sym-948267"></a>

## FComputeEvent::Wait

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 152 · function

```
bool FComputeEvent::Wait(int timeoutMs)
```

AST · строки 152–215

```
154 Если (Anonymous)
156   Возвращает (*((FEventRef*)&Handle))->Wait(timeoutMs == -1 ? MAX_uint32 : timeoutMs)
159 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
160   Объявляет — DWORD WaitParam = (timeoutMs < 0) ? INFINITE : (DWORD)timeoutMs;
161   Возвращает WaitForSingleObject(Handle, WaitParam) != WAIT_TIMEOUT
162   Ветка препроцессора — #else
163     Если (timeoutMs == -1)
165       Возвращает sem_wait((sem_t*)Handle) == 0
168     Если (sem_trywait((sem_t*)Handle) == 0)
170       Возвращает true
173     Если (timeoutMs == 0)
175       Возвращает false
178     Объявляет — struct timespec ts;
179     Если (clock_gettime(CLOCK_REALTIME, &ts) == -1)
181       Вызывает check(false)
182       Возвращает false
185     Объявляет — const long long NsPerSec = 1'000'000'000;
186     Объявляет — const long long NsPerMs = NsPerSec / 1000;
188     Объявляет — long long newNs = (long long)ts.tv_nsec + (timeoutMs * NsPerMs);
189     Записывает в ts.tv_nsec значение newNs % NsPerSec
190     Обновляет ts.tv_sec операцией += с newNs / NsPerSec
192     Ветка препроцессора — #if UE_COMPUTE_PLATFORM_MAC
193       Цикл — for(;;)
195         Если (sem_trywait((sem_t*)Handle) == 0)
197           Возвращает true
200         Объявляет — struct timespec currentTs;
201         Если (clock_gettime(CLOCK_REALTIME, &currentTs) != 0 || currentTs.tv_sec > ts.tv_sec || (currentTs.tv_sec == ts.tv_sec && currentTs.tv_nsec > ts.tv_nsec))
203           Возвращает false
206         Объявляет — struct timespec sleepTs = { 0, };
207         Записывает в sleepTs.tv_nsec значение 100 * NsPerMs
209         Вызывает nanosleep(&sleepTs, nullptr)
211       Ветка препроцессора — #else
212         Возвращает sem_timedwait((sem_t*)Handle, &ts) == 0
```

<a id="sym-948268"></a>

## FComputeMemoryMappedFile::FComputeMemoryMappedFile

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 219 · function

```
FComputeMemoryMappedFile::FComputeMemoryMappedFile()
```

AST · строки 219–226

```
220 Инициализирует — : Handle(nullptr) , Pointer(nullptr) , MappedSize(0) , OwnerName(nullptr) , Anonymous(false)
225 Пустое тело функции.
```

<a id="sym-948269"></a>

## FComputeMemoryMappedFile::~FComputeMemoryMappedFile

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 228 · function

```
FComputeMemoryMappedFile::~FComputeMemoryMappedFile()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает Close()
```

<a id="sym-948270"></a>

## FComputeMemoryMappedFile::Create

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 233 · function

```
bool FComputeMemoryMappedFile::Create(const char * Name,long long Capacity)
```

AST · строки 233–290

```
235 Вызывает Close()
237 Записывает в Anonymous значение Name == nullptr
239 Если (Anonymous)
241   Записывает в Pointer значение FMemory::Malloc(Capacity)
242   Записывает в MappedSize значение Capacity
243   Возвращает true
246 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
247   Объявляет — LARGE_INTEGER LargeInteger;
248   Записывает в LargeInteger.QuadPart значение Capacity
250   Записывает в Handle значение CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, LargeInteger.HighPart, LargeInteger.LowPart, Name)
251   Если (Handle == nullptr)
253     Возвращает false
256   Записывает в Pointer значение MapViewOfFile(Handle, FILE_MAP_ALL_ACCESS, 0, 0, 0)
257   Если (Pointer == nullptr)
259     Возвращает false
262   Возвращает true
263   Ветка препроцессора — #else
264     Объявляет — int Fd = shm_open(Name, O_CREAT | O_EXCL | O_RDWR, 0666);
265     Если (Fd < 0)
267       Операция — std::cerr << "Unable to create shared memory object '" << Name << "' " << FFormatErrno() << std::endl
268       Возвращает false
271     Записывает в Handle значение (void*)(size_t)Fd
272     Записывает в MappedSize значение Capacity
273     Записывает в OwnerName значение strdup(Name)
275     Если (ftruncate(Fd, MappedSize) < 0)
277       Операция — std::cerr << "Unable to update size of shared memory object '" << Name << "' to " << MappedSize << " " << FFormatErrno() << std::endl
278       Возвращает false
281     Записывает в Pointer значение mmap(nullptr, MappedSize, PROT_READ | PROT_WRITE, MAP_SHARED, Fd, 0)
282     Если (Pointer == MAP_FAILED)
284       Операция — std::cerr << "Unable to map shared memory object '" << Name << " " << FFormatErrno() << std::endl
285       Возвращает false
288     Возвращает true
```

<a id="sym-948271"></a>

## FComputeMemoryMappedFile::OpenExisting

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 292 · function

```
bool FComputeMemoryMappedFile::OpenExisting(const char * Name)
```

AST · строки 292–336

```
294 Вызывает Close()
296 Вызывает check(Name)
297 Записывает в Anonymous значение false
299 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
300   Записывает в Handle значение OpenFileMappingA(FILE_MAP_ALL_ACCESS, true, Name)
301   Если (Handle == nullptr)
303     Возвращает false
306   Записывает в Pointer значение MapViewOfFile(Handle, FILE_MAP_ALL_ACCESS, 0, 0, 0)
307   Если (Pointer == nullptr)
309     Возвращает false
312   Возвращает true
313   Ветка препроцессора — #else
314     Объявляет — int Fd = shm_open(Name, O_RDWR, 0666);
315     Если (Fd < 0)
317       Операция — std::cerr << "Unable to open shared memory object '" << Name << "' " << FFormatErrno() << std::endl
318       Возвращает false
321     Записывает в Handle значение (void*)(size_t)Fd
323     Объявляет — struct stat st;
324     Вызывает fstat(Fd, &st)
325     Записывает в MappedSize значение st.st_size
327     Записывает в Pointer значение mmap(nullptr, MappedSize, PROT_READ | PROT_WRITE, MAP_SHARED, Fd, 0)
328     Если (Pointer == MAP_FAILED)
330       Операция — std::cerr << "Unable to map shared memory object '" << Name << " " << FFormatErrno() << std::endl
331       Возвращает false
334     Возвращает true
```

<a id="sym-948272"></a>

## FComputeMemoryMappedFile::Close

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 338 · function

```
void FComputeMemoryMappedFile::Close()
```

AST · строки 338–380

```
340 Если (Anonymous)
342   Вызывает FMemory::Free(Pointer)
343   Записывает в Pointer значение nullptr
344   Завершает вызов без значения
347 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
348   Если (Pointer != nullptr)
350     Вызывает UnmapViewOfFile(Pointer)
351     Записывает в Pointer значение nullptr
354   Если (Handle != nullptr)
356     Вызывает CloseHandle(Handle)
357     Записывает в Handle значение nullptr
359   Ветка препроцессора — #else
360     Если (OwnerName != nullptr)
362       Вызывает shm_unlink(OwnerName)
363       Вызывает free(OwnerName)
364       Записывает в OwnerName значение nullptr
367     Если (Pointer != nullptr)
369       Вызывает munmap(Pointer, MappedSize)
370       Записывает в Pointer значение nullptr
373     Объявляет — int Fd = (int)(size_t)Handle;
374     Если (Fd > 0)
376       Вызывает close(Fd)
377       Записывает в Handle значение nullptr
```

<a id="sym-948273"></a>

## FComputeMemoryMappedFile::GetPointer

Source/Developer/Horde/Private/Compute/ComputePlatform.cpp, строка 382 · function

```
void * FComputeMemoryMappedFile::GetPointer() const
```

AST · строки 382–389

```
384 Ветка препроцессора — #if UE_COMPUTE_PLATFORM_WINDOWS
385   Возвращает Pointer
386   Ветка препроцессора — #else
387     Возвращает (unsigned char*)Pointer + 16
```

<a id="sym-948274"></a>

## FComputeEvent::FComputeEvent

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 16 · prototype

```
FComputeEvent::FComputeEvent()
```

[Разбор связанной реализации](symbols-0949.md#sym-948261)

<a id="sym-948275"></a>

## FComputeEvent::~FComputeEvent

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 17 · prototype

```
FComputeEvent::~FComputeEvent()
```

[Разбор связанной реализации](symbols-0949.md#sym-948262)

<a id="sym-948276"></a>

## FComputeEvent::Create

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 20 · prototype

```
bool FComputeEvent::Create(const char * Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948263)

Комментарий исходника

```
Creates a new event with the given name
```

<a id="sym-948277"></a>

## FComputeEvent::OpenExisting

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 23 · prototype

```
bool FComputeEvent::OpenExisting(const char * Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948264)

Комментарий исходника

```
Opens an existing event created elsewhere
```

<a id="sym-948278"></a>

## FComputeEvent::Close

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 26 · prototype

```
void FComputeEvent::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948265)

Комментарий исходника

```
Close the event and release its resources
```

<a id="sym-948279"></a>

## FComputeEvent::Signal

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 29 · prototype

```
void FComputeEvent::Signal()
```

[Разбор связанной реализации](symbols-0949.md#sym-948266)

Комментарий исходника

```
Signal the event, releasing any waiters
```

<a id="sym-948280"></a>

## FComputeEvent::Wait

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 32 · prototype

```
bool FComputeEvent::Wait(int timeoutMs)
```

[Разбор связанной реализации](symbols-0949.md#sym-948267)

Комментарий исходника

```
Wait for the event to be signalled or timeout. Pass -1 for timeoutMs to wait infinitely.
```

<a id="sym-948281"></a>

## FComputeMemoryMappedFile::FComputeMemoryMappedFile

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 45 · prototype

```
FComputeMemoryMappedFile::FComputeMemoryMappedFile()
```

[Разбор связанной реализации](symbols-0949.md#sym-948268)

<a id="sym-948282"></a>

## FComputeMemoryMappedFile::~FComputeMemoryMappedFile

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 46 · prototype

```
FComputeMemoryMappedFile::~FComputeMemoryMappedFile()
```

[Разбор связанной реализации](symbols-0949.md#sym-948269)

<a id="sym-948283"></a>

## FComputeMemoryMappedFile::Create

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 49 · prototype

```
bool FComputeMemoryMappedFile::Create(const char * Name,long long Capacity)
```

[Разбор связанной реализации](symbols-0949.md#sym-948270)

Комментарий исходника

```
Creates a new memory mapped file with the given capacity
```

<a id="sym-948284"></a>

## FComputeMemoryMappedFile::OpenExisting

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 52 · prototype

```
bool FComputeMemoryMappedFile::OpenExisting(const char * Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948271)

Комментарий исходника

```
Opens an existing memory mapped file
```

<a id="sym-948285"></a>

## FComputeMemoryMappedFile::Close

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 55 · prototype

```
void FComputeMemoryMappedFile::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948272)

Комментарий исходника

```
Close the memory mapped file handle
```

<a id="sym-948286"></a>

## FComputeMemoryMappedFile::GetPointer

Source/Developer/Horde/Private/Compute/ComputePlatform.h, строка 58 · prototype

```
void * FComputeMemoryMappedFile::GetPointer() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948273)

Комментарий исходника

```
Gets a pointer to the mapped memory
```

<a id="sym-948287"></a>

## FComputeSocket::FComputeSocket

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 17 · function

```
FComputeSocket::FComputeSocket()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-948288"></a>

## FComputeSocket::~FComputeSocket

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 21 · function

```
FComputeSocket::~FComputeSocket()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-948289"></a>

## FComputeSocket::CreateChannel

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 25 · function

```
TSharedPtr<FComputeChannel> FComputeSocket::CreateChannel(int ChannelId,bool Anonymous)
```

AST · строки 25–43

```
27 Объявляет — FComputeBuffer::FParams Params;
28 Записывает в Params.Anonymous значение Anonymous
30 Объявляет — FComputeBuffer RecvBuffer;
31 Если (!RecvBuffer.CreateNew(Params))
33   Возвращает {}
36 Объявляет — FComputeBuffer SendBuffer;
37 Если (!SendBuffer.CreateNew(Params))
39   Возвращает {}
42 Возвращает CreateChannel(ChannelId, std::move(RecvBuffer), std::move(SendBuffer))
```

<a id="sym-948290"></a>

## FComputeSocket::CreateChannel

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 45 · function

```
TSharedPtr<FComputeChannel> FComputeSocket::CreateChannel(int ChannelId,FComputeBuffer RecvBuffer,FComputeBuffer SendBuffer)
```

AST · строки 45–53

```
47 Объявляет — TSharedPtr<FComputeChannel> Channel = MakeShared<FComputeChannel>(RecvBuffer.CreateReader(), SendBuffer.CreateWriter());
49 Вызывает AttachRecvBuffer(ChannelId, std::move(RecvBuffer))
50 Вызывает AttachSendBuffer(ChannelId, std::move(SendBuffer))
52 Возвращает Channel
```

<a id="sym-948291"></a>

## FWorkerComputeSocket::FWorkerComputeSocket

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 65 · function

```
FWorkerComputeSocket::FWorkerComputeSocket()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-948292"></a>

## FWorkerComputeSocket::~FWorkerComputeSocket

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 69 · function

```
FWorkerComputeSocket::~FWorkerComputeSocket()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Close()
```

<a id="sym-948293"></a>

## FWorkerComputeSocket::StartCommunication

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 74 · function

```
void FWorkerComputeSocket::StartCommunication()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-948294"></a>

## FWorkerComputeSocket::Open

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 78 · function

```
bool FWorkerComputeSocket::Open()
```

AST · строки 78–87

```
80 Объявляет — char EnvVar[FComputeBuffer::MaxNameLength];
81 Если (!FHordePlatform::GetEnvironmentVariable(IpcEnvVar, EnvVar, sizeof(EnvVar) / sizeof(EnvVar[0])))
83   Возвращает false
86 Возвращает Open(EnvVar)
```

<a id="sym-948295"></a>

## FWorkerComputeSocket::Open

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 89 · function

```
bool FWorkerComputeSocket::Open(const char * CommandBufferName)
```

AST · строки 89–98

```
91 Объявляет — FComputeBuffer CommandBuffer;
92 Если (CommandBuffer.OpenExisting(CommandBufferName))
94   Записывает в CommandBufferWriter значение CommandBuffer.CreateWriter()
95   Возвращает true
97 Возвращает false
```

<a id="sym-948296"></a>

## FWorkerComputeSocket::Close

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 100 · function

```
void FWorkerComputeSocket::Close()
```

Передаёт управление CommandBufferWriter.Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает CommandBufferWriter.Close()
```

<a id="sym-948297"></a>

## FWorkerComputeSocket::AttachRecvBuffer

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 105 · function

```
void FWorkerComputeSocket::AttachRecvBuffer(int ChannelId,FComputeBuffer RecvBuffer)
```

AST · строки 105–109

```
107 Вызывает AttachBuffer(ChannelId, EMessageType::AttachRecvBuffer, RecvBuffer.GetName())
108 Вызывает Buffers.push_back(std::move(RecvBuffer))
```

<a id="sym-948298"></a>

## FWorkerComputeSocket::AttachSendBuffer

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 111 · function

```
void FWorkerComputeSocket::AttachSendBuffer(int ChannelId,FComputeBuffer SendBuffer)
```

AST · строки 111–115

```
113 Вызывает AttachBuffer(ChannelId, EMessageType::AttachSendBuffer, SendBuffer.GetName())
114 Вызывает Buffers.push_back(std::move(SendBuffer))
```

<a id="sym-948299"></a>

## FWorkerComputeSocket::AttachBuffer

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 117 · function

```
void FWorkerComputeSocket::AttachBuffer(int ChannelId,EMessageType Type,const char * Name)
```

AST · строки 117–127

```
119 Объявляет — unsigned char* Data = CommandBufferWriter.WaitToWrite(1024);
121 Объявляет — size_t Len = 0;
122 Обновляет Len операцией += с WriteVarUInt(Data + Len, (unsigned char)Type)
123 Обновляет Len операцией += с WriteVarUInt(Data + Len, (unsigned int)ChannelId)
124 Обновляет Len операцией += с WriteString(Data + Len, Name)
126 Вызывает CommandBufferWriter.AdvanceWritePosition(Len)
```

<a id="sym-948300"></a>

## FWorkerComputeSocket::RunServer

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 129 · function

```
void FWorkerComputeSocket::RunServer(FComputeBufferReader & CommandBufferReader,FComputeSocket & Socket)
```

AST · строки 129–187

```
131 Объявляет — const unsigned char* Message;
132 Цикл с условием — while ((Message = CommandBufferReader.WaitToRead(1)) != nullptr)
134   Объявляет — size_t Len = 0;
136   Объявляет — unsigned int Type;
137   Обновляет Len операцией += с ReadVarUInt(Message + Len, &Type)
139   Объявляет — EMessageType MessageType = (EMessageType)*Message;
140   Выбор ветви — switch (MessageType)
142     Ветка EMessageType::AttachSendBuffer
144       Объявляет — unsigned int ChannelId;
145       Обновляет Len операцией += с ReadVarUInt(Message + Len, &ChannelId)
147       Объявляет — char Name[FComputeBuffer::MaxNameLength];
148       Обновляет Len операцией += с ReadString(Message + Len, Name, FComputeBuffer::MaxNameLength)
150       Объявляет — FComputeBuffer Buffer;
151       Если (Buffer.OpenExisting(Name))
153         Вызывает Socket.AttachSendBuffer(ChannelId, Buffer)
155       Иначе
157         Вызывает check(false)
160       Выходит из ближайшего цикла или switch — break;
161     Ветка EMessageType::AttachRecvBuffer
163       Объявляет — unsigned int ChannelId;
164       Обновляет Len операцией += с ReadVarUInt(Message + Len, &ChannelId)
166       Объявляет — char Name[FComputeBuffer::MaxNameLength];
167       Обновляет Len операцией += с ReadString(Message + Len, Name, FComputeBuffer::MaxNameLength)
169       Объявляет — FComputeBuffer Buffer;
170       Если (Buffer.OpenExisting(Name))
172         Вызывает Socket.AttachRecvBuffer(ChannelId, Buffer)
174       Иначе
176         Вызывает check(false)
179       Выходит из ближайшего цикла или switch — break;
180     Ветка default
181       Вызывает check(false)
182       Завершает вызов без значения
185   Вызывает CommandBufferReader.AdvanceReadPosition(Len)
```

<a id="sym-948301"></a>

## FWorkerComputeSocket::ReadVarUInt

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 189 · function

```
size_t FWorkerComputeSocket::ReadVarUInt(const unsigned char * Pos,unsigned int * OutValue)
```

AST · строки 189–210

```
191 Объявляет — size_t ByteCount = FHordePlatform::CountLeadingZeros((unsigned char)(~*static_cast<const unsigned char*>(Pos))) - 23;
193 Объявляет — unsigned int Value = *Pos++ & (unsigned char)(0xff >> ByteCount);
194 Выбор ветви — switch (ByteCount - 1)
196   Ветка 8
196     Обновляет Value операцией <<= с 8
196     Обновляет Value операцией |= с *Pos++
197   Ветка 7
197     Обновляет Value операцией <<= с 8
197     Обновляет Value операцией |= с *Pos++
198   Ветка 6
198     Обновляет Value операцией <<= с 8
198     Обновляет Value операцией |= с *Pos++
199   Ветка 5
199     Обновляет Value операцией <<= с 8
199     Обновляет Value операцией |= с *Pos++
200   Ветка 4
200     Обновляет Value операцией <<= с 8
200     Обновляет Value операцией |= с *Pos++
201   Ветка 3
201     Обновляет Value операцией <<= с 8
201     Обновляет Value операцией |= с *Pos++
202   Ветка 2
202     Обновляет Value операцией <<= с 8
202     Обновляет Value операцией |= с *Pos++
203   Ветка 1
203     Обновляет Value операцией <<= с 8
203     Обновляет Value операцией |= с *Pos++
204   Ветка default
205     Выходит из ближайшего цикла или switch — break;
208 Записывает в *OutValue значение Value
209 Возвращает ByteCount
```

<a id="sym-948302"></a>

## FWorkerComputeSocket::ReadString

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 212 · function

```
size_t FWorkerComputeSocket::ReadString(const unsigned char * Pos,char * OutText,size_t OutTextMaxLen)
```

AST · строки 212–220

```
214 Объявляет — unsigned int TextLen;
216 Объявляет — size_t Len = ReadVarUInt(Pos, &TextLen);
217 Вызывает FCStringAnsi::Strncpy(OutText, (const char*)Pos + Len, OutTextMaxLen)
219 Возвращает Len + TextLen
```

<a id="sym-948303"></a>

## FWorkerComputeSocket::WriteVarUInt

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 222 · function

```
size_t FWorkerComputeSocket::WriteVarUInt(unsigned char * Pos,unsigned int Value)
```

AST · строки 222–241

```
226 Объявляет — unsigned int ByteCount = (unsigned int)(int(FHordePlatform::FloorLog2(Value)) / 7 + 1);
228 Объявляет — unsigned char* OutBytes = Pos + ByteCount - 1;
229 Выбор ветви — switch (ByteCount - 1)
231   Ветка 4
231     Записывает в *OutBytes-- значение (unsigned char)(Value)
231     Обновляет Value операцией >>= с 8
231     Операция — [[fallthrough]];
232   Ветка 3
232     Записывает в *OutBytes-- значение (unsigned char)(Value)
232     Обновляет Value операцией >>= с 8
232     Операция — [[fallthrough]];
233   Ветка 2
233     Записывает в *OutBytes-- значение (unsigned char)(Value)
233     Обновляет Value операцией >>= с 8
233     Операция — [[fallthrough]];
234   Ветка 1
234     Записывает в *OutBytes-- значение (unsigned char)(Value)
234     Обновляет Value операцией >>= с 8
234     Операция — [[fallthrough]];
235   Ветка default
236     Выходит из ближайшего цикла или switch — break;
238 Записывает в *OutBytes значение (unsigned char)(0xff << (9 - ByteCount)) | (unsigned char)(Value)
240 Возвращает ByteCount
```

<a id="sym-948304"></a>

## FWorkerComputeSocket::WriteString

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 243 · function

```
size_t FWorkerComputeSocket::WriteString(unsigned char * Pos,const char * Text)
```

AST · строки 243–251

```
245 Объявляет — size_t TextLen = strlen(Text);
247 Объявляет — size_t Len = WriteVarUInt(Pos, (int)TextLen);
248 Вызывает memcpy((char*)Pos + Len, Text, TextLen)
250 Возвращает Len + TextLen
```

<a id="sym-948305"></a>

## FRemoteComputeSocket::FRemoteComputeSocket

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 282 · function

```
FRemoteComputeSocket::FRemoteComputeSocket(TUniquePtr<FComputeTransport> InTransport,EComputeSocketEndpoint InEndpoint)
```

AST · строки 282–287

```
283 Инициализирует — : Transport(MoveTemp(InTransport)) , Endpoint(InEndpoint) , PingThreadFinishCV(EEventMode::ManualReset)
286 Пустое тело функции.
```

<a id="sym-948306"></a>

## FRemoteComputeSocket::~FRemoteComputeSocket

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 289 · function

```
FRemoteComputeSocket::~FRemoteComputeSocket()
```

AST · строки 289–312

```
291 Вызывает PingThreadFinishCV->Trigger()
293 Перебор — for (FComputeBufferReader& Reader : Readers)
295   Вызывает Reader.Detach()
298 Перебор — for (std::pair<const int, std::thread>& Pair : SendThreads)
300   Вызывает Pair.second.join()
303 Вызывает Transport->Close()
306 Если (RecvThread.joinable())
308   Вызывает check(PingThread.joinable())
309   Вызывает RecvThread.join()
310   Вызывает PingThread.join()
```

<a id="sym-948307"></a>

## FRemoteComputeSocket::StartCommunication

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 314 · function

```
void FRemoteComputeSocket::StartCommunication()
```

AST · строки 314–319

```
317 Записывает в RecvThread значение std::thread(&FRemoteComputeSocket::RecvThreadProc, this)
318 Записывает в PingThread значение std::thread(&FRemoteComputeSocket::PingThreadProc, this)
```

<a id="sym-948308"></a>

## FRemoteComputeSocket::PingThreadProc

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 321 · function

```
void FRemoteComputeSocket::PingThreadProc()
```

AST · строки 321–340

```
323 Цикл — for (;;)
326   Объявляет — FScopeLock Lock(&CriticalSection);
328   Объявляет — FFrameHeader Header;
329   Записывает в Header.Channel значение 0
330   Записывает в Header.Size значение -3
332   Вызывает Transport->SendMessage(&Header, sizeof(Header))
335   Если (PingThreadFinishCV->Wait(2000))
337     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948309"></a>

## FRemoteComputeSocket::RecvThreadProc

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 342 · function

```
void FRemoteComputeSocket::RecvThreadProc()
```

AST · строки 342–368

```
344 Объявляет — std::unordered_map<int, FComputeBufferWriter> CachedWriters;
347 Объявляет — FFrameHeader Header;
348 Цикл с условием — while (Transport->RecvMessage(&Header, sizeof(Header)))
350   Если (Header.Size >= 0)
352     Если (!ReadFrame(CachedWriters, Header.Channel, Header.Size))
354       Вызывает UE_LOGF(LogHorde, Log, "Failed to read frame header (Channel %d, Size %d)", Header.Channel, Header.Size)
355       Завершает вызов без значения
358   Иначе
358     Если (Header.Size == (int)EControlMessageType::Detach)
360       Вызывает DetachRecvBuffer(CachedWriters, Header.Channel)
362     Иначе
364       Вызывает UE_LOGF(LogHorde, Warning, "Invalid frame header size received (%d)", Header.Size)
365       Завершает вызов без значения
```

<a id="sym-948310"></a>

## FRemoteComputeSocket::SendThreadProc

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 370 · function

```
void FRemoteComputeSocket::SendThreadProc(int Channel,FComputeBufferReader Reader)
```

AST · строки 370–391

```
372 Объявляет — FFrameHeader Header;
373 Записывает в Header.Channel значение Channel
375 Объявляет — const unsigned char* Data;
376 Цикл с условием — while ((Data = Reader.WaitToRead(1)) != nullptr)
378   Объявляет — FScopeLock Lock(&CriticalSection);
379   Записывает в Header.Size значение (int)Reader.GetMaxReadSize()
380   Вызывает Transport->SendMessage(&Header, sizeof(Header))
381   Вызывает Transport->SendMessage(Data, Header.Size)
382   Вызывает Reader.AdvanceReadPosition(Header.Size)
385 Если (Reader.IsComplete())
387   Объявляет — FScopeLock Lock(&CriticalSection);
388   Записывает в Header.Size значение (int)EControlMessageType::Detach
389   Вызывает Transport->SendMessage(&Header, sizeof(Header))
```

<a id="sym-948311"></a>

## FRemoteComputeSocket::ReadFrame

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 393 · function

```
bool FRemoteComputeSocket::ReadFrame(std::unordered_map<int,FComputeBufferWriter> & CachedWriters,int Channel,int Size)
```

AST · строки 393–419

```
395 Объявляет — std::unordered_map<int, FComputeBufferWriter>::iterator Iter = CachedWriters.find(Channel);
396 Если (Iter == CachedWriters.end())
398   Объявляет — FScopeLock Lock(&CriticalSection);
400   Записывает в Iter значение Writers.find(Channel)
401   Если (Iter == Writers.end())
403     Возвращает false
406   Записывает в Iter значение CachedWriters.insert(*Iter).first
409 Объявляет — FComputeBufferWriter& Writer = Iter->second;
411 Объявляет — unsigned char* Data = Writer.WaitToWrite(Size);
412 Если (!Transport->RecvMessage(Data, Size))
414   Возвращает false
417 Вызывает Writer.AdvanceWritePosition(Size)
418 Возвращает true
```

<a id="sym-948312"></a>

## FRemoteComputeSocket::AttachRecvBuffer

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 421 · function

```
void FRemoteComputeSocket::AttachRecvBuffer(int ChannelId,FComputeBuffer RecvBuffer)
```

AST · строки 421–426

```
423 Объявляет — FScopeLock Lock(&CriticalSection);
424 Объявляет — FComputeBufferWriter Writer = RecvBuffer.CreateWriter();
425 Вызывает Writers.insert(std::pair<int, FComputeBufferWriter>(ChannelId, std::move(Writer)))
```

<a id="sym-948313"></a>

## FRemoteComputeSocket::AttachSendBuffer

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 428 · function

```
void FRemoteComputeSocket::AttachSendBuffer(int ChannelId,FComputeBuffer SendBuffer)
```

AST · строки 428–434

```
430 Объявляет — FScopeLock Lock(&CriticalSection);
431 Объявляет — FComputeBufferReader Reader = SendBuffer.CreateReader();
432 Вызывает Readers.push_back(Reader)
433 Вызывает SendThreads.insert(std::make_pair(ChannelId, std::thread(&FRemoteComputeSocket::SendThreadProc, this, ChannelId, std::move(Reader))))
```

<a id="sym-948314"></a>

## FRemoteComputeSocket::DetachRecvBuffer

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 436 · function

```
void FRemoteComputeSocket::DetachRecvBuffer(std::unordered_map<int,FComputeBufferWriter> & CachedWriters,int Channel)
```

AST · строки 436–448

```
438 Вызывает CachedWriters.erase(Channel)
440 Объявляет — FScopeLock Lock(&CriticalSection);
442 Объявляет — std::unordered_map<int, FComputeBufferWriter>::iterator Iter = Writers.find(Channel);
443 Если (Iter != Writers.end())
445   Вызывает Iter->second.MarkComplete()
446   Вызывает Writers.erase(Iter)
```

<a id="sym-948315"></a>

## CreateComputeSocket

Source/Developer/Horde/Private/Compute/ComputeSocket.cpp, строка 451 · function

```
TUniquePtr<FComputeSocket> CreateComputeSocket(TUniquePtr<FComputeTransport> Transport,EComputeSocketEndpoint Endpoint)
```

AST · строки 451–454

```
453 Возвращает TUniquePtr<FComputeSocket>(new FRemoteComputeSocket(MoveTemp(Transport), Endpoint))
```

<a id="sym-948316"></a>

## FComputeTransport::~FComputeTransport

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 6 · function

```
FComputeTransport::~FComputeTransport()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-948317"></a>

## FComputeTransport::SendMessage

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 10 · function

```
bool FComputeTransport::SendMessage(const void * Data,size_t Size)
```

AST · строки 10–25

```
12 Объявляет — const unsigned char* RemainingData = (const unsigned char*)Data;
13 Цикл — for (size_t RemainingSize = Size; RemainingSize > 0; )
15   Объявляет — size_t SentSize = Send(RemainingData, RemainingSize);
16   Если (SentSize == 0)
18     Возвращает false
21   Обновляет RemainingData операцией += с SentSize
22   Обновляет RemainingSize операцией -= с SentSize
24 Возвращает true
```

<a id="sym-948318"></a>

## FComputeTransport::RecvMessage

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 27 · function

```
bool FComputeTransport::RecvMessage(void * Data,size_t Size)
```

AST · строки 27–42

```
29 Объявляет — unsigned char* RemainingData = (unsigned char*)Data;
30 Цикл — for (size_t RemainingSize = Size; RemainingSize > 0; )
32   Объявляет — size_t RecvSize = Recv(RemainingData, RemainingSize);
33   Если (RecvSize == 0)
35     Возвращает false
38   Обновляет RemainingData операцией += с RecvSize
39   Обновляет RemainingSize операцией -= с RecvSize
41 Возвращает true
```

<a id="sym-948319"></a>

## FBufferTransport::FBufferTransport

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 46 · function

```
FBufferTransport::FBufferTransport(FComputeBufferWriter InSendBufferWriter,FComputeBufferReader InRecvBufferReader)
```

AST · строки 46–50

```
47 Инициализирует — : SendBufferWriter(std::move(InSendBufferWriter)) , RecvBufferReader(std::move(InRecvBufferReader))
49 Пустое тело функции.
```

<a id="sym-948320"></a>

## FBufferTransport::IsValid

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 52 · function

```
bool FBufferTransport::IsValid() const
```

AST · строки 52–55

```
54 Возвращает SendBufferWriter.IsValid() && RecvBufferReader.IsValid()
```

<a id="sym-948321"></a>

## FBufferTransport::Send

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 57 · function

```
size_t FBufferTransport::Send(const void * Data,size_t Size)
```

AST · строки 57–66

```
59 Объявляет — unsigned char* Buffer = SendBufferWriter.WaitToWrite(1);
61 Объявляет — size_t WriteSize = std::min(Size, SendBufferWriter.GetMaxWriteSize());
62 Вызывает memcpy(Buffer, Data, WriteSize)
63 Вызывает SendBufferWriter.AdvanceWritePosition(WriteSize)
65 Возвращает WriteSize
```

<a id="sym-948322"></a>

## FBufferTransport::Recv

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 68 · function

```
size_t FBufferTransport::Recv(void * Data,size_t Size)
```

AST · строки 68–77

```
70 Объявляет — const unsigned char* Buffer = RecvBufferReader.WaitToRead(1);
72 Объявляет — size_t ReadSize = std::min(Size, RecvBufferReader.GetMaxReadSize());
73 Вызывает memcpy(Data, Buffer, ReadSize)
74 Вызывает RecvBufferReader.AdvanceReadPosition(ReadSize)
76 Возвращает ReadSize
```

<a id="sym-948323"></a>

## FBufferTransport::MarkComplete

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 79 · function

```
void FBufferTransport::MarkComplete()
```

Передаёт управление SendBufferWriter.MarkComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает SendBufferWriter.MarkComplete()
```

<a id="sym-948324"></a>

## FBufferTransport::Close

Source/Developer/Horde/Private/Compute/ComputeTransport.cpp, строка 84 · function

```
void FBufferTransport::Close()
```

Передаёт управление RecvBufferReader.Detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает RecvBufferReader.Detach()
```

<a id="sym-948325"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/Horde/Private/Horde.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogHorde)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-948326"></a>

## FHordeModule::StartupModule

Source/Developer/Horde/Private/Horde.cpp, строка 18 · function

```
void FHordeModule::StartupModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-948327"></a>

## IMPLEMENT_MODULE

Source/Developer/Horde/Private/Horde.cpp, строка 23 · function

```
IMPLEMENT_MODULE(FHordeModule,Horde)
```

Границы Ctags · строки 23–35

```
29 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::TryGet();
30 Если (DesktopPlatform == nullptr)
32   Возвращает false
34 Возвращает DesktopPlatform->GetHordeUrl(OutUrl, OutUrlConfigSource)
```

<a id="sym-948328"></a>

## FHorde::GetTemplateName

Source/Developer/Horde/Private/Horde.cpp, строка 37 · function

```
FString FHorde::GetTemplateName()
```

AST · строки 37–49

```
39 Объявляет — static FString TemplateName;
41 Если (TemplateName.IsEmpty())
43   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeTemplateName="), TemplateName))
45     Записывает в TemplateName значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_TEMPLATENAME"))
48 Возвращает TemplateName
```

<a id="sym-948329"></a>

## FHorde::GetTemplateId

Source/Developer/Horde/Private/Horde.cpp, строка 51 · function

```
FString FHorde::GetTemplateId()
```

AST · строки 51–64

```
53 Объявляет — static FString TemplateId;
55 Если (TemplateId.IsEmpty())
57   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeTemplateId="), TemplateId))
59     Записывает в TemplateId значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_TEMPLATEID"))
63 Возвращает TemplateId
```

<a id="sym-948330"></a>

## FHorde::GetJobId

Source/Developer/Horde/Private/Horde.cpp, строка 66 · function

```
FString FHorde::GetJobId()
```

AST · строки 66–79

```
68 Объявляет — static FString JobId;
70 Если (JobId.IsEmpty())
72   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeJobId="), JobId))
74     Записывает в JobId значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_JOBID"))
78 Возвращает JobId
```

<a id="sym-948331"></a>

## FHorde::GetJobURL

Source/Developer/Horde/Private/Horde.cpp, строка 81 · function

```
FString FHorde::GetJobURL()
```

AST · строки 81–102

```
83 Операция — struct FJobUrlInitializer { FString Value; FJobUrlInitializer() { if (!FParse::Value(FCommandLine::Get(), TEXT("HordeJobUrl="), Value)) { Value = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL")); if (Value.Len() > 0) { Value /= FString::Printf(TEXT("job/%s"), *GetJobId()); } } } }
100 Объявляет — static const FJobUrlInitializer JobUrl;
101 Возвращает JobUrl.Value
```

<a id="sym-948332"></a>

## FHorde::GetJobURL::FJobUrlInitializer::FJobUrlInitializer

Source/Developer/Horde/Private/Horde.cpp, строка 87 · function

```
FHorde::GetJobURL::FJobUrlInitializer::FJobUrlInitializer()
```

AST · строки 87–97

```
89 Если (!FParse::Value(FCommandLine::Get(), TEXT("HordeJobUrl="), Value))
91   Записывает в Value значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL"))
92   Если (Value.Len() > 0)
94     Обновляет Value операцией /= с FString::Printf(TEXT("job/%s"), *GetJobId())
```

<a id="sym-948333"></a>

## FHorde::GetStepId

Source/Developer/Horde/Private/Horde.cpp, строка 104 · function

```
FString FHorde::GetStepId()
```

AST · строки 104–116

```
106 Объявляет — static FString StepId;
108 Если (StepId.IsEmpty())
110   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeStepId="), StepId))
112     Записывает в StepId значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_STEPID"))
115 Возвращает StepId
```

<a id="sym-948334"></a>

## FHorde::GetStepURL

Source/Developer/Horde/Private/Horde.cpp, строка 118 · function

```
FString FHorde::GetStepURL()
```

AST · строки 118–121

```
120 Возвращает FString::Printf(TEXT("%s?step=%s"), *GetJobURL(), *GetStepId())
```

<a id="sym-948335"></a>

## FHorde::GetStepName

Source/Developer/Horde/Private/Horde.cpp, строка 123 · function

```
FString FHorde::GetStepName()
```

AST · строки 123–135

```
125 Объявляет — FString StepName;
127 Если (StepName.IsEmpty())
129   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeStepName="), StepName))
131     Записывает в StepName значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_STEPNAME"))
134 Возвращает StepName
```

<a id="sym-948336"></a>

## FHorde::GetBatchId

Source/Developer/Horde/Private/Horde.cpp, строка 138 · function

```
FString FHorde::GetBatchId()
```

AST · строки 138–149

```
140 Объявляет — FString BatchId;
141 Если (BatchId.IsEmpty())
143   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeBatchId="), BatchId))
145     Записывает в BatchId значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_BATCHID"))
148 Возвращает BatchId
```

<a id="sym-948337"></a>

## FHorde::GetServerURL

Source/Developer/Horde/Private/Horde.cpp, строка 151 · function

```
FString FHorde::GetServerURL()
```

AST · строки 151–163

```
153 Объявляет — static FString ServerURL;
155 Если (ServerURL.IsEmpty())
157   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeServerUrl="), ServerURL))
159     Записывает в ServerURL значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL"))
162 Возвращает ServerURL
```

<a id="sym-948338"></a>

## FHordeHttpClient::FHordeHttpClient

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 12 · function

```
FHordeHttpClient::FHordeHttpClient(FString InServerUrl)
```

AST · строки 12–15

```
13 Инициализирует — : ServerUrl(InServerUrl)
14 Пустое тело функции.
```

<a id="sym-948339"></a>

## FHordeHttpClient::~FHordeHttpClient

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 17 · function

```
FHordeHttpClient::~FHordeHttpClient()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-948340"></a>

## FHordeHttpClient::Login

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 21 · function

```
bool FHordeHttpClient::Login(bool bUnattended,FFeedbackContext * Warn)
```

AST · строки 21–38

```
23 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::TryGet();
24 Если (DesktopPlatform != nullptr)
26   Объявляет — FString NewToken;
27   Объявляет — FDateTime ExpiresAt;
28   Объявляет — bool bWasInteractive = false;
30   Объявляет — EDesktopLoginInteractionLevel InteractionLevel = bUnattended ? EDesktopLoginInteractionLevel::TimeLimited : EDesktopLoginInteractionLevel::Interactive;
31   Если (DesktopPlatform->GetHordeAccessToken(ServerUrl, InteractionLevel, Warn, NewToken, ExpiresAt, bWasInteractive))
33     Записывает в Token значение NewToken
34     Возвращает true
37 Возвращает false
```

<a id="sym-948341"></a>

## FHordeHttpClient::LoginWithOidc

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 40 · function

```
bool FHordeHttpClient::LoginWithOidc(const TCHAR * Profile,bool bUnattended,FFeedbackContext * Warn)
```

AST · строки 40–57

```
42 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::TryGet();
43 Если (DesktopPlatform != nullptr)
45   Объявляет — FString NewToken;
46   Объявляет — FDateTime ExpiresAt;
47   Объявляет — bool bWasInteractive = false;
49   Объявляет — EDesktopLoginInteractionLevel InteractionLevel = bUnattended ? EDesktopLoginInteractionLevel::TimeLimited : EDesktopLoginInteractionLevel::Interactive;
50   Если (DesktopPlatform->GetOidcAccessToken(FPaths::RootDir(), FString(), Profile, InteractionLevel, Warn, NewToken, ExpiresAt, bWasInteractive))
52     Записывает в Token значение NewToken
53     Возвращает true
56 Возвращает false
```

<a id="sym-948342"></a>

## FHordeHttpClient::LoginWithEnvironmentVariable

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 59 · function

```
bool FHordeHttpClient::LoginWithEnvironmentVariable()
```

AST · строки 59–68

```
61 Объявляет — FString EnvVarHordeToken = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_TOKEN"));
62 Если (!EnvVarHordeToken.IsEmpty())
64   Записывает в Token значение MoveTemp(EnvVarHordeToken)
65   Возвращает true
67 Возвращает false
```

<a id="sym-948343"></a>

## FHordeHttpClient::CreateRequest

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 70 · function

```
TSharedRef<IHttpRequest> FHordeHttpClient::CreateRequest(const TCHAR * Verb,const TCHAR * Path)
```

AST · строки 70–83

```
72 Объявляет — FHttpModule& Module = FHttpModule::Get();
74 Объявляет — TSharedRef<IHttpRequest> Request = Module.CreateRequest();
75 Вызывает Request->SetVerb(Verb)
76 Вызывает Request->SetURL(ServerUrl / Path)
77 Если (Token.Len() > 0)
79   Вызывает Request->SetHeader(TEXT("Authorization"), FString::Printf(TEXT("Bearer %s"), *Token))
82 Возвращает Request
```

<a id="sym-948344"></a>

## FHordeHttpClient::Get

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 85 · function

```
TSharedRef<IHttpResponse> FHordeHttpClient::Get(const TCHAR * Path)
```

AST · строки 85–88

```
87 Возвращает ExecuteRequest(CreateRequest(TEXT("GET"), Path))
```

<a id="sym-948345"></a>

## FHordeHttpClient::ExecuteRequest

Source/Developer/Horde/Private/HordeHttpClient.cpp, строка 90 · function

```
TSharedRef<IHttpResponse> FHordeHttpClient::ExecuteRequest(TSharedRef<IHttpRequest> Request)
```

AST · строки 90–103

```
92 Вызывает verify(Request->ProcessRequest())
94 Цикл — for (;;)
96   Объявляет — FHttpResponsePtr Response = Request->GetResponse();
97   Если (Response)
99     Возвращает Response.ToSharedRef()
101   Вызывает FPlatformProcess::Sleep(0.05f)
```

<a id="sym-948346"></a>

## FHordePlatform::NotImplemented

Source/Developer/Horde/Private/HordePlatform.cpp, строка 42 · function

```
void FHordePlatform::NotImplemented()
```

AST · строки 42–49

```
44 Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
45   Вызывает abort()
46   Ветка препроцессора — #else
47     Выбрасывает исключение — throw std::string("Not Implemented");
```

<a id="sym-948347"></a>

## FHordePlatform::NotSupported

Source/Developer/Horde/Private/HordePlatform.cpp, строка 51 · function

```
void FHordePlatform::NotSupported(const char * Message)
```

AST · строки 51–58

```
53 Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
54   Вызывает abort()
55   Ветка препроцессора — #else
56     Выбрасывает исключение — throw std::string(Message);
```

<a id="sym-948348"></a>

## FHordePlatform::GetEnvironmentVariable

Source/Developer/Horde/Private/HordePlatform.cpp, строка 60 · function

```
bool FHordePlatform::GetEnvironmentVariable(const char * Name,char * Buffer,size_t BufferLen)
```

AST · строки 60–74

```
62 Ветка препроцессора — #if PLATFORM_WINDOWS
63   Объявляет — int Length = GetEnvironmentVariableA(Name, Buffer, (DWORD)BufferLen);
64   Возвращает Length > 0 && Length < BufferLen
65   Ветка препроцессора — #else
66     Объявляет — char* Value = getenv(Name);
67     Если (Value != nullptr)
69       Вызывает FCStringAnsi::Strncpy(Buffer, Value, BufferLen)
70       Возвращает true
72     Возвращает false
```

<a id="sym-948349"></a>

## FHordePlatform::CreateUniqueIdentifier

Source/Developer/Horde/Private/HordePlatform.cpp, строка 76 · function

```
void FHordePlatform::CreateUniqueIdentifier(char * NameBuffer,size_t NameBufferLen)
```

AST · строки 76–112

```
78 Объявляет — static int32 Counter = 0;
79 Объявляет — uint32 Index = (uint32)FPlatformAtomics::InterlockedIncrement(&Counter);
81 Ветка препроцессора — #if UE_HORDE_PLATFORM_WINDOWS
82   Объявляет — uint32 Pid = GetCurrentProcessId();
83   Объявляет — uint64 Time = GetTickCount64();
84   Ветка препроцессора — #else
85     Объявляет — struct timespec ts;
86     Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
87     Объявляет — uint32 Pid = (uint32)getpid();
88     Объявляет — uint64 Time = (uint64)(ts.tv_sec%100000);
91 Объявляет — TExternalStringBuilder<char> Builder(NameBuffer, NameBufferLen);
94 Объявляет — auto AppendValue = [&](auto Value) { constexpr char CharSet[] = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"; constexpr int Base = sizeof(CharSet) - 1; do { Builder.AppendChar(CharSet[Value % Base]); Value /= Base; } while (Value); };
106 Вызывает AppendValue(Pid)
107 Вызывает Builder.AppendChar('_')
108 Вызывает AppendValue(Time)
109 Вызывает Builder.AppendChar('_')
110 Вызывает AppendValue(Index)
111 Вызывает Builder.ToString()
```

<a id="sym-948350"></a>

## FHordePlatform::CreateUniqueIdentifier::__anonae69d74d0102

Source/Developer/Horde/Private/HordePlatform.cpp, строка 95 · function

```
FHordePlatform::CreateUniqueIdentifier::__anonae69d74d0102(auto Value)
```

Лямбда AST · строки 95–104

```
94 Захват лямбды — [&]
96 Объявляет — constexpr char CharSet[] = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
97 Объявляет — constexpr int Base = sizeof(CharSet) - 1;
98 Тело цикла — do
100   Вызывает Builder.AppendChar(CharSet[Value % Base])
101   Обновляет Value операцией /= с Base
98 Условие продолжения — (Value)
```

<a id="sym-948351"></a>

## FHordePlatform::CreateUniqueName

Source/Developer/Horde/Private/HordePlatform.cpp, строка 114 · function

```
void FHordePlatform::CreateUniqueName(char * NameBuffer,size_t NameBufferLen)
```

AST · строки 114–127

```
116 Ветка препроцессора — #if UE_HORDE_PLATFORM_WINDOWS
117   Объявляет — const char Prefix[] = "Local\\COMPUTE_";
118   Ветка препроцессора — #else
119     Объявляет — const char Prefix[] = "/UEC_";
122 Объявляет — size_t PrefixLen = (sizeof(Prefix) / sizeof(Prefix[0])) - 1;
123 Вызывает check(NameBufferLen > PrefixLen)
125 Вызывает memcpy(NameBuffer, Prefix, PrefixLen * sizeof(char))
126 Вызывает CreateUniqueIdentifier(NameBuffer + PrefixLen, NameBufferLen - PrefixLen)
```

<a id="sym-948352"></a>

## FHordePlatform::FloorLog2

Source/Developer/Horde/Private/HordePlatform.cpp, строка 129 · function

```
unsigned int FHordePlatform::FloorLog2(unsigned int Value)
```

AST · строки 129–132

```
131 Возвращает std::max<unsigned int>(0, 31 - std::countl_zero(Value))
```

<a id="sym-948353"></a>

## FHordePlatform::CountLeadingZeros

Source/Developer/Horde/Private/HordePlatform.cpp, строка 134 · function

```
unsigned int FHordePlatform::CountLeadingZeros(unsigned int Value)
```

Возвращает результат std::countl_zero с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает std::countl_zero(Value)
```

<a id="sym-948354"></a>

## FHordePlatform::TryParseSizeT

Source/Developer/Horde/Private/HordePlatform.cpp, строка 139 · function

```
bool FHordePlatform::TryParseSizeT(const char * Source,size_t SourceLen,size_t & OutValue,size_t & OutNumBytes)
```

AST · строки 139–155

```
141 Записывает в OutValue значение 0
142 Записывает в OutNumBytes значение 0
144 Цикл — for (; OutNumBytes < SourceLen; OutNumBytes++)
146   Объявляет — char Character = Source[OutNumBytes];
147   Если (Character < '0' || Character > '9')
149     Выходит из ближайшего цикла или switch — break;
151   Записывает в OutValue значение (OutValue * 10) + (Character - '0')
154 Возвращает OutNumBytes > 0
```

<a id="sym-948355"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/Horde/Private/HordePlatform.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHorde,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-948356"></a>

## FHordePlatform::NotImplemented

Source/Developer/Horde/Private/HordePlatform.h, строка 19 · prototype

```
void FHordePlatform::NotImplemented()
```

[Разбор связанной реализации](symbols-0949.md#sym-948346)

Комментарий исходника

```
Indicate that the current codepath is not implemented
```

<a id="sym-948357"></a>

## FHordePlatform::NotSupported

Source/Developer/Horde/Private/HordePlatform.h, строка 22 · prototype

```
void FHordePlatform::NotSupported(const char * Message)
```

[Разбор связанной реализации](symbols-0949.md#sym-948347)

Комментарий исходника

```
Indicate that the current codepath is not supported
```

<a id="sym-948358"></a>

## FHordePlatform::GetEnvironmentVariable

Source/Developer/Horde/Private/HordePlatform.h, строка 25 · prototype

```
bool FHordePlatform::GetEnvironmentVariable(const char * Name,char * Buffer,size_t BufferLen)
```

[Разбор связанной реализации](symbols-0949.md#sym-948348)

Комментарий исходника

```
Reads an environment variable
```

<a id="sym-948359"></a>

## FHordePlatform::CreateUniqueIdentifier

Source/Developer/Horde/Private/HordePlatform.h, строка 28 · prototype

```
void FHordePlatform::CreateUniqueIdentifier(char * NameBuffer,size_t NameBufferLen)
```

[Разбор связанной реализации](symbols-0949.md#sym-948349)

Комментарий исходника

```
Creates a unique identifier
```

<a id="sym-948360"></a>

## FHordePlatform::CreateUniqueName

Source/Developer/Horde/Private/HordePlatform.h, строка 31 · prototype

```
void FHordePlatform::CreateUniqueName(char * NameBuffer,size_t NameBufferLen)
```

[Разбор связанной реализации](symbols-0949.md#sym-948351)

Комментарий исходника

```
Creates a unique object name
```

<a id="sym-948361"></a>

## FHordePlatform::FloorLog2

Source/Developer/Horde/Private/HordePlatform.h, строка 38 · prototype

```
unsigned int FHordePlatform::FloorLog2(unsigned int Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948352)

Комментарий исходника

```
Find the log2 of the given value, returning 0 if the value is zero.
```

<a id="sym-948362"></a>

## FHordePlatform::CountLeadingZeros

Source/Developer/Horde/Private/HordePlatform.h, строка 41 · prototype

```
unsigned int FHordePlatform::CountLeadingZeros(unsigned int Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948353)

Комментарий исходника

```
Count the number of leading zeros in the given value.
```

<a id="sym-948363"></a>

## FHordePlatform::TryParseSizeT

Source/Developer/Horde/Private/HordePlatform.h, строка 48 · prototype

```
bool FHordePlatform::TryParseSizeT(const char * Source,size_t SourceLen,size_t & OutValue,size_t & OutNumBytes)
```

[Разбор связанной реализации](symbols-0949.md#sym-948354)

Комментарий исходника

```
Parse an integer from a string, returning the number of bytes read
```

<a id="sym-948364"></a>

## FGetServerInfoResponse::FGetServerInfoResponse

Source/Developer/Horde/Private/Server/ServerMessages.cpp, строка 5 · function

```
FGetServerInfoResponse::FGetServerInfoResponse()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-948365"></a>

## FGetServerInfoResponse::~FGetServerInfoResponse

Source/Developer/Horde/Private/Server/ServerMessages.cpp, строка 9 · function

```
FGetServerInfoResponse::~FGetServerInfoResponse()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-948366"></a>

## FGetServerInfoResponse::Serialize

Source/Developer/Horde/Private/Server/ServerMessages.cpp, строка 13 · function

```
void FGetServerInfoResponse::Serialize(FJsonSerializerBase & Serializer,bool bFlatObject)
```

AST · строки 13–18

```
15 Вызывает JSON_SERIALIZE("ServerVersion", ServerVersion)
16 Вызывает JSON_SERIALIZE("AgentVersion", AgentVersion)
17 Вызывает JSON_SERIALIZE("OsDescription", OsDescription)
```

<a id="sym-948367"></a>

## FGetAuthConfigResponse::FGetAuthConfigResponse

Source/Developer/Horde/Private/Server/ServerMessages.cpp, строка 22 · function

```
FGetAuthConfigResponse::FGetAuthConfigResponse()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-948368"></a>

## FGetAuthConfigResponse::~FGetAuthConfigResponse

Source/Developer/Horde/Private/Server/ServerMessages.cpp, строка 26 · function

```
FGetAuthConfigResponse::~FGetAuthConfigResponse()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-948369"></a>

## FGetAuthConfigResponse::Serialize

Source/Developer/Horde/Private/Server/ServerMessages.cpp, строка 30 · function

```
void FGetAuthConfigResponse::Serialize(FJsonSerializerBase & Serializer,bool bFlatObject)
```

AST · строки 30–36

```
32 Вызывает JSON_SERIALIZE("Method", Method)
33 Вызывает JSON_SERIALIZE("ServerUrl", ServerUrl)
34 Вызывает JSON_SERIALIZE("ClientId", ClientId)
35 Вызывает JSON_SERIALIZE_ARRAY("LocalRedirectUrls", LocalRedirectUrls)
```

<a id="sym-948370"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 5 · function

```
FSharedBufferView::FSharedBufferView()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-948371"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 9 · function

```
FSharedBufferView::FSharedBufferView(FSharedBuffer InBuffer)
```

AST · строки 9–13

```
10 Инициализирует — : Buffer(MoveTemp(InBuffer)) , View(Buffer.GetView())
12 Пустое тело функции.
```

<a id="sym-948372"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 15 · function

```
FSharedBufferView::FSharedBufferView(FSharedBuffer InBuffer,const FMemoryView & InView)
```

AST · строки 15–19

```
16 Инициализирует — : Buffer(MoveTemp(InBuffer)) , View(InView)
18 Пустое тело функции.
```

<a id="sym-948373"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 21 · function

```
FSharedBufferView::FSharedBufferView(FSharedBuffer InBuffer,size_t InOffset,size_t InLength)
```

AST · строки 21–25

```
22 Инициализирует — : Buffer(MoveTemp(InBuffer)) , View(Buffer.GetView().Mid(InOffset, InLength))
24 Пустое тело функции.
```

<a id="sym-948374"></a>

## FSharedBufferView::~FSharedBufferView

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 27 · function

```
FSharedBufferView::~FSharedBufferView()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-948375"></a>

## FSharedBufferView::Copy

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 31 · function

```
FSharedBufferView FSharedBufferView::Copy(const FMemoryView & Span)
```

AST · строки 31–34

```
33 Возвращает FSharedBufferView(FSharedBuffer::Clone(Span))
```

<a id="sym-948376"></a>

## FSharedBufferView::Slice

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 36 · function

```
FSharedBufferView FSharedBufferView::Slice(uint64 Offset) const
```

AST · строки 36–39

```
38 Возвращает FSharedBufferView(Buffer, View.Mid(Offset))
```

<a id="sym-948377"></a>

## FSharedBufferView::Slice

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 41 · function

```
FSharedBufferView FSharedBufferView::Slice(uint64 Offset,uint64 Length) const
```

AST · строки 41–44

```
43 Возвращает FSharedBufferView(Buffer, View.Mid(Offset, Length))
```

<a id="sym-948378"></a>

## FSharedBufferView::GetPointer

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 46 · function

```
const unsigned char * FSharedBufferView::GetPointer() const
```

AST · строки 46–49

```
48 Возвращает (const unsigned char*)View.GetData()
```

<a id="sym-948379"></a>

## FSharedBufferView::GetLength

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 51 · function

```
size_t FSharedBufferView::GetLength() const
```

Возвращает результат View.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает View.GetSize()
```

<a id="sym-948380"></a>

## FSharedBufferView::GetView

Source/Developer/Horde/Private/SharedBufferView.cpp, строка 56 · function

```
FMemoryView FSharedBufferView::GetView() const
```

AST · строки 56–59

```
58 Возвращает View
```

<a id="sym-948381"></a>

## FBlob::FBlob

Source/Developer/Horde/Private/Storage/Blob.cpp, строка 6 · function

```
FBlob::FBlob(const FBlobType & InType,FSharedBufferView InData,TArray<FBlobHandle> InReferences)
```

AST · строки 6–10

```
7 Инициализирует — : Type(InType) , Data(MoveTemp(InData)) , References(MoveTemp(InReferences))
10 Пустое тело функции.
```

<a id="sym-948382"></a>

## FBlob::~FBlob

Source/Developer/Horde/Private/Storage/Blob.cpp, строка 12 · function

```
FBlob::~FBlob()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-948383"></a>

## FBlobHandle::operator ==

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 8 · function

```
bool FBlobHandle::operator ==(const FBlobHandle & Other) const
```

AST · строки 8–18

```
10 Если (Other.IsValid())
12   Возвращает Get()->Equals(*Other.Get())
14 Иначе
16   Возвращает !Other.IsValid()
```

<a id="sym-948384"></a>

## FBlobHandle::operator !=

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 20 · function

```
bool FBlobHandle::operator !=(const FBlobHandle & Other) const
```

AST · строки 20–23

```
22 Возвращает !(*this == Other)
```

<a id="sym-948385"></a>

## GetTypeHash

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 25 · function

```
uint32 GetTypeHash(const FBlobHandle & Handle)
```

Возвращает результат Handle->GetHashCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Handle->GetHashCode()
```

<a id="sym-948386"></a>

## FBlobHandleData::~FBlobHandleData

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 32 · function

```
FBlobHandleData::~FBlobHandleData()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-948387"></a>

## FBlobHandleData::Equals

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 36 · function

```
bool FBlobHandleData::Equals(const FBlobHandleData & Other) const
```

AST · строки 36–39

```
38 Возвращает GetType() == Other.GetType()
```

<a id="sym-948388"></a>

## FBlobHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 41 · function

```
uint32 FBlobHandleData::GetHashCode() const
```

AST · строки 41–44

```
43 Возвращает (uint32)(size_t)GetType()
```

<a id="sym-948389"></a>

## FBlobHandleData::ReadType

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 46 · function

```
FBlobType FBlobHandleData::ReadType() const
```

AST · строки 46–50

```
48 Объявляет — FBlob Blob = Read();
49 Возвращает Blob.Type
```

<a id="sym-948390"></a>

## FBlobHandleData::ReadImports

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 52 · function

```
void FBlobHandleData::ReadImports(TArray<FBlobHandle> & OutImports) const
```

AST · строки 52–56

```
54 Объявляет — FBlob Blob = Read();
55 Записывает в OutImports значение Blob.References
```

<a id="sym-948391"></a>

## FBlobHandleData::ReadBody

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 58 · function

```
FSharedBufferView FBlobHandleData::ReadBody() const
```

AST · строки 58–62

```
60 Объявляет — FBlob Blob = Read();
61 Возвращает MoveTemp(Blob.Data)
```

<a id="sym-948392"></a>

## FBlobHandleData::ReadBody

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 64 · function

```
FSharedBufferView FBlobHandleData::ReadBody(size_t Offset,TOptional<size_t> Length) const
```

AST · строки 64–75

```
66 Объявляет — FBlob Blob = Read();
67 Если (Length.IsSet())
69   Возвращает Blob.Data.Slice(Offset, *Length)
71 Иначе
73   Возвращает MoveTemp(Blob.Data)
```

<a id="sym-948393"></a>

## TryAppendLocator

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 77 · function

```
bool TryAppendLocator(const FBlobHandleData & Handle,FUtf8String & OutPath)
```

AST · строки 77–97

```
79 Объявляет — FBlobHandle Outer = Handle.GetOuter();
80 Если (Outer)
82   Если (!TryAppendLocator(*Outer, OutPath))
84     Возвращает false
87   Если (!Outer->GetOuter())
89     Обновляет OutPath операцией += с '#'
91   Иначе
93     Обновляет OutPath операцией += с '&'
96 Возвращает Handle.TryAppendIdentifier(OutPath)
```

<a id="sym-948394"></a>

## FBlobHandleData::GetLocator

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 99 · function

```
FBlobLocator FBlobHandleData::GetLocator() const
```

AST · строки 99–104

```
101 Объявляет — FUtf8String Path;
102 Вызывает verify(TryAppendLocator(*this, Path))
103 Возвращает FBlobLocator(MoveTemp(Path))
```

<a id="sym-948395"></a>

## FBlobHandleData::GetFragmentHandle

Source/Developer/Horde/Private/Storage/BlobHandle.cpp, строка 106 · function

```
FBlobHandle FBlobHandleData::GetFragmentHandle(const FUtf8StringView & Fragment) const
```

Передаёт управление FHordePlatform::NotSupported с аргументами "This handle type does not support nested blobs". Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает FHordePlatform::NotSupported("This handle type does not support nested blobs")
```

<a id="sym-948396"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 6 · function

```
FBlobLocator::FBlobLocator()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-948397"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 10 · function

```
FBlobLocator::FBlobLocator(FUtf8String InPath)
```

AST · строки 10–13

```
11 Инициализирует — : Path(MoveTemp(InPath))
12 Пустое тело функции.
```

<a id="sym-948398"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 15 · function

```
FBlobLocator::FBlobLocator(const FBlobLocator & InBaseLocator,const FUtf8StringView & InFragment)
```

AST · строки 15–28

```
17 Если (InFragment.Len() == 0)
19   Записывает в Path значение InBaseLocator.Path
21 Иначе
23   Вызывает Path.Reserve(InBaseLocator.Path.Len() + 1 + InFragment.Len())
24   Обновляет Path операцией += с InBaseLocator.Path
25   Обновляет Path операцией += с '#'
26   Обновляет Path операцией += с InFragment
```

<a id="sym-948399"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 30 · function

```
FBlobLocator::FBlobLocator(const FUtf8StringView & InPath)
```

AST · строки 30–33

```
31 Инициализирует — : Path(InPath)
32 Пустое тело функции.
```

<a id="sym-948400"></a>

## FBlobLocator::IsValid

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 35 · function

```
bool FBlobLocator::IsValid() const
```

AST · строки 35–38

```
37 Возвращает !Path.IsEmpty()
```

<a id="sym-948401"></a>

## FBlobLocator::GetPath

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 40 · function

```
const FUtf8String & FBlobLocator::GetPath() const
```

Границы Ctags · строки 40–43

```
42 Возвращает Path
```

<a id="sym-948402"></a>

## FBlobLocator::GetBaseLocator

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 45 · function

```
FBlobLocator FBlobLocator::GetBaseLocator() const
```

AST · строки 45–56

```
47 Объявляет — int32 HashIdx;
48 Если (Path.FindChar((UTF8CHAR)'#', HashIdx))
50   Возвращает FBlobLocator(Path.Mid(0, HashIdx))
52 Иначе
54   Возвращает *this
```

<a id="sym-948403"></a>

## FBlobLocator::GetFragment

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 58 · function

```
FUtf8StringView FBlobLocator::GetFragment() const
```

AST · строки 58–69

```
60 Объявляет — int32 HashIdx;
61 Если (Path.FindChar((UTF8CHAR)'#', HashIdx))
63   Возвращает FUtf8StringView(*Path + HashIdx + 1)
65 Иначе
67   Возвращает FUtf8StringView()
```

<a id="sym-948404"></a>

## FBlobLocator::CanUnwrap

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 71 · function

```
bool FBlobLocator::CanUnwrap() const
```

AST · строки 71–75

```
73 Объявляет — int32 HashIdx;
74 Возвращает Path.FindChar((UTF8CHAR)'#', HashIdx)
```

<a id="sym-948405"></a>

## FBlobLocator::TryUnwrap

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 77 · function

```
bool FBlobLocator::TryUnwrap(FBlobLocator & OutLocator,FUtf8StringView & OutFragment) const
```

AST · строки 77–87

```
79 Объявляет — int32 HashIdx;
80 Если (Path.FindChar((UTF8CHAR)'#', HashIdx))
82   Записывает в OutLocator значение FBlobLocator(Path.Mid(0, HashIdx))
83   Записывает в OutFragment значение FUtf8StringView(*Path + HashIdx + 1)
84   Возвращает true
86 Возвращает false
```

<a id="sym-948406"></a>

## FBlobLocator::operator ==

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 89 · function

```
bool FBlobLocator::operator ==(const FBlobLocator & Other) const
```

Возвращает результат Path.Equals с аргументами Other.Path, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Path.Equals(Other.Path, ESearchCase::CaseSensitive)
```

<a id="sym-948407"></a>

## FBlobLocator::operator !=

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 94 · function

```
bool FBlobLocator::operator !=(const FBlobLocator & Other) const
```

AST · строки 94–97

```
96 Возвращает !(*this == Other)
```

<a id="sym-948408"></a>

## GetTypeHash

Source/Developer/Horde/Private/Storage/BlobLocator.cpp, строка 99 · function

```
uint32 GetTypeHash(const FBlobLocator & Locator)
```

Возвращает результат GetTypeHash с аргументами Locator.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает GetTypeHash(Locator.Path)
```

<a id="sym-948409"></a>

## FBlobReader::FBlobReader

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 10 · function

```
FBlobReader::FBlobReader(const FBlob & InBlob)
```

AST · строки 10–13

```
11 Инициализирует — : FBlobReader(InBlob.Type.Version, InBlob.Data.GetView(), InBlob.References)
12 Пустое тело функции.
```

<a id="sym-948410"></a>

## FBlobReader::FBlobReader

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 15 · function

```
FBlobReader::FBlobReader(int32 InVersion,const FMemoryView & InBuffer,const TArray<FBlobHandle> & InImports)
```

AST · строки 15–21

```
16 Инициализирует — : Version(InVersion) , Buffer(InBuffer) , Imports(InImports) , NextImportIdx(0)
20 Пустое тело функции.
```

<a id="sym-948411"></a>

## FBlobReader::GetVersion

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 23 · function

```
int32 FBlobReader::GetVersion() const
```

AST · строки 23–26

```
25 Возвращает Version
```

<a id="sym-948412"></a>

## FBlobReader::GetBuffer

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 28 · function

```
const unsigned char * FBlobReader::GetBuffer() const
```

AST · строки 28–31

```
30 Возвращает (const unsigned char*)GetView().GetData()
```

<a id="sym-948413"></a>

## FBlobReader::GetView

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 33 · function

```
FMemoryView FBlobReader::GetView() const
```

AST · строки 33–36

```
35 Возвращает Buffer
```

<a id="sym-948414"></a>

## FBlobReader::Advance

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 38 · function

```
void FBlobReader::Advance(size_t Size)
```

AST · строки 38–41

```
40 Записывает в Buffer значение Buffer.Mid(Size)
```

<a id="sym-948415"></a>

## FBlobReader::ReadImport

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 43 · function

```
FBlobHandle FBlobReader::ReadImport()
```

AST · строки 43–46

```
45 Возвращает Imports[NextImportIdx++]
```

<a id="sym-948416"></a>

## ReadBlobHandle

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 50 · function

```
FBlobHandle ReadBlobHandle(FBlobReader & Reader)
```

Возвращает результат Reader.ReadImport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Reader.ReadImport()
```

<a id="sym-948417"></a>

## ReadBlobHandleWithHash

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 55 · function

```
FBlobHandleWithHash ReadBlobHandleWithHash(FBlobReader & Reader)
```

AST · строки 55–59

```
57 Объявляет — FBlobHandle Handle = Reader.ReadImport();
58 Возвращает FBlobHandleWithHash(MoveTemp(Handle), ReadIoHash(Reader))
```

<a id="sym-948418"></a>

## ReadInt32

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 61 · function

```
int ReadInt32(FBlobReader & Reader)
```

AST · строки 61–66

```
63 Объявляет — int Value = *(const int*)Reader.GetBuffer();
64 Вызывает Reader.Advance(sizeof(int))
65 Возвращает Value
```

<a id="sym-948419"></a>

## ReadIoHash

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 68 · function

```
FIoHash ReadIoHash(FBlobReader & Reader)
```

AST · строки 68–74

```
70 Объявляет — FIoHash Hash;
71 Вызывает memcpy(&Hash, Reader.GetBuffer(), sizeof(FIoHash))
72 Вызывает Reader.Advance(sizeof(FIoHash))
73 Возвращает Hash
```

<a id="sym-948420"></a>

## ReadFixedLengthBytes

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 76 · function

```
FMemoryView ReadFixedLengthBytes(FBlobReader & Reader,size_t Length)
```

AST · строки 76–81

```
78 Объявляет — FMemoryView View = Reader.GetView();
79 Вызывает Reader.Advance(Length)
80 Возвращает View.Left(Length)
```

<a id="sym-948421"></a>

## ReadUnsignedVarInt

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 83 · function

```
size_t ReadUnsignedVarInt(FBlobReader & Reader)
```

AST · строки 83–99

```
86 Объявляет — const unsigned char* Data = Reader.GetBuffer();
87 Объявляет — size_t NumBytes = FHordePlatform::CountLeadingZeros((unsigned char)(~*Data)) - 23;
90 Объявляет — size_t value = (size_t)(Data[0] & (0xff >> NumBytes));
91 Цикл — for (int i = 1; i < NumBytes; i++)
93   Обновляет value операцией <<= с 8
94   Обновляет value операцией |= с Data[i]
97 Вызывает Reader.Advance(NumBytes)
98 Возвращает value
```

<a id="sym-948422"></a>

## ReadString

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 101 · function

```
FUtf8String ReadString(FBlobReader & Reader)
```

AST · строки 101–105

```
103 Объявляет — FMemoryView String = ReadStringSpan(Reader);
104 Возвращает FUtf8String::ConstructFromPtrSize((const UTF8CHAR*)String.GetData(), String.GetSize())
```

<a id="sym-948423"></a>

## ReadStringSpan

Source/Developer/Horde/Private/Storage/BlobReader.cpp, строка 107 · function

```
FMemoryView ReadStringSpan(FBlobReader & Reader)
```

AST · строки 107–111

```
109 Объявляет — size_t Length = ReadUnsignedVarInt(Reader);
110 Возвращает ReadFixedLengthBytes(Reader, Length)
```

<a id="sym-948424"></a>

## FBlobType::FBlobType

Source/Developer/Horde/Private/Storage/BlobType.cpp, строка 7 · function

```
FBlobType::FBlobType(const FGuid & InGuid,int InVersion)
```

AST · строки 7–10

```
8 Инициализирует — : Guid(InGuid) , Version(InVersion)
10 Пустое тело функции.
```

<a id="sym-948425"></a>

## FBlobType::operator ==

Source/Developer/Horde/Private/Storage/BlobType.cpp, строка 12 · function

```
bool FBlobType::operator ==(const FBlobType & Other) const
```

AST · строки 12–15

```
14 Возвращает Guid == Other.Guid && Version == Other.Version
```

<a id="sym-948426"></a>

## FBlobType::operator !=

Source/Developer/Horde/Private/Storage/BlobType.cpp, строка 17 · function

```
bool FBlobType::operator !=(const FBlobType & Other) const
```

AST · строки 17–20

```
19 Возвращает !operator==(Other)
```

<a id="sym-948427"></a>

## FBlobWriter::~FBlobWriter

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 8 · function

```
FBlobWriter::~FBlobWriter()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-948428"></a>

## FBlobWriter::AddRef

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 12 · function

```
void FBlobWriter::AddRef(const FRefName & RefName)
```

AST · строки 12–15

```
14 Вызывает AddRef(RefName, FRefOptions())
```

<a id="sym-948429"></a>

## FBlobWriter::GetOutputBuffer

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 17 · function

```
void * FBlobWriter::GetOutputBuffer(size_t Size)
```

AST · строки 17–20

```
19 Возвращает GetOutputBufferAsSpan(0, Size).GetData()
```

<a id="sym-948430"></a>

## WriteBlobHandle

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 24 · function

```
void WriteBlobHandle(FBlobWriter & Writer,FBlobHandle Handle)
```

AST · строки 24–27

```
26 Вызывает Writer.AddImport(MoveTemp(Handle))
```

<a id="sym-948431"></a>

## WriteBlobHandleWithHash

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 29 · function

```
void WriteBlobHandleWithHash(FBlobWriter & Writer,FBlobHandleWithHash Target)
```

AST · строки 29–33

```
31 Вызывает Writer.AddImport(MoveTemp(Target.Handle))
32 Вызывает WriteIoHash(Writer, Target.Hash)
```

<a id="sym-948432"></a>

## WriteIoHash

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 35 · function

```
void WriteIoHash(FBlobWriter & Writer,const FIoHash & Hash)
```

AST · строки 35–38

```
37 Вызывает WriteFixedLengthBytes(Writer, &Hash, sizeof(Hash))
```

<a id="sym-948433"></a>

## WriteFixedLengthBytes

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 40 · function

```
void WriteFixedLengthBytes(FBlobWriter & Writer,const void * Data,size_t Length)
```

AST · строки 40–45

```
42 Объявляет — void* Target = Writer.GetOutputBuffer(Length);
43 Вызывает memcpy(Target, Data, Length)
44 Вызывает Writer.Advance(Length)
```

<a id="sym-948434"></a>

## WriteFixedLengthBytes

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 47 · function

```
void WriteFixedLengthBytes(FBlobWriter & Writer,const FMemoryView & View)
```

AST · строки 47–50

```
49 Вызывает WriteFixedLengthBytes(Writer, View.GetData(), View.GetSize())
```

<a id="sym-948435"></a>

## MeasureUnsignedVarInt

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 52 · function

```
size_t MeasureUnsignedVarInt(size_t Value)
```

AST · строки 52–64

```
54 Вызывает check(Value == (unsigned int)Value)
56 Если (Value == 0)
58   Возвращает 1
60 Иначе
62   Возвращает (FHordePlatform::FloorLog2((unsigned int)Value) / 7) + 1
```

<a id="sym-948436"></a>

## WriteUnsignedVarInt

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 66 · function

```
size_t WriteUnsignedVarInt(void * Buffer,size_t Value)
```

AST · строки 66–71

```
68 Объявляет — size_t ByteCount = MeasureUnsignedVarInt(Value);
69 Вызывает WriteUnsignedVarIntWithKnownLength(Buffer, Value, ByteCount)
70 Возвращает ByteCount
```

<a id="sym-948437"></a>

## WriteUnsignedVarInt

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 73 · function

```
void WriteUnsignedVarInt(FBlobWriter & Writer,size_t Value)
```

AST · строки 73–78

```
75 Объявляет — size_t ByteCount = MeasureUnsignedVarInt(Value);
76 Вызывает WriteUnsignedVarIntWithKnownLength(Writer.GetOutputBuffer(ByteCount), Value, ByteCount)
77 Вызывает Writer.Advance(ByteCount)
```

<a id="sym-948438"></a>

## WriteUnsignedVarIntWithKnownLength

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 80 · function

```
void WriteUnsignedVarIntWithKnownLength(void * Buffer,size_t Value,size_t NumBytes)
```

AST · строки 80–89

```
82 Объявляет — uint8* ByteBuffer = (uint8*)Buffer;
83 Цикл — for (size_t Idx = 1; Idx < NumBytes; Idx++)
85   Записывает в ByteBuffer[NumBytes - Idx] значение (unsigned)Value
86   Обновляет Value операцией >>= с 8
88 Записывает в ByteBuffer[0] значение (unsigned char)((0xff << (9 - (int)NumBytes)) | (unsigned char)Value)
```

<a id="sym-948439"></a>

## MeasureString

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 91 · function

```
size_t MeasureString(const char * Text)
```

AST · строки 91–94

```
93 Возвращает MeasureString(FUtf8StringView((const UTF8CHAR*)Text))
```

<a id="sym-948440"></a>

## MeasureString

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 96 · function

```
size_t MeasureString(const FUtf8StringView & Text)
```

AST · строки 96–99

```
98 Возвращает MeasureUnsignedVarInt(Text.Len()) + Text.Len()
```

<a id="sym-948441"></a>

## WriteString

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 101 · function

```
void WriteString(FBlobWriter & Writer,const char * Text)
```

AST · строки 101–104

```
103 Вызывает WriteString(Writer, FUtf8StringView(Text))
```

<a id="sym-948442"></a>

## WriteString

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 106 · function

```
void WriteString(FBlobWriter & Writer,const FUtf8StringView & Text)
```

AST · строки 106–110

```
108 Вызывает WriteUnsignedVarInt(Writer, Text.Len())
109 Вызывает WriteFixedLengthBytes(Writer, Text.GetData(), Text.Len())
```

<a id="sym-948443"></a>

## WriteString

Source/Developer/Horde/Private/Storage/BlobWriter.cpp, строка 112 · function

```
void WriteString(FBlobWriter & Writer,const FUtf8String & Text)
```

AST · строки 112–115

```
114 Вызывает WriteString(Writer, FUtf8StringView(Text))
```

<a id="sym-948444"></a>

## FBundleSignature::FBundleSignature

Source/Developer/Horde/Private/Storage/Bundles/Bundle.cpp, строка 7 · function

```
FBundleSignature::FBundleSignature(EBundleVersion InVersion,size_t InLength)
```

AST · строки 7–11

```
8 Инициализирует — : Version(InVersion) , Length(InLength)
10 Пустое тело функции.
```

<a id="sym-948445"></a>

## FBundleSignature::Read

Source/Developer/Horde/Private/Storage/Bundles/Bundle.cpp, строка 13 · function

```
FBundleSignature FBundleSignature::Read(const void * InData)
```

AST · строки 13–33

```
15 Объявляет — const unsigned char* Data = (const unsigned char*)InData;
16 Если (Data[0] == 'U' && Data[1] == 'E' && Data[2] == 'B' && Data[3] == 'N')
18   Объявляет — EBundleVersion Version = EBundleVersion::Initial;
19   Объявляет — size_t Length = (Data[4] << 24) | (Data[5] << 16) | (Data[6] << 8) | Data[7];
20   Возвращает FBundleSignature(Version, Length)
22 Иначе
22   Если (Data[0] == 'U' && Data[1] == 'B' && Data[2] == 'N')
24     Объявляет — EBundleVersion Version = (EBundleVersion)Data[3];
25     Объявляет — size_t Length = *(const int*)(Data + 4);
26     Возвращает FBundleSignature(Version, Length)
28   Иначе
30     Вызывает check(false)
31     Возвращает FBundleSignature((EBundleVersion)0, 0)
```

<a id="sym-948446"></a>

## FBundleSignature::Write

Source/Developer/Horde/Private/Storage/Bundles/Bundle.cpp, строка 35 · function

```
void FBundleSignature::Write(void * InData)
```

AST · строки 35–59

```
37 Объявляет — unsigned char* Data = (unsigned char*)InData;
38 Если (Version == EBundleVersion::Initial)
40   Записывает в Data[0] значение 'U'
41   Записывает в Data[1] значение 'E'
42   Записывает в Data[2] значение 'B'
43   Записывает в Data[3] значение 'N'
45   Записывает в Data[4] значение (unsigned char)(Length >> 24)
46   Записывает в Data[5] значение (unsigned char)(Length >> 16)
47   Записывает в Data[6] значение (unsigned char)(Length >> 8)
48   Записывает в Data[7] значение (unsigned char)(Length)
50 Иначе
52   Записывает в Data[0] значение 'U'
53   Записывает в Data[1] значение 'B'
54   Записывает в Data[2] значение 'N'
55   Записывает в Data[3] значение (unsigned char)Version
57   Записывает в *(int*)(Data + 4) значение (int)Length
```

<a id="sym-948447"></a>

## FBundleCompression::GetMaxSize

Source/Developer/Horde/Private/Storage/Bundles/BundleCompression.cpp, строка 7 · function

```
size_t FBundleCompression::GetMaxSize(EBundleCompressionFormat Format,const FMemoryView & Input)
```

AST · строки 7–22

```
9 Выбор ветви — switch (Format)
11   Ветка EBundleCompressionFormat::None
12     Возвращает Input.GetSize()
13   Ветка EBundleCompressionFormat::LZ4
14     Возвращает FCompression::CompressMemoryBound(NAME_LZ4, Input.GetSize())
15   Ветка EBundleCompressionFormat::Gzip
16     Возвращает FCompression::CompressMemoryBound(NAME_Gzip, Input.GetSize())
17   Ветка EBundleCompressionFormat::Oodle
18     Возвращает FCompression::CompressMemoryBound(NAME_Oodle, Input.GetSize())
19   Ветка default
20     Вызывает FHordePlatform::NotSupported("The specified compression format is not currently supported")
```

<a id="sym-948448"></a>

## FBundleCompression::Compress

Source/Developer/Horde/Private/Storage/Bundles/BundleCompression.cpp, строка 24 · function

```
size_t FBundleCompression::Compress(EBundleCompressionFormat Format,const FMemoryView & Input,const FMutableMemoryView & Output)
```

AST · строки 24–45

```
26 Объявляет — int32 CompressedSize = Output.GetSize();
27 Выбор ветви — switch (Format)
29   Ветка EBundleCompressionFormat::None
30     Вызывает check(Output.GetSize() == Input.GetSize())
31     Вызывает memcpy(Output.GetData(), Input.GetData(), Input.GetSize())
32     Возвращает Input.GetSize()
33   Ветка EBundleCompressionFormat::LZ4
34     Вызывает verify(FCompression::CompressMemory(NAME_LZ4, Output.GetData(), CompressedSize, Input.GetData(), Input.GetSize()))
35     Возвращает CompressedSize
36   Ветка EBundleCompressionFormat::Gzip
37     Вызывает verify(FCompression::CompressMemory(NAME_Gzip, Output.GetData(), CompressedSize, Input.GetData(), Input.GetSize()))
38     Возвращает CompressedSize
39   Ветка EBundleCompressionFormat::Oodle
40     Вызывает verify(FCompression::CompressMemory(NAME_Oodle, Output.GetData(), CompressedSize, Input.GetData(), Input.GetSize()))
41     Возвращает CompressedSize
42   Ветка default
43     Вызывает FHordePlatform::NotSupported("The specified compression format is not currently supported")
```

<a id="sym-948449"></a>

## FBundleCompression::Decompress

Source/Developer/Horde/Private/Storage/Bundles/BundleCompression.cpp, строка 47 · function

```
void FBundleCompression::Decompress(EBundleCompressionFormat Format,const FMemoryView & Input,const FMutableMemoryView & Output)
```

AST · строки 47–66

```
49 Выбор ветви — switch (Format)
51   Ветка EBundleCompressionFormat::None
52     Вызывает memcpy(Output.GetData(), Input.GetData(), Input.GetSize())
53     Выходит из ближайшего цикла или switch — break;
54   Ветка EBundleCompressionFormat::LZ4
55     Вызывает verify(FCompression::UncompressMemory(NAME_LZ4, Output.GetData(), Output.GetSize(), Input.GetData(), Input.GetSize()))
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EBundleCompressionFormat::Gzip
58     Вызывает verify(FCompression::UncompressMemory(NAME_Gzip, Output.GetData(), Output.GetSize(), Input.GetData(), Input.GetSize()))
59     Выходит из ближайшего цикла или switch — break;
60   Ветка EBundleCompressionFormat::Oodle
61     Вызывает verify(FCompression::UncompressMemory(NAME_Oodle, Output.GetData(), Output.GetSize(), Input.GetData(), Input.GetSize()))
62     Выходит из ближайшего цикла или switch — break;
63   Ветка default
64     Вызывает FHordePlatform::NotSupported("The specified compression format is not currently supported")
```

<a id="sym-948450"></a>

## FBundleOptions::FBundleOptions

Source/Developer/Horde/Private/Storage/Bundles/BundleOptions.cpp, строка 7 · function

```
FBundleOptions::FBundleOptions()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-948451"></a>

## FBundleWriter::FPendingExportHandleData::FPendingExportHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 19 · prototype

```
FBundleWriter::FPendingExportHandleData::FPendingExportHandleData(TBlobHandle<FPendingPacketHandleData> InPacket,int32 InExportIdx)
```

[Разбор связанной реализации](symbols-0949.md#sym-948476)

<a id="sym-948452"></a>

## FBundleWriter::FPendingExportHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 22 · prototype

```
bool FBundleWriter::FPendingExportHandleData::Equals(const FBlobHandleData & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948477)

Комментарий исходника

```
Overridden from FBlobHandleData
```

<a id="sym-948453"></a>

## FBundleWriter::FPendingExportHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 23 · prototype

```
uint32 FBundleWriter::FPendingExportHandleData::GetHashCode() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948478)

<a id="sym-948454"></a>

## FBundleWriter::FPendingExportHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 24 · prototype

```
FBlobHandle FBundleWriter::FPendingExportHandleData::GetOuter() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948479)

<a id="sym-948455"></a>

## FBundleWriter::FPendingExportHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 25 · prototype

```
const char * FBundleWriter::FPendingExportHandleData::GetType() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948480)

<a id="sym-948456"></a>

## FBundleWriter::FPendingExportHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 26 · prototype

```
FBlob FBundleWriter::FPendingExportHandleData::Read() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948481)

<a id="sym-948457"></a>

## FBundleWriter::FPendingExportHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 27 · prototype

```
bool FBundleWriter::FPendingExportHandleData::TryAppendIdentifier(FUtf8String & OutIdentifier) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948482)

<a id="sym-948458"></a>

## FBundleWriter::FPendingPacketHandleData::FPendingPacketHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 42 · prototype

```
FBundleWriter::FPendingPacketHandleData::FPendingPacketHandleData(FBundleWriter & InBundleWriter,TBlobHandle<FPendingBundleHandleData> InBundle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948483)

<a id="sym-948459"></a>

## FBundleWriter::FPendingPacketHandleData::ReadExport

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 45 · prototype

```
FBlob FBundleWriter::FPendingPacketHandleData::ReadExport(int ExportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948490)

Комментарий исходника

```
Reads an export from the packet. The packet may or may not be flushed.
```

<a id="sym-948460"></a>

## FBundleWriter::FPendingPacketHandleData::MarkComplete

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 48 · prototype

```
void FBundleWriter::FPendingPacketHandleData::MarkComplete(TBlobHandle<FPacketHandleData> InFlushedHandle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948484)

Комментарий исходника

```
Marks the current packet as complete, and returns the packet writer for reuse on the next packet
```

<a id="sym-948461"></a>

## FBundleWriter::FPendingPacketHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 51 · prototype

```
bool FBundleWriter::FPendingPacketHandleData::Equals(const FBlobHandleData & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948485)

Комментарий исходника

```
Overridden from FBlobHandleData
```

<a id="sym-948462"></a>

## FBundleWriter::FPendingPacketHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 52 · prototype

```
uint32 FBundleWriter::FPendingPacketHandleData::GetHashCode() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948486)

<a id="sym-948463"></a>

## FBundleWriter::FPendingPacketHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 53 · prototype

```
FBlobHandle FBundleWriter::FPendingPacketHandleData::GetOuter() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948487)

<a id="sym-948464"></a>

## FBundleWriter::FPendingPacketHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 54 · prototype

```
const char * FBundleWriter::FPendingPacketHandleData::GetType() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948488)

<a id="sym-948465"></a>

## FBundleWriter::FPendingPacketHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 55 · prototype

```
FBlob FBundleWriter::FPendingPacketHandleData::Read() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948489)

<a id="sym-948466"></a>

## FBundleWriter::FPendingPacketHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 56 · prototype

```
bool FBundleWriter::FPendingPacketHandleData::TryAppendIdentifier(FUtf8String & OutIdentifier) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948491)

<a id="sym-948467"></a>

## FBundleWriter::FPendingBundleHandleData::FPendingBundleHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 74 · prototype

```
FBundleWriter::FPendingBundleHandleData::FPendingBundleHandleData(FBundleWriter & InBundleWriter)
```

[Разбор связанной реализации](symbols-0949.md#sym-948492)

<a id="sym-948468"></a>

## FBundleWriter::FPendingBundleHandleData::MarkComplete

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 75 · prototype

```
void FBundleWriter::FPendingBundleHandleData::MarkComplete(FBlobHandle InFlushedHandle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948493)

<a id="sym-948469"></a>

## FBundleWriter::FPendingBundleHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 78 · prototype

```
bool FBundleWriter::FPendingBundleHandleData::Equals(const FBlobHandleData & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948494)

Комментарий исходника

```
Overridden from FBlobHandleData
```

<a id="sym-948470"></a>

## FBundleWriter::FPendingBundleHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 79 · prototype

```
uint32 FBundleWriter::FPendingBundleHandleData::GetHashCode() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948495)

<a id="sym-948471"></a>

## FBundleWriter::FPendingBundleHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 80 · prototype

```
FBlobHandle FBundleWriter::FPendingBundleHandleData::GetOuter() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948496)

<a id="sym-948472"></a>

## FBundleWriter::FPendingBundleHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 81 · prototype

```
const char * FBundleWriter::FPendingBundleHandleData::GetType() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948497)

<a id="sym-948473"></a>

## FBundleWriter::FPendingBundleHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 82 · prototype

```
FBlob FBundleWriter::FPendingBundleHandleData::Read() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948498)

<a id="sym-948474"></a>

## FBundleWriter::FPendingBundleHandleData::ReadBody

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 83 · prototype

```
FSharedBufferView FBundleWriter::FPendingBundleHandleData::ReadBody(size_t Offset,TOptional<size_t> Length=TOptional<size_t> ()) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948499)

<a id="sym-948475"></a>

## FBundleWriter::FPendingBundleHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 84 · prototype

```
bool FBundleWriter::FPendingBundleHandleData::TryAppendIdentifier(FUtf8String & OutIdentifier) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948500)

<a id="sym-948476"></a>

## FBundleWriter::FPendingExportHandleData::FPendingExportHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 99 · function

```
FBundleWriter::FPendingExportHandleData::FPendingExportHandleData(TBlobHandle<FPendingPacketHandleData> InPacket,int32 InExportIdx)
```

Границы Ctags · строки 99–103

```
102 Пустое тело функции.
```

<a id="sym-948477"></a>

## FBundleWriter::FPendingExportHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 105 · function

```
bool FBundleWriter::FPendingExportHandleData::Equals(const FBlobHandleData & Other) const
```

Границы Ctags · строки 105–108

```
107 Возвращает this == &Other
```

<a id="sym-948478"></a>

## FBundleWriter::FPendingExportHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 110 · function

```
uint32 FBundleWriter::FPendingExportHandleData::GetHashCode() const
```

Границы Ctags · строки 110–113

```
112 Возвращает (uint32)(size_t)this
```

<a id="sym-948479"></a>

## FBundleWriter::FPendingExportHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 115 · function

```
FBlobHandle FBundleWriter::FPendingExportHandleData::GetOuter() const
```

Границы Ctags · строки 115–118

```
117 Возвращает Packet
```

<a id="sym-948480"></a>

## FBundleWriter::FPendingExportHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 120 · function

```
const char * FBundleWriter::FPendingExportHandleData::GetType() const
```

Границы Ctags · строки 120–123

```
122 Возвращает HandleType
```

<a id="sym-948481"></a>

## FBundleWriter::FPendingExportHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 125 · function

```
FBlob FBundleWriter::FPendingExportHandleData::Read() const
```

Возвращает результат Packet->ReadExport с аргументами ExportIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–128

```
127 Возвращает Packet->ReadExport(ExportIdx)
```

<a id="sym-948482"></a>

## FBundleWriter::FPendingExportHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 130 · function

```
bool FBundleWriter::FPendingExportHandleData::TryAppendIdentifier(FUtf8String & OutIdentifier) const
```

Границы Ctags · строки 130–134

```
132 Вызывает FExportHandleData::AppendIdentifier(OutIdentifier, ExportIdx)
133 Возвращает true
```

<a id="sym-948483"></a>

## FBundleWriter::FPendingPacketHandleData::FPendingPacketHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 145 · function

```
FBundleWriter::FPendingPacketHandleData::FPendingPacketHandleData(FBundleWriter & InBundleWriter,TBlobHandle<FPendingBundleHandleData> InBundleHandle)
```

Границы Ctags · строки 145–149

```
148 Пустое тело функции.
```

<a id="sym-948484"></a>

## FBundleWriter::FPendingPacketHandleData::MarkComplete

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 151 · function

```
void FBundleWriter::FPendingPacketHandleData::MarkComplete(TBlobHandle<FPacketHandleData> InFlushedHandle)
```

Границы Ctags · строки 151–156

```
153 Вызывает check(!FlushedHandle)
154 Записывает в BundleWriter значение nullptr
155 Записывает в FlushedHandle значение MoveTemp(InFlushedHandle)
```

<a id="sym-948485"></a>

## FBundleWriter::FPendingPacketHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 158 · function

```
bool FBundleWriter::FPendingPacketHandleData::Equals(const FBlobHandleData & Other) const
```

Границы Ctags · строки 158–161

```
160 Возвращает this == &Other
```

<a id="sym-948486"></a>

## FBundleWriter::FPendingPacketHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 163 · function

```
uint32 FBundleWriter::FPendingPacketHandleData::GetHashCode() const
```

Границы Ctags · строки 163–166

```
165 Возвращает (uint32)(size_t)this
```

<a id="sym-948487"></a>

## FBundleWriter::FPendingPacketHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 168 · function

```
FBlobHandle FBundleWriter::FPendingPacketHandleData::GetOuter() const
```

Границы Ctags · строки 168–171

```
170 Возвращает FlushedHandle.IsValid() ? (FBlobHandle)FlushedHandle->GetOuter() : (FBlobHandle)BundleHandle
```

<a id="sym-948488"></a>

## FBundleWriter::FPendingPacketHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 173 · function

```
const char * FBundleWriter::FPendingPacketHandleData::GetType() const
```

Границы Ctags · строки 173–176

```
175 Возвращает HandleType
```

<a id="sym-948489"></a>

## FBundleWriter::FPendingPacketHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 178 · function

```
FBlob FBundleWriter::FPendingPacketHandleData::Read() const
```

Границы Ctags · строки 178–185

```
181 Объявляет — FScopeLock Lock(&BundleHandle->CriticalSection);
182 Вызывает check(FlushedHandle)
184 Возвращает FlushedHandle->Read()
```

<a id="sym-948490"></a>

## FBundleWriter::FPendingPacketHandleData::ReadExport

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 187 · function

```
FBlob FBundleWriter::FPendingPacketHandleData::ReadExport(int ExportIdx) const
```

Границы Ctags · строки 187–199

```
190 Объявляет — FScopeLock Lock(&BundleHandle->CriticalSection);
191 Если (!FlushedHandle)
194   Вызывает check(BundleWriter->CurrentPacketHandle.Get() == this)
195   Возвращает BundleWriter->PacketWriter->GetExport(ExportIdx)
198 Возвращает FlushedHandle->ReadExport(ExportIdx)
```

<a id="sym-948491"></a>

## FBundleWriter::FPendingPacketHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 201 · function

```
bool FBundleWriter::FPendingPacketHandleData::TryAppendIdentifier(FUtf8String & OutIdentifier) const
```

Границы Ctags · строки 201–211

```
203 Если (FlushedHandle)
205   Возвращает FlushedHandle->TryAppendIdentifier(OutIdentifier)
207 Иначе
209   Возвращает false
```

<a id="sym-948492"></a>

## FBundleWriter::FPendingBundleHandleData::FPendingBundleHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 221 · function

```
FBundleWriter::FPendingBundleHandleData::FPendingBundleHandleData(FBundleWriter & InBundleWriter)
```

Границы Ctags · строки 221–224

```
223 Пустое тело функции.
```

<a id="sym-948493"></a>

## FBundleWriter::FPendingBundleHandleData::MarkComplete

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 226 · function

```
void FBundleWriter::FPendingBundleHandleData::MarkComplete(FBlobHandle InFlushedHandle)
```

Границы Ctags · строки 226–232

```
228 Объявляет — FScopeLock Lock(&CriticalSection);
229 Вызывает check(!FlushedHandle)
230 Записывает в FlushedHandle значение InFlushedHandle
231 Записывает в BundleWriter значение nullptr
```

<a id="sym-948494"></a>

## FBundleWriter::FPendingBundleHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 234 · function

```
bool FBundleWriter::FPendingBundleHandleData::Equals(const FBlobHandleData & Other) const
```

Границы Ctags · строки 234–237

```
236 Возвращает this == &Other
```

<a id="sym-948495"></a>

## FBundleWriter::FPendingBundleHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 239 · function

```
uint32 FBundleWriter::FPendingBundleHandleData::GetHashCode() const
```

Границы Ctags · строки 239–242

```
241 Возвращает (uint32)(size_t)this
```

<a id="sym-948496"></a>

## FBundleWriter::FPendingBundleHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 244 · function

```
FBlobHandle FBundleWriter::FPendingBundleHandleData::GetOuter() const
```

Возвращает результат FBlobHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–247

```
246 Возвращает FBlobHandle()
```

<a id="sym-948497"></a>

## FBundleWriter::FPendingBundleHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 249 · function

```
const char * FBundleWriter::FPendingBundleHandleData::GetType() const
```

Границы Ctags · строки 249–252

```
251 Возвращает HandleType
```

<a id="sym-948498"></a>

## FBundleWriter::FPendingBundleHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 254 · function

```
FBlob FBundleWriter::FPendingBundleHandleData::Read() const
```

Возвращает результат FlushedHandle->Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 254–257

```
256 Возвращает FlushedHandle->Read()
```

<a id="sym-948499"></a>

## FBundleWriter::FPendingBundleHandleData::ReadBody

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 259 · function

```
FSharedBufferView FBundleWriter::FPendingBundleHandleData::ReadBody(size_t Offset,TOptional<size_t> Length) const
```

Границы Ctags · строки 259–271

```
261 Если (!FlushedHandle)
263   Объявляет — FScopeLock Lock(&CriticalSection);
264   Если (!FlushedHandle)
266     Объявляет — size_t LengthValue = Length.IsSet() ? Length.GetValue() : BundleWriter->CompressedPacketWriter.GetLength() - Offset;
267     Возвращает BundleWriter->CompressedPacketWriter.Slice(Offset, LengthValue)
270 Возвращает FlushedHandle->ReadBody(Offset, Length)
```

<a id="sym-948500"></a>

## FBundleWriter::FPendingBundleHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 273 · function

```
bool FBundleWriter::FPendingBundleHandleData::TryAppendIdentifier(FUtf8String & OutIdentifier) const
```

Границы Ctags · строки 273–281

```
275 Если (FlushedHandle)
277   Вызывает FlushedHandle->TryAppendIdentifier(OutIdentifier)
278   Возвращает true
280 Возвращает false
```

<a id="sym-948501"></a>

## FBundleWriter::FBundleWriter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 292 · function

```
FBundleWriter::FBundleWriter(TSharedRef<FKeyValueStorageClient> InStorageClient,FUtf8String InBasePath,const FBundleOptions & InOptions)
```

AST · строки 292–299

```
293 Инициализирует — : StorageClient(MoveTemp(InStorageClient)) , BasePath(MoveTemp(InBasePath)) , Options(InOptions) , CurrentBundleHandle(MakeShared<FPendingBundleHandleData>(*this))
298 Вызывает StartPacket()
```

<a id="sym-948502"></a>

## FBundleWriter::~FBundleWriter

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 301 · function

```
FBundleWriter::~FBundleWriter()
```

AST · строки 301–303

```
302 Пустое тело функции.
```

<a id="sym-948503"></a>

## FBundleWriter::AddAlias

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 305 · function

```
void FBundleWriter::AddAlias(const FAliasInfo & Alias)
```

Передаёт управление FHordePlatform::NotImplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает FHordePlatform::NotImplemented()
```

<a id="sym-948504"></a>

## FBundleWriter::AddImport

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 310 · function

```
void FBundleWriter::AddImport(FBlobHandle Handle)
```

AST · строки 310–313

```
312 Вызывает PacketWriter->AddImport(MoveTemp(Handle))
```

<a id="sym-948505"></a>

## FBundleWriter::AddRef

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 315 · function

```
void FBundleWriter::AddRef(const FRefName & RefName,const FRefOptions & RefOptions)
```

Передаёт управление FHordePlatform::NotImplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает FHordePlatform::NotImplemented()
```

<a id="sym-948506"></a>

## FBundleWriter::CompleteBlob

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 320 · function

```
FBlobHandle FBundleWriter::CompleteBlob(const FBlobType & Type)
```

AST · строки 320–341

```
322 Вызывает check(PacketWriter)
323 Вызывает check(CurrentPacketHandle)
324 Вызывает check(CurrentBundleHandle)
326 Объявляет — int ExportIdx = PacketWriter->CompleteBlob(Type);
327 Объявляет — FBlobHandle ExportHandle(MakeShared<FPendingExportHandleData>(CurrentPacketHandle, ExportIdx));
334 Если (PacketWriter->GetLength() > FMath::Min(Options.MinCompressionPacketSize, Options.MaxBlobSize))
336   Вызывает FinishPacket()
337   Вызывает StartPacket()
340 Возвращает ExportHandle
```

<a id="sym-948507"></a>

## FBundleWriter::GetOutputBufferAsSpan

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 343 · function

```
FMutableMemoryView FBundleWriter::GetOutputBufferAsSpan(size_t UsedSize,size_t DesiredSize)
```

Возвращает результат PacketWriter->GetOutputBuffer с аргументами UsedSize, DesiredSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает PacketWriter->GetOutputBuffer(UsedSize, DesiredSize)
```

<a id="sym-948508"></a>

## FBundleWriter::Advance

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 348 · function

```
void FBundleWriter::Advance(size_t Size)
```

Передаёт управление PacketWriter->Advance с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает PacketWriter->Advance(Size)
```

<a id="sym-948509"></a>

## FBundleWriter::Flush

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 353 · function

```
void FBundleWriter::Flush()
```

AST · строки 353–390

```
356 Если (CurrentPacketHandle)
358   Вызывает FinishPacket()
360 Если (CompressedPacketWriter.GetLength() == 0)
362   Завершает вызов без значения
366 Объявляет — TArray<FMemoryView> View = CompressedPacketWriter.GetView();
367 Объявляет — FBlobHandle FlushedHandle = StorageClient->WriteBlob(BasePath, FBundle::BlobType, View, CurrentBundleImports);
371 Объявляет — FScopeLock Lock(&CurrentBundleHandle->CriticalSection);
372 Вызывает CurrentBundleHandle->MarkComplete(FlushedHandle)
373 Записывает в CurrentBundleHandle значение MakeShared<FPendingBundleHandleData>(*this)
377 Вызывает CompressedPacketWriter.Reset()
378 Вызывает CurrentBundleImports.Empty()
```

<a id="sym-948510"></a>

## FBundleWriter::Fork

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 392 · function

```
TUniquePtr<FBlobWriter> FBundleWriter::Fork()
```

AST · строки 392–395

```
394 Возвращает TUniquePtr<FBlobWriter>(new FBundleWriter(StorageClient, BasePath, Options))
```

<a id="sym-948511"></a>

## FBundleWriter::StartPacket

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 397 · function

```
void FBundleWriter::StartPacket()
```

AST · строки 397–405

```
399 Вызывает check(CurrentBundleHandle)
400 Вызывает check(!CurrentPacketHandle)
401 Вызывает check(!PacketWriter)
403 Записывает в CurrentPacketHandle значение MakeShared<FPendingPacketHandleData>(*this, CurrentBundleHandle)
404 Записывает в PacketWriter значение MakeUnique<FPacketWriter>(CurrentBundleHandle, CurrentPacketHandle)
```

<a id="sym-948512"></a>

## FBundleWriter::FinishPacket

Source/Developer/Horde/Private/Storage/Bundles/V2/BundleWriter.cpp, строка 407 · function

```
void FBundleWriter::FinishPacket()
```

AST · строки 407–440

```
409 Вызывает check(CurrentBundleHandle)
410 Вызывает check(CurrentPacketHandle)
411 Вызывает check(PacketWriter)
413 Если (PacketWriter->GetExportCount() > 0)
415   Объявляет — size_t PacketOffset = CompressedPacketWriter.GetLength();
416   Объявляет — FPacket Packet = PacketWriter->CompletePacket();
417   Вызывает Packet.Encode(Options.CompressionFormat, CompressedPacketWriter)
418   Объявляет — size_t PacketLength = CompressedPacketWriter.GetLength() - PacketOffset;
422   Объявляет — FScopeLock Lock(&CurrentBundleHandle->CriticalSection);
423   Объявляет — TBlobHandle<FPacketHandleData> FlushedPacketHandle = MakeShared<FPacketHandleData>(StorageClient, CurrentBundleHandle, PacketOffset, PacketLength);
424   Вызывает CurrentPacketHandle->MarkComplete(MoveTemp(FlushedPacketHandle))
428   Цикл — for (int ImportIdx = 0; ImportIdx < Packet.GetImportCount(); ImportIdx++)
430     Объявляет — FPacketImport Import = Packet.GetImport(ImportIdx);
431     Если (Import.GetBaseIdx() == FPacketImport::InvalidBaseIdx)
433       Вызывает CurrentBundleImports.Add(PacketWriter->GetImport(ImportIdx))
438 Вызывает PacketWriter.Reset()
439 Записывает в CurrentPacketHandle значение TBlobHandle<FPendingPacketHandleData>()
```

<a id="sym-948513"></a>

## FExportHandleData::FExportHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 9 · function

```
FExportHandleData::FExportHandleData(FPacketHandle InPacket,int32 InExportIdx)
```

AST · строки 9–13

```
10 Инициализирует — : Packet(MoveTemp(InPacket)) , ExportIdx(InExportIdx)
12 Пустое тело функции.
```

<a id="sym-948514"></a>

## FExportHandleData::FExportHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 15 · function

```
FExportHandleData::FExportHandleData(FPacketHandle InPacket,const FUtf8StringView & InFragment)
```

AST · строки 15–19

```
16 Инициализирует — : Packet(MoveTemp(InPacket))
18 Вызывает verify(TryParse(InFragment, ExportIdx))
```

<a id="sym-948515"></a>

## FExportHandleData::~FExportHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 21 · function

```
FExportHandleData::~FExportHandleData()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-948516"></a>

## FExportHandleData::AppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 25 · function

```
void FExportHandleData::AppendIdentifier(FUtf8String & OutBuffer,int32 ExportIdx)
```

Передаёт управление OutBuffer.Appendf с аргументами "exp=%d", ExportIdx. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает OutBuffer.Appendf("exp=%d", ExportIdx)
```

<a id="sym-948517"></a>

## FExportHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 30 · function

```
bool FExportHandleData::Equals(const FBlobHandleData & Other) const
```

AST · строки 30–39

```
32 Если (GetType() != Other.GetType())
34   Возвращает false
37 Объявляет — const FExportHandleData& OtherExport = (const FExportHandleData&)Other;
38 Возвращает Packet->Equals(*OtherExport.Packet) && ExportIdx == OtherExport.ExportIdx
```

<a id="sym-948518"></a>

## FExportHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 41 · function

```
uint32 FExportHandleData::GetHashCode() const
```

AST · строки 41–44

```
43 Возвращает (Packet->GetHashCode() * 257) + ExportIdx
```

<a id="sym-948519"></a>

## FExportHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 46 · function

```
FBlobHandle FExportHandleData::GetOuter() const
```

AST · строки 46–49

```
48 Возвращает Packet
```

<a id="sym-948520"></a>

## FExportHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 51 · function

```
const char * FExportHandleData::GetType() const
```

AST · строки 51–54

```
53 Возвращает Type
```

<a id="sym-948521"></a>

## FExportHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 56 · function

```
FBlob FExportHandleData::Read() const
```

Возвращает результат Packet->ReadExport с аргументами ExportIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает Packet->ReadExport(ExportIdx)
```

<a id="sym-948522"></a>

## FExportHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 61 · function

```
bool FExportHandleData::TryAppendIdentifier(FUtf8String & OutBuffer) const
```

AST · строки 61–65

```
63 Вызывает AppendIdentifier(OutBuffer, ExportIdx)
64 Возвращает true
```

<a id="sym-948523"></a>

## FExportHandleData::TryParse

Source/Developer/Horde/Private/Storage/Bundles/V2/ExportHandle.cpp, строка 67 · function

```
bool FExportHandleData::TryParse(const FUtf8StringView & Fragment,int32 & OutExportIdx)
```

AST · строки 67–91

```
69 Записывает в OutExportIdx значение 0
71 Если (!Fragment.StartsWith(FragmentPrefix, ESearchCase::CaseSensitive))
73   Возвращает false
76 Объявляет — const UTF8CHAR* Data = Fragment.GetData();
77 Цикл — for (size_t Idx = FragmentPrefix.Len(); Idx < Fragment.Len(); Idx++)
79   Объявляет — UTF8CHAR Char = Data[Idx];
80   Если (Char >= '0' && Char <= '9')
82     Записывает в OutExportIdx значение (OutExportIdx * 10) + (Char - '0')
84   Иначе
86     Возвращает false
90 Возвращает true
```

<a id="sym-948524"></a>

## FPacket::FPacket

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 12 · function

```
FPacket::FPacket(FSharedBufferView InBuffer)
```

AST · строки 12–15

```
13 Инициализирует — : Buffer(MoveTemp(InBuffer))
14 Пустое тело функции.
```

<a id="sym-948525"></a>

## FPacket::~FPacket

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 17 · function

```
FPacket::~FPacket()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-948526"></a>

## FPacket::GetBuffer

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 21 · function

```
FSharedBufferView FPacket::GetBuffer() const
```

AST · строки 21–24

```
23 Возвращает Buffer
```

<a id="sym-948527"></a>

## FPacket::GetLength

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 26 · function

```
size_t FPacket::GetLength() const
```

Возвращает результат Buffer.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Buffer.GetLength()
```

<a id="sym-948528"></a>

## FPacket::GetTypeCount

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 31 · function

```
size_t FPacket::GetTypeCount() const
```

AST · строки 31–36

```
33 Объявляет — const unsigned char* Data = Buffer.GetPointer();
34 Объявляет — int TypeTableOffset = *(const int*)(Data + 8);
35 Возвращает *(int*)(Data + TypeTableOffset)
```

<a id="sym-948529"></a>

## FPacket::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 38 · function

```
const FBlobType & FPacket::GetType(size_t TypeIdx) const
```

Границы Ctags · строки 38–48

```
40 Объявляет — const unsigned char* Data = Buffer.GetPointer();
41 Объявляет — int TypeTableOffset = *(const int*)(Data + 8);
43 Объявляет — int TypeCount = *(Data + TypeTableOffset);
44 Вызывает check(TypeIdx >= 0 && TypeIdx < TypeCount)
46 Объявляет — const FBlobType* Types = (const FBlobType*)(Data + TypeTableOffset + sizeof(int));
47 Возвращает Types[TypeIdx]
```

<a id="sym-948530"></a>

## FPacket::GetImportCount

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 50 · function

```
size_t FPacket::GetImportCount() const
```

AST · строки 50–55

```
52 Объявляет — const unsigned char* Data = Buffer.GetPointer();
53 Объявляет — int ImportTableOffset = *(const int*)(Data + 12);
54 Возвращает *(const int*)(Data + ImportTableOffset)
```

<a id="sym-948531"></a>

## FPacket::GetImport

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 57 · function

```
FPacketImport FPacket::GetImport(size_t ImportIdx) const
```

AST · строки 57–71

```
59 Объявляет — const unsigned char* Data = Buffer.GetPointer();
60 Объявляет — size_t ImportTableOffset = *(const int*)(Data + 12);
62 Объявляет — size_t ImportCount = *(const int*)(Data + ImportTableOffset);
63 Вызывает check(ImportIdx >= 0 && ImportIdx < ImportCount)
65 Объявляет — size_t ImportEntryOffset = ImportTableOffset + sizeof(int) + ImportIdx * sizeof(int);
67 Объявляет — size_t ImportOffset = *(const int*)(Data + ImportEntryOffset);
68 Объявляет — size_t ImportLength = *(const int*)(Data + ImportEntryOffset + 4) - ImportOffset;
70 Возвращает FPacketImport(Buffer.GetView().Mid(ImportOffset, ImportLength))
```

<a id="sym-948532"></a>

## FPacket::GetExportCount

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 73 · function

```
size_t FPacket::GetExportCount() const
```

AST · строки 73–78

```
75 Объявляет — const unsigned char* Data = Buffer.GetPointer();
76 Объявляет — size_t ExportTableOffset = *(const int*)(Data + 16);
77 Возвращает *(const int*)(Data + ExportTableOffset)
```

<a id="sym-948533"></a>

## FPacket::GetExport

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 80 · function

```
FPacketExport FPacket::GetExport(size_t ExportIdx) const
```

AST · строки 80–94

```
82 Объявляет — const unsigned char* Data = Buffer.GetPointer();
83 Объявляет — size_t ExportTableOffset = *(const int*)(Data + 16);
85 Объявляет — size_t ExportCount = *(const int*)(Data + ExportTableOffset);
86 Вызывает check(ExportIdx >= 0 && ExportIdx < ExportCount)
88 Объявляет — size_t ExportEntryOffset = ExportTableOffset + sizeof(int) + ExportIdx * sizeof(int);
90 Объявляет — size_t ExportOffset = *(const int*)(Data + ExportEntryOffset);
91 Объявляет — size_t ExportLength = *(const int*)(Data + ExportEntryOffset + 4) - ExportOffset;
93 Возвращает FPacketExport(Buffer.Slice(ExportOffset, ExportLength))
```

<a id="sym-948534"></a>

## FPacket::Encode

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 96 · function

```
void FPacket::Encode(EBundleCompressionFormat Format,FChunkedBufferWriter & Writer)
```

AST · строки 96–115

```
98 Объявляет — FMemoryView View = Buffer.GetView();
100 Объявляет — size_t HeaderLength = FBundleSignature::NumBytes + 5;
101 Объявляет — FMutableMemoryView Output = Writer.GetOutputBuffer(0, HeaderLength + FBundleCompression::GetMaxSize(Format, View));
103 Объявляет — unsigned char* OutputData = (unsigned char*)Output.GetData();
104 Объявляет — size_t EncodedLength = FBundleCompression::Compress(Format, View, Output.Mid(HeaderLength));
106 Вызывает FBundleSignature(EBundleVersion::LatestV2, HeaderLength + EncodedLength).Write(OutputData)
107 Обновляет OutputData операцией += с FBundleSignature::NumBytes
109 Записывает в *(int*)OutputData значение (int)GetLength()
110 Обновляет OutputData операцией += с sizeof(int)
112 Записывает в *OutputData значение (unsigned char)Format
114 Вызывает Writer.Advance(HeaderLength + EncodedLength)
```

<a id="sym-948535"></a>

## FPacket::Decode

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 117 · function

```
FPacket FPacket::Decode(const FMemoryView & View)
```

AST · строки 117–139

```
119 Объявляет — const unsigned char* Data = (const unsigned char*)View.GetData();
121 Объявляет — FBundleSignature Signature = FBundleSignature::Read(Data);
122 Обновляет Data операцией += с FBundleSignature::NumBytes
124 Если (Signature.Version <= EBundleVersion::LatestV1 || Signature.Version > EBundleVersion::LatestV2)
126   Вызывает FHordePlatform::NotSupported("Unsupported bundle version")
129 Объявляет — int DecodedLength = *(int*)Data;
130 Обновляет Data операцией += с 4
132 Объявляет — EBundleCompressionFormat Format = (EBundleCompressionFormat)*Data;
133 Операция — Data++
135 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(DecodedLength);
136 Вызывает FBundleCompression::Decompress(Format, View.Left(Signature.Length).Mid(FBundleSignature::NumBytes + 5), Buffer.GetView())
138 Возвращает FPacket(Buffer.MoveToShared())
```

<a id="sym-948536"></a>

## FPacketImport::FPacketImport

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 143 · function

```
FPacketImport::FPacketImport(const FMemoryView & InView)
```

AST · строки 143–150

```
145 Объявляет — uint32 ByteCount;
146 Записывает в BaseIdx значение (int64)ReadVarUInt(InView.GetData(), ByteCount) - Bias
148 Объявляет — FMemoryView FragmentData = InView.Mid(ByteCount);
149 Записывает в Fragment значение FUtf8StringView((const UTF8CHAR*)FragmentData.GetData(), FragmentData.GetSize())
```

<a id="sym-948537"></a>

## FPacketImport::FPacketImport

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 152 · function

```
FPacketImport::FPacketImport(int32 InBaseIdx,const FUtf8StringView & InFragment)
```

AST · строки 152–156

```
153 Инициализирует — : BaseIdx(InBaseIdx) , Fragment(InFragment)
155 Пустое тело функции.
```

<a id="sym-948538"></a>

## FPacketImport::GetBaseIdx

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 158 · function

```
int FPacketImport::GetBaseIdx() const
```

AST · строки 158–161

```
160 Возвращает BaseIdx
```

<a id="sym-948539"></a>

## FPacketImport::GetFragment

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 163 · function

```
FUtf8StringView FPacketImport::GetFragment() const
```

AST · строки 163–166

```
165 Возвращает Fragment
```

<a id="sym-948540"></a>

## FPacketExport::FPacketExport

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 170 · function

```
FPacketExport::FPacketExport(FSharedBufferView InBuffer)
```

AST · строки 170–182

```
171 Инициализирует — : Buffer(MoveTemp(InBuffer))
173 Объявляет — const char* Data = (const char*)Buffer.GetPointer();
175 Объявляет — uint32 Offset = sizeof(uint32) + *(const uint32*)Data;
176 Объявляет — uint32 ByteCount;
178 Записывает в TypeIdx значение (int32)ReadVarUInt(Data + Offset, ByteCount)
179 Обновляет Offset операцией += с ByteCount
181 Записывает в Imports значение InBuffer.GetView().Mid(Offset)
```

<a id="sym-948541"></a>

## FPacketExport::~FPacketExport

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 184 · function

```
FPacketExport::~FPacketExport()
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-948542"></a>

## FPacketExport::GetTypeIndex

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 188 · function

```
size_t FPacketExport::GetTypeIndex() const
```

AST · строки 188–191

```
190 Возвращает TypeIdx
```

<a id="sym-948543"></a>

## FPacketExport::GetImportIndices

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 193 · function

```
void FPacketExport::GetImportIndices(TArray<size_t> & OutIndices) const
```

AST · строки 193–208

```
195 Объявляет — uint32 ByteCount;
196 Объявляет — const char* Data = (const char*)Imports.GetData();
198 Объявляет — size_t NumImports = ReadVarUInt(Data, ByteCount);
199 Обновляет Data операцией += с ByteCount
200 Вызывает OutIndices.Reserve(OutIndices.Num() + NumImports)
202 Цикл — for (size_t Idx = 0; Idx < NumImports; Idx++)
204   Объявляет — size_t Index = ReadVarUInt(Data, ByteCount);
205   Обновляет Data операцией += с ByteCount
206   Вызывает OutIndices.Add(Index)
```

<a id="sym-948544"></a>

## FPacketExport::GetPayload

Source/Developer/Horde/Private/Storage/Bundles/V2/Packet.cpp, строка 210 · function

```
FSharedBufferView FPacketExport::GetPayload() const
```

AST · строки 210–214

```
212 Объявляет — int PayloadLength = *(int*)Buffer.GetPointer();
213 Возвращает Buffer.Slice(sizeof(int), PayloadLength)
```

<a id="sym-948545"></a>

## FPacketHandleData::FPacketHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 14 · function

```
FPacketHandleData::FPacketHandleData(TSharedRef<FStorageClient> InStorageClient,FBlobHandle InBundle,size_t InPacketOffset,size_t InPacketLength)
```

AST · строки 14–20

```
15 Инициализирует — : StorageClient(MoveTemp(InStorageClient)) , Bundle(MoveTemp(InBundle)) , PacketOffset(InPacketOffset) , PacketLength(InPacketLength)
19 Пустое тело функции.
```

<a id="sym-948546"></a>

## FPacketHandleData::FPacketHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 22 · function

```
FPacketHandleData::FPacketHandleData(TSharedRef<FStorageClient> InStorageClient,FBlobHandle InBundle,const FUtf8StringView & InFragment)
```

AST · строки 22–27

```
23 Инициализирует — : StorageClient(MoveTemp(InStorageClient)) , Bundle(MoveTemp(InBundle))
26 Вызывает verify(TryParse(InFragment, PacketOffset, PacketLength))
```

<a id="sym-948547"></a>

## FPacketHandleData::~FPacketHandleData

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 29 · function

```
FPacketHandleData::~FPacketHandleData()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-948548"></a>

## FPacketHandleData::ReadExport

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 33 · function

```
FBlob FPacketHandleData::ReadExport(size_t ExportIdx) const
```

AST · строки 33–36

```
35 Возвращает GetPacketReader().ReadExport(ExportIdx)
```

<a id="sym-948549"></a>

## FPacketHandleData::ReadExportBody

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 38 · function

```
FSharedBufferView FPacketHandleData::ReadExportBody(size_t ExportIdx) const
```

AST · строки 38–41

```
40 Возвращает GetPacketReader().ReadExportBody(ExportIdx)
```

<a id="sym-948550"></a>

## FPacketHandleData::Equals

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 43 · function

```
bool FPacketHandleData::Equals(const FBlobHandleData & Other) const
```

AST · строки 43–52

```
45 Если (GetType() != Other.GetType())
47   Возвращает false
50 Объявляет — const FPacketHandleData& OtherPacket = (const FPacketHandleData&)Other;
51 Возвращает Bundle->Equals(*OtherPacket.Bundle) && PacketOffset == OtherPacket.PacketOffset
```

<a id="sym-948551"></a>

## FPacketHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 54 · function

```
uint32 FPacketHandleData::GetHashCode() const
```

AST · строки 54–57

```
56 Возвращает (Bundle->GetHashCode() * 257) + PacketOffset
```

<a id="sym-948552"></a>

## FPacketHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 59 · function

```
FBlobHandle FPacketHandleData::GetOuter() const
```

AST · строки 59–62

```
61 Возвращает Bundle
```

<a id="sym-948553"></a>

## FPacketHandleData::GetType

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 64 · function

```
const char * FPacketHandleData::GetType() const
```

AST · строки 64–67

```
66 Возвращает Type
```

<a id="sym-948554"></a>

## FPacketHandleData::Read

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 69 · function

```
FBlob FPacketHandleData::Read() const
```

AST · строки 69–73

```
71 Объявляет — const FPacketReader& PacketReaderInst = GetPacketReader();
72 Возвращает PacketReaderInst.ReadPacket()
```

<a id="sym-948555"></a>

## FPacketHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 75 · function

```
bool FPacketHandleData::TryAppendIdentifier(FUtf8String & OutBuffer) const
```

AST · строки 75–79

```
77 Вызывает OutBuffer.Appendf("pkt=%zu,%zu", PacketOffset, PacketLength)
78 Возвращает true
```

<a id="sym-948556"></a>

## FPacketHandleData::GetFragmentHandle

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 81 · function

```
FBlobHandle FPacketHandleData::GetFragmentHandle(const FUtf8StringView & Fragment) const
```

AST · строки 81–85

```
83 Объявляет — TBlobHandle<FPacketHandleData> PacketHandle(const_cast<FPacketHandleData*>(this)->AsShared());
84 Возвращает MakeShared<FExportHandleData>(PacketHandle, Fragment)
```

<a id="sym-948557"></a>

## FPacketHandleData::GetPacketReader

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 87 · function

```
const FPacketReader & FPacketHandleData::GetPacketReader() const
```

Границы Ctags · строки 87–96

```
89 Если (!PacketReader)
91   Объявляет — FSharedBufferView Buffer = Bundle->ReadBody(PacketOffset, PacketLength);
92   Объявляет — FPacket Packet = FPacket::Decode(Buffer.GetView());
93   Записывает в PacketReader значение MakeShared<FPacketReader>(const_cast<FPacketHandleData*>(this)->StorageClient, Bundle, const_cast<FPacketHandleData*>(this)->AsShared(), MoveTemp(Packet))
95 Возвращает *PacketReader.Get()
```

<a id="sym-948558"></a>

## FPacketHandleData::TryParse

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketHandle.cpp, строка 98 · function

```
bool FPacketHandleData::TryParse(const FUtf8StringView & Fragment,size_t & OutPacketOffset,size_t & OutPacketLength)
```

AST · строки 98–129

```
100 Объявляет — size_t NumBytesRead;
101 Если (!Fragment.StartsWith(FragmentPrefix))
103   Записывает в OutPacketOffset значение OutPacketLength = 0
104   Возвращает false
107 Объявляет — FUtf8StringView Remaining = Fragment.Mid(FragmentPrefixLength);
108 Если (!FHordePlatform::TryParseSizeT((const char*)Remaining.GetData(), Remaining.Len(), OutPacketOffset, NumBytesRead))
110   Записывает в OutPacketOffset значение OutPacketLength = 0
111   Возвращает false
114 Записывает в Remaining значение Remaining.Mid(NumBytesRead)
115 Если (Remaining.Len() == 0 || Remaining[0] != ',')
117   Записывает в OutPacketOffset значение OutPacketLength = 0
118   Возвращает false
121 Записывает в Remaining значение Remaining.Mid(1)
122 Если (!FHordePlatform::TryParseSizeT((const char*)Remaining.GetData(), Remaining.Len(), OutPacketLength, NumBytesRead) || NumBytesRead != Remaining.Len())
124   Записывает в OutPacketOffset значение OutPacketLength = 0
125   Возвращает false
128 Возвращает true
```

<a id="sym-948559"></a>

## FPacketReader::FPacketReader

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketReader.cpp, строка 9 · function

```
FPacketReader::FPacketReader(TSharedRef<FStorageClient> InStorageClient,FBlobHandle InBundleHandle,FPacketHandle InPacketHandle,FPacket InPacket)
```

AST · строки 9–16

```
10 Инициализирует — : StorageClient(MoveTemp(InStorageClient)) , BundleHandle(MoveTemp(InBundleHandle)) , PacketHandle(MoveTemp(InPacketHandle)) , Packet(MoveTemp(InPacket))
15 Вызывает CachedImportHandles.SetNum(Packet.GetImportCount())
```

<a id="sym-948560"></a>

## FPacketReader::~FPacketReader

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketReader.cpp, строка 18 · function

```
FPacketReader::~FPacketReader()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-948561"></a>

## FPacketReader::ReadPacket

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketReader.cpp, строка 22 · function

```
FBlob FPacketReader::ReadPacket() const
```

AST · строки 22–29

```
24 Цикл — for (int Idx = 0; Idx < CachedImportHandles.Num(); Idx++)
26   Вызывает GetImportHandle(Idx)
28 Возвращает FBlob(FPacket::BlobType, Packet.GetBuffer(), CachedImportHandles)
```

<a id="sym-948562"></a>

## FPacketReader::ReadExport

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketReader.cpp, строка 31 · function

```
FBlob FPacketReader::ReadExport(size_t ExportIdx) const
```

AST · строки 31–50

```
33 Объявляет — FPacketExport Export = Packet.GetExport(ExportIdx);
35 Объявляет — FBlobType Type = Packet.GetType(Export.GetTypeIndex());
36 Объявляет — FSharedBufferView Data = Export.GetPayload();
38 Объявляет — TArray<size_t> ImportIndices;
39 Вызывает Export.GetImportIndices(ImportIndices)
41 Объявляет — TArray<FBlobHandle> ImportHandles;
42 Вызывает ImportHandles.Reserve(ImportIndices.Num())
44 Перебор — for (size_t ImportIndex : ImportIndices)
46   Вызывает ImportHandles.Add(GetImportHandle(ImportIndex))
49 Возвращает FBlob(Type, Export.GetPayload(), MoveTemp(ImportHandles))
```

<a id="sym-948563"></a>

## FPacketReader::ReadExportBody

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketReader.cpp, строка 52 · function

```
FSharedBufferView FPacketReader::ReadExportBody(size_t ExportIdx) const
```

AST · строки 52–56

```
54 Объявляет — FPacketExport Export = Packet.GetExport(ExportIdx);
55 Возвращает Export.GetPayload()
```

<a id="sym-948564"></a>

## FPacketReader::GetImportHandle

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketReader.cpp, строка 58 · function

```
FBlobHandle FPacketReader::GetImportHandle(size_t Index) const
```

AST · строки 58–86

```
60 Объявляет — FBlobHandle ImportHandle = CachedImportHandles[Index];
61 Если (!ImportHandle)
63   Объявляет — FPacketImport Import = Packet.GetImport(Index);
65   Объявляет — size_t BaseIdx = Import.GetBaseIdx();
66   Выбор ветви — switch (BaseIdx)
68     Ветка FPacketImport::InvalidBaseIdx
69       Записывает в ImportHandle значение StorageClient->CreateHandle(FBlobLocator(FUtf8String(Import.GetFragment())))
70       Выходит из ближайшего цикла или switch — break;
71     Ветка FPacketImport::CurrentBundleBaseIdx
72       Записывает в ImportHandle значение MakeShared<FPacketHandleData>(StorageClient, BundleHandle, Import.GetFragment())
73       Выходит из ближайшего цикла или switch — break;
74     Ветка FPacketImport::CurrentPacketBaseIdx
75       Записывает в ImportHandle значение MakeShared<FExportHandleData>(PacketHandle, Import.GetFragment())
76       Выходит из ближайшего цикла или switch — break;
77     Ветка default
78       Объявляет — FBlobHandle ParentHandle = GetImportHandle(BaseIdx);
79       Записывает в ImportHandle значение ParentHandle->GetFragmentHandle(Import.GetFragment())
80       Выходит из ближайшего цикла или switch — break;
83   Записывает в CachedImportHandles[Index] значение ImportHandle
85 Возвращает ImportHandle
```

<a id="sym-948565"></a>

## FPacketWriter::FPacketWriter

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 9 · function

```
FPacketWriter::FPacketWriter(FBlobHandle InBundleHandle,FBlobHandle InPacketHandle)
```

AST · строки 9–30

```
10 Инициализирует — : BundleHandle(MoveTemp(InBundleHandle)) , PacketHandle(MoveTemp(InPacketHandle)) , Buffer(FUniqueBuffer::Alloc(1024).MoveToShared())
14 Вызывает ImportHandles.SetNum(FPacketImport::Bias)
15 Записывает в ImportHandles[FPacketImport::CurrentBundleBaseIdx + FPacketImport::Bias] значение BundleHandle
16 Записывает в ImportHandles[FPacketImport::CurrentPacketBaseIdx + FPacketImport::Bias] значение PacketHandle
18 Вызывает ImportMap.Add(BundleHandle, FPacketImport::CurrentBundleBaseIdx)
19 Вызывает ImportMap.Add(PacketHandle, FPacketImport::CurrentPacketBaseIdx)
21 Вызывает ImportOffsets.Add(0)
23 Записывает в BufferBasePtr значение (uint8*)Buffer.GetData()
24 Вызывает FBundleSignature(EBundleVersion::LatestV2, 0).Write(BufferBasePtr)
26 Записывает в Length значение FBundleSignature::NumBytes + (sizeof(int) * 3)
27 Вызывает ExportOffsets.Add((uint32)Length)
29 Записывает в NextBlobLength значение 0
```

<a id="sym-948566"></a>

## FPacketWriter::~FPacketWriter

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 32 · function

```
FPacketWriter::~FPacketWriter()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-948567"></a>

## FPacketWriter::GetLength

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 36 · function

```
size_t FPacketWriter::GetLength() const
```

AST · строки 36–39

```
38 Возвращает Length + NextBlobLength
```

<a id="sym-948568"></a>

## FPacketWriter::AddImport

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 41 · function

```
void FPacketWriter::AddImport(FBlobHandle Import)
```

AST · строки 41–45

```
43 Объявляет — int32 ImportIdx = FindOrAddImport(Import);
44 Вызывает NextBlobImports.Add(ImportIdx)
```

<a id="sym-948569"></a>

## FPacketWriter::GetImportCount

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 47 · function

```
int FPacketWriter::GetImportCount() const
```

Возвращает результат ImportHandles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ImportHandles.Num()
```

<a id="sym-948570"></a>

## FPacketWriter::GetImport

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 52 · function

```
FBlobHandle FPacketWriter::GetImport(int ImportIdx) const
```

Возвращает результат индексирования ImportHandles значением ImportIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ImportHandles.

AST · строки 52–55

```
54 Возвращает ImportHandles[ImportIdx]
```

<a id="sym-948571"></a>

## FPacketWriter::GetOutputBuffer

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 57 · function

```
FMutableMemoryView FPacketWriter::GetOutputBuffer(size_t UsedSize,size_t DesiredSize)
```

AST · строки 57–67

```
59 Объявляет — size_t TotalUsedSize = NextBlobLength + UsedSize;
60 Если (TotalUsedSize > 0)
62   Обновляет TotalUsedSize операцией += с sizeof(int32)
65 Объявляет — FMutableMemoryView Memory = GetOutputBufferInternal(TotalUsedSize, sizeof(int32) + NextBlobLength + DesiredSize);
66 Возвращает Memory.Mid(sizeof(int32) + NextBlobLength)
```

<a id="sym-948572"></a>

## FPacketWriter::Advance

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 69 · function

```
void FPacketWriter::Advance(size_t Size)
```

AST · строки 69–72

```
71 Обновляет NextBlobLength операцией += с Size
```

<a id="sym-948573"></a>

## FPacketWriter::CompleteBlob

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 74 · function

```
int FPacketWriter::CompleteBlob(const FBlobType & Type)
```

AST · строки 74–107

```
76 Объявляет — size_t TypeIdx = FindOrAddType(Type);
79 Вызывает GetOutputBuffer(0, 0)
82 Записывает в *(int*)(BufferBasePtr + Length) значение (int)NextBlobLength
83 Обновляет Length операцией += с sizeof(int) + NextBlobLength
86 Объявляет — uint8* Span = (uint8*)GetOutputBufferInternal(0, (NextBlobImports.Num() + 2) * 5).GetData();
87 Объявляет — size_t Offset = 0;
90 Обновляет Offset операцией += с WriteUnsignedVarInt(Span + Offset, TypeIdx)
91 Обновляет Offset операцией += с WriteUnsignedVarInt(Span + Offset, NextBlobImports.Num())
93 Перебор — for (int32 Import : NextBlobImports)
95   Обновляет Offset операцией += с WriteUnsignedVarInt(Span + Offset, Import)
98 Записывает в Length значение Align(Length + Offset)
101 Записывает в NextBlobLength значение 0
102 Вызывает NextBlobImports.Empty()
105 Вызывает ExportOffsets.Add((uint32)Length)
106 Возвращает ExportOffsets.Num() - 2
```

<a id="sym-948574"></a>

## FPacketWriter::GetExportCount

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 109 · function

```
int FPacketWriter::GetExportCount() const
```

AST · строки 109–112

```
111 Возвращает ExportOffsets.Num() - 1
```

<a id="sym-948575"></a>

## FPacketWriter::GetExport

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 114 · function

```
FBlob FPacketWriter::GetExport(int ExportIdx) const
```

AST · строки 114–133

```
116 Объявляет — size_t PacketOffset = ExportOffsets[ExportIdx];
117 Объявляет — size_t PacketLength = ExportOffsets[ExportIdx + 1] - PacketOffset;
119 Объявляет — FPacketExport Export(FSharedBufferView(Buffer, PacketOffset, PacketLength));
121 Объявляет — FBlobType Type = Types[Export.GetTypeIndex()];
123 Объявляет — TArray<size_t> ImportIndices;
124 Вызывает Export.GetImportIndices(ImportIndices)
126 Объявляет — TArray<FBlobHandle> Imports;
127 Перебор — for (size_t ImportIdx : ImportIndices)
129   Вызывает Imports.Add(ImportHandles[ImportIdx + FPacketImport::Bias])
132 Возвращает FBlob(Type, Export.GetPayload(), MoveTemp(Imports))
```

<a id="sym-948576"></a>

## FPacketWriter::CompletePacket

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 135 · function

```
FPacket FPacketWriter::CompletePacket()
```

AST · строки 135–147

```
137 Записывает в Length значение Align(Length)
140 Вызывает WriteTypeTable()
141 Вызывает WriteImportTable()
142 Вызывает WriteExportTable()
145 Вызывает FBundleSignature(EBundleVersion::LatestV2, Length).Write(BufferBasePtr)
146 Возвращает FPacket(FSharedBufferView(Buffer, 0, Length))
```

<a id="sym-948577"></a>

## FPacketWriter::GetOutputBufferInternal

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 149 · function

```
FMutableMemoryView FPacketWriter::GetOutputBufferInternal(size_t UsedSize,size_t DesiredSize)
```

AST · строки 149–163

```
151 Если (Length + DesiredSize > Buffer.GetSize())
153   Объявляет — int NewSize = (Length + DesiredSize + 4096 + 16384) & ~16384;
155   Объявляет — FSharedBuffer NewBuffer = FUniqueBuffer::Alloc(NewSize).MoveToShared();
156   Объявляет — uint8* NewBufferBasePtr = (uint8*)NewBuffer.GetData();
157   Вызывает memcpy(NewBufferBasePtr, BufferBasePtr, Length + UsedSize)
159   Записывает в Buffer значение MoveTemp(NewBuffer)
160   Записывает в BufferBasePtr значение NewBufferBasePtr
162 Возвращает FMutableMemoryView(BufferBasePtr + Length, Buffer.GetSize() - Length)
```

<a id="sym-948578"></a>

## FPacketWriter::GetOutputSpanAndAdvance

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 165 · function

```
unsigned char * FPacketWriter::GetOutputSpanAndAdvance(size_t Size)
```

AST · строки 165–170

```
167 Объявляет — FMutableMemoryView Span = GetOutputBufferInternal(0, Size);
168 Обновляет Length операцией += с Size
169 Возвращает (uint8*)Span.GetData()
```

<a id="sym-948579"></a>

## FPacketWriter::FindOrAddType

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 172 · function

```
int32 FPacketWriter::FindOrAddType(FBlobType Type)
```

AST · строки 172–184

```
174 Цикл — for (int TypeIdx = 0; TypeIdx < Types.Num(); TypeIdx++)
176   Если (Types[TypeIdx] == Type)
178     Возвращает TypeIdx
182 Вызывает Types.Add(Type)
183 Возвращает Types.Num() - 1
```

<a id="sym-948580"></a>

## FPacketWriter::FindOrAddImport

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 186 · function

```
int32 FPacketWriter::FindOrAddImport(const FBlobHandle & Handle)
```

AST · строки 186–220

```
188 Объявляет — int32* ImportIdxPtr = ImportMap.Find(Handle);
189 Если (ImportIdxPtr == nullptr)
191   Объявляет — FUtf8String Fragment;
192   Вызывает verify(Handle->TryAppendIdentifier(Fragment))
194   Объявляет — FBlobHandle Outer = Handle->GetOuter();
196   Объявляет — int BaseIdx;
197   Если (Outer)
199     Записывает в BaseIdx значение FindOrAddImport(Outer)
201   Иначе
203     Записывает в BaseIdx значение FPacketImport::InvalidBaseIdx
206   Объявляет — size_t BaseIdxLen = MeasureUnsignedVarInt(BaseIdx + FPacketImport::Bias);
207   Объявляет — size_t ImportLen = BaseIdxLen + Fragment.Len();
209   Объявляет — FMutableMemoryView ImportData = ImportWriter.GetOutputBuffer(0, ImportLen);
210   Вызывает WriteUnsignedVarIntWithKnownLength(ImportData.GetData(), BaseIdx + FPacketImport::Bias, BaseIdxLen)
211   Вызывает memcpy((char*)ImportData.GetData() + BaseIdxLen, *Fragment, Fragment.Len())
212   Вызывает ImportWriter.Advance(ImportLen)
214   Объявляет — int32 ImportIdx = ImportOffsets.Num() - 1;
215   Вызывает ImportHandles.Add(Handle)
216   Вызывает ImportOffsets.Add(ImportWriter.GetLength())
217   Записывает в ImportIdxPtr значение &ImportMap.Add(Handle, ImportIdx)
219 Возвращает *ImportIdxPtr
```

<a id="sym-948581"></a>

## FPacketWriter::WriteTypeTable

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 222 · function

```
void FPacketWriter::WriteTypeTable()
```

AST · строки 222–234

```
225 Записывает в *(int*)(BufferBasePtr + 8) значение (int)Length
228 Объявляет — unsigned char* Span = GetOutputSpanAndAdvance(sizeof(int) + Types.Num() * sizeof(FBlobType));
230 Записывает в *(int*)Span значение (int)Types.Num()
231 Обновляет Span операцией += с sizeof(int)
233 Вызывает memcpy(Span, Types.GetData(), Types.Num() * sizeof(FBlobType))
```

<a id="sym-948582"></a>

## FPacketWriter::WriteImportTable

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 236 · function

```
void FPacketWriter::WriteImportTable()
```

AST · строки 236–258

```
239 Записывает в *(int*)(BufferBasePtr + 12) значение (int)Length
242 Объявляет — int ImportHeaderLength = (ImportOffsets.Num() + 1) * sizeof(int);
243 Объявляет — int ImportDataOffset = Length + ImportHeaderLength;
244 Объявляет — unsigned char* Span = GetOutputSpanAndAdvance(Align(ImportHeaderLength + ImportWriter.GetLength()));
247 Записывает в *(int*)Span значение ImportOffsets.Num() - 1
248 Обновляет Span операцией += с sizeof(int)
250 Перебор — for (int ImportOffset : ImportOffsets)
252   Записывает в *(int*)Span значение ImportDataOffset + ImportOffset
253   Обновляет Span операцией += с sizeof(int)
257 Вызывает ImportWriter.CopyTo(Span)
```

<a id="sym-948583"></a>

## FPacketWriter::WriteExportTable

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 260 · function

```
void FPacketWriter::WriteExportTable()
```

AST · строки 260–269

```
263 Записывает в *(int*)(BufferBasePtr + 16) значение (int)Length
266 Объявляет — int* Span = (int*)GetOutputSpanAndAdvance((ExportOffsets.Num() + 1) * sizeof(int));
267 Записывает в *(Span++) значение (int)(ExportOffsets.Num() - 1)
268 Вызывает memcpy(Span, ExportOffsets.GetData(), ExportOffsets.Num() * sizeof(int))
```

<a id="sym-948584"></a>

## FPacketWriter::Align

Source/Developer/Horde/Private/Storage/Bundles/V2/PacketWriter.cpp, строка 271 · function

```
size_t FPacketWriter::Align(size_t Value)
```

AST · строки 271–274

```
273 Возвращает (Value + 3) & ~3
```

<a id="sym-948585"></a>

## FChunkedBufferWriter::FChunk::FChunk

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 11 · function

```
FChunkedBufferWriter::FChunk::FChunk(size_t InCapacity)
```

AST · строки 11–15

```
12 Инициализирует — : Buffer(FUniqueBuffer::Alloc(InCapacity).MoveToShared()) , Length(0)
14 Пустое тело функции.
```

<a id="sym-948586"></a>

## FChunkedBufferWriter::FChunk::FChunk

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 17 · prototype

```
FChunkedBufferWriter::FChunk::FChunk(const FChunk &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-948587"></a>

## FChunkedBufferWriter::FChunk::FChunk

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 19 · function

```
FChunkedBufferWriter::FChunk::FChunk(FChunk && Other)
```

AST · строки 19–23

```
20 Инициализирует — : Buffer(MoveTemp(Other.Buffer)) , Length(Other.Length)
22 Пустое тело функции.
```

<a id="sym-948588"></a>

## FChunkedBufferWriter::FChunk::GetData

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 25 · function

```
uint8 * FChunkedBufferWriter::FChunk::GetData()
```

AST · строки 25–28

```
27 Возвращает const_cast<uint8*>(static_cast<const uint8*>(Buffer.GetData()))
```

<a id="sym-948589"></a>

## FChunkedBufferWriter::FChunk::GetData

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 30 · function

```
const uint8 * FChunkedBufferWriter::FChunk::GetData() const
```

AST · строки 30–33

```
32 Возвращает static_cast<const uint8*>(Buffer.GetData())
```

<a id="sym-948590"></a>

## FChunkedBufferWriter::FChunk::GetView

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 35 · function

```
FMemoryView FChunkedBufferWriter::FChunk::GetView() const
```

AST · строки 35–38

```
37 Возвращает FMemoryView(Buffer.GetData(), Length)
```

<a id="sym-948591"></a>

## FChunkedBufferWriter::FChunk::GetWritableView

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 40 · function

```
FMutableMemoryView FChunkedBufferWriter::FChunk::GetWritableView()
```

AST · строки 40–43

```
42 Возвращает FMutableMemoryView(GetData() + Length, GetCapacity() - Length)
```

<a id="sym-948592"></a>

## FChunkedBufferWriter::FChunk::GetCapacity

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 45 · function

```
size_t FChunkedBufferWriter::FChunk::GetCapacity() const
```

Возвращает результат Buffer.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Buffer.GetSize()
```

<a id="sym-948593"></a>

## FChunkedBufferWriter::FChunk::GetLength

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 50 · function

```
size_t FChunkedBufferWriter::FChunk::GetLength() const
```

AST · строки 50–53

```
52 Возвращает Length
```

<a id="sym-948594"></a>

## FChunkedBufferWriter::FChunkedBufferWriter

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 56 · function

```
FChunkedBufferWriter::FChunkedBufferWriter(size_t InitialSize)
```

AST · строки 56–60

```
58 Вызывает Chunks.Add(FChunk(InitialSize))
59 Записывает в WrittenLength значение 0
```

<a id="sym-948595"></a>

## FChunkedBufferWriter::~FChunkedBufferWriter

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 62 · function

```
FChunkedBufferWriter::~FChunkedBufferWriter()
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-948596"></a>

## FChunkedBufferWriter::Reset

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 66 · function

```
void FChunkedBufferWriter::Reset()
```

AST · строки 66–70

```
68 Записывает в WrittenLength значение 0
69 Вызывает Chunks.Empty()
```

<a id="sym-948597"></a>

## FChunkedBufferWriter::GetLength

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 72 · function

```
size_t FChunkedBufferWriter::GetLength() const
```

AST · строки 72–75

```
74 Возвращает WrittenLength
```

<a id="sym-948598"></a>

## FChunkedBufferWriter::Slice

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 77 · function

```
FSharedBufferView FChunkedBufferWriter::Slice(size_t Offset,size_t Length) const
```

AST · строки 77–132

```
79 Объявляет — size_t EndOffset = Offset + Length;
80 Если (EndOffset > WrittenLength)
82   Записывает в EndOffset значение WrittenLength
83   Записывает в Length значение EndOffset - Offset
86 Объявляет — size_t MinChunkIdx = 0;
87 Цикл с условием — while (MinChunkIdx < Chunks.Num() && Offset > Chunks[MinChunkIdx].GetLength())
89   Обновляет Offset операцией -= с Chunks[MinChunkIdx].GetLength()
90   Операция — MinChunkIdx++
93 Объявляет — size_t MaxChunkIdx = MinChunkIdx;
94 Цикл с условием — while (MaxChunkIdx < Chunks.Num() && EndOffset > Chunks[MaxChunkIdx].GetLength())
96   Обновляет EndOffset операцией -= с Chunks[MaxChunkIdx].GetLength()
97   Операция — MaxChunkIdx++
100 Если (MinChunkIdx == MaxChunkIdx)
102   Объявляет — const FChunk& Chunk = Chunks[MinChunkIdx];
103   Возвращает FSharedBufferView(Chunk.Buffer, Offset, Length)
106 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(Length);
108 Объявляет — size_t SourceOffset = Offset;
109 Объявляет — size_t SourceLength = Length;
111 Объявляет — uint8* Output = (uint8*)Buffer.GetData();
112 Цикл — for (size_t ChunkIdx = MinChunkIdx; ChunkIdx <= MaxChunkIdx; ChunkIdx++)
114   Объявляет — FMemoryView Source = Chunks[ChunkIdx].GetView();
115   Если (SourceOffset > 0)
117     Записывает в Source значение Source.Mid(SourceOffset)
119   Если (Source.GetSize() > SourceLength)
121     Записывает в Source значение Source.Left(SourceLength)
124   Вызывает memcpy(Output, Source.GetData(), Source.GetSize())
126   Записывает в SourceOffset значение 0
127   Обновляет SourceLength операцией -= с Source.GetSize()
129 Вызывает check(Output == (const uint8*)Buffer.GetData() + Length)
131 Возвращает Buffer.MoveToShared()
```

<a id="sym-948599"></a>

## FChunkedBufferWriter::GetView

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 134 · function

```
TArray<FMemoryView> FChunkedBufferWriter::GetView() const
```

AST · строки 134–142

```
136 Объявляет — TArray<FMemoryView> View;
137 Перебор — for (const FChunk& Chunk : Chunks)
139   Вызывает View.Add(Chunk.GetView())
141 Возвращает View
```

<a id="sym-948600"></a>

## FChunkedBufferWriter::CopyTo

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 144 · function

```
void FChunkedBufferWriter::CopyTo(void * Buffer) const
```

AST · строки 144–152

```
146 Объявляет — uint8* End = (uint8*)Buffer;
147 Перебор — for (const FChunk& Chunk : Chunks)
149   Вызывает memcpy(End, Chunk.GetData(), Chunk.GetLength())
150   Обновляет End операцией += с Chunk.GetLength()
```

<a id="sym-948601"></a>

## FChunkedBufferWriter::GetOutputBuffer

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 154 · function

```
FMutableMemoryView FChunkedBufferWriter::GetOutputBuffer(size_t UsedSize,size_t DesiredSize)
```

AST · строки 154–171

```
156 Объявляет — FChunk* Chunk = &Chunks.Last();
157 Если (Chunk->GetLength() + FMath::Max<size_t>(DesiredSize, 1) > Chunk->GetCapacity())
159   Объявляет — FChunk NextChunk((DesiredSize + 1024) & ~1023);
160   Вызывает memcpy(NextChunk.GetData(), Chunk->GetData() + Chunk->GetLength(), UsedSize)
162   Если (Chunk->GetLength() == 0)
164     Вызывает Chunks.Pop()
167   Вызывает Chunks.Add(MoveTemp(NextChunk))
168   Записывает в Chunk значение &Chunks.Last()
170 Возвращает Chunk->GetWritableView()
```

<a id="sym-948602"></a>

## FChunkedBufferWriter::Advance

Source/Developer/Horde/Private/Storage/ChunkedBufferWriter.cpp, строка 173 · function

```
void FChunkedBufferWriter::Advance(size_t Size)
```

AST · строки 173–179

```
175 Объявляет — FChunk& Chunk = Chunks.Last();
176 Вызывает check(Chunk.Length + Size <= Chunk.GetCapacity())
177 Обновляет Chunk.Length операцией += с Size
178 Обновляет WrittenLength операцией += с Size
```

<a id="sym-948603"></a>

## FBundleStorageClient::FBundleHandleData::FBundleHandleData

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 21 · function

```
FBundleStorageClient::FBundleHandleData::FBundleHandleData(FBundleStorageClient * InStorageClient,FBlobHandle InInner)
```

AST · строки 21–25

```
22 Инициализирует — : StorageClient(InStorageClient) , Inner(InInner) , HasCachedImports(false)
25 Пустое тело функции.
```

<a id="sym-948604"></a>

## FBundleStorageClient::FBundleHandleData::GetType

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 27 · function

```
const char * FBundleStorageClient::FBundleHandleData::GetType() const
```

AST · строки 27–30

```
29 Возвращает "FBundleStorageClient::FBundleHandleData"
```

<a id="sym-948605"></a>

## FBundleStorageClient::FBundleHandleData::Equals

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 32 · function

```
bool FBundleStorageClient::FBundleHandleData::Equals(const FBlobHandleData & Other) const
```

AST · строки 32–35

```
34 Возвращает Other.GetType() == GetType() && Inner->Equals(*((const FBundleHandleData&)Other).Inner)
```

<a id="sym-948606"></a>

## FBundleStorageClient::FBundleHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 37 · function

```
uint32 FBundleStorageClient::FBundleHandleData::GetHashCode() const
```

Возвращает результат Inner->GetHashCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Inner->GetHashCode()
```

<a id="sym-948607"></a>

## FBundleStorageClient::FBundleHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 42 · function

```
FBlobHandle FBundleStorageClient::FBundleHandleData::GetOuter() const
```

Возвращает результат Inner->GetOuter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Inner->GetOuter()
```

<a id="sym-948608"></a>

## FBundleStorageClient::FBundleHandleData::ReadType

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 47 · function

```
FBlobType FBundleStorageClient::FBundleHandleData::ReadType() const
```

AST · строки 47–50

```
49 Возвращает FBundle::BlobType
```

<a id="sym-948609"></a>

## FBundleStorageClient::FBundleHandleData::ReadImports

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 52 · function

```
void FBundleStorageClient::FBundleHandleData::ReadImports(TArray<FBlobHandle> & OutImports) const
```

AST · строки 52–61

```
54 Если (!HasCachedImports)
56   Объявляет — FBlob BlobData = Read();
57   Записывает в CachedImports значение std::move(BlobData.References)
58   Записывает в HasCachedImports значение true
60 Записывает в OutImports значение CachedImports
```

<a id="sym-948610"></a>

## FBundleStorageClient::FBundleHandleData::Read

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 63 · function

```
FBlob FBundleStorageClient::FBundleHandleData::Read() const
```

AST · строки 63–79

```
65 Объявляет — FSharedBufferView Data = Inner->ReadBody();
67 Объявляет — TArray<FBlobLocator> ImportLocators;
68 Вызывает ReadImportsFromData(Data.GetView(), ImportLocators)
70 Объявляет — TArray<FBlobHandle> ImportHandles;
71 Вызывает ImportHandles.Reserve(ImportLocators.Num())
73 Перебор — for (const FBlobLocator& ImportLocator : ImportLocators)
75   Вызывает ImportHandles.Add(StorageClient->CreateHandle(ImportLocator))
78 Возвращает FBlob(FBundle::BlobType, std::move(Data), std::move(ImportHandles))
```

<a id="sym-948611"></a>

## FBundleStorageClient::FBundleHandleData::ReadBody

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 81 · function

```
FSharedBufferView FBundleStorageClient::FBundleHandleData::ReadBody(size_t Offset,TOptional<size_t> Length) const
```

Возвращает результат Inner->ReadBody с аргументами Offset, Length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Inner->ReadBody(Offset, Length)
```

<a id="sym-948612"></a>

## FBundleStorageClient::FBundleHandleData::ReadImportsFromData

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 86 · function

```
void FBundleStorageClient::FBundleHandleData::ReadImportsFromData(FMemoryView Data,TArray<FBlobLocator> & OutLocators)
```

AST · строки 86–97

```
88 Объявляет — FBundleSignature Signature = FBundleSignature::Read(Data.GetData());
89 Если (Signature.Version > EBundleVersion::LatestV1 && Signature.Version <= EBundleVersion::LatestV2)
91   Возвращает ReadImportsFromDataV2(Data, OutLocators)
93 Иначе
95   Вызывает FHordePlatform::NotSupported("Unsupported bundle version")
```

<a id="sym-948613"></a>

## FBundleStorageClient::FBundleHandleData::ReadImportsFromDataV2

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 99 · function

```
void FBundleStorageClient::FBundleHandleData::ReadImportsFromDataV2(FMemoryView Data,TArray<FBlobLocator> & OutLocators)
```

AST · строки 99–117

```
101 Цикл с условием — while (Data.GetSize() > 0)
103   Объявляет — FBundleSignature Signature = FBundleSignature::Read(Data.GetData());
105   Объявляет — FPacket Packet = FPacket::Decode(Data.Left(Signature.Length));
106   Цикл — for (size_t Idx = 0; Idx < Packet.GetImportCount(); Idx++)
108     Объявляет — FPacketImport Import = Packet.GetImport(Idx);
109     Если (Import.GetBaseIdx() == FPacketImport::InvalidBaseIdx)
111       Вызывает OutLocators.Add(FBlobLocator(Import.GetFragment()))
115   Записывает в Data значение Data.Mid(Signature.Length)
```

<a id="sym-948614"></a>

## FBundleStorageClient::FBundleHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 119 · function

```
bool FBundleStorageClient::FBundleHandleData::TryAppendIdentifier(FUtf8String & OutBuffer) const
```

Возвращает результат Inner->TryAppendIdentifier с аргументами OutBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает Inner->TryAppendIdentifier(OutBuffer)
```

<a id="sym-948615"></a>

## FBundleStorageClient::FBundleHandleData::GetFragmentHandle

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 124 · function

```
FBlobHandle FBundleStorageClient::FBundleHandleData::GetFragmentHandle(const FUtf8StringView & Fragment) const
```

AST · строки 124–128

```
126 Объявляет — TBlobHandle<FBundleHandleData> BundleHandle = const_cast<FBundleStorageClient::FBundleHandleData*>(this)->AsShared();
127 Возвращает StorageClient->GetFragmentHandle(BundleHandle, Fragment)
```

<a id="sym-948616"></a>

## FBundleStorageClient::FBundleStorageClient

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 131 · function

```
FBundleStorageClient::FBundleStorageClient(TSharedRef<FKeyValueStorageClient> InInner)
```

AST · строки 131–134

```
132 Инициализирует — : Inner(MoveTemp(InInner))
133 Пустое тело функции.
```

<a id="sym-948617"></a>

## FBundleStorageClient::~FBundleStorageClient

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 136 · function

```
FBundleStorageClient::~FBundleStorageClient()
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-948618"></a>

## FBundleStorageClient::ReadBlob

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 140 · function

```
FBlob FBundleStorageClient::ReadBlob(const FBlobLocator & Locator) const
```

Возвращает результат Inner->ReadBlob с аргументами Locator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Inner->ReadBlob(Locator)
```

<a id="sym-948619"></a>

## FBundleStorageClient::WriteBlob

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 145 · function

```
FBlobHandle FBundleStorageClient::WriteBlob(const FUtf8StringView & BasePath,const FBlobType & Type,const TArrayView<FMemoryView> & Data,const TArrayView<FBlobHandle> & Imports)
```

Возвращает результат Inner->WriteBlob с аргументами BasePath, Type, Data, Imports. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает Inner->WriteBlob(BasePath, Type, Data, Imports)
```

<a id="sym-948620"></a>

## FBundleStorageClient::CreateHandle

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 150 · function

```
FBlobHandle FBundleStorageClient::CreateHandle(const FBlobLocator & Locator) const
```

AST · строки 150–163

```
152 Объявляет — FBlobLocator BaseLocator;
153 Объявляет — FUtf8StringView Fragment;
155 Если (Locator.TryUnwrap(BaseLocator, Fragment))
157   Возвращает GetFragmentHandle(CreateBundleHandle(BaseLocator), Fragment)
159 Иначе
161   Возвращает CreateBundleHandle(Locator)
```

<a id="sym-948621"></a>

## FBundleStorageClient::CreateWriter

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 165 · function

```
TUniquePtr<FBlobWriter> FBundleStorageClient::CreateWriter(FUtf8String BasePath)
```

Возвращает результат CreateWriter с аргументами BasePath, FBundleOptions::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает CreateWriter(BasePath, FBundleOptions::Default)
```

<a id="sym-948622"></a>

## FBundleStorageClient::CreateWriter

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 170 · function

```
TUniquePtr<FBlobWriter> FBundleStorageClient::CreateWriter(FUtf8String BasePath,const FBundleOptions & Options)
```

AST · строки 170–180

```
172 Если (Options.MaxVersion == EBundleVersion::LatestV2)
174   Возвращает TUniquePtr<FBlobWriter>(new FBundleWriter(StaticCastSharedRef<FKeyValueStorageClient>(AsShared()), BasePath, Options))
176 Иначе
178   Вызывает FHordePlatform::NotSupported("Unsupported bundle version")
```

<a id="sym-948623"></a>

## FBundleStorageClient::AddAlias

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 182 · function

```
void FBundleStorageClient::AddAlias(const char * Name,FBlobAlias Alias)
```

AST · строки 182–185

```
184 Вызывает Inner->AddAlias(Name, MoveTemp(Alias))
```

<a id="sym-948624"></a>

## FBundleStorageClient::RemoveAlias

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 187 · function

```
void FBundleStorageClient::RemoveAlias(const char * Name,FBlobHandle Handle)
```

AST · строки 187–190

```
189 Вызывает Inner->RemoveAlias(Name, MoveTemp(Handle))
```

<a id="sym-948625"></a>

## FBundleStorageClient::FindAliases

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 192 · function

```
void FBundleStorageClient::FindAliases(const char * Name,int MaxResults,TArray<FBlobAlias> & OutAliases)
```

AST · строки 192–201

```
194 Вызывает OutAliases.Empty()
195 Вызывает Inner->FindAliases(Name, MaxResults, OutAliases)
197 Перебор — for (FBlobAlias& Alias : OutAliases)
199   Записывает в Alias.Target значение CreateHandle(Alias.Target->GetLocator())
```

<a id="sym-948626"></a>

## FBundleStorageClient::DeleteRef

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 203 · function

```
bool FBundleStorageClient::DeleteRef(const FRefName & Name)
```

Возвращает результат Inner->DeleteRef с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает Inner->DeleteRef(Name)
```

<a id="sym-948627"></a>

## FBundleStorageClient::ReadRef

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 208 · function

```
FBlobHandle FBundleStorageClient::ReadRef(const FRefName & Name,const FRefCacheTime & CacheTime) const
```

AST · строки 208–216

```
210 Объявляет — FBlobHandle Target = Inner->ReadRef(Name, CacheTime);
211 Если (Target)
213   Записывает в Target значение CreateHandle(Target->GetLocator())
215 Возвращает Target
```

<a id="sym-948628"></a>

## FBundleStorageClient::WriteRef

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 218 · function

```
void FBundleStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Handle,const FRefOptions & Options)
```

Передаёт управление Inner->WriteRef с аргументами Name, Handle, Options. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает Inner->WriteRef(Name, Handle, Options)
```

<a id="sym-948629"></a>

## FBundleStorageClient::CreateBundleHandle

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 223 · function

```
TBlobHandle<FBundleStorageClient::FBundleHandleData> FBundleStorageClient::CreateBundleHandle(const FBlobLocator & Locator) const
```

AST · строки 223–227

```
225 Объявляет — FBlobHandle Handle = Inner->CreateHandle(Locator);
226 Возвращает MakeShared<FBundleHandleData>(const_cast<FBundleStorageClient*>(this), Handle)
```

<a id="sym-948630"></a>

## FBundleStorageClient::GetFragmentHandle

Source/Developer/Horde/Private/Storage/Clients/BundleStorageClient.cpp, строка 229 · function

```
FBlobHandle FBundleStorageClient::GetFragmentHandle(const FBlobHandle & BundleHandle,const FUtf8StringView & Fragment) const
```

AST · строки 229–241

```
231 Объявляет — int32 AmpIdx;
232 Если (Fragment.FindChar((UTF8CHAR)'&', AmpIdx))
234   Объявляет — TBlobHandle<FPacketHandleData> PacketHandle = MakeShared<FPacketHandleData>(const_cast<FStorageClient*>(static_cast<const FStorageClient*>(this))->AsShared(), BundleHandle, Fragment.Mid(0, AmpIdx));
235   Возвращает MakeShared<FExportHandleData>(PacketHandle, Fragment.Mid(AmpIdx + 1))
237 Иначе
239   Возвращает MakeShared<FPacketHandleData>(const_cast<FStorageClient*>(static_cast<const FStorageClient*>(this))->AsShared(), BundleHandle, Fragment)
```

<a id="sym-948631"></a>

## FFileStorageClient::FFileStorageClient

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 11 · function

```
FFileStorageClient::FFileStorageClient(std::filesystem::path InRootDir)
```

AST · строки 11–14

```
12 Инициализирует — : RootDir(std::move(InRootDir))
13 Пустое тело функции.
```

<a id="sym-948632"></a>

## FFileStorageClient::~FFileStorageClient

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 16 · function

```
FFileStorageClient::~FFileStorageClient()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-948633"></a>

## FFileStorageClient::ReadRefFromFile

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 20 · function

```
FBlobLocator FFileStorageClient::ReadRefFromFile(const std::filesystem::path & File)
```

AST · строки 20–28

```
22 Объявляет — std::ifstream Stream(File);
24 Объявляет — std::stringstream Buffer;
25 Операция — Buffer << Stream.rdbuf()
27 Возвращает FBlobLocator(FUtf8String(Buffer.str().c_str()))
```

<a id="sym-948634"></a>

## FFileStorageClient::WriteRefToFile

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 30 · function

```
void FFileStorageClient::WriteRefToFile(const std::filesystem::path & File,const FBlobLocator & Locator)
```

AST · строки 30–36

```
32 Объявляет — std::ofstream Stream(File);
34 Объявляет — const FUtf8String& Path = Locator.GetPath();
35 Вызывает Stream.write((const char*)*Path, Path.Len())
```

<a id="sym-948635"></a>

## FFileStorageClient::GetBlobFile

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 38 · function

```
std::filesystem::path FFileStorageClient::GetBlobFile(const FBlobLocator & Locator) const
```

AST · строки 38–41

```
40 Возвращает RootDir / (std::string((const char*)*Locator.GetPath()) + ".blob")
```

<a id="sym-948636"></a>

## FFileStorageClient::GetRefFile

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 43 · function

```
std::filesystem::path FFileStorageClient::GetRefFile(const FRefName & Name) const
```

AST · строки 43–46

```
45 Возвращает RootDir / (std::string((const char*)*Name.GetText()) + ".ref")
```

<a id="sym-948637"></a>

## FFileStorageClient::AddAlias

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 48 · function

```
void FFileStorageClient::AddAlias(const char * Name,FBlobAlias Alias)
```

Передаёт управление FHordePlatform::NotSupported с аргументами "File storage client does not currently support aliases.". Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает FHordePlatform::NotSupported("File storage client does not currently support aliases.")
```

<a id="sym-948638"></a>

## FFileStorageClient::RemoveAlias

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 53 · function

```
void FFileStorageClient::RemoveAlias(const char * Name,FBlobHandle Handle)
```

Передаёт управление FHordePlatform::NotSupported с аргументами "File storage client does not currently support aliases.". Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает FHordePlatform::NotSupported("File storage client does not currently support aliases.")
```

<a id="sym-948639"></a>

## FFileStorageClient::FindAliases

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 58 · function

```
void FFileStorageClient::FindAliases(const char * Name,int MaxResults,TArray<FBlobAlias> & OutAliases)
```

Передаёт управление FHordePlatform::NotSupported с аргументами "File storage client does not currently support aliases.". Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает FHordePlatform::NotSupported("File storage client does not currently support aliases.")
```

<a id="sym-948640"></a>

## FFileStorageClient::DeleteRef

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 63 · function

```
bool FFileStorageClient::DeleteRef(const FRefName & Name)
```

AST · строки 63–72

```
65 Объявляет — std::filesystem::path File = GetRefFile(Name);
66 Если (std::filesystem::is_regular_file(std::filesystem::status(File)))
68   Вызывает std::filesystem::remove(File)
69   Возвращает true
71 Возвращает false
```

<a id="sym-948641"></a>

## FFileStorageClient::ReadRef

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 74 · function

```
FBlobHandle FFileStorageClient::ReadRef(const FRefName & Name,const FRefCacheTime & CacheTime) const
```

AST · строки 74–83

```
76 Объявляет — std::filesystem::path File = GetRefFile(Name);
77 Если (std::filesystem::is_regular_file(std::filesystem::status(File)))
79   Возвращает FBlobHandle()
82 Возвращает CreateHandle(ReadRefFromFile(File))
```

<a id="sym-948642"></a>

## FFileStorageClient::WriteRef

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 85 · function

```
void FFileStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Target,const FRefOptions & Options)
```

AST · строки 85–94

```
87 Объявляет — FBlobLocator Locator = Target->GetLocator();
89 Объявляет — std::filesystem::path File = GetRefFile(Name);
90 Вызывает std::filesystem::create_directory(File.parent_path())
92 Объявляет — std::ofstream Stream(File);
93 Операция — Stream << std::string((const char*)*Locator.GetPath())
```

<a id="sym-948643"></a>

## FFileStorageClient::ReadBlob

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 96 · function

```
FBlob FFileStorageClient::ReadBlob(const FBlobLocator & Locator) const
```

AST · строки 96–111

```
98 Объявляет — std::filesystem::path FileName = GetBlobFile(Locator);
100 Объявляет — std::ifstream Stream(FileName, std::ios::binary | std::ios::ate);
101 Вызывает check(Stream)
103 Объявляет — std::streampos Length = Stream.tellg();
104 Вызывает check(Length != std::streampos(-1))
105 Вызывает Stream.seekg(0, std::ios::beg)
107 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(Length);
108 Вызывает Stream.read((char*)Buffer.GetData(), Length)
110 Возвращает FBlob(FBlobType::Leaf, Buffer.MoveToShared(), TArray<FBlobHandle>())
```

<a id="sym-948644"></a>

## FFileStorageClient::WriteBlob

Source/Developer/Horde/Private/Storage/Clients/FileStorageClient.cpp, строка 113 · function

```
FBlobHandle FFileStorageClient::WriteBlob(const FUtf8StringView & BasePath,const FBlobType & Type,const TArrayView<FMemoryView> & Data,const TArrayView<FBlobHandle> & Imports)
```

AST · строки 113–128

```
115 Объявляет — FBlobLocator Locator = CreateLocator(BasePath);
117 Объявляет — std::filesystem::path FileName = GetBlobFile(Locator);
118 Вызывает std::filesystem::create_directories(FileName.parent_path())
120 Объявляет — std::ofstream Stream(FileName, std::ios::binary);
121 Перебор — for (FMemoryView& View : Data)
123   Вызывает Stream.write((const char*)View.GetData(), View.GetSize())
125 Вызывает Stream.close()
127 Возвращает CreateHandle(Locator)
```

<a id="sym-948645"></a>

## FKeyValueStorageClient::FHandleData::FHandleData

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 13 · function

```
FKeyValueStorageClient::FHandleData::FHandleData(FKeyValueStorageClient & InStorageClient,const FBlobLocator & InLocator)
```

AST · строки 13–18

```
14 Инициализирует — : StorageClient(InStorageClient) , Locator(InLocator)
17 Вызывает check(Locator.GetPath().Len() > 0)
```

<a id="sym-948646"></a>

## FKeyValueStorageClient::FHandleData::GetType

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 20 · function

```
const char * FKeyValueStorageClient::FHandleData::GetType() const
```

AST · строки 20–23

```
22 Возвращает "FKeyValueStorageClient::FHandleData"
```

<a id="sym-948647"></a>

## FKeyValueStorageClient::FHandleData::GetHashCode

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 25 · function

```
uint32 FKeyValueStorageClient::FHandleData::GetHashCode() const
```

Передаёт управление FHordePlatform::NotImplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
27 Вызывает FHordePlatform::NotImplemented()
```

<a id="sym-948648"></a>

## FKeyValueStorageClient::FHandleData::Equals

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 31 · function

```
bool FKeyValueStorageClient::FHandleData::Equals(const FBlobHandleData & Other) const
```

AST · строки 31–34

```
33 Возвращает Other.GetType() == GetType() && ((const FHandleData&)Other).Locator == Locator
```

<a id="sym-948649"></a>

## FKeyValueStorageClient::FHandleData::GetOuter

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 36 · function

```
FBlobHandle FKeyValueStorageClient::FHandleData::GetOuter() const
```

Возвращает результат FBlobHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FBlobHandle()
```

<a id="sym-948650"></a>

## FKeyValueStorageClient::FHandleData::Read

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 41 · function

```
FBlob FKeyValueStorageClient::FHandleData::Read() const
```

Возвращает результат StorageClient.ReadBlob с аргументами Locator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает StorageClient.ReadBlob(Locator)
```

<a id="sym-948651"></a>

## FKeyValueStorageClient::FHandleData::TryAppendIdentifier

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 46 · function

```
bool FKeyValueStorageClient::FHandleData::TryAppendIdentifier(FUtf8String & OutIdentifier) const
```

AST · строки 46–50

```
48 Обновляет OutIdentifier операцией += с Locator.GetPath()
49 Возвращает true
```

<a id="sym-948652"></a>

## FKeyValueStorageClient::CreateHandle

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 53 · function

```
FBlobHandle FKeyValueStorageClient::CreateHandle(const FBlobLocator & Locator) const
```

AST · строки 53–67

```
55 Объявляет — FBlobLocator BaseLocator;
56 Объявляет — FUtf8StringView Fragment;
58 Если (Locator.TryUnwrap(BaseLocator, Fragment))
60   Вызывает FHordePlatform::NotImplemented()
63 Иначе
65   Возвращает MakeShared<FHandleData>(const_cast<FKeyValueStorageClient&>(*this), Locator)
```

<a id="sym-948653"></a>

## FKeyValueStorageClient::CreateWriter

Source/Developer/Horde/Private/Storage/Clients/KeyValueStorageClient.cpp, строка 69 · function

```
TUniquePtr<FBlobWriter> FKeyValueStorageClient::CreateWriter(FUtf8String BasePath)
```

Передаёт управление FHordePlatform::NotImplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает FHordePlatform::NotImplemented()
```

<a id="sym-948654"></a>

## FMemoryStorageClient::FMemoryStorageClient

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 7 · function

```
FMemoryStorageClient::FMemoryStorageClient()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-948655"></a>

## FMemoryStorageClient::~FMemoryStorageClient

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 11 · function

```
FMemoryStorageClient::~FMemoryStorageClient()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-948656"></a>

## FMemoryStorageClient::AddAlias

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 15 · function

```
void FMemoryStorageClient::AddAlias(const char * Name,FBlobAlias Alias)
```

AST · строки 15–23

```
17 Объявляет — FBlobLocator Locator = Alias.Target->GetLocator();
19 Объявляет — FScopeLock Lock(&CriticalSection);
21 Объявляет — TArray<FBlobAlias>& AliasList = Aliases.Emplace(FUtf8String(Name), TArray<FBlobAlias>());
22 Вызывает AliasList.Add(MoveTemp(Alias))
```

<a id="sym-948657"></a>

## FMemoryStorageClient::RemoveAlias

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 25 · function

```
void FMemoryStorageClient::RemoveAlias(const char * Name,FBlobHandle Handle)
```

AST · строки 25–42

```
27 Объявляет — FScopeLock Lock(&CriticalSection);
29 Объявляет — TArray<FBlobAlias>* AliasList = Aliases.Find(Name);
30 Если (AliasList == nullptr)
32   Завершает вызов без значения
35 Объявляет — FBlobLocator locator = Handle->GetLocator();
36 Вызывает AliasList->RemoveAll([&Handle](const FBlobAlias& Alias) -> bool { return Alias.Target->Equals(*Handle); })
38 Если (AliasList->Num() == 0)
40   Вызывает Aliases.Remove(Name)
```

<a id="sym-948658"></a>

## FMemoryStorageClient::RemoveAlias::__anon68a657c80102

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 36 · function

```
bool FMemoryStorageClient::RemoveAlias::__anon68a657c80102(const FBlobAlias& Alias)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [&Handle]
36 Возвращает Alias.Target->Equals(*Handle)
```

<a id="sym-948659"></a>

## FMemoryStorageClient::FindAliases

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 44 · function

```
void FMemoryStorageClient::FindAliases(const char * Name,int MaxResults,TArray<FBlobAlias> & OutAliases)
```

AST · строки 44–55

```
46 Объявляет — FScopeLock Lock(&CriticalSection);
48 Вызывает OutAliases.Empty()
50 Объявляет — const TArray<FBlobAlias>* Result = Aliases.Find(Name);
51 Если (Result != nullptr)
53   Записывает в OutAliases значение *Result
```

<a id="sym-948660"></a>

## FMemoryStorageClient::DeleteRef

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 57 · function

```
bool FMemoryStorageClient::DeleteRef(const FRefName & Name)
```

AST · строки 57–60

```
59 Возвращает Refs.Remove(Name) > 0
```

<a id="sym-948661"></a>

## FMemoryStorageClient::ReadRef

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 62 · function

```
FBlobHandle FMemoryStorageClient::ReadRef(const FRefName & Name,const FRefCacheTime & CacheTime) const
```

AST · строки 62–75

```
64 Объявляет — FScopeLock Lock(&CriticalSection);
66 Объявляет — const FBlobLocator* Locator = Refs.Find(Name);
67 Если (Locator == nullptr)
69   Возвращает FBlobHandle()
71 Иначе
73   Возвращает CreateHandle(*Locator)
```

<a id="sym-948662"></a>

## FMemoryStorageClient::WriteRef

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 77 · function

```
void FMemoryStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Target,const FRefOptions & Options)
```

AST · строки 77–81

```
79 Объявляет — FScopeLock Lock(&CriticalSection);
80 Записывает в Refs[Name] значение Target->GetLocator()
```

<a id="sym-948663"></a>

## FMemoryStorageClient::ReadBlob

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 83 · function

```
FBlob FMemoryStorageClient::ReadBlob(const FBlobLocator & Locator) const
```

AST · строки 83–87

```
85 Объявляет — FScopeLock Lock(&CriticalSection);
86 Возвращает Blobs.FindChecked(Locator)
```

<a id="sym-948664"></a>

## FMemoryStorageClient::WriteBlob

Source/Developer/Horde/Private/Storage/Clients/MemoryStorageClient.cpp, строка 89 · function

```
FBlobHandle FMemoryStorageClient::WriteBlob(const FUtf8StringView & BasePath,const FBlobType & Type,const TArrayView<FMemoryView> & Data,const TArrayView<FBlobHandle> & Imports)
```

AST · строки 89–114

```
91 Объявляет — size_t Length = 0;
92 Перебор — for (const FMemoryView& View : Data)
94   Обновляет Length операцией += с View.GetSize()
97 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(Length);
99 Объявляет — uint8* Output = (uint8*)Buffer.GetData();
100 Перебор — for (const FMemoryView& View : Data)
102   Вызывает memcpy(Output, View.GetData(), View.GetSize())
103   Обновляет Output операцией += с View.GetSize()
106 Объявляет — FScopeLock Lock(&CriticalSection);
108 Объявляет — FBlobLocator Locator = CreateLocator(BasePath);
110 Объявляет — FBlob Blob(Type, Buffer.MoveToShared(), TArray<FBlobHandle>(Imports));
111 Вызывает Blobs.Emplace(Locator, MoveTemp(Blob))
113 Возвращает CreateHandle(Locator)
```

<a id="sym-948665"></a>

## FChunkNode::FChunkNode

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 13 · function

```
FChunkNode::FChunkNode()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-948666"></a>

## FChunkNode::FChunkNode

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 17 · function

```
FChunkNode::FChunkNode(TArray<FBlobHandleWithHash> InChildren,FSharedBufferView InData)
```

AST · строки 17–21

```
18 Инициализирует — : Children(MoveTemp(InChildren)) , Data(MoveTemp(InData))
20 Пустое тело функции.
```

<a id="sym-948667"></a>

## FChunkNode::~FChunkNode

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 23 · function

```
FChunkNode::~FChunkNode()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-948668"></a>

## FChunkNode::Read

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 27 · function

```
FChunkNode FChunkNode::Read(FBlob Blob)
```

AST · строки 27–43

```
29 Объявляет — FChunkNode Node;
31 Объявляет — const uint8* InputData = Blob.Data.GetPointer();
32 Цикл — for (int32 Idx = 0; Idx < Blob.References.Num(); Idx++)
34   Объявляет — FIoHash Hash;
35   Вызывает memcpy(&Hash, InputData, sizeof(FIoHash))
36   Обновляет InputData операцией += с sizeof(FIoHash) + 1
38   Вызывает Node.Children.Add(FBlobHandleWithHash(MoveTemp(Blob.References[Idx]), Hash))
41 Записывает в Node.Data значение Blob.Data.Slice(sizeof(FIoHash) * Blob.References.Num())
42 Возвращает MoveTemp(Node)
```

<a id="sym-948669"></a>

## FChunkNode::Write

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 45 · function

```
FBlobHandleWithHash FChunkNode::Write(FBlobWriter & Writer) const
```

AST · строки 45–48

```
47 Возвращает Write(Writer, Children, Data.GetView())
```

<a id="sym-948670"></a>

## FChunkNode::Write

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 50 · function

```
FBlobHandleWithHash FChunkNode::Write(FBlobWriter & Writer,const TArrayView<const FBlobHandleWithHash> & Children,FMemoryView Data)
```

AST · строки 50–73

```
52 Объявляет — int32 BufferSize = ((sizeof(FIoHash) + 1) * Children.Num()) + Data.GetSize();
53 Объявляет — uint8* Buffer = (uint8*)Writer.GetOutputBuffer(BufferSize);
55 Объявляет — uint8* NextData = (uint8*)Buffer;
56 Цикл — for (int32 Idx = 0; Idx < Children.Num(); Idx++)
58   Вызывает memcpy(NextData, &Children[Idx].Hash, sizeof(FIoHash))
59   Обновляет NextData операцией += с sizeof(FIoHash)
61   Записывает в *NextData значение 1
62   Операция — NextData++
64   Вызывает Writer.AddImport(Children[Idx].Handle)
66 Вызывает memcpy(NextData, Data.GetData(), Data.GetSize())
68 Объявляет — FIoHash Hash = FIoHash::HashBuffer(Buffer, BufferSize);
69 Вызывает Writer.Advance(BufferSize)
71 Объявляет — FBlobHandle Handle = Writer.CompleteBlob((Children.Num() == 0)? LeafBlobType : InteriorBlobType);
72 Возвращает FBlobHandleWithHash(MoveTemp(Handle), Hash)
```

<a id="sym-948671"></a>

## FChunkNodeReader::FChunkNodeReader

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 77 · function

```
FChunkNodeReader::FChunkNodeReader(FBlob Blob)
```

AST · строки 77–81

```
79 Вызывает Stack.Add(FStackEntry(MoveTemp(Blob)))
80 Вызывает Advance(0)
```

<a id="sym-948672"></a>

## FChunkNodeReader::FChunkNodeReader

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 83 · function

```
FChunkNodeReader::FChunkNodeReader(const FBlobHandle & Handle)
```

AST · строки 83–86

```
84 Инициализирует — : FChunkNodeReader(Handle->Read())
85 Пустое тело функции.
```

<a id="sym-948673"></a>

## FChunkNodeReader::~FChunkNodeReader

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 88 · function

```
FChunkNodeReader::~FChunkNodeReader()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-948674"></a>

## FChunkNodeReader::IsComplete

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 92 · function

```
bool FChunkNodeReader::IsComplete() const
```

AST · строки 92–95

```
94 Возвращает Stack.Num() == 0
```

<a id="sym-948675"></a>

## FChunkNodeReader::GetBuffer

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 97 · function

```
FMemoryView FChunkNodeReader::GetBuffer() const
```

AST · строки 97–107

```
99 Если (Stack.Num() == 0)
101   Возвращает FMemoryView()
104 Объявляет — const FStackEntry& StackTop = Stack.Top();
105 Объявляет — FMemoryView View = StackTop.Blob.Data.GetView();
106 Возвращает View.Mid(StackTop.Position)
```

<a id="sym-948676"></a>

## FChunkNodeReader::Advance

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 109 · function

```
void FChunkNodeReader::Advance(int32 Size)
```

AST · строки 109–137

```
111 Цикл с условием — while (Stack.Num() > 0)
113   Объявляет — FStackEntry& StackTop = Stack.Top();
115   Объявляет — FMemoryView Data = StackTop.Blob.Data.GetView();
116   Если (StackTop.Position == Data.GetSize())
118     Вызывает Stack.Pop()
120   Иначе
120     Если (StackTop.Position < sizeof(FIoHash) * StackTop.Blob.References.Num())
122       Объявляет — FBlobHandle ChildHandle = StackTop.Blob.References[StackTop.Position / sizeof(FIoHash)];
123       Обновляет StackTop.Position операцией += с sizeof(FIoHash)
124       Вызывает Stack.Add(FStackEntry(ChildHandle->Read()))
126     Иначе
126       Если (Size > 0)
128         Объявляет — size_t AdvanceSize = FMath::Min<size_t>(Size, Data.GetSize() - StackTop.Position);
129         Обновляет StackTop.Position операцией += с AdvanceSize
130         Обновляет Size операцией -= с AdvanceSize
132       Иначе
134         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-948677"></a>

## FChunkNodeReader::operator bool

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 139 · function

```
FChunkNodeReader::operator bool() const
```

Границы Ctags · строки 139–142

```
141 Возвращает !IsComplete()
```

<a id="sym-948678"></a>

## FChunkNodeWriter::FChunkNodeWriter

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 146 · function

```
FChunkNodeWriter::FChunkNodeWriter(FBlobWriter & InWriter,const FChunkingOptions & InOptions)
```

AST · строки 146–152

```
147 Инициализирует — : Writer(InWriter) , Options(InOptions) , Threshold((1LL << 32) / Options.TargetChunkSize) , NodeLength(0)
151 Пустое тело функции.
```

<a id="sym-948679"></a>

## FChunkNodeWriter::~FChunkNodeWriter

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 154 · function

```
FChunkNodeWriter::~FChunkNodeWriter()
```

AST · строки 154–156

```
155 Пустое тело функции.
```

<a id="sym-948680"></a>

## FChunkNodeWriter::Write

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 158 · function

```
void FChunkNodeWriter::Write(FMemoryView Data)
```

AST · строки 158–199

```
160 Вызывает StreamHasher.Update(Data)
162 Цикл с условием — while (Data.GetSize() > 0)
164   Объявляет — uint8* NodeBuffer = (uint8*)Writer.GetOutputBuffer(Options.MaxChunkSize);
167   Если (NodeLength < Options.MinChunkSize)
169     Объявляет — uint64 AppendLength = FMath::Min<uint64>(Options.MinChunkSize - NodeLength, Data.GetSize());
170     Вызывает memcpy(NodeBuffer + NodeLength, Data.GetData(), AppendLength)
171     Обновляет NodeLength операцией += с AppendLength
172     Записывает в Data значение Data.Mid(AppendLength)
175   Объявляет — const uint8* NextSpan = (const uint8*)Data.GetData();
178   Объявляет — int32 Idx = 0;
179   Цикл с условием — while (RollingHash.Get() > Threshold)
181     Если (Idx == Data.GetSize())
183       Вызывает memcpy(NodeBuffer + NodeLength, Data.GetData(), Data.GetSize())
184       Обновляет NodeLength операцией += с Data.GetSize()
185       Завершает вызов без значения
188     Записывает в NodeBuffer[NodeLength] значение NextSpan[Idx]
189     Вызывает RollingHash.Add(NextSpan[Idx])
190     Вызывает RollingHash.Sub(NodeBuffer[NodeLength - Options.MinChunkSize])
192     Операция — NodeLength++
193     Операция — Idx++
197   Вызывает WriteNode()
```

<a id="sym-948681"></a>

## FChunkNodeWriter::Flush

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 201 · function

```
FBlobHandleWithHash FChunkNodeWriter::Flush(FIoHash & OutStreamHash)
```

AST · строки 201–220

```
204 Если (NodeLength > 0 || Nodes.Num() == 0)
206   Вызывает WriteNode()
210 Записывает в OutStreamHash значение FIoHash(StreamHasher.Finalize())
213 Если (Nodes.Num() == 1)
215   Возвращает Nodes[0]
219 Возвращает FChunkNode::Write(Writer, Nodes, FMemoryView())
```

<a id="sym-948682"></a>

## FChunkNodeWriter::WriteNode

Source/Developer/Horde/Private/Storage/Nodes/ChunkNode.cpp, строка 222 · function

```
void FChunkNodeWriter::WriteNode()
```

AST · строки 222–236

```
225 Объявляет — uint8* NodeBuffer = (uint8*)Writer.GetOutputBuffer(NodeLength);
226 Объявляет — FIoHash NodeHash = FIoHash::HashBuffer(NodeBuffer, NodeLength);
227 Вызывает Writer.Advance(NodeLength)
230 Объявляет — FBlobHandle NodeHandle = Writer.CompleteBlob(FChunkNode::LeafBlobType);
231 Вызывает Nodes.Add(FBlobHandleWithHash(MoveTemp(NodeHandle), NodeHash))
234 Записывает в NodeLength значение 0
235 Вызывает RollingHash.Reset()
```

<a id="sym-948683"></a>

## FDirectoryEntry::FDirectoryEntry

Source/Developer/Horde/Private/Storage/Nodes/DirectoryEntry.cpp, строка 7 · function

```
FDirectoryEntry::FDirectoryEntry(FBlobHandle InTarget,const FIoHash & InTargetHash,FUtf8String InName,int64 InLength)
```

AST · строки 7–13

```
8 Инициализирует — : Target(MoveTemp(InTarget)) , TargetHash(InTargetHash) , Length(InLength) , Name(MoveTemp(InName))
12 Пустое тело функции.
```

<a id="sym-948684"></a>

## FDirectoryEntry::~FDirectoryEntry

Source/Developer/Horde/Private/Storage/Nodes/DirectoryEntry.cpp, строка 15 · function

```
FDirectoryEntry::~FDirectoryEntry()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-948685"></a>

## FDirectoryEntry::Read

Source/Developer/Horde/Private/Storage/Nodes/DirectoryEntry.cpp, строка 19 · function

```
FDirectoryEntry FDirectoryEntry::Read(FBlobReader & Reader)
```

AST · строки 19–28

```
21 Объявляет — FBlobHandle Target = Reader.ReadImport();
22 Объявляет — FIoHash TargetHash = ReadIoHash(Reader);
24 Объявляет — int64 Length = (int64)ReadUnsignedVarInt(Reader);
25 Объявляет — FUtf8String Name = ReadString(Reader);
27 Возвращает FDirectoryEntry(MoveTemp(Target), TargetHash, MoveTemp(Name), Length)
```

<a id="sym-948686"></a>

## FDirectoryEntry::Write

Source/Developer/Horde/Private/Storage/Nodes/DirectoryEntry.cpp, строка 30 · function

```
void FDirectoryEntry::Write(FBlobWriter & Writer) const
```

AST · строки 30–37

```
32 Вызывает Writer.AddImport(Target)
33 Вызывает WriteIoHash(Writer, TargetHash)
35 Вызывает WriteUnsignedVarInt(Writer, Length)
36 Вызывает WriteString(Writer, Name)
```

<a id="sym-948687"></a>

## FDirectoryNode::FDirectoryNode

Source/Developer/Horde/Private/Storage/Nodes/DirectoryNode.cpp, строка 11 · function

```
FDirectoryNode::FDirectoryNode(EDirectoryFlags InFlags)
```

AST · строки 11–14

```
12 Инициализирует — : Flags(InFlags)
13 Пустое тело функции.
```

<a id="sym-948688"></a>

## FDirectoryNode::~FDirectoryNode

Source/Developer/Horde/Private/Storage/Nodes/DirectoryNode.cpp, строка 16 · function

```
FDirectoryNode::~FDirectoryNode()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-948689"></a>

## FDirectoryNode::Read

Source/Developer/Horde/Private/Storage/Nodes/DirectoryNode.cpp, строка 20 · function

```
FDirectoryNode FDirectoryNode::Read(const FBlob & Blob)
```

AST · строки 20–44

```
22 Объявляет — FBlobReader Reader(Blob);
24 Объявляет — EDirectoryFlags Flags = (EDirectoryFlags)ReadUnsignedVarInt(Reader);
25 Объявляет — FDirectoryNode Directory(Flags);
27 Объявляет — int32 FileCount = (int32)ReadUnsignedVarInt(Reader);
28 Цикл — for (int32 Idx = 0; Idx < FileCount; Idx++)
30   Объявляет — FFileEntry Entry = FFileEntry::Read(Reader);
31   Объявляет — FUtf8String Name = Entry.Name;
32   Вызывает Directory.NameToFile.Emplace(MoveTemp(Name), MoveTemp(Entry))
35 Объявляет — int32 DirectoryCount = (int32)ReadUnsignedVarInt(Reader);
36 Цикл — for (int32 Idx = 0; Idx < DirectoryCount; Idx++)
38   Объявляет — FDirectoryEntry Entry = FDirectoryEntry::Read(Reader);
39   Объявляет — FUtf8String Name = Entry.Name;
40   Вызывает Directory.NameToDirectory.Emplace(MoveTemp(Name), MoveTemp(Entry))
43 Возвращает Directory
```

<a id="sym-948690"></a>

## FDirectoryNode::Write

Source/Developer/Horde/Private/Storage/Nodes/DirectoryNode.cpp, строка 46 · function

```
FBlobHandle FDirectoryNode::Write(FBlobWriter & Writer) const
```

AST · строки 46–63

```
48 Вызывает WriteUnsignedVarInt(Writer, (int64)Flags)
50 Вызывает WriteUnsignedVarInt(Writer, NameToFile.Num())
51 Цикл — for(TMap<FUtf8String, FFileEntry>::TConstIterator Iter(NameToFile); Iter; ++Iter)
53   Вызывает Iter.Value().Write(Writer)
56 Вызывает WriteUnsignedVarInt(Writer, NameToDirectory.Num())
57 Цикл — for (TMap<FUtf8String, FDirectoryEntry>::TConstIterator Iter(NameToDirectory); Iter; ++Iter)
59   Вызывает Iter.Value().Write(Writer)
62 Возвращает Writer.CompleteBlob(BlobType)
```

<a id="sym-948691"></a>

## FFileEntry::FFileEntry

Source/Developer/Horde/Private/Storage/Nodes/FileEntry.cpp, строка 9 · function

```
FFileEntry::FFileEntry(FBlobHandleWithHash InTarget,FUtf8String InName,EFileEntryFlags InFlags,int64 InLength,const FIoHash & InHash,FSharedBufferView InCustomData)
```

AST · строки 9–16

```
10 Инициализирует — : Target(MoveTemp(InTarget)) , Name(MoveTemp(InName)) , Flags(InFlags) , Length(InLength) , Hash(InHash) , CustomData(MoveTemp(InCustomData))
16 Пустое тело функции.
```

<a id="sym-948692"></a>

## FFileEntry::~FFileEntry

Source/Developer/Horde/Private/Storage/Nodes/FileEntry.cpp, строка 18 · function

```
FFileEntry::~FFileEntry()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-948693"></a>

## FFileEntry::Read

Source/Developer/Horde/Private/Storage/Nodes/FileEntry.cpp, строка 21 · function

```
FFileEntry FFileEntry::Read(FBlobReader & Reader)
```

AST · строки 21–43

```
23 Объявляет — FBlobHandleWithHash Target = ReadBlobHandleWithHash(Reader);
24 Если (Reader.GetVersion() >= 2)
26   Вызывает ReadUnsignedVarInt(Reader)
29 Объявляет — FUtf8String Name = ReadString(Reader);
30 Объявляет — EFileEntryFlags Flags = (EFileEntryFlags)ReadUnsignedVarInt(Reader);
31 Объявляет — int64 Length = (int64)ReadUnsignedVarInt(Reader);
32 Объявляет — FIoHash Hash = ReadIoHash(Reader);
34 Объявляет — FSharedBufferView CustomData;
35 Если (EnumHasAnyFlags(Flags, EFileEntryFlags::HasCustomData))
37   Вызывает FHordePlatform::NotImplemented()
42 Возвращает FFileEntry(MoveTemp(Target), MoveTemp(Name), Flags, Length, Hash, MoveTemp(CustomData))
```

<a id="sym-948694"></a>

## FFileEntry::Write

Source/Developer/Horde/Private/Storage/Nodes/FileEntry.cpp, строка 45 · function

```
void FFileEntry::Write(FBlobWriter & Writer) const
```

AST · строки 45–61

```
47 Вызывает WriteBlobHandleWithHash(Writer, Target)
49 Объявляет — EFileEntryFlags WriteFlags = Flags;
51 Вызывает WriteString(Writer, Name)
52 Вызывает WriteUnsignedVarInt(Writer, (int)WriteFlags)
53 Вызывает WriteUnsignedVarInt(Writer, Length)
54 Вызывает WriteIoHash(Writer, Hash)
56 Если (EnumHasAnyFlags(WriteFlags, EFileEntryFlags::HasCustomData))
58   Вызывает FHordePlatform::NotImplemented()
```

<a id="sym-948695"></a>

## FRefName::FRefName

Source/Developer/Horde/Private/Storage/RefName.cpp, строка 5 · function

```
FRefName::FRefName(FUtf8String InText)
```

AST · строки 5–8

```
6 Инициализирует — : Text(MoveTemp(InText))
7 Пустое тело функции.
```

<a id="sym-948696"></a>

## FRefName::~FRefName

Source/Developer/Horde/Private/Storage/RefName.cpp, строка 9 · function

```
FRefName::~FRefName()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-948697"></a>

## FRefName::GetText

Source/Developer/Horde/Private/Storage/RefName.cpp, строка 13 · function

```
const FUtf8String & FRefName::GetText() const
```

Границы Ctags · строки 13–16

```
15 Возвращает Text
```

<a id="sym-948698"></a>

## FRefName::operator ==

Source/Developer/Horde/Private/Storage/RefName.cpp, строка 18 · function

```
bool FRefName::operator ==(const FRefName & Other) const
```

Возвращает результат Text.Equals с аргументами Other.Text, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Text.Equals(Other.Text, ESearchCase::CaseSensitive)
```

<a id="sym-948699"></a>

## FRefName::operator !=

Source/Developer/Horde/Private/Storage/RefName.cpp, строка 23 · function

```
bool FRefName::operator !=(const FRefName & Other) const
```

AST · строки 23–26

```
25 Возвращает !(*this == Other)
```

<a id="sym-948700"></a>

## GetTypeHash

Source/Developer/Horde/Private/Storage/RefName.cpp, строка 28 · function

```
uint32 GetTypeHash(const FRefName & RefName)
```

Возвращает результат GetTypeHash с аргументами RefName.Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetTypeHash(RefName.Text)
```

<a id="sym-948701"></a>

## FRefOptions::FRefOptions

Source/Developer/Horde/Private/Storage/RefOptions.cpp, строка 7 · function

```
FRefOptions::FRefOptions()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-948702"></a>

## FRefCacheTime::FRefCacheTime

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 7 · function

```
FRefCacheTime::FRefCacheTime()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-948703"></a>

## FRefCacheTime::FRefCacheTime

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 11 · function

```
FRefCacheTime::FRefCacheTime(FTimespan InMaxAge)
```

AST · строки 11–14

```
12 Инициализирует — : Time(FDateTime::UtcNow() - InMaxAge)
13 Пустое тело функции.
```

<a id="sym-948704"></a>

## FRefCacheTime::FRefCacheTime

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 16 · function

```
FRefCacheTime::FRefCacheTime(FDateTime InTime)
```

AST · строки 16–19

```
17 Инициализирует — : Time(InTime)
18 Пустое тело функции.
```

<a id="sym-948705"></a>

## FStorageClient::~FStorageClient

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 23 · function

```
FStorageClient::~FStorageClient()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-948706"></a>

## FStorageClient::WriteRef

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 27 · function

```
void FStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Handle)
```

Передаёт управление WriteRef с аргументами Name, Handle, FRefOptions::Default. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает WriteRef(Name, Handle, FRefOptions::Default)
```

<a id="sym-948707"></a>

## FStorageClient::CreateLocator

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 32 · function

```
FBlobLocator FStorageClient::CreateLocator(const FUtf8StringView & BasePath)
```

AST · строки 32–45

```
34 Объявляет — FUtf8String Path(BasePath);
35 Если (Path.Len() > 0 && !Path.EndsWith("/", ESearchCase::CaseSensitive))
37   Обновляет Path операцией += с "/"
40 Объявляет — char Name[128];
41 Вызывает FHordePlatform::CreateUniqueIdentifier(Name, sizeof(Name) / sizeof(Name[0]))
42 Обновляет Path операцией += с Name
44 Возвращает FBlobLocator(MoveTemp(Path))
```

<a id="sym-948708"></a>

## FBlobAlias::FBlobAlias

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 49 · function

```
FBlobAlias::FBlobAlias(FBlobHandle InTarget,int InRank,FSharedBufferView InData)
```

AST · строки 49–54

```
50 Инициализирует — : Target(MoveTemp(InTarget)) , Rank(InRank) , Data(std::move(InData))
53 Пустое тело функции.
```

<a id="sym-948709"></a>

## FBlobAlias::~FBlobAlias

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 56 · function

```
FBlobAlias::~FBlobAlias()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-948710"></a>

## FAliasInfo::FAliasInfo

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 62 · function

```
FAliasInfo::FAliasInfo(FUtf8String InName,int InRank)
```

AST · строки 62–66

```
63 Инициализирует — : Name(MoveTemp(InName)) , Rank(InRank)
65 Пустое тело функции.
```

<a id="sym-948711"></a>

## FAliasInfo::FAliasInfo

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 68 · function

```
FAliasInfo::FAliasInfo(FUtf8String InName,int InRank,FSharedBufferView InData)
```

AST · строки 68–73

```
69 Инициализирует — : Name(MoveTemp(InName)) , Rank(InRank) , Data(MoveTemp(InData))
72 Пустое тело функции.
```

<a id="sym-948712"></a>

## FAliasInfo::~FAliasInfo

Source/Developer/Horde/Private/Storage/StorageClient.cpp, строка 75 · function

```
FAliasInfo::~FAliasInfo()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-948713"></a>

## FAgentMessageChannel::FAgentMessageChannel

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 96 · prototype

```
FAgentMessageChannel::FAgentMessageChannel(TSharedPtr<FComputeChannel> InChannel)
```

[Разбор связанной реализации](symbols-0949.md#sym-948115)

<a id="sym-948714"></a>

## FAgentMessageChannel::~FAgentMessageChannel

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 97 · prototype

```
FAgentMessageChannel::~FAgentMessageChannel()
```

[Разбор связанной реализации](symbols-0949.md#sym-948116)

<a id="sym-948715"></a>

## FAgentMessageChannel::Close

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 102 · prototype

```
void FAgentMessageChannel::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948117)

Комментарий исходника

```
Closes the remote message loop
```

<a id="sym-948716"></a>

## FAgentMessageChannel::Ping

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 105 · prototype

```
void FAgentMessageChannel::Ping()
```

[Разбор связанной реализации](symbols-0949.md#sym-948118)

Комментарий исходника

```
Sends a ping message to the remote
```

<a id="sym-948717"></a>

## FAgentMessageChannel::Exception

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 108 · prototype

```
void FAgentMessageChannel::Exception(const char * Description,const char * Trace)
```

[Разбор связанной реализации](symbols-0949.md#sym-948119)

Комментарий исходника

```
Sends an exception response to the remote
```

<a id="sym-948718"></a>

## FAgentMessageChannel::Fork

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 111 · prototype

```
void FAgentMessageChannel::Fork(int ChannelId,int BufferSize)
```

[Разбор связанной реализации](symbols-0949.md#sym-948120)

Комментарий исходника

```
Requests that the remote message loop be forked
```

<a id="sym-948719"></a>

## FAgentMessageChannel::Attach

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 114 · prototype

```
void FAgentMessageChannel::Attach()
```

[Разбор связанной реализации](symbols-0949.md#sym-948121)

Комментарий исходника

```
Notifies the remote that a buffer has been attached
```

<a id="sym-948720"></a>

## FAgentMessageChannel::UploadFiles

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 117 · prototype

```
void FAgentMessageChannel::UploadFiles(const char * Path,const char * Locator)
```

[Разбор связанной реализации](symbols-0949.md#sym-948122)

Комментарий исходника

```
Extracts a bundle containing files to a particular path
```

<a id="sym-948721"></a>

## FAgentMessageChannel::DeleteFiles

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 120 · prototype

```
void FAgentMessageChannel::DeleteFiles(const char * const * Paths,size_t Count)
```

[Разбор связанной реализации](symbols-0949.md#sym-948123)

Комментарий исходника

```
Deletes files matching a set of wildcards
```

<a id="sym-948722"></a>

## FAgentMessageChannel::Execute

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 123 · prototype

```
void FAgentMessageChannel::Execute(const char * Exe,const char * const * Args,size_t NumArgs,const char * WorkingDir,const char * const * EnvVars,size_t NumEnvVars,EExecuteProcessFlags Flags)
```

[Разбор связанной реализации](symbols-0949.md#sym-948124)

Комментарий исходника

```
Executes a process on the remote machine
```

<a id="sym-948723"></a>

## FAgentMessageChannel::Blob

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 126 · prototype

```
void FAgentMessageChannel::Blob(const unsigned char * Data,size_t Length)
```

[Разбор связанной реализации](symbols-0949.md#sym-948125)

Комментарий исходника

```
Writes a blob requested by the remote
```

<a id="sym-948724"></a>

## FAgentMessageChannel::Xor

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 129 · prototype

```
void FAgentMessageChannel::Xor(const unsigned char * Data,size_t Length,unsigned char Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948126)

Комментарий исходника

```
Send a message to request that a byte string be xor'ed with a particular value
```

<a id="sym-948725"></a>

## FAgentMessageChannel::ReadResponse

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 134 · prototype

```
EAgentMessageType FAgentMessageChannel::ReadResponse(int32 TimeoutMS=-1,bool * bOutTimedOut=nullptr)
```

[Разбор связанной реализации](symbols-0949.md#sym-948127)

Комментарий исходника

```
Reads a response from the remote. Other Read methods can be used to access response data.
```

<a id="sym-948726"></a>

## FAgentMessageChannel::GetResponseData

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 137 · function

```
const void * FAgentMessageChannel::GetResponseData() const
```

AST · строки 137–137

```
137 Возвращает ResponseData
```

<a id="sym-948727"></a>

## FAgentMessageChannel::GetResponseSize

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 140 · function

```
size_t FAgentMessageChannel::GetResponseSize() const
```

AST · строки 140–140

```
140 Возвращает ResponseLength
```

<a id="sym-948728"></a>

## FAgentMessageChannel::ReadException

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 143 · prototype

```
void FAgentMessageChannel::ReadException(AgentMessage::FException & Ex)
```

[Разбор связанной реализации](symbols-0949.md#sym-948128)

Комментарий исходника

```
Reads an exception response
```

<a id="sym-948729"></a>

## FAgentMessageChannel::ReadExecuteResult

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 146 · prototype

```
int FAgentMessageChannel::ReadExecuteResult()
```

[Разбор связанной реализации](symbols-0949.md#sym-948129)

Комментарий исходника

```
Reads the result from executing a process
```

<a id="sym-948730"></a>

## FAgentMessageChannel::ReadBlobRequest

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 149 · prototype

```
void FAgentMessageChannel::ReadBlobRequest(AgentMessage::FBlobRequest & Ex)
```

[Разбор связанной реализации](symbols-0949.md#sym-948130)

Комментарий исходника

```
Reads a blob request message
```

<a id="sym-948731"></a>

## FAgentMessageChannel::CreateMessage

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 164 · prototype

```
void FAgentMessageChannel::CreateMessage(EAgentMessageType Type,size_t MaxLength)
```

[Разбор связанной реализации](symbols-0949.md#sym-948131)

<a id="sym-948732"></a>

## FAgentMessageChannel::FlushMessage

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 165 · prototype

```
void FAgentMessageChannel::FlushMessage()
```

[Разбор связанной реализации](symbols-0949.md#sym-948132)

<a id="sym-948733"></a>

## FAgentMessageChannel::WriteInt32

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 167 · prototype

```
void FAgentMessageChannel::WriteInt32(int Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948133)

<a id="sym-948734"></a>

## FAgentMessageChannel::ReadInt32

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 168 · prototype

```
int FAgentMessageChannel::ReadInt32(const unsigned char ** Pos)
```

[Разбор связанной реализации](symbols-0949.md#sym-948134)

<a id="sym-948735"></a>

## FAgentMessageChannel::WriteFixedLengthBytes

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 170 · prototype

```
void FAgentMessageChannel::WriteFixedLengthBytes(const unsigned char * Data,size_t Length)
```

[Разбор связанной реализации](symbols-0949.md#sym-948135)

<a id="sym-948736"></a>

## FAgentMessageChannel::ReadFixedLengthBytes

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 171 · prototype

```
const unsigned char * FAgentMessageChannel::ReadFixedLengthBytes(const unsigned char ** Pos,size_t Length)
```

[Разбор связанной реализации](symbols-0949.md#sym-948136)

<a id="sym-948737"></a>

## FAgentMessageChannel::MeasureUnsignedVarInt

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 173 · prototype

```
size_t FAgentMessageChannel::MeasureUnsignedVarInt(size_t Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948137)

<a id="sym-948738"></a>

## FAgentMessageChannel::WriteUnsignedVarInt

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 174 · prototype

```
void FAgentMessageChannel::WriteUnsignedVarInt(size_t Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948138)

<a id="sym-948739"></a>

## FAgentMessageChannel::ReadUnsignedVarInt

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 175 · prototype

```
size_t FAgentMessageChannel::ReadUnsignedVarInt(const unsigned char ** Pos)
```

[Разбор связанной реализации](symbols-0949.md#sym-948139)

<a id="sym-948740"></a>

## FAgentMessageChannel::MeasureString

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 177 · prototype

```
size_t FAgentMessageChannel::MeasureString(const char * Text) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948140)

<a id="sym-948741"></a>

## FAgentMessageChannel::WriteString

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 178 · prototype

```
void FAgentMessageChannel::WriteString(const char * Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948141)

<a id="sym-948742"></a>

## FAgentMessageChannel::WriteString

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 179 · prototype

```
void FAgentMessageChannel::WriteString(const std::string_view & Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948142)

<a id="sym-948743"></a>

## FAgentMessageChannel::ReadString

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 180 · prototype

```
FUtf8StringView FAgentMessageChannel::ReadString(const unsigned char ** Pos)
```

[Разбор связанной реализации](symbols-0949.md#sym-948143)

<a id="sym-948744"></a>

## FAgentMessageChannel::WriteOptionalString

Source/Developer/Horde/Public/Compute/AgentMessage.h, строка 182 · prototype

```
void FAgentMessageChannel::WriteOptionalString(const char * Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948144)

<a id="sym-948745"></a>

## FComputeBuffer::FComputeBuffer

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 46 · prototype

```
FComputeBuffer::FComputeBuffer()
```

[Разбор связанной реализации](symbols-0949.md#sym-948211)

<a id="sym-948746"></a>

## FComputeBuffer::FComputeBuffer

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 47 · prototype

```
FComputeBuffer::FComputeBuffer(const FComputeBuffer & Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948212)

<a id="sym-948747"></a>

## FComputeBuffer::FComputeBuffer

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 48 · prototype

```
FComputeBuffer::FComputeBuffer(FComputeBuffer && Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948213)

<a id="sym-948748"></a>

## FComputeBuffer::~FComputeBuffer

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 49 · prototype

```
FComputeBuffer::~FComputeBuffer()
```

[Разбор связанной реализации](symbols-0949.md#sym-948214)

<a id="sym-948749"></a>

## FComputeBuffer::operator =

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 51 · prototype

```
FComputeBuffer & FComputeBuffer::operator =(const FComputeBuffer & Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948215)

<a id="sym-948750"></a>

## FComputeBuffer::operator =

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 52 · prototype

```
FComputeBuffer & FComputeBuffer::operator =(FComputeBuffer && Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948216)

<a id="sym-948751"></a>

## FComputeBuffer::CreateNew

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 55 · prototype

```
bool FComputeBuffer::CreateNew(const FParams & Params)
```

[Разбор связанной реализации](symbols-0949.md#sym-948217)

Комментарий исходника

```
Creates a new buffer
```

<a id="sym-948752"></a>

## FComputeBuffer::OpenExisting

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 58 · prototype

```
bool FComputeBuffer::OpenExisting(const char * Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948218)

Комментарий исходника

```
Opens an existing shared memory buffer (typically from handles created in another process)
```

<a id="sym-948753"></a>

## FComputeBuffer::Close

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 61 · prototype

```
void FComputeBuffer::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948219)

Комментарий исходника

```
Close the current buffer and release all allocated resources
```

<a id="sym-948754"></a>

## FComputeBuffer::IsValid

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 64 · function

```
bool FComputeBuffer::IsValid() const
```

Результат определяет оператор != для левого операнда Detail и правого операнда nullptr.

AST · строки 64–64

```
64 Возвращает Detail != nullptr
```

<a id="sym-948755"></a>

## FComputeBuffer::CreateReader

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 67 · prototype

```
FComputeBufferReader FComputeBuffer::CreateReader()
```

[Разбор связанной реализации](symbols-0949.md#sym-948220)

Комментарий исходника

```
Creates a new reader for this buffer
```

<a id="sym-948756"></a>

## FComputeBuffer::CreateWriter

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 70 · prototype

```
FComputeBufferWriter FComputeBuffer::CreateWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948221)

Комментарий исходника

```
Creates a new writer for this buffer
```

<a id="sym-948757"></a>

## FComputeBuffer::GetName

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 77 · prototype

```
const char * FComputeBuffer::GetName() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948222)

<a id="sym-948758"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 86 · prototype

```
FComputeBufferReader::FComputeBufferReader()
```

[Разбор связанной реализации](symbols-0949.md#sym-948223)

<a id="sym-948759"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 87 · prototype

```
FComputeBufferReader::FComputeBufferReader(const FComputeBufferReader & Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948224)

<a id="sym-948760"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 88 · prototype

```
FComputeBufferReader::FComputeBufferReader(FComputeBufferReader && Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948225)

<a id="sym-948761"></a>

## FComputeBufferReader::~FComputeBufferReader

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 89 · prototype

```
FComputeBufferReader::~FComputeBufferReader()
```

[Разбор связанной реализации](symbols-0949.md#sym-948226)

<a id="sym-948762"></a>

## FComputeBufferReader::operator =

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 91 · prototype

```
FComputeBufferReader & FComputeBufferReader::operator =(const FComputeBufferReader & Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948227)

<a id="sym-948763"></a>

## FComputeBufferReader::operator =

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 92 · prototype

```
FComputeBufferReader & FComputeBufferReader::operator =(FComputeBufferReader && Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948228)

<a id="sym-948764"></a>

## FComputeBufferReader::Close

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 95 · prototype

```
void FComputeBufferReader::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948229)

Комментарий исходника

```
Closes the handle to the underlying reader instance, resetting this instance back to empty
```

<a id="sym-948765"></a>

## FComputeBufferReader::Detach

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 98 · prototype

```
void FComputeBufferReader::Detach()
```

[Разбор связанной реализации](symbols-0949.md#sym-948230)

Комментарий исходника

```
Detaches this reader from the buffer, causing all pending and subsequent reads to return immediately.
```

<a id="sym-948766"></a>

## FComputeBufferReader::IsValid

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 101 · function

```
bool FComputeBufferReader::IsValid() const
```

Результат определяет оператор != для левого операнда Detail и правого операнда nullptr.

AST · строки 101–101

```
101 Возвращает Detail != nullptr
```

<a id="sym-948767"></a>

## FComputeBufferReader::IsComplete

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 104 · prototype

```
bool FComputeBufferReader::IsComplete() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948231)

Комментарий исходника

```
Test whether the buffer has finished being written to (ie. MarkComplete() has been called by the writer) and all data has been read from it.
```

<a id="sym-948768"></a>

## FComputeBufferReader::AdvanceReadPosition

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 107 · prototype

```
void FComputeBufferReader::AdvanceReadPosition(size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948232)

Комментарий исходника

```
Move the read cursor forwards by the given number of bytes
```

<a id="sym-948769"></a>

## FComputeBufferReader::GetMaxReadSize

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 110 · prototype

```
size_t FComputeBufferReader::GetMaxReadSize() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948233)

Комментарий исходника

```
Gets the amount of data that is ready to be read from a contiguous block of memory.
```

<a id="sym-948770"></a>

## FComputeBufferReader::Read

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 113 · prototype

```
size_t FComputeBufferReader::Read(void * Buffer,size_t MaxSize,int TimeoutMs=-1,bool * bOutTimedOut=nullptr)
```

[Разбор связанной реализации](symbols-0949.md#sym-948234)

Комментарий исходника

```
Reads data into the given buffer
```

<a id="sym-948771"></a>

## FComputeBufferReader::WaitToRead

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 117 · prototype

```
const unsigned char * FComputeBufferReader::WaitToRead(size_t MinSize,int TimeoutMs=-1,bool * bOutTimedOut=nullptr)
```

[Разбор связанной реализации](symbols-0949.md#sym-948235)

Комментарий исходника

```
Waits until the given amount of data has been read, and returns a pointer to it. Returns nullptr if the timeout expires, or
if the requested amount of data is not in a contiguous block of memory.
```

<a id="sym-948772"></a>

## FComputeBufferReader::FComputeBufferReader

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 128 · prototype

```
FComputeBufferReader::FComputeBufferReader(FComputeBufferDetail * Detail,int ReaderIdx)
```

[Разбор связанной реализации](symbols-0949.md#sym-948236)

<a id="sym-948773"></a>

## FComputeBufferReader::GetName

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 129 · prototype

```
const char * FComputeBufferReader::GetName() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948237)

<a id="sym-948774"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 138 · prototype

```
FComputeBufferWriter::FComputeBufferWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948238)

<a id="sym-948775"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 139 · prototype

```
FComputeBufferWriter::FComputeBufferWriter(const FComputeBufferWriter & Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948239)

<a id="sym-948776"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 140 · prototype

```
FComputeBufferWriter::FComputeBufferWriter(FComputeBufferWriter && Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948240)

<a id="sym-948777"></a>

## FComputeBufferWriter::~FComputeBufferWriter

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 141 · prototype

```
FComputeBufferWriter::~FComputeBufferWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948241)

<a id="sym-948778"></a>

## FComputeBufferWriter::operator =

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 143 · prototype

```
FComputeBufferWriter & FComputeBufferWriter::operator =(const FComputeBufferWriter & Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948242)

<a id="sym-948779"></a>

## FComputeBufferWriter::operator =

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 144 · prototype

```
FComputeBufferWriter & FComputeBufferWriter::operator =(FComputeBufferWriter && Other)
```

[Разбор связанной реализации](symbols-0949.md#sym-948243)

<a id="sym-948780"></a>

## FComputeBufferWriter::Close

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 147 · prototype

```
void FComputeBufferWriter::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948244)

Комментарий исходника

```
Closes the handle to the underlying writer instance, resetting this instance back to empty
```

<a id="sym-948781"></a>

## FComputeBufferWriter::IsValid

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 150 · function

```
bool FComputeBufferWriter::IsValid() const
```

Результат определяет оператор != для левого операнда Detail и правого операнда nullptr.

AST · строки 150–150

```
150 Возвращает Detail != nullptr
```

<a id="sym-948782"></a>

## FComputeBufferWriter::MarkComplete

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 153 · prototype

```
void FComputeBufferWriter::MarkComplete()
```

[Разбор связанной реализации](symbols-0949.md#sym-948245)

Комментарий исходника

```
Signal that we've finished writing to this buffer
```

<a id="sym-948783"></a>

## FComputeBufferWriter::AdvanceWritePosition

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 156 · prototype

```
void FComputeBufferWriter::AdvanceWritePosition(size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948246)

Комментарий исходника

```
Move the write cursor forward by the given number of bytes
```

<a id="sym-948784"></a>

## FComputeBufferWriter::GetMaxWriteSize

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 159 · prototype

```
size_t FComputeBufferWriter::GetMaxWriteSize() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948247)

Комментарий исходника

```
Gets the length of the current write buffer.
```

<a id="sym-948785"></a>

## FComputeBufferWriter::GetChunkMaxLength

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 162 · prototype

```
size_t FComputeBufferWriter::GetChunkMaxLength() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948248)

Комментарий исходника

```
Get the max length of a chunk.
```

<a id="sym-948786"></a>

## FComputeBufferWriter::Write

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 165 · prototype

```
size_t FComputeBufferWriter::Write(const void * Buffer,size_t MaxSize,int TimeoutMs=-1)
```

[Разбор связанной реализации](symbols-0949.md#sym-948249)

Комментарий исходника

```
Writes data into the compute buffer
```

<a id="sym-948787"></a>

## FComputeBufferWriter::WaitToWrite

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 169 · prototype

```
unsigned char * FComputeBufferWriter::WaitToWrite(size_t MinSize,int TimeoutMs=-1)
```

[Разбор связанной реализации](symbols-0949.md#sym-948250)

Комментарий исходника

```
Waits until a write buffer of the requested size is available, and returns a pointer to it. Returns nullptr if the
timeout expires before enough data has been flushed to return a buffer of the given length.
```

<a id="sym-948788"></a>

## FComputeBufferWriter::FComputeBufferWriter

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 177 · prototype

```
FComputeBufferWriter::FComputeBufferWriter(FComputeBufferDetail * Detail)
```

[Разбор связанной реализации](symbols-0949.md#sym-948251)

<a id="sym-948789"></a>

## FComputeBufferWriter::GetName

Source/Developer/Horde/Public/Compute/ComputeBuffer.h, строка 178 · prototype

```
const char * FComputeBufferWriter::GetName() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948252)

<a id="sym-948790"></a>

## FComputeChannel::FComputeChannel

Source/Developer/Horde/Public/Compute/ComputeChannel.h, строка 22 · prototype

```
FComputeChannel::FComputeChannel()
```

[Разбор связанной реализации](symbols-0949.md#sym-948253)

<a id="sym-948791"></a>

## FComputeChannel::FComputeChannel

Source/Developer/Horde/Public/Compute/ComputeChannel.h, строка 23 · prototype

```
FComputeChannel::FComputeChannel(FComputeBufferReader InReader,FComputeBufferWriter InWriter)
```

[Разбор связанной реализации](symbols-0949.md#sym-948254)

<a id="sym-948792"></a>

## FComputeChannel::~FComputeChannel

Source/Developer/Horde/Public/Compute/ComputeChannel.h, строка 24 · prototype

```
FComputeChannel::~FComputeChannel()
```

[Разбор связанной реализации](symbols-0949.md#sym-948255)

<a id="sym-948793"></a>

## FComputeChannel::IsValid

Source/Developer/Horde/Public/Compute/ComputeChannel.h, строка 27 · prototype

```
bool FComputeChannel::IsValid() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948256)

Комментарий исходника

```
Tests whether the channel is valid
```

<a id="sym-948794"></a>

## FComputeChannel::Send

Source/Developer/Horde/Public/Compute/ComputeChannel.h, строка 30 · prototype

```
size_t FComputeChannel::Send(const void * Data,size_t Size,int TimeoutMs=-1)
```

[Разбор связанной реализации](symbols-0949.md#sym-948257)

Комментарий исходника

```
Sends bytes to the remote.
```

<a id="sym-948795"></a>

## FComputeChannel::Recv

Source/Developer/Horde/Public/Compute/ComputeChannel.h, строка 33 · prototype

```
size_t FComputeChannel::Recv(void * Data,size_t Size,int TimeoutMs=-1)
```

[Разбор связанной реализации](symbols-0949.md#sym-948258)

Комментарий исходника

```
Reads as many bytes as are available from the socket.
```

<a id="sym-948796"></a>

## FComputeChannel::MarkComplete

Source/Developer/Horde/Public/Compute/ComputeChannel.h, строка 36 · prototype

```
void FComputeChannel::MarkComplete()
```

[Разбор связанной реализации](symbols-0949.md#sym-948259)

Комментарий исходника

```
Indicate to the remote that no more data will be sent.
```

<a id="sym-948797"></a>

## FComputeSocket::FComputeSocket

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 18 · prototype

```
FComputeSocket::FComputeSocket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948287)

<a id="sym-948798"></a>

## FComputeSocket::~FComputeSocket

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 19 · prototype

```
FComputeSocket::~FComputeSocket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948288)

<a id="sym-948799"></a>

## FComputeSocket::FComputeSocket

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 21 · prototype

```
FComputeSocket::FComputeSocket(const FComputeSocket &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-948800"></a>

## FComputeSocket::operator =

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 22 · prototype

```
FComputeSocket & FComputeSocket::operator =(const FComputeSocket &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-948801"></a>

## FComputeSocket::StartCommunication

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 25 · prototype

```
void FComputeSocket::StartCommunication()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948802"></a>

## FComputeSocket::AttachRecvBuffer

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 28 · prototype

```
void FComputeSocket::AttachRecvBuffer(int ChannelId,FComputeBuffer RecvBuffer)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948803"></a>

## FComputeSocket::AttachSendBuffer

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 31 · prototype

```
void FComputeSocket::AttachSendBuffer(int ChannelId,FComputeBuffer SendBuffer)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948804"></a>

## FComputeSocket::CreateChannel

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 34 · prototype

```
TSharedPtr<FComputeChannel> FComputeSocket::CreateChannel(int ChannelId,bool Anonymous=false)
```

[Разбор связанной реализации](symbols-0949.md#sym-948289)

Комментарий исходника

```
Attaches a channel to this socket
```

<a id="sym-948805"></a>

## FComputeSocket::CreateChannel

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 37 · prototype

```
TSharedPtr<FComputeChannel> FComputeSocket::CreateChannel(int ChannelId,FComputeBuffer RecvBuffer,FComputeBuffer SendBuffer)
```

[Разбор связанной реализации](symbols-0949.md#sym-948290)

Комментарий исходника

```
Attaches a channel to this socket
```

<a id="sym-948806"></a>

## FWorkerComputeSocket::FWorkerComputeSocket

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 49 · prototype

```
FWorkerComputeSocket::FWorkerComputeSocket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948291)

<a id="sym-948807"></a>

## FWorkerComputeSocket::~FWorkerComputeSocket

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 50 · prototype

```
FWorkerComputeSocket::~FWorkerComputeSocket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948292)

<a id="sym-948808"></a>

## FWorkerComputeSocket::Open

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 53 · prototype

```
bool FWorkerComputeSocket::Open()
```

[Разбор связанной реализации](symbols-0949.md#sym-948294)

Комментарий исходника

```
Opens a connection to the agent process using a command buffer read from an environment variable (EnvVarName)
```

<a id="sym-948809"></a>

## FWorkerComputeSocket::Open

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 56 · prototype

```
bool FWorkerComputeSocket::Open(const char * CommandBufferName)
```

[Разбор связанной реализации](symbols-0949.md#sym-948295)

Комментарий исходника

```
Opens a connection to the agent process using a specific command buffer name
```

<a id="sym-948810"></a>

## FWorkerComputeSocket::Close

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 59 · prototype

```
void FWorkerComputeSocket::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948296)

Комментарий исходника

```
Close the current connection
```

<a id="sym-948811"></a>

## FWorkerComputeSocket::StartCommunication

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 62 · prototype

```
void FWorkerComputeSocket::StartCommunication()
```

[Разбор связанной реализации](symbols-0949.md#sym-948293)

Комментарий исходника

```
Begin communication with agent.
```

<a id="sym-948812"></a>

## FWorkerComputeSocket::AttachRecvBuffer

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 65 · prototype

```
void FWorkerComputeSocket::AttachRecvBuffer(int ChannelId,FComputeBuffer RecvBuffer)
```

[Разбор связанной реализации](symbols-0949.md#sym-948297)

Комментарий исходника

```
Attaches a new buffer for receiving data
```

<a id="sym-948813"></a>

## FWorkerComputeSocket::AttachSendBuffer

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 68 · prototype

```
void FWorkerComputeSocket::AttachSendBuffer(int ChannelId,FComputeBuffer SendBuffer)
```

[Разбор связанной реализации](symbols-0949.md#sym-948298)

Комментарий исходника

```
Attaches a new buffer for sending data
```

<a id="sym-948814"></a>

## FWorkerComputeSocket::RunServer

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 71 · prototype

```
void FWorkerComputeSocket::RunServer(FComputeBufferReader & CommandBufferReader,FComputeSocket & Socket)
```

[Разбор связанной реализации](symbols-0949.md#sym-948300)

Комментарий исходника

```
Reads and handles a command from the command buffer
```

<a id="sym-948815"></a>

## FWorkerComputeSocket::AttachBuffer

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 79 · prototype

```
void FWorkerComputeSocket::AttachBuffer(int ChannelId,EMessageType Type,const char * Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948299)

<a id="sym-948816"></a>

## FWorkerComputeSocket::ReadVarUInt

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 81 · prototype

```
size_t FWorkerComputeSocket::ReadVarUInt(const unsigned char * Pos,unsigned int * OutValue)
```

[Разбор связанной реализации](symbols-0949.md#sym-948301)

<a id="sym-948817"></a>

## FWorkerComputeSocket::ReadString

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 82 · prototype

```
size_t FWorkerComputeSocket::ReadString(const unsigned char * Pos,char * OutText,size_t OutTextMaxLen)
```

[Разбор связанной реализации](symbols-0949.md#sym-948302)

<a id="sym-948818"></a>

## FWorkerComputeSocket::WriteVarUInt

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 84 · prototype

```
size_t FWorkerComputeSocket::WriteVarUInt(unsigned char * Pos,unsigned int Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948303)

<a id="sym-948819"></a>

## FWorkerComputeSocket::WriteString

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 85 · prototype

```
size_t FWorkerComputeSocket::WriteString(unsigned char * Pos,const char * Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948304)

<a id="sym-948820"></a>

## CreateComputeSocket

Source/Developer/Horde/Public/Compute/ComputeSocket.h, строка 101 · prototype

```
TUniquePtr<FComputeSocket> CreateComputeSocket(TUniquePtr<FComputeTransport> Transport,EComputeSocketEndpoint Endpoint)
```

[Разбор связанной реализации](symbols-0949.md#sym-948315)

Комментарий исходника

```
Creates a socket using a custom transport. Also returns the default channel (channel 0)
```

<a id="sym-948821"></a>

## FComputeTransport::~FComputeTransport

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 14 · prototype

```
FComputeTransport::~FComputeTransport()
```

[Разбор связанной реализации](symbols-0949.md#sym-948316)

<a id="sym-948822"></a>

## FComputeTransport::IsValid

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 17 · prototype

```
bool FComputeTransport::IsValid() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948823"></a>

## FComputeTransport::Send

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 20 · prototype

```
size_t FComputeTransport::Send(const void * Data,size_t Size)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948824"></a>

## FComputeTransport::Recv

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 23 · prototype

```
size_t FComputeTransport::Recv(void * Data,size_t Size)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948825"></a>

## FComputeTransport::MarkComplete

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 26 · prototype

```
void FComputeTransport::MarkComplete()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948826"></a>

## FComputeTransport::Close

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 29 · prototype

```
void FComputeTransport::Close()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948827"></a>

## FComputeTransport::SendMessage

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 32 · prototype

```
bool FComputeTransport::SendMessage(const void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948317)

Комментарий исходника

```
Sends data to the remote, blocking until the entire message has been sent.
```

<a id="sym-948828"></a>

## FComputeTransport::RecvMessage

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 35 · prototype

```
bool FComputeTransport::RecvMessage(void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948318)

Комментарий исходника

```
Receives a fixed length block of data from the remote, blocking until the entire length has been received.
```

<a id="sym-948829"></a>

## FBufferTransport::FBufferTransport

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 44 · prototype

```
FBufferTransport::FBufferTransport(FComputeBufferWriter InSendBufferWriter,FComputeBufferReader InRecvBufferReader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948319)

<a id="sym-948830"></a>

## FBufferTransport::IsValid

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 47 · prototype

```
bool FBufferTransport::IsValid() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948320)

<a id="sym-948831"></a>

## FBufferTransport::Send

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 48 · prototype

```
size_t FBufferTransport::Send(const void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948321)

<a id="sym-948832"></a>

## FBufferTransport::Recv

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 49 · prototype

```
size_t FBufferTransport::Recv(void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948322)

<a id="sym-948833"></a>

## FBufferTransport::MarkComplete

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 50 · prototype

```
void FBufferTransport::MarkComplete()
```

[Разбор связанной реализации](symbols-0949.md#sym-948323)

<a id="sym-948834"></a>

## FBufferTransport::Close

Source/Developer/Horde/Public/Compute/ComputeTransport.h, строка 51 · prototype

```
void FBufferTransport::Close()
```

[Разбор связанной реализации](symbols-0949.md#sym-948324)

<a id="sym-948835"></a>

## FHorde::GetServerUrl

Source/Developer/Horde/Public/Horde.h, строка 14 · prototype

```
bool FHorde::GetServerUrl(FString & OutUrl,FString * OutUrlConfigSource=nullptr)
```

Комментарий исходника

```
Gets the server URL. Equivalent to calling IDesktopPlatform::GetHordeUrl().
```

<a id="sym-948836"></a>

## FHorde::GetTemplateName

Source/Developer/Horde/Public/Horde.h, строка 17 · prototype

```
FString FHorde::GetTemplateName()
```

[Разбор связанной реализации](symbols-0949.md#sym-948328)

Комментарий исходника

```
Settings available from the environment when running under a job
```

<a id="sym-948837"></a>

## FHorde::GetTemplateId

Source/Developer/Horde/Public/Horde.h, строка 18 · prototype

```
FString FHorde::GetTemplateId()
```

[Разбор связанной реализации](symbols-0949.md#sym-948329)

<a id="sym-948838"></a>

## FHorde::GetServerURL

Source/Developer/Horde/Public/Horde.h, строка 19 · prototype

```
FString FHorde::GetServerURL()
```

[Разбор связанной реализации](symbols-0949.md#sym-948337)

<a id="sym-948839"></a>

## FHorde::GetJobId

Source/Developer/Horde/Public/Horde.h, строка 20 · prototype

```
FString FHorde::GetJobId()
```

[Разбор связанной реализации](symbols-0949.md#sym-948330)

<a id="sym-948840"></a>

## FHorde::GetJobURL

Source/Developer/Horde/Public/Horde.h, строка 21 · prototype

```
FString FHorde::GetJobURL()
```

[Разбор связанной реализации](symbols-0949.md#sym-948331)

<a id="sym-948841"></a>

## FHorde::GetStepId

Source/Developer/Horde/Public/Horde.h, строка 22 · prototype

```
FString FHorde::GetStepId()
```

[Разбор связанной реализации](symbols-0949.md#sym-948333)

<a id="sym-948842"></a>

## FHorde::GetStepURL

Source/Developer/Horde/Public/Horde.h, строка 23 · prototype

```
FString FHorde::GetStepURL()
```

[Разбор связанной реализации](symbols-0949.md#sym-948334)

<a id="sym-948843"></a>

## FHorde::GetStepName

Source/Developer/Horde/Public/Horde.h, строка 24 · prototype

```
FString FHorde::GetStepName()
```

[Разбор связанной реализации](symbols-0949.md#sym-948335)

<a id="sym-948844"></a>

## FHorde::GetBatchId

Source/Developer/Horde/Public/Horde.h, строка 25 · prototype

```
FString FHorde::GetBatchId()
```

[Разбор связанной реализации](symbols-0949.md#sym-948336)

<a id="sym-948845"></a>

## FHordeHttpClient::FHordeHttpClient

Source/Developer/Horde/Public/HordeHttpClient.h, строка 15 · prototype

```
UE_API FHordeHttpClient::FHordeHttpClient(FString InServerUrl)
```

[Разбор связанной реализации](symbols-0949.md#sym-948338)

<a id="sym-948846"></a>

## FHordeHttpClient::~FHordeHttpClient

Source/Developer/Horde/Public/HordeHttpClient.h, строка 16 · prototype

```
UE_API FHordeHttpClient::~FHordeHttpClient()
```

[Разбор связанной реализации](symbols-0949.md#sym-948339)

<a id="sym-948847"></a>

## FHordeHttpClient::Login

Source/Developer/Horde/Public/HordeHttpClient.h, строка 18 · prototype

```
UE_API bool FHordeHttpClient::Login(bool bUnattended,FFeedbackContext * Warn=nullptr)
```

[Разбор связанной реализации](symbols-0949.md#sym-948340)

<a id="sym-948848"></a>

## FHordeHttpClient::LoginWithOidc

Source/Developer/Horde/Public/HordeHttpClient.h, строка 20 · prototype

```
UE_API bool FHordeHttpClient::LoginWithOidc(const TCHAR * Profile,bool bUnattended,FFeedbackContext * Warn=nullptr)
```

[Разбор связанной реализации](symbols-0949.md#sym-948341)

<a id="sym-948849"></a>

## FHordeHttpClient::LoginWithEnvironmentVariable

Source/Developer/Horde/Public/HordeHttpClient.h, строка 22 · prototype

```
UE_API bool FHordeHttpClient::LoginWithEnvironmentVariable()
```

[Разбор связанной реализации](symbols-0949.md#sym-948342)

<a id="sym-948850"></a>

## FHordeHttpClient::CreateRequest

Source/Developer/Horde/Public/HordeHttpClient.h, строка 24 · prototype

```
UE_API TSharedRef<IHttpRequest> FHordeHttpClient::CreateRequest(const TCHAR * Verb,const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0949.md#sym-948343)

<a id="sym-948851"></a>

## FHordeHttpClient::Get

Source/Developer/Horde/Public/HordeHttpClient.h, строка 25 · prototype

```
UE_API TSharedRef<IHttpResponse> FHordeHttpClient::Get(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0949.md#sym-948344)

<a id="sym-948852"></a>

## FHordeHttpClient::Get

Source/Developer/Horde/Public/HordeHttpClient.h, строка 28 · function

```
T FHordeHttpClient::Get(const TCHAR * Path)
```

AST · строки 28–33

```
30 Объявляет — T Result;
31 Вызывает Result.FromJson(Get(Path)->GetContentAsString())
32 Возвращает Result
```

<a id="sym-948853"></a>

## FHordeHttpClient::ExecuteRequest

Source/Developer/Horde/Public/HordeHttpClient.h, строка 35 · prototype

```
UE_API TSharedRef<IHttpResponse> FHordeHttpClient::ExecuteRequest(TSharedRef<IHttpRequest> Request)
```

[Разбор связанной реализации](symbols-0949.md#sym-948345)

<a id="sym-948854"></a>

## FGetServerInfoResponse::FGetServerInfoResponse

Source/Developer/Horde/Public/Server/ServerMessages.h, строка 20 · prototype

```
FGetServerInfoResponse::FGetServerInfoResponse()
```

[Разбор связанной реализации](symbols-0949.md#sym-948364)

<a id="sym-948855"></a>

## FGetServerInfoResponse::Serialize

Source/Developer/Horde/Public/Server/ServerMessages.h, строка 22 · prototype

```
void FGetServerInfoResponse::Serialize(FJsonSerializerBase & Serializer,bool bFlatObject)
```

[Разбор связанной реализации](symbols-0949.md#sym-948366)

<a id="sym-948856"></a>

## FGetAuthConfigResponse::FGetAuthConfigResponse

Source/Developer/Horde/Public/Server/ServerMessages.h, строка 40 · prototype

```
FGetAuthConfigResponse::FGetAuthConfigResponse()
```

[Разбор связанной реализации](symbols-0949.md#sym-948367)

<a id="sym-948857"></a>

## FGetAuthConfigResponse::Serialize

Source/Developer/Horde/Public/Server/ServerMessages.h, строка 42 · prototype

```
void FGetAuthConfigResponse::Serialize(FJsonSerializerBase & Serializer,bool bFlatObject)
```

[Разбор связанной реализации](symbols-0949.md#sym-948369)

<a id="sym-948858"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Public/SharedBufferView.h, строка 15 · prototype

```
UE_API FSharedBufferView::FSharedBufferView()
```

[Разбор связанной реализации](symbols-0949.md#sym-948370)

<a id="sym-948859"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Public/SharedBufferView.h, строка 16 · prototype

```
UE_API FSharedBufferView::FSharedBufferView(FSharedBuffer InBuffer)
```

[Разбор связанной реализации](symbols-0949.md#sym-948371)

<a id="sym-948860"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Public/SharedBufferView.h, строка 17 · prototype

```
UE_API FSharedBufferView::FSharedBufferView(FSharedBuffer InBuffer,const FMemoryView & InView)
```

[Разбор связанной реализации](symbols-0949.md#sym-948372)

<a id="sym-948861"></a>

## FSharedBufferView::FSharedBufferView

Source/Developer/Horde/Public/SharedBufferView.h, строка 18 · prototype

```
UE_API FSharedBufferView::FSharedBufferView(FSharedBuffer InBuffer,size_t InOffset,size_t InLength)
```

[Разбор связанной реализации](symbols-0949.md#sym-948373)

<a id="sym-948862"></a>

## FSharedBufferView::~FSharedBufferView

Source/Developer/Horde/Public/SharedBufferView.h, строка 19 · prototype

```
UE_API FSharedBufferView::~FSharedBufferView()
```

[Разбор связанной реализации](symbols-0949.md#sym-948374)

<a id="sym-948863"></a>

## FSharedBufferView::Copy

Source/Developer/Horde/Public/SharedBufferView.h, строка 21 · prototype

```
UE_API FSharedBufferView FSharedBufferView::Copy(const FMemoryView & View)
```

[Разбор связанной реализации](symbols-0949.md#sym-948375)

<a id="sym-948864"></a>

## FSharedBufferView::Slice

Source/Developer/Horde/Public/SharedBufferView.h, строка 23 · prototype

```
UE_API FSharedBufferView FSharedBufferView::Slice(uint64 Offset) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948376)

<a id="sym-948865"></a>

## FSharedBufferView::Slice

Source/Developer/Horde/Public/SharedBufferView.h, строка 24 · prototype

```
UE_API FSharedBufferView FSharedBufferView::Slice(uint64 Offset,uint64 Length) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948377)

<a id="sym-948866"></a>

## FSharedBufferView::GetPointer

Source/Developer/Horde/Public/SharedBufferView.h, строка 26 · prototype

```
UE_API const unsigned char * FSharedBufferView::GetPointer() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948378)

<a id="sym-948867"></a>

## FSharedBufferView::GetLength

Source/Developer/Horde/Public/SharedBufferView.h, строка 27 · prototype

```
UE_API size_t FSharedBufferView::GetLength() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948379)

<a id="sym-948868"></a>

## FSharedBufferView::GetView

Source/Developer/Horde/Public/SharedBufferView.h, строка 28 · prototype

```
UE_API FMemoryView FSharedBufferView::GetView() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948380)

<a id="sym-948869"></a>

## FBlob::FBlob

Source/Developer/Horde/Public/Storage/Blob.h, строка 26 · prototype

```
UE_API FBlob::FBlob(const FBlobType & InType,FSharedBufferView InData,TArray<FBlobHandle> InReferences)
```

[Разбор связанной реализации](symbols-0949.md#sym-948381)

<a id="sym-948870"></a>

## FBlob::~FBlob

Source/Developer/Horde/Public/Storage/Blob.h, строка 27 · prototype

```
UE_API FBlob::~FBlob()
```

[Разбор связанной реализации](symbols-0949.md#sym-948382)

<a id="sym-948871"></a>

## FBlobHandle::FBlobHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 27 · function

```
FBlobHandle::FBlobHandle()
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-948872"></a>

## FBlobHandle::FBlobHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 30 · function

```
FBlobHandle::FBlobHandle(TSharedPtr<FBlobHandleData> && Other)
```

AST · строки 30–32

```
31 Инициализирует — : TSharedPtr<FBlobHandleData>(Other)
32 Пустое тело функции.
```

<a id="sym-948873"></a>

## FBlobHandle::FBlobHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 34 · function

```
FBlobHandle::FBlobHandle(TSharedRef<FBlobHandleData> Value)
```

AST · строки 34–36

```
35 Инициализирует — : TSharedPtr<FBlobHandleData>(MoveTemp(Value))
36 Пустое тело функции.
```

<a id="sym-948874"></a>

## FBlobHandle::FBlobHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 39 · function

```
FBlobHandle::FBlobHandle(TSharedPtr<T> Value)
```

AST · строки 39–41

```
40 Инициализирует — : TSharedPtr<FBlobHandleData>(StaticCastSharedPtr<FBlobHandleData, T>(MoveTemp(Value)))
41 Пустое тело функции.
```

<a id="sym-948875"></a>

## FBlobHandle::FBlobHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 44 · function

```
FBlobHandle::FBlobHandle(TSharedRef<T> Value)
```

AST · строки 44–46

```
45 Инициализирует — : TSharedPtr<FBlobHandleData>(StaticCastSharedPtr<FBlobHandleData, T>(Value.ToSharedPtr()))
46 Пустое тело функции.
```

<a id="sym-948876"></a>

## FBlobHandle::operator ==

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 48 · prototype

```
UE_API bool FBlobHandle::operator ==(const FBlobHandle & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948383)

<a id="sym-948877"></a>

## FBlobHandle::operator !=

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 49 · prototype

```
UE_API bool FBlobHandle::operator !=(const FBlobHandle & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948384)

<a id="sym-948878"></a>

## TBlobHandle::TBlobHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 61 · function

```
TBlobHandle::TBlobHandle()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-948879"></a>

## TBlobHandle::TBlobHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 64 · function

```
TBlobHandle::TBlobHandle(TSharedRef<T> Other)
```

AST · строки 64–66

```
65 Инициализирует — : FBlobHandle(MoveTemp(Other))
66 Пустое тело функции.
```

<a id="sym-948880"></a>

## TBlobHandle::operator ->

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 68 · function

```
T * TBlobHandle::operator ->()
```

AST · строки 68–68

```
68 Возвращает static_cast<T*>(FBlobHandle::operator->())
```

<a id="sym-948881"></a>

## TBlobHandle::operator ->

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 69 · function

```
const T * TBlobHandle::operator ->() const
```

AST · строки 69–69

```
69 Возвращает static_cast<const T*>(FBlobHandle::operator->())
```

<a id="sym-948882"></a>

## FBlobHandleData::~FBlobHandleData

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 78 · prototype

```
UE_API FBlobHandleData::~FBlobHandleData()
```

[Разбор связанной реализации](symbols-0949.md#sym-948386)

<a id="sym-948883"></a>

## FBlobHandleData::GetType

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 81 · prototype

```
const char * FBlobHandleData::GetType() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948884"></a>

## FBlobHandleData::Equals

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 84 · prototype

```
bool FBlobHandleData::Equals(const FBlobHandleData & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948387)

Комментарий исходника

```
Determines if this blob equals the other.
```

<a id="sym-948885"></a>

## FBlobHandleData::GetHashCode

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 87 · prototype

```
uint32 FBlobHandleData::GetHashCode() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948388)

Комментарий исходника

```
Gets a hash for this blob.
```

<a id="sym-948886"></a>

## FBlobHandleData::GetOuter

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 90 · prototype

```
FBlobHandle FBlobHandleData::GetOuter() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948887"></a>

## FBlobHandleData::Read

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 93 · prototype

```
FBlob FBlobHandleData::Read() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948888"></a>

## FBlobHandleData::ReadType

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 96 · prototype

```
UE_API FBlobType FBlobHandleData::ReadType() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948389)

Комментарий исходника

```
Gets the type of this blob.
```

<a id="sym-948889"></a>

## FBlobHandleData::ReadImports

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 99 · prototype

```
UE_API void FBlobHandleData::ReadImports(TArray<FBlobHandle> & OutImports) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948390)

Комментарий исходника

```
Gets the outward references from this blob.
```

<a id="sym-948890"></a>

## FBlobHandleData::ReadBody

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 102 · prototype

```
UE_API FSharedBufferView FBlobHandleData::ReadBody() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948391)

Комментарий исходника

```
Reads part of the blob, and returns a handle that can be used to access the data.
```

<a id="sym-948891"></a>

## FBlobHandleData::ReadBody

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 105 · prototype

```
UE_API FSharedBufferView FBlobHandleData::ReadBody(size_t Offset,TOptional<size_t> Length=TOptional<size_t> ()) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948392)

Комментарий исходника

```
Reads part of the blob, and returns a handle that can be used to access the data.
```

<a id="sym-948892"></a>

## FBlobHandleData::GetLocator

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 108 · prototype

```
UE_API FBlobLocator FBlobHandleData::GetLocator() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948394)

Комментарий исходника

```
Gets a locator for this blob, by calling TryAppendLocator recursively.
```

<a id="sym-948893"></a>

## FBlobHandleData::TryAppendIdentifier

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 111 · prototype

```
bool FBlobHandleData::TryAppendIdentifier(FUtf8String & OutBuffer) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948894"></a>

## FBlobHandleData::GetFragmentHandle

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 114 · prototype

```
UE_API FBlobHandle FBlobHandleData::GetFragmentHandle(const FUtf8StringView & Fragment) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948395)

Комментарий исходника

```
Gets a handle to a nested blob object.
```

<a id="sym-948895"></a>

## FBlobHandleWithHash::FBlobHandleWithHash

Source/Developer/Horde/Public/Storage/BlobHandle.h, строка 125 · function

```
FBlobHandleWithHash::FBlobHandleWithHash(FBlobHandle InHandle,FIoHash InHash)
```

AST · строки 125–128

```
126 Инициализирует — : Handle(MoveTemp(InHandle)) , Hash(InHash)
128 Пустое тело функции.
```

<a id="sym-948896"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 16 · prototype

```
UE_API FBlobLocator::FBlobLocator()
```

[Разбор связанной реализации](symbols-0949.md#sym-948396)

<a id="sym-948897"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 17 · prototype

```
UE_API FBlobLocator::FBlobLocator(FUtf8String InPath)
```

[Разбор связанной реализации](symbols-0949.md#sym-948397)

<a id="sym-948898"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 18 · prototype

```
UE_API FBlobLocator::FBlobLocator(const FBlobLocator & InBaseLocator,const FUtf8StringView & InFragment)
```

[Разбор связанной реализации](symbols-0949.md#sym-948398)

<a id="sym-948899"></a>

## FBlobLocator::FBlobLocator

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 19 · prototype

```
UE_API FBlobLocator::FBlobLocator(const FUtf8StringView & InPath)
```

[Разбор связанной реализации](symbols-0949.md#sym-948399)

<a id="sym-948900"></a>

## FBlobLocator::IsValid

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 22 · prototype

```
UE_API bool FBlobLocator::IsValid() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948400)

Комментарий исходника

```
Tests whether this locator is valid.
```

<a id="sym-948901"></a>

## FBlobLocator::GetPath

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 25 · prototype

```
UE_API const FUtf8String & FBlobLocator::GetPath() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948401)

Комментарий исходника

```
Gets the path for this locator.
```

<a id="sym-948902"></a>

## FBlobLocator::GetBaseLocator

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 28 · prototype

```
UE_API FBlobLocator FBlobLocator::GetBaseLocator() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948402)

Комментарий исходника

```
Gets the base locator for this blob.
```

<a id="sym-948903"></a>

## FBlobLocator::GetFragment

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 31 · prototype

```
UE_API FUtf8StringView FBlobLocator::GetFragment() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948403)

Комментарий исходника

```
Gets the path for this locator.
```

<a id="sym-948904"></a>

## FBlobLocator::CanUnwrap

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 34 · prototype

```
UE_API bool FBlobLocator::CanUnwrap() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948404)

Комментарий исходника

```
Determines if this locator can be unwrapped into an outer locator/fragment pair.
```

<a id="sym-948905"></a>

## FBlobLocator::TryUnwrap

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 37 · prototype

```
UE_API bool FBlobLocator::TryUnwrap(FBlobLocator & OutLocator,FUtf8StringView & OutFragment) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948405)

Комментарий исходника

```
Split this locator into a locator and fragment.
```

<a id="sym-948906"></a>

## FBlobLocator::operator ==

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 39 · prototype

```
UE_API bool FBlobLocator::operator ==(const FBlobLocator & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948406)

<a id="sym-948907"></a>

## FBlobLocator::operator !=

Source/Developer/Horde/Public/Storage/BlobLocator.h, строка 40 · prototype

```
UE_API bool FBlobLocator::operator !=(const FBlobLocator & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948407)

<a id="sym-948908"></a>

## FBlobReader::FBlobReader

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 21 · prototype

```
UE_API FBlobReader::FBlobReader(const FBlob & InBlob)
```

[Разбор связанной реализации](symbols-0949.md#sym-948409)

<a id="sym-948909"></a>

## FBlobReader::FBlobReader

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 22 · prototype

```
UE_API FBlobReader::FBlobReader(int32 InVersion,const FMemoryView & InBuffer,const TArray<FBlobHandle> & InImports)
```

[Разбор связанной реализации](symbols-0949.md#sym-948410)

<a id="sym-948910"></a>

## FBlobReader::GetVersion

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 25 · prototype

```
UE_API int FBlobReader::GetVersion() const
```

Комментарий исходника

```
Gets a version number for the current blob
```

<a id="sym-948911"></a>

## FBlobReader::GetBuffer

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 28 · prototype

```
UE_API const unsigned char * FBlobReader::GetBuffer() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948412)

Комментарий исходника

```
Gets a pointer to the remaining memory.
```

<a id="sym-948912"></a>

## FBlobReader::GetView

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 31 · prototype

```
UE_API FMemoryView FBlobReader::GetView() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948413)

Комментарий исходника

```
Gets the remaining memory to read from.
```

<a id="sym-948913"></a>

## FBlobReader::Advance

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 34 · prototype

```
UE_API void FBlobReader::Advance(size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948414)

Комментарий исходника

```
Advance the current read position.
```

<a id="sym-948914"></a>

## FBlobReader::ReadImport

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 37 · prototype

```
UE_API FBlobHandle FBlobReader::ReadImport()
```

[Разбор связанной реализации](symbols-0949.md#sym-948415)

Комментарий исходника

```
Reads the next import.
```

<a id="sym-948915"></a>

## ReadBlobHandle

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 48 · prototype

```
FBlobHandle ReadBlobHandle(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948416)

<a id="sym-948916"></a>

## ReadBlobHandleWithHash

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 49 · prototype

```
FBlobHandleWithHash ReadBlobHandleWithHash(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948417)

<a id="sym-948917"></a>

## ReadInt32

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 50 · prototype

```
int ReadInt32(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948418)

<a id="sym-948918"></a>

## ReadIoHash

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 51 · prototype

```
FIoHash ReadIoHash(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948419)

<a id="sym-948919"></a>

## ReadFixedLengthBytes

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 52 · prototype

```
FMemoryView ReadFixedLengthBytes(FBlobReader & Reader,size_t Length)
```

[Разбор связанной реализации](symbols-0949.md#sym-948420)

<a id="sym-948920"></a>

## ReadUnsignedVarInt

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 53 · prototype

```
size_t ReadUnsignedVarInt(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948421)

<a id="sym-948921"></a>

## ReadString

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 54 · prototype

```
FUtf8String ReadString(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948422)

<a id="sym-948922"></a>

## ReadStringSpan

Source/Developer/Horde/Public/Storage/BlobReader.h, строка 55 · prototype

```
FMemoryView ReadStringSpan(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948423)

<a id="sym-948923"></a>

## FBlobType::FBlobType

Source/Developer/Horde/Public/Storage/BlobType.h, строка 22 · prototype

```
UE_API FBlobType::FBlobType(const FGuid & InGuid,int InVersion)
```

[Разбор связанной реализации](symbols-0949.md#sym-948424)

<a id="sym-948924"></a>

## FBlobType::operator ==

Source/Developer/Horde/Public/Storage/BlobType.h, строка 24 · prototype

```
UE_API bool FBlobType::operator ==(const FBlobType & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948425)

<a id="sym-948925"></a>

## FBlobType::operator !=

Source/Developer/Horde/Public/Storage/BlobType.h, строка 25 · prototype

```
UE_API bool FBlobType::operator !=(const FBlobType & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948426)

<a id="sym-948926"></a>

## FBlobWriter::~FBlobWriter

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 23 · prototype

```
UE_API FBlobWriter::~FBlobWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948427)

<a id="sym-948927"></a>

## FBlobWriter::Fork

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 26 · prototype

```
TUniquePtr<FBlobWriter> FBlobWriter::Fork()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948928"></a>

## FBlobWriter::AddAlias

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 29 · prototype

```
void FBlobWriter::AddAlias(const FAliasInfo & AliasInfo)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948929"></a>

## FBlobWriter::AddImport

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 32 · prototype

```
void FBlobWriter::AddImport(FBlobHandle Target)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948930"></a>

## FBlobWriter::AddRef

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 35 · prototype

```
UE_API void FBlobWriter::AddRef(const FRefName & RefName)
```

[Разбор связанной реализации](symbols-0949.md#sym-948428)

Комментарий исходника

```
Adds a named reference to the blob being built.
```

<a id="sym-948931"></a>

## FBlobWriter::AddRef

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 36 · prototype

```
void FBlobWriter::AddRef(const FRefName & RefName,const FRefOptions & Options)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948932"></a>

## FBlobWriter::GetOutputBuffer

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 39 · prototype

```
UE_API void * FBlobWriter::GetOutputBuffer(size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948429)

Комментарий исходника

```
Gets a block of memory of the given size.
```

<a id="sym-948933"></a>

## FBlobWriter::GetOutputBufferAsSpan

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 42 · prototype

```
FMutableMemoryView FBlobWriter::GetOutputBufferAsSpan(size_t UsedSize,size_t DesiredSize)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948934"></a>

## FBlobWriter::Advance

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 45 · prototype

```
void FBlobWriter::Advance(size_t Size)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948935"></a>

## FBlobWriter::CompleteBlob

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 48 · prototype

```
FBlobHandle FBlobWriter::CompleteBlob(const FBlobType & InType)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948936"></a>

## FBlobWriter::Flush

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 51 · prototype

```
void FBlobWriter::Flush()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-948937"></a>

## WriteBlobHandle

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 56 · prototype

```
void WriteBlobHandle(FBlobWriter & Writer,FBlobHandle Handle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948430)

<a id="sym-948938"></a>

## WriteBlobHandleWithHash

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 57 · prototype

```
void WriteBlobHandleWithHash(FBlobWriter & Writer,FBlobHandleWithHash Target)
```

[Разбор связанной реализации](symbols-0949.md#sym-948431)

<a id="sym-948939"></a>

## WriteIoHash

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 59 · prototype

```
void WriteIoHash(FBlobWriter & Writer,const struct FIoHash & Hash)
```

[Разбор связанной реализации](symbols-0949.md#sym-948432)

<a id="sym-948940"></a>

## WriteFixedLengthBytes

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 61 · prototype

```
void WriteFixedLengthBytes(FBlobWriter & Writer,const void * Data,size_t Length)
```

[Разбор связанной реализации](symbols-0949.md#sym-948433)

<a id="sym-948941"></a>

## WriteFixedLengthBytes

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 62 · prototype

```
void WriteFixedLengthBytes(FBlobWriter & Writer,const FMemoryView & View)
```

[Разбор связанной реализации](symbols-0949.md#sym-948434)

<a id="sym-948942"></a>

## MeasureUnsignedVarInt

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 64 · prototype

```
size_t MeasureUnsignedVarInt(size_t Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948435)

<a id="sym-948943"></a>

## WriteUnsignedVarInt

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 65 · prototype

```
size_t WriteUnsignedVarInt(void * Buffer,size_t Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948436)

<a id="sym-948944"></a>

## WriteUnsignedVarIntWithKnownLength

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 66 · prototype

```
void WriteUnsignedVarIntWithKnownLength(void * Buffer,size_t Value,size_t NumBytes)
```

[Разбор связанной реализации](symbols-0949.md#sym-948438)

<a id="sym-948945"></a>

## WriteUnsignedVarInt

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 67 · prototype

```
void WriteUnsignedVarInt(FBlobWriter & Writer,size_t Value)
```

[Разбор связанной реализации](symbols-0949.md#sym-948437)

<a id="sym-948946"></a>

## MeasureString

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 69 · prototype

```
size_t MeasureString(const char * Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948439)

<a id="sym-948947"></a>

## MeasureString

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 70 · prototype

```
size_t MeasureString(const FUtf8StringView & Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948440)

<a id="sym-948948"></a>

## WriteString

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 71 · prototype

```
void WriteString(FBlobWriter & Writer,const char * Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948441)

<a id="sym-948949"></a>

## WriteString

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 72 · prototype

```
void WriteString(FBlobWriter & Writer,const FUtf8StringView & Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948442)

<a id="sym-948950"></a>

## WriteString

Source/Developer/Horde/Public/Storage/BlobWriter.h, строка 73 · prototype

```
void WriteString(FBlobWriter & Writer,const FUtf8String & Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948443)

<a id="sym-948951"></a>

## FBundleSignature::FBundleSignature

Source/Developer/Horde/Public/Storage/Bundles/Bundle.h, строка 65 · prototype

```
UE_API FBundleSignature::FBundleSignature(EBundleVersion InVersion,size_t InLength)
```

[Разбор связанной реализации](symbols-0949.md#sym-948444)

<a id="sym-948952"></a>

## FBundleSignature::Read

Source/Developer/Horde/Public/Storage/Bundles/Bundle.h, строка 66 · prototype

```
UE_API FBundleSignature FBundleSignature::Read(const void * Data)
```

[Разбор связанной реализации](symbols-0949.md#sym-948445)

<a id="sym-948953"></a>

## FBundleSignature::Write

Source/Developer/Horde/Public/Storage/Bundles/Bundle.h, строка 67 · prototype

```
UE_API void FBundleSignature::Write(void * Data)
```

[Разбор связанной реализации](symbols-0949.md#sym-948446)

<a id="sym-948954"></a>

## FBundleCompression::GetMaxSize

Source/Developer/Horde/Public/Storage/Bundles/BundleCompression.h, строка 35 · prototype

```
UE_API size_t FBundleCompression::GetMaxSize(EBundleCompressionFormat Format,const FMemoryView & Input)
```

[Разбор связанной реализации](symbols-0949.md#sym-948447)

Комментарий исходника

```
Gets the maximum size of the buffer required to compress the given data.
```

<a id="sym-948955"></a>

## FBundleCompression::Compress

Source/Developer/Horde/Public/Storage/Bundles/BundleCompression.h, строка 38 · prototype

```
UE_API size_t FBundleCompression::Compress(EBundleCompressionFormat Format,const FMemoryView & Input,const FMutableMemoryView & Output)
```

[Разбор связанной реализации](symbols-0949.md#sym-948448)

Комментарий исходника

```
Compress a data packet.
```

<a id="sym-948956"></a>

## FBundleCompression::Decompress

Source/Developer/Horde/Public/Storage/Bundles/BundleCompression.h, строка 41 · prototype

```
UE_API void FBundleCompression::Decompress(EBundleCompressionFormat Format,const FMemoryView & Input,const FMutableMemoryView & Output)
```

[Разбор связанной реализации](symbols-0949.md#sym-948449)

Комментарий исходника

```
Decompress a packet of data.
```

<a id="sym-948957"></a>

## FBundleOptions::FBundleOptions

Source/Developer/Horde/Public/Storage/Bundles/BundleOptions.h, строка 30 · prototype

```
UE_API FBundleOptions::FBundleOptions()
```

[Разбор связанной реализации](symbols-0949.md#sym-948450)

<a id="sym-948958"></a>

## FBundleWriter::FBundleWriter

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 23 · prototype

```
UE_API FBundleWriter::FBundleWriter(TSharedRef<FKeyValueStorageClient> InStorageClient,FUtf8String InBasePath,const FBundleOptions & InOptions)
```

[Разбор связанной реализации](symbols-0949.md#sym-948501)

<a id="sym-948959"></a>

## FBundleWriter::~FBundleWriter

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 24 · prototype

```
UE_API FBundleWriter::~FBundleWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948502)

<a id="sym-948960"></a>

## FBundleWriter::Flush

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 27 · prototype

```
UE_API void FBundleWriter::Flush()
```

[Разбор связанной реализации](symbols-0949.md#sym-948509)

Комментарий исходника

```
Inherited from FBlobWriter
```

<a id="sym-948961"></a>

## FBundleWriter::Fork

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 28 · prototype

```
UE_API TUniquePtr<FBlobWriter> FBundleWriter::Fork()
```

[Разбор связанной реализации](symbols-0949.md#sym-948510)

<a id="sym-948962"></a>

## FBundleWriter::AddAlias

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 29 · prototype

```
UE_API void FBundleWriter::AddAlias(const FAliasInfo & AliasInfo)
```

[Разбор связанной реализации](symbols-0949.md#sym-948503)

<a id="sym-948963"></a>

## FBundleWriter::AddImport

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 30 · prototype

```
UE_API void FBundleWriter::AddImport(FBlobHandle Target)
```

[Разбор связанной реализации](symbols-0949.md#sym-948504)

<a id="sym-948964"></a>

## FBundleWriter::AddRef

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 31 · prototype

```
UE_API void FBundleWriter::AddRef(const FRefName & RefName,const FRefOptions & Options)
```

[Разбор связанной реализации](symbols-0949.md#sym-948505)

<a id="sym-948965"></a>

## FBundleWriter::CompleteBlob

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 32 · prototype

```
UE_API FBlobHandle FBundleWriter::CompleteBlob(const FBlobType & InType)
```

[Разбор связанной реализации](symbols-0949.md#sym-948506)

<a id="sym-948966"></a>

## FBundleWriter::GetOutputBufferAsSpan

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 33 · prototype

```
UE_API FMutableMemoryView FBundleWriter::GetOutputBufferAsSpan(size_t UsedSize,size_t DesiredSize)
```

[Разбор связанной реализации](symbols-0949.md#sym-948507)

<a id="sym-948967"></a>

## FBundleWriter::Advance

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 34 · prototype

```
UE_API void FBundleWriter::Advance(size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948508)

<a id="sym-948968"></a>

## FBundleWriter::StartPacket

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 56 · prototype

```
UE_API void FBundleWriter::StartPacket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948511)

<a id="sym-948969"></a>

## FBundleWriter::FinishPacket

Source/Developer/Horde/Public/Storage/Bundles/V2/BundleWriter.h, строка 57 · prototype

```
UE_API void FBundleWriter::FinishPacket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948512)

<a id="sym-948970"></a>

## FExportHandleData::FExportHandleData

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 24 · prototype

```
UE_API FExportHandleData::FExportHandleData(FPacketHandle InPacket,int32 InExportIdx)
```

[Разбор связанной реализации](symbols-0949.md#sym-948513)

<a id="sym-948971"></a>

## FExportHandleData::FExportHandleData

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 25 · prototype

```
UE_API FExportHandleData::FExportHandleData(FPacketHandle InPacket,const FUtf8StringView & InFragment)
```

[Разбор связанной реализации](symbols-0949.md#sym-948514)

<a id="sym-948972"></a>

## FExportHandleData::~FExportHandleData

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 26 · prototype

```
UE_API FExportHandleData::~FExportHandleData()
```

[Разбор связанной реализации](symbols-0949.md#sym-948515)

<a id="sym-948973"></a>

## FExportHandleData::AppendIdentifier

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 28 · prototype

```
UE_API void FExportHandleData::AppendIdentifier(FUtf8String & OutBuffer,int32 ExportIdx)
```

[Разбор связанной реализации](symbols-0949.md#sym-948516)

<a id="sym-948974"></a>

## FExportHandleData::Equals

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 31 · prototype

```
UE_API bool FExportHandleData::Equals(const FBlobHandleData & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948517)

Комментарий исходника

```
Implementation of FBlobHandle
```

<a id="sym-948975"></a>

## FExportHandleData::GetHashCode

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 32 · prototype

```
UE_API uint32 FExportHandleData::GetHashCode() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948518)

<a id="sym-948976"></a>

## FExportHandleData::GetOuter

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 33 · prototype

```
UE_API FBlobHandle FExportHandleData::GetOuter() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948519)

<a id="sym-948977"></a>

## FExportHandleData::GetType

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 34 · prototype

```
UE_API const char * FExportHandleData::GetType() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948520)

<a id="sym-948978"></a>

## FExportHandleData::Read

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 35 · prototype

```
UE_API FBlob FExportHandleData::Read() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948521)

<a id="sym-948979"></a>

## FExportHandleData::TryAppendIdentifier

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 36 · prototype

```
UE_API bool FExportHandleData::TryAppendIdentifier(FUtf8String & OutBuffer) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948522)

<a id="sym-948980"></a>

## FExportHandleData::TryParse

Source/Developer/Horde/Public/Storage/Bundles/V2/ExportHandle.h, строка 44 · prototype

```
UE_API bool FExportHandleData::TryParse(const FUtf8StringView & Fragment,int32 & OutExportIdx)
```

[Разбор связанной реализации](symbols-0949.md#sym-948523)

<a id="sym-948981"></a>

## FPacket::FPacket

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 25 · prototype

```
UE_API FPacket::FPacket(FSharedBufferView InBuffer)
```

[Разбор связанной реализации](symbols-0949.md#sym-948524)

<a id="sym-948982"></a>

## FPacket::~FPacket

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 26 · prototype

```
UE_API FPacket::~FPacket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948525)

<a id="sym-948983"></a>

## FPacket::GetBuffer

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 29 · prototype

```
UE_API FSharedBufferView FPacket::GetBuffer() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948526)

Комментарий исходника

```
Gets the underlying buffer for this packet.
```

<a id="sym-948984"></a>

## FPacket::GetLength

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 32 · prototype

```
UE_API size_t FPacket::GetLength() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948527)

Комментарий исходника

```
Length of this packet.
```

<a id="sym-948985"></a>

## FPacket::GetTypeCount

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 35 · prototype

```
UE_API size_t FPacket::GetTypeCount() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948528)

Комментарий исходника

```
Gets the number of types in this packet.
```

<a id="sym-948986"></a>

## FPacket::GetType

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 38 · prototype

```
UE_API const FBlobType & FPacket::GetType(size_t TypeIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948529)

Комментарий исходника

```
Gets a type from the packet.
```

<a id="sym-948987"></a>

## FPacket::GetImportCount

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 41 · prototype

```
UE_API size_t FPacket::GetImportCount() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948530)

Комментарий исходника

```
Gets the number of imports in this packet.
```

<a id="sym-948988"></a>

## FPacket::GetImport

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 44 · prototype

```
UE_API FPacketImport FPacket::GetImport(size_t ImportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948531)

Комментарий исходника

```
Gets the locator for a particular import.
```

<a id="sym-948989"></a>

## FPacket::GetExportCount

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 47 · prototype

```
UE_API size_t FPacket::GetExportCount() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948532)

Комментарий исходника

```
Gets the number of exports in this packet.
```

<a id="sym-948990"></a>

## FPacket::GetExport

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 50 · prototype

```
UE_API FPacketExport FPacket::GetExport(size_t ExportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948533)

Комментарий исходника

```
Gets the bulk data for a particular export.
```

<a id="sym-948991"></a>

## FPacket::Encode

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 53 · prototype

```
UE_API void FPacket::Encode(EBundleCompressionFormat Format,FChunkedBufferWriter & Writer)
```

[Разбор связанной реализации](symbols-0949.md#sym-948534)

Комментарий исходника

```
Encodes a packet.
```

<a id="sym-948992"></a>

## FPacket::Decode

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 56 · prototype

```
UE_API FPacket FPacket::Decode(const FMemoryView & View)
```

[Разбор связанной реализации](symbols-0949.md#sym-948535)

Комментарий исходника

```
Decodes a packet from the given data.
```

<a id="sym-948993"></a>

## FPacketImport::FPacketImport

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 74 · prototype

```
UE_API FPacketImport::FPacketImport(const FMemoryView & InView)
```

[Разбор связанной реализации](symbols-0949.md#sym-948536)

<a id="sym-948994"></a>

## FPacketImport::FPacketImport

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 75 · prototype

```
UE_API FPacketImport::FPacketImport(int32 InBaseIdx,const FUtf8StringView & InFragment)
```

[Разбор связанной реализации](symbols-0949.md#sym-948537)

<a id="sym-948995"></a>

## FPacketImport::GetBaseIdx

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 78 · prototype

```
UE_API int FPacketImport::GetBaseIdx() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948538)

Комментарий исходника

```
Gets the index of the base packet import.
```

<a id="sym-948996"></a>

## FPacketImport::GetFragment

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 81 · prototype

```
UE_API FUtf8StringView FPacketImport::GetFragment() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948539)

Комментарий исходника

```
Gets the fragment for this import.
```

<a id="sym-948997"></a>

## FPacketExport::FPacketExport

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 93 · prototype

```
UE_API FPacketExport::FPacketExport(FSharedBufferView InBuffer)
```

[Разбор связанной реализации](symbols-0949.md#sym-948540)

<a id="sym-948998"></a>

## FPacketExport::~FPacketExport

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 94 · prototype

```
UE_API FPacketExport::~FPacketExport()
```

[Разбор связанной реализации](symbols-0949.md#sym-948541)

<a id="sym-948999"></a>

## FPacketExport::GetTypeIndex

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 97 · prototype

```
UE_API size_t FPacketExport::GetTypeIndex() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948542)

Комментарий исходника

```
Gets the index of this export's type.
```

<a id="sym-949000"></a>

## FPacketExport::GetImportIndices

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 100 · prototype

```
UE_API void FPacketExport::GetImportIndices(TArray<size_t> & OutIndices) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948543)

Комментарий исходника

```
Gets the import indexes for this export.
```

