# Записи 1593001–1594000

[По модулям](README.md) · [Предыдущий том](symbols-1593.md) · [Следующий том](symbols-1595.md)

<a id="sym-1593001"></a>

## uLang::__anon71f004071511::IsDomainNonEmptyTupleDistinct::__anon71f004071802

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4380 · function

```
uLang::__anon71f004071511::IsDomainNonEmptyTupleDistinct::__anon71f004071802(auto I)
```

Лямбда AST · строки 4380–4380

```
4380 Захват лямбды — [&]
4380 Возвращает AreDomainsDistinct((*DomainTupleType1)[I], DomainTupleType2[I], UploadedAtFnVersion)
```

<a id="sym-1593002"></a>

## uLang::__anon71f004071511::IsAnyClassDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4425 · function

```
bool uLang::__anon71f004071511::IsAnyClassDistinct(const CNormalType & Type)
```

AST · строки 4425–4432

```
4427 Если (Type.GetKind() == ETypeKind::Interface)
4429   Возвращает false
4431 Возвращает true
```

<a id="sym-1593003"></a>

## uLang::__anon71f004071511::IsClassDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4434 · function

```
bool uLang::__anon71f004071511::IsClassDistinct(const CNormalType & Type1,const CClass & Class2,const uint32_t UploadedAtFnVersion)
```

AST · строки 4434–4451

```
4436 Если (Type1.GetKind() == ETypeKind::Interface)
4438   Возвращает false
4440 Если (const CClass* Class1 = Type1.AsNullable<CClass>())
4442   Если (Class1->IsStruct())
4444     Возвращает true
4446   Объявляет — const CClass& PositiveClass1 = AsPositiveClass(*Class1);
4447   Объявляет — const CClass& PositiveClass2 = AsPositiveClass(Class2);
4448   Возвращает !IsSubtype(&PositiveClass1, &PositiveClass2, UploadedAtFnVersion) && !IsSubtype(&PositiveClass2, &PositiveClass1, UploadedAtFnVersion)
4450 Возвращает true
```

<a id="sym-1593004"></a>

## uLang::__anon71f004071511::IsStructDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4453 · function

```
bool uLang::__anon71f004071511::IsStructDistinct(const CNormalType & Type1,const CClass & Struct2)
```

AST · строки 4453–4460

```
4455 Если (Type1.IsA<CClass>())
4457   Возвращает &Type1 != &Struct2
4459 Возвращает true
```

<a id="sym-1593005"></a>

## uLang::__anon71f004071511::IsDomainTypeDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4462 · function

```
bool uLang::__anon71f004071511::IsDomainTypeDistinct(const CNormalType & DomainType1,const CTypeType & DomainTypeType2,const uint32_t UploadedAtFnVersion)
```

AST · строки 4462–4476

```
4464 Если (const CTypeType* DomainTypeType1 = DomainType1.AsNullable<CTypeType>())
4466   Если (!AreDomainsDistinct(DomainTypeType1->NegativeType(), DomainTypeType2.NegativeType(), UploadedAtFnVersion))
4468     Возвращает false
4470   Если (!AreDomainsDistinct(DomainTypeType1->PositiveType(), DomainTypeType2.PositiveType(), UploadedAtFnVersion))
4472     Возвращает false
4475 Возвращает true
```

<a id="sym-1593006"></a>

## uLang::__anon71f004071511::IsPointerDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4478 · function

```
bool uLang::__anon71f004071511::IsPointerDistinct(const CNormalType & Type1,const CPointerType & PointerType2,const uint32_t UploadedAtFnVersion)
```

AST · строки 4478–4492

```
4480 Если (const CPointerType* PointerType1 = Type1.AsNullable<CPointerType>())
4482   Если (!AreDomainsDistinct(PointerType1->NegativeValueType(), PointerType2.NegativeValueType(), UploadedAtFnVersion))
4484     Возвращает false
4486   Если (!AreDomainsDistinct(PointerType1->PositiveValueType(), PointerType2.PositiveValueType(), UploadedAtFnVersion))
4488     Возвращает false
4491 Возвращает true
```

<a id="sym-1593007"></a>

## uLang::__anon71f004071511::IsReferenceDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4494 · function

```
bool uLang::__anon71f004071511::IsReferenceDistinct(const CNormalType & Type1,const CReferenceType & ReferenceType2,const uint32_t UploadedAtFnVersion)
```

AST · строки 4494–4508

```
4496 Если (const CReferenceType* ReferenceType1 = Type1.AsNullable<CReferenceType>())
4498   Если (!AreDomainsDistinct(ReferenceType1->NegativeValueType(), ReferenceType2.NegativeValueType(), UploadedAtFnVersion))
4500     Возвращает false
4502   Если (!AreDomainsDistinct(ReferenceType1->PositiveValueType(), ReferenceType2.PositiveValueType(), UploadedAtFnVersion))
4504     Возвращает false
4507 Возвращает true
```

<a id="sym-1593008"></a>

## uLang::__anon71f004071511::IsEnumerationDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4510 · function

```
bool uLang::__anon71f004071511::IsEnumerationDistinct(const CNormalType & Type1,const CEnumeration & Enumeration2)
```

AST · строки 4510–4517

```
4512 Если (Type1.IsA<CEnumeration>())
4514   Возвращает &Type1 != &Enumeration2
4516 Возвращает true
```

<a id="sym-1593009"></a>

## uLang::__anon71f004071511::IsIntDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4519 · function

```
bool uLang::__anon71f004071511::IsIntDistinct(const CNormalType & Type1,const CIntType & Int2)
```

AST · строки 4519–4528

```
4521 Если (const CIntType* Int1 = Type1.AsNullable<CIntType>())
4523   Возвращает !Int1->IsInhabitable() || !Int2.IsInhabitable() || (Int1->GetMin() < Int2.GetMin() && Int1->GetMax() < Int2.GetMin()) || (Int2.GetMin() < Int1->GetMin() && Int2.GetMax() < Int1->GetMin())
4527 Возвращает !Type1.IsA<CRationalType>()
```

<a id="sym-1593010"></a>

## uLang::__anon71f004071511::IsFloatDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4530 · function

```
bool uLang::__anon71f004071511::IsFloatDistinct(const CNormalType & Type1,const CFloatType & Float2)
```

AST · строки 4530–4540

```
4532 Если (const CFloatType* Float1 = Type1.AsNullable<CFloatType>())
4535   Возвращает !Float1->IsInhabitable() || !Float2.IsInhabitable() || (Float1->MinRanking() < Float2.MinRanking() && Float1->MaxRanking() < Float2.MinRanking()) || (Float2.MinRanking() < Float1->MinRanking() && Float2.MaxRanking() < Float1->MinRanking())
4539 Возвращает true
```

<a id="sym-1593011"></a>

## uLang::__anon71f004071511::AreDomainsDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4542 · function

```
bool uLang::__anon71f004071511::AreDomainsDistinct(const CNormalType & DomainType1,const CNormalType & DomainType2,const uint32_t UploadedAtFnVersion)
```

AST · строки 4542–4687

```
4554 Если (&DomainType1 == &DomainType2)
4556   Возвращает false
4558 Если (IsDomainTop(DomainType1) || IsDomainTop(DomainType2))
4560   Возвращает false
4562 Если (DomainType1.GetKind() == ETypeKind::Comparable)
4564   Возвращает DomainType2.GetComparability() == EComparability::Incomparable
4566 Если (DomainType2.GetKind() == ETypeKind::Comparable)
4568   Возвращает DomainType1.GetComparability() == EComparability::Incomparable
4570 Если (DomainType1.GetKind() == ETypeKind::Persistable)
4572   Возвращает !DomainType2.IsPersistable()
4574 Если (DomainType2.GetKind() == ETypeKind::Persistable)
4576   Возвращает !DomainType1.IsPersistable()
4578 Если (DomainType1.GetKind() == ETypeKind::Variable || DomainType2.GetKind() == ETypeKind::Variable)
4580   Возвращает false
4582 Если (IsBottom(DomainType1) || IsBottom(DomainType2))
4584   Возвращает false
4587 Если (!IsDomainTrueDistinct(DomainType1) && !IsDomainTrueDistinct(DomainType2))
4589   Возвращает false
4596 Если (const CNamedType* NamedType1 = DomainType1.AsNullable<CNamedType>())
4598   Возвращает IsNamedTypeDistinct(*NamedType1, DomainType2, UploadedAtFnVersion)
4600 Если (const CNamedType* NamedType2 = DomainType2.AsNullable<CNamedType>())
4602   Возвращает IsNamedTypeDistinct(*NamedType2, DomainType1, UploadedAtFnVersion)
4609 Если (const CTupleType* DomainTupleType1 = DomainType1.AsNullable<CTupleType>(); DomainTupleType1 && DomainTupleType1->Num() != 0)
4611   Возвращает IsDomainNonEmptyTupleDistinct(DomainType2, *DomainTupleType1, UploadedAtFnVersion)
4613 Если (const CTupleType* DomainTupleType2 = DomainType2.AsNullable<CTupleType>(); DomainTupleType2 && DomainTupleType2->Num() != 0)
4615   Возвращает IsDomainNonEmptyTupleDistinct(DomainType1, *DomainTupleType2, UploadedAtFnVersion)
4618 Если (!IsAnyClassDistinct(DomainType1) && !IsAnyClassDistinct(DomainType2))
4620   Возвращает false
4623 Если (const CClass* DomainClass1 = DomainType1.AsNullable<CClass>())
4625   Возвращает DomainClass1->IsStruct() ? IsStructDistinct(DomainType2, *DomainClass1) : IsClassDistinct(DomainType2, *DomainClass1, UploadedAtFnVersion)
4627 Если (const CClass* DomainClass2 = DomainType2.AsNullable<CClass>())
4629   Возвращает DomainClass2->IsStruct() ? IsStructDistinct(DomainType1, *DomainClass2) : IsClassDistinct(DomainType1, *DomainClass2, UploadedAtFnVersion)
4632 Если (const CTypeType* DomainTypeType1 = DomainType1.AsNullable<CTypeType>())
4634   Возвращает IsDomainTypeDistinct(DomainType2, *DomainTypeType1, UploadedAtFnVersion)
4636 Если (const CTypeType* DomainTypeType2 = DomainType2.AsNullable<CTypeType>())
4638   Возвращает IsDomainTypeDistinct(DomainType1, *DomainTypeType2, UploadedAtFnVersion)
4641 Если (const CPointerType* DomainPointerType1 = DomainType1.AsNullable<CPointerType>())
4643   Возвращает IsPointerDistinct(DomainType2, *DomainPointerType1, UploadedAtFnVersion)
4645 Если (const CPointerType* DomainPointerType2 = DomainType2.AsNullable<CPointerType>())
4647   Возвращает IsPointerDistinct(DomainType1, *DomainPointerType2, UploadedAtFnVersion)
4650 Если (const CReferenceType* DomainReferenceType1 = DomainType1.AsNullable<CReferenceType>())
4652   Возвращает IsReferenceDistinct(DomainType2, *DomainReferenceType1, UploadedAtFnVersion)
4654 Если (const CReferenceType* DomainReferenceType2 = DomainType2.AsNullable<CReferenceType>())
4656   Возвращает IsReferenceDistinct(DomainType1, *DomainReferenceType2, UploadedAtFnVersion)
4659 Если (const CEnumeration* DomainEnumeration1 = DomainType1.AsNullable<CEnumeration>())
4661   Возвращает IsEnumerationDistinct(DomainType2, *DomainEnumeration1)
4663 Если (const CEnumeration* DomainEnumeration2 = DomainType2.AsNullable<CEnumeration>())
4665   Возвращает IsEnumerationDistinct(DomainType1, *DomainEnumeration2)
4668 Если (const CIntType* DomainInt1 = DomainType1.AsNullable<CIntType>())
4670   Возвращает IsIntDistinct(DomainType2, *DomainInt1)
4672 Если (const CIntType* DomainInt2 = DomainType2.AsNullable<CIntType>())
4674   Возвращает IsIntDistinct(DomainType1, *DomainInt2)
4677 Если (const CFloatType* DomainFloat1 = DomainType1.AsNullable<CFloatType>())
4679   Возвращает IsFloatDistinct(DomainType2, *DomainFloat1)
4681 Если (const CFloatType* DomainFloat2 = DomainType2.AsNullable<CFloatType>())
4683   Возвращает IsFloatDistinct(DomainType1 , *DomainFloat2)
4686 Возвращает true
```

<a id="sym-1593012"></a>

## uLang::__anon71f004071511::AreDomainsDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4689 · function

```
bool uLang::__anon71f004071511::AreDomainsDistinct(const CTypeBase * DomainType1,const CTypeBase * DomainType2,const uint32_t UploadedAtFnVersion)
```

AST · строки 4689–4693

```
4691 Вызывает ULANG_ASSERTF(DomainType1 && DomainType2, "Expected non-null arguments to AreTypesDistinct")
4692 Возвращает AreDomainsDistinct(DomainType1->GetNormalType(), DomainType2->GetNormalType(), UploadedAtFnVersion)
```

<a id="sym-1593013"></a>

## uLang::SemanticTypeUtils::AreDomainsDistinct

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4696 · function

```
bool uLang::SemanticTypeUtils::AreDomainsDistinct(const CTypeBase * DomainType1,const CTypeBase * DomainType2,const uint32_t UploadedAtFnVersion)
```

AST · строки 4696–4705

```
4698 Вызывает ULANG_ASSERTF(DomainType1 && DomainType2, "Expected non-null arguments to AreTypesDistinct")
4699 Вызывает ULANG_ASSERTF( &DomainType1->GetProgram() == &DomainType2->GetProgram(), "Types '%s' and '%s' are from different programs", DomainType1->AsCode().AsCString(), DomainType2->AsCode().AsCString())
4704 Возвращает uLang::AreDomainsDistinct(DomainType1, DomainType2, UploadedAtFnVersion)
```

<a id="sym-1593014"></a>

## uLang::__anon71f004071911::IsUnknownTypeImpl

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4709 · function

```
bool uLang::__anon71f004071911::IsUnknownTypeImpl(const CTypeBase * Type,TSet<const CFlowType * > & VisitedFlowTypes)
```

AST · строки 4709–4776

```
4711 Вызывает ULANG_ASSERTF(Type, "Queried for types should never be null -- we should be using CUnknownType instead.")
4712 Если (const CFlowType* FlowType = Type->AsFlowType())
4714   Если (VisitedFlowTypes.Contains(FlowType))
4716     Возвращает false
4718   Вызывает VisitedFlowTypes.Insert(FlowType)
4719   Если (IsUnknownTypeImpl(FlowType->GetChild(), VisitedFlowTypes))
4721     Возвращает true
4723   Возвращает false
4725 Объявляет — const CNormalType& NormalType = Type->GetNormalType();
4726 Если (const CPointerType* PointerType = NormalType.AsNullable<CPointerType>())
4729   Возвращает IsUnknownTypeImpl(PointerType->NegativeValueType(), VisitedFlowTypes) || IsUnknownTypeImpl(PointerType->PositiveValueType(), VisitedFlowTypes)
4732 Иначе
4732   Если (const CReferenceType* ReferenceType = NormalType.AsNullable<CReferenceType>())
4735     Возвращает IsUnknownTypeImpl(ReferenceType->NegativeValueType(), VisitedFlowTypes) || IsUnknownTypeImpl(ReferenceType->PositiveValueType(), VisitedFlowTypes)
4738   Иначе
4738     Если (const CArrayType* ArrayType = NormalType.AsNullable<CArrayType>())
4741       Возвращает IsUnknownTypeImpl(ArrayType->GetElementType(), VisitedFlowTypes)
4743     Иначе
4743       Если (const CMapType* MapType = NormalType.AsNullable<CMapType>())
4746         Возвращает IsUnknownTypeImpl(MapType->GetKeyType(), VisitedFlowTypes) || IsUnknownTypeImpl(MapType->GetValueType(), VisitedFlowTypes)
4749       Иначе
4749         Если (const COptionType* OptionType = NormalType.AsNullable<COptionType>())
4752           Возвращает IsUnknownTypeImpl(OptionType->GetValueType(), VisitedFlowTypes)
4754         Иначе
4754           Если (const CTupleType* TupleType = NormalType.AsNullable<CTupleType>())
4757             Цикл — for (int32_t ParamIndex = 0; ParamIndex < TupleType->Num(); ++ParamIndex)
4759               Если (IsUnknownTypeImpl((*TupleType)[ParamIndex], VisitedFlowTypes))
4761                 Возвращает true
4764             Возвращает false
4766           Иначе
4766             Если (const CFunctionType* FunctionType = NormalType.AsNullable<CFunctionType>())
4769               Возвращает IsUnknownTypeImpl(&FunctionType->GetParamsType(), VisitedFlowTypes) || IsUnknownTypeImpl(&FunctionType->GetReturnType(), VisitedFlowTypes)
4772             Иначе
4774               Возвращает NormalType.IsA<CUnknownType>()
```

<a id="sym-1593015"></a>

## uLang::SemanticTypeUtils::IsUnknownType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4779 · function

```
bool uLang::SemanticTypeUtils::IsUnknownType(const CTypeBase * Type)
```

AST · строки 4779–4783

```
4781 Объявляет — TSet<const CFlowType*> VisitedFlowTypes;
4782 Возвращает IsUnknownTypeImpl(Type, VisitedFlowTypes)
```

<a id="sym-1593016"></a>

## uLang::SemanticTypeUtils::IsAttributeType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4785 · function

```
bool uLang::SemanticTypeUtils::IsAttributeType(const CTypeBase * Type)
```

AST · строки 4785–4795

```
4787 Если (const CClass* Class = Type->GetNormalType().AsNullable<CClass>())
4789   Возвращает Class->IsClass(*Type->GetProgram()._attributeClass)
4791 Иначе
4793   Возвращает false
```

<a id="sym-1593017"></a>

## uLang::SemanticTypeUtils::ForEachType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4797 · function

```
void uLang::SemanticTypeUtils::ForEachType(const CTypeBase * Type,ETypePolarity TypePolarity,const TFunction<void (const CTypeBase *,ETypePolarity)> & F)
```

AST · строки 4797–4938

```
4801 Если (!Type)
4803   Завершает вызов без значения
4805 Объявляет — const CLogicalScope* LogicalScope;
4806 Объявляет — const CNormalType& NormalType = Type->GetNormalType();
4807 Выбор ветви — switch (NormalType.GetKind())
4809   Ветка ETypeKind::Unknown
4810   Ветка ETypeKind::False
4811   Ветка ETypeKind::True
4812   Ветка ETypeKind::Void
4813   Ветка ETypeKind::Any
4814   Ветка ETypeKind::Comparable
4815   Ветка ETypeKind::Logic
4816   Ветка ETypeKind::Int
4817   Ветка ETypeKind::Rational
4818   Ветка ETypeKind::Float
4819   Ветка ETypeKind::Char8
4820   Ветка ETypeKind::Char32
4821   Ветка ETypeKind::Path
4822   Ветка ETypeKind::Range
4823   Ветка ETypeKind::Enumeration
4824   Ветка ETypeKind::Persistable
4825     Завершает вызов без значения
4827   Ветка ETypeKind::Function
4829     Объявляет — const CFunctionType& FunctionType = NormalType.AsChecked<CFunctionType>();
4830     Вызывает F(&FunctionType.GetParamsType(), FlipPolarity(TypePolarity))
4831     Вызывает F(&FunctionType.GetReturnType(), TypePolarity)
4832     Завершает вызов без значения
4835   Ветка ETypeKind::Variable
4837     Объявляет — const CTypeVariable& TypeVariable = NormalType.AsChecked<CTypeVariable>();
4838     Вызывает F(TypeVariable.GetNegativeType(), ETypePolarity::Negative)
4839     Вызывает F(TypeVariable.GetPositiveType(), ETypePolarity::Positive)
4840     Завершает вызов без значения
4843   Ветка ETypeKind::Type
4845     Объявляет — const CTypeType& TypeType = NormalType.AsChecked<CTypeType>();
4846     Вызывает F(TypeType.NegativeType(), FlipPolarity(TypePolarity))
4847     Вызывает F(TypeType.PositiveType(), TypePolarity)
4848     Завершает вызов без значения
4851   Ветка ETypeKind::Class
4852     Записывает в LogicalScope значение &NormalType.AsChecked<CClass>()
4853     Переходит к метке — goto case_LogicalScope;
4854   Ветка ETypeKind::Module
4855     Записывает в LogicalScope значение &NormalType.AsChecked<CModule>()
4856     Переходит к метке — goto case_LogicalScope;
4857   Ветка ETypeKind::Interface
4858     Записывает в LogicalScope значение &NormalType.AsChecked<CInterface>()
4859     Переходит к метке — goto case_LogicalScope;
4860     Операция — case_LogicalScope: for (const TSRef<CDefinition>& Definition : LogicalScope->GetDefinitions()) { if (const CDataDefinition* DataDefinition = Definition->AsNullable<CDataDefinition>()) { F(DataDefinition->GetType(), TypePolarity); } if (const CFunction* Function = Definition->AsNullable<CFunction>()) { F(Function->_Signature.GetFunctionType(), TypePolarity); } }
4872     Завершает вызов без значения
4874   Ветка ETypeKind::Array
4875     Вызывает F(NormalType.AsChecked<CArrayType>().GetElementType(), TypePolarity)
4876     Завершает вызов без значения
4878   Ветка ETypeKind::Generator
4879     Вызывает F(NormalType.AsChecked<CGeneratorType>().GetElementType(), TypePolarity)
4880     Завершает вызов без значения
4882   Ветка ETypeKind::Map
4884     Объявляет — const CMapType& MapType = NormalType.AsChecked<CMapType>();
4885     Вызывает F(MapType.GetKeyType(), TypePolarity)
4886     Вызывает F(MapType.GetValueType(), TypePolarity)
4887     Завершает вызов без значения
4890   Ветка ETypeKind::Pointer
4892     Объявляет — const CPointerType& PointerType = NormalType.AsChecked<CPointerType>();
4893     Вызывает F(PointerType.NegativeValueType(), FlipPolarity(TypePolarity))
4894     Вызывает F(PointerType.PositiveValueType(), TypePolarity)
4895     Завершает вызов без значения
4898   Ветка ETypeKind::Reference
4900     Объявляет — const CReferenceType& ReferenceType = NormalType.AsChecked<CReferenceType>();
4901     Вызывает F(ReferenceType.NegativeValueType(), FlipPolarity(TypePolarity))
4902     Вызывает F(ReferenceType.PositiveValueType(), TypePolarity)
4903     Завершает вызов без значения
4906   Ветка ETypeKind::Option
4907     Вызывает F(NormalType.AsChecked<COptionType>().GetValueType(), TypePolarity)
4908     Завершает вызов без значения
4910   Ветка ETypeKind::Castable
4911     Вызывает F(&NormalType.AsChecked<CCastableType>().SuperType(), TypePolarity)
4912     Завершает вызов без значения
4914   Ветка ETypeKind::Concrete
4915     Вызывает F(&NormalType.AsChecked<CConcreteType>().SuperType(), TypePolarity)
4916     Завершает вызов без значения
4918   Ветка ETypeKind::Tuple
4920     Объявляет — const CTupleType& TupleType = NormalType.AsChecked<CTupleType>();
4921     Перебор — for (const CTypeBase* ElementType : TupleType.GetElements())
4923       Вызывает F(ElementType, TypePolarity)
4925     Завершает вызов без значения
4928   Ветка ETypeKind::Named
4930     Объявляет — const CNamedType& NamedType = NormalType.AsChecked<CNamedType>();
4931     Вызывает F(NamedType.GetValueType(), TypePolarity)
4932     Завершает вызов без значения
4935   Ветка default
4936     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593018"></a>

## uLang::ForEachTypeRecursiveImpl

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4940 · function

```
void uLang::ForEachTypeRecursiveImpl(const CTypeBase * Type,ETypePolarity TypePolarity,const TFunction<void (const CTypeBase *,ETypePolarity)> & F,TArray<TPair<const CTypeBase *,ETypePolarity>> & Visited)
```

AST · строки 4940–4960

```
4945 Если (!Type)
4947   Завершает вызов без значения
4949 Если (Visited.Contains(TPair{Type, TypePolarity}))
4951   Завершает вызов без значения
4953 Вызывает Visited.Add({Type, TypePolarity})
4954 Вызывает F(Type, TypePolarity)
4955 Вызывает SemanticTypeUtils::ForEachType( Type, TypePolarity, [&](const CTypeBase* Type, ETypePolarity TypePolarity) { ForEachTypeRecursiveImpl(Type, TypePolarity, F, Visited); })
```

<a id="sym-1593019"></a>

## uLang::ForEachTypeRecursiveImpl::__anon71f004071a02

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4957 · function

```
uLang::ForEachTypeRecursiveImpl::__anon71f004071a02(const CTypeBase* Type, ETypePolarity TypePolarity)
```

Лямбда AST · строки 4957–4959

```
4957 Захват лямбды — [&]
4958 Вызывает ForEachTypeRecursiveImpl(Type, TypePolarity, F, Visited)
```

<a id="sym-1593020"></a>

## uLang::SemanticTypeUtils::ForEachTypeRecursive

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4962 · function

```
void uLang::SemanticTypeUtils::ForEachTypeRecursive(TArray<TPair<const CTypeBase *,ETypePolarity>> & Visited,const CTypeBase * Type,ETypePolarity TypePolarity,const TFunction<void (const CTypeBase *,ETypePolarity)> & F)
```

Передаёт управление ForEachTypeRecursiveImpl с аргументами Type, TypePolarity, F, Visited. Сам вызов записан как отдельная инструкция.

AST · строки 4962–4968

```
4967 Вызывает ForEachTypeRecursiveImpl(Type, TypePolarity, F, Visited)
```

<a id="sym-1593021"></a>

## uLang::SemanticTypeUtils::ForEachTypeRecursive

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4970 · function

```
void uLang::SemanticTypeUtils::ForEachTypeRecursive(const CTypeBase * Type,ETypePolarity TypePolarity,const TFunction<void (const CTypeBase *,ETypePolarity)> & F)
```

AST · строки 4970–4976

```
4974 Объявляет — TArray<TPair<const CTypeBase*, ETypePolarity>> Visited;
4975 Вызывает SemanticTypeUtils::ForEachTypeRecursive(Visited, Type, TypePolarity, F)
```

<a id="sym-1593022"></a>

## uLang::SemanticTypeUtils::VisitAllDefinitions

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 4978 · function

```
void uLang::SemanticTypeUtils::VisitAllDefinitions(const CTypeBase * Type,const CAstPackage * VisitorPackage,const TFunction<void (const CDefinition &,const CSymbol &)> & Functor)
```

AST · строки 4978–5160

```
4980 Объявляет — const CNormalType& NormalType = Type->GetNormalType();
4981 Выбор ветви — switch (NormalType.GetKind())
4983   Ветка ETypeKind::Unknown
4984   Ветка ETypeKind::False
4985   Ветка ETypeKind::True
4986   Ветка ETypeKind::Void
4987   Ветка ETypeKind::Logic
4988   Ветка ETypeKind::Int
4989   Ветка ETypeKind::Rational
4990   Ветка ETypeKind::Float
4991   Ветка ETypeKind::Char8
4992   Ветка ETypeKind::Char32
4993   Ветка ETypeKind::Path
4994   Ветка ETypeKind::Range
4995   Ветка ETypeKind::Any
4996   Ветка ETypeKind::Comparable
4997   Ветка ETypeKind::Persistable
4998     Завершает вызов без значения
5000   Ветка ETypeKind::Interface
5002     Объявляет — const CInterface& Interface = NormalType.AsChecked<CInterface>();
5003     Вызывает Functor(*Interface._GeneralizedInterface, Interface.GetName())
5004     Если (&Interface == Interface._GeneralizedInterface)
5006       Завершает вызов без значения
5008     Если (VisitorPackage && !VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeArguments(VisitorPackage->_UploadedAtFNVersion))
5010       Завершает вызов без значения
5012     Перебор — for (auto [TypeVariable, NegativeType, PositiveType] : Interface._TypeVariableSubstitutions)
5014       Вызывает VisitAllDefinitions(NegativeType, VisitorPackage, Functor)
5015       Вызывает VisitAllDefinitions(PositiveType, VisitorPackage, Functor)
5017     Завершает вызов без значения
5020   Ветка ETypeKind::Class
5022     Объявляет — const CClass& Class = NormalType.AsChecked<CClass>();
5023     Вызывает Functor(*Class.Definition(), Class.Definition()->GetName())
5024     Если (&Class == Class._GeneralizedClass)
5026       Завершает вызов без значения
5028     Если (VisitorPackage && !VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeArguments(VisitorPackage->_UploadedAtFNVersion))
5030       Завершает вызов без значения
5032     Перебор — for (auto [TypeVariable, NegativeType, PositiveType] : Class._TypeVariableSubstitutions)
5034       Вызывает VisitAllDefinitions(NegativeType, VisitorPackage, Functor)
5035       Вызывает VisitAllDefinitions(PositiveType, VisitorPackage, Functor)
5037     Завершает вызов без значения
5040   Ветка ETypeKind::Variable
5042     Объявляет — const CTypeVariable& TypeVariable = NormalType.AsChecked<CTypeVariable>();
5043     Если (VisitorPackage && !VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeArguments(VisitorPackage->_UploadedAtFNVersion))
5045       Завершает вызов без значения
5047     Если (!TypeVariable._NegativeTypeVariable)
5049       Завершает вызов без значения
5051     Вызывает VisitAllDefinitions(TypeVariable.GetPositiveType(), VisitorPackage, Functor)
5052     Завершает вызов без значения
5055   Ветка ETypeKind::Module
5056   Ветка ETypeKind::Enumeration
5058     Объявляет — const CNominalType& NominalType = *NormalType.AsNominalType();
5059     Вызывает Functor(*NominalType.Definition(), NominalType.Definition()->GetName())
5060     Завершает вызов без значения
5063   Ветка ETypeKind::Array
5064     Вызывает VisitAllDefinitions(NormalType.AsChecked<CArrayType>().GetElementType(), VisitorPackage, Functor)
5065     Завершает вызов без значения
5067   Ветка ETypeKind::Generator
5068     Вызывает VisitAllDefinitions(NormalType.AsChecked<CGeneratorType>().GetElementType(), VisitorPackage, Functor)
5069     Завершает вызов без значения
5071   Ветка ETypeKind::Map
5073     Объявляет — const CMapType& MapType = NormalType.AsChecked<CMapType>();
5074     Вызывает VisitAllDefinitions(MapType.GetKeyType(), VisitorPackage, Functor)
5075     Вызывает VisitAllDefinitions(MapType.GetValueType(), VisitorPackage, Functor)
5076     Завершает вызов без значения
5079   Ветка ETypeKind::Pointer
5081     Объявляет — const CPointerType& PointerType = NormalType.AsChecked<CPointerType>();
5082     Вызывает VisitAllDefinitions(PointerType.NegativeValueType(), VisitorPackage, Functor)
5083     Вызывает VisitAllDefinitions(PointerType.PositiveValueType(), VisitorPackage, Functor)
5084     Завершает вызов без значения
5087   Ветка ETypeKind::Reference
5089     Объявляет — const CReferenceType& ReferenceType = NormalType.AsChecked<CReferenceType>();
5090     Вызывает VisitAllDefinitions(ReferenceType.NegativeValueType(), VisitorPackage, Functor)
5091     Вызывает VisitAllDefinitions(ReferenceType.PositiveValueType(), VisitorPackage, Functor)
5092     Завершает вызов без значения
5095   Ветка ETypeKind::Option
5096     Вызывает VisitAllDefinitions(NormalType.AsChecked<COptionType>().GetValueType(), VisitorPackage, Functor)
5097     Завершает вызов без значения
5099   Ветка ETypeKind::Type
5101     Объявляет — const CTypeType& TypeType = NormalType.AsChecked<CTypeType>();
5102     Если (TypeType.PositiveType() == &TypeType.GetProgram()._anyType)
5105       Вызывает VisitAllDefinitions(TypeType.NegativeType(), VisitorPackage, Functor)
5107     Иначе
5111       Вызывает VisitAllDefinitions(TypeType.PositiveType(), VisitorPackage, Functor)
5113     Завершает вызов без значения
5116   Ветка ETypeKind::Castable
5117     Вызывает VisitAllDefinitions(&NormalType.AsChecked<CCastableType>().SuperType(), VisitorPackage, Functor)
5118     Завершает вызов без значения
5120   Ветка ETypeKind::Concrete
5121     Вызывает VisitAllDefinitions(&NormalType.AsChecked<CConcreteType>().SuperType(), VisitorPackage, Functor)
5122     Завершает вызов без значения
5124   Ветка ETypeKind::Tuple
5126     Объявляет — const CTupleType& TupleType = NormalType.AsChecked<CTupleType>();
5127     Перебор — for (const CTypeBase* ElementType : TupleType.GetElements())
5129       Вызывает VisitAllDefinitions(ElementType, VisitorPackage, Functor)
5131     Завершает вызов без значения
5134   Ветка ETypeKind::Function
5136     Объявляет — const CFunctionType& FunctionType = NormalType.AsChecked<CFunctionType>();
5137     Вызывает VisitAllDefinitions(&FunctionType.GetParamsType(), VisitorPackage, Functor)
5138     Вызывает VisitAllDefinitions(&FunctionType.GetReturnType(), VisitorPackage, Functor)
5139     Перебор — for (const CTypeVariable* TypeVariable : FunctionType.GetTypeVariables())
5141       Если (VisitorPackage && !VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeArguments(VisitorPackage->_UploadedAtFNVersion))
5143         Переходит к следующей итерации — continue;
5145       Вызывает VisitAllDefinitions(TypeVariable, VisitorPackage, Functor)
5147     Завершает вызов без значения
5150   Ветка ETypeKind::Named
5152     Объявляет — const CNamedType& NamedType = NormalType.AsChecked<CNamedType>();
5153     Вызывает VisitAllDefinitions(NamedType.GetValueType(), VisitorPackage, Functor)
5154     Завершает вызов без значения
5157   Ветка default
5158     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593023"></a>

## uLang::SemanticTypeUtils::ForEachDataType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5162 · function

```
void uLang::SemanticTypeUtils::ForEachDataType(const CTypeBase * Type,const TFunction<void (const CTypeBase *)> & F)
```

AST · строки 5162–5272

```
5164 Объявляет — const CLogicalScope* LogicalScope;
5165 Объявляет — const CNormalType& NormalType = Type->GetNormalType();
5166 Выбор ветви — switch (NormalType.GetKind())
5168   Ветка ETypeKind::Unknown
5169   Ветка ETypeKind::False
5170   Ветка ETypeKind::True
5171   Ветка ETypeKind::Void
5172   Ветка ETypeKind::Any
5173   Ветка ETypeKind::Comparable
5174   Ветка ETypeKind::Logic
5175   Ветка ETypeKind::Int
5176   Ветка ETypeKind::Rational
5177   Ветка ETypeKind::Float
5178   Ветка ETypeKind::Char8
5179   Ветка ETypeKind::Char32
5180   Ветка ETypeKind::Path
5181   Ветка ETypeKind::Range
5182   Ветка ETypeKind::Type
5183   Ветка ETypeKind::Enumeration
5184   Ветка ETypeKind::Function
5185   Ветка ETypeKind::Variable
5186   Ветка ETypeKind::Persistable
5187     Завершает вызов без значения
5189   Ветка ETypeKind::Class
5190     Записывает в LogicalScope значение &NormalType.AsChecked<CClass>()
5191     Переходит к метке — goto case_LogicalScope;
5192   Ветка ETypeKind::Module
5193     Записывает в LogicalScope значение &NormalType.AsChecked<CModule>()
5194     Переходит к метке — goto case_LogicalScope;
5195   Ветка ETypeKind::Interface
5196     Записывает в LogicalScope значение &NormalType.AsChecked<CInterface>()
5197     Переходит к метке — goto case_LogicalScope;
5198     Операция — case_LogicalScope: for (const TSRef<CDefinition>& Definition : LogicalScope->GetDefinitions()) { if (const CDataDefinition* DataDefinition = Definition->AsNullable<CDataDefinition>()) { F(DataDefinition->GetType()); } }
5206     Завершает вызов без значения
5208   Ветка ETypeKind::Array
5209     Вызывает F(NormalType.AsChecked<CArrayType>().GetElementType())
5210     Завершает вызов без значения
5212   Ветка ETypeKind::Generator
5213     Вызывает F(NormalType.AsChecked<CGeneratorType>().GetElementType())
5214     Завершает вызов без значения
5216   Ветка ETypeKind::Map
5218     Объявляет — const CMapType& MapType = NormalType.AsChecked<CMapType>();
5219     Вызывает F(MapType.GetKeyType())
5220     Вызывает F(MapType.GetValueType())
5221     Завершает вызов без значения
5224   Ветка ETypeKind::Pointer
5226     Объявляет — const CPointerType& PointerType = NormalType.AsChecked<CPointerType>();
5227     Вызывает F(PointerType.NegativeValueType())
5228     Вызывает F(PointerType.PositiveValueType())
5229     Завершает вызов без значения
5232   Ветка ETypeKind::Reference
5234     Объявляет — const CReferenceType& ReferenceType = NormalType.AsChecked<CReferenceType>();
5235     Вызывает F(ReferenceType.NegativeValueType())
5236     Вызывает F(ReferenceType.PositiveValueType())
5237     Завершает вызов без значения
5240   Ветка ETypeKind::Option
5241     Вызывает F(NormalType.AsChecked<COptionType>().GetValueType())
5242     Завершает вызов без значения
5244   Ветка ETypeKind::Castable
5245     Вызывает F(&NormalType.AsChecked<CCastableType>().SuperType())
5246     Завершает вызов без значения
5248   Ветка ETypeKind::Concrete
5249     Вызывает F(&NormalType.AsChecked<CConcreteType>().SuperType())
5250     Завершает вызов без значения
5252   Ветка ETypeKind::Tuple
5254     Объявляет — const CTupleType& TupleType = NormalType.AsChecked<CTupleType>();
5255     Перебор — for (const CTypeBase* ElementType : TupleType.GetElements())
5257       Вызывает F(ElementType)
5259     Завершает вызов без значения
5262   Ветка ETypeKind::Named
5264     Объявляет — const CNamedType& NamedType = NormalType.AsChecked<CNamedType>();
5265     Вызывает F(NamedType.GetValueType())
5266     Завершает вызов без значения
5269   Ветка default
5270     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593024"></a>

## uLang::ForEachDataTypeRecursiveImpl

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5274 · function

```
void uLang::ForEachDataTypeRecursiveImpl(const CTypeBase * Type,const TFunction<void (const CTypeBase *)> & F,TArray<const CTypeBase * > & Visited)
```

AST · строки 5274–5286

```
5276 Если (Visited.Contains(Type))
5278   Завершает вызов без значения
5280 Вызывает Visited.Add(Type)
5281 Вызывает F(Type)
5282 Вызывает SemanticTypeUtils::ForEachDataType(Type, [&](const CTypeBase* DataType) { ForEachDataTypeRecursiveImpl(DataType, F, Visited); })
```

<a id="sym-1593025"></a>

## uLang::ForEachDataTypeRecursiveImpl::__anon71f004071b02

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5283 · function

```
uLang::ForEachDataTypeRecursiveImpl::__anon71f004071b02(const CTypeBase* DataType)
```

Лямбда AST · строки 5283–5285

```
5282 Захват лямбды — [&]
5284 Вызывает ForEachDataTypeRecursiveImpl(DataType, F, Visited)
```

<a id="sym-1593026"></a>

## uLang::SemanticTypeUtils::ForEachDataTypeRecursive

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5288 · function

```
void uLang::SemanticTypeUtils::ForEachDataTypeRecursive(const CTypeBase * Type,const TFunction<void (const CTypeBase *)> & F)
```

AST · строки 5288–5292

```
5290 Объявляет — TArray<const CTypeBase*> Visited;
5291 Вызывает ForEachDataTypeRecursiveImpl(Type, F, Visited)
```

<a id="sym-1593027"></a>

## uLang::__anon71f004071c11::Combine

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5296 · function

```
SemanticTypeUtils::EIsEditable uLang::__anon71f004071c11::Combine(SemanticTypeUtils::EIsEditable lhs,SemanticTypeUtils::EIsEditable rhs)
```

AST · строки 5296–5299

```
5298 Возвращает (lhs != SemanticTypeUtils::EIsEditable::Yes ? lhs : rhs)
```

<a id="sym-1593028"></a>

## uLang::SemanticTypeUtils::IsEditableToCMessage

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5302 · function

```
const char * uLang::SemanticTypeUtils::IsEditableToCMessage(EIsEditable IsEditable)
```

AST · строки 5302–5320

```
5304 Выбор ветви — switch (IsEditable)
5306   Ветка SemanticTypeUtils::EIsEditable::CastableTypesNotEditable
5307     Возвращает "The editable attribute is not supported for types that require the castable attribute."
5308   Ветка SemanticTypeUtils::EIsEditable::NotEditableType
5309     Возвращает "The editable attribute is not supported for data definitions of this type."
5310   Ветка SemanticTypeUtils::EIsEditable::MissingConcrete
5311     Возвращает "The editable attribute is not supported for structs that aren't concrete."
5312   Ветка SemanticTypeUtils::EIsEditable::Yes
5313     Возвращает "The editable attribute can be used here."
5315   Ветка SemanticTypeUtils::EIsEditable::ClassifiableSubsetParametricArgumentInvalid
5316     Возвращает "The `classifiable_subset` class currently only supports `tag` as parametric argument if marked as @editable."
5317   Ветка default
5318     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593029"></a>

## uLang::SemanticTypeUtils::IsMessageType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5322 · function

```
bool uLang::SemanticTypeUtils::IsMessageType(const CTypeBase * Type,uint32_t UploadedAtFnVersion)
```

AST · строки 5322–5327

```
5324 Объявляет — const CClassDefinition* _messageClass = Type->GetProgram()._message_class.Get();
5325 Вызывает ULANG_ASSERTF(_messageClass, "Verse message type is missing!")
5326 Возвращает IsSubtype(Type, _messageClass, UploadedAtFnVersion)
```

<a id="sym-1593030"></a>

## uLang::SemanticTypeUtils::IsLeaderboardType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5329 · function

```
bool uLang::SemanticTypeUtils::IsLeaderboardType(const CTypeBase * Type,uint32_t UploadedAtFnVersion)
```

AST · строки 5329–5336

```
5331 Если (const CClassDefinition* LeaderboardClass = Type->GetProgram().GetLeaderboardClassDefinition())
5333   Возвращает IsSubtype(Type, LeaderboardClass, UploadedAtFnVersion)
5335 Возвращает false
```

<a id="sym-1593031"></a>

## uLang::SemanticTypeUtils::IsEntitlementType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5338 · function

```
bool uLang::SemanticTypeUtils::IsEntitlementType(const CTypeBase * Type,uint32_t UploadedAtFnVersion)
```

AST · строки 5338–5345

```
5340 Если (const CClassDefinition* EntitlementClass = Type->GetProgram().GetEntitlementClassDefinition())
5342   Возвращает IsSubtype(Type, EntitlementClass, UploadedAtFnVersion)
5344 Возвращает false
```

<a id="sym-1593032"></a>

## uLang::SemanticTypeUtils::IsAgentTypeExclusive

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5347 · function

```
bool uLang::SemanticTypeUtils::IsAgentTypeExclusive(const CTypeBase * Type)
```

AST · строки 5347–5352

```
5349 Объявляет — const CClass* TypeAsClass = Type ? Type->GetNormalType().AsNullable<CClass>() : nullptr;
5350 Объявляет — const CClass* TypeAsPositiveClass = TypeAsClass ? &AsPositiveClass(*TypeAsClass) : nullptr;
5351 Возвращает TypeAsPositiveClass && (TypeAsPositiveClass == Type->GetNormalType().GetProgram()._agent_class.Get())
```

<a id="sym-1593033"></a>

## uLang::SemanticTypeUtils::IsEditableType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5354 · function

```
SemanticTypeUtils::EIsEditable uLang::SemanticTypeUtils::IsEditableType(const uLang::CTypeBase * Type,const CAstPackage * ContextPackage)
```

AST · строки 5354–5458

```
5356 Объявляет — const CNormalType& NormalType = Type->GetNormalType();
5360 Если (const CTypeType* TypeType = NormalType.AsNullable<CTypeType>(); TypeType && TypeType->PositiveType()->GetNormalType().IsA<CCastableType>())
5362   Возвращает EIsEditable::CastableTypesNotEditable
5364 Если (NormalType.GetKind() == Cases< ETypeKind::Logic, // ETypeKind::Char8, Not supported since it would show up as unsigned 8-bit integer // ETypeKind::Char32, Not supported since it would show up as unsigned 32-bit integer ETypeKind::Int, ETypeKind::Float, ETypeKind::Enumeration, ETypeKind::Rational>)
5373   Возвращает EIsEditable::Yes
5375 Иначе
5375   Если (IsStringType(NormalType))
5377     Возвращает EIsEditable::Yes
5379   Иначе
5379     Если (const CArrayType* ArrayType = NormalType.AsNullable<CArrayType>())
5381       Возвращает IsEditableType(ArrayType->GetElementType(), ContextPackage)
5383     Иначе
5383       Если (const CMapType* MapType = NormalType.AsNullable<CMapType>())
5385         Возвращает Combine(IsEditableType(MapType->GetKeyType(), ContextPackage), IsEditableType(MapType->GetValueType(), ContextPackage))
5388       Иначе
5388         Если (const CPointerType* PointerType = NormalType.AsNullable<CPointerType>())
5390           Возвращает Combine(IsEditableType(PointerType->PositiveValueType(), ContextPackage), IsEditableType(PointerType->NegativeValueType(), ContextPackage))
5393         Иначе
5393           Если (const CTypeType* TypeType = NormalType.AsNullable<CTypeType>())
5395             Объявляет — const CNormalType* NormalPositiveType = &TypeType->PositiveType()->GetNormalType();
5396             Если (NormalPositiveType->GetKind() == ETypeKind::Any)
5399               Возвращает EIsEditable::NotEditableType
5403             Если (TypeType->NegativeType()->GetNormalType().IsA<CFalseType>() && !TypeType->PositiveType()->GetNormalType().IsA<CAnyType>())
5406               Если (VerseFN::UploadedAtFNVersion::DisallowNonClassEditableSubtypes(ContextPackage->_UploadedAtFNVersion))
5409                 Возвращает IsEditableClassType(TypeType->PositiveType())
5411               Иначе
5415                 Возвращает TypeType->PositiveType()->GetNormalType().GetKind() != ETypeKind::Any ? EIsEditable::Yes : EIsEditable::NotEditableType
5419             Возвращает EIsEditable::Yes
5421           Иначе
5421             Если (IsMessageType(&NormalType, ContextPackage->_UploadedAtFNVersion))
5423               Возвращает EIsEditable::Yes
5425             Иначе
5425               Если (const CTypeVariable* TypeVariable = NormalType.AsNullable<CTypeVariable>())
5427                 Если (VerseFN::UploadedAtFNVersion::DisallowEditableInstancesOfTypeVariables(ContextPackage->_UploadedAtFNVersion))
5429                   Возвращает EIsEditable::NotEditableType
5431                 Иначе
5433                   Возвращает IsEditableType(TypeVariable->GetPositiveType()->GetNormalType().AsChecked<CTypeType>().PositiveType(), ContextPackage)
5436               Иначе
5436                 Если (const CTupleType* Tuple = NormalType.AsNullable<CTupleType>())
5438                   Перебор — for (const CTypeBase* ElementType : Tuple->GetElements())
5440                     Объявляет — EIsEditable Result = IsEditableType(ElementType, ContextPackage);
5441                     Если (Result != EIsEditable::Yes)
5443                       Возвращает Result
5446                   Возвращает EIsEditable::Yes
5448                 Иначе
5448                   Если (const COptionType* OptionType = NormalType.AsNullable<COptionType>())
5451                     Если (const uLang::CTypeBase* ValueType = OptionType->GetValueType())
5453                       Возвращает IsEditableType(ValueType, ContextPackage)
5457 Возвращает IsEditableClassType(Type)
```

<a id="sym-1593034"></a>

## uLang::SemanticTypeUtils::IsEditableClassType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5460 · function

```
SemanticTypeUtils::EIsEditable uLang::SemanticTypeUtils::IsEditableClassType(const uLang::CTypeBase * Type)
```

AST · строки 5460–5507

```
5462 Объявляет — using namespace uLang;
5464 Объявляет — ETypeConstraintFlags ConstraintFlags = ETypeConstraintFlags::None;
5465 Объявляет — const CTypeBase& FlatType = StripCastableAndConcrete(*Type, ConstraintFlags);
5466 Объявляет — const CNormalType& NormalType = FlatType.GetNormalType();
5467 Если (const CClass* Class = NormalType.AsNullable<CClass>())
5473   Если (Class->GetScopePath('/', EPathMode::Default) == "Verse.org/Verse/classifiable_subset")
5475     Перебор — for (const STypeVariableSubstitution& Substitution : Class->_TypeVariableSubstitutions)
5477       Если (Substitution._TypeVariable->_ExplicitParam && Substitution._TypeVariable->_NegativeTypeVariable && Substitution._PositiveType)
5479         Объявляет — const CNormalType& SubstitutionNormalType = Substitution._PositiveType->GetNormalType();
5480         Объявляет — const CClass* SubstitutionNormalClass = SubstitutionNormalType.IsA<CClass>() ? &SubstitutionNormalType.AsChecked<CClass>() : nullptr;
5482         Если (SubstitutionNormalClass && SubstitutionNormalClass->GetScopePath('/', EPathMode::Default) == "Verse.org/Simulation/Tags/tag")
5484           Переходит к следующей итерации — continue;
5487         Возвращает EIsEditable::ClassifiableSubsetParametricArgumentInvalid
5492   Возвращает (Class->IsStruct() && !Class->IsExplicitlyConcrete()) ? EIsEditable::MissingConcrete : EIsEditable::Yes
5494 Если (NormalType.IsA<CInterface>())
5496   Возвращает EIsEditable::Yes
5498 Если (const CTypeVariable* TypeVariable = NormalType.AsNullable<CTypeVariable>())
5500   Возвращает IsEditableClassType(TypeVariable->GetPositiveType()->GetNormalType().AsChecked<CTypeType>().PositiveType())
5502 Если (Enum_HasAnyFlags(ConstraintFlags, ETypeConstraintFlags::Concrete))
5504   Возвращает IsEditableClassType(&NormalType)
5506 Возвращает EIsEditable::NotEditableType
```

<a id="sym-1593035"></a>

## uLang::SemanticTypeUtils::RemovePointer

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5509 · function

```
const CTypeBase * uLang::SemanticTypeUtils::RemovePointer(const CTypeBase * Type,ETypePolarity Polarity)
```

AST · строки 5509–5522

```
5511 Если (!Type)
5513   Возвращает nullptr
5516 Если (auto PointerType = Type->GetNormalType().AsNullable<CPointerType>())
5518   Записывает в Type значение Polarity == ETypePolarity::Negative ? PointerType->NegativeValueType() : PointerType->PositiveValueType()
5521 Возвращает Type
```

<a id="sym-1593036"></a>

## uLang::SemanticTypeUtils::RemoveReference

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5524 · function

```
const CTypeBase * uLang::SemanticTypeUtils::RemoveReference(const CTypeBase * Type,ETypePolarity Polarity)
```

AST · строки 5524–5537

```
5526 Если (!Type)
5528   Возвращает nullptr
5531 Если (auto RefType = Type->GetNormalType().AsNullable<CReferenceType>())
5533   Записывает в Type значение Polarity == ETypePolarity::Negative ? RefType->NegativeValueType() : RefType->PositiveValueType()
5536 Возвращает Type
```

<a id="sym-1593037"></a>

## uLang::SemanticTypeUtils::StripCastableAndConcrete

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5539 · function

```
const CTypeBase & uLang::SemanticTypeUtils::StripCastableAndConcrete(const CTypeBase & Type,ETypeConstraintFlags & ConstraintFlags)
```

Границы Ctags · строки 5539–5559

```
5541 Цикл — for (const CTypeBase* I = &Type;;)
5543   Объявляет — const CNormalType& NormalType = I->GetNormalType();
5544   Если (const CCastableType* CastableType = NormalType.AsNullable<CCastableType>())
5546     Обновляет ConstraintFlags операцией |= с ETypeConstraintFlags::Castable
5547     Записывает в I значение &CastableType->SuperType()
5549   Иначе
5549     Если (const CConcreteType* ConcreteType = NormalType.AsNullable<CConcreteType>())
5551       Обновляет ConstraintFlags операцией |= с ETypeConstraintFlags::Concrete
5552       Записывает в I значение &ConcreteType->SuperType()
5554     Иначе
5556       Возвращает *I
```

<a id="sym-1593038"></a>

## uLang::SemanticTypeUtils::StripVariableAndConstraints

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5561 · function

```
const CNormalType & uLang::SemanticTypeUtils::StripVariableAndConstraints(const CNormalType & Type)
```

Границы Ctags · строки 5561–5565

```
5563 Объявляет — ETypeConstraintFlags ConstraintFlags = ETypeConstraintFlags::None;
5564 Возвращает StripVariableAndConstraints(Type, ConstraintFlags)
```

<a id="sym-1593039"></a>

## uLang::SemanticTypeUtils::StripVariableAndConstraints

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5567 · function

```
const CNormalType & uLang::SemanticTypeUtils::StripVariableAndConstraints(const CNormalType & Type,ETypeConstraintFlags & OutConstraintFlags)
```

Границы Ctags · строки 5567–5600

```
5569 Записывает в OutConstraintFlags значение ETypeConstraintFlags::None
5570 Объявляет — const CNormalType* I = &Type;
5571 Объявляет — TSet<const CTypeVariable*> VisitedTypeVariables;
5572 Цикл — for (;;)
5574   Если (const CTypeVariable* TypeVariable = I->AsNullable<CTypeVariable>())
5576     Если (VisitedTypeVariables.Contains(TypeVariable))
5578       Возвращает Type.GetProgram()._anyType
5580     Вызывает VisitedTypeVariables.Insert(TypeVariable)
5581     Объявляет — const CTypeType& TypeType = TypeVariable->GetPositiveType()->GetNormalType().AsChecked<CTypeType>();
5582     Записывает в I значение &TypeType.PositiveType()->GetNormalType()
5584   Иначе
5584     Если (const CCastableType* CastableType = I->AsNullable<CCastableType>())
5586       Записывает в I значение &CastableType->SuperType().GetNormalType()
5587       Обновляет OutConstraintFlags операцией |= с ETypeConstraintFlags::Castable
5589     Иначе
5589       Если (const CConcreteType* ConcreteType = I->AsNullable<CConcreteType>())
5591         Записывает в I значение &ConcreteType->SuperType().GetNormalType()
5592         Обновляет OutConstraintFlags операцией |= с ETypeConstraintFlags::Concrete
5594       Иначе
5596         Выходит из ближайшего цикла или switch — break;
5599 Возвращает *I
```

<a id="sym-1593040"></a>

## uLang::SemanticTypeUtils::EnclosingClassOfDataDefinition

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5602 · function

```
CClassDefinition * uLang::SemanticTypeUtils::EnclosingClassOfDataDefinition(const CDataDefinition * Def)
```

AST · строки 5602–5617

```
5604 Если (!Def)
5606   Возвращает nullptr
5608 Если (CDefinition* MaybeClass = const_cast<CDefinition*>(Def->_EnclosingScope.ScopeAsDefinition()))
5610   Если (auto* ClassDef = MaybeClass->AsNullable<CClassDefinition>(); ClassDef && ClassDef->_StructOrClass == EStructOrClass::Class)
5613     Возвращает ClassDef
5616 Возвращает nullptr
```

<a id="sym-1593041"></a>

## uLang::SemanticTypeUtils::DecayReference

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5619 · function

```
const CTypeBase * uLang::SemanticTypeUtils::DecayReference(const CTypeBase * Type)
```

AST · строки 5619–5626

```
5621 Если (!Type)
5623   Возвращает nullptr
5625 Возвращает DecayReference(*Type)
```

<a id="sym-1593042"></a>

## uLang::SemanticTypeUtils::DecayReference

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5628 · function

```
const CTypeBase * uLang::SemanticTypeUtils::DecayReference(const CTypeBase & Type)
```

AST · строки 5628–5636

```
5630 Объявляет — const CReferenceType* ReferenceType = Type.GetNormalType().AsNullable<CReferenceType>();
5631 Если (!ReferenceType)
5633   Возвращает &Type
5635 Возвращает ReferenceType->PositiveValueType()
```

<a id="sym-1593043"></a>

## uLang::SemanticTypeUtils::FillTypeVariablePolaritiesImpl

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5638 · function

```
void uLang::SemanticTypeUtils::FillTypeVariablePolaritiesImpl(const CTypeBase * Type,ETypePolarity Polarity,STypeVariablePolarities & TypeVariablePolarities,TArray<SNormalTypePolarity> & Visited)
```

AST · строки 5638–5901

```
5644 Объявляет — const CNormalType& NormalType = Type->GetNormalType();
5645 Если (auto Last = Visited.end(); uLang::Find(Visited.begin(), Last, SNormalTypePolarity{&NormalType, Polarity}) != Last)
5647   Завершает вызов без значения
5649 Вызывает Visited.Add({&NormalType, Polarity})
5650 Выбор ветви — switch (NormalType.GetKind())
5652   Ветка ETypeKind::Unknown
5653   Ветка ETypeKind::False
5654   Ветка ETypeKind::True
5655   Ветка ETypeKind::Void
5656   Ветка ETypeKind::Any
5657   Ветка ETypeKind::Comparable
5658   Ветка ETypeKind::Persistable
5659   Ветка ETypeKind::Logic
5660   Ветка ETypeKind::Int
5661   Ветка ETypeKind::Rational
5662   Ветка ETypeKind::Float
5663   Ветка ETypeKind::Char8
5664   Ветка ETypeKind::Char32
5665   Ветка ETypeKind::Path
5666   Ветка ETypeKind::Range
5667   Ветка ETypeKind::Module
5668   Ветка ETypeKind::Enumeration
5669     Выходит из ближайшего цикла или switch — break;
5670   Ветка ETypeKind::Class
5672     Объявляет — const CClass& Class = NormalType.AsChecked<CClass>();
5673     Если (Class.GetParentScope()->GetKind() != CScope::EKind::Function)
5675       Выходит из ближайшего цикла или switch — break;
5677     Если (const CClass* Superclass = Class._Superclass)
5679       Вызывает FillTypeVariablePolaritiesImpl(Superclass, Polarity, TypeVariablePolarities, Visited)
5681     Перебор — for (const CInterface* SuperInterface : Class._SuperInterfaces)
5683       Вызывает FillTypeVariablePolaritiesImpl(SuperInterface, Polarity, TypeVariablePolarities, Visited)
5685     Перебор — for (CDataDefinition* DataMember : Class.GetDefinitionsOfKind<CDataDefinition>())
5687       Вызывает FillTypeVariablePolaritiesImpl( DataMember->GetType(), Polarity, TypeVariablePolarities, Visited)
5693     Перебор — for (CFunction* Function : Class.GetDefinitionsOfKind<CFunction>())
5695       Вызывает FillTypeVariablePolaritiesImpl( Function->_Signature.GetFunctionType(), Polarity, TypeVariablePolarities, Visited)
5701     Выходит из ближайшего цикла или switch — break;
5703   Ветка ETypeKind::Array
5704     Вызывает FillTypeVariablePolaritiesImpl( NormalType.AsChecked<CArrayType>().GetElementType(), Polarity, TypeVariablePolarities, Visited)
5709     Выходит из ближайшего цикла или switch — break;
5710   Ветка ETypeKind::Generator
5711     Вызывает FillTypeVariablePolaritiesImpl( NormalType.AsChecked<CGeneratorType>().GetElementType(), Polarity, TypeVariablePolarities, Visited)
5716     Выходит из ближайшего цикла или switch — break;
5717   Ветка ETypeKind::Map
5719     Объявляет — const CMapType& MapType = NormalType.AsChecked<CMapType>();
5720     Вызывает FillTypeVariablePolaritiesImpl( MapType.GetKeyType(), Polarity, TypeVariablePolarities, Visited)
5725     Вызывает FillTypeVariablePolaritiesImpl( MapType.GetValueType(), Polarity, TypeVariablePolarities, Visited)
5730     Выходит из ближайшего цикла или switch — break;
5732   Ветка ETypeKind::Pointer
5734     Объявляет — const CPointerType& PointerType = NormalType.AsChecked<CPointerType>();
5735     Вызывает FillTypeVariablePolaritiesImpl( PointerType.NegativeValueType(), FlipPolarity(Polarity), TypeVariablePolarities, Visited)
5740     Вызывает FillTypeVariablePolaritiesImpl( PointerType.PositiveValueType(), Polarity, TypeVariablePolarities, Visited)
5745     Выходит из ближайшего цикла или switch — break;
5747   Ветка ETypeKind::Reference
5749     Объявляет — const CReferenceType& ReferenceType = NormalType.AsChecked<CReferenceType>();
5750     Вызывает FillTypeVariablePolaritiesImpl( ReferenceType.NegativeValueType(), FlipPolarity(Polarity), TypeVariablePolarities, Visited)
5755     Вызывает FillTypeVariablePolaritiesImpl( ReferenceType.PositiveValueType(), Polarity, TypeVariablePolarities, Visited)
5760     Выходит из ближайшего цикла или switch — break;
5762   Ветка ETypeKind::Option
5763     Вызывает FillTypeVariablePolaritiesImpl( NormalType.AsChecked<COptionType>().GetValueType(), Polarity, TypeVariablePolarities, Visited)
5768     Выходит из ближайшего цикла или switch — break;
5769   Ветка ETypeKind::Type
5771     Объявляет — const CTypeType& TypeType = NormalType.AsChecked<CTypeType>();
5772     Вызывает FillTypeVariablePolaritiesImpl( TypeType.NegativeType(), FlipPolarity(Polarity), TypeVariablePolarities, Visited)
5777     Вызывает FillTypeVariablePolaritiesImpl( TypeType.PositiveType(), Polarity, TypeVariablePolarities, Visited)
5782     Выходит из ближайшего цикла или switch — break;
5784   Ветка ETypeKind::Castable
5786     Объявляет — const CCastableType& CastableType = NormalType.AsChecked<CCastableType>();
5787     Вызывает FillTypeVariablePolaritiesImpl( &CastableType.SuperType(), Polarity, TypeVariablePolarities, Visited)
5792     Выходит из ближайшего цикла или switch — break;
5794   Ветка ETypeKind::Concrete
5796     Объявляет — const CConcreteType& ConcreteType = NormalType.AsChecked<CConcreteType>();
5797     Вызывает FillTypeVariablePolaritiesImpl( &ConcreteType.SuperType(), Polarity, TypeVariablePolarities, Visited)
5802     Выходит из ближайшего цикла или switch — break;
5804   Ветка ETypeKind::Interface
5806     Объявляет — const CInterface& Interface = NormalType.AsChecked<CInterface>();
5807     Если (Interface.GetParentScope()->GetKind() != CScope::EKind::Function)
5809       Выходит из ближайшего цикла или switch — break;
5811     Перебор — for (const CInterface* SuperInterface : Interface._SuperInterfaces)
5813       Вызывает FillTypeVariablePolaritiesImpl(SuperInterface, Polarity, TypeVariablePolarities, Visited)
5815     Перебор — for (const CFunction* Function : Interface.GetDefinitionsOfKind<CFunction>())
5817       Вызывает FillTypeVariablePolaritiesImpl( Function->_Signature.GetFunctionType(), Polarity, TypeVariablePolarities, Visited)
5823     Выходит из ближайшего цикла или switch — break;
5825   Ветка ETypeKind::Tuple
5827     Объявляет — const CTupleType& TupleType = NormalType.AsChecked<CTupleType>();
5828     Перебор — for (const CTypeBase* ElementType : TupleType.GetElements())
5830       Вызывает FillTypeVariablePolaritiesImpl( ElementType, Polarity, TypeVariablePolarities, Visited)
5836     Выходит из ближайшего цикла или switch — break;
5838   Ветка ETypeKind::Function
5840     Объявляет — const CFunctionType& FunctionType = NormalType.AsChecked<CFunctionType>();
5841     Вызывает FillTypeVariablePolaritiesImpl( &FunctionType.GetParamsType(), FlipPolarity(Polarity), TypeVariablePolarities, Visited)
5846     Вызывает FillTypeVariablePolaritiesImpl( &FunctionType.GetReturnType(), Polarity, TypeVariablePolarities, Visited)
5851     Выходит из ближайшего цикла или switch — break;
5853   Ветка ETypeKind::Variable
5855     Объявляет — const CTypeVariable& TypeVariable = NormalType.AsChecked<CTypeVariable>();
5856     Вызывает TypeVariablePolarities.Add({ &TypeVariable, Polarity })
5858     Объявляет — const CTypeBase* NegativeType = TypeVariable.GetNegativeType();
5859     Если (!NegativeType)
5861       Выходит из ближайшего цикла или switch — break;
5863     Объявляет — const CTypeType* NegativeTypeType = NegativeType->GetNormalType().AsNullable<CTypeType>();
5864     Если (!NegativeTypeType)
5866       Выходит из ближайшего цикла или switch — break;
5868     Если (Polarity == ETypePolarity::Negative)
5872       Вызывает FillTypeVariablePolaritiesImpl( NegativeTypeType->PositiveType(), ETypePolarity::Negative, TypeVariablePolarities, Visited)
5878     Иначе
5882       Вызывает ULANG_ASSERT(Polarity == ETypePolarity::Positive)
5883       Вызывает FillTypeVariablePolaritiesImpl( NegativeTypeType->NegativeType(), ETypePolarity::Positive, TypeVariablePolarities, Visited)
5889     Выходит из ближайшего цикла или switch — break;
5891   Ветка ETypeKind::Named
5892     Вызывает FillTypeVariablePolaritiesImpl( NormalType.AsChecked<CNamedType>().GetValueType(), Polarity, TypeVariablePolarities, Visited)
5897     Выходит из ближайшего цикла или switch — break;
5898   Ветка default
5899     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593044"></a>

## uLang::SemanticTypeUtils::FillTypeVariablePolarities

Source/Runtime/VerseCompiler/Private/uLang/Semantics/SemanticTypes.cpp, строка 5903 · function

```
void uLang::SemanticTypeUtils::FillTypeVariablePolarities(const CTypeBase * Type,ETypePolarity Polarity,STypeVariablePolarities & TypeVariablePolarities)
```

AST · строки 5903–5910

```
5908 Объявляет — TArray<SNormalTypePolarity> Visited;
5909 Вызывает FillTypeVariablePolaritiesImpl(Type, Polarity, TypeVariablePolarities, Visited)
```

<a id="sym-1593045"></a>

## uLang::CExprError::CExprError

Source/Runtime/VerseCompiler/Private/uLang/Semantics/UnknownType.cpp, строка 13 · function

```
uLang::CExprError::CExprError(TUPtr<CUnknownType> && ExprType,bool bCanFail)
```

AST · строки 13–17

```
14 Инициализирует — : _ExprType(Move(ExprType)) , _bCanFail(bCanFail)
16 Пустое тело функции.
```

<a id="sym-1593046"></a>

## uLang::CExprError::GetResultType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/UnknownType.cpp, строка 19 · function

```
const CTypeBase * uLang::CExprError::GetResultType(const CSemanticProgram & Program) const
```

AST · строки 19–22

```
21 Возвращает _ExprType ? _ExprType.Get() : Program.GetDefaultUnknownType()
```

<a id="sym-1593047"></a>

## uLang::CExprPlaceholder::CExprPlaceholder

Source/Runtime/VerseCompiler/Private/uLang/Semantics/UnknownType.cpp, строка 28 · function

```
uLang::CExprPlaceholder::CExprPlaceholder(TUPtr<CUnknownType> && ExprType)
```

AST · строки 28–31

```
29 Инициализирует — : _ExprType(Move(ExprType))
30 Пустое тело функции.
```

<a id="sym-1593048"></a>

## uLang::CExprPlaceholder::GetResultType

Source/Runtime/VerseCompiler/Private/uLang/Semantics/UnknownType.cpp, строка 33 · function

```
const CTypeBase * uLang::CExprPlaceholder::GetResultType(const CSemanticProgram & Program) const
```

AST · строки 33–36

```
35 Возвращает _ExprType ? _ExprType.Get() : Program.GetDefaultUnknownType()
```

<a id="sym-1593049"></a>

## uLang::SIndexedSourceText::CalculateOffsetForLine

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/IndexedSourceText.cpp, строка 10 · function

```
int64_t uLang::SIndexedSourceText::CalculateOffsetForLine(const int32_t TargetLine) const
```

AST · строки 10–57

```
12 Если (TargetLine < _LineIndexCache.Num())
14   Возвращает _LineIndexCache[TargetLine]
17 Объявляет — CUTF8StringView Text = _SourceText.ToStringView();
20 Объявляет — int32_t Line = _LineIndexCache.Num() - 1;
21 Объявляет — int64_t Offset = _LineIndexCache.Last();
23 Объявляет — const UTF8Char* Ch = Text._Begin + Offset;
25 Цикл с условием — while (Line < TargetLine && Ch < Text._End)
27   Если (*Ch == '\n')
29     Операция — ++Ch
30     Операция — ++Line
31     Вызывает ULANG_ENSURE(_LineIndexCache.Num() == Line)
32     Вызывает _LineIndexCache.Add(int64_t(Ch - Text._Begin))
34   Иначе
34     Если (*Ch == '\r')
36       Операция — ++Ch
37       Операция — ++Line
38       Если (*Ch == '\n')
40         Операция — ++Ch
42       Вызывает ULANG_ENSURE(_LineIndexCache.Num() == Line)
43       Вызывает _LineIndexCache.Add(int64_t(Ch - Text._Begin))
45     Иначе
47       Операция — ++Ch
51 Если (Ch >= Text._End)
53   Возвращает Text._End - Text._Begin
56 Возвращает _LineIndexCache[TargetLine]
```

<a id="sym-1593050"></a>

## uLang::CSourceFileSnippet::GetText

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 23 · function

```
TOptional<CUTF8String> uLang::CSourceFileSnippet::GetText() const
```

AST · строки 23–58

```
26 Если (_ModifiedText)
28   Возвращает *_ModifiedText
32 Объявляет — CUTF8StringBuilder FileContents;
33 Объявляет — const bool bReadSuccess = _FileSystem->FileRead(_FilePath.AsCString(), [&FileContents](size_t ByteSize) { return (void*)FileContents.AppendBuffer(ByteSize); });
38 Если (bReadSuccess)
40   Объявляет — const CUTF8StringView& ContentsView = FileContents.ToStringView();
42   Объявляет — const int32_t ByteSize = FileContents.ByteLen();
43   Если (ByteSize >= 2 && !(ByteSize & 1) && ((ContentsView[0] == 0xff && ContentsView[1] == 0xfe) || (ContentsView[0] == 0xfe && ContentsView[1] == 0xff)))
46     Возвращает uLang::EResult::Error
49   Если (ByteSize >= 3 && ContentsView[0] == 0xef && ContentsView[1] == 0xbb && ContentsView[2] == 0xbf)
52     Возвращает CUTF8String(ContentsView.SubViewTrimBegin(3))
55   Возвращает FileContents.MoveToString()
57 Возвращает uLang::EResult::Error
```

<a id="sym-1593051"></a>

## uLang::CSourceFileSnippet::GetText::__anonb0baf8670102

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 34 · function

```
uLang::CSourceFileSnippet::GetText::__anonb0baf8670102(size_t ByteSize)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&FileContents]
35 Возвращает (void*)FileContents.AppendBuffer(ByteSize)
```

<a id="sym-1593052"></a>

## uLang::CSourceFileSnippet::GetIndexedSourceText

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 60 · function

```
TOptional<SIndexedSourceText> uLang::CSourceFileSnippet::GetIndexedSourceText()
```

AST · строки 60–72

```
62 Если (TOptional<CUTF8String> SourceText = GetText())
64   Возвращает SIndexedSourceText { ._SourceText = Move(*SourceText), ._LineIndexCache = _LineIndexCache, }
71 Возвращает EResult::Error
```

<a id="sym-1593053"></a>

## uLang::CSourceFileModule::GetDirPath

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 78 · function

```
CUTF8StringView uLang::CSourceFileModule::GetDirPath() const
```

AST · строки 78–83

```
80 Объявляет — CUTF8StringView DirPath, FileName;
81 Вызывает FilePathUtils::SplitPath(_FilePath, DirPath, FileName)
82 Возвращает DirPath
```

<a id="sym-1593054"></a>

## uLang::CSourceFileModule::FindSubmodule

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 85 · function

```
TOptional<TSRef<CSourceFileModule>> uLang::CSourceFileModule::FindSubmodule(const CUTF8StringView & ModuleName) const
```

AST · строки 85–89

```
87 Объявляет — TOptional<TSRef<CSourceModule>> Module = _Submodules.FindByKey(ModuleName);
88 Возвращает reinterpret_cast<TOptional<TSRef<CSourceFileModule>>&>(Module)
```

<a id="sym-1593055"></a>

## uLang::CSourceFileModule::FindOrAddSubmodule

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 91 · function

```
TSRef<CSourceFileModule> uLang::CSourceFileModule::FindOrAddSubmodule(const CUTF8StringView & ModuleName,const CUTF8StringView & DirPath)
```

AST · строки 91–100

```
93 Объявляет — TOptional<TSRef<CSourceFileModule>> Module = FindSubmodule(ModuleName);
94 Если (!Module)
96   Записывает в Module значение TSRef<CSourceFileModule>::New(ModuleName, DirPath)
97   Вызывает _Submodules.Add(*Module)
99 Возвращает *Module
```

<a id="sym-1593056"></a>

## uLang::CSourceFileModule::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 102 · function

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFileModule::FindSnippetByFilePath(const CUTF8StringView & FilePath,bool bRecursive) const
```

AST · строки 102–120

```
104 Объявляет — TOptional<TSRef<ISourceSnippet>> FoundSnippet;
106 Вызывает VisitAll([&FilePath, bRecursive, &FoundSnippet](const CSourceModule& Module) { const CUTF8StringView& ModulePath = static_cast<const CSourceFileModule&>(Module).GetDirPath(); if (ModulePath.IsEqualCaseIndependent(FilePath.SubViewBegin(ModulePath.ByteLen()))) { FoundSnippet = Module._SourceSnippets.FindByPredicate([&FilePath](const ISourceSnippet* Snippet) { return static_cast<const CSourceFileSnippet*>(Snippet)->GetFilePath().IsEqualCaseIndependent(FilePath); }); } return bRecursive && !FoundSnippet; })
119 Возвращает reinterpret_cast<TOptional<TSRef<CSourceFileSnippet>>&>(FoundSnippet)
```

<a id="sym-1593057"></a>

## uLang::CSourceFileModule::FindSnippetByFilePath::__anonb0baf8670202

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 107 · function

```
uLang::CSourceFileModule::FindSnippetByFilePath::__anonb0baf8670202(const CSourceModule& Module)
```

Лямбда AST · строки 107–117

```
106 Захват лямбды — [&FilePath, bRecursive, &FoundSnippet]
108 Объявляет — const CUTF8StringView& ModulePath = static_cast<const CSourceFileModule&>(Module).GetDirPath();
109 Если (ModulePath.IsEqualCaseIndependent(FilePath.SubViewBegin(ModulePath.ByteLen())))
111   Записывает в FoundSnippet значение Module._SourceSnippets.FindByPredicate([&FilePath](const ISourceSnippet* Snippet) { return static_cast<const CSourceFileSnippet*>(Snippet)->GetFilePath().IsEqualCaseIndependent(FilePath); })
116 Возвращает bRecursive && !FoundSnippet
```

<a id="sym-1593058"></a>

## uLang::CSourceFileModule::FindSnippetByFilePath::__anonb0baf8670202::__anonb0baf8670302

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 112 · function

```
uLang::CSourceFileModule::FindSnippetByFilePath::__anonb0baf8670202::__anonb0baf8670302(const ISourceSnippet* Snippet)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&FilePath]
113 Возвращает static_cast<const CSourceFileSnippet*>(Snippet)->GetFilePath().IsEqualCaseIndependent(FilePath)
```

<a id="sym-1593059"></a>

## uLang::FromJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 126 · function

```
bool uLang::FromJSON(const JSONValue & JSON,EVerseScope * Value)
```

AST · строки 126–154

```
128 Если (JSON.IsString())
130   Объявляет — const CUTF8StringView ValueString(JSON.GetString(), JSON.GetStringLength());
131   Если (ValueString == "PublicAPI")
133     Записывает в *Value значение EVerseScope::PublicAPI
134     Возвращает true
136   Если (ValueString == "InternalAPI")
138     Записывает в *Value значение EVerseScope::InternalAPI
139     Возвращает true
141   Если (ValueString == "PublicUser")
143     Записывает в *Value значение EVerseScope::PublicUser
144     Возвращает true
146   Если (ValueString == "InternalUser")
148     Записывает в *Value значение EVerseScope::InternalUser
149     Возвращает true
153 Возвращает false
```

<a id="sym-1593060"></a>

## uLang::FromJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 156 · function

```
bool uLang::FromJSON(const JSONValue & JSON,EPackageRole * Value)
```

AST · строки 156–170

```
158 Если (JSON.IsString())
160   Объявляет — const CUTF8StringView ValueString(JSON.GetString(), JSON.GetStringLength());
161   Объявляет — TOptional<EPackageRole> MaybeRole = ToPackageRole(ValueString);
162   Если (MaybeRole.IsSet())
164     Записывает в *Value значение *MaybeRole
165     Возвращает true
169 Возвращает false
```

<a id="sym-1593061"></a>

## uLang::FromJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 172 · function

```
bool uLang::FromJSON(const JSONValue & JSON,CSourcePackage::SSettings * Value)
```

AST · строки 172–182

```
174 Возвращает FromJSON(JSON, "versePath", &Value->_VersePath, false) && FromJSON(JSON, "verseScope", &Value->_VerseScope, false) && FromJSON(JSON, "dependencyPackages", &Value->_DependencyPackages, false) && FromJSON(JSON, "role", &Value->_Role, false) && FromJSON(JSON, "verseVersion", &Value->_VerseVersion, false) && FromJSON(JSON, "treatModulesAsImplicit", &Value->_bTreatModulesAsImplicit, false) && FromJSON(JSON, "vniDestDir", &Value->_VniDestDir, false) && FromJSON(JSON, "allowExperimental", &Value->_bAllowExperimental, false)
```

<a id="sym-1593062"></a>

## uLang::CSourceFilePackage::CSourceFilePackage

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 184 · function

```
uLang::CSourceFilePackage::CSourceFilePackage(const CUTF8String & PackageFilePath,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 184–196

```
185 Инициализирует — : CSourcePackage(FilePathUtils::GetNameFromFileOrDir(PackageFilePath), TSRef<CSourceFileModule>::New("", FilePathUtils::GetDirectory(PackageFilePath, true))) , _PackageFilePath(PackageFilePath) , _DirPath(_RootModule->GetFilePath()) , _FileSystem(FileSystem)
192 Вызывает ReadPackageFile(PackageFilePath, Diagnostics)
195 Вызывает GatherPackageSourceFiles(PackageFilePath, FileSystem, Diagnostics)
```

<a id="sym-1593063"></a>

## uLang::CSourceFilePackage::CSourceFilePackage

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 198 · function

```
uLang::CSourceFilePackage::CSourceFilePackage(const SPackageDesc & PackageDesc,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 198–209

```
199 Инициализирует — : CSourcePackage(PackageDesc._Name, TSRef<CSourceFileModule>::New("", FilePathUtils::AppendSlash(PackageDesc._DirPath))) , _DirPath(PackageDesc._DirPath) , _FilePaths(PackageDesc._FilePaths) , _FileSystem(FileSystem)
205 Записывает в _Settings значение PackageDesc._Settings
208 Вызывает GatherPackageSourceFiles(PackageDesc._Name, FileSystem, Diagnostics)
```

<a id="sym-1593064"></a>

## uLang::CSourceFilePackage::GetModuleForFilePath

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 211 · function

```
CSourceFileModule * uLang::CSourceFilePackage::GetModuleForFilePath(const CUTF8StringView & FilePath)
```

AST · строки 211–230

```
213 Объявляет — CSourceFileModule* Result = nullptr;
215 Вызывает _RootModule->VisitAll([&FilePath, &Result](CSourceModule& Module)->bool { CSourceFileModule& FileModule = static_cast<CSourceFileModule&>(Module); const CUTF8StringView& ModulePath = FileModule.GetDirPath(); if (FilePath.ByteLen() > ModulePath.ByteLen()) { if (ModulePath == FilePathUtils::GetDirectory(FilePath)) { Result = &FileModule; return false; } } return true; })
229 Возвращает Result
```

<a id="sym-1593065"></a>

## uLang::CSourceFilePackage::GetModuleForFilePath::__anonb0baf8670402

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 215 · function

```
bool uLang::CSourceFilePackage::GetModuleForFilePath::__anonb0baf8670402(CSourceModule& Module)
```

Лямбда AST · строки 215–227

```
215 Захват лямбды — [&FilePath, &Result]
216 Объявляет — CSourceFileModule& FileModule = static_cast<CSourceFileModule&>(Module);
217 Объявляет — const CUTF8StringView& ModulePath = FileModule.GetDirPath();
218 Если (FilePath.ByteLen() > ModulePath.ByteLen())
220   Если (ModulePath == FilePathUtils::GetDirectory(FilePath))
222     Записывает в Result значение &FileModule
223     Возвращает false
226 Возвращает true
```

<a id="sym-1593066"></a>

## uLang::CSourceFilePackage::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 232 · function

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFilePackage::FindSnippetByFilePath(const CUTF8StringView & FilePath) const
```

AST · строки 232–251

```
234 Объявляет — TOptional<TSRef<CSourceFileSnippet>> Result = _RootModule.As<CSourceFileModule>()->FindSnippetByFilePath(FilePath, true);
235 Если (Result)
237   Возвращает Result
240 Если (_Digest.IsSet() && _Digest->_Snippet.As<CSourceFileSnippet>()->GetFilePath().IsEqualCaseIndependent(FilePath))
242   Возвращает _Digest->_Snippet.As<CSourceFileSnippet>()
245 Если (_PublicDigest.IsSet() && _PublicDigest->_Snippet.As<CSourceFileSnippet>()->GetFilePath().IsEqualCaseIndependent(FilePath))
247   Возвращает _PublicDigest->_Snippet.As<CSourceFileSnippet>()
250 Возвращает EResult::Unspecified
```

<a id="sym-1593067"></a>

## uLang::CSourceFilePackage::AddSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 253 · function

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFilePackage::AddSnippet(const CUTF8StringView & FilePath)
```

AST · строки 253–264

```
255 Объявляет — CSourceFileModule* Module = GetModuleForFilePath(FilePath);
256 Если (Module)
258   Объявляет — TSRef<CSourceFileSnippet> Snippet = TSRef<CSourceFileSnippet>::New(FilePath, _FileSystem);
259   Вызывает Module->AddSnippet(Snippet)
260   Возвращает Snippet
263 Возвращает EResult::Error
```

<a id="sym-1593068"></a>

## uLang::CSourceFilePackage::RemoveSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 266 · function

```
bool uLang::CSourceFilePackage::RemoveSnippet(const CUTF8StringView & FilePath)
```

AST · строки 266–280

```
268 Объявляет — CSourceFileModule* Module = GetModuleForFilePath(FilePath);
269 Если (Module)
271   Объявляет — TOptional<TSRef<CSourceFileSnippet>> Snippet = Module->FindSnippetByFilePath(FilePath, false);
272   Если (Snippet)
274     Вызывает Module->RemoveSnippet(*Snippet, false)
275     Возвращает true
279 Возвращает false
```

<a id="sym-1593069"></a>

## uLang::CSourceFilePackage::ReadPackageFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 282 · function

```
void uLang::CSourceFilePackage::ReadPackageFile(const CUTF8String & PackageFilePath,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 282–329

```
285 Если (!CSourceFileProject::IsPackageFile(PackageFilePath))
287   Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_BadPackageFileName, CUTF8String("Package file `%s` has incorrect file extension.", *PackageFilePath) })
292 Объявляет — CUTF8StringBuilder PackageFileContents;
293 Объявляет — const bool bReadSuccess = _FileSystem->FileRead(PackageFilePath.AsCString(), [&PackageFileContents](size_t ByteSize) { return (void*)PackageFileContents.AppendBuffer(ByteSize); });
298 Если (bReadSuccess)
301   Объявляет — JSONAllocator Allocator;
302   Объявляет — JSONMemoryPoolAllocator MemoryPoolAllocator(RAPIDJSON_ALLOCATOR_DEFAULT_CHUNK_CAPACITY, &Allocator);
303   Объявляет — const size_t StackCapacity = 1024;
304   Объявляет — JSONDocument PackageDocument(&MemoryPoolAllocator, StackCapacity, &Allocator);
307   Вызывает PackageDocument.Parse(PackageFileContents.AsCString(), PackageFileContents.ByteLen())
308   Если (!PackageDocument.HasParseError() && FromJSON(PackageDocument, &_Settings))
310     Если (_Settings._VniDestDir)
313       Вызывает _Settings._VniDestDir.Emplace(FilePathUtils::ConvertRelativePathToFull(*_Settings._VniDestDir, _DirPath))
316   Иначе
318     Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSyntax_MalformedPackageFile, CUTF8String("Cannot parse contents of package file `%s`.", *PackageFilePath) })
323 Иначе
325   Вызывает Diagnostics->AppendGlitch({ EDiagnostic::WarnSystem_CannotReadPackage, CUTF8String("Unable to read package file `%s`.", *PackageFilePath) })
```

<a id="sym-1593070"></a>

## uLang::CSourceFilePackage::ReadPackageFile::__anonb0baf8670502

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 294 · function

```
uLang::CSourceFilePackage::ReadPackageFile::__anonb0baf8670502(size_t ByteSize)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [&PackageFileContents]
295 Возвращает (void*)PackageFileContents.AppendBuffer(ByteSize)
```

<a id="sym-1593071"></a>

## uLang::CSourceFilePackage::ResolveModuleForRelativeVersePath

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 331 · function

```
TSRef<CSourceFileModule> uLang::CSourceFilePackage::ResolveModuleForRelativeVersePath(const CUTF8String & RelativeVersePath,const TSRef<CDiagnostics> & Diagnostics) const
```

AST · строки 331–355

```
333 Объявляет — TSRef<CSourceFileModule> Module = _RootModule.As<CSourceFileModule>();
334 Вызывает FilePathUtils::ForeachPartOfPath(RelativeVersePath, [&Module, &RelativeVersePath, &Diagnostics](const CUTF8StringView& Part) { if (Part.IsFilled()) // If the path component is relative, just check the next component of the path. { if (Part == ".." || Part == ".") { return; } if (CSourceFileProject::IsValidModuleName(Part)) { Module = Module->FindOrAddSubmodule(Part, FilePathUtils::AppendSlash(FilePathUtils::CombinePaths(Module->GetDirPath(), Part))); } else { Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InvalidModuleName, CUTF8String("The relative Verse path `%s` contains disallowed characters that would lead to the invalid module name `%s`.", *RelativeVersePath, *CUTF8String(Part)) }); } } })
354 Возвращает Module
```

<a id="sym-1593072"></a>

## uLang::CSourceFilePackage::ResolveModuleForRelativeVersePath::__anonb0baf8670602

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 335 · function

```
uLang::CSourceFilePackage::ResolveModuleForRelativeVersePath::__anonb0baf8670602(const CUTF8StringView& Part)
```

Лямбда AST · строки 335–353

```
334 Захват лямбды — [&Module, &RelativeVersePath, &Diagnostics]
336 Если (Part.IsFilled())
338   Если (Part == ".." || Part == ".")
340     Завершает вызов без значения
342   Если (CSourceFileProject::IsValidModuleName(Part))
344     Записывает в Module значение Module->FindOrAddSubmodule(Part, FilePathUtils::AppendSlash(FilePathUtils::CombinePaths(Module->GetDirPath(), Part)))
346   Иначе
348     Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InvalidModuleName, CUTF8String("The relative Verse path `%s` contains disallowed characters that would lead to the invalid module name `%s`.", *RelativeVersePath, *CUTF8String(Part)) })
```

<a id="sym-1593073"></a>

## uLang::CSourceFilePackage::GatherPackageSourceFiles

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 357 · function

```
void uLang::CSourceFilePackage::GatherPackageSourceFiles(const CUTF8String & PackageFilePath,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 357–547

```
359 Объявляет — TArray<CUTF8String> SourceFilePaths;
360 Объявляет — TArray<CUTF8String> StrayPackageFilePaths;
363 Объявляет — auto ProcessFile = [this, &PackageFilePath, &StrayPackageFilePaths, &Diagnostics, &FileSystem](const CUTF8String& FilePath) { CUTF8String NormalizedFilePath = FilePathUtils::NormalizePath(FilePath); bool bIsSnippetFile = CSourceFileProject::IsSnippetFile(NormalizedFilePath); bool bIsModuleFile = CSourceFileProject::IsModuleFile(NormalizedFilePath); if (bIsSnippetFile || bIsModuleFile) { // Find or create module for this file CUTF8String RelativeFilePath = FilePathUtils::ConvertFullPathToRelative(NormalizedFilePath, _DirPath); if (!ULANG_ENSUREF(RelativeFilePath != NormalizedFilePath, "File path `%s` appears to be not under package directory `%s`", *NormalizedFilePath, *_DirPath)) { return; } if (bIsSnippetFile) { TSRef<CSourceFileSnippet> Snippet = TSRef<CSourceFileSnippet>::New(Move(NormalizedFilePath), FileSystem); if (Snippet->GetFilePath().EndsWith(".digest.verse")) { if (_Digest.IsSet()) { Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_DuplicateDigestFile, CUTF8String("Found duplicate digest `%s` for package `%s` when digest `%s` already exists.", *Snippet->GetPath(), *GetName(), *_Digest->_Snippet->GetPath())}); } else { _Digest.Emplace(SVersionedDigest{Move(Snippet), _Settings._VerseVersion.Get(Verse::Version::Default)}); } } else { bool bIsVNIPackage = _Settings._VniDestDir.IsSet(); bool bHasNativeFileExtension = Snippet->GetFilePath().EndsWith(".native.verse"); CUTF8StringView Dir; CUTF8StringView FileName; FilePathUtils::SplitPath(Snippet->GetFilePath(), Dir, FileName); CUTF8StringView Stem; CUTF8StringView Extension; FilePathUtils::SplitFileName(FileName, Stem, Extension); if (!VerseFN::UploadedAtFNVersion::EnforceSnippetNameValidity(_Settings._UploadedAtFNVersion.Get(VerseFN::UploadedAtFNVersion::Latest)) && !bHasNativeFileExtension) { if (Stem.Contains('.')) { return; } } if (VerseFN::UploadedAtFNVersion::EnforceSnippetNameValidity(_Settings._UploadedAtFNVersion.Get(VerseFN::UploadedAtFNVersion::Latest)) && !CSourceFileProject::IsValidSnippetFileName(FileName)) { Diagnostics->AppendGlitch({EDiagnostic::ErrSystem_BadSnippetFileName, CUTF8String("Verse file `%s` does not have a valid snippet name. Verse snippet names must end in `.verse` and cannot contain any of the following characters: %s.", *Snippet->GetPath(), CSourceFileSnippet::_InvalidSnippetCharacters)}); } if (bIsVNIPackage && !bHasNativeFileExtension) { Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InconsistentNativeFileExtension, CUTF8String("Verse file `%s` is in VNI-capable package `%s`, therefore should have the `.native.verse` file extension.", *Snippet->GetPath(), *GetName()) }); } else if (!bIsVNIPackage && bHasNativeFileExtension) { Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InconsistentNativeFileExtension, CUTF8String("Verse file `%s` is in non-VNI-capable package `%s`, therefore should not have the `.native.verse` file extension.", *Snippet->GetPath(), *GetName()) }); } TSRef<CSourceFileModule> Module = ResolveModuleForRelativeVersePath(FilePathUtils::GetDirectory(RelativeFilePath), Diagnostics); Module->AddSnippet(Snippet); } } else { ULANG_ASSERTF(bIsModuleFile, "Must be a module when we get here."); #if VERSE_ALLOW_VMODULE_FILES // Find module based on its path TSRef<CSourceFileModule> Module = ResolveModuleForRelativeVersePath(FilePathUtils::GetDirectory(RelativeFilePath), Diagnostics); // Then gather settings and store the vmodule file path Module->_FilePath = Move(NormalizedFilePath); #else Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InvalidModuleFile, CUTF8String("Found vmodule file `%s` which is not allowed.", *NormalizedFilePath) }); #endif } } else if (CSourceFileProject::IsPackageFile(FilePath) && FilePathUtils::NormalizePath(PackageFilePath) != NormalizedFilePath) { // Keep track of stray package files for sanity checking StrayPackageFilePaths.Add(NormalizedFilePath); } };
461 Если (_FilePaths.IsSet())
463   Перебор — for (const CUTF8String& FilePath : *_FilePaths)
465     Вызывает ProcessFile(FilePath)
468 Иначе
470   Вызывает FileSystem->IterateDirectory(_DirPath.AsCString(), /*bRecursive =*/true, [&ProcessFile](const CUTF8StringView& FileName, const CUTF8StringView& Path, bool bIsDirectory) { if (!bIsDirectory) { ProcessFile(FilePathUtils::CombinePaths(Path, FileName)); } return true; // continue iteration })
483 Перебор — for (const CUTF8String& StrayPackageFilePath : StrayPackageFilePaths)
485   Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_IllegalSubPackage, CUTF8String("Found illegal additional vpackage `%s` underneath package `%s`.", *StrayPackageFilePath , *PackageFilePath) })
491 Ветка препроцессора — #if VERSE_ALLOW_VMODULE_FILES
492   Объявляет — auto TryRenameModule = [&Diagnostics](const TSRef<CSourceFileModule>& Module, CSourceFileModule* RenamedParent, bool bHasRenamedParent, auto& TryRenameModule) -> bool { bool bRenamed = false; // Does this module have a legacy name override? CUTF8StringView NameOverride = Module->GetNameFromFile(); if (NameOverride.IsFilled()) { // Yes rename, and make new parent for renamed submodules bRenamed = true; if (CSourceFileProject::IsValidModuleName(NameOverride)) { Module->_Name = NameOverride; RenamedParent = Module; bHasRenamedParent = true; } else { Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InvalidModuleName, CUTF8String("The path of the file `%s` contains disallowed characters that would lead to the invalid module name `%s`.", *Module->GetFilePath() , *CUTF8String(NameOverride)) }); } } // Recurse into submodules for (int32_t Index = Module->_Submodules.Num() - 1; Index >= 0; --Index) { TSRef<CSourceFileModule> Submodule = Module->_Submodules[Index].As<CSourceFileModule>(); if (TryRenameModule(Submodule, RenamedParent, bHasRenamedParent, TryRenameModule)) { // Submodule was renamed, reparent it to the nearest renamed parent Module->_Submodules.RemoveAt(Index); RenamedParent->_Submodules.Add(Submodule); } else if (bHasRenamedParent) { // Delete submodule and move its snippets to the nearest renamed parent Module->_Submodules.RemoveAt(Index); RenamedParent->_SourceSnippets.Append(Move(Submodule->_SourceSnippets)); ULANG_ENSUREF(Submodule->_Submodules.IsEmpty(), "Submodule must not have any submodules of its own left at this point."); } } return bRenamed; };
540   Если (TryRenameModule(_RootModule.As<CSourceFileModule>(), _RootModule.As<CSourceFileModule>(), false, TryRenameModule))
542     Объявляет — TSRef<CSourceFileModule> NewRootModule = TSRef<CSourceFileModule>::New("", FilePathUtils::AppendSlash(_RootModule.As<CSourceFileModule>()->GetDirPath()));
543     Вызывает NewRootModule->_Submodules.Add(_RootModule)
544     Записывает в _RootModule значение NewRootModule
```

<a id="sym-1593074"></a>

## uLang::CSourceFilePackage::GatherPackageSourceFiles::__anonb0baf8670702

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 364 · function

```
uLang::CSourceFilePackage::GatherPackageSourceFiles::__anonb0baf8670702(const CUTF8String& FilePath)
```

Лямбда AST · строки 364–458

```
363 Захват лямбды — [this, &PackageFilePath, &StrayPackageFilePaths, &Diagnostics, &FileSystem]
365 Объявляет — CUTF8String NormalizedFilePath = FilePathUtils::NormalizePath(FilePath);
367 Объявляет — bool bIsSnippetFile = CSourceFileProject::IsSnippetFile(NormalizedFilePath);
368 Объявляет — bool bIsModuleFile = CSourceFileProject::IsModuleFile(NormalizedFilePath);
369 Если (bIsSnippetFile || bIsModuleFile)
372   Объявляет — CUTF8String RelativeFilePath = FilePathUtils::ConvertFullPathToRelative(NormalizedFilePath, _DirPath);
373   Если (!ULANG_ENSUREF(RelativeFilePath != NormalizedFilePath, "File path `%s` appears to be not under package directory `%s`", *NormalizedFilePath, *_DirPath))
375     Завершает вызов без значения
378   Если (bIsSnippetFile)
380     Объявляет — TSRef<CSourceFileSnippet> Snippet = TSRef<CSourceFileSnippet>::New(Move(NormalizedFilePath), FileSystem);
381     Если (Snippet->GetFilePath().EndsWith(".digest.verse"))
383       Если (_Digest.IsSet())
385         Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_DuplicateDigestFile, CUTF8String("Found duplicate digest `%s` for package `%s` when digest `%s` already exists.", *Snippet->GetPath(), *GetName(), *_Digest->_Snippet->GetPath())})
389       Иначе
391         Вызывает _Digest.Emplace(SVersionedDigest{Move(Snippet), _Settings._VerseVersion.Get(Verse::Version::Default)})
394     Иначе
396       Объявляет — bool bIsVNIPackage = _Settings._VniDestDir.IsSet();
397       Объявляет — bool bHasNativeFileExtension = Snippet->GetFilePath().EndsWith(".native.verse");
398       Объявляет — CUTF8StringView Dir;
399       Объявляет — CUTF8StringView FileName;
400       Вызывает FilePathUtils::SplitPath(Snippet->GetFilePath(), Dir, FileName)
401       Объявляет — CUTF8StringView Stem;
402       Объявляет — CUTF8StringView Extension;
403       Вызывает FilePathUtils::SplitFileName(FileName, Stem, Extension)
404       Если (!VerseFN::UploadedAtFNVersion::EnforceSnippetNameValidity(_Settings._UploadedAtFNVersion.Get(VerseFN::UploadedAtFNVersion::Latest)) && !bHasNativeFileExtension)
407         Если (Stem.Contains('.'))
409           Завершает вызов без значения
413       Если (VerseFN::UploadedAtFNVersion::EnforceSnippetNameValidity(_Settings._UploadedAtFNVersion.Get(VerseFN::UploadedAtFNVersion::Latest)) && !CSourceFileProject::IsValidSnippetFileName(FileName))
416         Вызывает Diagnostics->AppendGlitch({EDiagnostic::ErrSystem_BadSnippetFileName, CUTF8String("Verse file `%s` does not have a valid snippet name. Verse snippet names must end in `.verse` and cannot contain any of the following characters: %s.", *Snippet->GetPath(), CSourceFileSnippet::_InvalidSnippetCharacters)})
419       Если (bIsVNIPackage && !bHasNativeFileExtension)
421         Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InconsistentNativeFileExtension, CUTF8String("Verse file `%s` is in VNI-capable package `%s`, therefore should have the `.native.verse` file extension.", *Snippet->GetPath(), *GetName()) })
426       Иначе
426         Если (!bIsVNIPackage && bHasNativeFileExtension)
428           Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InconsistentNativeFileExtension, CUTF8String("Verse file `%s` is in non-VNI-capable package `%s`, therefore should not have the `.native.verse` file extension.", *Snippet->GetPath(), *GetName()) })
433       Объявляет — TSRef<CSourceFileModule> Module = ResolveModuleForRelativeVersePath(FilePathUtils::GetDirectory(RelativeFilePath), Diagnostics);
434       Вызывает Module->AddSnippet(Snippet)
437   Иначе
439     Вызывает ULANG_ASSERTF(bIsModuleFile, "Must be a module when we get here.")
441     Ветка препроцессора — #if VERSE_ALLOW_VMODULE_FILES
443       Объявляет — TSRef<CSourceFileModule> Module = ResolveModuleForRelativeVersePath(FilePathUtils::GetDirectory(RelativeFilePath), Diagnostics);
445       Записывает в Module->_FilePath значение Move(NormalizedFilePath)
446       Ветка препроцессора — #else
447         Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InvalidModuleFile, CUTF8String("Found vmodule file `%s` which is not allowed.", *NormalizedFilePath) })
453 Иначе
453   Если (CSourceFileProject::IsPackageFile(FilePath) && FilePathUtils::NormalizePath(PackageFilePath) != NormalizedFilePath)
456     Вызывает StrayPackageFilePaths.Add(NormalizedFilePath)
```

<a id="sym-1593075"></a>

## uLang::CSourceFilePackage::GatherPackageSourceFiles::__anonb0baf8670802

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 472 · function

```
uLang::CSourceFilePackage::GatherPackageSourceFiles::__anonb0baf8670802(const CUTF8StringView& FileName, const CUTF8StringView& Path, bool bIsDirectory)
```

Лямбда AST · строки 472–479

```
471 Захват лямбды — [&ProcessFile]
473 Если (!bIsDirectory)
475   Вызывает ProcessFile(FilePathUtils::CombinePaths(Path, FileName))
478 Возвращает true
```

<a id="sym-1593076"></a>

## uLang::CSourceFilePackage::GatherPackageSourceFiles::__anonb0baf8670902

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 493 · function

```
bool uLang::CSourceFilePackage::GatherPackageSourceFiles::__anonb0baf8670902(const TSRef<CSourceFileModule>& Module, CSourceFileModule* RenamedParent, bool bHasRenamedParent, auto& TryRenameModule)
```

Лямбда AST · строки 493–538

```
492 Захват лямбды — [&Diagnostics]
494 Объявляет — bool bRenamed = false;
497 Объявляет — CUTF8StringView NameOverride = Module->GetNameFromFile();
498 Если (NameOverride.IsFilled())
501   Записывает в bRenamed значение true
503   Если (CSourceFileProject::IsValidModuleName(NameOverride))
505     Записывает в Module->_Name значение NameOverride
506     Записывает в RenamedParent значение Module
507     Записывает в bHasRenamedParent значение true
509   Иначе
511     Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_InvalidModuleName, CUTF8String("The path of the file `%s` contains disallowed characters that would lead to the invalid module name `%s`.", *Module->GetFilePath() , *CUTF8String(NameOverride)) })
518 Цикл — for (int32_t Index = Module->_Submodules.Num() - 1; Index >= 0; --Index)
520   Объявляет — TSRef<CSourceFileModule> Submodule = Module->_Submodules[Index].As<CSourceFileModule>();
522   Если (TryRenameModule(Submodule, RenamedParent, bHasRenamedParent, TryRenameModule))
525     Вызывает Module->_Submodules.RemoveAt(Index)
526     Вызывает RenamedParent->_Submodules.Add(Submodule)
528   Иначе
528     Если (bHasRenamedParent)
531       Вызывает Module->_Submodules.RemoveAt(Index)
532       Вызывает RenamedParent->_SourceSnippets.Append(Move(Submodule->_SourceSnippets))
533       Вызывает ULANG_ENSUREF(Submodule->_Submodules.IsEmpty(), "Submodule must not have any submodules of its own left at this point.")
537 Возвращает bRenamed
```

<a id="sym-1593077"></a>

## uLang::FromJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 553 · function

```
bool uLang::FromJSON(const JSONValue & JSON,SPackageDesc * Value)
```

AST · строки 553–559

```
555 Возвращает FromJSON(JSON, "name", &Value->_Name, true) && FromJSON(JSON, "dirPath", &Value->_DirPath, true) && FromJSON(JSON, "filePaths", &Value->_FilePaths, false) && FromJSON(JSON, "settings", &Value->_Settings, true)
```

<a id="sym-1593078"></a>

## uLang::FromJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 561 · function

```
bool uLang::FromJSON(const JSONValue & JSON,SPackageRef * Value)
```

AST · строки 561–572

```
564 Записывает в Value->_ReadOnly значение false
565 Записывает в Value->_Build значение true
568 Объявляет — bool HavePath = FromJSON(JSON, "path", &Value->_FilePath, false);
569 Возвращает FromJSON(JSON, "desc", &Value->_Desc, !HavePath) && FromJSON(JSON, "readOnly", &Value->_ReadOnly, false) && FromJSON(JSON, "build", &Value->_Build, false)
```

<a id="sym-1593079"></a>

## uLang::FromJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 574 · function

```
bool uLang::FromJSON(const JSONValue & JSON,SProjectDesc * Value)
```

Возвращает результат FromJSON с аргументами JSON, "packages", &Value->_Packages, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает FromJSON(JSON, "packages", &Value->_Packages, true)
```

<a id="sym-1593080"></a>

## uLang::CSourceFileProject::CSourceFileProject

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 579 · function

```
uLang::CSourceFileProject::CSourceFileProject(const CUTF8String & ProjectFilePath,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 579–646

```
580 Инициализирует — : CSourceProject(FilePathUtils::GetNameFromFileOrDir(ProjectFilePath)) , _FilePath(ProjectFilePath) , _FileSystem(FileSystem)
585 Объявляет — CUTF8StringBuilder ProjectFileContents;
586 Объявляет — const bool bReadSuccess = _FileSystem->FileRead(ProjectFilePath.AsCString(), [&ProjectFileContents](size_t ByteSize) { return (void*)ProjectFileContents.AppendBuffer(ByteSize); });
591 Если (bReadSuccess)
594   Объявляет — JSONAllocator Allocator;
595   Объявляет — JSONMemoryPoolAllocator MemoryPoolAllocator(RAPIDJSON_ALLOCATOR_DEFAULT_CHUNK_CAPACITY, &Allocator);
596   Объявляет — const size_t StackCapacity = 1024;
597   Объявляет — JSONDocument ProjectDocument(&MemoryPoolAllocator, StackCapacity, &Allocator);
600   Объявляет — SProjectDesc ProjectDesc;
601   Вызывает ProjectDocument.Parse(ProjectFileContents.AsCString(), ProjectFileContents.ByteLen())
602   Если (!ProjectDocument.HasParseError() && FromJSON(ProjectDocument, &ProjectDesc))
604     Перебор — for (const SPackageRef& PackageRef : ProjectDesc._Packages)
607       Если (PackageRef._Build)
609         Если (PackageRef._FilePath)
611           Объявляет — CUTF8String PackageFilePath = FilePathUtils::NormalizePath(FilePathUtils::ConvertRelativePathToFull(*PackageRef._FilePath, FilePathUtils::GetDirectory(ProjectFilePath)));
612           Объявляет — TSRef<CSourceFilePackage> NewPackage = TSRef<CSourceFilePackage>::New(PackageFilePath, _FileSystem, Diagnostics);
613           Вызывает _Packages.Add({ NewPackage, PackageRef._ReadOnly })
615         Иначе
615           Если (ULANG_ENSUREF(PackageRef._Desc, "FromJSON must ensure that there is either a file path or a descriptor."))
617             Объявляет — SPackageDesc FullDesc = *PackageRef._Desc;
618             Записывает в FullDesc._DirPath значение FilePathUtils::NormalizePath(FilePathUtils::ConvertRelativePathToFull(FullDesc._DirPath, FilePathUtils::GetDirectory(ProjectFilePath)))
619             Если (!_FileSystem.Get()->DoesDirectoryExist(FullDesc._DirPath.AsCString()))
621               Переходит к следующей итерации — continue;
623             Если (FullDesc._Settings._VniDestDir)
625               Записывает в FullDesc._Settings._VniDestDir значение FilePathUtils::NormalizePath(FilePathUtils::ConvertRelativePathToFull(*FullDesc._Settings._VniDestDir, FilePathUtils::GetDirectory(ProjectFilePath)))
627             Объявляет — TSRef<CSourceFilePackage> NewPackage = TSRef<CSourceFilePackage>::New(FullDesc, _FileSystem, Diagnostics);
628             Вызывает _Packages.Add({ NewPackage, PackageRef._ReadOnly })
633   Иначе
635     Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSyntax_MalformedProjectFile, CUTF8String("Cannot parse contents of project file `%s`.", *ProjectFilePath) })
640 Иначе
642   Вызывает Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotReadText, CUTF8String("Unable to read project file `%s`.", *ProjectFilePath) })
```

<a id="sym-1593081"></a>

## uLang::CSourceFileProject::CSourceFileProject::__anonb0baf8670a02

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 587 · function

```
uLang::CSourceFileProject::CSourceFileProject::__anonb0baf8670a02(size_t ByteSize)
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [&ProjectFileContents]
588 Возвращает (void*)ProjectFileContents.AppendBuffer(ByteSize)
```

<a id="sym-1593082"></a>

## uLang::CSourceFileProject::CSourceFileProject

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 648 · function

```
uLang::CSourceFileProject::CSourceFileProject(const CUTF8String & Name,const TSRef<IFileSystem> & FileSystem,const TArray<SPackageDesc> & Packages,const TSRef<CDiagnostics> & Diagnostics,const bool bValkyrieSource)
```

AST · строки 648–674

```
654 Инициализирует — : CSourceProject(Name) , _FileSystem(FileSystem)
657 Если (Packages.IsEmpty())
659   Вызывает Diagnostics->AppendGlitch({ EDiagnostic::WarnProject_EmptyProject })
661 Иначе
664   Перебор — for (const SPackageDesc& Package : Packages)
666     Объявляет — TSRef<CSourceFilePackage> NewPackage = TSRef<CSourceFilePackage>::New(Package, _FileSystem, Diagnostics);
667     Объявляет — const bool bIsReadOnly = false;
668     Вызывает _Packages.Add({ ._Package=NewPackage, ._bReadonly=bIsReadOnly, ._bValkyrieSource=bValkyrieSource })
```

<a id="sym-1593083"></a>

## uLang::CSourceFileProject::WriteProjectFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 676 · function

```
bool uLang::CSourceFileProject::WriteProjectFile(const CUTF8String & ProjectFilePath,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 676–680

```
678 Объявляет — CSourceProjectWriter Writer(_FileSystem, Diagnostics);
679 Возвращает Writer.WriteProjectFile(CSourceProjectWriter::GetProjectDesc(*this), ProjectFilePath)
```

<a id="sym-1593084"></a>

## uLang::CSourceFileProject::WriteVSCodeWorkspaceFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 682 · function

```
bool uLang::CSourceFileProject::WriteVSCodeWorkspaceFile(const CUTF8String & WorkspaceFilePath,const CUTF8String & ProjectFilePath,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 682–686

```
684 Объявляет — CSourceProjectWriter Writer(_FileSystem, Diagnostics);
685 Возвращает Writer.WriteVSCodeWorkspaceFile(CSourceProjectWriter::GetWorkspaceDesc(*this, ProjectFilePath), WorkspaceFilePath)
```

<a id="sym-1593085"></a>

## uLang::CSourceFileProject::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 688 · function

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFileProject::FindSnippetByFilePath(const CUTF8StringView & FilePath) const
```

AST · строки 688–700

```
690 Перебор — for (const SPackage& Package : _Packages)
692   Объявляет — TOptional<TSRef<CSourceFileSnippet>> Snippet = Package._Package.As<CSourceFilePackage>()->FindSnippetByFilePath(FilePath);
693   Если (Snippet)
695     Возвращает Snippet
699 Возвращает EResult::Unspecified
```

<a id="sym-1593086"></a>

## uLang::CSourceFileProject::AddSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 702 · function

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFileProject::AddSnippet(const CUTF8StringView & FilePath)
```

AST · строки 702–714

```
704 Перебор — for (const SPackage& Package : _Packages)
706   Объявляет — TOptional<TSRef<CSourceFileSnippet>> Snippet = Package._Package.As<CSourceFilePackage>()->AddSnippet(FilePath);
707   Если (Snippet)
709     Возвращает Snippet
713 Возвращает EResult::Error
```

<a id="sym-1593087"></a>

## uLang::CSourceFileProject::RemoveSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 716 · function

```
bool uLang::CSourceFileProject::RemoveSnippet(const CUTF8StringView & FilePath)
```

AST · строки 716–727

```
718 Перебор — for (const SPackage& Package : _Packages)
720   Если (Package._Package.As<CSourceFilePackage>()->RemoveSnippet(FilePath))
722     Возвращает true
726 Возвращает false
```

<a id="sym-1593088"></a>

## uLang::CSourceFileProject::IsSnippetFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 729 · function

```
bool uLang::CSourceFileProject::IsSnippetFile(const CUTF8StringView & FilePath)
```

AST · строки 729–732

```
731 Возвращает FilePath.SubViewEnd(SnippetExt.ByteLen()) == SnippetExt
```

<a id="sym-1593089"></a>

## uLang::CSourceFileProject::IsModuleFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 734 · function

```
bool uLang::CSourceFileProject::IsModuleFile(const CUTF8StringView & FilePath)
```

AST · строки 734–737

```
736 Возвращает FilePath.SubViewEnd(ModuleExt.ByteLen()) == ModuleExt
```

<a id="sym-1593090"></a>

## uLang::CSourceFileProject::IsPackageFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 739 · function

```
bool uLang::CSourceFileProject::IsPackageFile(const CUTF8StringView & FilePath)
```

AST · строки 739–742

```
741 Возвращает FilePath.SubViewEnd(PackageExt.ByteLen()) == PackageExt
```

<a id="sym-1593091"></a>

## uLang::CSourceFileProject::IsProjectFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 744 · function

```
bool uLang::CSourceFileProject::IsProjectFile(const CUTF8StringView & FilePath)
```

AST · строки 744–747

```
746 Возвращает FilePath.SubViewEnd(ProjectExt.ByteLen()) == ProjectExt
```

<a id="sym-1593092"></a>

## uLang::CSourceFileProject::IsValidModuleName

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 749 · function

```
bool uLang::CSourceFileProject::IsValidModuleName(const CUTF8StringView & ModuleName)
```

AST · строки 749–766

```
751 Объявляет — const UTF8Char FirstCh = ModuleName.FirstByte();
752 Если (!CUnicode::IsAlphaASCII(FirstCh) && FirstCh != '_')
754   Возвращает false
757 Цикл — for (const UTF8Char* Ch = ModuleName._Begin; Ch < ModuleName._End; ++Ch)
759   Если (!CUnicode::IsAlphaASCII(*Ch) && !CUnicode::IsDigitASCII(*Ch) && *Ch != '_')
761     Возвращает false
765 Возвращает true
```

<a id="sym-1593093"></a>

## uLang::CSourceFileProject::IsValidSnippetFileName

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceFileProject.cpp, строка 768 · function

```
bool uLang::CSourceFileProject::IsValidSnippetFileName(const CUTF8StringView & FileName)
```

AST · строки 768–784

```
770 Объявляет — const char* InvalidCharacters = CSourceFileSnippet::_InvalidSnippetCharacters;
771 Цикл — for (char Ch = *InvalidCharacters; Ch != '\0'; Ch = *(++InvalidCharacters))
773   Если (FileName.Contains(Ch))
775     Возвращает false
778 Если (FileName.EndsWith(SnippetExt))
780   Возвращает true
783 Возвращает false
```

<a id="sym-1593094"></a>

## uLang::CSourceModule::GetNameFromFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 16 · function

```
CUTF8StringView uLang::CSourceModule::GetNameFromFile() const
```

AST · строки 16–19

```
18 Возвращает GetNameFromFile(GetFilePath())
```

<a id="sym-1593095"></a>

## uLang::CSourceModule::GetNameFromFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 21 · function

```
CUTF8StringView uLang::CSourceModule::GetNameFromFile(const CUTF8StringView & ModuleFilePath)
```

AST · строки 21–33

```
23 Если (ModuleFilePath.IsEmpty())
25   Возвращает CUTF8StringView()
28 Объявляет — CUTF8StringView DirPath, FileName;
29 Вызывает FilePathUtils::SplitPath(ModuleFilePath, DirPath, FileName)
30 Объявляет — CUTF8StringView Stem, Extension;
31 Вызывает FilePathUtils::SplitFileName(FileName, Stem, Extension)
32 Возвращает Stem
```

<a id="sym-1593096"></a>

## uLang::CSourceModule::FindSubmodule

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 35 · function

```
TOptional<TSRef<CSourceModule>> uLang::CSourceModule::FindSubmodule(const CUTF8StringView & ModuleName) const
```

Возвращает результат _Submodules.FindByKey с аргументами ModuleName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает _Submodules.FindByKey(ModuleName)
```

<a id="sym-1593097"></a>

## uLang::CSourceModule::AddSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 40 · function

```
void uLang::CSourceModule::AddSnippet(const TSRef<ISourceSnippet> & Snippet)
```

AST · строки 40–45

```
42 Вызывает ULANG_ASSERTF(!_SourceSnippets.Contains(Snippet), "Duplicate Snippet `%s`!", *Snippet->GetPath())
44 Вызывает _SourceSnippets.Add(Snippet)
```

<a id="sym-1593098"></a>

## uLang::CSourceModule::RemoveSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 47 · function

```
bool uLang::CSourceModule::RemoveSnippet(const TSRef<ISourceSnippet> & Snippet,bool bRecursive)
```

AST · строки 47–53

```
49 Возвращает !VisitAll([&Snippet, bRecursive](CSourceModule& Module) { return Module._SourceSnippets.Remove(Snippet) == 0 && bRecursive; })
```

<a id="sym-1593099"></a>

## uLang::CSourceModule::RemoveSnippet::__anond154d1670102

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 50 · function

```
uLang::CSourceModule::RemoveSnippet::__anond154d1670102(CSourceModule& Module)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&Snippet, bRecursive]
51 Возвращает Module._SourceSnippets.Remove(Snippet) == 0 && bRecursive
```

<a id="sym-1593100"></a>

## uLang::CSourcePackage::GetNumSnippets

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 59 · function

```
int32_t uLang::CSourcePackage::GetNumSnippets() const
```

AST · строки 59–68

```
61 Объявляет — int32_t NumSnippets = 0;
62 Вызывает _RootModule->VisitAll([&NumSnippets](const CSourceModule& Module) { NumSnippets += Module._SourceSnippets.Num(); return true; })
67 Возвращает NumSnippets
```

<a id="sym-1593101"></a>

## uLang::CSourcePackage::GetNumSnippets::__anond154d1670202

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 63 · function

```
uLang::CSourcePackage::GetNumSnippets::__anond154d1670202(const CSourceModule& Module)
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [&NumSnippets]
64 Обновляет NumSnippets операцией += с Module._SourceSnippets.Num()
65 Возвращает true
```

<a id="sym-1593102"></a>

## uLang::CSourcePackage::SetDependencyPackages

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 70 · function

```
void uLang::CSourcePackage::SetDependencyPackages(TArray<CUTF8String> && PackageNames)
```

AST · строки 70–73

```
72 Записывает в _Settings._DependencyPackages значение Move(PackageNames)
```

<a id="sym-1593103"></a>

## uLang::CSourcePackage::AddDependencyPackage

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 75 · function

```
void uLang::CSourcePackage::AddDependencyPackage(const CUTF8StringView & PackageName)
```

Передаёт управление _Settings._DependencyPackages.Add с аргументами PackageName. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает _Settings._DependencyPackages.Add(PackageName)
```

<a id="sym-1593104"></a>

## uLang::CSourcePackage::TruncateVniDestDir

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 80 · function

```
void uLang::CSourcePackage::TruncateVniDestDir()
```

AST · строки 80–87

```
82 Объявляет — CUTF8StringView VniParentDir, VniBaseDir;
83 Если (_Settings._VniDestDir)
85   Записывает в _Settings._VniDestDir значение FilePathUtils::GetFileName(*_Settings._VniDestDir)
```

<a id="sym-1593105"></a>

## uLang::CSourcePackage::RemoveSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 89 · function

```
bool uLang::CSourcePackage::RemoveSnippet(const uLang::TSRef<ISourceSnippet> & Snippet)
```

Возвращает результат _RootModule->RemoveSnippet с аргументами Snippet, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает _RootModule->RemoveSnippet(Snippet, true)
```

<a id="sym-1593106"></a>

## uLang::CSourcePackage::GenerateFingerprint

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 94 · function

```
void uLang::CSourcePackage::GenerateFingerprint(uLang::TSRef<uLang::ISolFingerprintGenerator> & Generator) const
```

AST · строки 94–132

```
97 Вызывает _Settings.GenerateFingerprint(Generator)
102 Если (_Settings._Role == ExternalPackageRole && _Digest.IsSet())
104   Вызывает _Digest->GenerateFingerprint(Generator)
106 Иначе
109   Объявляет — TArray<const uLang::ISourceSnippet*> Snippets;
110   Вызывает _RootModule->VisitAll([&Snippets](const uLang::CSourceModule& Module) { for (const uLang::TSRef<uLang::ISourceSnippet>& SourceSnippet : Module._SourceSnippets) { Snippets.Add(SourceSnippet.Get()); } return true; })
119   Вызывает Algo::Sort(Snippets, [](const uLang::ISourceSnippet* LHS, const uLang::ISourceSnippet* RHS) { return LHS->GetPath().ToStringView() < RHS->GetPath().ToStringView(); })
123   Перебор — for (const uLang::ISourceSnippet* SourceSnippet : Snippets)
125     Объявляет — uLang::TOptional<uLang::CUTF8String> Text = SourceSnippet->GetText();
126     Если (Text.IsSet())
128       Вызывает Generator->Update(Text->AsCString(), Text->ByteLen(), CUTF8String("Snippet - %s", *SourceSnippet->GetPath()).AsCString())
```

<a id="sym-1593107"></a>

## uLang::CSourcePackage::GenerateFingerprint::__anond154d1670302

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 111 · function

```
uLang::CSourcePackage::GenerateFingerprint::__anond154d1670302(const uLang::CSourceModule& Module)
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — [&Snippets]
112 Перебор — for (const uLang::TSRef<uLang::ISourceSnippet>& SourceSnippet : Module._SourceSnippets)
114   Вызывает Snippets.Add(SourceSnippet.Get())
116 Возвращает true
```

<a id="sym-1593108"></a>

## uLang::CSourcePackage::GenerateFingerprint::__anond154d1670402

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 120 · function

```
uLang::CSourcePackage::GenerateFingerprint::__anond154d1670402(const uLang::ISourceSnippet* LHS, const uLang::ISourceSnippet* RHS)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — []
121 Возвращает LHS->GetPath().ToStringView() < RHS->GetPath().ToStringView()
```

<a id="sym-1593109"></a>

## uLang::CSourceProject::CSourceProject

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 134 · function

```
uLang::CSourceProject::CSourceProject(const CSourceProject & Other)
```

AST · строки 134–138

```
135 Инициализирует — : _Packages(Other._Packages) , _Name(Other._Name)
137 Пустое тело функции.
```

<a id="sym-1593110"></a>

## uLang::CSourceProject::GetNumSnippets

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 140 · function

```
int32_t uLang::CSourceProject::GetNumSnippets() const
```

AST · строки 140–148

```
142 Объявляет — int32_t NumSnippets = 0;
143 Перебор — for (const SPackage& Package : _Packages)
145   Обновляет NumSnippets операцией += с Package._Package->GetNumSnippets()
147 Возвращает NumSnippets
```

<a id="sym-1593111"></a>

## uLang::CSourceProject::FindPackage

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 150 · function

```
const CSourceProject::SPackage * uLang::CSourceProject::FindPackage(const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath) const
```

AST · строки 150–158

```
152 Возвращает _Packages.FindByPredicate([&PackageName, &PackageVersePath](const SPackage& Package) { return Package._Package->GetName() == PackageName && Package._Package->GetSettings()._VersePath == PackageVersePath; })
```

<a id="sym-1593112"></a>

## uLang::CSourceProject::FindPackage::__anond154d1670502

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 153 · function

```
uLang::CSourceProject::FindPackage::__anond154d1670502(const SPackage& Package)
```

Лямбда AST · строки 153–157

```
152 Захват лямбды — [&PackageName, &PackageVersePath]
154 Возвращает Package._Package->GetName() == PackageName && Package._Package->GetSettings()._VersePath == PackageVersePath
```

<a id="sym-1593113"></a>

## uLang::CSourceProject::FindOrAddPackage

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 160 · function

```
const CSourceProject::SPackage & uLang::CSourceProject::FindOrAddPackage(const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

Границы Ctags · строки 160–171

```
162 Объявляет — const SPackage* Package = FindPackage(PackageName, PackageVersePath);
163 Если (Package)
165   Возвращает *Package
168 Объявляет — SPackage& NewPackage = _Packages[_Packages.Add({TSRef<CSourcePackage>::New(PackageName, TSRef<CSourceModule>::New("")), false})];
169 Вызывает NewPackage._Package->SetVersePath(PackageVersePath)
170 Возвращает NewPackage
```

<a id="sym-1593114"></a>

## uLang::CSourceProject::AddSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 173 · function

```
void uLang::CSourceProject::AddSnippet(const uLang::TSRef<ISourceSnippet> & Snippet,const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

AST · строки 173–176

```
175 Вызывает FindOrAddPackage(PackageName, PackageVersePath)._Package->_RootModule->AddSnippet(Snippet)
```

<a id="sym-1593115"></a>

## uLang::CSourceProject::RemoveSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 178 · function

```
bool uLang::CSourceProject::RemoveSnippet(const TSRef<ISourceSnippet> & Snippet)
```

AST · строки 178–189

```
180 Перебор — for (const SPackage& Package : _Packages)
182   Если (Package._Package->RemoveSnippet(Snippet))
184     Возвращает true
188 Возвращает false
```

<a id="sym-1593116"></a>

## uLang::CSourceProject::TruncateVniDestDirs

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 191 · function

```
void uLang::CSourceProject::TruncateVniDestDirs()
```

AST · строки 191–197

```
193 Перебор — for (const SPackage& Package : _Packages)
195   Вызывает Package._Package->TruncateVniDestDir()
```

<a id="sym-1593117"></a>

## uLang::CSourceProject::PopulateTransitiveDependencyMap

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 199 · function

```
void uLang::CSourceProject::PopulateTransitiveDependencyMap(uLang::TMap<const CSourcePackage *,uLang::TArray<const CSourcePackage * >> & OutPackageToSortedDependencies)
```

AST · строки 199–271

```
202 Объявляет — uLang::TMap<CUTF8String, const CSourcePackage*> PackageNameMap;
203 Цикл — for (int32_t Index = 0; Index < _Packages.Num(); ++Index)
205   Объявляет — CSourcePackage* SourcePackage = _Packages[Index]._Package;
206   Вызывает PackageNameMap.Insert(SourcePackage->GetName(), SourcePackage)
209 Объявляет — uLang::TSet<const CSourcePackage*> Visited;
210 Объявляет — auto PopulateDependencyMapRecursive = [&OutPackageToSortedDependencies, &PackageNameMap, &Visited]( const CSourcePackage* Package, uLang::TSet<const CSourcePackage*>& TransitiveDependencies, auto& PopulateDependencyMapRecursiveFn) -> void { // Don't follow possible cycles in the graph
            if (Visited.Contains(Package))
            {
                return;
            }
            Visited.Insert(Package);

            // If we already found all transitive dependencies, append them here
            if (OutPackageToSortedDependencies.Contains(Package))
            {
                const uLang::TArray<const CSourcePackage*>& SortedDeps = *OutPackageToSortedDependencies.Find(Package);
                for (const CSourcePackage* Dependency : SortedDeps)
                {
                    TransitiveDependencies.Insert(Dependency);
                }
                return;
            }

            // This is a package we haven't walked before, append its dependencies recursively for (const CUTF8String& DependencyName : Package->GetSettings()._DependencyPackages) { const CSourcePackage** DependentPackage = PackageNameMap.Find(DependencyName); ULANG_ASSERTF(DependentPackage, "Cannot find Package for Dependency %s", DependencyName.AsCString()); TransitiveDependencies.Insert(*DependentPackage); PopulateDependencyMapRecursiveFn( *DependentPackage, TransitiveDependencies, PopulateDependencyMapRecursiveFn); } // Now that recursive calls are complete, remove ourselves from visited in // case the same dependency is shared by multiple parts of the graph. Visited.Remove(Package); };
248 Цикл — for (int32_t Index = 0; Index < _Packages.Num(); ++Index)
250   Объявляет — CSourcePackage* SourcePackage = _Packages[Index]._Package;
252   Вызывает Visited.Empty()
253   Объявляет — TSet<const CSourcePackage*> TransitiveDependencies;
254   Вызывает PopulateDependencyMapRecursive(SourcePackage, TransitiveDependencies, PopulateDependencyMapRecursive)
256   Объявляет — uLang::TArray<const CSourcePackage*> SortedDeps;
257   Вызывает SortedDeps.Reserve(TransitiveDependencies.Num())
258   Перебор — for (const CSourcePackage* Dependency : TransitiveDependencies)
260     Вызывает SortedDeps.Add(Dependency)
262   Вызывает SortedDeps.StableSort([](const CSourcePackage& A, const CSourcePackage& B) -> bool { return A.GetName().ToStringView() < B.GetName().ToStringView(); })
269   Вызывает OutPackageToSortedDependencies.Insert(SourcePackage, uLang::MoveIfPossible(SortedDeps))
```

<a id="sym-1593118"></a>

## uLang::CSourceProject::PopulateTransitiveDependencyMap::__anond154d1670602

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 214 · function

```
void uLang::CSourceProject::PopulateTransitiveDependencyMap::__anond154d1670602( const CSourcePackage* Package, uLang::TSet<const CSourcePackage*>& TransitiveDependencies, auto& PopulateDependencyMapRecursiveFn)
```

Лямбда AST · строки 214–246

```
210 Захват лямбды — [&OutPackageToSortedDependencies, &PackageNameMap, &Visited]
216 Если (Visited.Contains(Package))
218   Завершает вызов без значения
220 Вызывает Visited.Insert(Package)
223 Если (OutPackageToSortedDependencies.Contains(Package))
225   Объявляет — const uLang::TArray<const CSourcePackage*>& SortedDeps = *OutPackageToSortedDependencies.Find(Package);
226   Перебор — for (const CSourcePackage* Dependency : SortedDeps)
228     Вызывает TransitiveDependencies.Insert(Dependency)
230   Завершает вызов без значения
234 Перебор — for (const CUTF8String& DependencyName : Package->GetSettings()._DependencyPackages)
236   Объявляет — const CSourcePackage** DependentPackage = PackageNameMap.Find(DependencyName);
237   Вызывает ULANG_ASSERTF(DependentPackage, "Cannot find Package for Dependency %s", DependencyName.AsCString())
238   Вызывает TransitiveDependencies.Insert(*DependentPackage)
239   Вызывает PopulateDependencyMapRecursiveFn( *DependentPackage, TransitiveDependencies, PopulateDependencyMapRecursiveFn)
245 Вызывает Visited.Remove(Package)
```

<a id="sym-1593119"></a>

## uLang::CSourceProject::PopulateTransitiveDependencyMap::__anond154d1670702

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 263 · function

```
bool uLang::CSourceProject::PopulateTransitiveDependencyMap::__anond154d1670702(const CSourcePackage& A, const CSourcePackage& B)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — []
264 Возвращает A.GetName().ToStringView() < B.GetName().ToStringView()
```

<a id="sym-1593120"></a>

## uLang::CSourceProject::GeneratePackageFingerprints

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProject.cpp, строка 273 · function

```
void uLang::CSourceProject::GeneratePackageFingerprints(TSRef<ISolFingerprintGenerator> & Generator)
```

AST · строки 273–330

```
285 Объявляет — TMap<const CSourcePackage*, FSolFingerprint> PackageInitialFingerprints;
286 Цикл — for (int32_t Index = 0; Index < _Packages.Num(); ++Index)
288   Объявляет — CSourcePackage* SourcePackage = _Packages[Index]._Package;
290   Объявляет — FSolFingerprint Fingerprint = SourcePackage->GetFingerprint();
291   Если (Fingerprint == FSolFingerprint::Zero)
294     Вызывает Generator->Reset()
295     Вызывает SourcePackage->GenerateFingerprint(Generator)
296     Записывает в Fingerprint значение Generator->Finalize(CUTF8String("GeneratePackageFingerprints_InitialPackageFingerprint - %s", SourcePackage->GetName().AsCString()).AsCString())
299   Вызывает PackageInitialFingerprints.Insert(SourcePackage, Fingerprint)
303 Объявляет — uLang::TMap<const CSourcePackage*, uLang::TArray<const CSourcePackage*>> PackageToSortedDependencies;
304 Вызывает PopulateTransitiveDependencyMap(PackageToSortedDependencies)
307 Цикл — for (int32_t Index = 0; Index < _Packages.Num(); ++Index)
309   Объявляет — CSourcePackage* SourcePackage = _Packages[Index]._Package;
311   Вызывает Generator->Reset()
313   Объявляет — const FSolFingerprint& InitialPackageFingerprint = *PackageInitialFingerprints.Find(SourcePackage);
314   Вызывает ULANG_ASSERT(InitialPackageFingerprint != FSolFingerprint::Zero)
316   Вызывает Generator->Update(&InitialPackageFingerprint, sizeof(InitialPackageFingerprint), CUTF8String("PackageFingerprint (%s : %s)", SourcePackage->GetName().AsCString(), InitialPackageFingerprint.ToCUTF8String().AsCString()).AsCString())
319   Объявляет — TArray<const CSourcePackage*>& SortedTransitiveDependencies = *PackageToSortedDependencies.Find(SourcePackage);
320   Перебор — for (const CSourcePackage* DependencyPackage : SortedTransitiveDependencies)
322     Объявляет — const FSolFingerprint& DependencyPackageFingerprint = *PackageInitialFingerprints.Find(DependencyPackage);
323     Вызывает Generator->Update(&DependencyPackageFingerprint, sizeof(DependencyPackageFingerprint), CUTF8String("\tDependencyFingerprint (%s : %s)", DependencyPackage->GetName().AsCString(), DependencyPackageFingerprint.ToCUTF8String().AsCString()).AsCString())
327   Объявляет — const FSolFingerprint CompletePackageFingerprint = Generator->Finalize(CUTF8String("GeneratePackageFingerprints - %s", SourcePackage->GetName().AsCString()).AsCString());
328   Вызывает SourcePackage->SetFingerprint(CompletePackageFingerprint)
```

<a id="sym-1593121"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 14 · function

```
bool uLang::ToJSON(const SWorkspacePackageRef & Value,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 14–45

```
16 Если (!JSON)
18   Возвращает false
21 Вызывает JSON->SetObject()
28 Объявляет — CUTF8StringBuilder DisplayName(Value._VersePath.IsFilled() ? Value._VersePath : Value._Name);
33 Объявляет — static constexpr char AssetsPackageSuffix[] = "/Assets";
34 Если (Value._Name.IsFilled() && ULANG_ENSUREF(Value._Name != AssetsPackageSuffix, "A Verse package should not be able to be given the name of `/Assets`! This indicates an issue " "with the way the package was created! (Verse path: %s)", Value._VersePath.AsCString()) && Value._Name.ToStringView().EndsWith(AssetsPackageSuffix))
41   Вызывает DisplayName.Append(" (Assets)")
43 Возвращает ToJSON(DisplayName.MoveToString(), "name", JSON, Allocator) && ToJSON(Value._DirPath, "path", JSON, Allocator)
```

<a id="sym-1593122"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 47 · function

```
bool uLang::ToJSON(const SWorkspaceDesc & Value,JSONDocument * JSON)
```

AST · строки 47–68

```
49 Если (!JSON)
51   Возвращает false
54 Вызывает JSON->SetObject()
55 Объявляет — auto& Allocator = JSON->GetAllocator();
57 Если (!ToJSON(Value._Folders, "folders", JSON, Allocator))
59   Возвращает false
62 Если (Value._AddSettingsFunc && !Value._AddSettingsFunc(JSON, Value._WorkspaceFilePath))
64   Возвращает false
67 Возвращает true
```

<a id="sym-1593123"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 70 · function

```
bool uLang::ToJSON(const CSourceModule & Value,JSONDocument * JSON)
```

AST · строки 70–80

```
72 Если (!JSON)
74   Возвращает false
77 Вызывает JSON->SetObject()
79 Возвращает true
```

<a id="sym-1593124"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 82 · function

```
bool uLang::ToJSON(const EVerseScope Scope,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 82–89

```
84 Если (!JSON)
86   Возвращает false
88 Возвращает ToJSON(CUTF8StringView(ToString(Scope)), JSON, Allocator)
```

<a id="sym-1593125"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 91 · function

```
bool uLang::ToJSON(const EPackageRole Role,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 91–98

```
93 Если (!JSON)
95   Возвращает false
97 Возвращает ToJSON(CUTF8StringView(ToString(Role)), JSON, Allocator)
```

<a id="sym-1593126"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 100 · function

```
bool uLang::ToJSON(const CSourcePackage::SSettings & Value,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 100–117

```
102 Если (!JSON)
104   Возвращает false
107 Вызывает JSON->SetObject()
109 Возвращает ToJSON(Value._VersePath, "versePath", JSON, Allocator) && ToJSON(Value._VerseScope, "verseScope", JSON, Allocator) && ToJSON(Value._Role, "role", JSON, Allocator) && ToJSON(Value._VerseVersion, "verseVersion", JSON, Allocator) && (!Value._bTreatModulesAsImplicit || ToJSON(Value._bTreatModulesAsImplicit, "treatModulesAsImplicit", JSON, Allocator)) && ToJSON(Value._DependencyPackages, "dependencyPackages", JSON, Allocator) && ToJSON(Value._VniDestDir, "vniDestDir", JSON, Allocator) && ToJSON(Value._bAllowExperimental, "allowExperimental", JSON, Allocator)
```

<a id="sym-1593127"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 119 · function

```
bool uLang::ToJSON(const CSourcePackage & Value,JSONDocument * JSON)
```

AST · строки 119–122

```
121 Возвращает ToJSON(Value.GetSettings(), JSON, JSON->GetAllocator())
```

<a id="sym-1593128"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 124 · function

```
bool uLang::ToJSON(const SPackageDesc & Value,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 124–137

```
126 Если (!JSON)
128   Возвращает false
131 Вызывает JSON->SetObject()
133 Возвращает ToJSON(Value._Name, "name", JSON, Allocator) && ToJSON(Value._DirPath, "dirPath", JSON, Allocator) && ToJSON(Value._FilePaths, "filePaths", JSON, Allocator) && ToJSON(Value._Settings, "settings", JSON, Allocator)
```

<a id="sym-1593129"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 139 · function

```
bool uLang::ToJSON(const SPackageRef & Value,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 139–151

```
141 Если (!JSON)
143   Возвращает false
146 Вызывает JSON->SetObject()
148 Возвращает ToJSON(Value._FilePath, "path", JSON, Allocator) && ToJSON(Value._Desc, "desc", JSON, Allocator) && ToJSON(Value._ReadOnly, "readOnly", JSON, Allocator)
```

<a id="sym-1593130"></a>

## uLang::ToJSON

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 153 · function

```
bool uLang::ToJSON(const SProjectDesc & Value,JSONDocument * JSON)
```

AST · строки 153–163

```
155 Если (!JSON)
157   Возвращает false
160 Вызывает JSON->SetObject()
162 Возвращает ToJSON(Value._Packages, "packages", JSON, JSON->GetAllocator())
```

<a id="sym-1593131"></a>

## uLang::CSourceProjectWriter::WritePackage

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 165 · function

```
bool uLang::CSourceProjectWriter::WritePackage(const CSourcePackage & Package,const CUTF8String & DestinationDir,const EWriteFlags WriteFlags,SPackageDesc * OutPackageDesc) const
```

AST · строки 165–294

```
167 Объявляет — auto WritePackageDesc = [&Package, &OutPackageDesc](const CUTF8StringView& NewPackageDir) { // Create package descriptor if requested if (OutPackageDesc) { OutPackageDesc->_DirPath = NewPackageDir; OutPackageDesc->_Name = Package.GetName(); OutPackageDesc->_Settings = Package.GetSettings(); } };
178 Если (Package.GetName().IsEmpty())
180   Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSyntax_MalformedPackageFile, CUTF8String("Package has no name.") })
185   Возвращает false
189 Объявляет — const CUTF8String FlatPackageName = Package.GetName().Replace('/', '-');
192 Объявляет — const CUTF8String NewPackageDir = FilePathUtils::CombinePaths(DestinationDir, FlatPackageName);
194 Если (WriteFlags == EWriteFlags::UserSources && Package.GetSettings()._VerseScope != Cases<EVerseScope::PublicUser, EVerseScope::InternalUser>)
197   Вызывает WritePackageDesc(NewPackageDir)
198   Возвращает true
202 Если (_FileSystem->DoesDirectoryExist(NewPackageDir.AsCString()))
204   Если (!_FileSystem->DeleteDirectory(NewPackageDir.AsCString()))
206     Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotDeleteDirectory, CUTF8String("Failed to remove preexisting package directory `%s`.", *DestinationDir) })
211     Возвращает false
216 Если (!_FileSystem->CreateDirectory(NewPackageDir.AsCString()))
218   Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotCreateDirectory, CUTF8String("Unable to create directory `%s`.", *NewPackageDir) })
223   Возвращает false
227 Объявляет — auto WriteModule = [this, &WriteFlags](const CSourceModule& Module, const CUTF8String& ParentModuleDir, auto& WriteModule) { // Build directory for new module CUTF8String NewModuleDir = FilePathUtils::CombinePaths(ParentModuleDir, Module.GetName()); if (!_FileSystem->CreateDirectory(NewModuleDir.AsCString())) { fprintf(stderr, "Failed to create module directory.\n"); return false; } // Loop over all source snippets and place them into the module folder for (const TSRef<ISourceSnippet>& Snippet : Module._SourceSnippets) { if (!WriteSourceSnippet(Module, Snippet, NewModuleDir)) { return false; } } // Recurse into submodules for (const TSRef<CSourceModule>& Submodule : Module._Submodules) { if (!WriteModule(*Submodule, NewModuleDir, WriteModule)) { return false; } } // If we have a name override, we need to create a vmodule file in the directory so that // subdirectories will also be renamed as they normally do. CUTF8StringView NameOverride = Module.GetNameFromFile(); if (NameOverride.IsFilled() && CSourceFileProject::IsValidModuleName(NameOverride)) { CUTF8String ModuleFile = FilePathUtils::CombinePaths(NewModuleDir, Module.GetName()) + ModuleExt; if (!_FileSystem->FileWrite(ModuleFile.AsCString(), "", 0)) { _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotWriteText, CUTF8String("Unable to write module file `%s`.", *ModuleFile) }); } } return true; };
272 Если (!WriteModule(*Package._RootModule, NewPackageDir, WriteModule))
274   Возвращает false
278 Если (WriteFlags == EWriteFlags::All)
280   Объявляет — const bool bIsDigestPackage = Package._Digest.IsSet() && Package.GetNumSnippets() == 0;
281   Если (bIsDigestPackage)
284     Если (!WriteDigestSnippet(Package._Digest->_Snippet, NewPackageDir, FlatPackageName))
286       Возвращает false
291 Вызывает WritePackageDesc(NewPackageDir)
293 Возвращает true
```

<a id="sym-1593132"></a>

## uLang::CSourceProjectWriter::WritePackage::__anonef76df440102

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 167 · function

```
uLang::CSourceProjectWriter::WritePackage::__anonef76df440102(const CUTF8StringView& NewPackageDir)
```

Лямбда AST · строки 167–175

```
167 Захват лямбды — [&Package, &OutPackageDesc]
169 Если (OutPackageDesc)
171   Записывает в OutPackageDesc->_DirPath значение NewPackageDir
172   Записывает в OutPackageDesc->_Name значение Package.GetName()
173   Записывает в OutPackageDesc->_Settings значение Package.GetSettings()
```

<a id="sym-1593133"></a>

## uLang::CSourceProjectWriter::WritePackage::__anonef76df440202

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 228 · function

```
uLang::CSourceProjectWriter::WritePackage::__anonef76df440202(const CSourceModule& Module, const CUTF8String& ParentModuleDir, auto& WriteModule)
```

Лямбда AST · строки 228–271

```
227 Захват лямбды — [this, &WriteFlags]
230 Объявляет — CUTF8String NewModuleDir = FilePathUtils::CombinePaths(ParentModuleDir, Module.GetName());
231 Если (!_FileSystem->CreateDirectory(NewModuleDir.AsCString()))
233   Вызывает fprintf(stderr, "Failed to create module directory.\n")
234   Возвращает false
238 Перебор — for (const TSRef<ISourceSnippet>& Snippet : Module._SourceSnippets)
240   Если (!WriteSourceSnippet(Module, Snippet, NewModuleDir))
242     Возвращает false
247 Перебор — for (const TSRef<CSourceModule>& Submodule : Module._Submodules)
249   Если (!WriteModule(*Submodule, NewModuleDir, WriteModule))
251     Возвращает false
257 Объявляет — CUTF8StringView NameOverride = Module.GetNameFromFile();
258 Если (NameOverride.IsFilled() && CSourceFileProject::IsValidModuleName(NameOverride))
260   Объявляет — CUTF8String ModuleFile = FilePathUtils::CombinePaths(NewModuleDir, Module.GetName()) + ModuleExt;
261   Если (!_FileSystem->FileWrite(ModuleFile.AsCString(), "", 0))
263     Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotWriteText, CUTF8String("Unable to write module file `%s`.", *ModuleFile) })
270 Возвращает true
```

<a id="sym-1593134"></a>

## uLang::CSourceProjectWriter::WriteProject

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 296 · function

```
bool uLang::CSourceProjectWriter::WriteProject(const CSourceProject & Project,const CUTF8String & DestinationDir,CUTF8String * ResultProjectFilePath,const EWriteFlags WriteFlags) const
```

AST · строки 296–360

```
299 Если (_FileSystem->DoesDirectoryExist(DestinationDir.AsCString()))
301   Если (!_FileSystem->DeleteDirectory(DestinationDir.AsCString()))
303     Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotDeleteDirectory, CUTF8String("Failed to remove preexisting destination directory `%s`.", *DestinationDir) })
308     Возвращает false
313 Если (!_FileSystem->CreateDirectory(DestinationDir.AsCString()))
315   Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotCreateDirectory, CUTF8String("Unable to create directory `%s`.", *DestinationDir) })
320   Возвращает false
324 Объявляет — SProjectDesc ProjectDesc;
325 Вызывает ProjectDesc._Packages.Reserve(Project._Packages.Num())
326 Перебор — for (const CSourceProject::SPackage& Package : Project._Packages)
329   Объявляет — SPackageDesc PackageDesc;
330   Если (!WritePackage(*Package._Package, DestinationDir, WriteFlags, &PackageDesc))
332     Возвращает false
338   Если (PackageDesc._Settings._VerseScope == uLang::Cases<uLang::EVerseScope::InternalUser, uLang::EVerseScope::PublicUser>)
341     Записывает в PackageDesc._Settings._Role значение uLang::EPackageRole::Source
345   Вызывает ProjectDesc._Packages.Add({ ._FilePath=EResult::Unspecified, ._Desc=PackageDesc, ._ReadOnly=Package._bReadonly, ._Build=true })
352 Если (ResultProjectFilePath)
354   Объявляет — CUTF8String ProjectFilePath = FilePathUtils::CombinePaths(DestinationDir, CUTF8String("%s%s", *Project.GetName(), ProjectExt._Begin));
355   Вызывает WriteProjectFile(ProjectDesc, ProjectFilePath)
356   Записывает в *ResultProjectFilePath значение ProjectFilePath
359 Возвращает true
```

<a id="sym-1593135"></a>

## uLang::CSourceProjectWriter::WriteProjectFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 362 · function

```
bool uLang::CSourceProjectWriter::WriteProjectFile(const SProjectDesc & ProjectDesc,const CUTF8String & ProjectFilePath) const
```

Возвращает результат WriteJSONFile с аргументами ProjectDesc, &ToJSON, EDiagnostic::ErrSyntax_MalformedProjectFile, ProjectFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает WriteJSONFile(ProjectDesc, &ToJSON, EDiagnostic::ErrSyntax_MalformedProjectFile, ProjectFilePath)
```

<a id="sym-1593136"></a>

## uLang::CSourceProjectWriter::WriteVSCodeWorkspaceFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 367 · function

```
bool uLang::CSourceProjectWriter::WriteVSCodeWorkspaceFile(const SWorkspaceDesc & WorkspaceDesc,const CUTF8String & WorkspaceFilePath) const
```

Возвращает результат WriteJSONFile с аргументами WorkspaceDesc, &ToJSON, EDiagnostic::ErrSyntax_MalformedProjectFile, WorkspaceDesc._WorkspaceFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает WriteJSONFile(WorkspaceDesc, &ToJSON, EDiagnostic::ErrSyntax_MalformedProjectFile, WorkspaceDesc._WorkspaceFilePath)
```

<a id="sym-1593137"></a>

## uLang::CSourceProjectWriter::GetProjectDesc

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 372 · function

```
SProjectDesc uLang::CSourceProjectWriter::GetProjectDesc(const CSourceProject & Project)
```

AST · строки 372–392

```
374 Объявляет — SProjectDesc ProjectDesc;
376 Перебор — for (const CSourceProject::SPackage& Package : Project._Packages)
378   Объявляет — SPackageRef PackageRef{};
379   Если (Package._Package->GetFilePath().IsFilled())
381     Записывает в PackageRef._FilePath значение Package._Package->GetFilePath()
383   Иначе
385     Записывает в PackageRef._Desc значение SPackageDesc{ Package._Package->GetName(), Package._Package->GetDirPath(), {}, Package._Package->GetSettings() }
387   Записывает в PackageRef._ReadOnly значение Package._bReadonly
388   Вызывает ProjectDesc._Packages.Add(PackageRef)
391 Возвращает ProjectDesc
```

<a id="sym-1593138"></a>

## uLang::CSourceProjectWriter::GetWorkspaceDesc

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 394 · function

```
SWorkspaceDesc uLang::CSourceProjectWriter::GetWorkspaceDesc(const CSourceProject & Project,const CUTF8String & ProjectFilePath)
```

AST · строки 394–416

```
396 Объявляет — SWorkspaceDesc WorkspaceDesc;
398 Перебор — for (const CSourceProject::SPackage& Package : Project._Packages)
400   Если (Package._Package->GetSettings()._Role != ConstraintPackageRole)
402     Вызывает WorkspaceDesc._Folders.Add({._Name = Package._Package->GetName(), ._DirPath = Package._Package->GetDirPath(), ._VersePath = Package._Package->GetSettings()._VersePath})
408 Если (ProjectFilePath.IsFilled())
410   Вызывает WorkspaceDesc._Folders.Add({ ._Name="vproject - DO NOT MODIFY", ._DirPath=FilePathUtils::GetDirectory(ProjectFilePath)})
415 Возвращает WorkspaceDesc
```

<a id="sym-1593139"></a>

## uLang::Private::GetSnippetRelativeDirectory

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 421 · function

```
CUTF8String uLang::Private::GetSnippetRelativeDirectory(const CSourceModule & Module,const TSRef<ISourceSnippet> & Snippet)
```

AST · строки 421–432

```
423 Объявляет — const CUTF8String& ModulePath = Module.GetFilePath();
424 Если (ModulePath.IsFilled() && ModulePath != "/")
426   Возвращает FilePathUtils::ConvertFullPathToRelative(Snippet->GetPath(), FilePathUtils::GetDirectory(ModulePath))
428 Иначе
430   Возвращает FilePathUtils::GetFileName(Snippet->GetPath())
```

<a id="sym-1593140"></a>

## uLang::CSourceProjectWriter::WriteSnippetInternal

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 435 · function

```
bool uLang::CSourceProjectWriter::WriteSnippetInternal(const TSRef<ISourceSnippet> & Snippet,const CUTF8String & Path) const
```

AST · строки 435–452

```
437 Объявляет — TOptional<CUTF8String> SnippetText = Snippet->GetText();
438 Если (SnippetText)
440   Если (!_FileSystem->CreateDirectory(FilePathUtils::GetDirectory(Path).AsCString()) || !_FileSystem->FileWrite(*Path, **SnippetText, (*SnippetText).ByteLen()))
443     Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotWriteText, CUTF8String("Unable to write snippet file `%s`.", *Path) })
448     Возвращает false
451 Возвращает true
```

<a id="sym-1593141"></a>

## uLang::CSourceProjectWriter::WriteSourceSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 454 · function

```
bool uLang::CSourceProjectWriter::WriteSourceSnippet(const CSourceModule & Module,const TSRef<ISourceSnippet> & Snippet,const CUTF8String & ContainingDir) const
```

AST · строки 454–458

```
456 Объявляет — const CUTF8String NewSnippetPath = FilePathUtils::CombinePaths(ContainingDir, Private::GetSnippetRelativeDirectory(Module, Snippet));
457 Возвращает WriteSnippetInternal(Snippet, NewSnippetPath)
```

<a id="sym-1593142"></a>

## uLang::CSourceProjectWriter::WriteDigestSnippet

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 475 · function

```
bool uLang::CSourceProjectWriter::WriteDigestSnippet(const TSRef<ISourceSnippet> & Snippet,const CUTF8String & ContainingDir,const CUTF8String & FlatPackageName) const
```

AST · строки 475–483

```
477 Объявляет — const CUTF8String SnippetPath = Snippet->GetPath();
478 Объявляет — CUTF8StringView SnippetPathView = SnippetPath.ToStringView();
479 Объявляет — int32_t Split = SnippetPathView.Find(FlatPackageName) + FlatPackageName.ByteLen();
480 Объявляет — const CUTF8String NewSnippetPath = ContainingDir + SnippetPathView.SubViewTrimBegin(Split);
482 Возвращает WriteSnippetInternal(Snippet, NewSnippetPath)
```

<a id="sym-1593143"></a>

## uLang::CSourceProjectWriter::WriteJSONFile

Source/Runtime/VerseCompiler/Private/uLang/SourceProject/SourceProjectWriter.cpp, строка 486 · function

```
bool uLang::CSourceProjectWriter::WriteJSONFile(const T & Object,bool (* ToJSON)(const T & Value,JSONDocument * JSON),EDiagnostic SerializationError,const CUTF8String & DestinationPath) const
```

AST · строки 486–533

```
489 Объявляет — JSONAllocator Allocator;
490 Объявляет — JSONMemoryPoolAllocator MemoryPoolAllocator(RAPIDJSON_ALLOCATOR_DEFAULT_CHUNK_CAPACITY, &Allocator);
491 Объявляет — const size_t JSONStackCapacity = 1024;
494 Объявляет — JSONDocument Document(&MemoryPoolAllocator, JSONStackCapacity, &Allocator);
495 Объявляет — const bool bIsSerializeSuccess = ToJSON(Object, &Document);
496 Если (!bIsSerializeSuccess)
498   Вызывает _Diagnostics->AppendGlitch({ SerializationError, CUTF8String("Cannot serialize contents of file `%s`.", *DestinationPath) })
503   Возвращает false
507 Объявляет — JSONStringBuffer Buffer;
508 Объявляет — JSONStringWriter Writer(Buffer);
509 Объявляет — const bool bJSONWriteSuccess = Document.Accept(Writer);
510 Если (!bJSONWriteSuccess)
512   Вызывает _Diagnostics->AppendGlitch({ SerializationError, CUTF8String("Cannot serialize contents of file `%s`.", *DestinationPath) })
517   Возвращает false
521 Объявляет — const bool bWriteSuccess = _FileSystem->FileWrite(DestinationPath.AsCString(), Buffer.GetString(), Buffer.GetSize());
522 Если (!bWriteSuccess)
524   Вызывает _Diagnostics->AppendGlitch({ EDiagnostic::ErrSystem_CannotWriteText, CUTF8String("Unable to write file `%s`.", *DestinationPath) })
529   Возвращает false
532 Возвращает true
```

<a id="sym-1593144"></a>

## Verse::CVstPrinter::CVstPrinter

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 25 · function

```
Verse::CVstPrinter::CVstPrinter(uLang::CUTF8StringBuilder & out_string,const int32_t InitialIndent=0)
```

AST · строки 25–32

```
26 Инициализирует — : os(out_string) , indent_amount(InitialIndent) , Format(EFormat::Newline) , bNewlinesOk(true)
31 Вызывает do_indent()
```

<a id="sym-1593145"></a>

## Verse::CVstPrinter::~CVstPrinter

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 35 · function

```
Verse::CVstPrinter::~CVstPrinter()
```

AST · строки 35–41

```
37 Если (os.LastByte() != '\n')
39   Вызывает os.Append('\n')
```

<a id="sym-1593146"></a>

## Verse::CVstPrinter::DoNewline

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 43 · function

```
void Verse::CVstPrinter::DoNewline(bool NeedSeparator=true)
```

AST · строки 43–62

```
45 Если (!bNewlinesOk)
47   Если (NeedSeparator && Format == EFormat::Newline)
49     Вызывает os.Append(';')
51   Если (os.LastByte() != ' ')
53     Вызывает os.Append(' ')
56 Иначе
58   Операция — NumberOfNewlines++
59   Вызывает os.Append('\n')
60   Вызывает do_indent()
```

<a id="sym-1593147"></a>

## Verse::CVstPrinter::VisitWith

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 71 · function

```
void Verse::CVstPrinter::VisitWith(const Vst::TNodeRef<Vst::Node> & Node,EFormat InFormat)
```

AST · строки 71–77

```
73 Объявляет — EFormat OldFormat = Format;
74 Записывает в Format значение InFormat
75 Вызывает Vst::Node::VisitWith(Node, *this)
76 Записывает в Format значение OldFormat
```

<a id="sym-1593148"></a>

## Verse::CVstPrinter::PrintCommaSeparatedChildren

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 79 · function

```
void Verse::CVstPrinter::PrintCommaSeparatedChildren(const Vst::Node & parent)
```

AST · строки 79–90

```
81 Объявляет — const int32_t NumChildren = parent.GetChildCount();
82 Цикл — for (int32_t ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
84   Если (ChildIndex)
86     Вызывает os.Append(',')
88   Вызывает PrintElementWithFormat(parent.GetChildren()[ChildIndex], EFormat::Comma)
```

<a id="sym-1593149"></a>

## Verse::CVstPrinter::PrintAuxAfter

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 92 · function

```
void Verse::CVstPrinter::PrintAuxAfter(const Vst::TNodePtr<Vst::Clause> & Aux)
```

AST · строки 92–99

```
94 Если (!Aux)
96   Завершает вызов без значения
98 Вызывает VisitClauseWithFormat(*Aux, EFormat::Attributes)
```

<a id="sym-1593150"></a>

## Verse::CVstPrinter::PrintElementWithFormat

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 101 · function

```
void Verse::CVstPrinter::PrintElementWithFormat(const Vst::TNodeRef<Vst::Node> & InNode,EFormat InFormat)
```

AST · строки 101–107

```
103 Объявляет — EFormat OldFormat = Format;
104 Записывает в Format значение InFormat
105 Вызывает PrintElement(InNode)
106 Записывает в Format значение OldFormat
```

<a id="sym-1593151"></a>

## Verse::CVstPrinter::PrintElement

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 109 · function

```
void Verse::CVstPrinter::PrintElement(const Vst::TNodeRef<Vst::Node> & InNode)
```

AST · строки 109–132

```
111 Объявляет — const Vst::TNodePtr<Vst::Clause>& Aux = InNode->GetAux();
112 Объявляет — bool bPrintAuxAfter = InNode->IsA<Vst::Identifier>() || InNode->IsA<Vst::PrePostCall>();
113 Объявляет — bool bPrintAnyAux = Aux.IsValid() && !InNode->IsA<Vst::Mutation>();
115 Если (bPrintAnyAux && !bPrintAuxAfter && Aux)
117   Объявляет — int ByteLen = os.ByteLen();
118   Вызывает VisitClauseWithFormat(*Aux, EFormat::AtAttributes)
119   Если (ByteLen < os.ByteLen())
121     Вызывает DoNewline()
126 Вызывает VisitWith(InNode, Format)
128 Если (bPrintAnyAux && bPrintAuxAfter && Aux)
130   Вызывает VisitClauseWithFormat(*Aux, EFormat::Attributes)
```

<a id="sym-1593152"></a>

## Verse::CVstPrinter::StripAnyClause

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 134 · function

```
const Vst::TNodeRef<Vst::Node> & Verse::CVstPrinter::StripAnyClause(const Vst::TNodeRef<Vst::Node> & Node)
```

Границы Ctags · строки 134–145

```
136 Вызывает ULANG_ASSERT(Node.IsValid())
137 Если (const Vst::Clause* Clause = Node->AsNullable<Vst::Clause>())
139   Вызывает ULANG_ASSERTF(Clause->GetChildCount() == 1, "expected clause with a single child")
140   Объявляет — const Vst::TNodeRef<Vst::Node>& Child = Clause->GetChildren()[0];
141   Вызывает ULANG_ASSERT(Child.IsValid())
142   Возвращает Child
144 Возвращает Node
```

<a id="sym-1593153"></a>

## Verse::CVstPrinter::VisitClause

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 147 · function

```
void Verse::CVstPrinter::VisitClause(const Vst::Clause & Clause)
```

AST · строки 147–155

```
149 Объявляет — int Count = CountNonComments(Clause.GetChildren());
150 Объявляет — EFormat ClauseFormat = Clause.GetForm() == Vst::Clause::EForm::NoSemicolonOrNewline && Count > 1 ? EFormat::Comma : EFormat::Newline;
154 Вызывает VisitClauseWithFormat(Clause, ClauseFormat)
```

<a id="sym-1593154"></a>

## Verse::CVstPrinter::VisitClauseWithFormat

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 157 · function

```
void Verse::CVstPrinter::VisitClauseWithFormat(const Vst::Clause & Clause,EFormat InFormat)
```

AST · строки 157–163

```
159 Объявляет — EFormat OldFormat = Format;
160 Записывает в Format значение InFormat
161 Вызывает VisitExpressionList(Clause.GetChildren())
162 Записывает в Format значение OldFormat
```

<a id="sym-1593155"></a>

## Verse::CVstPrinter::VisitExpressionListWithFormat

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 165 · function

```
void Verse::CVstPrinter::VisitExpressionListWithFormat(const Vst::NodeArray & Expressions,EFormat InFormat)
```

AST · строки 165–171

```
167 Объявляет — EFormat OldFormat = Format;
168 Записывает в Format значение InFormat
169 Вызывает VisitExpressionList(Expressions)
170 Записывает в Format значение OldFormat
```

<a id="sym-1593156"></a>

## Verse::CVstPrinter::VisitExpressionList

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 173 · function

```
void Verse::CVstPrinter::VisitExpressionList(const Vst::NodeArray & Expressions)
```

AST · строки 173–218

```
175 Объявляет — bool bOldNewlinesOk = bNewlinesOk;
176 Объявляет — bool bListNewlineOk = bNewlinesOk && Format != EFormat::Comma;
177 Объявляет — bool bExpressionNewlineOk = bListNewlineOk && Format != uLang::Cases<EFormat::AtAttributes, EFormat::Attributes>;
179 Записывает в bNewlinesOk значение bListNewlineOk
180 Объявляет — const int32_t NumExpressions = Expressions.Num();
181 Цикл — for (int32_t Idx = 0; Idx < NumExpressions; ++Idx)
183   Объявляет — const Vst::TNodeRef<Vst::Node>& Expression = StripAnyClause(Expressions[Idx]);
184   Если (!Expression->IsA<Vst::Comment>())
186     Если (Format == uLang::Cases<EFormat::Newline>)
188       Если (Idx != 0 || bNewlinesOk)
190         Вызывает DoNewline()
193     Иначе
193       Если (Format == EFormat::AtAttributes)
195         Вызывает DoNewline()
196         Вызывает os.Append('@')
198       Иначе
198         Если (Format == EFormat::Attributes)
200           Вызывает os.Append('<')
202     Записывает в bNewlinesOk значение bExpressionNewlineOk
203     Вызывает PrintElement(Expression)
204     Записывает в bNewlinesOk значение bListNewlineOk
206     Если (Format == EFormat::Comma && Idx < NumExpressions - 1)
208       Вызывает os.Append(',')
209       Вызывает DoNewline(false)
211     Иначе
211       Если (Format == EFormat::Attributes)
213         Вызывает os.Append('>')
217 Записывает в bNewlinesOk значение bOldNewlinesOk
```

<a id="sym-1593157"></a>

## Verse::CVstPrinter::VisitBinaryOp

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 220 · function

```
void Verse::CVstPrinter::VisitBinaryOp(const Vst::TNodeRef<Vst::Node> & Operand1,const char * OperandCstr,const Vst::TNodeRef<Vst::Node> & Operand2,bool bRhsNewLinesOk)
```

AST · строки 220–243

```
225 Объявляет — bool bOldNewlinesOk = bNewlinesOk;
226 Записывает в bNewlinesOk значение false
227 Вызывает PrintElement(Operand1)
228 Записывает в bNewlinesOk значение bOldNewlinesOk && bRhsNewLinesOk
230 Вызывает os.Append(OperandCstr)
231 Обновляет indent_amount операцией += с 2
232 Если (Operand2->GetElementType() == Vst::NodeType::Clause)
234   Объявляет — const Vst::TNodeRef<Vst::Clause>& RhsClause = Operand2.As<Vst::Clause>();
235   Вызывает PrintClause(*RhsClause)
237 Иначе
239   Вызывает PrintElementWithFormat(Operand2, EFormat::Newline)
241 Записывает в bNewlinesOk значение bOldNewlinesOk
242 Обновляет indent_amount операцией -= с 2
```

<a id="sym-1593158"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 247 · function

```
void Verse::CVstPrinter::visit(const Vst::Comment & node)
```

AST · строки 247–250

```
248 Пустое тело функции.
```

<a id="sym-1593159"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 252 · function

```
void Verse::CVstPrinter::visit(const Vst::Project & node)
```

AST · строки 252–258

```
254 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : node.GetChildren())
256   Вызывает PrintElement(child)
```

<a id="sym-1593160"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 260 · function

```
void Verse::CVstPrinter::visit(const Vst::Package & node)
```

AST · строки 260–266

```
262 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : node.GetChildren())
264   Вызывает PrintElement(child)
```

<a id="sym-1593161"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 268 · function

```
void Verse::CVstPrinter::visit(const Vst::Module & node)
```

AST · строки 268–274

```
270 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : node.GetChildren())
272   Вызывает PrintElement(child)
```

<a id="sym-1593162"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 276 · function

```
void Verse::CVstPrinter::visit(const Vst::Snippet & node)
```

AST · строки 276–279

```
278 Вызывает VisitExpressionList(node.GetChildren())
```

<a id="sym-1593163"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 281 · function

```
void Verse::CVstPrinter::visit(const Vst::PrefixOpLogicalNot & node)
```

AST · строки 281–287

```
283 Вызывает os.Append("not")
284 Объявляет — const Vst::TNodeRef<Vst::Node>& Operand = node.GetInnerNode();
285 Вызывает os.Append(' ')
286 Вызывает Vst::Node::VisitWith(Operand, *this)
```

<a id="sym-1593164"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 289 · function

```
void Verse::CVstPrinter::visit(const Vst::Definition & Node)
```

AST · строки 289–304

```
291 Объявляет — const Vst::TNodeRef<Vst::Node>& LeftOperand = Node.GetOperandLeft();
293 Объявляет — const char* OpCStr;
294 Если (LeftOperand->IsA<Vst::TypeSpec>())
296   Записывает в OpCStr значение " = "
298 Иначе
300   Записывает в OpCStr значение " := "
302 Объявляет — const Vst::TNodeRef<Vst::Node>& RightOperand = Node.GetOperandRight();
303 Вызывает VisitBinaryOp(LeftOperand, OpCStr, RightOperand, true)
```

<a id="sym-1593165"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 306 · function

```
void Verse::CVstPrinter::visit(const Vst::Assignment & Node)
```

AST · строки 306–323

```
308 Операция — using EOp = Vst::Assignment::EOp;
310 Объявляет — const char* OpCStr = " UnknownOp";
312 Выбор ветви — switch (Node.GetOperandRight()->GetTag<EOp>())
314   Ветка EOp::assign
314     Записывает в OpCStr значение " = "
314     Выходит из ближайшего цикла или switch — break;
315   Ветка EOp::addAssign
315     Записывает в OpCStr значение " += "
315     Выходит из ближайшего цикла или switch — break;
316   Ветка EOp::subAssign
316     Записывает в OpCStr значение " -= "
316     Выходит из ближайшего цикла или switch — break;
317   Ветка EOp::mulAssign
317     Записывает в OpCStr значение " *= "
317     Выходит из ближайшего цикла или switch — break;
318   Ветка EOp::divAssign
318     Записывает в OpCStr значение " /= "
318     Выходит из ближайшего цикла или switch — break;
319   Ветка default
319     Вызывает ULANG_ENSUREF(false, "Unknown assignment operator!")
319     Выходит из ближайшего цикла или switch — break;
322 Вызывает VisitBinaryOp(Node.GetOperandLeft(), OpCStr, Node.GetOperandRight(), true)
```

<a id="sym-1593166"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 325 · function

```
void Verse::CVstPrinter::visit(const Vst::BinaryOpCompare & node)
```

AST · строки 325–342

```
327 Объявляет — const char* OpCStr = " UnknownOp";
329 Выбор ветви — switch (node.GetOp())
331   Ветка Vst::BinaryOpCompare::op::lt
331     Записывает в OpCStr значение " < "
331     Выходит из ближайшего цикла или switch — break;
332   Ветка Vst::BinaryOpCompare::op::lteq
332     Записывает в OpCStr значение " <= "
332     Выходит из ближайшего цикла или switch — break;
333   Ветка Vst::BinaryOpCompare::op::gt
333     Записывает в OpCStr значение " > "
333     Выходит из ближайшего цикла или switch — break;
334   Ветка Vst::BinaryOpCompare::op::gteq
334     Записывает в OpCStr значение " >= "
334     Выходит из ближайшего цикла или switch — break;
335   Ветка Vst::BinaryOpCompare::op::eq
335     Записывает в OpCStr значение " = "
335     Выходит из ближайшего цикла или switch — break;
336   Ветка Vst::BinaryOpCompare::op::noteq
336     Записывает в OpCStr значение " <> "
336     Выходит из ближайшего цикла или switch — break;
337   Ветка default
337     Вызывает ULANG_ENSUREF(false, "Unknown compare operator!")
337     Выходит из ближайшего цикла или switch — break;
341 Вызывает VisitBinaryOp(node.GetOperandLeft(), OpCStr, node.GetOperandRight(), false)
```

<a id="sym-1593167"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 344 · function

```
void Verse::CVstPrinter::visit(const Vst::BinaryOpLogicalOr & Node)
```

AST · строки 344–356

```
346 Объявляет — const auto& Children = Node.GetChildren();
347 Объявляет — const auto NumChildren = Children.Num();
348 Если (NumChildren == 2)
350   Вызывает PrintBinaryOp(Vst::NodeType::BinaryOpLogicalOr, "or", Children[0], Children[1])
352 Иначе
354   Вызывает ULANG_ERRORF("BinaryOpLogicalOr must have exactly two Children, got total %s.", NumChildren)
```

<a id="sym-1593168"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 358 · function

```
void Verse::CVstPrinter::visit(const Vst::BinaryOpLogicalAnd & Node)
```

AST · строки 358–370

```
360 Объявляет — const auto& Children = Node.GetChildren();
361 Объявляет — const auto NumChildren = Children.Num();
362 Если (NumChildren == 2)
364   Вызывает PrintBinaryOp(Vst::NodeType::BinaryOpLogicalAnd, "and", Children[0], Children[1])
366 Иначе
368   Вызывает ULANG_ERRORF("BinaryOpLogicalOr must have exactly two Children, got total %s.", NumChildren)
```

<a id="sym-1593169"></a>

## Verse::CVstPrinter::PrintBinaryOp

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 372 · function

```
void Verse::CVstPrinter::PrintBinaryOp(Vst::NodeType NodeType,const CUTF8String & String,const Vst::TNodeRef<Vst::Node> & Left,const Vst::TNodeRef<Vst::Node> & Right)
```

AST · строки 372–383

```
374 Объявляет — const int32_t Op_Precedence = GetOperatorPrecedence(NodeType);
376 Вызывает PrintElementParen(Left, Left->GetPrecedence() <= Op_Precedence)
378 Вызывает os.Append(' ')
379 Вызывает os.Append(String)
380 Вызывает os.Append(' ')
382 Вызывает PrintElementParen(Right, Right->GetPrecedence() <= Op_Precedence)
```

<a id="sym-1593170"></a>

## Verse::CVstPrinter::PrintElementParen

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 385 · function

```
void Verse::CVstPrinter::PrintElementParen(const Vst::TNodeRef<Vst::Node> & Node,bool bUseParen=true)
```

AST · строки 385–390

```
387 Если (bUseParen)
387   Вызывает os.Append('(')
388 Вызывает PrintElement(Node)
389 Если (bUseParen)
389   Вызывает os.Append(')')
```

<a id="sym-1593171"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 392 · function

```
void Verse::CVstPrinter::visit(const Vst::BinaryOp & Node)
```

AST · строки 392–432

```
394 Объявляет — Vst::NodeType NodeType = Node.GetElementType();
395 Объявляет — const int32_t Op_Precedence = GetOperatorPrecedence(NodeType);
397 Объявляет — const auto& Children = Node.GetChildren();
398 Объявляет — const auto NumChildren = Children.Num();
400 Если (NumChildren > 1)
402   Объявляет — int Ix = 0;
404   Цикл с условием — while (Ix < NumChildren && Children[Ix]->GetElementType() == Vst::NodeType::Operator)
406     Вызывает os.Append(Children[Ix]->As<Vst::Operator>().GetSourceText())
407     Если (Ix > 0)
407       Вызывает os.Append(' ')
408     Операция — ++Ix
411   Если (Ix < NumChildren)
413     Вызывает PrintElementParen(Children[Ix], Children[Ix]->GetPrecedence() <= Op_Precedence)
414     Операция — ++Ix
417   Цикл с условием — while (Ix < NumChildren)
419     Цикл с условием — while (Ix < NumChildren && Children[Ix]->GetElementType() == Vst::NodeType::Operator)
421       Вызывает os.Append(Children[Ix]->As<Vst::Operator>().GetSourceText())
422       Операция — ++Ix
424     Вызывает PrintElementParen(Children[Ix], Children[Ix]->GetPrecedence() <= Op_Precedence)
425     Операция — ++Ix
428 Иначе
430   Вызывает ULANG_ERRORF("BinaryOp must have more than one child, got %s.", NumChildren)
```

<a id="sym-1593172"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 434 · function

```
void Verse::CVstPrinter::visit(const Vst::BinaryOpRange & Node)
```

AST · строки 434–445

```
436 Объявляет — const auto& Children = Node.GetChildren();
437 Если (Children.Num() == 2)
439   Вызывает PrintBinaryOp(Vst::NodeType::BinaryOpRange, "..", Children[0], Children[1])
441 Иначе
443   Вызывает ULANG_ERRORF("BinaryOpRange must have exactly two Children.")
```

<a id="sym-1593173"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 447 · function

```
void Verse::CVstPrinter::visit(const Vst::BinaryOpArrow & node)
```

AST · строки 447–458

```
449 Объявляет — const auto& Children = node.GetChildren();
450 Если (Children.Num() == 2)
452   Вызывает PrintBinaryOp(Vst::NodeType::BinaryOpArrow, "->", Children[0], Children[1])
454 Иначе
456   Вызывает ULANG_ERRORF("BinaryOpArrow must have exactly two children.")
```

<a id="sym-1593174"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 460 · function

```
void Verse::CVstPrinter::visit(const Vst::Where & Node)
```

AST · строки 460–482

```
462 Если (Node.GetChildCount() < 1)
464   Вызывает ULANG_ERRORF("Where must have at least one child.")
466 Вызывает PrintElement(Node.GetLhs())
467 Вызывает os.Append(" where")
468 Объявляет — Vst::Where::RhsView Rhs = Node.GetRhs();
469 Если (Rhs.IsEmpty())
471   Завершает вызов без значения
473 Вызывает os.Append(' ')
474 Объявляет — auto I = Rhs.begin();
475 Вызывает PrintElement(*I)
476 Операция — ++I
477 Цикл — for (auto Last = Rhs.end(); I != Last; ++I)
479   Вызывает os.Append(", ")
480   Вызывает PrintElement(*I)
```

<a id="sym-1593175"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 484 · function

```
void Verse::CVstPrinter::visit(const Vst::Mutation & Node)
```

AST · строки 484–515

```
486 Если (Node.GetChildCount() != 1)
488   Вызывает ULANG_ERRORF("Var must have one child.")
490 Выбор ветви — switch (Node._Keyword)
492   Ветка Vst::Mutation::EKeyword::Var
493     Вызывает os.Append("var")
494     Вызывает PrintAuxAfter(Node.GetAux())
495     Вызывает os.Append(' ')
496     Если (Node._bLive)
498       Вызывает os.Append("live ")
500     Выходит из ближайшего цикла или switch — break;
501   Ветка Vst::Mutation::EKeyword::Set
502     Вызывает os.Append("set ")
503     Если (Node._bLive)
505       Вызывает os.Append("live ")
507     Выходит из ближайшего цикла или switch — break;
508   Ветка Vst::Mutation::EKeyword::Live
509     Вызывает os.Append("live ")
510     Выходит из ближайшего цикла или switch — break;
511   Ветка default
512     Вызывает ULANG_UNREACHABLE()
514 Вызывает PrintElement(Node.Child())
```

<a id="sym-1593176"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 517 · function

```
void Verse::CVstPrinter::visit(const Vst::TypeSpec & node)
```

AST · строки 517–543

```
519 Если (node.GetChildCount() == 2)
521   Объявляет — const auto& Lhs = node.GetLhs();
522   Объявляет — const auto& Rhs = node.GetRhs();
524   Вызывает PrintElementParen(Lhs, Lhs->GetPrecedence() <= GetOperatorPrecedence(Vst::NodeType::TypeSpec))
525   Вызывает os.Append(':')
527   Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : node._TypeSpecComments)
529     Вызывает Vst::Node::VisitWith(CommentNode, *this)
531   Вызывает PrintElementParen(Rhs, Rhs->GetPrecedence() <= GetOperatorPrecedence(Vst::NodeType::TypeSpec))
533 Иначе
533   Если (node.GetChildCount() == 1)
535     Вызывает os.Append(':')
536     Объявляет — const auto& Type = node.GetChildren()[0];
537     Вызывает PrintElement(Type)
539   Иначе
541     Вызывает ULANG_ERRORF("TypeSpec must have either one or two children.")
```

<a id="sym-1593177"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 547 · function

```
void Verse::CVstPrinter::visit(const Vst::FlowIf & Node)
```

AST · строки 547–596

```
549 Операция — using EOp = Vst::FlowIf::ClauseTag;
551 Объявляет — const Vst::NodeArray& NodeChildren = Node.GetChildren();
552 Объявляет — const int32_t NumChildren = Node.GetChildCount();
554 Цикл — for (int32_t Ix = 0; Ix < NumChildren; Ix += 1)
556   Объявляет — const Vst::TNodeRef<Vst::Clause>& Clause = NodeChildren[Ix].As<Vst::Clause>();
558   Объявляет — const char* Keyword = nullptr;
559   Выбор ветви — switch (Clause->GetTag<EOp>())
561     Ветка EOp::if_identifier
562       Записывает в Keyword значение Ix == 0 ? "if" : "else if "
563       Выходит из ближайшего цикла или switch — break;
564     Ветка EOp::condition
565       Выходит из ближайшего цикла или switch — break;
566     Ветка EOp::then_body
567       Записывает в Keyword значение "then "
568       Выходит из ближайшего цикла или switch — break;
569     Ветка EOp::else_body
570       Записывает в Keyword значение "else "
571       Выходит из ближайшего цикла или switch — break;
574   Если (Keyword)
576     Вызывает DoNewline(false)
577     Вызывает os.Append(Keyword)
579   Объявляет — int ByteLen = os.ByteLen();
580   Если (Clause->GetTag<EOp>() != EOp::if_identifier)
582     Вызывает os.Append('{')
584   Операция — indent_amount++
585   Вызывает VisitClause(*Clause)
586   Операция — --indent_amount
587   Если (Clause->GetTag<EOp>() != EOp::if_identifier)
589     Если (ByteLen < os.ByteLen())
591       Вызывает DoNewline(false)
593     Вызывает os.Append('}')
```

<a id="sym-1593178"></a>

## Verse::CVstPrinter::VisitPrePostCall

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 598 · function

```
void Verse::CVstPrinter::VisitPrePostCall(const Vst::PrePostCall & node,int32_t First,int32_t Last)
```

AST · строки 598–634

```
600 Цикл — for (int i = First; i <= Last; i += 1)
602   Объявляет — const auto& child = node.GetChildren()[i];
603   Операция — using Op = Verse::Vst::PrePostCall::Op;
604   Объявляет — auto thisOp = child->GetTag<Op>();
605   Если (thisOp == Op::Expression)
607     Вызывает PrintElement(child)
609   Иначе
609     Если (thisOp == Op::DotIdentifier)
611       Если (i > First)
613         Вызывает os.Append('.')
615       Вызывает PrintElement(child)
617     Иначе
617       Если (thisOp == Op::FailCall || thisOp == Op::SureCall)
619         Операция — ++indent_amount
620         Вызывает os.Append(thisOp == Op::SureCall ? '(' : '[')
621         Вызывает VisitClause(*child.As<Vst::Clause>())
622         Вызывает os.Append(thisOp == Op::SureCall ? ')' : ']')
623         Операция — --indent_amount
625       Иначе
625         Если (thisOp == Op::Pointer)
627           Вызывает os.Append('^')
629         Иначе
629           Если (thisOp == Op::Option)
631             Вызывает os.Append('?')
```

<a id="sym-1593179"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 636 · function

```
void Verse::CVstPrinter::visit(const Vst::PrePostCall & node)
```

AST · строки 636–643

```
638 Объявляет — const int32_t NumChildren = node.GetChildCount();
639 Объявляет — bool bOldNewlinesOk = bNewlinesOk;
640 Записывает в bNewlinesOk значение false
641 Вызывает VisitPrePostCall(node, 0, NumChildren - 1)
642 Записывает в bNewlinesOk значение bOldNewlinesOk
```

<a id="sym-1593180"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 645 · function

```
void Verse::CVstPrinter::visit(const Vst::Identifier & node)
```

AST · строки 645–654

```
647 Если (node.GetChildCount())
649   Вызывает os.Append('(')
650   Вызывает PrintCommaSeparatedChildren(node)
651   Вызывает os.Append(":)")
653 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593181"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 656 · function

```
void Verse::CVstPrinter::visit(const Vst::Operator & node)
```

AST · строки 656–659

```
658 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593182"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 661 · function

```
void Verse::CVstPrinter::visit(const Vst::IntLiteral & node)
```

AST · строки 661–664

```
663 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593183"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 666 · function

```
void Verse::CVstPrinter::visit(const Vst::FloatLiteral & node)
```

AST · строки 666–669

```
668 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593184"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 671 · function

```
void Verse::CVstPrinter::visit(const Vst::CharLiteral & node)
```

AST · строки 671–674

```
673 Вызывает os.Append(node.ToString())
```

<a id="sym-1593185"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 676 · function

```
void Verse::CVstPrinter::visit(const Vst::StringLiteral & node)
```

AST · строки 676–681

```
678 Вызывает os.Append("\"")
679 Вызывает os.Append(uLang::VerseStringEscaping::EscapeString(node.GetStringValue()))
680 Вызывает os.Append("\"")
```

<a id="sym-1593186"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 683 · function

```
void Verse::CVstPrinter::visit(const Vst::PathLiteral & node)
```

AST · строки 683–686

```
685 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593187"></a>

## Verse::CVstPrinter::CountNonComments

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 688 · function

```
int Verse::CVstPrinter::CountNonComments(const Vst::NodeArray & Nodes)
```

AST · строки 688–701

```
690 Объявляет — int Count = 0;
691 Объявляет — const int32_t NumNodes = Nodes.Num();
692 Цикл — for (int32_t Idx = 0; Idx < NumNodes; ++Idx)
694   Объявляет — const Vst::TNodeRef<Vst::Node>& Node = StripAnyClause(Nodes[Idx]);
695   Если (!Node->IsA<Vst::Comment>())
697     Операция — Count++
700 Возвращает Count
```

<a id="sym-1593188"></a>

## Verse::CVstPrinter::PrintClause

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 708 · function

```
void Verse::CVstPrinter::PrintClause(const Vst::Clause & Clause,bool bHideEmptyBraces=false)
```

AST · строки 708–727

```
710 Объявляет — int Count = CountNonComments(Clause.GetChildren());
711 Если (Count == 0)
713   Если (!bHideEmptyBraces)
715     Вызывает os.Append("{}")
718 Иначе
720   Объявляет — EFormat ClauseFormat = Clause.GetForm() == Vst::Clause::EForm::NoSemicolonOrNewline && Count > 1 ? EFormat::Comma : EFormat::Newline;
723   Если (ClauseFormat == EFormat::Comma)
723     Вызывает os.Append('(')
724   Вызывает VisitClauseWithFormat(Clause, ClauseFormat)
725   Если (ClauseFormat == EFormat::Comma)
725     Вызывает os.Append(')')
```

<a id="sym-1593189"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 729 · function

```
void Verse::CVstPrinter::visit(const Vst::Interpolant & node)
```

Передаёт управление ULANG_ERRORF с аргументами "Unexpected Interpolant node". Сам вызов записан как отдельная инструкция.

AST · строки 729–732

```
731 Вызывает ULANG_ERRORF("Unexpected Interpolant node")
```

<a id="sym-1593190"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 734 · function

```
void Verse::CVstPrinter::visit(const Vst::InterpolatedString & node)
```

AST · строки 734–755

```
736 Вызывает os.Append("\"")
737 Перебор — for (const Vst::TNodeRef<Vst::Node>& Child : node.GetChildren())
739   Если (const Vst::StringLiteral* StringLiteral = Child->AsNullable<Vst::StringLiteral>())
741     Вызывает os.Append(uLang::VerseStringEscaping::EscapeString(StringLiteral->GetStringValue()))
743   Иначе
743     Если (const Vst::Interpolant* Interpolant = Child->AsNullable<Vst::Interpolant>())
745       Вызывает os.Append("{")
746       Вызывает PrintClause(Interpolant->GetChildren()[0]->As<Vst::Clause>(), /*bHideEmptyBraces*/true)
747       Вызывает os.Append("}")
749     Иначе
751       Вызывает ULANG_ERRORF("Unexpected InterpolatedString VST node child %s", GetNodeTypeName(Child->GetElementType()))
754 Вызывает os.Append("\"")
```

<a id="sym-1593191"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 757 · function

```
void Verse::CVstPrinter::visit(const Vst::Lambda & Node)
```

AST · строки 757–771

```
759 Объявляет — const int32_t NumChildren = Node.GetChildCount();
760 Если (ULANG_ENSUREF(NumChildren >= 2, "Lambda must have at least 2 children"))
762   Объявляет — bool bOldNewlinesOk = bNewlinesOk;
763   Записывает в bNewlinesOk значение false
764   Вызывает PrintElement(Node.GetDomain())
765   Записывает в bNewlinesOk значение bOldNewlinesOk
766   Вызывает os.Append(" => ")
767   Обновляет indent_amount операцией += с 2
768   Вызывает PrintClause(*Node.GetRange())
769   Обновляет indent_amount операцией -= с 2
```

<a id="sym-1593192"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 773 · function

```
void Verse::CVstPrinter::visit(const Vst::Control & node)
```

AST · строки 773–814

```
775 Объявляет — bool bPrintReturnExpression = false;
777 Выбор ветви — switch (node._Keyword)
779   Ветка Vst::Control::EKeyword::Return
780     Вызывает os.Append("return")
781     Записывает в bPrintReturnExpression значение true
782     Выходит из ближайшего цикла или switch — break;
783   Ветка Vst::Control::EKeyword::Break
784     Вызывает os.Append("break")
785     Выходит из ближайшего цикла или switch — break;
786   Ветка Vst::Control::EKeyword::Yield
787     Вызывает os.Append("yield")
788     Выходит из ближайшего цикла или switch — break;
789   Ветка Vst::Control::EKeyword::Continue
790     Вызывает os.Append("continue")
791     Выходит из ближайшего цикла или switch — break;
792   Ветка default
793     Вызывает ULANG_UNREACHABLE()
796 Если (node.GetChildCount() == 0)
798   Завершает вызов без значения
801 Если (bPrintReturnExpression)
803   Объявляет — const Vst::TNodeRef<Vst::Node>& ReturnExpr = node.GetReturnExpression();
804   Если (ReturnExpr.IsValid())
807     Вызывает os.Append(' ')
809   Объявляет — bool bOldNewlinesOk = bNewlinesOk;
810   Записывает в bNewlinesOk значение false
811   Вызывает PrintElement(ReturnExpr)
812   Записывает в bNewlinesOk значение bOldNewlinesOk
```

<a id="sym-1593193"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 816 · function

```
void Verse::CVstPrinter::visit(const Vst::Macro & Node)
```

AST · строки 816–884

```
818 Вызывает ULANG_ENSUREF(Node.GetChildCount() > 1, "Malformed macro")
819 Объявляет — const Vst::TNodeRef<Vst::Node>& Name = Node.GetName();
820 Объявляет — CUTF8String NameString = "";
821 Если (Vst::Identifier* Identifier = Name->AsNullable<Vst::Identifier>())
823   Записывает в NameString значение Identifier->GetStringValue()
832 Если (NameString == "assert keep")
834   Если (Vst::Clause* Clause = Node.GetChildren()[1]->AsNullable<Vst::Clause>())
836     Если (Vst::StringLiteral* String = Clause->GetChildren()[0]->AsNullable<Vst::StringLiteral>())
838       Вызывает os.Append(String->GetStringValue())
839       Завершает вызов без значения
844 Объявляет — bool bOldNewlinesOk = bNewlinesOk;
845 Объявляет — bool bMacroNewlinesOk = bNewlinesOk || NameString == "module" || NameString == "class" || NameString == "interface";
846 Записывает в bNewlinesOk значение bMacroNewlinesOk
848 Вызывает PrintElement(Node.GetName())
850 Цикл — for (int ChildIndex = 1; ChildIndex < Node.GetChildCount(); ++ChildIndex)
852   Объявляет — const Vst::TNodeRef<Vst::Clause>& Child = Node.GetChildren()[ChildIndex].As<Vst::Clause>();
853   Объявляет — vsyntax::res_t ChildTag = Child->GetTag<vsyntax::res_t>();
854   Если (ChildTag == vsyntax::res_of)
856     Вызывает os.Append('(')
857     Записывает в bNewlinesOk значение false
859   Иначе
861     Если (ChildTag != vsyntax::res_none)
863       Вызывает DoNewline(false)
864       Вызывает os.Append(vsyntax::scan_reserved_t()[ChildTag])
866     Вызывает os.Append('{')
869   Операция — indent_amount++
870   Вызывает VisitClause(*Child)
871   Записывает в bNewlinesOk значение bMacroNewlinesOk
872   Операция — indent_amount--
873   Если (Child->GetTag<vsyntax::res_t>() == vsyntax::res_of)
875     Вызывает os.Append(')')
877   Иначе
879     Вызывает DoNewline(false)
880     Вызывает os.Append('}')
883 Записывает в bNewlinesOk значение bOldNewlinesOk
```

<a id="sym-1593194"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 887 · function

```
void Verse::CVstPrinter::visit(const Vst::Clause & node)
```

Передаёт управление ULANG_ENSUREF с аргументами false, "A clause means nothing without the context of its parent, the parent is responsible for serializing it". Сам вызов записан как отдельная инструкция.

AST · строки 887–890

```
889 Вызывает ULANG_ENSUREF(false, "A clause means nothing without the context of its parent, the parent is responsible for serializing it")
```

<a id="sym-1593195"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 892 · function

```
void Verse::CVstPrinter::visit(const Vst::Parens & Node)
```

AST · строки 892–899

```
894 Вызывает os.Append('(')
895 Операция — ++indent_amount
896 Вызывает VisitExpressionListWithFormat(Node.GetChildren(), EFormat::Comma)
897 Операция — --indent_amount
898 Вызывает os.Append(')')
```

<a id="sym-1593196"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 901 · function

```
void Verse::CVstPrinter::visit(const Vst::Commas & Node)
```

AST · строки 901–904

```
903 Вызывает VisitExpressionListWithFormat(Node.GetChildren(), EFormat::Comma)
```

<a id="sym-1593197"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 906 · function

```
void Verse::CVstPrinter::visit(const Vst::Placeholder & Placeholder)
```

AST · строки 906–911

```
908 Вызывает os.Append("stub{")
909 Вызывает os.Append(Placeholder.GetSourceText())
910 Вызывает os.Append("}")
```

<a id="sym-1593198"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 913 · function

```
void Verse::CVstPrinter::visit(const Vst::ParseError & Error)
```

AST · строки 913–916

```
915 Вызывает os.AppendFormat("Error (%d:%d) : %s", Error.Whence().BeginRow(), Error.Whence().BeginColumn(), Error.GetError())
```

<a id="sym-1593199"></a>

## Verse::CVstPrinter::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 918 · function

```
void Verse::CVstPrinter::visit(const Vst::Escape & Escape)
```

AST · строки 918–925

```
920 Вызывает os.Append('&')
921 Если (Escape.GetChildCount() == 1)
923   Вызывает PrintElement(Escape.GetChildren()[0])
```

<a id="sym-1593200"></a>

## Verse::CVstPrinter::do_indent

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 930 · function

```
void Verse::CVstPrinter::do_indent()
```

AST · строки 930–936

```
932 Цикл — for (int i = 0; i < indent_amount; ++i)
934   Вызывает os.Append(IndentationString)
```

<a id="sym-1593201"></a>

## Verse::VstPrintAppend

Source/Runtime/VerseCompiler/Private/uLang/Syntax/VstPrint.cpp, строка 945 · function

```
void Verse::VstPrintAppend(const Vst::TNodeRef<Vst::Node> & VstNode,uLang::CUTF8StringBuilder & Source)
```

AST · строки 945–949

```
947 Объявляет — CVstPrinter VstPrinter(Source);
948 Вызывает Vst::Node::VisitWith(VstNode, VstPrinter)
```

<a id="sym-1593202"></a>

## Verse::PrettyPrintVisitor::PrettyPrintVisitor

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 19 · function

```
Verse::PrettyPrintVisitor::PrettyPrintVisitor(uLang::CUTF8StringBuilder & out_string,const int32_t InitialIndent=0)
```

AST · строки 19–27

```
20 Инициализирует — : os(out_string) , indent_amount(InitialIndent) , PrettyFlags(EPrettyPrintBehaviour::Default) , bNewlinePending(false) , bSpacingNewlinePending(false)
26 Вызывает do_indent()
```

<a id="sym-1593203"></a>

## Verse::PrettyPrintVisitor::PrettyPrintVisitor

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 29 · function

```
Verse::PrettyPrintVisitor::PrettyPrintVisitor(uLang::CUTF8StringBuilder & out_string,const EPrettyPrintBehaviour PrettyFlags,const int32_t InitialIndent=0)
```

AST · строки 29–37

```
30 Инициализирует — : os(out_string) , indent_amount(InitialIndent) , PrettyFlags(PrettyFlags) , bNewlinePending(false) , bSpacingNewlinePending(false)
36 Вызывает do_indent()
```

<a id="sym-1593204"></a>

## Verse::PrettyPrintVisitor::CleanUp

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 40 · function

```
void Verse::PrettyPrintVisitor::CleanUp()
```

AST · строки 40–48

```
42 Если (os.LastByte() != '\n' && (bSpacingNewlinePending || bNewlinePending))
44   Вызывает os.Append('\n')
45   Записывает в bSpacingNewlinePending значение false
46   Записывает в bNewlinePending значение false
```

<a id="sym-1593205"></a>

## Verse::PrettyPrintVisitor::PrintCommaSeparatedChildren

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 50 · function

```
void Verse::PrettyPrintVisitor::PrintCommaSeparatedChildren(const Vst::Node & parent)
```

AST · строки 50–61

```
52 Объявляет — const int32_t NumChildren = parent.GetChildCount();
53 Цикл — for (int32_t ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
55   Если (ChildIndex)
57     Вызывает os.Append(',')
59   Вызывает PrintElement(parent.GetChildren()[ChildIndex])
```

<a id="sym-1593206"></a>

## Verse::PrettyPrintVisitor::PrintAuxAfter

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 63 · function

```
void Verse::PrettyPrintVisitor::PrintAuxAfter(const Vst::TNodePtr<Vst::Clause> & Aux)
```

AST · строки 63–101

```
65 Если (!Aux)
67   Завершает вызов без значения
70 Перебор — for (const Vst::TNodeRef<Vst::Node>& CurrentChild : Aux->AccessChildren())
73   Вызывает ULANG_ASSERTF(CurrentChild->IsA<Vst::Clause>(), "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
74   Вызывает ULANG_ASSERTF(CurrentChild->GetChildCount() == 1, "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
76   Перебор — for (const Vst::TNodeRef<Vst::Node>& PreCommentNode : CurrentChild->GetPrefixComments())
78     Вызывает Vst::Node::VisitWith(PreCommentNode, *this)
82   Если (this->bNewlinePending)
84     Записывает в this->bNewlinePending значение false
86   Если (this->bSpacingNewlinePending)
88     Записывает в this->bSpacingNewlinePending значение false
92   Вызывает os.Append('<')
93   Вызывает PrintElement(CurrentChild->GetChildren()[0])
94   Вызывает os.Append('>')
96   Перебор — for (const Vst::TNodeRef<Vst::Node>& PostCommentNode : CurrentChild->GetPostfixComments())
98     Вызывает Vst::Node::VisitWith(PostCommentNode, *this)
```

<a id="sym-1593207"></a>

## Verse::PrettyPrintVisitor::PrintNodeNewLinesBefore

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 103 · function

```
void Verse::PrettyPrintVisitor::PrintNodeNewLinesBefore(const Vst::TNodeRef<Vst::Node> & InNode)
```

AST · строки 103–114

```
105 Если (InNode->HasNewLinesBefore())
107   Цикл — for (int32_t Index = 0; Index < InNode->NumNewLinesBefore(); ++Index)
109     Вызывает os.Append('\n')
111   Вызывает do_indent()
112   Записывает в bNewlinePending значение false
```

<a id="sym-1593208"></a>

## Verse::PrettyPrintVisitor::PrintNodeNewLinesAfter

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 116 · function

```
void Verse::PrettyPrintVisitor::PrintNodeNewLinesAfter(const Vst::TNodeRef<Vst::Node> & InNode)
```

AST · строки 116–126

```
118 Если (bNewlinePending && InNode->HasNewLinesAfter())
120   Цикл — for (int32_t Index = 0; Index < InNode->NumNewLinesAfter(); ++Index)
122     Вызывает os.Append('\n')
124   Записывает в bNewlinePending значение false
```

<a id="sym-1593209"></a>

## Verse::PrettyPrintVisitor::PrintElement

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 128 · function

```
void Verse::PrettyPrintVisitor::PrintElement(const Vst::TNodeRef<Vst::Node> & InNode)
```

AST · строки 128–249

```
130 Вызывает PrintNodeNewLinesBefore(InNode)
135 Если (os.LastByte() == '\n')
137   Вызывает do_indent()
139 Объявляет — const Vst::TNodePtr<Vst::Clause>& Aux = InNode->GetAux();
140 Объявляет — bool bPrintAuxAfter = InNode->IsA<Vst::Identifier>() || InNode->IsA<Vst::PrePostCall>();
141 Объявляет — bool bPrintAnyAux = Aux.IsValid() && !InNode->IsA<Vst::Mutation>();
142 Объявляет — bool bCanHaveLineBreak = true;
143 Если (InNode->HasParent())
145   Объявляет — const Vst::Node* Parent = InNode->GetParent();
148   Если (Parent->IsA<Vst::TypeSpec>() && Parent->GetChildren().IndexOfByKey(InNode) == 1)
150     Записывает в bCanHaveLineBreak значение false
153 Если (bSpacingNewlinePending && bCanHaveLineBreak)
157   Вызывает os.Append('\n')
158   Вызывает do_indent()
159   Записывает в bSpacingNewlinePending значение false
161 Если (bPrintAnyAux && !bPrintAuxAfter)
163   Перебор — for (const Vst::TNodeRef<Vst::Node>& CurrentChild : Aux->AccessChildren())
165     Если (bNewlinePending)
167       Записывает в bNewlinePending значение false
168       Вызывает os.Append('\n')
169       Вызывает do_indent()
173     Иначе
173       Если (os.LastByte() == '\n')
175         Вызывает do_indent()
179     Вызывает ULANG_ASSERTF(CurrentChild->IsA<Vst::Clause>(), "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
180     Вызывает ULANG_ASSERTF(CurrentChild->GetChildCount() == 1, "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
182     Перебор — for (const Vst::TNodeRef<Vst::Node>& PreCommentNode : CurrentChild->GetPrefixComments())
184       Вызывает Vst::Node::VisitWith(PreCommentNode, *this)
187     Если (bNewlinePending)
189       Записывает в bNewlinePending значение false
190       Вызывает os.Append('\n')
191       Вызывает do_indent()
193     Вызывает os.Append('@')
194     Объявляет — const Vst::TNodeRef<Vst::Node> AttributeNode = CurrentChild->GetChildren()[0];
195     Вызывает PrintElement(AttributeNode)
197     Если (!AttributeNode->HasNewLinesAfter() // If there is already a newline, do not add a space. This newline could have been printed by a postfix comment. && bCanHaveLineBreak && !HasTrailingNewLine(this->os))
201       Вызывает os.Append(' ')
204     Перебор — for (const Vst::TNodeRef<Vst::Node>& PostCommentNode : CurrentChild->GetPostfixComments())
206       Вызывает Vst::Node::VisitWith(PostCommentNode, *this)
215 Объявляет — const bool bIsQualifiedIdentifier = InNode->IsA<Vst::Identifier>() && InNode->GetChildCount() != 0;
216 Если (!bIsQualifiedIdentifier)
218   Перебор — for (const Vst::TNodeRef<Vst::Node>& PreCommentNode : InNode->GetPrefixComments())
220     Вызывает PrintElement(PreCommentNode)
224 Если (bNewlinePending)
226   Вызывает os.Append('\n')
227   Вызывает do_indent()
228   Записывает в bNewlinePending значение false
233 Иначе
233   Если (os.LastByte() == '\n' && indent_amount > 0)
235     Вызывает do_indent()
237 Вызывает Vst::Node::VisitWith(InNode, *this)
238 Если (bPrintAnyAux && bPrintAuxAfter)
240   Вызывает PrintAuxAfter(Aux)
242 Перебор — for (const Vst::TNodeRef<Vst::Node>& PostCommentNode : InNode->GetPostfixComments())
244   Вызывает PrintElement(PostCommentNode)
247 Записывает в bNewlinePending значение bNewlinePending || InNode->HasNewLinesAfter()
248 Вызывает PrintNodeNewLinesAfter(InNode)
```

<a id="sym-1593210"></a>

## Verse::PrettyPrintVisitor::VisitExpressionList

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 251 · function

```
void Verse::PrettyPrintVisitor::VisitExpressionList(const Vst::NodeArray & Expressions,const CUTF8StringView & Separator)
```

AST · строки 251–276

```
253 Объявляет — const int32_t NumExpressions = Expressions.Num();
254 Цикл — for (int32_t Idx = 0; Idx < NumExpressions; ++Idx)
256   Объявляет — const Vst::TNodeRef<Vst::Node>& Expression = Expressions[Idx];
257   Вызывает ULANG_ASSERT(Expression.IsValid())
258   Вызывает PrintElement(Expression)
259   Объявляет — bool bCommentFollowsCurrentComment = false;
260   Если (Expression->IsA<Vst::Comment>() && Idx < NumExpressions - 1)
262     Объявляет — const Vst::TNodeRef<Vst::Node>& NextExpression = Expressions[Idx + 1];
263     Если (NextExpression.IsValid() && NextExpression->IsA<Vst::Comment>())
265       Записывает в bCommentFollowsCurrentComment значение true
269   Если (!bNewlinePending && Idx != Expressions.Num() - 1 && CountNumTrailingNewLines(os) == 0 && // Block comments do not need separators between them. !bCommentFollowsCurrentComment)
273     Вызывает os.Append(Separator)
```

<a id="sym-1593211"></a>

## Verse::PrettyPrintVisitor::VisitClause

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 278 · function

```
void Verse::PrettyPrintVisitor::VisitClause(const Vst::TNodeRef<Vst::Clause> & Node,const CUTF8StringView & Separator)
```

AST · строки 278–281

```
280 Вызывает VisitExpressionList(Node->GetChildren(), Separator)
```

<a id="sym-1593212"></a>

## Verse::PrettyPrintVisitor::VisitBinaryOp

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 283 · function

```
void Verse::PrettyPrintVisitor::VisitBinaryOp(const Vst::TNodeRef<Vst::Node> & Operand1,const char * OperandCstr,const Vst::TNodeRef<Vst::Node> & Operand2)
```

AST · строки 283–452

```
295 Если (Operand1->HasNewLinesAfter())
297   Вызывает ULANG_ENSUREF(Operand1->NumNewLinesAfter() == 1, "A typespec definition had more than 1 newline set after it, which would result in an invalid parse; this was forced to a single newline instead!")
298   Вызывает Operand1->SetNewLineAfter(false)
299   Вызывает PrintElement(Operand1)
300   Вызывает Operand1->SetNewLineAfter(true)
301   Записывает в bNewlinePending значение true
303 Иначе
305   Вызывает PrintElement(Operand1)
307 Вызывает os.Append(OperandCstr)
309 Объявляет — int32_t SavedIndentAmount = indent_amount;
310 Объявляет — const bool bIsRhsIndentedBlock = bNewlinePending;
312 Если (Operand2->GetElementType() == Vst::NodeType::Clause)
314   Объявляет — const Vst::TNodeRef<Vst::Clause>& RhsClause = Operand2.As<Vst::Clause>();
315   Объявляет — bool bUseBraces = RhsClause->GetPunctuation() == Vst::Clause::EPunctuation::Braces;
317   Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : RhsClause->GetPrefixComments())
319     Вызывает Vst::Node::VisitWith(CommentNode, *this)
321   Если (bNewlinePending)
323     Вызывает os.Append('\n')
324     Если (bUseBraces)
326       Вызывает do_indent()
327       Вызывает os.Append("{\n")
329     Записывает в bNewlinePending значение false
330     Операция — ++indent_amount
331     Вызывает do_indent()
333   Иначе
333     Если (bUseBraces)
335       Вызывает os.Append('{')
338   Если (bIsRhsIndentedBlock)
340     Вызывает VisitClause(RhsClause, "; ")
341     Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : RhsClause->GetPostfixComments())
343       Вызывает Vst::Node::VisitWith(CommentNode, *this)
346   Иначе
346     Если (RhsClause->GetForm() == Vst::Clause::EForm::NoSemicolonOrNewline)
348       Если (RhsClause->GetChildCount() == 0)
350         Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : RhsClause->GetPostfixComments())
352           Вызывает Vst::Node::VisitWith(CommentNode, *this)
355       Иначе
357         Вызывает VisitClause(RhsClause, ", ")
358         Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : RhsClause->GetPostfixComments())
360           Вызывает Vst::Node::VisitWith(CommentNode, *this)
364     Иначе
366       Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : RhsClause->GetPrefixComments())
368         Вызывает Vst::Node::VisitWith(CommentNode, *this)
370       Вызывает VisitClause(RhsClause, "; ")
371       Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : RhsClause->GetPostfixComments())
373         Вызывает Vst::Node::VisitWith(CommentNode, *this)
413   Если (bUseBraces)
415     Если (bIsRhsIndentedBlock)
417       Если (os.LastByte() != '\n')
419         Вызывает os.Append('\n')
421       Операция — --indent_amount
422       Вызывает do_indent()
423       Вызывает os.Append('}')
424       Записывает в bNewlinePending значение true
426     Иначе
428       Если (os.LastByte() == '\n')
430         Вызывает do_indent()
432       Вызывает os.Append('}')
436 Иначе
438   Если (bIsRhsIndentedBlock || Operand2->HasNewLinesBefore())
440     Операция — ++indent_amount
442   Если (bNewlinePending)
444     Вызывает os.Append('\n')
445     Вызывает do_indent()
446     Записывает в bNewlinePending значение false
448   Вызывает PrintElement(Operand2)
451 Записывает в indent_amount значение SavedIndentAmount
```

<a id="sym-1593213"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 454 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Comment & node)
```

AST · строки 454–482

```
456 Если (this->bNewlinePending || node.HasNewLinesBefore())
458   Вызывает os.Append("\n")
459   Вызывает do_indent()
460   Записывает в this->bNewlinePending значение false
462 Если (node._Type == Vst::Comment::EType::block)
464   Вызывает os.Append(node.GetSourceText())
465   Записывает в bNewlinePending значение node.HasNewLinesAfter()
467 Иначе
467   Если (node._Type == Vst::Comment::EType::line)
469     Вызывает os.Append(node.GetSourceText())
470     Записывает в bNewlinePending значение true
472   Иначе
472     Если (node._Type == Vst::Comment::EType::ind)
474       Вызывает os.Append(node.GetSourceText())
475       Записывает в bNewlinePending значение true
477     Иначе
477       Если (node._Type == Vst::Comment::EType::frag)
479         Вызывает os.Append(node.GetSourceText())
480         Записывает в bNewlinePending значение true
```

<a id="sym-1593214"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 484 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Project & node)
```

AST · строки 484–490

```
486 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : node.GetChildren())
488   Вызывает PrintElement(child)
```

<a id="sym-1593215"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 492 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Package & node)
```

AST · строки 492–498

```
494 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : node.GetChildren())
496   Вызывает PrintElement(child)
```

<a id="sym-1593216"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 500 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Module & node)
```

AST · строки 500–506

```
502 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : node.GetChildren())
504   Вызывает PrintElement(child)
```

<a id="sym-1593217"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 508 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Snippet & node)
```

AST · строки 508–511

```
510 Вызывает VisitExpressionList(node.GetChildren(), node.GetForm() == Vst::Clause::EForm::NoSemicolonOrNewline ? ", " : "")
```

<a id="sym-1593218"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 513 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::PrefixOpLogicalNot & node)
```

AST · строки 513–532

```
515 Вызывает os.Append("not")
517 Объявляет — const Vst::TNodeRef<Vst::Node>& Operand = node.GetInnerNode();
519 Если (node.Whence().EndRow() < Operand->Whence().BeginRow())
521   Вызывает os.Append('\n')
522   Операция — ++indent_amount
523   Вызывает do_indent()
524   Вызывает Vst::Node::VisitWith(Operand, *this)
525   Операция — --indent_amount
527 Иначе
529   Вызывает os.Append(' ')
530   Вызывает Vst::Node::VisitWith(Operand, *this)
```

<a id="sym-1593219"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 534 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Definition & Node)
```

AST · строки 534–581

```
536 Объявляет — const Vst::TNodeRef<Vst::Node>& LeftOperand = Node.GetOperandLeft();
538 Объявляет — const char* OpCStr;
539 Если (LeftOperand->IsA<Vst::TypeSpec>())
544   Записывает в OpCStr значение " = "
546 Иначе
548   Записывает в OpCStr значение " := "
551 Объявляет — const Vst::TNodeRef<Vst::Node>& RightOperand = Node.GetOperandRight();
553 Вызывает VisitBinaryOp(LeftOperand, OpCStr, RightOperand)
557 Объявляет — bool bEncounteredNewline = LeftOperand->HasNewLinesAfter();
558 Объявляет — auto CurrentNode = RightOperand;
559 Цикл с условием — while (CurrentNode && !bEncounteredNewline)
561   Если (CurrentNode->HasNewLinesAfter())
563     Записывает в bEncounteredNewline значение true
564     Выходит из ближайшего цикла или switch — break;
567   Если (CurrentNode->AccessChildren().Num() > 0)
569     Записывает в CurrentNode значение CurrentNode->AccessChildren()[0]
571   Иначе
573     Вызывает CurrentNode.Reset()
574     Выходит из ближайшего цикла или switch — break;
577 Если (bEncounteredNewline)
579   Записывает в bSpacingNewlinePending значение true
```

<a id="sym-1593220"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 583 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Assignment & Node)
```

AST · строки 583–600

```
585 Операция — using EOp = Vst::Assignment::EOp;
587 Объявляет — const char* OpCStr = " UnknownOp";
589 Выбор ветви — switch (Node.GetOperandRight()->GetTag<EOp>())
591   Ветка EOp::assign
591     Записывает в OpCStr значение " = "
591     Выходит из ближайшего цикла или switch — break;
592   Ветка EOp::addAssign
592     Записывает в OpCStr значение " += "
592     Выходит из ближайшего цикла или switch — break;
593   Ветка EOp::subAssign
593     Записывает в OpCStr значение " -= "
593     Выходит из ближайшего цикла или switch — break;
594   Ветка EOp::mulAssign
594     Записывает в OpCStr значение " *= "
594     Выходит из ближайшего цикла или switch — break;
595   Ветка EOp::divAssign
595     Записывает в OpCStr значение " /= "
595     Выходит из ближайшего цикла или switch — break;
596   Ветка default
596     Вызывает ULANG_ENSUREF(false, "Unknown assignment operator!")
596     Выходит из ближайшего цикла или switch — break;
599 Вызывает VisitBinaryOp(Node.GetOperandLeft(), OpCStr, Node.GetOperandRight())
```

<a id="sym-1593221"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 602 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::BinaryOpCompare & node)
```

AST · строки 602–618

```
604 Объявляет — const char* OpCStr = " UnknownOp";
606 Выбор ветви — switch (node.GetOp())
608   Ветка Vst::BinaryOpCompare::op::lt
608     Записывает в OpCStr значение " < "
608     Выходит из ближайшего цикла или switch — break;
609   Ветка Vst::BinaryOpCompare::op::lteq
609     Записывает в OpCStr значение " <= "
609     Выходит из ближайшего цикла или switch — break;
610   Ветка Vst::BinaryOpCompare::op::gt
610     Записывает в OpCStr значение " > "
610     Выходит из ближайшего цикла или switch — break;
611   Ветка Vst::BinaryOpCompare::op::gteq
611     Записывает в OpCStr значение " >= "
611     Выходит из ближайшего цикла или switch — break;
612   Ветка Vst::BinaryOpCompare::op::eq
612     Записывает в OpCStr значение " = "
612     Выходит из ближайшего цикла или switch — break;
613   Ветка Vst::BinaryOpCompare::op::noteq
613     Записывает в OpCStr значение " <> "
613     Выходит из ближайшего цикла или switch — break;
614   Ветка default
614     Вызывает ULANG_ENSUREF(false, "Unknown compare operator!")
614     Выходит из ближайшего цикла или switch — break;
617 Вызывает VisitBinaryOp(node.GetOperandLeft(), OpCStr, node.GetOperandRight())
```

<a id="sym-1593222"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 620 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::BinaryOpLogicalOr & node)
```

AST · строки 620–657

```
622 Объявляет — const auto& children = node.GetChildren();
623 Объявляет — const auto num_children = children.Num();
625 Если (num_children > 1)
634   Вызывает PrintElement(children[0])
637   Цикл — for (int32_t i = 1; i < num_children; ++i)
639     Вызывает os.Append(" or ")
644     Вызывает PrintElement(children[i])
648 Иначе
648   Если (num_children == 1)
650     Вызывает ULANG_ERRORF("LogicalOperatorOr has just one child; how did that happen?")
651     Вызывает PrintElement(children[0])
653   Иначе
655     Вызывает ULANG_ERRORF("LogicalOperatorOr has no child nodes; why does it even exist?.")
```

<a id="sym-1593223"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 659 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::BinaryOpLogicalAnd & node)
```

AST · строки 659–692

```
661 Объявляет — const auto& children = node.GetChildren();
662 Объявляет — const auto num_children = children.Num();
664 Если (num_children > 1)
669   Вызывает PrintElement(children[0])
672   Цикл — for (int32_t i = 1; i < num_children; ++i)
674     Вызывает os.Append(" and ")
679     Вызывает PrintElement(children[i])
683 Иначе
683   Если (num_children == 1)
685     Вызывает ULANG_ERRORF("LogicalOperatorAnd has just one child; how did that happen?")
686     Вызывает PrintElement(children[0])
688   Иначе
690     Вызывает ULANG_ERRORF("LogicalOperatorAnd has no child nodes; why does it even exist?.")
```

<a id="sym-1593224"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 694 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::BinaryOp & node)
```

AST · строки 694–770

```
696 Объявляет — const auto& children = node.GetChildren();
697 Объявляет — const auto num_children = children.Num();
699 Если (num_children > 1)
701   Объявляет — Vst::NodeType NodeType = node.GetElementType();
702   Объявляет — const int32_t Op_Precedence = GetOperatorPrecedence(NodeType);
703   Объявляет — const bool bFirstEltNeedsParen = children[0]->GetPrecedence() <= Op_Precedence;
705   Объявляет — const bool bHasPrefix = children[0]->GetElementType() == Vst::NodeType::Operator;
706   Если (bHasPrefix)
708     Вызывает os.Append(children[0]->As<Vst::Operator>().GetSourceText())
710   Иначе
712     Если (bFirstEltNeedsParen)
712       Вызывает os.Append('(')
713     Вызывает PrintElement(children[0])
714     Если (bFirstEltNeedsParen)
714       Вызывает os.Append(')')
717   Цикл — for (int32_t i = 1; i < num_children; ++i)
719     Объявляет — auto& Operator = children[i];
720     Если (Operator->GetElementType() == Vst::NodeType::Operator)
722       Вызывает os.Append(' ')
723       Вызывает os.Append(Operator->As<Vst::Operator>().GetSourceText())
724       Вызывает os.Append(' ')
726     Иначе
728       Вызывает PrintElement(Operator)
732     Обновляет i операцией += с 1
734     Если (node.IsA<Vst::BinaryOpMulDivInfix>())
736       Вызывает ULANG_ENSUREF(node.IsA<Vst::BinaryOpAddSub>() || i < num_children, "Malformed binary mul/div node -- missing trailing operand.")
739     Если (i < num_children)
741       Объявляет — const bool bNeedParensDueToChildAfterOperator = children[i]->GetPrecedence() <= Op_Precedence;
743       Если (bNeedParensDueToChildAfterOperator)
743         Вызывает os.Append('(')
745       Объявляет — auto& TrailingNode = children[i];
746       Если (TrailingNode->GetElementType() == Vst::NodeType::Operator)
748         Вызывает os.Append(' ')
749         Вызывает os.Append(TrailingNode->As<Vst::Operator>().GetSourceText())
750         Вызывает os.Append(' ')
752       Иначе
754         Вызывает PrintElement(TrailingNode)
757       Если (bNeedParensDueToChildAfterOperator)
757         Вызывает os.Append(')')
761 Иначе
761   Если (num_children == 1)
763     Вызывает ULANG_ERRORF("BinaryOp has just one child; how did that happen?")
764     Вызывает PrintElement(children[0])
766   Иначе
768     Вызывает ULANG_ERRORF("BinaryOp has no child nodes; why does it even exist?.")
```

<a id="sym-1593225"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 772 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::BinaryOpRange & node)
```

AST · строки 772–794

```
774 Объявляет — const auto& children = node.GetChildren();
775 Если (children.Num() == 2)
777   Объявляет — const int32_t Range_Precedence = GetOperatorPrecedence(Vst::NodeType::BinaryOpRange);
778   Объявляет — const bool bFirstEltNeedsParen = children[0]->GetPrecedence() <= Range_Precedence;
779   Если (bFirstEltNeedsParen)
779     Вызывает os.Append('(')
780   Вызывает PrintElement(children[0])
781   Если (bFirstEltNeedsParen)
781     Вызывает os.Append(')')
783   Вызывает os.Append("..")
785   Объявляет — const bool bSecondEltNeedsParen = children[1]->GetPrecedence() <= Range_Precedence;
786   Если (bSecondEltNeedsParen)
786     Вызывает os.Append('(')
787   Вызывает PrintElement(children[1])
788   Если (bSecondEltNeedsParen)
788     Вызывает os.Append(')')
790 Иначе
792   Вызывает ULANG_ERRORF("BinaryOpRange must have exactly two children.")
```

<a id="sym-1593226"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 796 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::BinaryOpArrow & node)
```

AST · строки 796–818

```
798 Объявляет — const auto& children = node.GetChildren();
799 Если (children.Num() == 2)
801   Объявляет — const int32_t ArrowPrecedence = GetOperatorPrecedence(Vst::NodeType::BinaryOpArrow);
802   Объявляет — const bool bFirstEltNeedsParen = children[0]->GetPrecedence() <= ArrowPrecedence;
803   Если (bFirstEltNeedsParen)
803     Вызывает os.Append('(')
804   Вызывает PrintElement(children[0])
805   Если (bFirstEltNeedsParen)
805     Вызывает os.Append(')')
807   Вызывает os.Append("->")
809   Объявляет — const bool bSecondEltNeedsParen = children[1]->GetPrecedence() <= ArrowPrecedence;
810   Если (bSecondEltNeedsParen)
810     Вызывает os.Append('(')
811   Вызывает PrintElement(children[1])
812   Если (bSecondEltNeedsParen)
812     Вызывает os.Append(')')
814 Иначе
816   Вызывает ULANG_ERRORF("BinaryOpArrow must have exactly two children.")
```

<a id="sym-1593227"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 820 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Where & Node)
```

AST · строки 820–842

```
822 Если (Node.GetChildCount() < 1)
824   Вызывает ULANG_ERRORF("Where must have at least one child.")
826 Вызывает PrintElement(Node.GetLhs())
827 Вызывает os.Append(" where")
828 Объявляет — Vst::Where::RhsView Rhs = Node.GetRhs();
829 Если (Rhs.IsEmpty())
831   Завершает вызов без значения
833 Вызывает os.Append(' ')
834 Объявляет — auto I = Rhs.begin();
835 Вызывает PrintElement(*I)
836 Операция — ++I
837 Цикл — for (auto Last = Rhs.end(); I != Last; ++I)
839   Вызывает os.Append(", ")
840   Вызывает PrintElement(*I)
```

<a id="sym-1593228"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 844 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Mutation & Node)
```

AST · строки 844–875

```
846 Если (Node.GetChildCount() != 1)
848   Вызывает ULANG_ERRORF("Var must have one child.")
850 Выбор ветви — switch (Node._Keyword)
852   Ветка Vst::Mutation::EKeyword::Var
853     Вызывает os.Append("var")
854     Вызывает PrintAuxAfter(Node.GetAux())
855     Вызывает os.Append(' ')
856     Если (Node._bLive)
858       Вызывает os.Append("live ")
860     Выходит из ближайшего цикла или switch — break;
861   Ветка Vst::Mutation::EKeyword::Set
862     Вызывает os.Append("set ")
863     Если (Node._bLive)
865       Вызывает os.Append("live ")
867     Выходит из ближайшего цикла или switch — break;
868   Ветка Vst::Mutation::EKeyword::Live
869     Вызывает os.Append("live ")
870     Выходит из ближайшего цикла или switch — break;
871   Ветка default
872     Вызывает ULANG_UNREACHABLE()
874 Вызывает PrintElement(Node.Child())
```

<a id="sym-1593229"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 877 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::TypeSpec & node)
```

AST · строки 877–916

```
879 Если (node.GetChildCount() == 2)
881   Объявляет — const auto& Lhs = node.GetLhs();
882   Объявляет — const auto& Rhs = node.GetRhs();
883   Объявляет — const bool LhsNeedsParens = Lhs->GetPrecedence() <= GetOperatorPrecedence(Vst::NodeType::TypeSpec);
884   Объявляет — const bool RhsNeedsParens = Rhs->GetPrecedence() <= GetOperatorPrecedence(Vst::NodeType::TypeSpec);
886   Если (LhsNeedsParens)
886     Вызывает os.Append('(')
887   Вызывает PrintElement(Lhs)
888   Если (LhsNeedsParens)
888     Вызывает os.Append(')')
889   Вызывает os.Append(':')
891   Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : node._TypeSpecComments)
893     Вызывает Vst::Node::VisitWith(CommentNode, *this)
896   Если (RhsNeedsParens)
896     Вызывает os.Append('(')
897   Вызывает PrintElement(Rhs)
898   Если (RhsNeedsParens)
898     Вызывает os.Append(')')
900 Иначе
900   Если (node.GetChildCount() == 1)
902     Вызывает os.Append(':')
904     Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : node._TypeSpecComments)
906       Вызывает Vst::Node::VisitWith(CommentNode, *this)
909     Объявляет — const auto& Type = node.GetChildren()[0];
910     Вызывает PrintElement(Type)
912   Иначе
914     Вызывает ULANG_ERRORF("TypeSpec must have either one or two children.")
```

<a id="sym-1593230"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 920 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::FlowIf & node)
```

AST · строки 920–1176

```
926 Операция — struct CheckChildrenForNewLine { static bool Do(const Vst::NodeArray& NodeArray) { for (auto& curNode : NodeArray) { if (curNode->HasNewLinesAfter()) { return true; } if (Do(curNode->AccessChildren())) { return true; } } return false; } }
946 Операция — using EOp = Vst::FlowIf::ClauseTag;
948 Объявляет — const Vst::NodeArray& NodeChildren = node.GetChildren();
949 Объявляет — const int32_t NumChildren = node.GetChildCount();
951 Объявляет — bool bIsVerticalForm = CheckChildrenForNewLine::Do(NodeChildren);
952 Объявляет — EVariant Variant = EVariant::Colon;
954 Цикл — for (int32_t idx = 0; idx < NumChildren; idx += 1)
956   Объявляет — const auto& IfClause = NodeChildren[idx]->As<Vst::Clause>();
957   Объявляет — const bool bIsFirstEntry = (idx == 0);
958   Объявляет — bool bDoIndent = false;
960   Если (IfClause.GetTag<EOp>() == EOp::if_identifier)
962     Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : IfClause.GetPrefixComments())
964       Вызывает Vst::Node::VisitWith(CommentNode, *this)
967     Если (bNewlinePending)
969       Записывает в bNewlinePending значение false
970       Вызывает os.Append('\n')
971       Вызывает do_indent()
974     Если (!bIsFirstEntry)
976       Если (os.LastByte() == '\n')
978         Вызывает do_indent()
980       Иначе
980         Если (!bIsVerticalForm)
982           Вызывает os.Append(' ')
984       Вызывает os.Append("else ")
987     Вызывает os.Append("if")
989     Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : IfClause.GetPostfixComments())
991       Вызывает Vst::Node::VisitWith(CommentNode, *this)
993     Переходит к следующей итерации — continue;
996   Объявляет — const char* Keyword = "";
997   Если (IfClause.GetTag<EOp>() == EOp::then_body)
997     Записывает в Keyword значение "then"
998   Если (IfClause.GetTag<EOp>() == EOp::else_body)
998     Записывает в Keyword значение "else"
1000   Объявляет — bool bWasParenthesis = Variant == EVariant::Parenthesis;
1001   Выбор ветви — switch (IfClause.GetPunctuation())
1003     Ветка Vst::Clause::EPunctuation::Unknown
1004       Записывает в Variant значение IfClause.GetTag<EOp>() == EOp::condition ? EVariant::Parenthesis : EVariant::Keyword
1005       Если (Variant == EVariant::Parenthesis)
1007         Записывает в bIsVerticalForm значение false
1009       Выходит из ближайшего цикла или switch — break;
1010     Ветка Vst::Clause::EPunctuation::Braces
1011       Записывает в Variant значение EVariant::Braces
1012       Выходит из ближайшего цикла или switch — break;
1013     Ветка Vst::Clause::EPunctuation::Colon
1014       Записывает в Variant значение EVariant::Colon
1015       Выходит из ближайшего цикла или switch — break;
1016     Ветка Vst::Clause::EPunctuation::Indentation
1017       Вызывает printf("Ignore unexpected Indentation when printing FlowIf\n")
1018       Выходит из ближайшего цикла или switch — break;
1022   Объявляет — bool bIfBraces = bWasParenthesis && IfClause.GetTag<EOp>() == EOp::then_body && Variant == EVariant::Colon;
1024   Если (!bIfBraces && bNewlinePending)
1026     Записывает в bNewlinePending значение false
1027     Вызывает os.Append('\n')
1028     Вызывает do_indent()
1030   Выбор ветви — switch (Variant)
1032     Ветка EVariant::Colon
1033       Если (!bIfBraces)
1033         Вызывает os.Append(Keyword)
1034       Вызывает os.Append(":")
1035       Записывает в bNewlinePending значение true
1036       Записывает в bIsVerticalForm значение true
1037       Записывает в bDoIndent значение true
1038       Выходит из ближайшего цикла или switch — break;
1039     Ветка EVariant::Braces
1040       Если (bIsVerticalForm)
1042         Если (!bIfBraces)
1042           Вызывает os.Append(Keyword)
1043         Вызывает os.Append('\n')
1044         Вызывает do_indent()
1045         Вызывает os.Append("{")
1046         Записывает в bNewlinePending значение true
1047         Записывает в bDoIndent значение true
1049       Иначе
1051         Вызывает os.Append(' ')
1052         Вызывает os.Append(Keyword)
1053         Вызывает os.Append(' ')
1055       Выходит из ближайшего цикла или switch — break;
1056     Ветка EVariant::Parenthesis
1057       Вызывает os.Append(" (")
1058       Если (bIsVerticalForm)
1060         Записывает в bNewlinePending значение true
1061         Записывает в bDoIndent значение true
1063       Выходит из ближайшего цикла или switch — break;
1064     Ветка EVariant::Keyword
1065       Если (os.LastByte() == '\n')
1067         Вызывает do_indent()
1069       Иначе
1071         Вызывает os.Append(" ")
1073       Вызывает os.Append(Keyword)
1074       Вызывает os.Append(" ")
1075       Записывает в bIsVerticalForm значение false
1076       Выходит из ближайшего цикла или switch — break;
1079   Перебор — for (const Vst::TNodeRef<Vst::Node>& CurComment : IfClause.GetPrefixComments())
1081     Вызывает Vst::Node::VisitWith(CurComment, *this)
1085   Если (Variant == EVariant::Braces && !bIsVerticalForm)
1087     Вызывает os.Append('{')
1090   Объявляет — const int32_t ConditionalChildCount = IfClause.GetChildCount();
1091   Объявляет — bool bWasIndented = false;
1092   Если (bDoIndent)
1095     Операция — ++indent_amount
1096     Записывает в bWasIndented значение true
1098   Объявляет — char Separator = IfClause.GetForm() == Vst::Clause::EForm::NoSemicolonOrNewline ? ',' : ';';
1099   Цикл — for (int32_t ConditionalIdx = 0; ConditionalIdx < ConditionalChildCount; ConditionalIdx += 1)
1101     Если (!bIsVerticalForm)
1103       Записывает в bNewlinePending значение false
1106     Вызывает PrintElement(IfClause.GetChildren()[ConditionalIdx])
1108     Если (ConditionalIdx != ConditionalChildCount - 1)
1110       Если (bIsVerticalForm)
1112         Если (os.LastByte() != '\n')
1113           Вызывает os.Append(Separator)
1114           Вызывает os.Append(' ')
1117       Иначе
1119         Вызывает os.Append(Separator)
1120         Вызывает os.Append(' ')
1125   Если (bWasIndented)
1125     Операция — --indent_amount
1127   Выбор ветви — switch (Variant)
1129     Ветка EVariant::Colon
1130       Записывает в bNewlinePending значение os.LastByte() != '\n'
1131       Если (!bNewlinePending && idx != NumChildren - 1)
1131         Вызывает do_indent()
1132       Выходит из ближайшего цикла или switch — break;
1133     Ветка EVariant::Braces
1134       Если (bIsVerticalForm)
1136         Если (os.LastByte() != '\n')
1136           Вызывает os.Append('\n')
1137         Вызывает do_indent()
1138         Вызывает os.Append("}")
1139         Записывает в bNewlinePending значение true
1141       Иначе
1143         Если (os.LastByte() == '\n')
1145           Вызывает do_indent()
1147         Вызывает os.Append("}")
1149       Выходит из ближайшего цикла или switch — break;
1150     Ветка EVariant::Parenthesis
1151       Если (bIsVerticalForm)
1153         Если (os.LastByte() != '\n')
1153           Вызывает os.Append('\n')
1154         Вызывает do_indent()
1155         Вызывает os.Append(")")
1156         Записывает в bNewlinePending значение true
1158       Иначе
1160         Если (os.LastByte() == '\n')
1162           Вызывает do_indent()
1164         Вызывает os.Append(")")
1166       Выходит из ближайшего цикла или switch — break;
1167     Ветка EVariant::Keyword
1168       Выходит из ближайшего цикла или switch — break;
1171   Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : IfClause.GetPostfixComments())
1173     Вызывает Vst::Node::VisitWith(CommentNode, *this)
```

<a id="sym-1593231"></a>

## Verse::PrettyPrintVisitor::visit::CheckChildrenForNewLine::Do

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 928 · function

```
bool Verse::PrettyPrintVisitor::visit::CheckChildrenForNewLine::Do(const Vst::NodeArray & NodeArray)
```

AST · строки 928–943

```
930 Перебор — for (auto& curNode : NodeArray)
932   Если (curNode->HasNewLinesAfter())
934     Возвращает true
937   Если (Do(curNode->AccessChildren()))
939     Возвращает true
942 Возвращает false
```

<a id="sym-1593232"></a>

## Verse::PrettyPrintVisitor::VisitPrePostCall

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1178 · function

```
void Verse::PrettyPrintVisitor::VisitPrePostCall(const Vst::PrePostCall & node,int32_t First,int32_t Last)
```

AST · строки 1178–1232

```
1180 Цикл — for (int i = First; i <= Last; i += 1)
1182   Объявляет — const auto& child = node.GetChildren()[i];
1183   Операция — using Op = Verse::Vst::PrePostCall::Op;
1184   Объявляет — auto thisOp = child->GetTag<Op>();
1185   Объявляет — bool bPrintPostComments = true;
1186   Если (thisOp == Op::Expression)
1188     Вызывает PrintElement(child)
1189     Записывает в bPrintPostComments значение false
1191   Иначе
1191     Если (thisOp == Op::DotIdentifier)
1193       Если (i > First)
1195         Вызывает os.Append('.')
1197       Вызывает PrintElement(child)
1198       Записывает в bPrintPostComments значение false
1200     Иначе
1200       Если (thisOp == Op::FailCall || thisOp == Op::SureCall)
1202         Вызывает os.Append(thisOp == Op::SureCall ? "(" : "[")
1203         Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : child->GetPrefixComments())
1205           Вызывает Vst::Node::VisitWith(CommentNode, *this)
1207         Вызывает VisitClause(child.As<Vst::Clause>(), ", ")
1208         Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : child->GetPostfixComments())
1210           Вызывает Vst::Node::VisitWith(CommentNode, *this)
1212         Вызывает os.Append(thisOp == Op::SureCall ? ")" : "]")
1213         Записывает в bPrintPostComments значение false
1215       Иначе
1215         Если (thisOp == Op::Pointer)
1217           Вызывает os.Append('^')
1219         Иначе
1219           Если (thisOp == Op::Option)
1221             Вызывает os.Append('?')
1224   Если (bPrintPostComments)
1226     Перебор — for (const Vst::TNodeRef<Vst::Node>& PostCommentNode : child->GetPostfixComments())
1228       Вызывает Vst::Node::VisitWith(PostCommentNode, *this)
```

<a id="sym-1593233"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1234 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::PrePostCall & node)
```

AST · строки 1234–1238

```
1236 Объявляет — const int32_t NumChildren = node.GetChildCount();
1237 Вызывает VisitPrePostCall(node, 0, NumChildren - 1)
```

<a id="sym-1593234"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1240 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Identifier & node)
```

AST · строки 1240–1274

```
1242 Если (node.GetChildCount())
1244   Перебор — for (const Vst::TNodeRef<Vst::Node>& CurComment : node._QualifierPreComments)
1246     Вызывает Vst::Node::VisitWith(CurComment, *this)
1248   Если (bNewlinePending)
1250     Вызывает os.Append('\n')
1251     Вызывает do_indent()
1252     Записывает в bNewlinePending значение false
1254   Вызывает os.Append('(')
1255   Вызывает PrintCommaSeparatedChildren(node)
1256   Вызывает os.Append(":)")
1258   Перебор — for (const Vst::TNodeRef<Vst::Node>& CurComment : node.GetPrefixComments())
1260     Вызывает Vst::Node::VisitWith(CurComment, *this)
1262   Перебор — for (const Vst::TNodeRef<Vst::Node>& PostCommentNode : node._QualifierPostComments)
1264     Вызывает Vst::Node::VisitWith(PostCommentNode, *this)
1267 Если (bNewlinePending)
1269   Вызывает os.Append('\n')
1270   Записывает в bNewlinePending значение false
1271   Вызывает do_indent()
1273 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593235"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1276 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Operator & node)
```

AST · строки 1276–1279

```
1278 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593236"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1281 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::IntLiteral & node)
```

AST · строки 1281–1284

```
1283 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593237"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1286 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::FloatLiteral & node)
```

AST · строки 1286–1289

```
1288 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593238"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1291 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::CharLiteral & node)
```

AST · строки 1291–1294

```
1293 Вызывает os.Append(node.ToString())
```

<a id="sym-1593239"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1296 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::StringLiteral & node)
```

AST · строки 1296–1301

```
1298 Вызывает os.Append("\"")
1299 Вызывает os.Append(uLang::VerseStringEscaping::EscapeString(node.GetStringValue()))
1300 Вызывает os.Append("\"")
```

<a id="sym-1593240"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1303 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::PathLiteral & node)
```

AST · строки 1303–1306

```
1305 Вызывает os.Append(node.GetStringValue())
```

<a id="sym-1593241"></a>

## Verse::PrettyPrintVisitor::PrintClause

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1313 · function

```
void Verse::PrettyPrintVisitor::PrintClause(const Vst::Clause & Clause,bool bHideEmptyBraces=false)
```

AST · строки 1313–1357

```
1315 Если (Clause.GetChildCount() == 0 || Clause.GetForm() == Vst::Clause::EForm::NoSemicolonOrNewline)
1318   Объявляет — const bool bNeedsBraces = bHideEmptyBraces ? Clause.GetChildCount() > 1 : Clause.GetChildCount() != 1;
1321   Если (bNeedsBraces)
1323     Вызывает os.Append('{')
1325   Вызывает PrintCommaSeparatedChildren(Clause)
1326   Если (bNeedsBraces)
1328     Вызывает os.Append('}')
1331 Иначе
1333   Объявляет — const bool bVerticalForm = bNewlinePending || Clause.GetPunctuation() == Vst::Clause::EPunctuation::Indentation;
1334   Если (!bVerticalForm)
1336     Вызывает os.Append('{')
1339   Объявляет — const int32_t NumChildren = Clause.GetChildCount();
1340   Цикл — for (int32_t ChildIndex = 0; ChildIndex < NumChildren; ChildIndex += 1)
1342     Объявляет — const Vst::TNodeRef<Vst::Node>& Child = Clause.GetChildren()[ChildIndex];
1343     Вызывает PrintElement(Child)
1345     Если (!bNewlinePending && ChildIndex + 1 < NumChildren && !HasTrailingNewLine(os))
1347       Вызывает os.Append(';')
1351   Операция — --indent_amount
1352   Если (!bVerticalForm)
1354     Вызывает os.Append('}')
```

<a id="sym-1593242"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1359 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Interpolant & node)
```

Передаёт управление ULANG_ERRORF с аргументами "Unexpected Interpolant node". Сам вызов записан как отдельная инструкция.

AST · строки 1359–1362

```
1361 Вызывает ULANG_ERRORF("Unexpected Interpolant node")
```

<a id="sym-1593243"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1364 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::InterpolatedString & node)
```

AST · строки 1364–1385

```
1366 Вызывает os.Append("\"")
1367 Перебор — for (const Vst::TNodeRef<Vst::Node>& Child : node.GetChildren())
1369   Если (const Vst::StringLiteral* StringLiteral = Child->AsNullable<Vst::StringLiteral>())
1371     Вызывает os.Append(uLang::VerseStringEscaping::EscapeString(StringLiteral->GetStringValue()))
1373   Иначе
1373     Если (const Vst::Interpolant* Interpolant = Child->AsNullable<Vst::Interpolant>())
1375       Вызывает os.Append("{")
1376       Вызывает PrintClause(Interpolant->GetChildren()[0]->As<Vst::Clause>(), /*bHideEmptyBraces*/true)
1377       Вызывает os.Append("}")
1379     Иначе
1381       Вызывает ULANG_ERRORF("Unexpected InterpolatedString VST node child %s", GetNodeTypeName(Child->GetElementType()))
1384 Вызывает os.Append("\"")
```

<a id="sym-1593244"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1387 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Lambda & node)
```

AST · строки 1387–1412

```
1389 Объявляет — const int32_t NumChildren = node.GetChildCount();
1390 Если (ULANG_ENSUREF(NumChildren >= 2, "Lambda must have at least 2 children"))
1392   Вызывает PrintElement(node.GetDomain())
1395   Если (node.GetChildCount() > 1 && node.GetChildren()[1]->IsA<Vst::Clause>())
1397     Объявляет — const Vst::Clause& TheClause = node.GetChildren()[1]->As<Vst::Clause>();
1398     Если (TheClause.GetChildCount() > 0 && TheClause.GetChildren()[0]->HasNewLinesBefore())
1400       Записывает в bNewlinePending значение true
1403   Вызывает os.Append(bNewlinePending ? " =>" : " => ")
1404   Объявляет — int32_t SavedIndentAmount = indent_amount;
1405   Если (bNewlinePending)
1407     Операция — ++indent_amount
1409   Вызывает PrintClause(*node.GetRange())
1410   Записывает в indent_amount значение SavedIndentAmount
```

<a id="sym-1593245"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1414 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Control & node)
```

AST · строки 1414–1453

```
1416 Объявляет — bool bPrintReturnExpression = false;
1418 Выбор ветви — switch (node._Keyword)
1420   Ветка Vst::Control::EKeyword::Return
1421     Вызывает os.Append("return")
1422     Записывает в bPrintReturnExpression значение true
1423     Выходит из ближайшего цикла или switch — break;
1424   Ветка Vst::Control::EKeyword::Break
1425     Вызывает os.Append("break")
1426     Выходит из ближайшего цикла или switch — break;
1427   Ветка Vst::Control::EKeyword::Yield
1428     Вызывает os.Append("yield")
1429     Выходит из ближайшего цикла или switch — break;
1430   Ветка Vst::Control::EKeyword::Continue
1431     Вызывает os.Append("continue")
1432     Выходит из ближайшего цикла или switch — break;
1433   Ветка default
1434     Вызывает ULANG_UNREACHABLE()
1437 Если (node.GetChildCount() == 0)
1439   Записывает в bNewlinePending значение true
1440   Завершает вызов без значения
1443 Если (bPrintReturnExpression)
1445   Объявляет — const Vst::TNodeRef<Vst::Node>& ReturnExpr = node.GetReturnExpression();
1446   Если (ReturnExpr.IsValid())
1449     Вызывает os.Append(' ')
1451   Вызывает PrintElement(ReturnExpr)
```

<a id="sym-1593246"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1455 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Macro & node)
```

AST · строки 1455–1653

```
1457 Объявляет — const Vst::TNodeRef<Vst::Node>& Name = node.GetName();
1465 Если (Vst::Identifier* Identifier = Name->AsNullable<Vst::Identifier>(); Identifier && Identifier->GetStringValue() == "assert keep")
1467   Если (Vst::Clause* Clause = node.GetChildren()[1]->AsNullable<Vst::Clause>())
1469     Если (Vst::StringLiteral* String = Clause->GetChildren()[0]->AsNullable<Vst::StringLiteral>())
1471       Вызывает os.Append(String->GetStringValue())
1472       Завершает вызов без значения
1477 Вызывает PrintElement(node.GetName())
1479 Вызывает ULANG_ENSUREF(node.GetChildCount() > 1, "Malformed macro")
1481 Объявляет — const Vst::TNodeRef<Vst::Identifier>& LeftChild = node.GetChildren()[0].As<Vst::Identifier>();
1482 Объявляет — Vst::TNodePtr<Vst::Clause> SecondChild;
1483 Если (node.GetChildCount() > 1)
1485   Записывает в SecondChild значение node.GetChildren()[1].As<Vst::Clause>()
1487 Объявляет — bool bIsVerticalForm = false;
1488 Объявляет — bool bUseRoundBrackets = false;
1489 Цикл — for (int ChildIndex = 1; ChildIndex < node.GetChildCount(); ++ChildIndex)
1491   Объявляет — const Vst::TNodeRef<Vst::Clause>& Child = node.GetChildren()[ChildIndex].As<Vst::Clause>();
1493   Объявляет — Vst::Clause::EForm Form = Child->GetForm();
1494   Объявляет — bool bSeparatorIsComma = Form == Vst::Clause::EForm::NoSemicolonOrNewline;
1496   Объявляет — vsyntax::res_t Keyword = Child->GetTag<vsyntax::res_t>();
1498   Объявляет — Vst::Clause::EPunctuation Punctation = Child->GetPunctuation();
1499   Выбор ветви — switch (Punctation)
1501     Ветка Vst::Clause::EPunctuation::Unknown
1503       Если ((SecondChild && SecondChild->HasNewLinesAfter() && SecondChild->GetChildCount() > 0 && // If the clause has no children, there's no point giving it a vertical form. ChildIndex == node.GetChildCount() - 1) || LeftChild->HasNewLinesAfter() || // If there is a newline after, it has to be a vertical form. Child->HasNewLinesAfter())
1508         Записывает в bIsVerticalForm значение true
1510       Иначе
1512         Записывает в bIsVerticalForm значение false
1515       Записывает в bUseRoundBrackets значение Keyword == vsyntax::res_of && ChildIndex == 1
1516       Выходит из ближайшего цикла или switch — break;
1518     Ветка Vst::Clause::EPunctuation::Braces
1519       Записывает в bIsVerticalForm значение false
1520       Записывает в bUseRoundBrackets значение false
1521       Выходит из ближайшего цикла или switch — break;
1522     Ветка Vst::Clause::EPunctuation::Colon
1523       Записывает в bIsVerticalForm значение true
1524       Записывает в bUseRoundBrackets значение false
1525       Выходит из ближайшего цикла или switch — break;
1526     Ветка Vst::Clause::EPunctuation::Indentation
1527       Записывает в bIsVerticalForm значение true
1528       Записывает в bUseRoundBrackets значение false
1529       Выходит из ближайшего цикла или switch — break;
1532   Если (bUseRoundBrackets)
1534     Вызывает os.Append("(")
1536   Иначе
1538     Если (Keyword != vsyntax::res_t::res_none)
1540       Если (os.LastByte() == '\n')
1542         Вызывает do_indent()
1544       Вызывает os.Append(vsyntax::scan_reserved_t()[Keyword])
1547     Если (bIsVerticalForm)
1549       Вызывает os.Append(':')
1550       Записывает в bNewlinePending значение true
1552     Иначе
1554       Вызывает os.Append(" ")
1557     Если (!bIsVerticalForm && Keyword != '\0')
1558       Вызывает os.Append(" ")
1560     Если (!bIsVerticalForm)
1561       Вызывает os.Append("{")
1564   Если (bIsVerticalForm)
1566     Операция — ++indent_amount
1569   Объявляет — const int32_t NumDescendants = Child->GetChildCount();
1570   Цикл — for (int DescendantIndex = 0; DescendantIndex < NumDescendants; ++DescendantIndex)
1572     Объявляет — const Vst::TNodeRef<Vst::Node> CurChild = Child->GetChildren()[DescendantIndex];
1573     Вызывает PrintElement(CurChild)
1576     Объявляет — bool bIndentationMaybeNeeded = false;
1577     Если (bNewlinePending && CurChild->HasNewLinesAfter())
1579       Цикл — for (int32_t Index = 0; Index < CurChild->NumNewLinesAfter(); ++Index)
1581         Вызывает os.Append('\n')
1583       Записывает в bIndentationMaybeNeeded значение true
1584       Записывает в bNewlinePending значение false
1586     Если (DescendantIndex + 1 < NumDescendants)
1590       Если (bIndentationMaybeNeeded)
1592         Вызывает do_indent()
1593         Записывает в bIndentationMaybeNeeded значение false
1595       Вызывает VERSE_SUPPRESS_UNUSED(PrettyFlags)
1598       Если (!CurChild->IsA<Vst::Comment>())
1600         Если (bSeparatorIsComma && (!bIsVerticalForm || bUseRoundBrackets))
1602           Вызывает os.Append(", ")
1604         Иначе
1607           Если (!bNewlinePending && !CurChild->HasNewLinesAfter() && !HasTrailingNewLine(this->os))
1609             Вызывает os.Append("; ")
1615   Если (bUseRoundBrackets)
1617     Вызывает os.Append(')')
1619     Если (bIsVerticalForm)
1621       Операция — --indent_amount
1624   Иначе
1626     Если (bIsVerticalForm)
1628       Операция — --indent_amount
1630     Иначе
1632       Если (os.LastByte() == '\n')
1634         Вызывает do_indent()
1636       Вызывает os.Append('}')
1640   Перебор — for (const Vst::TNodeRef<Vst::Node>& PostCommentNode : Child->GetPostfixComments())
1642     Вызывает Vst::Node::VisitWith(PostCommentNode, *this)
1648   Если (Child->HasNewLinesAfter())
1650     Вызывает PrintNodeNewLinesAfter(Child)
```

<a id="sym-1593247"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1656 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Clause & node)
```

Передаёт управление ULANG_ENSUREF с аргументами false, "A clause means nothing without the context of its parent, the parent is responsible for serializing it". Сам вызов записан как отдельная инструкция.

AST · строки 1656–1659

```
1658 Вызывает ULANG_ENSUREF(false, "A clause means nothing without the context of its parent, the parent is responsible for serializing it")
```

<a id="sym-1593248"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1661 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Parens & node)
```

AST · строки 1661–1693

```
1663 Вызывает os.Append('(')
1664 Объявляет — int32_t ChildCount = node.GetChildCount();
1666 Если (ChildCount)
1668   Вызывает PrintElement(node.GetChildren()[0])
1670   Цикл — for (int32_t i = 1; i < ChildCount; ++i)
1672     Если (node.GetForm() == Vst::Clause::EForm::NoSemicolonOrNewline)
1674       Вызывает os.Append(',')
1675       Если (!node.GetChildren()[i]->HasNewLinesBefore())
1677         Вызывает os.Append(' ')
1680     Иначе
1680       Если (!node.GetChildren()[i-1]->HasNewLinesAfter() && !node.GetChildren()[i]->HasNewLinesBefore())
1682         Вызывает os.Append("; ")
1685     Вызывает PrintElement(node.GetChildren()[i])
1688 Если (os.LastByte() == '\n')
1690   Вызывает do_indent()
1692 Вызывает os.Append(')')
```

<a id="sym-1593249"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1695 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Commas & node)
```

AST · строки 1695–1708

```
1697 Объявляет — int32_t ChildCount = node.GetChildCount();
1698 Если (ChildCount)
1700   Вызывает PrintElement(node.GetChildren()[0])
1702   Цикл — for (int32_t i = 1; i < ChildCount; ++i)
1704     Вызывает os.Append(", ")
1705     Вызывает PrintElement(node.GetChildren()[i])
```

<a id="sym-1593250"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1710 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Placeholder & Placeholder)
```

AST · строки 1710–1721

```
1713 Если (this->bNewlinePending)
1715   Вызывает os.Append("\n")
1716   Записывает в this->bNewlinePending значение false
1718 Вызывает os.Append("stub{")
1719 Вызывает os.Append(Placeholder.GetSourceText())
1720 Вызывает os.Append("}")
```

<a id="sym-1593251"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1723 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::ParseError & Error)
```

AST · строки 1723–1726

```
1725 Вызывает os.AppendFormat("Error (%d:%d) : %s", Error.Whence().BeginRow(), Error.Whence().BeginColumn(), Error.GetError())
```

<a id="sym-1593252"></a>

## Verse::PrettyPrintVisitor::visit

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1728 · function

```
void Verse::PrettyPrintVisitor::visit(const Vst::Escape & Escape)
```

AST · строки 1728–1735

```
1730 Вызывает os.Append('&')
1731 Если (Escape.GetChildCount() == 1)
1733   Вызывает PrintElement(Escape.GetChildren()[0])
```

<a id="sym-1593253"></a>

## Verse::PrettyPrintVisitor::do_indent

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1740 · function

```
void Verse::PrettyPrintVisitor::do_indent()
```

AST · строки 1740–1746

```
1742 Цикл — for (int i = 0; i < indent_amount; ++i)
1744   Вызывает os.Append(IndentationString)
```

<a id="sym-1593254"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1756 · function

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::Node> & VstNode,uLang::CUTF8StringBuilder & Source)
```

AST · строки 1756–1760

```
1758 Объявляет — PrettyPrintVisitor prettyPrinter(Source);
1759 Вызывает Vst::Node::VisitWith(VstNode, prettyPrinter)
```

<a id="sym-1593255"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1762 · function

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::Node> & VstNode,const EPrettyPrintBehaviour Flags,uLang::CUTF8StringBuilder & Source)
```

AST · строки 1762–1766

```
1764 Объявляет — PrettyPrintVisitor prettyPrinter(Source, Flags);
1765 Вызывает Vst::Node::VisitWith(VstNode, prettyPrinter)
```

<a id="sym-1593256"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1768 · function

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::PrePostCall> & VstNode,uLang::CUTF8StringBuilder & Source,int32_t First,int32_t Last)
```

AST · строки 1768–1772

```
1770 Объявляет — PrettyPrintVisitor prettyPrinter(Source);
1771 Вызывает prettyPrinter.VisitPrePostCall(*VstNode.Get(), First, Last)
```

<a id="sym-1593257"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1774 · function

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::Clause> & VstClause,CUTF8StringBuilder & Source,int32_t InitialIndent,CUTF8String const & Separator)
```

AST · строки 1774–1787

```
1776 Объявляет — PrettyPrintVisitor prettyPrinter(Source, InitialIndent);
1777 Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : VstClause->GetPrefixComments())
1779   Вызывает Vst::Node::VisitWith(CommentNode, prettyPrinter)
1781 Вызывает prettyPrinter.VisitClause(VstClause, Separator)
1782 Перебор — for (const Vst::TNodeRef<Vst::Node>& CommentNode : VstClause->GetPostfixComments())
1784   Вызывает Vst::Node::VisitWith(CommentNode, prettyPrinter)
1786 Вызывает prettyPrinter.CleanUp()
```

<a id="sym-1593258"></a>

## Verse::GeneratePathToPostfixComment

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1789 · function

```
bool Verse::GeneratePathToPostfixComment(const Vst::TNodeRef<Vst::Node> & Target,const Vst::TNodeRef<Vst::Node> & Node,int32_t & CommentIndex)
```

AST · строки 1789–1801

```
1791 Цикл — for (int idx = 0; idx < Node->GetPostfixComments().Num(); idx++)
1793   Если (Node->GetPostfixComments()[idx] == Target)
1795     Записывает в CommentIndex значение idx
1796     Возвращает true
1800 Возвращает false
```

<a id="sym-1593259"></a>

## Verse::GeneratePathToPrefixComment

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1803 · function

```
bool Verse::GeneratePathToPrefixComment(const Vst::TNodeRef<Vst::Node> & Target,const Vst::TNodeRef<Vst::Node> & Node,int32_t & CommentIndex)
```

AST · строки 1803–1815

```
1805 Цикл — for (int idx = 0; idx < Node->GetPrefixComments().Num(); idx++)
1807   Если (Node->GetPrefixComments()[idx] == Target)
1809     Записывает в CommentIndex значение idx
1810     Возвращает true
1814 Возвращает false
```

<a id="sym-1593260"></a>

## Verse::GeneratePathToAuxNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1817 · function

```
bool Verse::GeneratePathToAuxNode(const Vst::TNodeRef<Vst::Node> & Target,const Vst::TNodeRef<Vst::Node> & Node,LArray<int32_t> & AuxPath)
```

AST · строки 1817–1837

```
1820 Если (Target == Node)
1822   Вызывает AuxPath.Add(-1)
1823   Возвращает true
1826 Цикл — for (int idx = 0; idx < Node->GetChildCount(); idx++)
1828   Объявляет — Vst::TNodeRef<Vst::Node> Child = Node->GetChildren()[idx];
1829   Если (Child == Target || GeneratePathToAuxNode(Target, Child, AuxPath))
1831     Вызывает AuxPath.Add(idx)
1832     Возвращает true
1836 Возвращает false
```

<a id="sym-1593261"></a>

## Verse::GeneratePathToNode_Internal

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1839 · function

```
bool Verse::GeneratePathToNode_Internal(const Vst::TNodeRef<Vst::Node> & Node,const Vst::NodeArray & Snippet,SPathToNode & PathToNode)
```

AST · строки 1839–1856

```
1841 Цикл — for (int idx = 0; idx < Snippet.Num(); idx++)
1843   Объявляет — Vst::TNodeRef<Vst::Node> Child = Snippet[idx];
1844   Если (Child == Node || GeneratePathToNode_Internal(Node, Child->GetChildren(), PathToNode) || (Child->GetAux() && GeneratePathToAuxNode(Node, Child->GetAux().AsRef(), PathToNode.AuxPath)) || GeneratePathToPrefixComment(Node, Child, PathToNode.PreCommentIndex) || GeneratePathToPostfixComment(Node, Child, PathToNode.PostCommentIndex))
1850     Вызывает PathToNode.Path.Add(idx)
1851     Возвращает true
1855 Возвращает false
```

<a id="sym-1593262"></a>

## Verse::GeneratePathToNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1858 · function

```
bool Verse::GeneratePathToNode(const Vst::TNodeRef<Vst::Node> & Node,const Vst::TNodeRef<Vst::Snippet> & VstSnippet,SPathToNode & PathToNode)
```

AST · строки 1858–1865

```
1860 Вызывает PathToNode.Path.Empty()
1861 Вызывает PathToNode.AuxPath.Empty()
1862 Записывает в PathToNode.PostCommentIndex значение -1
1863 Записывает в PathToNode.PreCommentIndex значение -1
1864 Возвращает GeneratePathToNode_Internal(Node, VstSnippet->GetChildren(), PathToNode)
```

<a id="sym-1593263"></a>

## Verse::GetNodeFromPath

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1868 · function

```
Vst::TNodePtr<Vst::Node> Verse::GetNodeFromPath(const Vst::TNodeRef<Vst::Snippet> & VstSnippet,const SPathToNode & PathData,bool bReturnParent)
```

AST · строки 1868–1913

```
1870 Если (PathData.Path.IsEmpty())
1872   Возвращает nullptr
1875 Объявляет — Vst::TNodePtr<Vst::Node> CurrNode = VstSnippet;
1876 Цикл — for (int idx = PathData.Path.Num() - 1; idx >= 0; idx--)
1878   Если (!(bReturnParent && idx == 0 && PathData.AuxPath.IsEmpty()) && CurrNode->GetChildren().IsValidIndex(PathData.Path[idx]))
1880     Записывает в CurrNode значение CurrNode->GetChildren()[PathData.Path[idx]]
1884 Если (!PathData.AuxPath.IsEmpty() && CurrNode && CurrNode->GetAux())
1886   Записывает в CurrNode значение CurrNode->GetAux()
1887   Если (PathData.AuxPath[0] == -1)
1889     Возвращает CurrNode
1892   Цикл — for (int idx = PathData.AuxPath.Num() - 1; idx >= 0; idx--)
1894     Если (!(bReturnParent && idx == 0) && CurrNode->GetChildren().IsValidIndex(PathData.AuxPath[idx]))
1896       Записывает в CurrNode значение CurrNode->GetChildren()[PathData.AuxPath[idx]]
1901 Если (CurrNode->GetPostfixComments().IsValidIndex(PathData.PostCommentIndex) && !bReturnParent)
1903   Записывает в CurrNode значение CurrNode->GetPostfixComments()[PathData.PostCommentIndex]
1906 Если (CurrNode->GetPrefixComments().IsValidIndex(PathData.PreCommentIndex) && !bReturnParent)
1908   Записывает в CurrNode значение CurrNode->GetPrefixComments()[PathData.PreCommentIndex]
1912 Возвращает CurrNode
```

<a id="sym-1593264"></a>

## Verse::Vst::Node::~Node

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1917 · function

```
Verse::Vst::Node::~Node()
```

AST · строки 1917–1929

```
1919 Вызывает ULANG_ASSERTF(_RefCount == 0, "Shared pointer being destructed still has references!")
1920 Вызывает Empty()
1922 Если (_MappedAstNode)
1924   Если (ULANG_ENSUREF(_MappedAstNode->_MappedVstNode == this, "Syntax<>Semantic mappings must be reciprocal."))
1926     Записывает в _MappedAstNode->_MappedVstNode значение nullptr
```

<a id="sym-1593265"></a>

## Verse::Vst::Node::ReplaceSelfWith

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1931 · function

```
void Verse::Vst::Node::ReplaceSelfWith(const TNodeRef<Node> & replacement)
```

AST · строки 1931–1948

```
1933 Вызывает ULANG_ASSERTF(_Parent, "Must have parent to be removed from.")
1934 Объявляет — int32_t idx = _Parent->AccessChildren().Find(GetSharedSelf());
1936 Если (idx >= 1 && ( _Parent->GetElementType() == NodeType::BinaryOpCompare || _Parent->GetElementType() == NodeType::BinaryOpAddSub || _Parent->GetElementType() == NodeType::BinaryOpMulDivInfix))
1941   Вызывает replacement->SetTag(GetTag<uint8_t>())
1943 Вызывает _Parent->AccessChildren().RemoveAt(idx)
1944 Вызывает _Parent->AppendChildAt(replacement, idx)
1945 Записывает в replacement->_Parent значение _Parent
1946 Записывает в _Parent значение nullptr
1947 Вызывает DebugOrphanCheck()
```

<a id="sym-1593266"></a>

## Verse::Vst::Node::RemoveFromParent

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 1950 · function

```
bool Verse::Vst::Node::RemoveFromParent(int32_t idx)
```

AST · строки 1950–1999

```
1952 Если (!ULANG_ENSUREF(_Parent, "Must have parent to be removed from."))
1954   Возвращает false
1957 Если (idx == uLang::IndexNone)
1959   Записывает в idx значение _Parent->GetChildren().IndexOfByKey(this)
1962 Если (_Type == NodeType::Comment)
1964   Если (idx != uLang::IndexNone)
1966     Вызывает _Parent->AccessChildren().RemoveAt(idx)
1967     Записывает в _Parent значение nullptr
1968     Возвращает true
1970   Записывает в idx значение _Parent->GetPostfixComments().IndexOfByKey(this)
1971   Если (idx != uLang::IndexNone)
1973     Вызывает _Parent->AccessPostfixComments().RemoveAt(idx)
1974     Записывает в _Parent значение nullptr
1975     Возвращает true
1978   Записывает в idx значение _Parent->GetPrefixComments().IndexOfByKey(this)
1979   Если (idx != uLang::IndexNone)
1981     Вызывает _Parent->AccessPrefixComments().RemoveAt(idx)
1982     Записывает в _Parent значение nullptr
1983     Возвращает true
1986   Возвращает false
1988 Иначе
1988   Если (_Parent->GetAux() == this)
1990     Вызывает _Parent->_Aux.Reset()
1992   Иначе
1994     Вызывает _Parent->AccessChildren().RemoveAt(idx)
1995     Записывает в _Parent значение nullptr
1998 Возвращает true
```

<a id="sym-1593267"></a>

## Verse::Vst::Node::AddMapping

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2001 · function

```
void Verse::Vst::Node::AddMapping(uLang::CAstNode * AstNode) const
```

AST · строки 2001–2023

```
2004 Если (_MappedAstNode)
2006   Если (ULANG_ENSUREF(_MappedAstNode->_MappedVstNode == this, "Syntax<>Semantic mappings must be reciprocal."))
2008     Записывает в _MappedAstNode->_VstMappingType значение uLang::EVstMappingType::AstNonReciprocal
2013 Если (AstNode->_VstMappingType == uLang::EVstMappingType::AstNonReciprocal && AstNode->_MappedVstNode == this)
2015   Записывает в _MappedAstNode значение AstNode
2016   Записывает в AstNode->_VstMappingType значение uLang::EVstMappingType::Ast
2018 Иначе
2018   Если (ULANG_ENSUREF(AstNode->_MappedVstNode == nullptr, "Expression already mapped to an Vst node."))
2020     Записывает в _MappedAstNode значение AstNode
2021     Записывает в AstNode->_MappedVstNode значение this
```

<a id="sym-1593268"></a>

## Verse::Vst::Node::RemoveMapping

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2025 · function

```
void Verse::Vst::Node::RemoveMapping(uLang::CAstNode * AstNode)
```

AST · строки 2025–2032

```
2027 Если (AstNode->_MappedVstNode && ULANG_ENSUREF(AstNode->_MappedVstNode->_MappedAstNode == AstNode, "Syntax<>Semantic mappings must be reciprocal."))
2029   Записывает в AstNode->_MappedVstNode->_MappedAstNode значение nullptr
2030   Записывает в AstNode->_MappedVstNode значение nullptr
```

<a id="sym-1593269"></a>

## Verse::Vst::MakeStub

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2034 · function

```
const TNodeRef<Node> Verse::Vst::MakeStub(const SLocus & Whence)
```

AST · строки 2034–2037

```
2036 Возвращает TNodeRef<Placeholder>::New(Whence)
```

<a id="sym-1593270"></a>

## Verse::Vst::Node::HasAttributes

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2039 · function

```
bool Verse::Vst::Node::HasAttributes() const
```

AST · строки 2039–2042

```
2041 Возвращает _Aux && (_Aux->GetChildCount() > 0)
```

<a id="sym-1593271"></a>

## Verse::Vst::Node::GetAttributeIdentifier

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2044 · function

```
const Identifier * Verse::Vst::Node::GetAttributeIdentifier(const CUTF8StringView & AttributeName) const
```

AST · строки 2044–2068

```
2046 Если (!_Aux)
2048   Возвращает nullptr
2051 Перебор — for (const auto& Child : _Aux->GetChildren())
2054   Вызывает ULANG_ASSERTF(Child->IsA<Vst::Clause>(), "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
2055   Вызывает ULANG_ASSERTF(Child->GetChildCount() == 1, "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
2057   Объявляет — const Node& Attr = *Child->GetChildren()[0];
2058   Если (const Identifier* AttrIdentifier = Attr.AsNullable<Identifier>())
2060     Если (AttrIdentifier->GetSourceText() == AttributeName)
2062       Возвращает AttrIdentifier
2067 Возвращает nullptr
```

<a id="sym-1593272"></a>

## Verse::Vst::Node::IsAttributePresent

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2070 · function

```
bool Verse::Vst::Node::IsAttributePresent(const CUTF8StringView & AttributeName) const
```

AST · строки 2070–2073

```
2072 Возвращает GetAttributeIdentifier(AttributeName) != nullptr
```

<a id="sym-1593273"></a>

## Verse::Vst::Node::TryGetFirstAttributeOfType

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2075 · function

```
const Node * Verse::Vst::Node::TryGetFirstAttributeOfType(NodeType Type) const
```

AST · строки 2075–2096

```
2077 Если (!_Aux)
2079   Возвращает nullptr
2082 Перебор — for (const auto& Child : _Aux->GetChildren())
2085   Вызывает ULANG_ASSERTF(Child->IsA<Vst::Clause>(), "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
2086   Вызывает ULANG_ASSERTF(Child->GetChildCount() == 1, "attribute nodes are expected to be wrapped in a dummy Clause node with a single child")
2088   Объявляет — const Node& Attr = *Child->GetChildren()[0];
2089   Если (Attr.GetElementType() == Type)
2091     Возвращает &Attr
2095 Возвращает nullptr
```

<a id="sym-1593274"></a>

## Verse::Vst::Node::EnsureAuxAllocated

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2098 · function

```
void Verse::Vst::Node::EnsureAuxAllocated()
```

AST · строки 2098–2105

```
2100 Если (!_Aux.IsValid())
2102   Записывает в _Aux значение TNodePtr<Clause>::New(Whence(), Clause::EForm::Synthetic)
2103   Записывает в _Aux->_Parent значение this
```

<a id="sym-1593275"></a>

## Verse::Vst::Node::PrependAux

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2107 · function

```
void Verse::Vst::Node::PrependAux(const TNodeRef<Node> & AuxChild)
```

AST · строки 2107–2111

```
2109 Вызывает EnsureAuxAllocated()
2110 Вызывает _Aux->AppendChildAt(AuxChild, 0)
```

<a id="sym-1593276"></a>

## Verse::Vst::Node::PrependAux

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2113 · function

```
void Verse::Vst::Node::PrependAux(const NodeArray & AuxChildren)
```

AST · строки 2113–2117

```
2115 Вызывает EnsureAuxAllocated()
2116 Вызывает _Aux->PrependChildren(AuxChildren)
```

<a id="sym-1593277"></a>

## Verse::Vst::Node::AppendAux

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2119 · function

```
void Verse::Vst::Node::AppendAux(const TNodeRef<Node> & AuxChild)
```

AST · строки 2119–2123

```
2121 Вызывает EnsureAuxAllocated()
2122 Вызывает _Aux->AppendChild(AuxChild)
```

<a id="sym-1593278"></a>

## Verse::Vst::Node::AppendAux

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2125 · function

```
void Verse::Vst::Node::AppendAux(const NodeArray & AuxChildren)
```

AST · строки 2125–2129

```
2127 Вызывает EnsureAuxAllocated()
2128 Вызывает _Aux->AppendChildren(AuxChildren)
```

<a id="sym-1593279"></a>

## Verse::Vst::Node::AppendAuxAt

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2131 · function

```
void Verse::Vst::Node::AppendAuxAt(const TNodeRef<Node> & AuxChild,int32_t Idx)
```

AST · строки 2131–2135

```
2133 Вызывает EnsureAuxAllocated()
2134 Вызывает _Aux->AppendChildAt(AuxChild, Idx)
```

<a id="sym-1593280"></a>

## Verse::Vst::Node::SetAux

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2137 · function

```
void Verse::Vst::Node::SetAux(const TNodeRef<Clause> & Aux)
```

AST · строки 2137–2144

```
2139 Если (ULANG_ENSUREF(!Aux->GetParent(), "Aux Node already has a parent!"))
2141   Записывает в _Aux значение Aux
2142   Записывает в _Aux->_Parent значение this
```

<a id="sym-1593281"></a>

## Verse::Vst::Node::AppendPrefixComment

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2146 · function

```
void Verse::Vst::Node::AppendPrefixComment(const TNodeRef<Node> & CommentNode)
```

AST · строки 2146–2150

```
2148 Записывает в CommentNode->_Parent значение this
2149 Вызывает _PreComments.Add(CommentNode)
```

<a id="sym-1593282"></a>

## Verse::Vst::Node::AppendPrefixComment

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2152 · function

```
void Verse::Vst::Node::AppendPrefixComment(TNodeRef<Node> && CommentNode)
```

AST · строки 2152–2156

```
2154 Записывает в CommentNode->_Parent значение this
2155 Вызывает _PreComments.Add(CommentNode)
```

<a id="sym-1593283"></a>

## Verse::Vst::Node::AppendPrefixComments

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2158 · function

```
void Verse::Vst::Node::AppendPrefixComments(const NodeArray & CommentNodes)
```

AST · строки 2158–2166

```
2160 Перебор — for(auto& CommentNode : CommentNodes)
2162   Записывает в CommentNode->_Parent значение this
2165 Вызывает _PreComments.Append(CommentNodes)
```

<a id="sym-1593284"></a>

## Verse::Vst::Node::AppendPostfixComment

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2168 · function

```
void Verse::Vst::Node::AppendPostfixComment(const TNodeRef<Node> & CommentNode)
```

AST · строки 2168–2172

```
2170 Записывает в CommentNode->_Parent значение this
2171 Вызывает _PostComments.Add(CommentNode)
```

<a id="sym-1593285"></a>

## Verse::Vst::Node::AppendPostfixComment

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2174 · function

```
void Verse::Vst::Node::AppendPostfixComment(TNodeRef<Node> && CommentNode)
```

AST · строки 2174–2178

```
2176 Записывает в CommentNode->_Parent значение this
2177 Вызывает _PostComments.Add(CommentNode)
```

<a id="sym-1593286"></a>

## Verse::Vst::Node::AppendPostfixComments

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2180 · function

```
void Verse::Vst::Node::AppendPostfixComments(const NodeArray & CommentNodes)
```

AST · строки 2180–2188

```
2182 Перебор — for (auto& CommentNode : CommentNodes)
2184   Записывает в CommentNode->_Parent значение this
2187 Вызывает _PostComments.Append(CommentNodes)
```

<a id="sym-1593287"></a>

## Verse::Vst::Node::GetSnippetPath

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2190 · function

```
const CUTF8String & Verse::Vst::Node::GetSnippetPath() const
```

Границы Ctags · строки 2190–2204

```
2192 Если (_Type == NodeType::Package)
2194   Возвращает As<Package>()._FilePath
2197 Если (_Type == NodeType::Module && As<Module>()._FilePath.IsFilled())
2199   Возвращает As<Module>()._FilePath
2202 Объявляет — const Snippet* MySnippet = GetParentOfType<Snippet>();
2203 Возвращает MySnippet ? MySnippet->_Path : CUTF8String::GetEmpty()
```

<a id="sym-1593288"></a>

## Verse::Vst::Node::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2206 · function

```
const Snippet * Verse::Vst::Node::FindSnippetByFilePath(const CUTF8StringView & FilePath) const
```

AST · строки 2206–2233

```
2209 Если (_Type == NodeType::Snippet)
2211   Объявляет — const Snippet* FoundSnippet = &As<Snippet>();
2212   Возвращает uLang::FilePathUtils::NormalizePath(FoundSnippet->_Path) == FilePath ? FoundSnippet : nullptr
2216 Если (_Type != NodeType::Project && _Type != NodeType::Package && _Type != NodeType::Module)
2218   Возвращает nullptr
2222 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : _Children)
2224   Объявляет — const Snippet* FoundSnippet = child->FindSnippetByFilePath(FilePath);
2225   Если (FoundSnippet)
2227     Возвращает FoundSnippet
2232 Возвращает nullptr
```

<a id="sym-1593289"></a>

## Verse::Vst::Node::FindChildByPosition

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2235 · function

```
const Node * Verse::Vst::Node::FindChildByPosition(const SPosition & TextPosition) const
```

AST · строки 2235–2255

```
2238 Перебор — for (const Vst::TNodeRef<Vst::Node>& child : _Children)
2240   Объявляет — const Node* FoundNode = child->FindChildByPosition(TextPosition);
2241   Если (FoundNode)
2243     Возвращает FoundNode
2248 Если (_Whence.IsValid() && _Whence.IsInRangeInclusive(TextPosition))
2250   Возвращает this
2254 Возвращает nullptr
```

<a id="sym-1593290"></a>

## Verse::Vst::Node::FindChildClosestToPosition

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2257 · function

```
const TNodeRef<Node> Verse::Vst::Node::FindChildClosestToPosition(const SPosition & TextPosition,const uLang::SIndexedSourceText & SourceText) const
```

AST · строки 2257–2290

```
2259 Вызывает ULANG_ASSERTF(TextPosition.IsValid(), "An invalid text position was passed in as a parameter!")
2262 Объявляет — constexpr uint32_t DefaultArraySize = 64;
2263 Объявляет — LArray<uLang::LocusDistanceResult> AbsDistances;
2264 Вызывает AbsDistances.Reserve(DefaultArraySize)
2265 Объявляет — LArray<TNodeRef<Node>> Stack;
2266 Вызывает Stack.Reserve(DefaultArraySize)
2267 Вызывает Stack.Add(this->GetSharedSelf())
2268 Цикл с условием — while (!Stack.IsEmpty())
2272   Объявляет — const TNodeRef<Node> CurrentNode = Stack.Pop();
2274   Объявляет — const int32_t AbsDistance = abs(GetSignedDistanceBetweenPositionAndLocus(CurrentNode->Whence(), TextPosition, SourceText));
2275   Вызывает AbsDistances.Add({ .Node = CurrentNode, .Distance = AbsDistance })
2278   Вызывает Stack.Append(CurrentNode->GetChildren())
2280 Вызывает ULANG_ASSERTF(AbsDistances.Num() > 0, "Invalid traversal of VST encountered!")
2281 Объявляет — uLang::LocusDistanceResult MinDistance = AbsDistances[0];
2282 Перебор — for (const uLang::LocusDistanceResult& CurDistance : AbsDistances)
2284   Если (CurDistance.Distance < MinDistance.Distance)
2286     Записывает в MinDistance значение CurDistance
2289 Возвращает MinDistance.Node
```

<a id="sym-1593291"></a>

## Verse::Vst::Node::AsAtomNullable

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2292 · function

```
const CAtom * Verse::Vst::Node::AsAtomNullable() const
```

AST · строки 2292–2295

```
2294 Возвращает NodeInfos[static_cast<uint8_t>(GetElementType())].bIsCAtom ? static_cast<const CAtom*>(this) : nullptr
```

<a id="sym-1593292"></a>

## Verse::Vst::Node::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2297 · function

```
TNodeRef<Node> Verse::Vst::Node::CloneNode() const
```

AST · строки 2297–2303

```
2299 Объявляет — TNodeRef<Node> NewNode = TNodeRef<Node>::New();
2300 Вызывает CloneNodeFields(NewNode)
2302 Возвращает NewNode
```

<a id="sym-1593293"></a>

## Verse::Vst::Node::CloneNodeFields

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2305 · function

```
void Verse::Vst::Node::CloneNodeFields(Node * DestNode) const
```

AST · строки 2305–2348

```
2307 Если (_Children.Num())
2309   Вызывает DestNode->_Children.Reserve(_Children.Num())
2310   Перебор — for (Verse::Vst::Node* SrcChild : _Children)
2312     Вызывает DestNode->AppendChildInternal(SrcChild->CloneNode())
2316 Записывает в DestNode->_Parent значение nullptr
2318 Если (_Aux)
2320   Вызывает DestNode->SetAux(Move(_Aux->CloneNode().As<Clause>()))
2323 Если (_PreComments.Num())
2325   Вызывает DestNode->_PreComments.Reserve(_PreComments.Num())
2326   Перебор — for (Verse::Vst::Node* SrcPreComment : _PreComments)
2328     Вызывает DestNode->AppendPrefixComment(SrcPreComment->CloneNode())
2332 Если (_PostComments.Num())
2334   Вызывает DestNode->_PostComments.Reserve(_PostComments.Num())
2335   Перебор — for (Verse::Vst::Node* SrcPostComment : _PostComments)
2337     Вызывает DestNode->AppendPostfixComment(SrcPostComment->CloneNode())
2341 Записывает в DestNode->_Whence значение _Whence
2342 Записывает в DestNode->_NumNewLinesBefore значение _NumNewLinesBefore
2343 Записывает в DestNode->_NumNewLinesAfter значение _NumNewLinesAfter
2344 Записывает в DestNode->_Tag значение _Tag
2345 Записывает в DestNode->_Type значение _Type
2346 Записывает в DestNode->_MappedAstNode значение nullptr
2347 Записывает в DestNode->_Tile значение nullptr
```

<a id="sym-1593294"></a>

## Verse::Vst::CommentTypeToString

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2350 · function

```
const char * Verse::Vst::CommentTypeToString(Comment::EType Type)
```

AST · строки 2350–2362

```
2352 Выбор ветви — switch (Type)
2354   Ветка Comment::EType::block
2354     Возвращает "block"
2355   Ветка Comment::EType::line
2355     Возвращает "line"
2356   Ветка Comment::EType::ind
2356     Возвращает "ind"
2357   Ветка Comment::EType::frag
2357     Возвращает "frag"
2358   Ветка default
2358     Выходит из ближайшего цикла или switch — break;
2361 Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593295"></a>

## Verse::Vst::Package::FindOrAddModule

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2364 · function

```
TNodeRef<Module> Verse::Vst::Package::FindOrAddModule(const CUTF8StringView & ModuleName,const CUTF8StringView & ParentModuleName)
```

AST · строки 2364–2383

```
2366 Объявляет — uLang::TOptional<TNodeRef<Module>> FoundModule = FindModule(*this, ModuleName);
2367 Если (FoundModule)
2369   Возвращает *FoundModule
2372 Объявляет — TNodeRef<Module> NewModule = TNodeRef<Module>::New(ModuleName);
2373 Объявляет — Node* ModuleContainer = this;
2374 Если (!ParentModuleName.IsEmpty())
2376   Объявляет — uLang::TOptional<TNodeRef<Module>> FoundParent = FindModule(*this, ParentModuleName);
2377   Если (ULANG_ENSUREF(FoundParent, "Parent module does not exist!"))
2379     Записывает в ModuleContainer значение &**FoundParent
2382 Возвращает ModuleContainer->AppendChild(NewModule).As<Module>()
```

<a id="sym-1593296"></a>

## Verse::Vst::Package::FindModule

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2385 · function

```
uLang::TOptional<TNodeRef<Module>> Verse::Vst::Package::FindModule(const Node & ModuleContainer,const CUTF8StringView & ModuleName)
```

AST · строки 2385–2406

```
2387 Перебор — for (const Vst::TNodeRef<Vst::Node>& Child : ModuleContainer.GetChildren())
2389   Если (Child->GetElementType() == NodeType::Module)
2391     Объявляет — TNodeRef<Module> FoundModule = Child.As<Module>();
2392     Если (FoundModule->_Name == ModuleName)
2394       Возвращает FoundModule
2397     Объявляет — uLang::TOptional<TNodeRef<Module>> FoundSubmodule = FindModule(*FoundModule, ModuleName);
2398     Если (FoundSubmodule)
2400       Возвращает *FoundSubmodule
2405 Возвращает EResult::Unspecified
```

<a id="sym-1593297"></a>

## Verse::Vst::Package::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2408 · function

```
TNodeRef<Node> Verse::Vst::Package::CloneNode() const
```

AST · строки 2408–2414

```
2410 Объявляет — TNodeRef<Package> NewNode = TNodeRef<Package>::New(_Name);
2411 Вызывает CloneNodeFields(NewNode)
2413 Возвращает NewNode
```

<a id="sym-1593298"></a>

## Verse::Vst::BinaryOpAddSub::AppendAddOperation

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2416 · function

```
void Verse::Vst::BinaryOpAddSub::AppendAddOperation(const SLocus & AddWhence,const TNodeRef<Node> & RhsOperand)
```

AST · строки 2416–2419

```
2418 Вызывает AppendOperation_Internal(TNodeRef<Operator>::New("+", AddWhence), RhsOperand)
```

<a id="sym-1593299"></a>

## Verse::Vst::BinaryOpAddSub::AppendSubOperation

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2421 · function

```
void Verse::Vst::BinaryOpAddSub::AppendSubOperation(const SLocus & SubWhence,const TNodeRef<Node> & RhsOperand)
```

AST · строки 2421–2424

```
2423 Вызывает AppendOperation_Internal(TNodeRef<Operator>::New("-", SubWhence), RhsOperand)
```

<a id="sym-1593300"></a>

## Verse::Vst::BinaryOpAddSub::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2426 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpAddSub::CloneNode() const
```

AST · строки 2426–2432

```
2428 Объявляет — TNodeRef<BinaryOpAddSub> NewNode = TNodeRef<BinaryOpAddSub>::New(_Whence);
2429 Вызывает CloneNodeFields(NewNode)
2431 Возвращает NewNode
```

<a id="sym-1593301"></a>

## Verse::Vst::BinaryOpMulDivInfix::AppendMulOperation

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2434 · function

```
void Verse::Vst::BinaryOpMulDivInfix::AppendMulOperation(const SLocus & MulWhence,const TNodeRef<Node> & RhsOperand)
```

AST · строки 2434–2437

```
2436 Вызывает AppendOperation_Internal(TNodeRef<Operator>::New("*", MulWhence), RhsOperand)
```

<a id="sym-1593302"></a>

## Verse::Vst::BinaryOpMulDivInfix::AppendDivOperation

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2439 · function

```
void Verse::Vst::BinaryOpMulDivInfix::AppendDivOperation(const SLocus & DivWhence,const TNodeRef<Node> & RhsOperand)
```

AST · строки 2439–2442

```
2441 Вызывает AppendOperation_Internal(TNodeRef<Operator>::New("/", DivWhence), RhsOperand)
```

<a id="sym-1593303"></a>

## Verse::Vst::BinaryOpMulDivInfix::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2444 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpMulDivInfix::CloneNode() const
```

AST · строки 2444–2450

```
2446 Объявляет — TNodeRef<BinaryOpMulDivInfix> NewNode = TNodeRef<BinaryOpMulDivInfix>::New(_Whence);
2447 Вызывает CloneNodeFields(NewNode)
2449 Возвращает NewNode
```

<a id="sym-1593304"></a>

## Verse::Vst::PrePostCall::PrependQMark

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2452 · function

```
TNodeRef<Clause> Verse::Vst::PrePostCall::PrependQMark(const SLocus & Whence)
```

AST · строки 2452–2457

```
2454 Объявляет — TNodeRef<Clause> QMarkClause(TNodeRef<Clause>::New(static_cast<uint8_t>(Op::Option), Whence, Clause::EForm::Synthetic));
2455 Вызывает AppendChildAt(QMarkClause, 0)
2456 Возвращает QMarkClause
```

<a id="sym-1593305"></a>

## Verse::Vst::PrePostCall::PrependHat

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2459 · function

```
TNodeRef<Clause> Verse::Vst::PrePostCall::PrependHat(const SLocus & Whence)
```

AST · строки 2459–2464

```
2461 Объявляет — TNodeRef<Clause> HatClause(TNodeRef<Clause>::New(static_cast<uint8_t>(Op::Pointer), Whence, Clause::EForm::Synthetic));
2462 Вызывает AppendChildAt(HatClause, 0)
2463 Возвращает HatClause
```

<a id="sym-1593306"></a>

## Verse::Vst::PrePostCall::PrependCallArgs

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2466 · function

```
void Verse::Vst::PrePostCall::PrependCallArgs(bool bCanFail,const TNodeRef<Clause> & Args)
```

AST · строки 2466–2470

```
2468 Вызывает Args->SetTag<Op>(bCanFail ? FailCall : SureCall)
2469 Вызывает AppendChildAt(Args, 0)
```

<a id="sym-1593307"></a>

## Verse::Vst::PrePostCall::AppendQMark

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2472 · function

```
void Verse::Vst::PrePostCall::AppendQMark(const SLocus & Whence)
```

AST · строки 2472–2475

```
2474 Вызывает AppendChild(TNodeRef<Clause>::New(static_cast<uint8_t>(Op::Option), Whence, Clause::EForm::Synthetic))
```

<a id="sym-1593308"></a>

## Verse::Vst::PrePostCall::AppendHat

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2477 · function

```
void Verse::Vst::PrePostCall::AppendHat(const SLocus & Whence)
```

AST · строки 2477–2480

```
2479 Вызывает AppendChild(TNodeRef<Clause>::New(static_cast<uint8_t>(Op::Pointer), Whence, Clause::EForm::Synthetic))
```

<a id="sym-1593309"></a>

## Verse::Vst::PrePostCall::AppendCallArgs

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2482 · function

```
void Verse::Vst::PrePostCall::AppendCallArgs(bool bCanFail,const TNodeRef<Clause> & Args)
```

AST · строки 2482–2486

```
2484 Вызывает Args->SetTag<Op>(bCanFail ? FailCall : SureCall)
2485 Вызывает AppendChild(Args)
```

<a id="sym-1593310"></a>

## Verse::Vst::PrePostCall::AppendDotIdent

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2488 · function

```
void Verse::Vst::PrePostCall::AppendDotIdent(const SLocus & Whence,const TNodeRef<Identifier> & Ident)
```

AST · строки 2488–2492

```
2490 Вызывает Ident->SetTag<Op>(Op::DotIdentifier)
2491 Вызывает AppendChild(Ident)
```

<a id="sym-1593311"></a>

## Verse::Vst::PrePostCall::TakeLastArgs

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2494 · function

```
TNodePtr<Clause> Verse::Vst::PrePostCall::TakeLastArgs()
```

AST · строки 2494–2507

```
2496 Если (GetChildCount() > 1)
2498   Объявляет — const auto Op = GetChildren().Last()->GetTag<PrePostCall::Op>();
2499   Если (Op == PrePostCall::SureCall || Op == PrePostCall::FailCall)
2501     Объявляет — const auto Args = TakeChildAt(GetChildCount() - 1);
2502     Возвращает Args.As<Clause>()
2506 Возвращает TNodePtr<Clause>()
```

<a id="sym-1593312"></a>

## Verse::Vst::PrePostCall::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2509 · function

```
TNodeRef<Node> Verse::Vst::PrePostCall::CloneNode() const
```

AST · строки 2509–2515

```
2511 Объявляет — TNodeRef<PrePostCall> NewNode = TNodeRef<PrePostCall>::New(_Whence);
2512 Вызывает CloneNodeFields(NewNode)
2514 Возвращает NewNode
```

<a id="sym-1593313"></a>

## Verse::Vst::Identifier::AddQualifier

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2517 · function

```
bool Verse::Vst::Identifier::AddQualifier(const uLang::CUTF8StringView & InQualifier)
```

AST · строки 2517–2545

```
2519 Если (IsQualified())
2521   Возвращает false
2525 Объявляет — NodeArray& PrefixComments = AccessPrefixComments();
2526 Записывает в _QualifierPreComments значение Move(PrefixComments)
2533 Если (InQualifier.FirstByte() == '/')
2535   Объявляет — TNodeRef<PathLiteral> NewPathLiteral = TNodeRef<PathLiteral>::New(InQualifier, NullWhence());
2536   Вызывает AppendChild(NewPathLiteral)
2538 Иначе
2540   Объявляет — TNodeRef<Identifier> NewQualifier = TNodeRef<Identifier>::New(InQualifier, NullWhence());
2541   Вызывает AppendChild(NewQualifier)
2544 Возвращает true
```

<a id="sym-1593314"></a>

## Verse::Vst::Identifier::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2547 · function

```
TNodeRef<Node> Verse::Vst::Identifier::CloneNode() const
```

AST · строки 2547–2553

```
2549 Объявляет — TNodeRef<Identifier> NewNode = TNodeRef<Identifier>::New(GetSourceText(), _Whence);
2550 Вызывает CloneNodeFields(NewNode)
2552 Возвращает NewNode
```

<a id="sym-1593315"></a>

## Verse::Vst::Identifier::CloneNodeFields

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2555 · function

```
void Verse::Vst::Identifier::CloneNodeFields(Identifier * DestNode) const
```

AST · строки 2555–2572

```
2557 Вызывает CAtom::CloneNodeFields(DestNode)
2559 Вызывает DestNode->_QualifierPostComments.Reserve(_QualifierPostComments.Num())
2560 Перебор — for (const TNodeRef<Node>& PostComment : _QualifierPostComments)
2562   Вызывает DestNode->_QualifierPostComments.Emplace(PostComment->CloneNode())
2565 Вызывает DestNode->_QualifierPreComments.Reserve(_QualifierPreComments.Num())
2566 Перебор — for (const TNodeRef<Node>& PreComment : _QualifierPreComments)
2568   Вызывает DestNode->_QualifierPreComments.Emplace(PreComment->CloneNode())
2571 Записывает в DestNode->_bCanBeQualified значение _bCanBeQualified
```

<a id="sym-1593316"></a>

## Verse::Vst::Clause::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2574 · function

```
TNodeRef<Node> Verse::Vst::Clause::CloneNode() const
```

AST · строки 2574–2580

```
2576 Объявляет — TNodeRef<Clause> NewNode = TNodeRef<Clause>::New(_Whence, _Form, _Punctuation);
2577 Вызывает CloneNodeFields(NewNode)
2579 Возвращает NewNode
```

<a id="sym-1593317"></a>

## Verse::Vst::Package::CloneNodeFields

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2582 · function

```
void Verse::Vst::Package::CloneNodeFields(Package * DestNode) const
```

AST · строки 2582–2598

```
2584 Вызывает Node::CloneNodeFields(DestNode)
2585 Записывает в DestNode->_DirPath значение _DirPath
2586 Записывает в DestNode->_FilePath значение _FilePath
2587 Записывает в DestNode->_VersePath значение _VersePath
2588 Записывает в DestNode->_DependencyPackages значение _DependencyPackages
2589 Записывает в DestNode->_VniDestDir значение _VniDestDir
2590 Записывает в DestNode->_Role значение _Role
2591 Записывает в DestNode->_VerseScope значение _VerseScope
2592 Записывает в DestNode->_VerseVersion значение _VerseVersion
2593 Записывает в DestNode->_UploadedAtFNVersion значение _UploadedAtFNVersion
2594 Записывает в DestNode->_bTreatModulesAsImplicit значение _bTreatModulesAsImplicit
2595 Записывает в DestNode->_bAllowExperimental значение _bAllowExperimental
2596 Записывает в DestNode->_bEnableSceneGraph значение _bEnableSceneGraph
2597 Записывает в DestNode->_bEnableSceneGraphAnimation значение _bEnableSceneGraphAnimation
```

<a id="sym-1593318"></a>

## Verse::Vst::Project::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2600 · function

```
TNodeRef<Node> Verse::Vst::Project::CloneNode() const
```

AST · строки 2600–2606

```
2602 Объявляет — TNodeRef<Project> NewNode = TNodeRef<Project>::New(_Name);
2603 Вызывает CloneNodeFields(NewNode)
2605 Возвращает NewNode
```

<a id="sym-1593319"></a>

## Verse::Vst::Project::CloneNodeFields

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2608 · function

```
void Verse::Vst::Project::CloneNodeFields(Project * DestNode) const
```

AST · строки 2608–2612

```
2610 Вызывает Node::CloneNodeFields(DestNode)
2611 Записывает в DestNode->_FilePath значение _FilePath
```

<a id="sym-1593320"></a>

## Verse::Vst::Placeholder::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2614 · function

```
TNodeRef<Node> Verse::Vst::Placeholder::CloneNode() const
```

AST · строки 2614–2620

```
2616 Объявляет — TNodeRef<Placeholder> NewNode = TNodeRef<Placeholder>::New(GetSourceText(), _Whence);
2617 Вызывает CloneNodeFields(NewNode)
2619 Возвращает NewNode
```

<a id="sym-1593321"></a>

## Verse::Vst::ParseError::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2622 · function

```
TNodeRef<Node> Verse::Vst::ParseError::CloneNode() const
```

AST · строки 2622–2628

```
2624 Объявляет — TNodeRef<ParseError> NewNode = TNodeRef<ParseError>::New(_Error, _Whence);
2625 Вызывает CloneNodeFields(NewNode)
2627 Возвращает NewNode
```

<a id="sym-1593322"></a>

## Verse::Vst::Module::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2630 · function

```
TNodeRef<Node> Verse::Vst::Module::CloneNode() const
```

AST · строки 2630–2636

```
2632 Объявляет — TNodeRef<Module> NewNode = TNodeRef<Module>::New(_Name);
2633 Вызывает CloneNodeFields(NewNode)
2635 Возвращает NewNode
```

<a id="sym-1593323"></a>

## Verse::Vst::Module::CloneNodeFields

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2638 · function

```
void Verse::Vst::Module::CloneNodeFields(Module * DestNode) const
```

AST · строки 2638–2643

```
2640 Вызывает Node::CloneNodeFields(DestNode)
2642 Записывает в DestNode->_FilePath значение _FilePath
```

<a id="sym-1593324"></a>

## Verse::Vst::Operator::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2645 · function

```
TNodeRef<Node> Verse::Vst::Operator::CloneNode() const
```

AST · строки 2645–2651

```
2647 Объявляет — TNodeRef<Operator> NewNode = TNodeRef<Operator>::New(GetSourceText(), _Whence);
2648 Вызывает CloneNodeFields(NewNode)
2650 Возвращает NewNode
```

<a id="sym-1593325"></a>

## Verse::Vst::PathLiteral::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2653 · function

```
TNodeRef<Node> Verse::Vst::PathLiteral::CloneNode() const
```

AST · строки 2653–2659

```
2655 Объявляет — TNodeRef<PathLiteral> NewNode = TNodeRef<PathLiteral>::New(GetSourceText(), _Whence);
2656 Вызывает CloneNodeFields(NewNode)
2658 Возвращает NewNode
```

<a id="sym-1593326"></a>

## Verse::Vst::Snippet::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2661 · function

```
TNodeRef<Node> Verse::Vst::Snippet::CloneNode() const
```

AST · строки 2661–2667

```
2663 Объявляет — TNodeRef<Snippet> NewNode = TNodeRef<Snippet>::New();
2664 Вызывает CloneNodeFields(NewNode)
2666 Возвращает NewNode
```

<a id="sym-1593327"></a>

## Verse::Vst::Snippet::CloneNodeFields

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2669 · function

```
void Verse::Vst::Snippet::CloneNodeFields(Snippet * DestNode) const
```

AST · строки 2669–2675

```
2671 Вызывает Node::CloneNodeFields(DestNode)
2672 Записывает в DestNode->_Path значение _Path
2673 Записывает в DestNode->_SnippetVersion значение _SnippetVersion
2674 Записывает в DestNode->_Form значение _Form
```

<a id="sym-1593328"></a>

## Verse::Vst::IntLiteral::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2677 · function

```
TNodeRef<Node> Verse::Vst::IntLiteral::CloneNode() const
```

AST · строки 2677–2683

```
2679 Объявляет — TNodeRef<IntLiteral> NewNode = TNodeRef<IntLiteral>::New(GetSourceText(), _Whence);
2680 Вызывает CloneNodeFields(NewNode)
2682 Возвращает NewNode
```

<a id="sym-1593329"></a>

## Verse::Vst::FloatLiteral::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2685 · function

```
TNodeRef<Node> Verse::Vst::FloatLiteral::CloneNode() const
```

AST · строки 2685–2691

```
2687 Объявляет — TNodeRef<FloatLiteral> NewNode = TNodeRef<FloatLiteral>::New(GetSourceText(), _Format, _Whence);
2688 Вызывает CloneNodeFields(NewNode)
2690 Возвращает NewNode
```

<a id="sym-1593330"></a>

## Verse::Vst::Macro::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2693 · function

```
TNodeRef<Node> Verse::Vst::Macro::CloneNode() const
```

AST · строки 2693–2699

```
2695 Объявляет — TNodeRef<Macro> NewNode = TNodeRef<Macro>::New(_Whence);
2696 Вызывает CloneNodeFields(NewNode)
2698 Возвращает NewNode
```

<a id="sym-1593331"></a>

## Verse::Vst::FlowIf::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2701 · function

```
TNodeRef<Node> Verse::Vst::FlowIf::CloneNode() const
```

AST · строки 2701–2707

```
2703 Объявляет — TNodeRef<FlowIf> NewNode = TNodeRef<FlowIf>::New(_Whence);
2704 Вызывает CloneNodeFields(NewNode)
2706 Возвращает NewNode
```

<a id="sym-1593332"></a>

## Verse::Vst::CharLiteral::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2710 · function

```
TNodeRef<Node> Verse::Vst::CharLiteral::CloneNode() const
```

AST · строки 2710–2716

```
2712 Объявляет — TNodeRef<CharLiteral> NewNode = TNodeRef<CharLiteral>::New(_Format, _Value, _Whence);
2713 Вызывает CloneNodeFields(NewNode)
2715 Возвращает NewNode
```

<a id="sym-1593333"></a>

## Verse::Vst::Escape::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2718 · function

```
TNodeRef<Node> Verse::Vst::Escape::CloneNode() const
```

AST · строки 2718–2724

```
2720 Объявляет — TNodeRef<Escape> NewNode = TNodeRef<Escape>::New(_Whence);
2721 Вызывает CloneNodeFields(NewNode)
2723 Возвращает NewNode
```

<a id="sym-1593334"></a>

## Verse::Vst::StringLiteral::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2726 · function

```
TNodeRef<Node> Verse::Vst::StringLiteral::CloneNode() const
```

AST · строки 2726–2732

```
2728 Объявляет — TNodeRef<StringLiteral> NewNode = TNodeRef<StringLiteral>::New(_Whence, GetSourceText().ToStringView());
2729 Вызывает CloneNodeFields(NewNode)
2731 Возвращает NewNode
```

<a id="sym-1593335"></a>

## Verse::Vst::InterpolatedString::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2734 · function

```
TNodeRef<Node> Verse::Vst::InterpolatedString::CloneNode() const
```

AST · строки 2734–2740

```
2736 Объявляет — TNodeRef<InterpolatedString> NewNode = TNodeRef<InterpolatedString>::New(_Whence, GetSourceText().ToStringView());
2737 Вызывает CloneNodeFields(NewNode)
2739 Возвращает NewNode
```

<a id="sym-1593336"></a>

## Verse::Vst::Interpolant::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2742 · function

```
TNodeRef<Node> Verse::Vst::Interpolant::CloneNode() const
```

AST · строки 2742–2748

```
2744 Объявляет — TNodeRef<Interpolant> NewNode = TNodeRef<Interpolant>::New(_Whence, GetSourceText().ToStringView());
2745 Вызывает CloneNodeFields(NewNode)
2747 Возвращает NewNode
```

<a id="sym-1593337"></a>

## Verse::Vst::Control::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2750 · function

```
TNodeRef<Node> Verse::Vst::Control::CloneNode() const
```

AST · строки 2750–2756

```
2752 Объявляет — TNodeRef<Control> NewNode = TNodeRef<Control>::New(_Whence, _Keyword);
2753 Вызывает CloneNodeFields(NewNode)
2755 Возвращает NewNode
```

<a id="sym-1593338"></a>

## Verse::Vst::TypeSpec::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2758 · function

```
TNodeRef<Node> Verse::Vst::TypeSpec::CloneNode() const
```

AST · строки 2758–2764

```
2760 Объявляет — TNodeRef<TypeSpec> NewNode = TNodeRef<TypeSpec>::New(_Whence);
2761 Вызывает CloneNodeFields(NewNode)
2763 Возвращает NewNode
```

<a id="sym-1593339"></a>

## Verse::Vst::TypeSpec::CloneNodeFields

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2766 · function

```
void Verse::Vst::TypeSpec::CloneNodeFields(TypeSpec * DestNode) const
```

AST · строки 2766–2774

```
2768 Вызывает Node::CloneNodeFields(DestNode)
2769 Вызывает DestNode->_TypeSpecComments.Reserve(_TypeSpecComments.Num())
2770 Перебор — for (const TNodeRef<Node>& TypeSpecComment : _TypeSpecComments)
2772   Вызывает DestNode->AppendTypeSpecComment(TypeSpecComment->CloneNode())
```

<a id="sym-1593340"></a>

## Verse::Vst::PrefixOpLogicalNot::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2776 · function

```
TNodeRef<Node> Verse::Vst::PrefixOpLogicalNot::CloneNode() const
```

AST · строки 2776–2782

```
2778 Объявляет — TNodeRef<PrefixOpLogicalNot> NewNode = TNodeRef<PrefixOpLogicalNot>::New(_Whence);
2779 Вызывает CloneNodeFields(NewNode)
2781 Возвращает NewNode
```

<a id="sym-1593341"></a>

## Verse::Vst::Mutation::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2784 · function

```
TNodeRef<Node> Verse::Vst::Mutation::CloneNode() const
```

AST · строки 2784–2790

```
2786 Объявляет — TNodeRef<Mutation> NewNode = TNodeRef<Mutation>::New(_Whence, _Keyword, _bLive);
2787 Вызывает CloneNodeFields(NewNode)
2789 Возвращает NewNode
```

<a id="sym-1593342"></a>

## Verse::Vst::BinaryOpCompare::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2792 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpCompare::CloneNode() const
```

AST · строки 2792–2798

```
2794 Объявляет — TNodeRef<BinaryOpCompare> NewNode = TNodeRef<BinaryOpCompare>::New(_Whence);
2795 Вызывает CloneNodeFields(NewNode)
2797 Возвращает NewNode
```

<a id="sym-1593343"></a>

## Verse::Vst::BinaryOpLogicalAnd::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2801 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpLogicalAnd::CloneNode() const
```

AST · строки 2801–2807

```
2803 Объявляет — TNodeRef<BinaryOpLogicalAnd> NewNode = TNodeRef<BinaryOpLogicalAnd>::New(_Whence);
2804 Вызывает CloneNodeFields(NewNode)
2806 Возвращает NewNode
```

<a id="sym-1593344"></a>

## Verse::Vst::BinaryOpLogicalOr::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2809 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpLogicalOr::CloneNode() const
```

AST · строки 2809–2815

```
2811 Объявляет — TNodeRef<BinaryOpLogicalOr> NewNode = TNodeRef<BinaryOpLogicalOr>::New(_Whence);
2812 Вызывает CloneNodeFields(NewNode)
2814 Возвращает NewNode
```

<a id="sym-1593345"></a>

## Verse::Vst::BinaryOpRange::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2817 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpRange::CloneNode() const
```

AST · строки 2817–2823

```
2819 Объявляет — TNodeRef<BinaryOpRange> NewNode = TNodeRef<BinaryOpRange>::New(_Whence);
2820 Вызывает CloneNodeFields(NewNode)
2822 Возвращает NewNode
```

<a id="sym-1593346"></a>

## Verse::Vst::BinaryOpArrow::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2825 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpArrow::CloneNode() const
```

AST · строки 2825–2831

```
2827 Объявляет — TNodeRef<BinaryOpArrow> NewNode = TNodeRef<BinaryOpArrow>::New(_Whence);
2828 Вызывает CloneNodeFields(NewNode)
2830 Возвращает NewNode
```

<a id="sym-1593347"></a>

## Verse::Vst::Definition::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2833 · function

```
TNodeRef<Node> Verse::Vst::Definition::CloneNode() const
```

AST · строки 2833–2839

```
2835 Объявляет — TNodeRef<Definition> NewNode = TNodeRef<Definition>::New(_Whence);
2836 Вызывает CloneNodeFields(NewNode)
2838 Возвращает NewNode
```

<a id="sym-1593348"></a>

## Verse::Vst::Lambda::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2841 · function

```
TNodeRef<Node> Verse::Vst::Lambda::CloneNode() const
```

AST · строки 2841–2847

```
2843 Объявляет — TNodeRef<Lambda> NewNode = TNodeRef<Lambda>::New(_Whence);
2844 Вызывает CloneNodeFields(NewNode)
2846 Возвращает NewNode
```

<a id="sym-1593349"></a>

## Verse::Vst::Where::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2849 · function

```
TNodeRef<Node> Verse::Vst::Where::CloneNode() const
```

AST · строки 2849–2855

```
2851 Объявляет — TNodeRef<Where> NewNode = TNodeRef<Where>::New(_Whence);
2852 Вызывает CloneNodeFields(NewNode)
2854 Возвращает NewNode
```

<a id="sym-1593350"></a>

## Verse::Vst::Assignment::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2857 · function

```
TNodeRef<Node> Verse::Vst::Assignment::CloneNode() const
```

AST · строки 2857–2863

```
2859 Объявляет — TNodeRef<Assignment> NewNode = TNodeRef<Assignment>::New(_Whence);
2860 Вызывает CloneNodeFields(NewNode)
2862 Возвращает NewNode
```

<a id="sym-1593351"></a>

## Verse::Vst::Comment::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2865 · function

```
TNodeRef<Node> Verse::Vst::Comment::CloneNode() const
```

AST · строки 2865–2871

```
2867 Объявляет — TNodeRef<Comment> NewNode = TNodeRef<Comment>::New(_Type, GetSourceText().ToStringView(), _Whence);
2868 Вызывает CloneNodeFields(NewNode)
2870 Возвращает NewNode
```

<a id="sym-1593352"></a>

## Verse::Vst::Parens::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2873 · function

```
TNodeRef<Node> Verse::Vst::Parens::CloneNode() const
```

AST · строки 2873–2879

```
2875 Объявляет — TNodeRef<Parens> NewNode = TNodeRef<Parens>::New(_Whence, _Form);
2876 Вызывает CloneNodeFields(NewNode)
2878 Возвращает NewNode
```

<a id="sym-1593353"></a>

## Verse::Vst::Commas::CloneNode

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2881 · function

```
TNodeRef<Node> Verse::Vst::Commas::CloneNode() const
```

AST · строки 2881–2887

```
2883 Объявляет — TNodeRef<Commas> NewNode = TNodeRef<Commas>::New(_Whence);
2884 Вызывает CloneNodeFields(NewNode)
2886 Возвращает NewNode
```

<a id="sym-1593354"></a>

## Verse::Vst::CharLiteral::ToString

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2889 · function

```
CUTF8String Verse::Vst::CharLiteral::ToString() const
```

AST · строки 2889–2928

```
2891 Объявляет — CUTF8StringBuilder Result;
2892 Выбор ветви — switch (_Format)
2894   Ветка Vst::CharLiteral::EFormat::ASCII
2895     Вызывает Result.Append('\'')
2896     Вызывает Result.Append(static_cast<char8_t>(_Value))
2897     Вызывает Result.Append('\'')
2898     Выходит из ближайшего цикла или switch — break;
2899   Ветка Vst::CharLiteral::EFormat::UnicodeScalar
2901     Объявляет — uLang::SUTF8CodePoint CodePoint = uLang::CUnicode::EncodeUTF8(_Value);
2902     Вызывает Result.Append('\'')
2903     Вызывает Result.Append(uLang::CUTF8StringView(CodePoint.Units, CodePoint.Units + CodePoint.NumUnits))
2904     Вызывает Result.Append('\'')
2905     Выходит из ближайшего цикла или switch — break;
2907   Ветка Vst::CharLiteral::EFormat::EscapedCode
2908     Вызывает Result.Append("'\\")
2909     Выбор ветви — switch (char32_t Char = _Value)
2911       Ветка '\t'
2911         Вызывает Result.Append('t')
2911         Выходит из ближайшего цикла или switch — break;
2912       Ветка '\n'
2912         Вызывает Result.Append('n')
2912         Выходит из ближайшего цикла или switch — break;
2913       Ветка '\r'
2913         Вызывает Result.Append('r')
2913         Выходит из ближайшего цикла или switch — break;
2914       Ветка default
2914         Вызывает Result.Append(static_cast<char8_t>(_Value))
2914         Выходит из ближайшего цикла или switch — break;
2916     Вызывает Result.Append('\'')
2917     Выходит из ближайшего цикла или switch — break;
2918   Ветка Vst::CharLiteral::EFormat::UTF8CodeUnit
2919     Вызывает Result.Append(uLang::CUTF8String("0o%02X", static_cast<uint32_t>(_Value)))
2920     Выходит из ближайшего цикла или switch — break;
2921   Ветка Vst::CharLiteral::EFormat::UnicodeScalarCode
2922     Вызывает Result.Append(uLang::CUTF8String("0u%05X", static_cast<uint32_t>(_Value)))
2923     Выходит из ближайшего цикла или switch — break;
2924   Ветка default
2925     Вызывает ULANG_UNREACHABLE()
2927 Возвращает Result.MoveToString()
```

<a id="sym-1593355"></a>

## Verse::GetSignedDistanceBetweenPositionAndLocus

Source/Runtime/VerseCompiler/Private/uLang/Syntax/tLang.cpp, строка 2960 · function

```
int32_t Verse::GetSignedDistanceBetweenPositionAndLocus(const SLocus & A,const SPosition & B,const uLang::SIndexedSourceText & SourceText)
```

AST · строки 2960–2990

```
2962 Вызывает ULANG_ASSERTF(A.IsValid() && B.IsValid(), "Invalid parameters passed into function!")
2963 Вызывает ULANG_ASSERTF(!SourceText._SourceText.IsEmpty(), "Invalid zero-length text was specified!")
2964 Если (A.GetBegin() == B || A.GetEnd() == B)
2966   Возвращает 0
2968 Объявляет — const CUTF8StringView SourceTextA = TextRangeToStringView(SourceText, A);
2970 Если (SourceTextA.IsEmpty())
2972   Возвращает INT32_MAX
2974 Объявляет — const uLang::SIdxRange RangeA = SourceText._SourceText.ToStringView().SubRange(SourceTextA);
2975 Объявляет — uLang::TOptional<int32_t> IndexPositionB = uLang::ScanToRowCol(SourceText, B);
2976 Вызывает ULANG_ASSERTF(IndexPositionB.IsSet(), "The position provided was not valid for the source text!")
2977 Если (A.IsInRange(B))
2979   Объявляет — const int32_t DistanceFromStart = IndexPositionB.GetValue() - RangeA._Begin;
2980   Объявляет — const int32_t DistanceFromEnd = RangeA._End - IndexPositionB.GetValue();
2982   Возвращает DistanceFromStart < DistanceFromEnd ? DistanceFromStart : -DistanceFromEnd
2984 Если (B > A.GetEnd())
2986   Возвращает IndexPositionB.GetValue() - RangeA._End
2989 Возвращает (RangeA._Begin - IndexPositionB.GetValue()) * -1
```

<a id="sym-1593356"></a>

## __anone39c1f500111::GetIdentifierString

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/AvailableAttributeVstFilter.cpp, строка 10 · function

```
const uLang::CUTF8String * __anone39c1f500111::GetIdentifierString(const Verse::Vst::Node * Node)
```

AST · строки 10–22

```
12 Если (Node != nullptr)
14   Объявляет — const Verse::Vst::Identifier* Ident = Node->AsNullable<Verse::Vst::Identifier>();
15   Если (Ident != nullptr)
17     Возвращает &Ident->GetStringValue()
21 Возвращает nullptr
```

<a id="sym-1593357"></a>

## __anone39c1f500111::FindIntegerInitValueByName

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/AvailableAttributeVstFilter.cpp, строка 24 · function

```
uLang::TOptional<int64_t> __anone39c1f500111::FindIntegerInitValueByName(const char * TargetIdentifier,const Verse::Vst::Clause * ParentClause)
```

AST · строки 24–50

```
26 Перебор — for (const Verse::Vst::Node* ChildNode : ParentClause->GetChildren())
28   Если (const Verse::Vst::Definition* ChildDef = ChildNode->AsNullable<Verse::Vst::Definition>())
30     Объявляет — const uLang::CUTF8String* IdentStr = GetIdentifierString(ChildDef->GetOperandLeft());
31     Если (IdentStr && IdentStr->ToStringView() == TargetIdentifier)
33       Если (const Verse::Vst::Node* ValueNode = ChildDef->GetOperandRight())
35         Объявляет — const Verse::Vst::Clause* ValueClause = ValueNode->AsNullable<Verse::Vst::Clause>();
36         Если (!ValueClause->IsEmpty())
38           Если (const Verse::Vst::IntLiteral* IntValueLiteral = ValueClause->GetChildren()[0]->AsNullable<Verse::Vst::IntLiteral>())
40             Объявляет — const Verse::string& IntValue = IntValueLiteral->GetStringValue();
41             Объявляет — long long value = ::strtoll(IntValue.AsCString(), nullptr, 0);
42             Возвращает uLang::TOptional<int64_t>(value)
49 Возвращает uLang::TOptional<int64_t>()
```

<a id="sym-1593358"></a>

## __anone39c1f500111::ExtractAvailableAttribute

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/AvailableAttributeVstFilter.cpp, строка 52 · function

```
bool __anone39c1f500111::ExtractAvailableAttribute(Verse::Vst::TNodePtr<Verse::Vst::Node> DefinitionVstNode,const uLang::SBuildVersionInfo & BuildVersion)
```

AST · строки 52–100

```
55 Если (Verse::Vst::TNodePtr<Verse::Vst::Clause> Aux = DefinitionVstNode->GetAux())
58   Перебор — for (const Verse::Vst::Node* Child : Aux->GetChildren())
60     Если (const Verse::Vst::Clause* ChildClause = Child->AsNullable<Verse::Vst::Clause>())
71       Если (!ChildClause->IsEmpty())
74         Если (const Verse::Vst::Macro* VersionAttribMacro = ChildClause->GetChildren()[0]->AsNullable<Verse::Vst::Macro>())
76           Объявляет — const uLang::CUTF8String* VersionIdentStr = GetIdentifierString(VersionAttribMacro->GetName());
77           Если (VersionIdentStr && VersionIdentStr->ToStringView() == "available")
79             Если (Verse::Vst::Clause* VersionBodyClause = VersionAttribMacro->GetClause(0))
82               Если (uLang::TOptional<int64_t> MinUploadedAtFNVersion = FindIntegerInitValueByName("MinUploadedAtFNVersion", VersionBodyClause))
84                 Если (MinUploadedAtFNVersion.GetValue() > BuildVersion.UploadedAtFNVersion)
87                   Возвращает false
99 Возвращает true
```

<a id="sym-1593359"></a>

## uLang::CAvailableAttributeVstFilter::StaticFilter

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/AvailableAttributeVstFilter.cpp, строка 105 · function

```
void uLang::CAvailableAttributeVstFilter::StaticFilter(const Verse::Vst::TNodeRef<Verse::Vst::Node> & VstNode,const SBuildContext & BuildContext)
```

AST · строки 105–116

```
107 Объявляет — SBuildVersionInfo VersionInfo{ BuildContext._Params._UploadedAtFNVersion };
110 Если (const Verse::Vst::Package* StartPackage = VstNode->GetParentOfType<Verse::Vst::Package>())
112   Записывает в VersionInfo значение { StartPackage->_UploadedAtFNVersion }
115 Вызывает StaticFilterHelper(VstNode, BuildContext, VersionInfo)
```

<a id="sym-1593360"></a>

## uLang::CAvailableAttributeVstFilter::StaticFilterHelper

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/AvailableAttributeVstFilter.cpp, строка 118 · function

```
void uLang::CAvailableAttributeVstFilter::StaticFilterHelper(const Verse::Vst::TNodeRef<Verse::Vst::Node> & VstNode,const SBuildContext & BuildContext,const SBuildVersionInfo & InBuildVersion)
```

AST · строки 118–174

```
123 Объявляет — using namespace Verse::Vst;
125 Объявляет — const SBuildVersionInfo* BuildVersion;
128 Объявляет — SBuildVersionInfo LocalBuildVersion;
129 Если (const Package* VstPackage = VstNode->AsNullable<Package>())
132   Если (VstPackage->_VerseScope == uLang::EVerseScope::PublicUser)
134     Завершает вызов без значения
137   Записывает в LocalBuildVersion.UploadedAtFNVersion значение VstPackage->_UploadedAtFNVersion
139   Записывает в BuildVersion значение &LocalBuildVersion
141 Иначе
144   Записывает в BuildVersion значение &InBuildVersion
149 Если (const Macro* VstMacro = VstNode->AsNullable<Macro>())
151   Если (const Identifier* MacroIdentifier = VstMacro->GetName()->AsNullable<Identifier>())
153     Объявляет — const CUTF8String& VstMacroName = MacroIdentifier->GetSourceText();
154     Если (VstMacroName == "vpackage")
156       Завершает вызов без значения
161 Цикл — for (int32_t NodeChildIndex = 0; NodeChildIndex < VstNode->GetChildCount(); ++NodeChildIndex)
163   Объявляет — TNodeRef<Node> ChildNode = VstNode->GetChildren()[NodeChildIndex];
165   Если (ExtractAvailableAttribute(ChildNode, *BuildVersion))
167     Вызывает StaticFilterHelper(ChildNode, BuildContext, *BuildVersion)
169   Иначе
171     Вызывает ChildNode->RemoveFromParent(NodeChildIndex--)
```

<a id="sym-1593361"></a>

## uLang::CommandLine_Impl::GetCommandLine

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 11 · prototype

```
SCommandLine & uLang::CommandLine_Impl::GetCommandLine()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593363)

<a id="sym-1593362"></a>

## uLang::CommandLine_Impl::ParseCommandLine

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 12 · prototype

```
void uLang::CommandLine_Impl::ParseCommandLine(int ArgC,char * ArgV[],CUTF8String & OutFullCmdLine,TArray<CUTF8String> & OutTokens,TArray<CUTF8String> & OutSwitches)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593364)

<a id="sym-1593363"></a>

## uLang::CommandLine_Impl::GetCommandLine

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 15 · function

```
SCommandLine & uLang::CommandLine_Impl::GetCommandLine()
```

Границы Ctags · строки 15–21

```
17 Объявляет — static SCommandLine CommandLine;
18 Записывает в bInited значение true
20 Возвращает CommandLine
```

<a id="sym-1593364"></a>

## uLang::CommandLine_Impl::ParseCommandLine

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 23 · function

```
void uLang::CommandLine_Impl::ParseCommandLine(int ArgC,char * ArgV[],CUTF8String & OutFullCmdLine,TArray<CUTF8String> & OutTokens,TArray<CUTF8String> & OutSwitches)
```

AST · строки 23–47

```
25 Вызывает OutTokens.Reserve(ArgC - 1)
26 Вызывает OutSwitches.Reserve(ArgC - 1)
28 Объявляет — CUTF8StringBuilder FullCmdLine(ArgV[0]);
31 Цикл — for (int i = 1; i < ArgC; ++i)
33   Объявляет — const char* Arg = ArgV[i];
34   Если (Arg && *Arg == '-')
36     Вызывает OutSwitches.Add(Arg + 1)
38   Иначе
40     Вызывает OutTokens.Add(Arg)
43   Вызывает FullCmdLine.Append(' ').Append(Arg)
46 Записывает в OutFullCmdLine значение FullCmdLine.MoveToString()
```

<a id="sym-1593365"></a>

## uLang::CommandLine::Init

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 49 · function

```
void uLang::CommandLine::Init(int ArgC,char * ArgV[])
```

AST · строки 49–55

```
51 Вызывает ULANG_ENSUREF(!CommandLine_Impl::bInited, "CommandLine has already been initialized.")
53 Объявляет — SCommandLine& CmdLine = CommandLine_Impl::GetCommandLine();
54 Вызывает CommandLine_Impl::ParseCommandLine(ArgC, ArgV, CmdLine._Unparsed, CmdLine._Tokens, CmdLine._Switches)
```

<a id="sym-1593366"></a>

## uLang::CommandLine::Init

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 57 · function

```
void uLang::CommandLine::Init(const SCommandLine & Rhs)
```

AST · строки 57–61

```
59 Вызывает ULANG_ENSUREF(!CommandLine_Impl::bInited, "CommandLine has already been initialized.")
60 Записывает в CommandLine_Impl::GetCommandLine() значение Rhs
```

<a id="sym-1593367"></a>

## uLang::CommandLine::IsSet

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 63 · function

```
bool uLang::CommandLine::IsSet()
```

AST · строки 63–66

```
65 Возвращает CommandLine_Impl::bInited
```

<a id="sym-1593368"></a>

## uLang::CommandLine::Get

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/CommandLine.cpp, строка 68 · function

```
const SCommandLine & uLang::CommandLine::Get()
```

Границы Ctags · строки 68–77

```
70 Объявляет — bool bIsSet = IsSet();
71 Вызывает ULANG_ENSUREF(bIsSet, "CommandLine has not been initialized.")
73 Объявляет — SCommandLine& CommandLine = CommandLine_Impl::GetCommandLine();
74 Записывает в CommandLine_Impl::bInited значение bIsSet
76 Возвращает CommandLine
```

<a id="sym-1593369"></a>

## uLang::Private::CModularFeatureRegistry::Add

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 16 · prototype

```
void uLang::Private::CModularFeatureRegistry::Add(const TSRef<Private::IModularFeature> & NewFeature,const RegistryId FeatureId)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593374)

<a id="sym-1593370"></a>

## uLang::Private::CModularFeatureRegistry::Remove

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 17 · prototype

```
bool uLang::Private::CModularFeatureRegistry::Remove(const TSRef<Private::IModularFeature> & ToRemove)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593375)

<a id="sym-1593371"></a>

## uLang::Private::CModularFeatureRegistry::MergeIn

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 18 · prototype

```
void uLang::Private::CModularFeatureRegistry::MergeIn(const CModularFeatureRegistry & OtherRegistry)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593377)

<a id="sym-1593372"></a>

## uLang::Private::CModularFeatureRegistry::SortDatabase

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 20 · prototype

```
void uLang::Private::CModularFeatureRegistry::SortDatabase()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593378)

<a id="sym-1593373"></a>

## uLang::Private::CModularFeatureRegistry::SRegisteredFeature::SRegisteredFeature

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 25 · function

```
uLang::Private::CModularFeatureRegistry::SRegisteredFeature::SRegisteredFeature(const TSRef<Private::IModularFeature> & InFeature,const RegistryId InRegId,const CSymbolTable & SymTable)
```

AST · строки 25–28

```
26 Инициализирует — : _RegistrySym(SymTable.Get(InRegId)) , _FeatureInst(InFeature)
28 Пустое тело функции.
```

<a id="sym-1593374"></a>

## uLang::Private::CModularFeatureRegistry::Add

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 35 · function

```
void uLang::Private::CModularFeatureRegistry::Add(const TSRef<Private::IModularFeature> & NewFeature,const RegistryId FeatureId)
```

AST · строки 35–39

```
37 Вызывает _Database.Emplace(NewFeature, FeatureId, _Symbols)
38 Вызывает SortDatabase()
```

<a id="sym-1593375"></a>

## uLang::Private::CModularFeatureRegistry::Remove

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 41 · function

```
bool uLang::Private::CModularFeatureRegistry::Remove(const TSRef<Private::IModularFeature> & ToRemove)
```

AST · строки 41–54

```
43 Объявляет — int32_t FoundIndex = _Database.IndexOfByPredicate([&ToRemove](const SRegisteredFeature& Entry) { return Entry._FeatureInst == ToRemove; });
48 Если (FoundIndex != uLang::IndexNone)
50   Вызывает _Database.RemoveAt(FoundIndex)
53 Возвращает (FoundIndex != uLang::IndexNone)
```

<a id="sym-1593376"></a>

## uLang::Private::CModularFeatureRegistry::Remove::__anonc423b4730102

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 44 · function

```
uLang::Private::CModularFeatureRegistry::Remove::__anonc423b4730102(const SRegisteredFeature& Entry)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&ToRemove]
45 Возвращает Entry._FeatureInst == ToRemove
```

<a id="sym-1593377"></a>

## uLang::Private::CModularFeatureRegistry::MergeIn

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 56 · function

```
void uLang::Private::CModularFeatureRegistry::MergeIn(const CModularFeatureRegistry & OtherRegistry)
```

AST · строки 56–67

```
58 Вызывает _Database.Reserve(_Database.Num() + OtherRegistry._Database.Num())
59 Перебор — for (const SRegisteredFeature& OtherFeature : OtherRegistry._Database)
61   Объявляет — CSymbol FixupSymbol = OtherFeature._RegistrySym;
62   Вызывает _Symbols.ReAdd(FixupSymbol)
64   Вызывает _Database.Emplace(OtherFeature._FeatureInst, FixupSymbol.GetId(), _Symbols)
66 Вызывает SortDatabase()
```

<a id="sym-1593378"></a>

## uLang::Private::CModularFeatureRegistry::SortDatabase

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 69 · function

```
void uLang::Private::CModularFeatureRegistry::SortDatabase()
```

AST · строки 69–81

```
72 Объявляет — auto FeatureSort = [](const SRegisteredFeature& Lhs, const SRegisteredFeature& Rhs)->bool { if (Lhs._RegistrySym == Rhs._RegistrySym) { return Lhs._FeatureInst->GetPriority() > Rhs._FeatureInst->GetPriority(); } return Lhs._RegistrySym > Rhs._RegistrySym; };
80 Вызывает _Database.Sort(FeatureSort)
```

<a id="sym-1593379"></a>

## uLang::Private::CModularFeatureRegistry::SortDatabase::__anonc423b4730202

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 73 · function

```
bool uLang::Private::CModularFeatureRegistry::SortDatabase::__anonc423b4730202(const SRegisteredFeature& Lhs, const SRegisteredFeature& Rhs)
```

Лямбда AST · строки 73–79

```
72 Захват лямбды — []
74 Если (Lhs._RegistrySym == Rhs._RegistrySym)
76   Возвращает Lhs._FeatureInst->GetPriority() > Rhs._FeatureInst->GetPriority()
78 Возвращает Lhs._RegistrySym > Rhs._RegistrySym
```

<a id="sym-1593380"></a>

## uLang::Private_ModularFeatureManagerImpl::GetMaybeRegistry

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 88 · function

```
TOptional<TSRef<Private::CModularFeatureRegistry>> & uLang::Private_ModularFeatureManagerImpl::GetMaybeRegistry()
```

Границы Ctags · строки 88–92

```
90 Объявляет — static TOptional<TSRef<Private::CModularFeatureRegistry>> FeatureRegistry;
91 Возвращает FeatureRegistry
```

<a id="sym-1593381"></a>

## uLang::Private_ModularFeatureManagerImpl::GetRegistryRef

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 94 · function

```
const TSRef<Private::CModularFeatureRegistry> & uLang::Private_ModularFeatureManagerImpl::GetRegistryRef()
```

Границы Ctags · строки 94–102

```
96 Объявляет — TOptional<TSRef<Private::CModularFeatureRegistry>>& MaybeRegistry = GetMaybeRegistry();
97 Если (!MaybeRegistry.IsSet())
99   Вызывает MaybeRegistry.Emplace(TSRef<Private::CModularFeatureRegistry>::New())
101 Возвращает MaybeRegistry.GetValue()
```

<a id="sym-1593382"></a>

## uLang::Private_ModularFeatureManagerImpl::SFindFeatureFunctor::SFindFeatureFunctor

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 106 · function

```
uLang::Private_ModularFeatureManagerImpl::SFindFeatureFunctor::SFindFeatureFunctor(Private::RegistryId InFeatureId)
```

AST · строки 106–106

```
106 Инициализирует — : _FeatureId(InFeatureId)
106 Пустое тело функции.
```

<a id="sym-1593383"></a>

## uLang::Private_ModularFeatureManagerImpl::SFindFeatureFunctor::operator ()

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 108 · function

```
bool uLang::Private_ModularFeatureManagerImpl::SFindFeatureFunctor::operator ()(const Private::CModularFeatureRegistry::SRegisteredFeature & Entry) const
```

AST · строки 108–111

```
110 Возвращает Entry._RegistrySym.GetId() == _FeatureId
```

<a id="sym-1593384"></a>

## uLang::Private::CModularFeatureRegistrar::GetRegistry

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 118 · function

```
const TSRef<Private::IModularFeatureRegistry> & uLang::Private::CModularFeatureRegistrar::GetRegistry()
```

Границы Ctags · строки 118–121

```
120 Возвращает Private_ModularFeatureManagerImpl::GetRegistryRef().As<Private::IModularFeatureRegistry>()
```

<a id="sym-1593385"></a>

## uLang::Private::CModularFeatureRegistrar::SetRegistry

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 123 · function

```
void uLang::Private::CModularFeatureRegistrar::SetRegistry(const TSRef<IModularFeatureRegistry> & InRegistry)
```

Границы Ctags · строки 123–136

```
126 Объявляет — const TSRef<CModularFeatureRegistry>& NewRegistry = InRegistry.As<CModularFeatureRegistry>();
128 Объявляет — using namespace Private_ModularFeatureManagerImpl;
130 Объявляет — TOptional<TSRef<CModularFeatureRegistry>>& CurrentRegistry = GetMaybeRegistry();
131 Если (CurrentRegistry.IsSet())
133   Вызывает NewRegistry->MergeIn(**CurrentRegistry)
135 Записывает в CurrentRegistry значение NewRegistry
```

<a id="sym-1593386"></a>

## uLang::Private::CModularFeatureRegistrar::Register

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 138 · function

```
void uLang::Private::CModularFeatureRegistrar::Register(const TSRef<IModularFeature> & NewModularFeature,const RegistryId FeatureId)
```

Границы Ctags · строки 138–142

```
140 Объявляет — const TSRef<Private::CModularFeatureRegistry>& Registry = Private_ModularFeatureManagerImpl::GetRegistryRef();
141 Вызывает Registry->Add(NewModularFeature, FeatureId)
```

<a id="sym-1593387"></a>

## uLang::Private::CModularFeatureRegistrar::Unregister

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 144 · function

```
bool uLang::Private::CModularFeatureRegistrar::Unregister(const TSRef<IModularFeature> & ModularFeature)
```

Границы Ctags · строки 144–148

```
146 Объявляет — const TSRef<Private::CModularFeatureRegistry>& Registry = Private_ModularFeatureManagerImpl::GetRegistryRef();
147 Возвращает Registry->Remove(ModularFeature)
```

<a id="sym-1593388"></a>

## uLang::Private::CModularFeatureRegistrar::GetRegistryId

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 150 · function

```
Private::RegistryId uLang::Private::CModularFeatureRegistrar::GetRegistryId(const char * FeatureName)
```

Границы Ctags · строки 150–154

```
152 Объявляет — const TSRef<Private::CModularFeatureRegistry>& Registry = Private_ModularFeatureManagerImpl::GetRegistryRef();
153 Возвращает Registry->_Symbols.AddChecked(FeatureName).GetId()
```

<a id="sym-1593389"></a>

## uLang::Private::GetModularFeatureCount

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 156 · function

```
int32_t uLang::Private::GetModularFeatureCount(const RegistryId FeatureId)
```

AST · строки 156–173

```
158 Объявляет — using namespace Private_ModularFeatureManagerImpl;
159 Объявляет — const TSRef<Private::CModularFeatureRegistry>& Registry = GetRegistryRef();
161 Объявляет — int32_t Count = 0;
163 Объявляет — const int32_t FeatureOffset = Registry->_Database.IndexOfByPredicate(SFindFeatureFunctor(FeatureId));
164 Если (FeatureOffset >= 0)
166   Цикл — for (Count = 1; Registry->_Database.IsValidIndex(FeatureOffset + Count) && Registry->_Database[FeatureOffset + Count]._RegistrySym.GetId() == FeatureId;)
168     Операция — ++Count
172 Возвращает Count
```

<a id="sym-1593390"></a>

## uLang::Private::GetModularFeature

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ModularFeatureManager.cpp, строка 175 · function

```
TSPtr<Private::IModularFeature> uLang::Private::GetModularFeature(const RegistryId FeatureId,const int32_t Index)
```

AST · строки 175–193

```
177 Объявляет — using namespace Private_ModularFeatureManagerImpl;
178 Объявляет — const TSRef<Private::CModularFeatureRegistry>& Registry = GetRegistryRef();
180 Объявляет — const int32_t FeatureOffset = Registry->_Database.IndexOfByPredicate(SFindFeatureFunctor(FeatureId));
181 Если (FeatureOffset >= 0)
183   Если (Registry->_Database.IsValidIndex(FeatureOffset + Index))
185     Объявляет — const Private::CModularFeatureRegistry::SRegisteredFeature& RegisteredFeature = Registry->_Database[FeatureOffset + Index];
186     Если (RegisteredFeature._RegistrySym.GetId() == FeatureId)
188       Возвращает RegisteredFeature._FeatureInst
192 Возвращает TSPtr<Private::IModularFeature>()
```

<a id="sym-1593391"></a>

## uLang::MakeNewSemanticProgram

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 9 · function

```
TSRef<CSemanticProgram> uLang::MakeNewSemanticProgram()
```

AST · строки 9–15

```
11 Объявляет — const auto NewSemanticProgram = TSRef<CSemanticProgram>::New();
12 Вызывает NewSemanticProgram->Initialize()
13 Вызывает NewSemanticProgram->PopulateCoreAPI()
14 Возвращает NewSemanticProgram
```

<a id="sym-1593392"></a>

## uLang::MakeToolchainParams

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 17 · function

```
SToolchainParams uLang::MakeToolchainParams(const SToolchainOverrides & ToolchainOverrides)
```

AST · строки 17–191

```
19 Объявляет — SToolchainParams ToolchainParams;
23 Если (ToolchainOverrides.PreParseInjections.IsSet())
25   Записывает в ToolchainParams.LayerInjections._PreParseInjections значение *ToolchainOverrides.PreParseInjections
27 Иначе
29   Записывает в ToolchainParams.LayerInjections._PreParseInjections значение GetModularFeaturesOfType<IPreParseInjection>()
34 Если (ToolchainOverrides.Parser.IsSet())
36   Если (ToolchainOverrides.Parser->IsValid())
38     Записывает в ToolchainParams.Parser значение ToolchainOverrides.Parser->AsRef()
41 Иначе
43   Записывает в ToolchainParams.Parser значение GetModularFeature<IParserPass>()
48 Если (ToolchainOverrides.PostParseInjections.IsSet())
50   Записывает в ToolchainParams.LayerInjections._PostParseInjections значение *ToolchainOverrides.PostParseInjections
52 Иначе
54   Записывает в ToolchainParams.LayerInjections._PostParseInjections значение GetModularFeaturesOfType<IPostParseInjection>()
59 Если (ToolchainOverrides.PostVstFilters.IsSet())
61   Записывает в ToolchainParams.PostVstFilters значение *ToolchainOverrides.PostVstFilters
63 Иначе
65   Записывает в ToolchainParams.PostVstFilters значение GetModularFeaturesOfType<IPostVstFilter>()
70 Если (ToolchainOverrides.PreSemAnalysisInjections.IsSet())
72   Записывает в ToolchainParams.LayerInjections._PreSemAnalysisInjections значение *ToolchainOverrides.PreSemAnalysisInjections
74 Иначе
76   Записывает в ToolchainParams.LayerInjections._PreSemAnalysisInjections значение GetModularFeaturesOfType<IPreSemAnalysisInjection>()
81 Если (ToolchainOverrides.SemanticAnalyzer.IsSet())
83   Если (ToolchainOverrides.SemanticAnalyzer->IsValid())
85     Записывает в ToolchainParams.SemanticAnalyzer значение ToolchainOverrides.SemanticAnalyzer->AsRef()
88 Иначе
90   Записывает в ToolchainParams.SemanticAnalyzer значение GetModularFeature<ISemanticAnalyzerPass>()
95 Если (ToolchainOverrides.IntraSemAnalysisInjections.IsSet())
97   Записывает в ToolchainParams.LayerInjections._IntraSemAnalysisInjections значение *ToolchainOverrides.IntraSemAnalysisInjections
99 Иначе
101   Записывает в ToolchainParams.LayerInjections._IntraSemAnalysisInjections значение GetModularFeaturesOfType<IIntraSemAnalysisInjection>()
106 Если (ToolchainOverrides.PostSemAnalysisInjections.IsSet())
108   Записывает в ToolchainParams.LayerInjections._PostSemAnalysisInjections значение *ToolchainOverrides.PostSemAnalysisInjections
110 Иначе
112   Записывает в ToolchainParams.LayerInjections._PostSemAnalysisInjections значение GetModularFeaturesOfType<IPostSemAnalysisInjection>()
117 Если (ToolchainOverrides.PostSemanticAnalysisFilters.IsSet())
119   Записывает в ToolchainParams.PostSemanticAnalysisFilters значение *ToolchainOverrides.PostSemanticAnalysisFilters
121 Иначе
123   Записывает в ToolchainParams.PostSemanticAnalysisFilters значение GetModularFeaturesOfType<IPostSemanticAnalysisFilter>()
128 Если (ToolchainOverrides.PostIrFilters.IsSet())
130   Записывает в ToolchainParams.PostIrFilters значение *ToolchainOverrides.PostIrFilters
132 Иначе
134   Записывает в ToolchainParams.PostIrFilters значение GetModularFeaturesOfType<IPostIrFilter>()
139 Если (ToolchainOverrides.PreTranslateInjections.IsSet())
141   Записывает в ToolchainParams.LayerInjections._PreTranslateInjections значение *ToolchainOverrides.PreTranslateInjections
143 Иначе
145   Записывает в ToolchainParams.LayerInjections._PreTranslateInjections значение GetModularFeaturesOfType<IPreTranslateInjection>()
150 Если (ToolchainOverrides.PreLinkInjections.IsSet())
152   Записывает в ToolchainParams.LayerInjections._PreLinkInjections значение *ToolchainOverrides.PreLinkInjections
154 Иначе
156   Записывает в ToolchainParams.LayerInjections._PreLinkInjections значение GetModularFeaturesOfType<IPreLinkInjection>()
161 Если (ToolchainOverrides.PostLinkInjections.IsSet())
163   Записывает в ToolchainParams.LayerInjections._PostLinkInjections значение *ToolchainOverrides.PostLinkInjections
165 Иначе
167   Записывает в ToolchainParams.LayerInjections._PostLinkInjections значение GetModularFeaturesOfType<IPostLinkInjection>()
173 Записывает в ToolchainParams.IrGenerator значение GetModularFeature<IIrGeneratorPass>()
178 Если (ToolchainOverrides.Assembler.IsSet())
180   Если (ToolchainOverrides.Assembler->IsValid())
182     Записывает в ToolchainParams.Assembler значение ToolchainOverrides.Assembler->AsRef()
185 Иначе
187   Записывает в ToolchainParams.Assembler значение GetModularFeature<IAssemblerPass>()
190 Возвращает ToolchainParams
```

<a id="sym-1593393"></a>

## uLang::CProgramBuildManager::CProgramBuildManager

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 193 · function

```
uLang::CProgramBuildManager::CProgramBuildManager(const SBuildManagerParams & Params)
```

AST · строки 193–198

```
194 Инициализирует — : _Toolchain(CreateToolchain(MakeToolchainParams(Params._ToolchainOverrides))) , _ProgramContext(Params._ExistingProgram.IsValid() ? Params._ExistingProgram.AsRef() : MakeNewSemanticProgram()) , _SourceProject(TSRef<CSourceProject>::New("ProgramBuildManager"))
197 Пустое тело функции.
```

<a id="sym-1593394"></a>

## uLang::CProgramBuildManager::BuildProject

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 200 · function

```
SBuildResults uLang::CProgramBuildManager::BuildProject(const CSourceProject & SourceProject,const SBuildContext & BuildContext)
```

Возвращает результат _Toolchain->BuildProject с аргументами SourceProject, BuildContext, _ProgramContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает _Toolchain->BuildProject(SourceProject, BuildContext, _ProgramContext)
```

<a id="sym-1593395"></a>

## uLang::CProgramBuildManager::ParseSnippet

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 205 · function

```
ECompilerResult uLang::CProgramBuildManager::ParseSnippet(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & OutVst,const CUTF8String & TextSnippet,const SBuildContext & BuildContext)
```

Возвращает результат _Toolchain->ParseSnippet с аргументами OutVst, TextSnippet, BuildContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает _Toolchain->ParseSnippet(OutVst, TextSnippet, BuildContext)
```

<a id="sym-1593396"></a>

## uLang::CProgramBuildManager::SemanticAnalyzeVst

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 210 · function

```
ECompilerResult uLang::CProgramBuildManager::SemanticAnalyzeVst(TOptional<TSRef<CSemanticProgram>> & OutProgram,const Verse::Vst::TNodeRef<Verse::Vst::Project> & Vst,const SBuildContext & BuildContext)
```

Возвращает результат _Toolchain->SemanticAnalyzeVst с аргументами OutProgram, Vst, BuildContext, _ProgramContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает _Toolchain->SemanticAnalyzeVst(OutProgram, Vst, BuildContext, _ProgramContext)
```

<a id="sym-1593397"></a>

## uLang::CProgramBuildManager::IrGenerateProgram

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 215 · function

```
ECompilerResult uLang::CProgramBuildManager::IrGenerateProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext)
```

Возвращает результат _Toolchain->IrGenerateProgram с аргументами Program, BuildContext, _ProgramContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает _Toolchain->IrGenerateProgram(Program, BuildContext, _ProgramContext)
```

<a id="sym-1593398"></a>

## uLang::CProgramBuildManager::AssembleProgram

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 220 · function

```
ECompilerResult uLang::CProgramBuildManager::AssembleProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext)
```

Возвращает результат _Toolchain->AssembleProgram с аргументами Program, BuildContext, _ProgramContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает _Toolchain->AssembleProgram(Program, BuildContext, _ProgramContext)
```

<a id="sym-1593399"></a>

## uLang::CProgramBuildManager::Link

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 225 · function

```
ELinkerResult uLang::CProgramBuildManager::Link(const SBuildContext & BuildContext)
```

Возвращает результат _Toolchain->Link с аргументами BuildContext, _ProgramContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает _Toolchain->Link(BuildContext, _ProgramContext)
```

<a id="sym-1593400"></a>

## uLang::CProgramBuildManager::~CProgramBuildManager

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 230 · function

```
uLang::CProgramBuildManager::~CProgramBuildManager()
```

AST · строки 230–232

```
231 Пустое тело функции.
```

<a id="sym-1593401"></a>

## uLang::CProgramBuildManager::SetSourceProject

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 234 · function

```
void uLang::CProgramBuildManager::SetSourceProject(const TSRef<CSourceProject> & Project)
```

Выполняет присваивание _SourceProject из Project. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в _SourceProject значение Project
```

<a id="sym-1593402"></a>

## uLang::CProgramBuildManager::AddSourceSnippet

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 239 · function

```
void uLang::CProgramBuildManager::AddSourceSnippet(const TSRef<ISourceSnippet> & Snippet,const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

Передаёт управление _SourceProject->AddSnippet с аргументами Snippet, PackageName, PackageVersePath. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает _SourceProject->AddSnippet(Snippet, PackageName, PackageVersePath)
```

<a id="sym-1593403"></a>

## uLang::CProgramBuildManager::RemoveSourceSnippet

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 244 · function

```
void uLang::CProgramBuildManager::RemoveSourceSnippet(const TSRef<ISourceSnippet> & Snippet)
```

Передаёт управление _SourceProject->RemoveSnippet с аргументами Snippet. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает _SourceProject->RemoveSnippet(Snippet)
```

<a id="sym-1593404"></a>

## uLang::CProgramBuildManager::FindOrAddSourcePackage

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 249 · function

```
const CSourceProject::SPackage & uLang::CProgramBuildManager::FindOrAddSourcePackage(const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

Возвращает результат _SourceProject->FindOrAddPackage с аргументами PackageName, PackageVersePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 249–252

```
251 Возвращает _SourceProject->FindOrAddPackage(PackageName, PackageVersePath)
```

<a id="sym-1593405"></a>

## uLang::CProgramBuildManager::ResetSemanticProgram

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 254 · function

```
void uLang::CProgramBuildManager::ResetSemanticProgram()
```

AST · строки 254–257

```
256 Записывает в _ProgramContext значение SProgramContext(MakeNewSemanticProgram())
```

<a id="sym-1593406"></a>

## uLang::CProgramBuildManager::EnablePackageUsage

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 259 · function

```
void uLang::CProgramBuildManager::EnablePackageUsage(bool bEnable)
```

Выполняет присваивание bEnablePackageUsage из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в bEnablePackageUsage значение bEnable
```

<a id="sym-1593407"></a>

## uLang::CProgramBuildManager::Build

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/ProgramBuildManager.cpp, строка 264 · function

```
SBuildResults uLang::CProgramBuildManager::Build(const SBuildParams & Params,TSRef<CDiagnostics> Diagnostics)
```

AST · строки 264–281

```
266 Объявляет — SBuildContext BuildContext(Diagnostics);
267 Записывает в BuildContext._Params значение Params
268 Если (bEnablePackageUsage)
270   Вызывает BuildContext._PackageUsage.SetNew()
273 Вызывает ResetSemanticProgram()
277 Объявляет — SBuildResults Results = _Toolchain->BuildProject(*_SourceProject, BuildContext, _ProgramContext);
279 Записывает в _PackageUsage значение Move(BuildContext._PackageUsage)
280 Возвращает Results
```

<a id="sym-1593408"></a>

## uLang::Private_ToolchainImpl::InvokeApiInjections

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 22 · function

```
bool uLang::Private_ToolchainImpl::InvokeApiInjections(const TSRefArray<InjectionType> & ToolchainInjections,const TSRefArray<InjectionType> & BuildInjections,const SBuildContext & BuildContext,ArgsType &&...Args)
```

AST · строки 22–42

```
24 Объявляет — bool bHalt = false;
25 Перебор — for (const TSRef<InjectionType>& Injection : ToolchainInjections)
27   Записывает в bHalt значение Injection->Ingest(uLang::ForwardArg<ArgsType>(Args)..., BuildContext)
28   Если (bHalt)
30     Выходит из ближайшего цикла или switch — break;
33 Перебор — for (const TSRef<InjectionType>& Injection : BuildInjections)
35   Записывает в bHalt значение Injection->Ingest(uLang::ForwardArg<ArgsType>(Args)..., BuildContext)
36   Если (bHalt)
38     Выходит из ближайшего цикла или switch — break;
41 Возвращает bHalt
```

<a id="sym-1593409"></a>

## uLang::Private_ToolchainImpl::RunCompilerPrePass

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 45 · function

```
ECompilerResult uLang::Private_ToolchainImpl::RunCompilerPrePass(TOptional<TSRef<PassType>> Pass,const TSRefArray<InjectionType> & ToolchainInjections,const TSRefArray<InjectionType> & BuildInjections,const SBuildContext & BuildContext,ArgsType &&...Args)
```

AST · строки 45–58

```
47 Объявляет — ECompilerResult Result = ECompilerResult::Compile_NoOp;
48 Если (InvokeApiInjections(ToolchainInjections, BuildInjections, BuildContext, uLang::ForwardArg<ArgsType>(Args)...))
50   Записывает в Result значение ECompilerResult::Compile_SkippedByInjection
52 Иначе
52   Если (!Pass.IsSet())
54     Записывает в Result значение ECompilerResult::Compile_SkippedByEmptyPass
57 Возвращает Result
```

<a id="sym-1593410"></a>

## uLang::Private_ToolchainImpl::HackVerseVMFilterInternal

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 61 · function

```
void uLang::Private_ToolchainImpl::HackVerseVMFilterInternal(const Verse::Vst::TNodeRef<Verse::Vst::Node> & Vst,const SBuildContext & BuildContext)
```

AST · строки 61–154

```
63 Объявляет — using namespace Verse::Vst;
65 Цикл — for (int32_t TopLevelChildIndex = 0; TopLevelChildIndex < Vst->GetChildCount(); ++TopLevelChildIndex)
67   Объявляет — TNodeRef<Node> TopLevelNode = Vst->GetChildren()[TopLevelChildIndex];
69   Вызывает HackVerseVMFilterInternal(TopLevelNode, BuildContext)
71   Если (TopLevelNode->IsA<Macro>())
73     Объявляет — Macro& MacroNode = TopLevelNode->As<Macro>();
75     Если (const Identifier* MacroIdentifier = MacroNode.GetName()->AsNullable<Identifier>())
77       Объявляет — const CUTF8String& MacroName = MacroIdentifier->GetSourceText();
79       Объявляет — const bool bBPOnly = (MacroName == "bp_vm_only" || MacroName == "verse_vm_todo");
80       Объявляет — const bool bVMOnly = (MacroName == "verse_vm_only");
81       Объявляет — const bool bULExclude = (MacroName == "strict_only");
82       Объявляет — const bool bULOnly = (MacroName == "lenient_only");
83       Объявляет — const bool bAQExclude = (MacroName == "auto_qualify_todo");
84       Если (bBPOnly || bVMOnly || bULExclude || bULOnly || bAQExclude)
86         Если (MacroNode.GetChildCount() != 2)
88           Вызывает BuildContext._Diagnostics->AppendGlitch( SGlitchResult(EDiagnostic::ErrSemantic_Internal, CUTF8String("'%s' macro must have exactly 1 clause.", *MacroName)), SGlitchLocus(&MacroNode))
92           Переходит к следующей итерации — continue;
94         Если (MacroNode.GetClause(0)->GetTag<vsyntax::res_t>() != vsyntax::res_none)
96           Вызывает BuildContext._Diagnostics->AppendGlitch( SGlitchResult(EDiagnostic::ErrSemantic_Internal, CUTF8String("'%s' macro clause must not be preceded by a keyword.", *MacroName)), SGlitchLocus(MacroNode.GetClause(0)))
100           Переходит к следующей итерации — continue;
103         Вызывает TopLevelNode->RemoveFromParent(TopLevelChildIndex--)
105         Объявляет — auto ShouldInclude = [&] { if (MacroNode.GetClause(0)->GetChildCount() == 0) { return false; } if (bBPOnly && BuildContext._Params._TargetVM != SBuildParams::EWhichVM::BPVM) { return false; } if (bVMOnly && BuildContext._Params._TargetVM != SBuildParams::EWhichVM::VerseVM) { return false; } if (bULExclude && BuildContext._Params._bUObjectLeniency) { return false; } if (bULOnly && !BuildContext._Params._bUObjectLeniency) { return false; } if (bAQExclude && BuildContext._Params._bQualifyIdentifiers) { return false; } return true; };
137         Если (ShouldInclude())
140           Объявляет — NodeArray ClauseChildren = MacroNode.GetClause(0)->TakeChildren();
142           Вызывает ClauseChildren[0]->SetNumNewLinesBefore(ClauseChildren[0]->NumNewLinesBefore() + MacroNode.NumNewLinesBefore())
143           Вызывает ClauseChildren[ClauseChildren.Num() - 1]->SetNumNewLinesAfter(ClauseChildren[ClauseChildren.Num() - 1]->NumNewLinesAfter() + MacroNode.NumNewLinesAfter())
144           Вызывает Vst->AccessChildren().Reserve(Vst->GetChildCount() + ClauseChildren.Num())
145           Перебор — for (const TNodeRef<Node>& Child : ClauseChildren)
147             Вызывает Vst->AppendChildAt(Child, ++TopLevelChildIndex)
```

<a id="sym-1593411"></a>

## uLang::Private_ToolchainImpl::HackVerseVMFilterInternal::__anon26e71d190102

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 105 · function

```
uLang::Private_ToolchainImpl::HackVerseVMFilterInternal::__anon26e71d190102
```

Лямбда AST · строки 105–135

```
105 Захват лямбды — [&]
106 Если (MacroNode.GetClause(0)->GetChildCount() == 0)
108   Возвращает false
111 Если (bBPOnly && BuildContext._Params._TargetVM != SBuildParams::EWhichVM::BPVM)
113   Возвращает false
115 Если (bVMOnly && BuildContext._Params._TargetVM != SBuildParams::EWhichVM::VerseVM)
117   Возвращает false
120 Если (bULExclude && BuildContext._Params._bUObjectLeniency)
122   Возвращает false
124 Если (bULOnly && !BuildContext._Params._bUObjectLeniency)
126   Возвращает false
129 Если (bAQExclude && BuildContext._Params._bQualifyIdentifiers)
131   Возвращает false
134 Возвращает true
```

<a id="sym-1593412"></a>

## uLang::Private_ToolchainImpl::HackVerseVMFilter

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 157 · function

```
void uLang::Private_ToolchainImpl::HackVerseVMFilter(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & Vst,const SBuildContext & BuildContext)
```

Передаёт управление HackVerseVMFilterInternal с аргументами Vst, BuildContext. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает HackVerseVMFilterInternal(Vst, BuildContext)
```

<a id="sym-1593413"></a>

## uLang::CreateToolchain

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 166 · function

```
TSRef<CToolchain> uLang::CreateToolchain(const SToolchainParams & Params)
```

AST · строки 166–169

```
168 Возвращает TSRef<CToolchain>::New(Params)
```

<a id="sym-1593414"></a>

## uLang::SBuildResults::HasFailure

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 171 · function

```
bool uLang::SBuildResults::HasFailure() const
```

AST · строки 171–174

```
173 Возвращает _IOErrorsFound || IsCompileFailure(_CompilerResult) || (_LinkerResult == ELinkerResult::Link_Failure)
```

<a id="sym-1593415"></a>

## uLang::SBuildResults::operator |=

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 176 · function

```
SBuildResults & uLang::SBuildResults::operator |=(const SBuildResults & Other)
```

Границы Ctags · строки 176–184

```
178 Обновляет _CompilerResult операцией |= с Other._CompilerResult
179 Если (_LinkerResult == ELinkerResult::Link_Success || Other._LinkerResult == ELinkerResult::Link_Failure)
181   Записывает в _LinkerResult значение Other._LinkerResult
183 Возвращает *this
```

<a id="sym-1593416"></a>

## uLang::Private::CaselessLessThan

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 188 · function

```
bool uLang::Private::CaselessLessThan(const CUTF8String & Lhs,const CUTF8String & Rhs)
```

AST · строки 188–200

```
190 Цикл — for (int32_t Index = 0; Index < Lhs.ByteLen() && Index < Rhs.ByteLen(); ++Index)
192   Объявляет — UTF8Char UnitA = CUnicode::ToLower_ASCII(Lhs[Index]);
193   Объявляет — UTF8Char UnitB = CUnicode::ToLower_ASCII(Rhs[Index]);
194   Если (UnitA != UnitB)
196     Возвращает UnitA < UnitB
199 Возвращает Lhs.ByteLen() < Rhs.ByteLen()
```

<a id="sym-1593417"></a>

## uLang::CToolchain::CToolchain

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 206 · function

```
uLang::CToolchain::CToolchain(const SToolchainParams & Params)
```

AST · строки 206–209

```
207 Инициализирует — : _Params(Params)
208 Пустое тело функции.
```

<a id="sym-1593418"></a>

## uLang::CToolchain::FillInVst

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 211 · function

```
void uLang::CToolchain::FillInVst(Verse::Vst::Project * VstProject,SBuildResults & BuildResults,const CSourceProject & SourceProject,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 211–376

```
213 Объявляет — using namespace Private_ToolchainImpl;
215 Объявляет — TSPtr<CDiagnostics> SnippetDiagnostics = TSPtr<CDiagnostics>::New();
218 Перебор — for (const CSourceProject::SPackage& Package : SourceProject._Packages)
220   Объявляет — Verse::Vst::TNodeRef<Verse::Vst::Package> VstPackage = Verse::Vst::TNodeRef<Verse::Vst::Package>::New(Package._Package->GetName());
221   Объявляет — const CSourcePackage::SSettings& PackageSettings = Package._Package->GetSettings();
222   Записывает в VstPackage->_DirPath значение Package._Package->GetDirPath()
223   Записывает в VstPackage->_FilePath значение Package._Package->GetFilePath()
224   Записывает в VstPackage->_VersePath значение PackageSettings._VersePath
225   Записывает в VstPackage->_DependencyPackages значение PackageSettings._DependencyPackages
226   Записывает в VstPackage->_VniDestDir значение PackageSettings._VniDestDir
227   Записывает в VstPackage->_Role значение PackageSettings._Role
228   Записывает в VstPackage->_VerseScope значение PackageSettings._VerseScope
229   Записывает в VstPackage->_bTreatModulesAsImplicit значение PackageSettings._bTreatModulesAsImplicit
230   Записывает в VstPackage->_UploadedAtFNVersion значение PackageSettings.GetUploadedAtFNVersion(BuildContext._Params._UploadedAtFNVersion)
231   Записывает в VstPackage->_VerseVersion значение PackageSettings._VerseVersion
232   Записывает в VstPackage->_bAllowExperimental значение PackageSettings._bAllowExperimental
233   Записывает в VstPackage->_bEnableSceneGraph значение PackageSettings._bEnableSceneGraph
234   Записывает в VstPackage->_bEnableSceneGraphAnimation значение PackageSettings._bEnableSceneGraphAnimation
235   Если (VstPackage->_FilePath.IsFilled())
237     Вызывает VstPackage->SetWhence(Verse::SLocus(0, 0, 0, 0))
239   Вызывает VstPackage->AccessChildren().Reserve(Package._Package->_RootModule->_Submodules.Num())
240   Вызывает VstProject->AppendChild(VstPackage)
243   Объявляет — auto ProcessSnippet = [this, &BuildContext, &BuildResults, &SnippetDiagnostics](const TSRef<ISourceSnippet>& SourceSnippet, const Verse::Vst::TNodeRef<Verse::Vst::Node>& ParentVstNode, const uint32_t VerseVersion, const uint32_t UploadedAtFNVersion) { // Do we have a ready-made Vst snippet? const uLang::CUTF8String SourceSnippetPath = SourceSnippet->GetPath(); const uLang::CUTF8String* Source = _PathToSource ? _PathToSource->Find(SourceSnippetPath) : nullptr; TOptional<Verse::Vst::TNodeRef<Verse::Vst::Snippet>> VstSnippet = SourceSnippet->GetVst(); if (VstSnippet.GetResult() == EResult::Error) { BuildContext._Diagnostics->AppendGlitch({ uLang::EDiagnostic::ErrSystem_CannotReadVst, uLang::CUTF8String("Error getting Vst contents of snippet `%s`.", *SourceSnippetPath) }); BuildResults._IOErrorsFound = true; } else { // If we have a valid cached VST, then we can just clone it and skip the file-parse // We should still call the post-parse API injection in case someone is depending on that. if (!Source && BuildContext.bCloneValidSnippetVsts && VstSnippet && SourceSnippet->IsSnippetValid(*VstSnippet->Get())) { Verse::Vst::TNodeRef<Verse::Vst::Snippet> ClonedSnippet = (*VstSnippet)->CloneNode().As<Verse::Vst::Snippet>(); SourceSnippet->SetVst(ClonedSnippet); ParentVstNode->AppendChild(ClonedSnippet); // Temporarily swap diagnostics so each snippet sees a clean diagnostics object // In this case, we're only concerned about the API injections seeing the clean slate
                    Swap(*BuildContext._Diagnostics, *SnippetDiagnostics);

                    // Not a real result, but we want to pretend we've put this through the parser SBuildResults SnippetBuildResults; if (InvokeApiInjections(_Params.LayerInjections._PostParseInjections, BuildContext._AddedInjections._PostParseInjections, BuildContext, ClonedSnippet)) { SnippetBuildResults._CompilerResult = ECompilerResult::Compile_SkippedByInjection; } BuildResults |= SnippetBuildResults; // Swap back diagnostics and merge glitches Swap(*BuildContext._Diagnostics, *SnippetDiagnostics); BuildContext._Diagnostics->Append(Move(*SnippetDiagnostics)); } else { // Generate Vst from text TOptional<CUTF8String> Text = Source ? TOptional<CUTF8String>(*Source) : SourceSnippet->GetText(); if (Text) { SBuildResults SnippetBuildResults; // Temporarily swap diagnostics so each snippet sees a clean diagnostics object Swap(*BuildContext._Diagnostics, *SnippetDiagnostics); Verse::Vst::TNodeRef<Verse::Vst::Snippet> Snippet = Verse::Vst::TNodeRef<Verse::Vst::Snippet>::New(SourceSnippetPath); Snippet->_SnippetVersion = SourceSnippet->GetSourceVersion(); VstSnippet.Emplace(Snippet); SourceSnippet->SetVst(Snippet); ParentVstNode->AppendChild(*VstSnippet); SnippetBuildResults._CompilerResult = ParseSnippet(*VstSnippet, *Text, BuildContext, VerseVersion, UploadedAtFNVersion); BuildResults |= SnippetBuildResults; // Swap back diagnostics and merge glitches Swap(*BuildContext._Diagnostics, *SnippetDiagnostics); BuildContext._Diagnostics->Append(Move(*SnippetDiagnostics)); } else { ULANG_ENSUREF(Text.GetResult() != EResult::Unspecified, "ISourceSnippet has neither text nor Vst."); BuildContext._Diagnostics->AppendGlitch({ uLang::EDiagnostic::ErrSystem_CannotReadText, uLang::CUTF8String("Error getting text contents of snippet `%s`.", *SourceSnippet->GetPath()) }); BuildResults._IOErrorsFound = true; } } } };
321   Если (VstPackage->_Role == ExternalPackageRole && Package._Package->_Digest.IsSet())
324     Вызывает ProcessSnippet(Package._Package->_Digest->_Snippet, VstPackage, Package._Package->_Digest->_EffectiveVerseVersion, VstPackage->_UploadedAtFNVersion)
328     Вызывает VstPackage->_VerseVersion.Emplace(Package._Package->_Digest->_EffectiveVerseVersion)
330   Иначе
332     Объявляет — const bool bSortFiles = VerseFN::UploadedAtFNVersion::SortSourceFilesLexicographically(VstPackage->_UploadedAtFNVersion);
333     Объявляет — const bool bSortSubmodules = VerseFN::UploadedAtFNVersion::SortSourceSubmodulesLexicographically(VstPackage->_UploadedAtFNVersion);
336     Объявляет — auto ProcessModule = [&ProcessSnippet, bSortFiles, bSortSubmodules, &VstPackage](const CSourceModule& SourceModule, const Verse::Vst::TNodeRef<Verse::Vst::Node>& VstModule, auto& ProcessModule) -> void { // Ensure a consistent order for files within the module, which are not added in any particular order. // This makes the few remaining order-dependent behaviors in the compiler deterministic. // ASCII-case-insensitive lexicographic ordering is close to the typical NTFS ordering that many // source files are gathered with. (The asset registry typically reverses this order.) TSRefArray<ISourceSnippet> SortedSnippets = SourceModule._SourceSnippets; if (bSortFiles) { SortedSnippets.Sort([](ISourceSnippet* A, ISourceSnippet* B) { return Private::CaselessLessThan(A->GetPath(), B->GetPath()); }); } // Process source snippets for (const TSRef<ISourceSnippet>& SourceSnippet : SortedSnippets) { ProcessSnippet(SourceSnippet, VstModule, VstPackage->_VerseVersion.Get(Verse::Version::Default), VstPackage->_UploadedAtFNVersion); } TSRefArray<CSourceModule> SortedSubmodules = SourceModule._Submodules; if (bSortSubmodules) { SortedSubmodules.Sort([](CSourceModule* A, CSourceModule* B) { return Private::CaselessLessThan(A->GetFilePath(), B->GetFilePath()); }); } // And recurse into submodules VstModule->AccessChildren().Reserve(SortedSubmodules.Num()); for (const TSRef<CSourceModule>& Submodule : SortedSubmodules) { // Create VST node equivalent for the submodule Verse::Vst::TNodeRef<Verse::Vst::Module> VstSubmodule = Verse::Vst::TNodeRef<Verse::Vst::Module>::New(Submodule->GetName()); VstSubmodule->_FilePath = Submodule->GetFilePath(); VstModule->AppendChild(VstSubmodule); // And recursively process it ProcessModule(*Submodule, VstSubmodule, ProcessModule); } };
373     Вызывает ProcessModule(*Package._Package->_RootModule, VstPackage, ProcessModule)
```

<a id="sym-1593419"></a>

## uLang::CToolchain::FillInVst::__anon26e71d190202

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 244 · function

```
uLang::CToolchain::FillInVst::__anon26e71d190202(const TSRef<ISourceSnippet>& SourceSnippet, const Verse::Vst::TNodeRef<Verse::Vst::Node>& ParentVstNode, const uint32_t VerseVersion, const uint32_t UploadedAtFNVersion)
```

Лямбда AST · строки 244–318

```
243 Захват лямбды — [this, &BuildContext, &BuildResults, &SnippetDiagnostics]
246 Объявляет — const uLang::CUTF8String SourceSnippetPath = SourceSnippet->GetPath();
247 Объявляет — const uLang::CUTF8String* Source = _PathToSource ? _PathToSource->Find(SourceSnippetPath) : nullptr;
249 Объявляет — TOptional<Verse::Vst::TNodeRef<Verse::Vst::Snippet>> VstSnippet = SourceSnippet->GetVst();
250 Если (VstSnippet.GetResult() == EResult::Error)
252   Вызывает BuildContext._Diagnostics->AppendGlitch({ uLang::EDiagnostic::ErrSystem_CannotReadVst, uLang::CUTF8String("Error getting Vst contents of snippet `%s`.", *SourceSnippetPath) })
255   Записывает в BuildResults._IOErrorsFound значение true
257 Иначе
261   Если (!Source && BuildContext.bCloneValidSnippetVsts && VstSnippet && SourceSnippet->IsSnippetValid(*VstSnippet->Get()))
263     Объявляет — Verse::Vst::TNodeRef<Verse::Vst::Snippet> ClonedSnippet = (*VstSnippet)->CloneNode().As<Verse::Vst::Snippet>();
264     Вызывает SourceSnippet->SetVst(ClonedSnippet)
265     Вызывает ParentVstNode->AppendChild(ClonedSnippet)
269     Вызывает Swap(*BuildContext._Diagnostics, *SnippetDiagnostics)
272     Объявляет — SBuildResults SnippetBuildResults;
274     Если (InvokeApiInjections(_Params.LayerInjections._PostParseInjections, BuildContext._AddedInjections._PostParseInjections, BuildContext, ClonedSnippet))
276       Записывает в SnippetBuildResults._CompilerResult значение ECompilerResult::Compile_SkippedByInjection
278     Обновляет BuildResults операцией |= с SnippetBuildResults
281     Вызывает Swap(*BuildContext._Diagnostics, *SnippetDiagnostics)
282     Вызывает BuildContext._Diagnostics->Append(Move(*SnippetDiagnostics))
284   Иначе
287     Объявляет — TOptional<CUTF8String> Text = Source ? TOptional<CUTF8String>(*Source) : SourceSnippet->GetText();
288     Если (Text)
290       Объявляет — SBuildResults SnippetBuildResults;
293       Вызывает Swap(*BuildContext._Diagnostics, *SnippetDiagnostics)
295       Объявляет — Verse::Vst::TNodeRef<Verse::Vst::Snippet> Snippet = Verse::Vst::TNodeRef<Verse::Vst::Snippet>::New(SourceSnippetPath);
296       Записывает в Snippet->_SnippetVersion значение SourceSnippet->GetSourceVersion()
297       Вызывает VstSnippet.Emplace(Snippet)
298       Вызывает SourceSnippet->SetVst(Snippet)
299       Вызывает ParentVstNode->AppendChild(*VstSnippet)
300       Записывает в SnippetBuildResults._CompilerResult значение ParseSnippet(*VstSnippet, *Text, BuildContext, VerseVersion, UploadedAtFNVersion)
301       Обновляет BuildResults операцией |= с SnippetBuildResults
304       Вызывает Swap(*BuildContext._Diagnostics, *SnippetDiagnostics)
305       Вызывает BuildContext._Diagnostics->Append(Move(*SnippetDiagnostics))
307     Иначе
309       Вызывает ULANG_ENSUREF(Text.GetResult() != EResult::Unspecified, "ISourceSnippet has neither text nor Vst.")
311       Вызывает BuildContext._Diagnostics->AppendGlitch({ uLang::EDiagnostic::ErrSystem_CannotReadText, uLang::CUTF8String("Error getting text contents of snippet `%s`.", *SourceSnippet->GetPath()) })
314       Записывает в BuildResults._IOErrorsFound значение true
```

<a id="sym-1593420"></a>

## uLang::CToolchain::FillInVst::__anon26e71d190302

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 337 · function

```
void uLang::CToolchain::FillInVst::__anon26e71d190302(const CSourceModule& SourceModule, const Verse::Vst::TNodeRef<Verse::Vst::Node>& VstModule, auto& ProcessModule)
```

Лямбда AST · строки 337–371

```
336 Захват лямбды — [&ProcessSnippet, bSortFiles, bSortSubmodules, &VstPackage]
342 Объявляет — TSRefArray<ISourceSnippet> SortedSnippets = SourceModule._SourceSnippets;
343 Если (bSortFiles)
345   Вызывает SortedSnippets.Sort([](ISourceSnippet* A, ISourceSnippet* B) { return Private::CaselessLessThan(A->GetPath(), B->GetPath()); })
349 Перебор — for (const TSRef<ISourceSnippet>& SourceSnippet : SortedSnippets)
351   Вызывает ProcessSnippet(SourceSnippet, VstModule, VstPackage->_VerseVersion.Get(Verse::Version::Default), VstPackage->_UploadedAtFNVersion)
354 Объявляет — TSRefArray<CSourceModule> SortedSubmodules = SourceModule._Submodules;
355 Если (bSortSubmodules)
357   Вызывает SortedSubmodules.Sort([](CSourceModule* A, CSourceModule* B) { return Private::CaselessLessThan(A->GetFilePath(), B->GetFilePath()); })
361 Вызывает VstModule->AccessChildren().Reserve(SortedSubmodules.Num())
362 Перебор — for (const TSRef<CSourceModule>& Submodule : SortedSubmodules)
365   Объявляет — Verse::Vst::TNodeRef<Verse::Vst::Module> VstSubmodule = Verse::Vst::TNodeRef<Verse::Vst::Module>::New(Submodule->GetName());
366   Записывает в VstSubmodule->_FilePath значение Submodule->GetFilePath()
367   Вызывает VstModule->AppendChild(VstSubmodule)
369   Вызывает ProcessModule(*Submodule, VstSubmodule, ProcessModule)
```

<a id="sym-1593421"></a>

## uLang::CToolchain::FillInVst::__anon26e71d190302::__anon26e71d190402

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 345 · function

```
uLang::CToolchain::FillInVst::__anon26e71d190302::__anon26e71d190402(ISourceSnippet* A, ISourceSnippet* B)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — []
345 Возвращает Private::CaselessLessThan(A->GetPath(), B->GetPath())
```

<a id="sym-1593422"></a>

## uLang::CToolchain::FillInVst::__anon26e71d190302::__anon26e71d190502

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 357 · function

```
uLang::CToolchain::FillInVst::__anon26e71d190302::__anon26e71d190502(CSourceModule* A, CSourceModule* B)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — []
357 Возвращает Private::CaselessLessThan(A->GetFilePath(), B->GetFilePath())
```

<a id="sym-1593423"></a>

## uLang::CToolchain::BuildProject

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 378 · function

```
SBuildResults uLang::CToolchain::BuildProject(const CSourceProject & SourceProject,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 378–546

```
380 Объявляет — CFloatStateSaveRestore FloatStateScopeGuard;
382 Объявляет — SBuildResults BuildResults;
384 Объявляет — Verse::Vst::TNodeRef<Verse::Vst::Project> VstProject = Verse::Vst::TNodeRef<Verse::Vst::Project>::New(SourceProject.GetName());
385 Записывает в VstProject->_FilePath значение SourceProject.GetFilePath()
386 Вызывает VstProject->AccessChildren().Reserve(SourceProject._Packages.Num())
387 Записывает в _ProjectVst значение VstProject
389 Вызывает BuildContext._Diagnostics->BeginPhase(EBuildPhase::Parse)
390 Вызывает FillInVst(VstProject.Get(), BuildResults, SourceProject, BuildContext, ProgramContext)
391 Вызывает BuildContext._Diagnostics->EndPhase(EBuildPhase::Parse)
393 Если (!BuildResults.HasFailure())
395   Если (BuildContext._Params._bQualifyIdentifiers)
399     Объявляет — bool OriginalValue = BuildContext._Params._bSemanticAnalysisOnly;
400     Записывает в const_cast<SBuildContext&>(BuildContext)._Params._bSemanticAnalysisOnly значение true
401     Объявляет — const auto PreQualifySemanticProgram = TSRef<CSemanticProgram>::New();
402     Вызывает PreQualifySemanticProgram->Initialize()
403     Вызывает PreQualifySemanticProgram->PopulateCoreAPI()
404     Объявляет — SProgramContext PreQualifyProgramContext(PreQualifySemanticProgram);
406     Обновляет BuildResults._CompilerResult операцией |= с CompileVst(VstProject, BuildContext, PreQualifyProgramContext)
407     Записывает в const_cast<SBuildContext&>(BuildContext)._Params._bSemanticAnalysisOnly значение OriginalValue
409     Если (!BuildResults.HasFailure())
412       Перебор — for (Verse::Vst::TNodeRef<Verse::Vst::Node>& Child : VstProject->AccessChildren())
414         Объявляет — const TArray<Verse::Vst::TNodeRef<Verse::Vst::Node>> FailedIdentification = QualifyAllAnalyzedIdentifiers(BuildContext._Params._bVerbose, PreQualifyProgramContext._Program, Child);
415         Если (FailedIdentification.Num() != 0)
417           Ветка препроцессора — #if 1
418             Вызывает BuildContext._Diagnostics->AppendGlitch( SGlitchResult(EDiagnostic::WarnSemantic_StricterErrorCheck, CUTF8String("Found %d not qualified identifiers", FailedIdentification.Num())), SGlitchLocus(FailedIdentification[0]))
422             Ветка препроцессора — #else
424               Перебор — for (Verse::Vst::TNodeRef<Verse::Vst::Node> VstNode : FailedIdentification)
426                 Объявляет — Verse::Vst::CAtom* Atom = VstNode.As<Verse::Vst::CAtom>();
427                 Вызывает BuildContext._Diagnostics->AppendGlitch( SGlitchResult(EDiagnostic::WarnSemantic_StricterErrorCheck, CUTF8String("Not qualified: %s", Atom ? Atom->GetSourceCStr() : "(unknown source)")), SGlitchLocus(VstNode))
437       Объявляет — TGuardValue<uLang::TMap<uLang::CUTF8String, uLang::CUTF8String>*> GuardPath(_PathToSource, _PathToSource);
438       Объявляет — uLang::TMap<uLang::CUTF8String, uLang::CUTF8String> PathToSource;
439       Если (!_PathToSource)
441         Записывает в _PathToSource значение &PathToSource
443       Перебор — for (const Verse::Vst::TNodeRef<Verse::Vst::Node>& Child : VstProject->GetChildren())
445         Если (Child->IsA<Verse::Vst::Package>())
447           Перебор — for (const Verse::Vst::TNodeRef<Verse::Vst::Node>& Descendant : Child->GetChildren())
449             Объявляет — const uLang::CUTF8String PrettyPrintedDescendant = Verse::PrintVst(Descendant);
451             Объявляет — CUTF8StringView Path = Descendant->IsA<Verse::Vst::Snippet>() ? Descendant->As<Verse::Vst::Snippet>().GetSnippetPath().ToStringView() : Descendant->IsA<Verse::Vst::Module>() ? Descendant->As<Verse::Vst::Module>()._FilePath.ToStringView() : CUTF8StringView("");
458             Если (BuildContext._Params._bPrintQualifiedCode)
461               Объявляет — const char* str = PrettyPrintedDescendant.AsCString();
462               Объявляет — CUTF8StringBuilder WithLineNumbers;
463               Объявляет — int Line = 1;
464               Цикл — for (int Ix = 0; str[Ix]; )
465                 Объявляет — int PrevIx = Ix;
466                 Цикл с условием — while (str[Ix] && str[Ix] != '\n')
466                   Операция — ++Ix
467                 Вызывает WithLineNumbers.Append(CUTF8String("%8d:", Line))
468                 Операция — Line++
469                 Вызывает WithLineNumbers.Append(CUTF8StringView(str + PrevIx, Ix - PrevIx))
470                 Вызывает WithLineNumbers.Append(str[Ix] == '\n' ? "\n" : "!!no eol!!\n")
471                 Если (str[Ix])
471                   Операция — ++Ix
474               Если (Descendant->IsA<Verse::Vst::Snippet>())
476                 Вызывает ULANG_LOGF(Display, "# Qualified snippet:\n# %s\n# pretty-printed as:\n%s", Descendant->As<Verse::Vst::Snippet>().GetSnippetPath().AsCString(), WithLineNumbers.AsCString())
481               Иначе
481                 Если (Descendant->IsA<Verse::Vst::Module>())
483                   Вызывает ULANG_LOGF(Display, "# Qualified module: %s (%s : %s)\n# pretty-printed as:\n%s\n\n", Descendant->As<Verse::Vst::Module>()._Name.AsCString(), Descendant->As<Verse::Vst::Module>()._FilePath.AsCString(), Descendant->As<Verse::Vst::Module>().GetSnippetPath().AsCString(), WithLineNumbers.AsCString())
490                 Иначе
492                   Вызывает ULANG_LOGF(Error, "Unexpected node type in VST package generated: %s, expected a " "snippet/module instead.", Descendant->GetElementName())
498             Если (Path.IsFilled())
500               Записывает в (*_PathToSource)[Path] значение PrettyPrintedDescendant
502             Иначе
504               Вызывает ULANG_LOGF(Error, "Unexpected node type in VST package generated: %s, expected a " "module/snippet instead.", Descendant->GetElementName())
514       Записывает в VstProject значение Verse::Vst::TNodeRef<Verse::Vst::Project>::New(SourceProject.GetName())
515       Записывает в VstProject->_FilePath значение SourceProject.GetFilePath()
516       Вызывает VstProject->AccessChildren().Reserve(SourceProject._Packages.Num())
517       Записывает в _ProjectVst значение VstProject
518       Записывает в const_cast<SBuildContext&>(BuildContext)._Params._bQualifyIdentifiers значение false
519       Вызывает BuildContext._Diagnostics->BeginPhase(EBuildPhase::Parse)
520       Вызывает FillInVst(VstProject.Get(), BuildResults, SourceProject, BuildContext, PreQualifyProgramContext)
521       Вызывает BuildContext._Diagnostics->EndPhase(EBuildPhase::Parse)
522       Записывает в const_cast<SBuildContext&>(BuildContext)._Params._bQualifyIdentifiers значение true
528 Если (!BuildResults.HasFailure())
530   Объявляет — bool OriginalValue = BuildContext._Params._bQualifyIdentifiers;
532   Записывает в const_cast<SBuildContext&>(BuildContext)._Params._bQualifyIdentifiers значение false
533   Обновляет BuildResults._CompilerResult операцией |= с CompileVst(VstProject, BuildContext, ProgramContext)
534   Записывает в const_cast<SBuildContext&>(BuildContext)._Params._bQualifyIdentifiers значение OriginalValue
536   Если (!IsAbortedCompile(BuildResults._CompilerResult) && !BuildContext._Params._bSemanticAnalysisOnly && BuildContext._Params._LinkType != SBuildParams::ELinkParam::Skip)
538     Вызывает BuildContext._Diagnostics->BeginPhase(EBuildPhase::Link)
539     Записывает в BuildResults._LinkerResult значение Link(BuildContext, ProgramContext)
540     Вызывает BuildContext._Diagnostics->EndPhase(EBuildPhase::Link)
542     Записывает в BuildResults._Statistics значение BuildContext._Diagnostics->GetStatistics()
545 Возвращает BuildResults
```

<a id="sym-1593424"></a>

## uLang::CToolchain::ParseSnippet

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 548 · function

```
ECompilerResult uLang::CToolchain::ParseSnippet(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & OutVst,const CUTF8String & TextSnippet,const SBuildContext & BuildContext,const uint32_t VerseVersion,const uint32_t UploadedAtFNVersion)
```

AST · строки 548–593

```
554 Объявляет — using namespace Private_ToolchainImpl;
555 Объявляет — CFloatStateSaveRestore FloatStateScopeGuard;
556 Объявляет — ECompilerResult Result = RunCompilerPrePass(_Params.Parser, _Params.LayerInjections._PreParseInjections, BuildContext._AddedInjections._PreParseInjections, BuildContext, TextSnippet);
558 Если (!IsAbortedCompile(Result))
560   Вызывает (*_Params.Parser)->ProcessSnippet(OutVst, TextSnippet, BuildContext, VerseVersion, UploadedAtFNVersion)
561   Обновляет Result операцией |= с ECompilerResult::Compile_RanSyntaxPass
563   Если (!BuildContext._Diagnostics->HasErrors())
566     Объявляет — const Verse::Vst::Package* SnippetPackage = OutVst->GetParentOfType<Verse::Vst::Package>();
568     Если (SnippetPackage && SnippetPackage->_VerseScope != uLang::EVerseScope::PublicUser)
571       Вызывает Private_ToolchainImpl::HackVerseVMFilter(OutVst, BuildContext)
574     Перебор — for (const TSRef<IPostVstFilter>& VstFilter : _Params.PostVstFilters)
576       Вызывает VstFilter->Filter(OutVst, BuildContext)
581   Если (BuildContext._Diagnostics->HasErrors())
583     Обновляет Result операцией |= с ECompilerResult::Compile_SyntaxError
586   Если (!IsAbortedCompile(Result) && InvokeApiInjections(_Params.LayerInjections._PostParseInjections, BuildContext._AddedInjections._PostParseInjections, BuildContext, OutVst))
588     Обновляет Result операцией |= с ECompilerResult::Compile_SkippedByInjection
592 Возвращает Result
```

<a id="sym-1593425"></a>

## uLang::CToolchain::CompileVst

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 595 · function

```
ECompilerResult uLang::CToolchain::CompileVst(const Verse::Vst::TNodeRef<Verse::Vst::Project> & Vst,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 595–629

```
597 Объявляет — CFloatStateSaveRestore FloatStateScopeGuard;
598 Объявляет — TOptional<TSRef<CSemanticProgram>> Program;
600 Вызывает BuildContext._Diagnostics->BeginPhase(EBuildPhase::SemanticAnalysis)
601 Объявляет — ECompilerResult Result = SemanticAnalyzeVst(Program, Vst, BuildContext, ProgramContext);
602 Вызывает BuildContext._Diagnostics->EndPhase(EBuildPhase::SemanticAnalysis)
604 Если (!BuildContext._Params._bSemanticAnalysisOnly)
606   Вызывает BuildContext._Diagnostics->BeginPhase(EBuildPhase::Localization)
607   Если (!IsAbortedCompile(Result))
609     Обновляет Result операцией |= с ExtractLocalization(*Program, BuildContext, ProgramContext)
611   Вызывает BuildContext._Diagnostics->EndPhase(EBuildPhase::Localization)
613   Вызывает BuildContext._Diagnostics->BeginPhase(EBuildPhase::IrGeneration)
614   Если (!IsAbortedCompile(Result))
616     Обновляет Result операцией |= с IrGenerateProgram(*Program, BuildContext, ProgramContext)
618   Вызывает BuildContext._Diagnostics->EndPhase(EBuildPhase::IrGeneration)
620   Вызывает BuildContext._Diagnostics->BeginPhase(EBuildPhase::CodeGen)
621   Если (!IsAbortedCompile(Result))
623     Обновляет Result операцией |= с AssembleProgram(*Program, BuildContext, ProgramContext)
625   Вызывает BuildContext._Diagnostics->EndPhase(EBuildPhase::CodeGen)
628 Возвращает Result
```

<a id="sym-1593426"></a>

## uLang::CToolchain::SemanticAnalyzeVst

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 631 · function

```
ECompilerResult uLang::CToolchain::SemanticAnalyzeVst(TOptional<TSRef<CSemanticProgram>> & OutProgram,const Verse::Vst::TNodeRef<Verse::Vst::Project> & Vst,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 631–678

```
633 Объявляет — using namespace Private_ToolchainImpl;
634 Объявляет — CFloatStateSaveRestore FloatStateScopeGuard;
636 Объявляет — ECompilerResult Result = RunCompilerPrePass(_Params.SemanticAnalyzer, _Params.LayerInjections._PreSemAnalysisInjections, BuildContext._AddedInjections._PreSemAnalysisInjections, BuildContext, Vst, ProgramContext);
638 Если (!IsAbortedCompile(Result))
640   Объявляет — TSRef<ISemanticAnalyzerPass> SemanticAnalyzer = *_Params.SemanticAnalyzer;
641   Вызывает SemanticAnalyzer->Initialize(BuildContext, ProgramContext)
642   Объявляет — SIntraSemInjectArgs SemaInjectionArgs(ProgramContext._Program);
643   Цикл — for (ESemanticPass SemaPass = ESemanticPass::SemanticPass__MinValid; SemaPass <= ESemanticPass::SemanticPass__MaxValid; SemaPass = ESemanticPass(int32_t(SemaPass) + 1))
647     Записывает в OutProgram значение SemanticAnalyzer->ProcessVst(*Vst, static_cast<ESemanticPass>(SemaPass))
648     Записывает в SemaInjectionArgs._InjectionPass значение static_cast<ESemanticPass>(SemaPass)
649     Если (InvokeApiInjections(_Params.LayerInjections._IntraSemAnalysisInjections, BuildContext._AddedInjections._IntraSemAnalysisInjections, BuildContext, SemaInjectionArgs, ProgramContext))
651       Обновляет Result операцией |= с ECompilerResult::Compile_SkippedByInjection
652       Выходит из ближайшего цикла или switch — break;
655   Вызывает SemanticAnalyzer->CleanUp()
657   Обновляет Result операцией |= с ECompilerResult::Compile_RanSemanticPass
659   Если (!BuildContext._Diagnostics->HasErrors() && OutProgram.IsSet())
661     Перебор — for (const TSRef<IPostSemanticAnalysisFilter>& PostSemanticAnalysisFilter : _Params.PostSemanticAnalysisFilters)
663       Вызывает PostSemanticAnalysisFilter->FilterAst(*OutProgram, Vst, BuildContext, ProgramContext)
666   Иначе
668     Обновляет Result операцией |= с ECompilerResult::Compile_SemanticError
672 Если (!IsAbortedCompile(Result) && InvokeApiInjections(_Params.LayerInjections._PostSemAnalysisInjections, BuildContext._AddedInjections._PostSemAnalysisInjections, BuildContext, *OutProgram, ProgramContext))
674   Обновляет Result операцией |= с ECompilerResult::Compile_SkippedByInjection
677 Возвращает Result
```

<a id="sym-1593427"></a>

## uLang::CToolchain::ExtractLocalization

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 680 · function

```
ECompilerResult uLang::CToolchain::ExtractLocalization(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 680–685

```
682 Объявляет — FVerseLocalizationGen Gen;
683 Вызывает Gen(*Program, *BuildContext._Diagnostics, _LocalizationInfo, _StringInfo)
684 Возвращает ECompilerResult::Compile_RanLocalizationPass
```

<a id="sym-1593428"></a>

## uLang::CToolchain::TakeLocalizationInfo

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 687 · function

```
TArray<FSolLocalizationInfo> uLang::CToolchain::TakeLocalizationInfo()
```

Возвращает результат Move с аргументами _LocalizationInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает Move(_LocalizationInfo)
```

<a id="sym-1593429"></a>

## uLang::CToolchain::TakeStringInfo

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 692 · function

```
TArray<FSolLocalizationInfo> uLang::CToolchain::TakeStringInfo()
```

Возвращает результат Move с аргументами _StringInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает Move(_StringInfo)
```

<a id="sym-1593430"></a>

## uLang::CToolchain::SetPathToSource

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 697 · function

```
void uLang::CToolchain::SetPathToSource(uLang::TMap<uLang::CUTF8String,uLang::CUTF8String> * PathToSource)
```

Выполняет присваивание _PathToSource из PathToSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 697–700

```
699 Записывает в _PathToSource значение PathToSource
```

<a id="sym-1593431"></a>

## uLang::CToolchain::IrGenerateProgram

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 702 · function

```
ECompilerResult uLang::CToolchain::IrGenerateProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 702–725

```
704 Объявляет — using namespace Private_ToolchainImpl;
705 Объявляет — CFloatStateSaveRestore FloatStateScopeGuard;
707 Объявляет — TSRef<IIrGeneratorPass> IrGenerator = *_Params.IrGenerator;
708 Вызывает IrGenerator->Initialize(BuildContext, ProgramContext)
709 Вызывает IrGenerator->ProcessAst()
710 Вызывает IrGenerator->CleanUp()
712 Объявляет — ECompilerResult Result = ECompilerResult::Compile_RanIrPass;
713 Если (!BuildContext._Diagnostics->HasErrors())
715   Перебор — for (const TSRef<IPostIrFilter>& PostIrFilter : _Params.PostIrFilters)
717     Вызывает PostIrFilter->FilterIr(Program, BuildContext, ProgramContext)
720 Иначе
722   Обновляет Result операцией |= с ECompilerResult::Compile_IrError
724 Возвращает Result
```

<a id="sym-1593432"></a>

## uLang::CToolchain::AssembleProgram

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 727 · function

```
ECompilerResult uLang::CToolchain::AssembleProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 727–745

```
729 Объявляет — using namespace Private_ToolchainImpl;
730 Объявляет — CFloatStateSaveRestore FloatStateScopeGuard;
732 Объявляет — ECompilerResult Result = RunCompilerPrePass(_Params.Assembler, _Params.LayerInjections._PreTranslateInjections, BuildContext._AddedInjections._PreTranslateInjections, BuildContext, Program, ProgramContext);
733 Если (!IsAbortedCompile(Result))
735   Вызывает (*_Params.Assembler)->TranslateExpressions(Program, BuildContext, ProgramContext)
736   Обновляет Result операцией |= с ECompilerResult::Compile_RanCodeGenPass
738   Если (BuildContext._Diagnostics->HasErrors())
740     Обновляет Result операцией |= с ECompilerResult::Compile_CodeGenError
744 Возвращает Result
```

<a id="sym-1593433"></a>

## uLang::CToolchain::Link

Source/Runtime/VerseCompiler/Private/uLang/Toolchain/Toolchain.cpp, строка 747 · function

```
ELinkerResult uLang::CToolchain::Link(const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 747–771

```
749 Объявляет — CFloatStateSaveRestore FloatStateScopeGuard;
750 Объявляет — ELinkerResult Result = ELinkerResult::Link_Success;
751 Если (Private_ToolchainImpl::InvokeApiInjections(_Params.LayerInjections._PreLinkInjections, BuildContext._AddedInjections._PreLinkInjections, BuildContext, ProgramContext))
753   Записывает в Result значение ELinkerResult::Link_Skipped_ByInjection
755 Иначе
755   Если (!_Params.Assembler.IsSet())
757     Записывает в Result значение ELinkerResult::Link_Skipped_ByEmptyPass
760 Если (!Result)
762   Записывает в Result значение (*_Params.Assembler)->Link(BuildContext, ProgramContext)
765 Если (!Result && Private_ToolchainImpl::InvokeApiInjections(_Params.LayerInjections._PostLinkInjections, BuildContext._AddedInjections._PostLinkInjections, BuildContext, ProgramContext))
767   Записывает в Result значение ELinkerResult::Link_Skipped_ByInjection
770 Возвращает Result
```

<a id="sym-1593434"></a>

## __anon3cda86900111::Private::FImpl::FImpl

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 23 · function

```
__anon3cda86900111::Private::FImpl::FImpl(const uLang::CSemanticProgram & Program,uLang::CDiagnostics & Diagnostics,uLang::TArray<uLang::FSolLocalizationInfo> & LocalizationInfo,uLang::TArray<uLang::FSolLocalizationInfo> & StringInfo)
```

AST · строки 23–32

```
27 Инициализирует — : Program(Program) , Diagnostics(Diagnostics) , LocalizationInfo(LocalizationInfo) , StringInfo(StringInfo)
31 Пустое тело функции.
```

<a id="sym-1593435"></a>

## __anon3cda86900111::Private::FImpl::ScrapeProgram

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 34 · function

```
void __anon3cda86900111::Private::FImpl::ScrapeProgram()
```

Передаёт управление Visit с аргументами *Program._AstProject. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Visit(*Program._AstProject)
```

<a id="sym-1593436"></a>

## __anon3cda86900111::Private::FImpl::AppendGlitch

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 41 · function

```
void __anon3cda86900111::Private::FImpl::AppendGlitch(const uLang::CAstNode & AstNode,ResultArgsType &&...ResultArgs)
```

AST · строки 41–59

```
43 Объявляет — uLang::SGlitchResult Glitch(uLang::ForwardArg<ResultArgsType>(ResultArgs)...);
44 Если (AstNode.GetNodeType() == uLang::Cases<uLang::EAstNodeType::Context_Package, uLang::EAstNodeType::Definition_Module> && (!AstNode.GetMappedVstNode() || !AstNode.GetMappedVstNode()->Whence().IsValid()))
47   Вызывает Diagnostics.AppendGlitch(uLang::Move(Glitch), uLang::SGlitchLocus())
49 Иначе
51   Вызывает ULANG_ASSERTF( AstNode.GetMappedVstNode() && AstNode.GetMappedVstNode()->Whence().IsValid(), "Expected valid whence for node used as glitch locus on %s id:%i - %s", AstNode.GetErrorDesc().AsCString(), uLang::GetDiagnosticInfo(Glitch._Id).ReferenceCode, Glitch._Message.AsCString())
57   Вызывает Diagnostics.AppendGlitch(uLang::Move(Glitch), uLang::SGlitchLocus(&AstNode))
```

<a id="sym-1593437"></a>

## __anon3cda86900111::Private::FImpl::ScrapeString

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 62 · function

```
void __anon3cda86900111::Private::FImpl::ScrapeString(const uLang::CExprString & StringAst)
```

AST · строки 62–66

```
64 Объявляет — uLang::SGlitchLocus GlitchLocus(&StringAst);
65 Вызывает StringInfo.Emplace(StringAst._String, GlitchLocus.AsFormattedString())
```

<a id="sym-1593438"></a>

## __anon3cda86900111::Private::FImpl::ScrapeLocalization

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 69 · function

```
void __anon3cda86900111::Private::FImpl::ScrapeLocalization(const uLang::CExprDefinition & DefinitionAst)
```

AST · строки 69–180

```
71 Объявляет — uLang::TSPtr<uLang::CExpressionBase> Value = DefinitionAst.Value();
72 Если (!Value)
82   Завершает вызов без значения
85 Если (Value->GetNodeType() == uLang::EAstNodeType::External)
87   Завершает вызов без значения
89 Если (Value->GetNodeType() != uLang::EAstNodeType::Invoke_Type)
91   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "Expected a type invocation here.")
95   Завершает вызов без значения
98 Записывает в Value значение static_cast<uLang::CExprInvokeType&>(*Value)._Argument
100 Если (Value->GetNodeType() != uLang::EAstNodeType::Invoke_Invocation)
102   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "Expected an invocation for localization.")
106   Завершает вызов без значения
109 Объявляет — uLang::CExprInvocation& Invocation = static_cast<uLang::CExprInvocation&>(*Value);
111 Если (!Invocation.GetArgument())
113   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "No arguments for localization.")
117   Завершает вызов без значения
120 Если (Invocation.GetArgument()->GetNodeType() != uLang::EAstNodeType::Invoke_MakeTuple)
122   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "Expected a tuple for localization,")
126   Завершает вызов без значения
129 Объявляет — uLang::CExprMakeTuple& MakeTuple = static_cast<uLang::CExprMakeTuple&>(*Invocation.GetArgument());
131 Если (MakeTuple.SubExprNum() < 2)
133   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "Too few arguments for localization")
137   Завершает вызов без значения
140 Если (!MakeTuple.GetSubExprs()[0])
142   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "No path for localization.")
146   Завершает вызов без значения
149 Если (MakeTuple.GetSubExprs()[0]->GetNodeType() != uLang::EAstNodeType::Literal_String)
151   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "Localization path must be a string at this point.")
155   Завершает вызов без значения
157 Объявляет — const uLang::CUTF8String& Path = static_cast<uLang::CExprString&>(*MakeTuple.GetSubExprs()[0])._String;
159 Если (!MakeTuple.GetSubExprs()[0])
161   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "No default for localization.")
165   Завершает вызов без значения
168 Если (MakeTuple.GetSubExprs()[1]->GetNodeType() != uLang::EAstNodeType::Literal_String)
170   Вызывает AppendGlitch( DefinitionAst, uLang::EDiagnostic::ErrSyntax_InternalError, "Localization default must be a string.")
174   Завершает вызов без значения
176 Объявляет — const uLang::CUTF8String& Default = static_cast<uLang::CExprString&>(*MakeTuple.GetSubExprs()[1])._String;
178 Объявляет — uLang::SGlitchLocus GlitchLocus(&DefinitionAst);
179 Вызывает LocalizationInfo.Emplace(Path, Default, GlitchLocus.AsFormattedString())
```

<a id="sym-1593439"></a>

## __anon3cda86900111::Private::FImpl::Visit

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 183 · function

```
void __anon3cda86900111::Private::FImpl::Visit(uLang::CAstNode & Node)
```

AST · строки 183–207

```
185 Объявляет — const uLang::EAstNodeType NodeType = Node.GetNodeType();
186 Если (NodeType == uLang::EAstNodeType::Definition_Function)
188   Объявляет — uLang::CExprFunctionDefinition& Function = static_cast<uLang::CExprFunctionDefinition&>(Node);
189   Если (Function._Function->HasAttributeClass(Program._localizes, Program))
191     Вызывает ScrapeLocalization(Function)
194 Иначе
194   Если (NodeType == uLang::EAstNodeType::Definition_Data)
196     Объявляет — uLang::CExprDataDefinition& DataDefAst = static_cast<uLang::CExprDataDefinition&>(Node);
197     Если (DataDefAst._DataMember->HasAttributeClass(Program._localizes, Program))
199       Вызывает ScrapeLocalization(DataDefAst)
202   Иначе
202     Если (NodeType == uLang::EAstNodeType::Literal_String)
204       Вызывает ScrapeString(static_cast<uLang::CExprString&>(Node))
206 Вызывает Node.VisitChildren(*this)
```

<a id="sym-1593440"></a>

## __anon3cda86900111::Private::FImpl::Visit

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 209 · function

```
void __anon3cda86900111::Private::FImpl::Visit(const char * FieldName,uLang::CAstNode & AstNode)
```

Передаёт управление Visit с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает Visit(AstNode)
```

<a id="sym-1593441"></a>

## __anon3cda86900111::Private::FImpl::VisitElement

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 210 · function

```
void __anon3cda86900111::Private::FImpl::VisitElement(uLang::CAstNode & AstNode)
```

Передаёт управление Visit с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает Visit(AstNode)
```

<a id="sym-1593442"></a>

## uLang::FVerseLocalizationGen::operator ()

Source/Runtime/VerseCompiler/Private/uLang/VerseLocalizationGen.cpp, строка 218 · function

```
void uLang::FVerseLocalizationGen::operator ()(const uLang::CSemanticProgram & Program,uLang::CDiagnostics & Diagnostics,uLang::TArray<uLang::FSolLocalizationInfo> & LocalizationInfo,uLang::TArray<uLang::FSolLocalizationInfo> & StringInfo) const
```

AST · строки 218–225

```
223 Объявляет — ::Private::FImpl Impl(Program, Diagnostics, LocalizationInfo, StringInfo);
224 Вызывает Impl.ScrapeProgram()
```

<a id="sym-1593443"></a>

## uLang::SIntraSemInjectArgs::SIntraSemInjectArgs

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 22 · function

```
uLang::SIntraSemInjectArgs::SIntraSemInjectArgs(const TSRef<CSemanticProgram> & Program)
```

AST · строки 22–24

```
23 Инициализирует — : _Program(Program)
24 Пустое тело функции.
```

<a id="sym-1593444"></a>

## uLang::TApiLayerInjection::Ingest

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 35 · prototype

```
bool uLang::TApiLayerInjection::Ingest(InjectionArgsType...Args,const SBuildContext & BuildContext)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593445"></a>

## uLang::IPreParseInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 38 · prototype

```
uLang::IPreParseInjection::ULANG_FEATURE_ID_DECL(IPreParseInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593446"></a>

## uLang::IPostParseInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 39 · prototype

```
uLang::IPostParseInjection::ULANG_FEATURE_ID_DECL(IPostParseInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593447"></a>

## uLang::IPreSemAnalysisInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 40 · prototype

```
uLang::IPreSemAnalysisInjection::ULANG_FEATURE_ID_DECL(IPreSemAnalysisInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593448"></a>

## uLang::IIntraSemAnalysisInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 41 · prototype

```
uLang::IIntraSemAnalysisInjection::ULANG_FEATURE_ID_DECL(IIntraSemAnalysisInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593449"></a>

## uLang::IPostSemAnalysisInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 42 · prototype

```
uLang::IPostSemAnalysisInjection::ULANG_FEATURE_ID_DECL(IPostSemAnalysisInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593450"></a>

## uLang::IPreTranslateInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 43 · prototype

```
uLang::IPreTranslateInjection::ULANG_FEATURE_ID_DECL(IPreTranslateInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593451"></a>

## uLang::IPreLinkInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 44 · prototype

```
uLang::IPreLinkInjection::ULANG_FEATURE_ID_DECL(IPreLinkInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593452"></a>

## uLang::IPostLinkInjection::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ApiLayerInjections.h, строка 45 · prototype

```
uLang::IPostLinkInjection::ULANG_FEATURE_ID_DECL(IPostLinkInjection)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593453"></a>

## uLang::FSolFingerprint::Reset

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 35 · function

```
void uLang::FSolFingerprint::Reset()
```

AST · строки 35–38

```
37 Вызывает memset(Bytes, 0, sizeof(Bytes))
```

<a id="sym-1593454"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 40 · function

```
bool uLang::operator ==(const FSolFingerprint & A,const FSolFingerprint & B)
```

AST · строки 40–43

```
42 Возвращает memcmp(A.Bytes, B.Bytes, sizeof(A.Bytes)) == 0
```

<a id="sym-1593455"></a>

## uLang::operator !=

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 45 · function

```
bool uLang::operator !=(const FSolFingerprint & A,const FSolFingerprint & B)
```

AST · строки 45–48

```
47 Возвращает memcmp(A.Bytes, B.Bytes, sizeof(A.Bytes)) != 0
```

<a id="sym-1593456"></a>

## uLang::FSolFingerprint::ToCUTF8String

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 50 · function

```
CUTF8String uLang::FSolFingerprint::ToCUTF8String() const
```

AST · строки 50–67

```
52 Объявляет — const auto NibbleToHex = [](uint8_t Value) { return char(Value + (Value > 9 ? 'A' - 10 : '0')); };
54 Объявляет — CUTF8String Output;
55 Объявляет — const uint64_t CharLength = sizeof(Bytes) * 2;
56 Вызывает Output.Resize(CharLength + 1)
58 Объявляет — const uint8_t* Data = Bytes;
59 Объявляет — char* WriteHead = (char*) Output.begin().CurrentByte();
60 Цикл — for (const uint8_t* DataEnd = Data + sizeof(Bytes); Data != DataEnd; ++Data)
62   Записывает в *WriteHead++ значение NibbleToHex(*Data >> 4)
63   Записывает в *WriteHead++ значение NibbleToHex(*Data & 15)
65 Записывает в *WriteHead++ значение 0
66 Возвращает Output
```

<a id="sym-1593457"></a>

## uLang::FSolFingerprint::ToCUTF8String::__anon7fd33dba0102

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 52 · function

```
uLang::FSolFingerprint::ToCUTF8String::__anon7fd33dba0102(uint8_t Value)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает char(Value + (Value > 9 ? 'A' - 10 : '0'))
```

<a id="sym-1593458"></a>

## uLang::ISolFingerprintGenerator::~ISolFingerprintGenerator

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 82 · prototype

```
uLang::ISolFingerprintGenerator::~ISolFingerprintGenerator()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1593459"></a>

## uLang::ISolFingerprintGenerator::Reset

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 85 · prototype

```
void uLang::ISolFingerprintGenerator::Reset()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593460"></a>

## uLang::ISolFingerprintGenerator::Update

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 87 · prototype

```
void uLang::ISolFingerprintGenerator::Update(const void * Data,uint64_t Size,const char * DebugContext=nullptr)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593461"></a>

## uLang::ISolFingerprintGenerator::Finalize

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 89 · prototype

```
FSolFingerprint uLang::ISolFingerprintGenerator::Finalize(const char * DebugContext=nullptr)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593462"></a>

## uLang::SBuildContext::SBuildContext

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 195 · function

```
uLang::SBuildContext::SBuildContext(TSRef<CDiagnostics> Diagnostics)
```

AST · строки 195–195

```
195 Инициализирует — : _Diagnostics(Move(Diagnostics))
195 Пустое тело функции.
```

<a id="sym-1593463"></a>

## uLang::SBuildContext::SBuildContext

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 197 · function

```
uLang::SBuildContext::SBuildContext()
```

AST · строки 197–199

```
198 Инициализирует — : _Diagnostics(TSRef<CDiagnostics>::New())
199 Пустое тело функции.
```

<a id="sym-1593464"></a>

## uLang::SProgramContext::SProgramContext

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/CompilerTypes.h, строка 208 · function

```
uLang::SProgramContext::SProgramContext(const TSRef<CSemanticProgram> & Program)
```

AST · строки 208–210

```
209 Инициализирует — : _Program(Program)
210 Пустое тело функции.
```

<a id="sym-1593465"></a>

## uLang::operator !

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IAssemblerPass.h, строка 18 · function

```
bool uLang::operator !(ELinkerResult E)
```

AST · строки 18–18

```
18 Возвращает !(int32_t)E
```

<a id="sym-1593466"></a>

## uLang::IAssemblerPass::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IAssemblerPass.h, строка 23 · prototype

```
uLang::IAssemblerPass::ULANG_FEATURE_ID_DECL(IAssemblerPass)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593467"></a>

## uLang::IAssemblerPass::TranslateExpressions

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IAssemblerPass.h, строка 26 · prototype

```
void uLang::IAssemblerPass::TranslateExpressions(const TSRef<CSemanticProgram> & SemanticResult,const SBuildContext & BuildContext,const SProgramContext & ProgramContext) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593468"></a>

## uLang::IAssemblerPass::Link

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IAssemblerPass.h, строка 27 · prototype

```
ELinkerResult uLang::IAssemblerPass::Link(const SBuildContext & BuildContext,const SProgramContext & ProgramContext) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593469"></a>

## uLang::IIrGeneratorPass::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IIRGeneratorPass.h, строка 12 · prototype

```
uLang::IIrGeneratorPass::ULANG_FEATURE_ID_DECL(IIrGeneratorPass)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593470"></a>

## uLang::IIrGeneratorPass::Initialize

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IIRGeneratorPass.h, строка 15 · prototype

```
void uLang::IIrGeneratorPass::Initialize(const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593471"></a>

## uLang::IIrGeneratorPass::CleanUp

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IIRGeneratorPass.h, строка 16 · prototype

```
void uLang::IIrGeneratorPass::CleanUp(void)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593472"></a>

## uLang::IIrGeneratorPass::ProcessAst

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IIRGeneratorPass.h, строка 17 · prototype

```
void uLang::IIrGeneratorPass::ProcessAst() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593473"></a>

## uLang::IParserPass::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IParserPass.h, строка 14 · prototype

```
uLang::IParserPass::ULANG_FEATURE_ID_DECL(IParserPass)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593474"></a>

## uLang::IParserPass::ProcessSnippet

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IParserPass.h, строка 17 · prototype

```
void uLang::IParserPass::ProcessSnippet(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & OutVst,const CUTF8String & TextSnippet,const SBuildContext & BuildContext,const uint32_t VerseVersion,const uint32_t UploadedAtFNVersion) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593475"></a>

## uLang::IPostIrFilter::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IPostIrFilter.h, строка 13 · prototype

```
uLang::IPostIrFilter::ULANG_FEATURE_ID_DECL(IPostIrFilter)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593476"></a>

## uLang::IPostIrFilter::FilterIr

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IPostIrFilter.h, строка 16 · prototype

```
void uLang::IPostIrFilter::FilterIr(const TSRef<CSemanticProgram> & IrResult,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593477"></a>

## uLang::IPostSemanticAnalysisFilter::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IPostSemanticAnalysisFilter.h, строка 13 · prototype

```
uLang::IPostSemanticAnalysisFilter::ULANG_FEATURE_ID_DECL(IPostSemanticAnalysisFilter)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593478"></a>

## uLang::IPostSemanticAnalysisFilter::FilterAst

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IPostSemanticAnalysisFilter.h, строка 16 · prototype

```
void uLang::IPostSemanticAnalysisFilter::FilterAst(const TSRef<CSemanticProgram> & SemanticResult,const Verse::Vst::TNodeRef<Verse::Vst::Project> & VstProject,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593479"></a>

## uLang::IPostVstFilter::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IPostVstFilter.h, строка 12 · prototype

```
uLang::IPostVstFilter::ULANG_FEATURE_ID_DECL(IPostVstFilter)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593480"></a>

## uLang::IPostVstFilter::Filter

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/IPostVstFilter.h, строка 15 · prototype

```
void uLang::IPostVstFilter::Filter(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & VstSnippet,const SBuildContext & BuildContext)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593481"></a>

## uLang::ISemanticAnalyzerPass::ULANG_FEATURE_ID_DECL

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ISemanticAnalyzerPass.h, строка 14 · prototype

```
uLang::ISemanticAnalyzerPass::ULANG_FEATURE_ID_DECL(ISemanticAnalyzerPass)
```

[Одноимённые определения макроса](macros.md#macro-2002)

<a id="sym-1593482"></a>

## uLang::ISemanticAnalyzerPass::Initialize

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ISemanticAnalyzerPass.h, строка 17 · prototype

```
void uLang::ISemanticAnalyzerPass::Initialize(const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593483"></a>

## uLang::ISemanticAnalyzerPass::CleanUp

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ISemanticAnalyzerPass.h, строка 18 · prototype

```
void uLang::ISemanticAnalyzerPass::CleanUp(void)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593484"></a>

## uLang::ISemanticAnalyzerPass::ProcessVst

Source/Runtime/VerseCompiler/Public/uLang/CompilerPasses/ISemanticAnalyzerPass.h, строка 19 · prototype

```
TSRef<CSemanticProgram> uLang::ISemanticAnalyzerPass::ProcessVst(const Verse::Vst::Project & Vst,const ESemanticPass Pass) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593485"></a>

## uLang::SBuildEventInfo::SBuildEventInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 38 · function

```
uLang::SBuildEventInfo::SBuildEventInfo(EBuildEvent Type,uint32_t Int32)
```

AST · строки 38–42

```
39 Инициализирует — : Type{Type} , Int32{Int32}
41 Пустое тело функции.
```

<a id="sym-1593486"></a>

## uLang::SBuildEventInfo::SBuildEventInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 44 · function

```
uLang::SBuildEventInfo::SBuildEventInfo(EBuildEvent Type,CUTF8String String)
```

AST · строки 44–48

```
45 Инициализирует — : Type{Type} , String{Move(String)}
47 Пустое тело функции.
```

<a id="sym-1593487"></a>

## uLang::SBuildEventInfo::SBuildEventInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 50 · prototype

```
uLang::SBuildEventInfo::SBuildEventInfo()
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1593488"></a>

## uLang::SBuildEventInfo::SBuildEventInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 52 · prototype

```
uLang::SBuildEventInfo::SBuildEventInfo(const SBuildEventInfo &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1593489"></a>

## uLang::SBuildEventInfo::SBuildEventInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 54 · prototype

```
uLang::SBuildEventInfo::SBuildEventInfo(SBuildEventInfo &&)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1593490"></a>

## uLang::SBuildEventInfo::operator =

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 56 · prototype

```
SBuildEventInfo & uLang::SBuildEventInfo::operator =(const SBuildEventInfo &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1593491"></a>

## uLang::SBuildEventInfo::operator =

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 58 · prototype

```
SBuildEventInfo & uLang::SBuildEventInfo::operator =(SBuildEventInfo &&)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1593492"></a>

## uLang::SBuildEventInfo::~SBuildEventInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 60 · function

```
uLang::SBuildEventInfo::~SBuildEventInfo()
```

AST · строки 60–70

```
62 Если (Type == Cases<EBuildEvent::UseOfExperimentalDefinition, EBuildEvent::MissingEntitlement>)
64   Вызывает String.~CUTF8String()
66 Иначе
68   Вызывает Int32.~uint32_t()
```

<a id="sym-1593493"></a>

## uLang::CDiagnostics::HasWarnings

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 98 · function

```
bool uLang::CDiagnostics::HasWarnings() const
```

AST · строки 98–98

```
98 Возвращает _Glitches.ContainsByPredicate([](const SGlitch* Glitch) -> bool { return Glitch->_Result.IsWarning(); })
```

<a id="sym-1593494"></a>

## uLang::CDiagnostics::HasWarnings::__anon5d8724700202

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 98 · function

```
bool uLang::CDiagnostics::HasWarnings::__anon5d8724700202(const SGlitch* Glitch)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает Glitch->_Result.IsWarning()
```

<a id="sym-1593495"></a>

## uLang::CDiagnostics::GetWarningNum

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 99 · prototype

```
int32_t uLang::CDiagnostics::GetWarningNum() const
```

[Разбор связанной реализации](symbols-1592.md#sym-1591259)

<a id="sym-1593496"></a>

## uLang::CDiagnostics::HasErrors

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 102 · function

```
bool uLang::CDiagnostics::HasErrors() const
```

AST · строки 102–102

```
102 Возвращает _Glitches.ContainsByPredicate([](const SGlitch* Glitch) -> bool { return Glitch->_Result.IsError(); })
```

<a id="sym-1593497"></a>

## uLang::CDiagnostics::HasErrors::__anon5d8724700302

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 102 · function

```
bool uLang::CDiagnostics::HasErrors::__anon5d8724700302(const SGlitch* Glitch)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает Glitch->_Result.IsError()
```

<a id="sym-1593498"></a>

## uLang::CDiagnostics::GetErrorNum

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 103 · prototype

```
int32_t uLang::CDiagnostics::GetErrorNum() const
```

[Разбор связанной реализации](symbols-1592.md#sym-1591260)

<a id="sym-1593499"></a>

## uLang::CDiagnostics::HasGlitches

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 106 · function

```
bool uLang::CDiagnostics::HasGlitches() const
```

Возвращает результат _Glitches.IsFilled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает _Glitches.IsFilled()
```

<a id="sym-1593500"></a>

## uLang::CDiagnostics::GetGlitchNum

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 107 · function

```
int32_t uLang::CDiagnostics::GetGlitchNum() const
```

Возвращает результат _Glitches.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает _Glitches.Num()
```

<a id="sym-1593501"></a>

## uLang::CDiagnostics::GetGlitches

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 108 · function

```
const TSRefArray<SGlitch> & uLang::CDiagnostics::GetGlitches() const
```

Границы Ctags · строки 108–108

```
108 Возвращает _Glitches
```

<a id="sym-1593502"></a>

## uLang::CDiagnostics::IsGlitchWithId

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 109 · function

```
bool uLang::CDiagnostics::IsGlitchWithId(uintptr_t VstIdentifier) const
```

AST · строки 109–109

```
109 Возвращает _Glitches.ContainsByPredicate([VstIdentifier](const SGlitch* Glitch) -> bool { return Glitch->_Locus._VstIdentifier == VstIdentifier; })
```

<a id="sym-1593503"></a>

## uLang::CDiagnostics::IsGlitchWithId::__anon5d8724700402

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 109 · function

```
bool uLang::CDiagnostics::IsGlitchWithId::__anon5d8724700402(const SGlitch* Glitch)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [VstIdentifier]
109 Возвращает Glitch->_Locus._VstIdentifier == VstIdentifier
```

<a id="sym-1593504"></a>

## uLang::CDiagnostics::HasUseOfExperimentalDefinition

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 111 · function

```
bool uLang::CDiagnostics::HasUseOfExperimentalDefinition() const
```

AST · строки 111–111

```
111 Возвращает !_Statistics.UsesOfExperimentalDefinitions.IsEmpty()
```

<a id="sym-1593505"></a>

## uLang::CDiagnostics::GetStatistics

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 112 · function

```
const SBuildStatistics & uLang::CDiagnostics::GetStatistics() const
```

Границы Ctags · строки 112–115

```
114 Возвращает _Statistics
```

<a id="sym-1593506"></a>

## uLang::CDiagnostics::Reset

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 117 · function

```
void uLang::CDiagnostics::Reset()
```

Передаёт управление _Glitches.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает _Glitches.Empty()
```

<a id="sym-1593507"></a>

## uLang::CDiagnostics::AppendGlitch

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 122 · function

```
void uLang::CDiagnostics::AppendGlitch(const TSRef<SGlitch> & Glitch)
```

AST · строки 122–126

```
124 Вызывает _Glitches.Add(Glitch)
125 Вызывает _OnGlitchEvent.Broadcast(Glitch)
```

<a id="sym-1593508"></a>

## uLang::CDiagnostics::AppendGlitch

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 128 · function

```
void uLang::CDiagnostics::AppendGlitch(const TSPtr<SGlitch> & Glitch)
```

AST · строки 128–131

```
130 Вызывает AppendGlitch(Glitch.AsRef())
```

<a id="sym-1593509"></a>

## uLang::CDiagnostics::AppendGlitch

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 133 · function

```
void uLang::CDiagnostics::AppendGlitch(SGlitchResult && Result,SGlitchLocus && Locus)
```

AST · строки 133–136

```
135 Вызывает AppendGlitch(TSRef<SGlitch>::New(Move(Result), Move(Locus)))
```

<a id="sym-1593510"></a>

## uLang::CDiagnostics::AppendGlitch

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 138 · function

```
void uLang::CDiagnostics::AppendGlitch(SGlitchResult && Result)
```

AST · строки 138–141

```
140 Вызывает AppendGlitch(TSRef<SGlitch>::New(Move(Result), SGlitchLocus()))
```

<a id="sym-1593511"></a>

## uLang::CDiagnostics::AppendGlitches

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 143 · function

```
void uLang::CDiagnostics::AppendGlitches(TSRefArray<SGlitch> & Glitches)
```

AST · строки 143–150

```
145 Перебор — for (const TSRef<SGlitch>& NewGlitch : Glitches)
147   Вызывает _OnGlitchEvent.Broadcast(NewGlitch)
149 Вызывает _Glitches.Append(Glitches)
```

<a id="sym-1593512"></a>

## uLang::CDiagnostics::Append

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 152 · function

```
void uLang::CDiagnostics::Append(CDiagnostics && Other)
```

AST · строки 152–186

```
154 Перебор — for (const TSRef<SGlitch>& NewGlitch : Other._Glitches)
156   Вызывает _OnGlitchEvent.Broadcast(NewGlitch)
158 Вызывает _Glitches.Append(Move(Other._Glitches))
160 Цикл — for (uint32_t I = Other._Statistics.NumPersistentWeakMaps; I != 0; --I)
162   Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::PersistentWeakMapDefinition, 1})
164 Обновляет _Statistics.NumPersistentWeakMaps операцией += с Other._Statistics.NumPersistentWeakMaps
166 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::EntitlementSubclassDefinition, Other._Statistics.NumEntitlementSubclasses})
167 Обновляет _Statistics.NumEntitlementSubclasses операцией += с Other._Statistics.NumEntitlementSubclasses
169 Обновляет _Statistics.NumClasses операцией += с Other._Statistics.NumClasses
171 Обновляет _Statistics.NumFunctions операцией += с Other._Statistics.NumFunctions
173 Обновляет _Statistics.NumTopLevelDefinitions операцией += с Other._Statistics.NumTopLevelDefinitions
175 Перебор — for (CUTF8String UseOfExperimentalDefinition : Other._Statistics.UsesOfExperimentalDefinitions)
177   Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::UseOfExperimentalDefinition, Move(UseOfExperimentalDefinition)})
179 Вызывает _Statistics.UsesOfExperimentalDefinitions.Append(Other._Statistics.UsesOfExperimentalDefinitions)
181 Перебор — for (const CUTF8String& MissingEntitlement : Other._Statistics.MissingEntitlements)
183   Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::MissingEntitlement, MissingEntitlement})
185 Вызывает _Statistics.MissingEntitlements.Append(Other._Statistics.MissingEntitlements)
```

<a id="sym-1593513"></a>

## uLang::CDiagnostics::AppendPersistentWeakMap

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 188 · function

```
void uLang::CDiagnostics::AppendPersistentWeakMap()
```

AST · строки 188–192

```
190 Операция — ++_Statistics.NumPersistentWeakMaps
191 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::PersistentWeakMapDefinition, 1})
```

<a id="sym-1593514"></a>

## uLang::CDiagnostics::AppendEntitlementSubclasses

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 194 · function

```
void uLang::CDiagnostics::AppendEntitlementSubclasses(uint32_t Count)
```

AST · строки 194–198

```
196 Обновляет _Statistics.NumEntitlementSubclasses операцией += с Count
197 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::EntitlementSubclassDefinition, Count})
```

<a id="sym-1593515"></a>

## uLang::CDiagnostics::AppendFunctionDefinition

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 200 · function

```
void uLang::CDiagnostics::AppendFunctionDefinition(const uint32_t Count)
```

AST · строки 200–204

```
202 Обновляет _Statistics.NumFunctions операцией += с Count
203 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::FunctionDefinition, 1})
```

<a id="sym-1593516"></a>

## uLang::CDiagnostics::AppendClassDefinition

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 206 · function

```
void uLang::CDiagnostics::AppendClassDefinition(const uint32_t Count)
```

AST · строки 206–210

```
208 Обновляет _Statistics.NumClasses операцией += с Count
209 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::ClassDefinition, 1})
```

<a id="sym-1593517"></a>

## uLang::CDiagnostics::AppendTopLevelDefinition

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 212 · function

```
void uLang::CDiagnostics::AppendTopLevelDefinition(const uint32_t Count)
```

AST · строки 212–216

```
214 Обновляет _Statistics.NumTopLevelDefinitions операцией += с Count
215 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::TopLevelDefinition, 1})
```

<a id="sym-1593518"></a>

## uLang::CDiagnostics::AppendUseOfExperimentalDefinition

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 218 · function

```
void uLang::CDiagnostics::AppendUseOfExperimentalDefinition(CUTF8String UseOfExperimentalDefinition)
```

AST · строки 218–222

```
220 Вызывает _Statistics.UsesOfExperimentalDefinitions.Emplace(UseOfExperimentalDefinition)
221 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::UseOfExperimentalDefinition, Move(UseOfExperimentalDefinition)})
```

<a id="sym-1593519"></a>

## uLang::CDiagnostics::AppendMissingEntitlement

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 224 · function

```
void uLang::CDiagnostics::AppendMissingEntitlement(CUTF8String MissingEntitlement)
```

AST · строки 224–228

```
226 Вызывает _Statistics.MissingEntitlements.Emplace(MissingEntitlement)
227 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::MissingEntitlement, Move(MissingEntitlement)})
```

<a id="sym-1593520"></a>

## uLang::CDiagnostics::BeginPhase

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 230 · function

```
void uLang::CDiagnostics::BeginPhase(EBuildPhase Phase)
```

AST · строки 230–233

```
232 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::PhaseStarted, static_cast<uint32_t>(Phase)})
```

<a id="sym-1593521"></a>

## uLang::CDiagnostics::EndPhase

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 235 · function

```
void uLang::CDiagnostics::EndPhase(EBuildPhase Phase)
```

AST · строки 235–238

```
237 Вызывает _OnBuildStatisticEvent.Broadcast({EBuildEvent::PhaseCompleted, static_cast<uint32_t>(Phase)})
```

<a id="sym-1593522"></a>

## uLang::CDiagnostics::OnGlitchEvent

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 241 · function

```
COnGlitchEvent::Registrar & uLang::CDiagnostics::OnGlitchEvent()
```

Границы Ctags · строки 241–241

```
241 Возвращает _OnGlitchEvent
```

<a id="sym-1593523"></a>

## uLang::CDiagnostics::OnBuildStatisticEvent

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Diagnostics.h, строка 244 · function

```
COnBuildStatisticEvent::Registrar & uLang::CDiagnostics::OnBuildStatisticEvent()
```

Границы Ctags · строки 244–244

```
244 Возвращает _OnBuildStatisticEvent
```

<a id="sym-1593524"></a>

## uLang::GetDiagnosticInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 334 · prototype

```
const SDiagnosticInfo & uLang::GetDiagnosticInfo(EDiagnostic Diagnostic)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591262)

<a id="sym-1593525"></a>

## uLang::GetDiagnosticFromReferenceCode

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 335 · prototype

```
EDiagnostic uLang::GetDiagnosticFromReferenceCode(uint16_t ReferenceCode)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591263)

<a id="sym-1593526"></a>

## uLang::SGlitchResult::SGlitchResult

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 350 · prototype

```
uLang::SGlitchResult::SGlitchResult(EDiagnostic ResultId)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591264)

<a id="sym-1593527"></a>

## uLang::SGlitchResult::SGlitchResult

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 351 · function

```
uLang::SGlitchResult::SGlitchResult(EDiagnostic ResultId,CUTF8String && Message)
```

AST · строки 351–351

```
351 Инициализирует — : _Id(ResultId), _Message(Move(Message))
351 Пустое тело функции.
```

<a id="sym-1593528"></a>

## uLang::SGlitchResult::GetInfo

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 353 · function

```
const SDiagnosticInfo & uLang::SGlitchResult::GetInfo() const
```

Возвращает результат GetDiagnosticInfo с аргументами _Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 353–353

```
353 Возвращает GetDiagnosticInfo(_Id)
```

<a id="sym-1593529"></a>

## uLang::SGlitchResult::IsError

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 354 · function

```
bool uLang::SGlitchResult::IsError() const
```

AST · строки 354–354

```
354 Возвращает GetInfo().Severity == EDiagnosticSeverity::Error
```

<a id="sym-1593530"></a>

## uLang::SGlitchResult::IsWarning

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 355 · function

```
bool uLang::SGlitchResult::IsWarning() const
```

AST · строки 355–355

```
355 Возвращает GetInfo().Severity == EDiagnosticSeverity::Warning
```

<a id="sym-1593531"></a>

## uLang::SGlitchLocus::SGlitchLocus

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 376 · function

```
uLang::SGlitchLocus::SGlitchLocus()
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-1593532"></a>

## uLang::SGlitchLocus::SGlitchLocus

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 377 · function

```
uLang::SGlitchLocus::SGlitchLocus(const CUTF8String & SnippetPath,const STextRange & Range,const Verse::Vst::TNodePtr<Verse::Vst::Node> VstIdentifier)
```

AST · строки 377–377

```
377 Инициализирует — : _SnippetPath(SnippetPath), _Range(Range), _VstIdentifier(VstIdentifier)
377 Пустое тело функции.
```

<a id="sym-1593533"></a>

## uLang::SGlitchLocus::SGlitchLocus

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 378 · function

```
uLang::SGlitchLocus::SGlitchLocus(const CUTF8String & SnippetPath,const STextRange & Range)
```

AST · строки 378–378

```
378 Инициализирует — : _SnippetPath(SnippetPath), _Range(Range)
378 Пустое тело функции.
```

<a id="sym-1593534"></a>

## uLang::SGlitchLocus::SGlitchLocus

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 379 · prototype

```
uLang::SGlitchLocus::SGlitchLocus(const Verse::Vst::Node * VstNode)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591265)

<a id="sym-1593535"></a>

## uLang::SGlitchLocus::SGlitchLocus

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 380 · prototype

```
uLang::SGlitchLocus::SGlitchLocus(const CAstNode * AstNode)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591266)

<a id="sym-1593536"></a>

## uLang::SGlitchLocus::AsFormattedString

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 392 · prototype

```
CUTF8String uLang::SGlitchLocus::AsFormattedString() const
```

[Разбор связанной реализации](symbols-1592.md#sym-1591267)

Комментарий исходника

```
Returns a human-readable message describing a locus formatted for Visual Studio that
will jump to the file and the specified lines/columns when double-clicked in the VS
Output log. See https://docs.microsoft.com/en-us/cpp/build/formatting-the-output-of-a-custom-build-step-or-build-event

filename(line#,column#, line#,column#])

Example:
C:\sourcefile.Verse(134,10, 134,16)
```

<a id="sym-1593537"></a>

## uLang::SGlitch::SGlitch

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 410 · function

```
uLang::SGlitch::SGlitch(SGlitchResult && Result,SGlitchLocus && Locus)
```

AST · строки 410–411

```
411 Инициализирует — : _Result(Move(Result)), _Locus(Move(Locus))
411 Пустое тело функции.
```

<a id="sym-1593538"></a>

## uLang::SGlitch::AsFormattedString

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 423 · function

```
CUTF8String uLang::SGlitch::AsFormattedString() const
```

AST · строки 423–423

```
423 Возвращает FormattedString(_Result._Message.AsCString(), _Locus._SnippetPath.AsCString(), _Locus._Range, _Result.GetInfo().Severity, _Result._Id)
```

<a id="sym-1593539"></a>

## uLang::SGlitch::FormattedString

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 424 · prototype

```
CUTF8String uLang::SGlitch::FormattedString(const char * Message,const char * Path,const STextRange & Range,EDiagnosticSeverity Severity=EDiagnosticSeverity::Error,EDiagnostic Diagnostic=EDiagnostic::Ok)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591268)

<a id="sym-1593540"></a>

## uLang::ScanToRowCol

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 429 · prototype

```
TOptional<int32_t> uLang::ScanToRowCol(CUTF8StringView const & Source,const STextPosition & Position)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591269)

Комментарий исходника

```
Convert a Row/Col offset to a byte offset from beginning of 'Source'
```

<a id="sym-1593541"></a>

## uLang::ScanToRowCol

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 430 · prototype

```
TOptional<int32_t> uLang::ScanToRowCol(const SIndexedSourceText & SourceText,const STextPosition & Position)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591270)

<a id="sym-1593542"></a>

## uLang::TextRangeToStringView

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 433 · prototype

```
CUTF8StringView uLang::TextRangeToStringView(CUTF8StringView const & Source,STextRange const & Range)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591271)

Комментарий исходника

```
Given a 'Range', return a corresponding string subview of 'Source'
```

<a id="sym-1593543"></a>

## uLang::TextRangeToStringView

Source/Runtime/VerseCompiler/Public/uLang/Diagnostics/Glitch.h, строка 434 · prototype

```
CUTF8StringView uLang::TextRangeToStringView(const SIndexedSourceText & SourceText,STextRange const & Range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1593544"></a>

## uLang::CParserPass::ProcessSnippet

Source/Runtime/VerseCompiler/Public/uLang/Parser/ParserPass.h, строка 15 · prototype

```
UE_API void uLang::CParserPass::ProcessSnippet(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & OutVst,const CUTF8String & TextSnippet,const SBuildContext & BuildContext,const uint32_t VerseVersion,const uint32_t UploadedAtFNVersion) const
```

[Разбор связанной реализации](symbols-1592.md#sym-1591357)

<a id="sym-1593545"></a>

## uLang::GetReservedSymbol

Source/Runtime/VerseCompiler/Public/uLang/Parser/ReservedSymbols.h, строка 34 · prototype

```
CUTF8StringView uLang::GetReservedSymbol(const EReservedSymbol Identifier)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591358)

<a id="sym-1593546"></a>

## uLang::GetReservationForSymbol

Source/Runtime/VerseCompiler/Public/uLang/Parser/ReservedSymbols.h, строка 37 · prototype

```
EIsReservedSymbolResult uLang::GetReservationForSymbol(const EReservedSymbol Identifier,const uint32_t CurrentVerseVersion,const uint32_t CurrentUploadedAtFNVersion)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591359)

Комментарий исходника

```
Gets the type of reservation this symbol has.
```

<a id="sym-1593547"></a>

## uLang::GetReservationForSymbol

Source/Runtime/VerseCompiler/Public/uLang/Parser/ReservedSymbols.h, строка 41 · prototype

```
EIsReservedSymbolResult uLang::GetReservationForSymbol(const CSymbol & Identifier,const uint32_t CurrentVerseVersion,const uint32_t CurrentUploadedAtFNVersion)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591361)

Комментарий исходника

```
@overload
```

<a id="sym-1593548"></a>

## uLang::GetReservedSymbols

Source/Runtime/VerseCompiler/Public/uLang/Parser/ReservedSymbols.h, строка 47 · prototype

```
TSet<CUTF8String> uLang::GetReservedSymbols(const uint32_t CurrentVerseVersion,const uint32_t CurrentUploadedAtFNVersion)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591362)

<a id="sym-1593549"></a>

## Verse::Grammar::ArraySize

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 46 · function

```
uint64_t Verse::Grammar::ArraySize(ElementType (&)[ArrayLength])
```

AST · строки 46–49

```
48 Возвращает ArrayLength
```

<a id="sym-1593550"></a>

## Verse::Grammar::TScopedGuard::TScopedGuard

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 140 · function

```
Verse::Grammar::TScopedGuard::TScopedGuard(GuardVariableType & InGuardVariable,const GuardVariableType & NewValue)
```

AST · строки 140–146

```
142 Инициализирует — : _GuardVariable(&InGuardVariable) , _OldValue(InGuardVariable)
145 Записывает в *_GuardVariable значение NewValue
```

<a id="sym-1593551"></a>

## Verse::Grammar::TScopedGuard::~TScopedGuard

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 147 · function

```
Verse::Grammar::TScopedGuard::~TScopedGuard()
```

AST · строки 147–151

```
149 Если (_GuardVariable)
150   Записывает в *_GuardVariable значение _OldValue
```

<a id="sym-1593552"></a>

## Verse::Grammar::SText::SText

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 162 · function

```
Verse::Grammar::SText::SText()
```

AST · строки 162–164

```
163 Инициализирует — : Start(nullptr) , Stop(nullptr)
164 Пустое тело функции.
```

<a id="sym-1593553"></a>

## Verse::Grammar::SText::SText

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 165 · function

```
Verse::Grammar::SText::SText(const char8_t * Start0,const char8_t * Stop0)
```

AST · строки 165–170

```
166 Инициализирует — : Start(Start0) , Stop(Stop0)
169 Вызывает ULANG_ASSERT(Stop >= Start)
```

<a id="sym-1593554"></a>

## Verse::Grammar::SText::SText

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 171 · function

```
Verse::Grammar::SText::SText(const char8_t * Start0)
```

AST · строки 171–176

```
172 Инициализирует — : SText(Start0, Start0)
174 Цикл с условием — while (*Stop)
175   Операция — ++Stop
```

<a id="sym-1593555"></a>

## Verse::Grammar::SText::SText

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 177 · function

```
Verse::Grammar::SText::SText(const char * Start0)
```

AST · строки 177–183

```
178 Инициализирует — : SText(reinterpret_cast<const char8_t*>(Start0), (const char8_t*)Start0)
181 Цикл с условием — while (*Stop)
182   Операция — ++Stop
```

<a id="sym-1593556"></a>

## Verse::Grammar::SText::operator []

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 184 · function

```
char8_t Verse::Grammar::SText::operator [](uint64_t i) const
```

AST · строки 184–188

```
186 Вызывает ULANG_ASSERT(Start + i < Stop)
187 Возвращает Start[i]
```

<a id="sym-1593557"></a>

## Verse::Grammar::SText::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 189 · function

```
Verse::Grammar::SText::operator bool() const
```

Результат определяет оператор != для левого операнда Start и правого операнда Stop.

Границы Ctags · строки 189–189

```
189 Возвращает Start != Stop
```

<a id="sym-1593558"></a>

## Verse::Grammar::Length

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 191 · function

```
uint64_t Verse::Grammar::Length(const SText & Text)
```

AST · строки 191–194

```
193 Возвращает Text.Stop - Text.Start
```

<a id="sym-1593559"></a>

## Verse::Grammar::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 195 · function

```
bool Verse::Grammar::operator ==(const SText & as,const SText & bs)
```

AST · строки 195–203

```
197 Если (Length(as) != Length(bs))
198   Возвращает 0
199 Цикл — for (uint64_t i = 0; i < Length(as); i++)
200   Если (as.Start[i] != bs.Start[i])
201     Возвращает 0
202 Возвращает 1
```

<a id="sym-1593560"></a>

## Verse::Grammar::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 204 · function

```
bool Verse::Grammar::operator !=(const SText & as,const SText & bs)
```

AST · строки 204–207

```
206 Возвращает !(as == bs)
```

<a id="sym-1593561"></a>

## Verse::Grammar::SSnippet::SSnippet

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 215 · function

```
Verse::Grammar::SSnippet::SSnippet()
```

AST · строки 215–220

```
216 Инициализирует — : Text(nullptr, nullptr) , StartLine(0) , StopLine(0) , StartColumn(0) , StopColumn(0)
220 Пустое тело функции.
```

<a id="sym-1593562"></a>

## Verse::Grammar::SSnippet::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 221 · function

```
Verse::Grammar::SSnippet::operator bool() const
```

Возвращает результат bool с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 221–221

```
221 Возвращает bool(Text)
```

<a id="sym-1593563"></a>

## Verse::Grammar::SSnippet::SSnippet

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 227 · function

```
Verse::Grammar::SSnippet::SSnippet(const char8_t * Start0,const char8_t * End0,uint64_t StartLine0,uint64_t StopLine0,uint64_t StartColumn0,uint64_t StopColumn0)
```

AST · строки 227–233

```
229 Инициализирует — : Text(Start0, End0) , StartLine(StartLine0) , StopLine(StopLine0) , StartColumn(StartColumn0) , StopColumn(StopColumn0)
233 Пустое тело функции.
```

<a id="sym-1593564"></a>

## Verse::Grammar::SBlock::SBlock

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 240 · function

```
Verse::Grammar::SBlock::SBlock(const SSnippet & BlockSnippet0=SSnippet{},const SyntaxesType & Elements0=SyntaxesType (),EForm Form0=EForm::List)
```

AST · строки 240–246

```
243 Инициализирует — : BlockSnippet(BlockSnippet0) , Punctuation(EPunctuation::None) , Form(Form0) , Elements(Elements0)
246 Пустое тело функции.
```

<a id="sym-1593565"></a>

## Verse::Grammar::TResult::TResult

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 268 · function

```
Verse::Grammar::TResult::TResult(const SourceType & Value0)
```

AST · строки 268–270

```
269 Инициализирует — : Value(Value0) , Success(true)
270 Пустое тело функции.
```

<a id="sym-1593566"></a>

## Verse::Grammar::TResult::TResult

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 273 · function

```
Verse::Grammar::TResult::TResult(SourceType && Value0)
```

AST · строки 273–275

```
274 Инициализирует — : Value(std::move(Value0)) , Success(true)
275 Пустое тело функции.
```

<a id="sym-1593567"></a>

## Verse::Grammar::TResult::TResult

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 278 · function

```
Verse::Grammar::TResult::TResult()
```

AST · строки 278–280

```
279 Инициализирует — : Error() , Success(false)
280 Пустое тело функции.
```

<a id="sym-1593568"></a>

## Verse::Grammar::TResult::TResult

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 281 · function

```
Verse::Grammar::TResult::TResult(const ErrorType & Error0)
```

AST · строки 281–283

```
282 Инициализирует — : Error(Error0) , Success(false)
283 Пустое тело функции.
```

<a id="sym-1593569"></a>

## Verse::Grammar::TResult::TResult

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 284 · function

```
Verse::Grammar::TResult::TResult(const TResult & Other)
```

AST · строки 284–291

```
285 Инициализирует — : Success(Other.Success)
287 Если (Other.Success)
288   Операция — new (&Value) ValueType(Other.Value)
289 Иначе
290   Операция — new (&Error) ErrorType(Other.Error)
```

<a id="sym-1593570"></a>

## Verse::Grammar::TResult::~TResult

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 292 · function

```
Verse::Grammar::TResult::~TResult()
```

AST · строки 292–302

```
294 Если (Success)
296   Вызывает Value.~ValueType()
298 Иначе
300   Вызывает Error.~ErrorType()
```

<a id="sym-1593571"></a>

## Verse::Grammar::TResult::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 303 · function

```
Verse::Grammar::TResult::operator bool() const
```

Границы Ctags · строки 303–303

```
303 Возвращает Success
```

<a id="sym-1593572"></a>

## Verse::Grammar::TResult::operator =

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 304 · function

```
TResult & Verse::Grammar::TResult::operator =(const TResult & R)
```

Границы Ctags · строки 304–312

```
306 Если (this != &R)
308   Вызывает this->~TResult()
309   Операция — new (this) TResult(R)
311 Возвращает *this
```

<a id="sym-1593573"></a>

## Verse::Grammar::TResult::operator *

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 313 · function

```
const ValueType & Verse::Grammar::TResult::operator *() const
```

Границы Ctags · строки 313–317

```
315 Вызывает ULANG_ASSERT(Success)
316 Возвращает Value
```

<a id="sym-1593574"></a>

## Verse::Grammar::TResult::operator ->

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 318 · function

```
ValueType * Verse::Grammar::TResult::operator ->()
```

AST · строки 318–322

```
320 Вызывает ULANG_ASSERT(Success)
321 Возвращает &Value
```

<a id="sym-1593575"></a>

## Verse::Grammar::TResult::GetError

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 323 · function

```
const ErrorType & Verse::Grammar::TResult::GetError() const
```

Границы Ctags · строки 323–327

```
325 Вызывает ULANG_ASSERT(!Success)
326 Возвращает Error
```

<a id="sym-1593576"></a>

## Verse::Grammar::IsSpace

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 342 · function

```
bool Verse::Grammar::IsSpace(char8_t c)
```

AST · строки 342–345

```
344 Возвращает c == ' ' || c == '\t'
```

<a id="sym-1593577"></a>

## Verse::Grammar::IsNewLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 346 · function

```
bool Verse::Grammar::IsNewLine(char8_t c)
```

AST · строки 346–349

```
348 Возвращает c == 0x0D || c == 0x0A
```

<a id="sym-1593578"></a>

## Verse::Grammar::IsEnding

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 350 · function

```
bool Verse::Grammar::IsEnding(char8_t c)
```

AST · строки 350–353

```
352 Возвращает c == 0 || c == 0x0D || c == 0x0A
```

<a id="sym-1593579"></a>

## Verse::Grammar::IsAlpha

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 354 · function

```
bool Verse::Grammar::IsAlpha(char8_t c)
```

AST · строки 354–357

```
356 Возвращает (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || c == '_'
```

<a id="sym-1593580"></a>

## Verse::Grammar::IsDigit

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 358 · function

```
bool Verse::Grammar::IsDigit(char8_t c)
```

AST · строки 358–361

```
360 Возвращает c >= '0' && c <= '9'
```

<a id="sym-1593581"></a>

## Verse::Grammar::IsAlnum

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 362 · function

```
bool Verse::Grammar::IsAlnum(char8_t c)
```

AST · строки 362–365

```
364 Возвращает IsAlpha(c) || IsDigit(c)
```

<a id="sym-1593582"></a>

## Verse::Grammar::IsHex

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 366 · function

```
bool Verse::Grammar::IsHex(char8_t c)
```

AST · строки 366–369

```
368 Возвращает (c >= '0' && c <= '9') || (c >= 'A' && c <= 'F') || (c >= 'a' && c <= 'f')
```

<a id="sym-1593583"></a>

## Verse::Grammar::DigitValue

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 370 · function

```
uint8_t Verse::Grammar::DigitValue(char8_t c)
```

AST · строки 370–376

```
372 Возвращает (c >= '0' && c <= '9') ? c - '0' : (c >= 'A' && c <= 'F') ? c - 'A' + 10 : (c >= 'a' && c <= 'f') ? c - 'a' + 10 : 0
```

<a id="sym-1593584"></a>

## Verse::Grammar::IsIdentifierQuotable

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 377 · function

```
bool Verse::Grammar::IsIdentifierQuotable(char8_t c0,char8_t c1)
```

AST · строки 377–380

```
379 Возвращает uint8_t(c0) >= 0x20 && uint8_t(c0) <= 0x7E && c0 != '{' && c0 != '}' && c0 != '"' && c0 != '\'' && c0 != '\\' && (c0 != '<' || c1 != '#') && (c0 != '#' || c1 != '>')
```

<a id="sym-1593585"></a>

## Verse::Grammar::IsStringBackslashLiteral

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 381 · function

```
bool Verse::Grammar::IsStringBackslashLiteral(char8_t c0,char8_t c1)
```

AST · строки 381–384

```
383 Возвращает c0 == 'r' || c0 == 'n' || c0 == 't' || c0 == '\\' || c0 == '"' || c0 == '\'' || (c0 == '<' && c1 != '#') || c0 == '>' || (c0 == '#' && c1 != '>') || c0 == '&' || c0 == '~' || c0 == '{' || c0 == '}'
```

<a id="sym-1593586"></a>

## Verse::Grammar::EncodedChar32

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 387 · function

```
char32_t Verse::Grammar::EncodedChar32(const char8_t * s,uint64_t Count)
```

AST · строки 387–404

```
389 Выбор ветви — switch (Count)
392   Ветка 1
393     Возвращает char32_t(uint8_t(s[0]))
394   Ветка 2
395     Возвращает char32_t( (uint32_t(uint8_t(s[0])) * 0x40 + uint32_t(uint8_t(s[1]) & 0x3F)) & 0x7FF)
397   Ветка 3
398     Возвращает char32_t((uint32_t(uint8_t(s[0])) * 0x1000 + uint32_t(uint8_t(s[1]) & 0x3F) * 0x40 + uint32_t(uint8_t(s[2]) & 0x3F)) & 0xFFFF)
399   Ветка 4
400     Возвращает char32_t((uint32_t(uint8_t(s[0])) * 0x40000 + uint32_t(uint8_t(s[1]) & 0x3F) * 0x1000 + uint32_t(uint8_t(s[2]) & 0x3F) * 0x40 + uint32_t(uint8_t(s[3]) & 0x3F)) & 0x1FFFFF)
401   Ветка default
402     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593587"></a>

## Verse::Grammar::EncodedLength

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 417 · function

```
uint64_t Verse::Grammar::EncodedLength(const char8_t * const S)
```

AST · строки 417–569

```
419 Операция — struct SJumpTable final { using JumpTableFunctionType = uint64_t (*)(const char8_t* const S); JumpTableFunctionType JumpTable[256]; constexpr SJumpTable() { JumpTableFunctionType ReturnOne = [](const char8_t* const) -> uint64_t { return 1; }; // This is the default fallback case - 0 length. for (int Index = 0; Index < 256; Index++) { JumpTable[Index] = [](const char8_t* const) -> uint64_t { return 0; }; } if constexpr (Place == EPlace::UTF8) { for (int Index : {0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x7F}) { JumpTable[Index] = ReturnOne; } } for (int Index : {0x09, 0x20}) { JumpTable[Index] = ReturnOne; } if constexpr (Place != EPlace::Space && Place != EPlace::String) { JumpTable[static_cast<int>('"')] = ReturnOne; } if constexpr (Place == EPlace::UTF8) { JumpTable[static_cast<int>('<')] = ReturnOne; } else if constexpr (Place != EPlace::Space && Place != EPlace::Content) { JumpTable[static_cast<int>('<')] = [](const char8_t* const S) -> uint64_t { return S[1] != '#' ? 1 : 0; }; } if constexpr (Place == EPlace::UTF8) { JumpTable[static_cast<int>('#')] = ReturnOne; } else if constexpr (Place != EPlace::Space) { JumpTable[static_cast<int>('#')] = [](const char8_t* const S) -> uint64_t { return S[1] != '>' ? 1 : 0; }; } if constexpr (Place != EPlace::Space && Place != EPlace::String && Place != EPlace::Content) { for (int Index : {'\\', '{', '}'}) { JumpTable[Index] = ReturnOne; } } if constexpr (Place != EPlace::Space && Place != EPlace::Content) { for (int Index : {'>', '&', '~'}) { JumpTable[Index] = ReturnOne; } } if constexpr (Place != EPlace::Space) { for (int Index : {'!', '$', '%', '\'', '(', ')', '*', '+', ',', '-', '.', '/', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':', ';', '=', '?', '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '[', ']', '^', '_', '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '|'}) { JumpTable[Index] = ReturnOne; } JumpTable[0xC2] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && (Place == EPlace::UTF8 || uint8_t(S[1]) >= 0xA0) ? 2 : 0; }; for (int Index : {0xC3, 0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xCB, 0xCC, 0xCD, 0xCE, 0xCF, 0xD0, 0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xDB, 0xDC, 0xDD, 0xDE, 0xDF}) { JumpTable[Index] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF ? 2 : 0; }; } JumpTable[0xE0] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0xA0 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0; }; JumpTable[0xE2] = [](const char8_t* const S) -> uint64_t { return (uint8_t(S[1]) >= 0x80) && (uint8_t(S[1]) <= 0xBF) && (uint8_t(S[2]) >= 0x80) && (uint8_t(S[2]) <= 0xBF) && ((uint8_t(S[1]) != 0x80) || ((uint8_t(S[2]) != 0xA8) && (uint8_t(S[2]) != 0xA9))) ? 3 : 0; }; for (int Index : {0xE1, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xEB, 0xEC, 0xEE, 0xEF}) { JumpTable[Index] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0; }; } JumpTable[0xED] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0x9F && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0; }; JumpTable[0xF0] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x90 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0; }; for (int Index : {0xF1, 0xF2, 0xF3}) { JumpTable[Index] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0; }; } JumpTable[0xF4] = [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0x8F && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0; }; } } }
567 Объявляет — static const SJumpTable JT;
568 Возвращает JT.JumpTable[*S](S)
```

<a id="sym-1593588"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 424 · function

```
Verse::Grammar::EncodedLength::SJumpTable::SJumpTable()
```

AST · строки 424–564

```
426 Объявляет — JumpTableFunctionType ReturnOne = [](const char8_t* const) -> uint64_t { return 1; };
431 Цикл — for (int Index = 0; Index < 256; Index++)
433   Записывает в JumpTable[Index] значение [](const char8_t* const) -> uint64_t { return 0; }
438 Если (Place == EPlace::UTF8)
440   Перебор — for (int Index : {0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x7F})
442     Записывает в JumpTable[Index] значение ReturnOne
446 Перебор — for (int Index : {0x09, 0x20})
448   Записывает в JumpTable[Index] значение ReturnOne
451 Если (Place != EPlace::Space && Place != EPlace::String)
453   Записывает в JumpTable[static_cast<int>('"')] значение ReturnOne
456 Если (Place == EPlace::UTF8)
458   Записывает в JumpTable[static_cast<int>('<')] значение ReturnOne
460 Иначе
460   Если (Place != EPlace::Space && Place != EPlace::Content)
462     Записывает в JumpTable[static_cast<int>('<')] значение [](const char8_t* const S) -> uint64_t { return S[1] != '#' ? 1 : 0; }
467 Если (Place == EPlace::UTF8)
469   Записывает в JumpTable[static_cast<int>('#')] значение ReturnOne
471 Иначе
471   Если (Place != EPlace::Space)
473     Записывает в JumpTable[static_cast<int>('#')] значение [](const char8_t* const S) -> uint64_t { return S[1] != '>' ? 1 : 0; }
478 Если (Place != EPlace::Space && Place != EPlace::String && Place != EPlace::Content)
480   Перебор — for (int Index : {'\\', '{', '}'})
482     Записывает в JumpTable[Index] значение ReturnOne
486 Если (Place != EPlace::Space && Place != EPlace::Content)
488   Перебор — for (int Index : {'>', '&', '~'})
490     Записывает в JumpTable[Index] значение ReturnOne
494 Если (Place != EPlace::Space)
496   Перебор — for (int Index : {'!', '$', '%', '\'', '(', ')', '*', '+', ',', '-', '.', '/', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':', ';', '=', '?', '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '[', ']', '^', '_', '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '|'})
498     Записывает в JumpTable[Index] значение ReturnOne
501   Записывает в JumpTable[0xC2] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && (Place == EPlace::UTF8 || uint8_t(S[1]) >= 0xA0) ? 2 : 0; }
507   Перебор — for (int Index : {0xC3, 0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xCB, 0xCC, 0xCD, 0xCE, 0xCF, 0xD0, 0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xDB, 0xDC, 0xDD, 0xDE, 0xDF})
509     Записывает в JumpTable[Index] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF ? 2 : 0; }
516   Записывает в JumpTable[0xE0] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0xA0 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0; }
522   Записывает в JumpTable[0xE2] значение [](const char8_t* const S) -> uint64_t { return (uint8_t(S[1]) >= 0x80) && (uint8_t(S[1]) <= 0xBF) && (uint8_t(S[2]) >= 0x80) && (uint8_t(S[2]) <= 0xBF) && ((uint8_t(S[1]) != 0x80) || ((uint8_t(S[2]) != 0xA8) && (uint8_t(S[2]) != 0xA9))) ? 3 : 0; }
528   Перебор — for (int Index : {0xE1, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xEB, 0xEC, 0xEE, 0xEF})
530     Записывает в JumpTable[Index] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0; }
537   Записывает в JumpTable[0xED] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0x9F && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0; }
543   Записывает в JumpTable[0xF0] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x90 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0; }
549   Перебор — for (int Index : {0xF1, 0xF2, 0xF3})
551     Записывает в JumpTable[Index] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0; }
558   Записывает в JumpTable[0xF4] значение [](const char8_t* const S) -> uint64_t { return uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0x8F && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0; }
```

<a id="sym-1593589"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90202

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 426 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90202(const char8_t* const)
```

Лямбда AST · строки 426–428

```
426 Захват лямбды — []
427 Возвращает 1
```

<a id="sym-1593590"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90302

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 433 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90302(const char8_t* const)
```

Лямбда AST · строки 433–435

```
433 Захват лямбды — []
434 Возвращает 0
```

<a id="sym-1593591"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90402

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 462 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90402(const char8_t* const S)
```

Лямбда AST · строки 462–464

```
462 Захват лямбды — []
463 Возвращает S[1] != '#' ? 1 : 0
```

<a id="sym-1593592"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90502

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 473 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90502(const char8_t* const S)
```

Лямбда AST · строки 473–475

```
473 Захват лямбды — []
474 Возвращает S[1] != '>' ? 1 : 0
```

<a id="sym-1593593"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90602

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 501 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90602(const char8_t* const S)
```

Лямбда AST · строки 501–505

```
501 Захват лямбды — []
502 Возвращает uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && (Place == EPlace::UTF8 || uint8_t(S[1]) >= 0xA0) ? 2 : 0
```

<a id="sym-1593594"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90702

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 509 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90702(const char8_t* const S)
```

Лямбда AST · строки 509–513

```
509 Захват лямбды — []
510 Возвращает uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF ? 2 : 0
```

<a id="sym-1593595"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90802

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 516 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90802(const char8_t* const S)
```

Лямбда AST · строки 516–520

```
516 Захват лямбды — []
517 Возвращает uint8_t(S[1]) >= 0xA0 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0
```

<a id="sym-1593596"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90902

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 522 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90902(const char8_t* const S)
```

Лямбда AST · строки 522–526

```
522 Захват лямбды — []
523 Возвращает (uint8_t(S[1]) >= 0x80) && (uint8_t(S[1]) <= 0xBF) && (uint8_t(S[2]) >= 0x80) && (uint8_t(S[2]) <= 0xBF) && ((uint8_t(S[1]) != 0x80) || ((uint8_t(S[2]) != 0xA8) && (uint8_t(S[2]) != 0xA9))) ? 3 : 0
```

<a id="sym-1593597"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90a02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 530 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90a02(const char8_t* const S)
```

Лямбда AST · строки 530–534

```
530 Захват лямбды — []
531 Возвращает uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0
```

<a id="sym-1593598"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90b02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 537 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90b02(const char8_t* const S)
```

Лямбда AST · строки 537–541

```
537 Захват лямбды — []
538 Возвращает uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0x9F && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF ? 3 : 0
```

<a id="sym-1593599"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90c02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 543 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90c02(const char8_t* const S)
```

Лямбда AST · строки 543–547

```
543 Захват лямбды — []
544 Возвращает uint8_t(S[1]) >= 0x90 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0
```

<a id="sym-1593600"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90d02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 551 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90d02(const char8_t* const S)
```

Лямбда AST · строки 551–555

```
551 Захват лямбды — []
552 Возвращает uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0xBF && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0
```

<a id="sym-1593601"></a>

## Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90e02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 558 · function

```
uint64_t Verse::Grammar::EncodedLength::SJumpTable::SJumpTable::__anon3587fef90e02(const char8_t* const S)
```

Лямбда AST · строки 558–562

```
558 Захват лямбды — []
559 Возвращает uint8_t(S[1]) >= 0x80 && uint8_t(S[1]) <= 0x8F && uint8_t(S[2]) >= 0x80 && uint8_t(S[2]) <= 0xBF && uint8_t(S[3]) >= 0x80 && uint8_t(S[3]) <= 0xBF ? 4 : 0
```

<a id="sym-1593602"></a>

## Verse::Grammar::SEncoding::SEncoding

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 581 · function

```
Verse::Grammar::SEncoding::SEncoding(EPrec Prec0=EPrec::List,bool AllowIn0=false,bool FollowingIn0=false)
```

AST · строки 581–585

```
583 Инициализирует — : Prec(Prec0) , AllowIn(AllowIn0) , FollowingIn(FollowingIn0)
585 Пустое тело функции.
```

<a id="sym-1593603"></a>

## Verse::Grammar::SEncoding::Fresh

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 586 · function

```
SEncoding Verse::Grammar::SEncoding::Fresh(EPrec Prec1,bool AllowIn1=false,bool FollowingIn0=false) const
```

Возвращает результат SEncoding с аргументами Prec1, AllowIn1 || Prec1 <= EPrec::Def, FollowingIn0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–590

```
589 Возвращает SEncoding(Prec1, AllowIn1 || Prec1 <= EPrec::Def, FollowingIn0)
```

<a id="sym-1593604"></a>

## Verse::Grammar::ParenthesizePrefix

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 592 · function

```
bool Verse::Grammar::ParenthesizePrefix(const SEncoding & Encoding,EPrec StringPrec)
```

Результат определяет оператор < для левого операнда StringPrec и правого операнда Encoding.Prec.

AST · строки 592–595

```
594 Возвращает StringPrec < Encoding.Prec
```

<a id="sym-1593605"></a>

## Verse::Grammar::ParenthesizePostfix

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 596 · function

```
bool Verse::Grammar::ParenthesizePostfix(const SEncoding & Encoding,EPrec StringPrec)
```

AST · строки 596–599

```
598 Возвращает StringPrec < Encoding.Prec || ((Encoding.Prec == EPrec::Less) && (StringPrec == EPrec::Greater))
```

<a id="sym-1593606"></a>

## Verse::Grammar::STokenInfo::PostfixLeftEncoding

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 618 · function

```
SEncoding Verse::Grammar::STokenInfo::PostfixLeftEncoding(const SEncoding & Encoding,bool Parens) const
```

AST · строки 618–626

```
620 Вызывает ULANG_ASSERT(PostfixAssoc == EAssoc::Postfix || PostfixAssoc == EAssoc::InfixLeft || PostfixAssoc == EAssoc::InfixRight)
621 Объявляет — bool AllowIn = Encoding.AllowIn || Encoding.Prec <= EPrec::Def || Parens;
622 Если (PostfixAssoc == EAssoc::Postfix || PostfixAssoc == EAssoc::InfixLeft)
623   Возвращает Encoding.Fresh(PostfixPrec, AllowIn)
624 Иначе
625   Возвращает Encoding.Fresh(EPrec(uint64_t(PostfixPrec) + 1), AllowIn)
```

<a id="sym-1593607"></a>

## Verse::Grammar::STokenInfo::PostfixRightEncoding

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 627 · function

```
SEncoding Verse::Grammar::STokenInfo::PostfixRightEncoding(const SEncoding & Encoding,bool Parens) const
```

AST · строки 627–636

```
629 Вызывает ULANG_ASSERT(PostfixAssoc == EAssoc::InfixLeft || PostfixAssoc == EAssoc::InfixRight)
630 Если (PostfixAssoc == EAssoc::InfixRight)
631   Возвращает Encoding.Fresh(PostfixPrec, false, Encoding.FollowingIn && !Parens)
633 Иначе
634   Возвращает Encoding.Fresh(EPrec(uint64_t(PostfixPrec) + 1), false, Encoding.FollowingIn && !Parens)
```

<a id="sym-1593608"></a>

## Verse::Grammar::STokenInfo::PostfixRightPrec

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 637 · function

```
EPrec Verse::Grammar::STokenInfo::PostfixRightPrec() const
```

AST · строки 637–643

```
639 Вызывает ULANG_ASSERT(PostfixAssoc == EAssoc::InfixLeft || PostfixAssoc == EAssoc::InfixRight)
640 Возвращает PostfixAssoc == EAssoc::InfixRight ? PostfixPrec : EPrec(uint64_t(PostfixPrec) + 1)
```

<a id="sym-1593609"></a>

## Verse::Grammar::SToken::SToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 802 · function

```
Verse::Grammar::SToken::SToken(uint8_t Index0)
```

AST · строки 802–803

```
803 Инициализирует — : Index(Index0)
803 Пустое тело функции.
```

<a id="sym-1593610"></a>

## Verse::Grammar::SToken::SToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 804 · function

```
Verse::Grammar::SToken::SToken(const char8_t * Op)
```

AST · строки 804–814

```
805 Инициализирует — : Index(uint8_t(ArraySize(Tokens) - 1))
807 Цикл — for (; Index >= uint64_t(SToken::FirstParse()); Index--)
808   Цикл — for (uint64_t j = 0;; j++)
809     Если (Tokens[Index].Symbol[j] != char8_t(Op[j]))
810       Выходит из ближайшего цикла или switch — break;
811     Иначе
811       Если (!Op[j])
812         Завершает вызов без значения
813 Записывает в Index значение 0
```

<a id="sym-1593611"></a>

## Verse::Grammar::SToken::operator uint8_t

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 815 · function

```
Verse::Grammar::SToken::operator uint8_t() const
```

Границы Ctags · строки 815–815

```
815 Возвращает Index
```

<a id="sym-1593612"></a>

## Verse::Grammar::SToken::None

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 816 · function

```
SToken Verse::Grammar::SToken::None()
```

AST · строки 816–816

```
816 Возвращает SToken(uint8_t(0))
```

<a id="sym-1593613"></a>

## Verse::Grammar::SToken::End

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 817 · function

```
SToken Verse::Grammar::SToken::End()
```

Возвращает результат SToken с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–817

```
817 Возвращает SToken(1)
```

<a id="sym-1593614"></a>

## Verse::Grammar::SToken::NewLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 818 · function

```
SToken Verse::Grammar::SToken::NewLine()
```

Возвращает результат SToken с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–818

```
818 Возвращает SToken(2)
```

<a id="sym-1593615"></a>

## Verse::Grammar::SToken::Alpha

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 819 · function

```
SToken Verse::Grammar::SToken::Alpha()
```

Возвращает результат SToken с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–819

```
819 Возвращает SToken(3)
```

<a id="sym-1593616"></a>

## Verse::Grammar::SToken::Digit

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 820 · function

```
SToken Verse::Grammar::SToken::Digit()
```

Возвращает результат SToken с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–820

```
820 Возвращает SToken(4)
```

<a id="sym-1593617"></a>

## Verse::Grammar::SToken::FirstParse

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 821 · function

```
SToken Verse::Grammar::SToken::FirstParse()
```

Возвращает результат SToken с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–821

```
821 Возвращает SToken(5)
```

<a id="sym-1593618"></a>

## Verse::Grammar::SToken::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 822 · function

```
Verse::Grammar::SToken::operator bool() const
```

Результат определяет оператор != для левого операнда Index и правого операнда 0.

Границы Ctags · строки 822–822

```
822 Возвращает Index != 0
```

<a id="sym-1593619"></a>

## Verse::Grammar::SToken::operator ->

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 823 · function

```
const STokenInfo * Verse::Grammar::SToken::operator ->() const
```

AST · строки 823–823

```
823 Возвращает &Tokens[Index]
```

<a id="sym-1593620"></a>

## Verse::Grammar::STokenSet::STokenSet

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 829 · function

```
Verse::Grammar::STokenSet::STokenSet()
```

AST · строки 829–830

```
830 Инициализирует — : Bits{0, 0}
830 Пустое тело функции.
```

<a id="sym-1593621"></a>

## Verse::Grammar::STokenSet::STokenSet

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 832 · function

```
Verse::Grammar::STokenSet::STokenSet(SToken Token,RestTokenTypes...RestTokens)
```

AST · строки 832–836

```
833 Инициализирует — : STokenSet(RestTokens...)
835 Обновляет Bits[uint8_t(Token) / 64] операцией |= с 1LL << (uint8_t(Token) & 63)
```

<a id="sym-1593622"></a>

## Verse::Grammar::STokenSet::STokenSet

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 838 · function

```
Verse::Grammar::STokenSet::STokenSet(const char8_t * TokenStr,RestTokenTypes...RestTokens)
```

AST · строки 838–840

```
840 Инициализирует — : STokenSet(SToken(TokenStr), RestTokens...)
840 Пустое тело функции.
```

<a id="sym-1593623"></a>

## Verse::Grammar::STokenSet::Has

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 841 · function

```
bool Verse::Grammar::STokenSet::Has(SToken T) const
```

AST · строки 841–844

```
843 Возвращает Bits[uint8_t(T) / 64] & (1LL << (uint8_t(T) & 63))
```

<a id="sym-1593624"></a>

## Verse::Grammar::STokenSet::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 845 · function

```
Verse::Grammar::STokenSet::operator bool() const
```

Границы Ctags · строки 845–845

```
845 Возвращает Bits[0] || Bits[1]
```

<a id="sym-1593625"></a>

## Verse::Grammar::STokenSet::operator &

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 846 · function

```
STokenSet Verse::Grammar::STokenSet::operator &(const STokenSet & Other) const
```

Возвращает результат STokenSet с аргументами Bits[0] & Other.Bits[0], Bits[1] & Other.Bits[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает STokenSet(Bits[0] & Other.Bits[0], Bits[1] & Other.Bits[1])
```

<a id="sym-1593626"></a>

## Verse::Grammar::STokenSet::operator |

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 850 · function

```
STokenSet Verse::Grammar::STokenSet::operator |(const STokenSet & Other) const
```

Возвращает результат STokenSet с аргументами Bits[0] | Other.Bits[0], Bits[1] | Other.Bits[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает STokenSet(Bits[0] | Other.Bits[0], Bits[1] | Other.Bits[1])
```

<a id="sym-1593627"></a>

## Verse::Grammar::STokenSet::operator ~

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 854 · function

```
STokenSet Verse::Grammar::STokenSet::operator ~() const
```

Возвращает результат STokenSet с аргументами ~Bits[0], ~Bits[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–857

```
856 Возвращает STokenSet(~Bits[0], ~Bits[1])
```

<a id="sym-1593628"></a>

## Verse::Grammar::STokenSet::STokenSet

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 860 · function

```
Verse::Grammar::STokenSet::STokenSet(uint64_t Bits0,uint64_t Bits1)
```

AST · строки 860–861

```
861 Инициализирует — : Bits{Bits0, Bits1}
861 Пустое тело функции.
```

<a id="sym-1593629"></a>

## Verse::Grammar::CParserBase::SCursor::operator []

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 907 · function

```
char8_t Verse::Grammar::CParserBase::SCursor::operator [](int64_t Offset) const
```

Возвращает результат индексирования Pos значением Offset. Проверка допустимости индекса внутри оператора [] зависит от типа Pos.

AST · строки 907–907

```
907 Возвращает Pos[Offset]
```

<a id="sym-1593630"></a>

## Verse::Grammar::CParserBase::SCursor::SnippedNewLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 908 · function

```
bool Verse::Grammar::CParserBase::SCursor::SnippedNewLine() const
```

Результат определяет оператор > для левого операнда NextLineStart и правого операнда Pos.

AST · строки 908–908

```
908 Возвращает NextLineStart > Pos
```

<a id="sym-1593631"></a>

## Verse::Grammar::CParserBase::SPoint::SPoint

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 916 · function

```
Verse::Grammar::CParserBase::SPoint::SPoint(const char8_t * Pos0,uint64_t Line0,uint64_t Column0)
```

AST · строки 916–919

```
917 Инициализирует — : Pos(Pos0) , Line(Line0) , Column(Column0)
919 Пустое тело функции.
```

<a id="sym-1593632"></a>

## Verse::Grammar::CParserBase::SPoint::SPoint

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 920 · function

```
Verse::Grammar::CParserBase::SPoint::SPoint(const SCursor & Cursor)
```

AST · строки 920–925

```
921 Инициализирует — : Pos(Cursor.SnippedNewLine() ? Cursor.NextLineStart : Cursor.Pos) , Line(Cursor.SnippedNewLine() ? Cursor.Line + 1 : Cursor.Line) , Column(Cursor.SnippedNewLine() ? 1 : uint64_t(Cursor.Pos - Cursor.LineStart + 1))
925 Пустое тело функции.
```

<a id="sym-1593633"></a>

## Verse::Grammar::CParserBase::SPoint::Start

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 926 · function

```
SPoint Verse::Grammar::CParserBase::SPoint::Start(const SSnippet & Snippet)
```

AST · строки 926–929

```
928 Возвращает SPoint{Snippet.Text.Start, Snippet.StartLine, Snippet.StartColumn}
```

<a id="sym-1593634"></a>

## Verse::Grammar::CParserBase::SPoint::Stop

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 930 · function

```
SPoint Verse::Grammar::CParserBase::SPoint::Stop(const SSnippet & Snippet)
```

AST · строки 930–933

```
932 Возвращает SPoint{Snippet.Text.Stop, Snippet.StopLine, Snippet.StopColumn}
```

<a id="sym-1593635"></a>

## Verse::Grammar::CParserBase::SContext::SContext

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 946 · function

```
Verse::Grammar::CParserBase::SContext::SContext()
```

AST · строки 946–950

```
947 Инициализирует — : BlockInd{u8""} , TrimInd{u8""} , Nest(true) , LinePrefix(true)
950 Пустое тело функции.
```

<a id="sym-1593636"></a>

## Verse::Grammar::CParserBase::ParseToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 956 · function

```
SToken Verse::Grammar::CParserBase::ParseToken(const char8_t * Start,uint64_t & Size)
```

AST · строки 956–973

```
958 Если (Start[0] == 0)
959   Возвращает Size = 0, SToken::End()
960 Цикл — for (uint8_t i = FirstToken[uint8_t(Start[0])]; i; i = NextToken[i])
962   Если (i < SToken::FirstParse())
963     Возвращает Size = 0, SToken(i)
964   Объявляет — auto Symbol = Tokens[i].Symbol;
965   Объявляет — uint64_t j;
966   Цикл — for (j = 0; Symbol[j] && Start[j] == Symbol[j]; j++)
967     Операция — ;
968   Если (Symbol[j] || (IsAlnum(Symbol[0]) && IsAlnum(Start[j])))
969     Переходит к следующей итерации — continue;
970   Возвращает Size = j, SToken(i)
972 Возвращает Size = 0, SToken::None()
```

<a id="sym-1593637"></a>

## Verse::Grammar::CParserBase::CParserBase

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 982 · function

```
Verse::Grammar::CParserBase::CParserBase(uint64_t InputLength0,const char8_t * InputString0,uint64_t Line0=1)
```

AST · строки 982–1007

```
984 Инициализирует — : FirstToken{} , NextToken{} , Cursor{InputString0, InputString0, InputString0, SToken::None(), 0, Line0} , InputLength(InputLength0) , InputString(InputString0)
991 Вызывает ULANG_ASSERT(InputString != nullptr)
992 Вызывает ULANG_ASSERT(InputString[InputLength] == 0)
993 Цикл — for (uint64_t c = 0u; c < 128u; c++)
994   Записывает в FirstToken[c] значение IsNewLine(char8_t(c)) ? SToken::NewLine() : IsEnding(char8_t(c)) ? SToken::End() : IsAlpha(char8_t(c)) ? SToken::Alpha() : IsDigit(char8_t(c)) ? SToken::Digit() : SToken::None()
999 Цикл — for (auto Token = uint8_t(SToken::FirstParse()); Token < ArraySize(Tokens); Token++)
1002   Объявляет — auto& First = FirstToken[uint64_t(Tokens[Token].Symbol[0])];
1003   Если (First)
1004     Записывает в NextToken[Token] значение First
1005   Записывает в First значение SToken(Token)
```

<a id="sym-1593638"></a>

## Verse::Grammar::CParserBase::Next

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1010 · function

```
void Verse::Grammar::CParserBase::Next(uint64_t n)
```

AST · строки 1010–1017

```
1012 Цикл с условием — while (n--)
1014   Вызывает ULANG_ASSERT(Cursor[0] != 0)
1015   Операция — Cursor.Pos++
```

<a id="sym-1593639"></a>

## Verse::Grammar::CParserBase::Eat

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1018 · function

```
bool Verse::Grammar::CParserBase::Eat(const char8_t * s)
```

AST · строки 1018–1025

```
1020 Объявляет — uint64_t n;
1021 Цикл — for (n = 0; s[n]; n++)
1022   Если (Cursor[n] != s[n])
1023     Возвращает false
1024 Возвращает Cursor.Pos += n, true
```

<a id="sym-1593640"></a>

## Verse::Grammar::CParserBase::EatToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1026 · function

```
void Verse::Grammar::CParserBase::EatToken()
```

AST · строки 1026–1026

```
1026 Обновляет Cursor.Pos операцией += с Cursor.TokenSize
```

<a id="sym-1593641"></a>

## Verse::Grammar::CParserBase::Snip

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1029 · function

```
SSnippet Verse::Grammar::CParserBase::Snip(const SPoint & Start,const SPoint & Stop)
```

AST · строки 1029–1033

```
1031 Возвращает SSnippet{Start.Pos, Stop.Pos, Start.Line, Stop.Line, Start.Column, Stop.Column}
```

<a id="sym-1593642"></a>

## Verse::Grammar::CParserBase::Snip

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1034 · function

```
SSnippet Verse::Grammar::CParserBase::Snip(const SPoint & Start) const
```

Возвращает результат Snip с аргументами Start, Cursor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1034

```
1034 Возвращает Snip(Start, Cursor)
```

<a id="sym-1593643"></a>

## Verse::Grammar::CParserBase::Snip

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1035 · function

```
SSnippet Verse::Grammar::CParserBase::Snip() const
```

Возвращает результат Snip с аргументами Cursor, Cursor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1035

```
1035 Возвращает Snip(Cursor, Cursor)
```

<a id="sym-1593644"></a>

## Verse::Grammar::CParserBase::CursorQuote

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1036 · function

```
SText Verse::Grammar::CParserBase::CursorQuote()
```

AST · строки 1036–1041

```
1038 Объявляет — static const SText Quote[2] = {u8"", u8"\""};
1039 Объявляет — const uint8_t Cur0 = uint8_t(Cursor[0]);
1040 Возвращает Quote[Cur0 > 0x20 && Cur0 != '"' && Cur0 < 0x7F]
```

<a id="sym-1593645"></a>

## Verse::Grammar::CParserBase::CursorText

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1042 · function

```
SText Verse::Grammar::CParserBase::CursorText()
```

AST · строки 1042–1076

```
1044 Объявляет — const uint8_t Cur0 = uint8_t(Cursor[0]);
1047 Если ((Cur0 == '#' && Cursor[1] == '>') || (Cur0 == '<' && Cursor[1] == '#'))
1048   Возвращает SText(Cursor.Pos, Cursor.Pos + 2)
1049 Если (IsAlpha(Cur0))
1051   Объявляет — uint64_t n = 1;
1052   Цикл с условием — while (IsAlnum(Cursor[n]))
1053     Операция — n++
1054   Возвращает SText(Cursor.Pos, Cursor.Pos + n)
1056 Если (Cur0 > 0x20 && Cur0 <= 0x7E)
1057   Возвращает SText(Cursor.Pos, Cursor.Pos + 1)
1060 Если (Cur0 == '"')
1061   Возвращает u8"'\"'"
1062 Иначе
1062   Если (Cur0 >= 128 && EncodedLength<EPlace::Printable>(Cursor.Pos))
1063     Возвращает u8"unicode character"
1064   Иначе
1064     Если (Cur0 >= 128)
1065       Возвращает u8"non-unicode character sequence"
1066     Иначе
1066       Если (Cur0 == '\r' || Cur0 == '\n')
1067         Возвращает u8"end of line"
1068       Иначе
1068         Если (Cur0 == '\t')
1069           Возвращает u8"tab"
1070         Иначе
1070           Если (Cur0 == ' ')
1071             Возвращает u8"space"
1072           Иначе
1072             Если (Cur0 == 0)
1073               Возвращает u8"end of file"
1074             Иначе
1075               Возвращает u8"ASCII control character"
```

<a id="sym-1593646"></a>

## Verse::Grammar::CParser::CParser

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1093 · function

```
Verse::Grammar::CParser::CParser(const GeneratorType & Gen0,uint64_t n,const char8_t * Source0,uint64_t StartLine=1)
```

AST · строки 1093–1100

```
1095 Инициализирует — : // Accounts for null `Source0` which often occurs with empty files / // etc. CParserBase(n, Source0 ? Source0 : u8"", StartLine) , Gen(Gen0)
1099 Пустое тело функции.
```

<a id="sym-1593647"></a>

## Verse::Grammar::CParser::STrailing::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1108 · function

```
Verse::Grammar::CParser::STrailing::operator bool() const
```

Возвращает результат bool с аргументами TrailingStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1108–1108

```
1108 Возвращает bool(TrailingStart)
```

<a id="sym-1593648"></a>

## Verse::Grammar::CParser::STrailing::MoveFrom

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1109 · function

```
void Verse::Grammar::CParser::STrailing::MoveFrom(STrailing & Source)
```

AST · строки 1109–1115

```
1111 Вызывает ULANG_ASSERT(!TrailingStart)
1112 Записывает в TrailingStart значение Source.TrailingStart
1113 Записывает в TrailingCapture значение Source.TrailingCapture
1114 Записывает в Source.TrailingStart значение SNothing{}
```

<a id="sym-1593649"></a>

## Verse::Grammar::CParser::SExpr::SExpr

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1147 · function

```
Verse::Grammar::CParser::SExpr::SExpr(EPrec FinishPrec0,const SCursor & Start0,SExpr * OuterExpr0,STokenSet AllowPostfixes0=STokenSet{},SExpr * QualIdentTarget0=nullptr)
```

AST · строки 1147–1157

```
1150 Инициализирует — : Start(Start0) , FinishPrec(FinishPrec0) , OuterExpr(OuterExpr0) , AllowPostfixes(AllowPostfixes0) , MarkupFinished(false) , ExprStop(false) , OuterMarkup(nullptr) , QualIdentTarget(QualIdentTarget0)
1157 Пустое тело функции.
```

<a id="sym-1593650"></a>

## Verse::Grammar::CParser::SExpr::operator *

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1158 · function

```
SyntaxType Verse::Grammar::CParser::SExpr::operator *() const
```

AST · строки 1158–1158

```
1158 Возвращает *ExprSyntax
```

<a id="sym-1593651"></a>

## Verse::Grammar::CParser::SExpr::~SExpr

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1161 · prototype

```
Verse::Grammar::CParser::SExpr::~SExpr()
```

Явное объявление · строки 1161–1161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1593652"></a>

## Verse::Grammar::CParser::SExpr::OnFinish

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1162 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::SExpr::OnFinish(CParser &)
```

AST · строки 1162–1169

```
1164 Вызывает ULANG_ASSERT(!Finished)
1165 Вызывает ULANG_ASSERT(!OuterExpr || !OuterExpr->Finished)
1166 Вызывает ULANG_ASSERT(Trailing)
1167 Записывает в Finished значение *Trailing.TrailingStart
1168 Возвращает SNothing{}
```

<a id="sym-1593653"></a>

## Verse::Grammar::CParser::UpdateToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1173 · function

```
void Verse::Grammar::CParser::UpdateToken()
```

AST · строки 1173–1190

```
1175 Записывает в Cursor.Token значение ParseToken(Cursor.Pos, Cursor.TokenSize)
1176 Если (IsAlpha(Cursor.Token->Symbol[0]))
1182   Объявляет — SCursor KeyStart = Cursor;
1183   Вызывает EatToken()
1184   Объявляет — auto SpaceResult = Space();
1185   Объявляет — auto IsIdentifier = Cursor.Token == SToken(u8":=");
1186   Записывает в Cursor значение KeyStart
1187   Если (SpaceResult && IsIdentifier)
1188     Записывает в Cursor.Token значение SToken::Alpha()
```

<a id="sym-1593654"></a>

## Verse::Grammar::CParser::CheckToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1191 · function

```
bool Verse::Grammar::CParser::CheckToken()
```

AST · строки 1191–1196

```
1193 Объявляет — auto SavedToken = Cursor.Token;
1194 Вызывает UpdateToken()
1195 Возвращает Cursor.Token == SavedToken
```

<a id="sym-1593655"></a>

## Verse::Grammar::CParser::Require

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1199 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Require(const char8_t * Value,ErrorType (CParser::* OnError)(SText What))
```

AST с фрагментами · строки 1199–1205

```
1202 Если (!Eat(Value))
1203   Возвращает (this->*OnError)(Value)
1204 Возвращает SNothing{}
```

<a id="sym-1593656"></a>

## Verse::Grammar::CParser::RequireClose

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1206 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::RequireClose(SCursor Start,const char8_t * Open,const char8_t * Close,ErrorType (CParser::* OnError)(SText))
```

AST с фрагментами · строки 1206–1216

```
1210 Если (Eat(Close))
1211   Возвращает SNothing{}
1212 Иначе
1212   Если (!Ending())
1213     Возвращает (this->*OnError)(Close)
1214   Иначе
1215     Возвращает Cursor = Start, S80(Open)
```

<a id="sym-1593657"></a>

## Verse::Grammar::CParser::SnipFinished

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1219 · function

```
SSnippet Verse::Grammar::CParser::SnipFinished(const SCursor & Start,const SExpr & End)
```

Возвращает результат Snip с аргументами Start, *End.Finished. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1219–1222

```
1221 Возвращает Snip(Start, *End.Finished)
```

<a id="sym-1593658"></a>

## Verse::Grammar::CParser::SnipFinished

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1223 · function

```
SSnippet Verse::Grammar::CParser::SnipFinished(const SCursor & Start,const SBlockInternal & End)
```

Возвращает результат Snip с аргументами Start, *End.BlockTrailing.TrailingStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1223–1226

```
1225 Возвращает Snip(Start, *End.BlockTrailing.TrailingStart)
```

<a id="sym-1593659"></a>

## Verse::Grammar::CParser::SpaceTrailing

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1229 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::SpaceTrailing(STrailing & Trailing)
```

AST · строки 1229–1235

```
1231 Вызывает ULANG_ASSERT(!Trailing)
1232 Записывает в Trailing.TrailingStart значение Cursor
1233 Вызывает ULANG_GRAMMAR_RUN(Space(Trailing.TrailingCapture))
1234 Возвращает SNothing{}
```

<a id="sym-1593660"></a>

## Verse::Grammar::CParser::UpdateFrom

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1236 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::UpdateFrom(SExpr & Target,STrailing & Source,const ResultOf<SyntaxType> & SyntaxResult)
```

AST · строки 1236–1244

```
1239 Вызывает ULANG_ASSERT(Source)
1240 Вызывает ULANG_ASSERT(!Target.Finished && !Target.Trailing)
1241 Вызывает Target.Trailing.MoveFrom(Source)
1242 Вызывает ULANG_GRAMMAR_SET(Target.ExprSyntax, SyntaxResult)
1243 Возвращает SNothing{}
```

<a id="sym-1593661"></a>

## Verse::Grammar::CParser::UpdateSpaceTrailing

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1246 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::UpdateSpaceTrailing(SExpr & Target,const ResultOf<SyntaxType> & SyntaxResult)
```

AST · строки 1246–1253

```
1248 Вызывает ULANG_ASSERT(!Target.Finished)
1249 Вызывает ULANG_ASSERT(!Target.Trailing)
1250 Вызывает ULANG_GRAMMAR_SET(Target.ExprSyntax, SyntaxResult)
1251 Вызывает ULANG_GRAMMAR_RUN(SpaceTrailing(Target.Trailing))
1252 Возвращает SNothing{}
```

<a id="sym-1593662"></a>

## Verse::Grammar::CParser::ApplyTrailing

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1254 · function

```
SyntaxType Verse::Grammar::CParser::ApplyTrailing(SExpr & Target,bool FinishingNow=false)
```

AST · строки 1254–1261

```
1256 Вызывает ULANG_ASSERT(!Target.Finished || FinishingNow)
1257 Вызывает ULANG_ASSERT(Target.Trailing)
1258 Записывает в Target.ExprSyntax значение Gen.Trailing(*Target, Target.Trailing.TrailingCapture)
1259 Записывает в Target.Trailing значение STrailing{}
1260 Возвращает *Target
```

<a id="sym-1593663"></a>

## Verse::Grammar::CParser::ApplyTrailing

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1262 · function

```
void Verse::Grammar::CParser::ApplyTrailing(SBlockInternal & Block0,const SPoint & TrailingEnd)
```

AST · строки 1262–1272

```
1264 Если (Block0.Punctuation != EPunctuation::None)
1265   Вызывает Gen.CaptureAppend(Block0.PunctuationTrailing, Block0.BlockTrailing.TrailingCapture)
1267 Иначе
1268   Вызывает Gen.CaptureAppend(Block0.ElementsTrailing, Block0.BlockTrailing.TrailingCapture)
1270 Записывает в Block0.BlockSnippet значение Snip(SPoint::Start(Block0.BlockSnippet), TrailingEnd)
1271 Записывает в Block0.BlockTrailing значение STrailing{}
```

<a id="sym-1593664"></a>

## Verse::Grammar::CParser::S01

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1275 · function

```
auto Verse::Grammar::CParser::S01()
```

AST · строки 1275–1279

```
1277 Возвращает Gen.Err(Snip(), "S01", "Source must be ASCII or Unicode UTF-8 format")
```

<a id="sym-1593665"></a>

## Verse::Grammar::CParser::S02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1280 · function

```
auto Verse::Grammar::CParser::S02()
```

AST · строки 1280–1284

```
1282 Возвращает Gen.Err(Snip(), "S02", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " in block comment")
```

<a id="sym-1593666"></a>

## Verse::Grammar::CParser::S03

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1285 · function

```
auto Verse::Grammar::CParser::S03()
```

AST · строки 1285–1289

```
1287 Возвращает Gen.Err(Snip(), "S03", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " in line comment")
```

<a id="sym-1593667"></a>

## Verse::Grammar::CParser::S04

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1290 · function

```
auto Verse::Grammar::CParser::S04()
```

AST · строки 1290–1294

```
1292 Возвращает Gen.Err(Snip(), "S04", "Block comment beginning at \"<#\" never ends")
```

<a id="sym-1593668"></a>

## Verse::Grammar::CParser::S05

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1295 · function

```
auto Verse::Grammar::CParser::S05()
```

AST · строки 1295–1298

```
1297 Возвращает Gen.Err(Snip(), "S05", "Ending \"#>\" is outside of block comment")
```

<a id="sym-1593669"></a>

## Verse::Grammar::CParser::S06

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1299 · function

```
auto Verse::Grammar::CParser::S06()
```

AST · строки 1299–1303

```
1301 Возвращает Gen.Err(Snip(), "S06", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " in indented comment")
```

<a id="sym-1593670"></a>

## Verse::Grammar::CParser::S15

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1306 · function

```
auto Verse::Grammar::CParser::S15()
```

AST · строки 1306–1310

```
1308 Возвращает Gen.Err(Snip(), "S15", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " following number.")
```

<a id="sym-1593671"></a>

## Verse::Grammar::CParser::S16

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1311 · function

```
auto Verse::Grammar::CParser::S16()
```

AST · строки 1311–1315

```
1313 Возвращает Gen.Err(Snip(), "S15", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " following character.")
```

<a id="sym-1593672"></a>

## Verse::Grammar::CParser::S18

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1316 · function

```
auto Verse::Grammar::CParser::S18()
```

AST · строки 1316–1321

```
1318 Возвращает Gen.Err(Snip(), "S18", "Character code unit octet must be 1-2 digits in the range " "0o0 to 0oFF")
```

<a id="sym-1593673"></a>

## Verse::Grammar::CParser::S19

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1322 · function

```
auto Verse::Grammar::CParser::S19()
```

AST · строки 1322–1327

```
1324 Возвращает Gen.Err( Snip(), "S19", "Unicode code point must be 1-6 digits in the range 0u0 to 0u10FFFF")
```

<a id="sym-1593674"></a>

## Verse::Grammar::CParser::S20

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1330 · function

```
auto Verse::Grammar::CParser::S20(SText What)
```

AST · строки 1330–1335

```
1332 Возвращает Gen.Err(Snip(), "S20", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing identifier following \"", What, "\"")
```

<a id="sym-1593675"></a>

## Verse::Grammar::CParser::S23

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1336 · function

```
auto Verse::Grammar::CParser::S23(SText What)
```

AST · строки 1336–1340

```
1338 Возвращает Gen.Err(Snip(), "S23", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing \"", What, "\" in qualifier")
```

<a id="sym-1593676"></a>

## Verse::Grammar::CParser::S24

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1341 · function

```
auto Verse::Grammar::CParser::S24(SText What)
```

AST · строки 1341–1346

```
1343 Возвращает Gen.Err(Snip(), "S24", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing \"", What, "\" in quoted identifier")
```

<a id="sym-1593677"></a>

## Verse::Grammar::CParser::S25

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1347 · function

```
auto Verse::Grammar::CParser::S25(SText What)
```

AST · строки 1347–1351

```
1349 Возвращает Gen.Err(Snip(), "S25", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing \"", What, "\" in path literal")
```

<a id="sym-1593678"></a>

## Verse::Grammar::CParser::S26

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1352 · function

```
auto Verse::Grammar::CParser::S26(SText What)
```

AST · строки 1352–1356

```
1354 Возвращает Gen.Err(Snip(), "S26", "Missing label in path following \"", What, "\"")
```

<a id="sym-1593679"></a>

## Verse::Grammar::CParser::S30

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1359 · function

```
auto Verse::Grammar::CParser::S30()
```

AST · строки 1359–1363

```
1361 Возвращает Gen.Err(Snip(), "S30", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " in character literal")
```

<a id="sym-1593680"></a>

## Verse::Grammar::CParser::S31

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1364 · function

```
auto Verse::Grammar::CParser::S31(SText)
```

AST · строки 1364–1367

```
1366 Возвращает Gen.Err(Snip(), "S31", "Missing \"'\" in character literal")
```

<a id="sym-1593681"></a>

## Verse::Grammar::CParser::S32

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1368 · function

```
auto Verse::Grammar::CParser::S32(SText)
```

AST · строки 1368–1372

```
1370 Возвращает Gen.Err(Snip(), "S32", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing end quote in string literal")
```

<a id="sym-1593682"></a>

## Verse::Grammar::CParser::S34

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1373 · function

```
auto Verse::Grammar::CParser::S34()
```

AST · строки 1373–1377

```
1375 Возвращает Gen.Err(Snip(), "S34", "Bad character escape \"\\\" followed by ", CursorQuote(), CursorText(), CursorQuote())
```

<a id="sym-1593683"></a>

## Verse::Grammar::CParser::S40

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1380 · function

```
auto Verse::Grammar::CParser::S40()
```

AST · строки 1380–1384

```
1382 Возвращает Gen.Err(Snip(), "S40", "Missing markup tag preceding ", CursorQuote(), CursorText(), CursorQuote())
```

<a id="sym-1593684"></a>

## Verse::Grammar::CParser::S41

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1385 · function

```
auto Verse::Grammar::CParser::S41()
```

AST · строки 1385–1389

```
1387 Возвращает Gen.Err(Snip(), "S41", "Bad markup expression preceding ", CursorQuote(), CursorText(), CursorQuote())
```

<a id="sym-1593685"></a>

## Verse::Grammar::CParser::S42

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1390 · function

```
auto Verse::Grammar::CParser::S42()
```

AST · строки 1390–1394

```
1392 Возвращает Gen.Err(Snip(), "S42", "Unexpected markup end tag outside of markup")
```

<a id="sym-1593686"></a>

## Verse::Grammar::CParser::S43

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1395 · function

```
auto Verse::Grammar::CParser::S43(SText Tag,SText Id)
```

AST · строки 1395–1399

```
1397 Возвращает Gen.Err(Snip(), "S43", "Markup started with \"<", Tag, ">\" tag but ended in mismatched \"</", Id, ">\" tag")
```

<a id="sym-1593687"></a>

## Verse::Grammar::CParser::S44

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1400 · function

```
auto Verse::Grammar::CParser::S44(SText What)
```

AST · строки 1400–1405

```
1402 Возвращает Gen.Err(Snip(), "S44", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing \"", What, "\" in markup end tag")
```

<a id="sym-1593688"></a>

## Verse::Grammar::CParser::S46

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1406 · function

```
auto Verse::Grammar::CParser::S46()
```

AST · строки 1406–1411

```
1408 Возвращает Gen.Err(Snip(), "S46", "Expected indented markup following \":>\" but got ", CursorQuote(), CursorText(), CursorQuote())
```

<a id="sym-1593689"></a>

## Verse::Grammar::CParser::S51

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1414 · function

```
auto Verse::Grammar::CParser::S51(SText What)
```

AST · строки 1414–1418

```
1416 Возвращает Gen.Err(Snip(), "S51", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing \"", What, "\" in markup")
```

<a id="sym-1593690"></a>

## Verse::Grammar::CParser::S52

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1419 · function

```
auto Verse::Grammar::CParser::S52(SText)
```

AST · строки 1419–1423

```
1421 Возвращает Gen.Err(Snip(), "S52", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing markup end tag")
```

<a id="sym-1593691"></a>

## Verse::Grammar::CParser::S54

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1424 · function

```
auto Verse::Grammar::CParser::S54()
```

AST · строки 1424–1428

```
1426 Возвращает Gen.Err(Snip(), "S54", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " in indented markup")
```

<a id="sym-1593692"></a>

## Verse::Grammar::CParser::S57

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1429 · function

```
auto Verse::Grammar::CParser::S57()
```

AST · строки 1429–1435

```
1431 Возвращает Gen.Err(Snip(), "S57", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " or missing ending \";\" or newline following \"&\" markup " "escape expression")
```

<a id="sym-1593693"></a>

## Verse::Grammar::CParser::S58

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1436 · function

```
auto Verse::Grammar::CParser::S58()
```

AST · строки 1436–1441

```
1438 Возвращает Gen.Err(Snip(), "S58", "Markup list separator \"~\" is only allowed in markup " "beginning with \"~\"; elsewhere escape it using \"\\~\"")
```

<a id="sym-1593694"></a>

## Verse::Grammar::CParser::S60

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1444 · function

```
auto Verse::Grammar::CParser::S60(SText What,SText Op)
```

AST · строки 1444–1448

```
1446 Возвращает Gen.Err(Snip(), "S60", "Precedence doesn't allow \"", Op, "\" following \"", What, "\"")
```

<a id="sym-1593695"></a>

## Verse::Grammar::CParser::S61

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1449 · function

```
auto Verse::Grammar::CParser::S61(SText Op)
```

AST · строки 1449–1452

```
1451 Возвращает Gen.Err(Snip(), "S61", "Precedence doesn't allow \"", Op, "\" here")
```

<a id="sym-1593696"></a>

## Verse::Grammar::CParser::S62

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1453 · function

```
auto Verse::Grammar::CParser::S62()
```

AST · строки 1453–1457

```
1455 Возвращает Gen.Err(Snip(), "S62", "Verse uses 'and', 'or', 'not' instead of '&&', '||', '!'.")
```

<a id="sym-1593697"></a>

## Verse::Grammar::CParser::S64

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1458 · function

```
auto Verse::Grammar::CParser::S64(SText,SText Op)
```

AST · строки 1458–1462

```
1460 Возвращает Gen.Err(Snip(), "S64", "Precedence doesn't allow \"", Op, "\" in markup tag expression")
```

<a id="sym-1593698"></a>

## Verse::Grammar::CParser::S65

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1463 · function

```
auto Verse::Grammar::CParser::S65()
```

AST · строки 1463–1466

```
1465 Возвращает Gen.Err(Snip(), "S65", "Use a=b for comparison, not a==b")
```

<a id="sym-1593699"></a>

## Verse::Grammar::CParser::S66

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1467 · function

```
auto Verse::Grammar::CParser::S66(SText Op)
```

AST · строки 1467–1471

```
1469 Возвращает Gen.Err(Snip(), "S66", "Use 'set' before \"", Op, "\" to update variables")
```

<a id="sym-1593700"></a>

## Verse::Grammar::CParser::S67

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1472 · function

```
auto Verse::Grammar::CParser::S67()
```

AST · строки 1472–1477

```
1474 Возвращает Gen.Err( Snip(), "S67", "Prefix attribute must be followed by identifier declaration")
```

<a id="sym-1593701"></a>

## Verse::Grammar::CParser::S68

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1478 · function

```
auto Verse::Grammar::CParser::S68()
```

AST · строки 1478–1481

```
1480 Возвращает Gen.Err(Snip(), "S68", "Use # for line comment, not //")
```

<a id="sym-1593702"></a>

## Verse::Grammar::CParser::S70

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1484 · function

```
auto Verse::Grammar::CParser::S70(SText)
```

AST · строки 1484–1488

```
1486 Возвращает Gen.Err(Snip(), "S70", "Expected expression, got ", CursorQuote(), CursorText(), CursorQuote(), " at top level of program")
```

<a id="sym-1593703"></a>

## Verse::Grammar::CParser::S71

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1489 · function

```
auto Verse::Grammar::CParser::S71(SText What)
```

AST · строки 1489–1493

```
1491 Возвращает Gen.Err(Snip(), "S71", "Expected expression, got ", CursorQuote(), CursorText(), CursorQuote(), " following \"", What, "\"")
```

<a id="sym-1593704"></a>

## Verse::Grammar::CParser::S74

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1494 · function

```
auto Verse::Grammar::CParser::S74(SText)
```

AST · строки 1494–1498

```
1496 Возвращает Gen.Err(Snip(), "S74", "Expected markup tag expression, got ", CursorQuote(), CursorText(), CursorQuote())
```

<a id="sym-1593705"></a>

## Verse::Grammar::CParser::S76

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1499 · function

```
auto Verse::Grammar::CParser::S76(SText What)
```

AST · строки 1499–1503

```
1501 Возвращает Gen.Err(Snip(), "S76", "Expected block, got ", CursorQuote(), CursorText(), CursorQuote(), " following \"", What, "\"")
```

<a id="sym-1593706"></a>

## Verse::Grammar::CParser::S77

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1504 · function

```
auto Verse::Grammar::CParser::S77()
```

AST · строки 1504–1508

```
1506 Возвращает Gen.Err(Snip(), "S77", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), " following expression")
```

<a id="sym-1593707"></a>

## Verse::Grammar::CParser::S78

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1509 · function

```
auto Verse::Grammar::CParser::S78()
```

AST · строки 1509–1512

```
1511 Возвращает Gen.Err(Snip(), "S78", "Expected <specifier> following \"with\"")
```

<a id="sym-1593708"></a>

## Verse::Grammar::CParser::S79

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1513 · function

```
auto Verse::Grammar::CParser::S79()
```

AST · строки 1513–1517

```
1515 Возвращает Gen.Err(Snip(), "S79", "Unexpected ", CursorQuote(), CursorText(), CursorQuote(), "or missing \">\" following specifier")
```

<a id="sym-1593709"></a>

## Verse::Grammar::CParser::S80

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1520 · function

```
auto Verse::Grammar::CParser::S80(SText What)
```

AST · строки 1520–1524

```
1522 Возвращает Gen.Err(Snip(), "S80", "Block starting in \"", What, "\" never ends")
```

<a id="sym-1593710"></a>

## Verse::Grammar::CParser::S81

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1525 · function

```
auto Verse::Grammar::CParser::S81(SText What)
```

AST · строки 1525–1530

```
1527 Возвращает Gen.Err(Snip(), "S81", "Expected expression or \"", What, "\", got ", CursorQuote(), CursorText(), CursorQuote(), " in parenthesis")
```

<a id="sym-1593711"></a>

## Verse::Grammar::CParser::S82

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1531 · function

```
auto Verse::Grammar::CParser::S82(SText What)
```

AST · строки 1531–1536

```
1533 Возвращает Gen.Err(Snip(), "S82", "Expected expression or \"", What, "\", got ", CursorQuote(), CursorText(), CursorQuote(), " in parenthesized parameter list")
```

<a id="sym-1593712"></a>

## Verse::Grammar::CParser::S83

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1537 · function

```
auto Verse::Grammar::CParser::S83(SText What)
```

AST · строки 1537–1542

```
1539 Возвращает Gen.Err(Snip(), "S83", "Expected expression or \"", What, "\", got ", CursorQuote(), CursorText(), CursorQuote(), " in bracketed parameters")
```

<a id="sym-1593713"></a>

## Verse::Grammar::CParser::S84

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1543 · function

```
auto Verse::Grammar::CParser::S84(SText What)
```

AST · строки 1543–1548

```
1545 Возвращает Gen.Err(Snip(), "S84", "Expected expression or \"", What, "\", got ", CursorQuote(), CursorText(), CursorQuote(), " in braced block")
```

<a id="sym-1593714"></a>

## Verse::Grammar::CParser::S85

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1549 · function

```
auto Verse::Grammar::CParser::S85(SText What)
```

AST · строки 1549–1554

```
1551 Возвращает Gen.Err(Snip(), "S85", "Expected \"", What, "\", got ", CursorQuote(), CursorText(), CursorQuote(), " in prefix brackets")
```

<a id="sym-1593715"></a>

## Verse::Grammar::CParser::S86

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1555 · function

```
auto Verse::Grammar::CParser::S86(SText What)
```

AST · строки 1555–1560

```
1557 Возвращает Gen.Err(Snip(), "S86", "Expected expression or \"", What, "\", got ", CursorQuote(), CursorText(), CursorQuote(), " in string interpolation")
```

<a id="sym-1593716"></a>

## Verse::Grammar::CParser::S88

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1561 · function

```
auto Verse::Grammar::CParser::S88(SText)
```

AST · строки 1561–1565

```
1563 Возвращает Gen.Err(Snip(), "S88", "Expected expression, got ", CursorQuote(), CursorText(), CursorQuote(), " in indented block")
```

<a id="sym-1593717"></a>

## Verse::Grammar::CParser::S88void

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1566 · function

```
auto Verse::Grammar::CParser::S88void()
```

AST · строки 1566–1570

```
1568 Возвращает Gen.Err(Snip(), "S88", "Expected expression, got ", CursorQuote(), CursorText(), CursorQuote(), " in indented block")
```

<a id="sym-1593718"></a>

## Verse::Grammar::CParser::S89

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1571 · function

```
auto Verse::Grammar::CParser::S89()
```

AST · строки 1571–1577

```
1573 Возвращает Gen.Err(Snip(), "S89", "Indentation mismatch: expected ", Context.BlockInd[SPoint(Cursor).Column] == ' ' ? "space" : "tab", ", got ", CursorQuote(), CursorText(), CursorQuote())
```

<a id="sym-1593719"></a>

## Verse::Grammar::CParser::S97

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1580 · function

```
auto Verse::Grammar::CParser::S97()
```

AST · строки 1580–1580

```
1580 Возвращает Gen.Err(Snip(), "S97", "Unexpected error")
```

<a id="sym-1593720"></a>

## Verse::Grammar::CParser::S98

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1581 · function

```
auto Verse::Grammar::CParser::S98()
```

AST · строки 1581–1584

```
1583 Возвращает Gen.Err(Snip(), "S98", "Feature is not currently supported")
```

<a id="sym-1593721"></a>

## Verse::Grammar::CParser::S99

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1585 · function

```
auto Verse::Grammar::CParser::S99()
```

AST · строки 1585–1588

```
1587 Возвращает Gen.Err(Snip(), "S99", "Exceeded maximum expression depth")
```

<a id="sym-1593722"></a>

## Verse::Grammar::CParser::SnipNewLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1591 · function

```
void Verse::Grammar::CParser::SnipNewLine(CaptureType & Capture,EPlace Place=EPlace::Space)
```

AST · строки 1591–1602

```
1595 Если (!Cursor.SnippedNewLine() && (Cursor[0] == 0x0D || Cursor[0] == 0x0A))
1597   Объявляет — auto Start = Cursor;
1598   Записывает в Cursor.NextLineStart значение Cursor.Pos + 1 + (Cursor[0] == 0x0D && Cursor[1] == 0x0A)
1600   Вызывает Gen.NewLine(Capture, Snip(Start), Place)
```

<a id="sym-1593723"></a>

## Verse::Grammar::CParser::NewLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1603 · function

```
bool Verse::Grammar::CParser::NewLine(CaptureType & Capture,EPlace Place=EPlace::Space)
```

AST · строки 1603–1615

```
1606 Вызывает SnipNewLine(Capture, Place)
1607 Если (Cursor.SnippedNewLine())
1609   Записывает в Cursor.Pos значение Cursor.NextLineStart
1610   Записывает в Cursor.LineStart значение Cursor.Pos
1611   Операция — Cursor.Line++
1612   Возвращает true
1614 Возвращает false
```

<a id="sym-1593724"></a>

## Verse::Grammar::CParser::Ending

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1616 · function

```
bool Verse::Grammar::CParser::Ending()
```

AST · строки 1616–1620

```
1619 Возвращает Cursor.SnippedNewLine() || IsEnding(Cursor[0])
```

<a id="sym-1593725"></a>

## Verse::Grammar::CParser::Space

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1621 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Space(CaptureType & Capture,EPlace Place=EPlace::Space,bool DoSnipNewLine=true)
```

AST · строки 1621–1629

```
1625 Вызывает ULANG_GRAMMAR_RUN(Text<EPlace::Space>(Capture, Place))
1626 Если (DoSnipNewLine)
1627   Вызывает SnipNewLine(Capture, Place)
1628 Возвращает UpdateToken(), SNothing{}
```

<a id="sym-1593726"></a>

## Verse::Grammar::CParser::Space

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1630 · function

```
ResultOf<CaptureType> Verse::Grammar::CParser::Space(EPlace Place=EPlace::Space)
```

AST · строки 1630–1635

```
1632 Объявляет — CaptureType Capture;
1633 Вызывает ULANG_GRAMMAR_RUN(Space(Capture, Place))
1634 Возвращает Capture
```

<a id="sym-1593727"></a>

## Verse::Grammar::CParser::Ind

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1636 · function

```
ResultOf<SContext> Verse::Grammar::CParser::Ind()
```

AST · строки 1636–1646

```
1640 Вызывает ULANG_ASSERT(Ending())
1641 Объявляет — auto SavedContext = Context;
1642 Записывает в Context.BlockInd значение Cursor.LineStart
1643 Записывает в Context.TrimInd значение Cursor.LineStart
1644 Записывает в Context.Nest значение false
1645 Возвращает SavedContext
```

<a id="sym-1593728"></a>

## Verse::Grammar::CParser::Ded

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1647 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Ded(const SContext & SavedContext,ErrorType (CParser::* OnError)())
```

AST с фрагментами · строки 1647–1655

```
1651 Записывает в Context значение SavedContext
1652 Если (!Ending())
1653   Возвращает (this->*OnError)()
1654 Возвращает UpdateToken(), SNothing{}
```

<a id="sym-1593729"></a>

## Verse::Grammar::CParser::Line

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1656 · function

```
ResultOf<bool> Verse::Grammar::CParser::Line(CaptureType & Capture,EPlace Place)
```

AST · строки 1656–1756

```
1662 Объявляет — auto SavedLineEnd = Cursor;
1663 Если (!NewLine(Capture, Place))
1664   Возвращает false
1665 Объявляет — auto SavedLineStart = Cursor;
1666 Цикл с условием — while (IsSpace(Cursor[0]) && Cursor[0] == Context.BlockInd[Cursor.Pos - SavedLineStart.Pos])
1667   Вызывает Next(1)
1668 Объявляет — bool HasMoreSpace = IsSpace(Cursor[0]);
1669 Если ((HasMoreSpace || Context.Nest) && !IsSpace(Context.BlockInd[Cursor.Pos - SavedLineStart.Pos]))
1674   Цикл с условием — while (IsSpace(Cursor[0]) && Cursor[0] == Context.TrimInd[Cursor.Pos - SavedLineStart.Pos])
1675     Вызывает Next(1)
1676   Вызывает Gen.Indent(Capture, Snip(SavedLineStart), Place)
1677   Вызывает ULANG_GRAMMAR_RUN(Space(Capture, Place))
1678   Возвращает true
1680 Иначе
1680   Если (Ending())
1683     Возвращает Gen.BlankLine(Capture, Snip(SavedLineStart), Place), true
1685   Иначе
1685     Если (HasMoreSpace)
1688       Возвращает S89()
1690     Иначе
1712       Объявляет — const uint32_t NewCommentDepth = Place == EPlace::IndCmt || Place == EPlace::BlockCmt ? CommentDepth + 1 : CommentDepth;
1716       Объявляет — TScopedGuard CommentDepthGuard(CommentDepth, NewCommentDepth);
1717       Если (CommentDepth > VERSE_MAX_INDCMT_DEPTH)
1719         Возвращает Cursor = SavedLineEnd, false
1726       Объявляет — CaptureType SpaceCapture = {};
1727       Вызывает ULANG_GRAMMAR_RUN(Space(SpaceCapture, Place))
1728       Если (Cursor.SnippedNewLine())
1737         Объявляет — CaptureType ScanCapture = {};
1738         Если (Scan(ScanCapture, Place) && Gen.CaptureIsEmpty(ScanCapture))
1742           Возвращает Cursor = SavedLineEnd, false
1744         Иначе
1746           Вызывает Gen.CaptureAppend(Capture, SpaceCapture)
1747           Возвращает true
1750       Иначе
1753         Возвращает Cursor = SavedLineEnd, false
```

<a id="sym-1593730"></a>

## Verse::Grammar::CParser::Scan

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1757 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Scan(CaptureType & Capture,EPlace Place=EPlace::Space)
```

AST · строки 1757–1773

```
1760 Вызывает ULANG_GRAMMAR_RUN(Space(Capture, Place, false))
1761 Цикл — for (;;)
1763   Объявляет — CaptureType LineCapture;
1764   Вызывает ULANG_GRAMMAR_LET(GotLine, Line(LineCapture, Place))
1765   Если (!GotLine)
1766     Возвращает UpdateToken(), SNothing{}
1769   Если (Place == EPlace::Content && (Cursor[0] == '~' || (Cursor[0] == '<' && Cursor[1] == '/')))
1770     Вызывает Gen.MarkupTrim(LineCapture)
1771   Вызывает Gen.CaptureAppend(Capture, LineCapture)
```

<a id="sym-1593731"></a>

## Verse::Grammar::CParser::ScanKey

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1774 · function

```
ResultOf<SToken> Verse::Grammar::CParser::ScanKey(CaptureType & Capture,STokenSet TokenSet)
```

AST · строки 1774–1797

```
1779 Объявляет — auto ScanStart = Cursor;
1780 Вызывает ULANG_GRAMMAR_LET(More, Space())
1781 Объявляет — bool Multiline = Ending();
1782 Вызывает ULANG_GRAMMAR_RUN(Scan(More))
1783 Если (Context.LinePrefix && Multiline && Cursor.Token != SToken(u8"{"))
1785   Объявляет — auto LinePrefixStart = Cursor;
1786   Если (Eat(u8"&"))
1788     Вызывает Gen.LinePrefix(More, Snip(LinePrefixStart))
1789     Вызывает ULANG_GRAMMAR_RUN(Space(More))
1790     Если (TokenSet.Has(Cursor.Token))
1791       Возвращает Gen.CaptureAppend(Capture, More), Cursor.Token
1794 Иначе
1794   Если (TokenSet.Has(Cursor.Token))
1795     Возвращает Gen.CaptureAppend(Capture, More), Cursor.Token
1796 Возвращает Cursor = ScanStart, SToken::None()
```

<a id="sym-1593732"></a>

## Verse::Grammar::CParser::ParseHex

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1800 · function

```
ResultOf<uint64_t> Verse::Grammar::CParser::ParseHex(uint64_t MaxDigits,uint64_t MaxValue,ErrorType (CParser::* OnError)())
```

AST с фрагментами · строки 1800–1819

```
1803 Объявляет — uint64_t i = 0;
1804 Цикл с условием — while (IsHex(Cursor[0]))
1806   Если (MaxDigits-- > 0)
1808     Объявляет — auto i0 = i;
1809     Записывает в i значение i * 16 + DigitValue(Cursor[0])
1810     Если (i <= MaxValue && i / 16 == i0)
1812       Вызывает Next(1)
1813       Переходит к следующей итерации — continue;
1816   Возвращает (this->*OnError)()
1818 Возвращает i
```

<a id="sym-1593733"></a>

## Verse::Grammar::CParser::DisallowDotAlnum

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1820 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::DisallowDotAlnum()
```

AST · строки 1820–1826

```
1822 Объявляет — bool GotDot = Cursor[0] == '.';
1823 Если (IsAlnum(Cursor[GotDot]))
1824   Возвращает S15()
1825 Возвращает SNothing{}
```

<a id="sym-1593734"></a>

## Verse::Grammar::CParser::DisallowDotNum

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1827 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::DisallowDotNum()
```

AST · строки 1827–1833

```
1829 Объявляет — bool GotDot = Cursor[0] == '.';
1830 Если (IsDigit(Cursor[GotDot]))
1831   Возвращает S15()
1832 Возвращает SNothing{}
```

<a id="sym-1593735"></a>

## Verse::Grammar::CParser::Num

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1834 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::Num()
```

AST · строки 1834–1898

```
1841 Объявляет — auto Start = Cursor;
1842 Вызывает ULANG_ASSERT(IsDigit(Cursor[0]))
1843 Если (Cursor[0] == '0' && Cursor[1] == 'x' && IsHex(Cursor[2]))
1845   Вызывает ULANG_ASSERT(Cursor[0] == '0' && Cursor[1] == 'x' && IsHex(Cursor[2]))
1846   Вызывает Next(2)
1847   Тело цикла — do
1849     Вызывает Next(1)
1847   Условие продолжения — (IsHex(Cursor[0]))
1855   Вызывает ULANG_GRAMMAR_RUN(DisallowDotAlnum())
1856   Возвращает Gen.NumHex(Snip(Start), SText(Start.Pos + 2, Cursor.Pos))
1858 Цикл с условием — while (IsDigit(Cursor[0]))
1859   Вызывает Next(1)
1860 Объявляет — SText Digits(Start.Pos, Cursor.Pos), FractionalDigits(Cursor.Pos + 1, Cursor.Pos + 1);
1862 Если (Cursor[0] == '.' && IsDigit(Cursor[1]))
1864   Вызывает Next(2)
1865   Цикл с условием — while (IsDigit(Cursor[0]))
1866     Вызывает Next(1)
1867   Записывает в FractionalDigits.Stop значение Cursor.Pos
1869 Объявляет — SText ExponentSign, Exponent;
1870 Если (Cursor[0] == 'e' || Cursor[0] == 'E')
1872   Объявляет — int64_t HasExponentSign = int64_t(Cursor[1] == '+' || Cursor[1] == '-');
1873   Если (IsDigit(Cursor[1 + HasExponentSign]))
1875     Записывает в ExponentSign значение SText(Cursor.Pos + 1, Cursor.Pos + 1 + HasExponentSign)
1876     Вызывает Next(1 + HasExponentSign)
1877     Записывает в Exponent.Start значение Cursor.Pos
1878     Цикл с условием — while (IsDigit(Cursor[0]))
1879       Вызывает Next(1)
1880     Записывает в Exponent.Stop значение Cursor.Pos
1883 Вызывает ULANG_GRAMMAR_LET(Result, Gen.Num(Snip(Start), Digits, FractionalDigits, ExponentSign, Exponent))
1885 Если (IsAlpha(Cursor[0]))
1887   Объявляет — auto Pos0 = Cursor.Pos;
1888   Тело цикла — do
1889     Вызывает Next(1)
1888   Условие продолжения — (IsAlnum(Cursor[0]))
1891   Вызывает ULANG_GRAMMAR_SET( Result, Gen.Units(Snip(Start), Result, SText(Pos0, Cursor.Pos)))
1896 Вызывает ULANG_GRAMMAR_RUN(DisallowDotNum())
1897 Возвращает Result
```

<a id="sym-1593736"></a>

## Verse::Grammar::CParser::CharLit

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1899 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::CharLit()
```

AST · строки 1899–1931

```
1904 Вызывает ULANG_ASSERT(Cursor[0] == '\'')
1905 Объявляет — auto Start = Cursor;
1906 Вызывает Next(1)
1907 Объявляет — uint64_t n = EncodedLength<EPlace::Printable>(Cursor.Pos);
1908 Если (!n)
1909   Возвращает S30()
1910 Объявляет — auto Char32 = EncodedChar32(Cursor.Pos, n);
1911 Объявляет — auto Backslash = Cursor[0] == '\\' && Cursor[1] && Cursor[2] == '\'';
1912 Если (Backslash)
1914   Вызывает Next(1)
1915   Если (IsStringBackslashLiteral(Cursor[0], Cursor[1]))
1917     Записывает в Char32 значение char32_t(Cursor[0] == 'r' ? '\r' : Cursor[0] == 'n' ? '\n' : Cursor[0] == 't' ? '\t' : Cursor[0])
1921     Записывает в Backslash значение 1
1922     Вызывает Next(n)
1924   Иначе
1925     Возвращает S34()
1927 Иначе
1928   Вызывает Next(n)
1929 Вызывает ULANG_GRAMMAR_RUN(Require(u8"'", &CParser::S31))
1930 Возвращает Gen.Char32(Snip(Start), Char32, false, Backslash)
```

<a id="sym-1593737"></a>

## Verse::Grammar::CParser::Char8

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1932 · function

```
ResultOf<char8_t> Verse::Grammar::CParser::Char8()
```

AST · строки 1932–1941

```
1935 Вызывает ULANG_ASSERT(Cursor[0] == '0' && Cursor[1] == 'o' && IsHex(Cursor[2]))
1936 Вызывает Next(2)
1937 Вызывает ULANG_GRAMMAR_LET(n, ParseHex(2, 0xFFULL, &CParser::S18))
1938 Если (IsAlnum(Cursor[0]))
1939   Возвращает S16()
1940 Возвращает char8_t(n)
```

<a id="sym-1593738"></a>

## Verse::Grammar::CParser::Char32

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1942 · function

```
ResultOf<char32_t> Verse::Grammar::CParser::Char32()
```

AST · строки 1942–1951

```
1945 Вызывает ULANG_ASSERT(Cursor[0] == '0' && Cursor[1] == 'u' && IsHex(Cursor[2]))
1946 Вызывает Next(2)
1947 Вызывает ULANG_GRAMMAR_LET(n, ParseHex(6, 0x10FFFFULL, &CParser::S19))
1948 Если (IsAlnum(Cursor[0]))
1949   Возвращает S16()
1950 Возвращает char32_t(n)
```

<a id="sym-1593739"></a>

## Verse::Grammar::CParser::Ident

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1952 · function

```
ResultOf<SText> Verse::Grammar::CParser::Ident()
```

AST · строки 1952–1968

```
1956 Вызывает ULANG_ASSERT(IsAlpha(Cursor[0]))
1957 Объявляет — auto Pos0 = Cursor.Pos;
1958 Тело цикла — do
1959   Вызывает Next(1)
1958 Условие продолжения — (IsAlnum(Cursor[0]))
1961 Если (!Eat(u8"'"))
1962   Возвращает SText(Pos0, Cursor.Pos)
1964 Цикл с условием — while ((Cursor[0] != '\0') && IsIdentifierQuotable(Cursor[0], Cursor[1]))
1965   Вызывает Next(1)
1966 Вызывает ULANG_GRAMMAR_RUN(Require(u8"'", &CParser::S24))
1967 Возвращает SText(Pos0, Cursor.Pos)
```

<a id="sym-1593740"></a>

## Verse::Grammar::CParser::Path

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1969 · function

```
ResultOf<SText> Verse::Grammar::CParser::Path()
```

AST · строки 1969–1998

```
1972 Объявляет — auto Start = Cursor;
1973 Вызывает ULANG_GRAMMAR_RUN(Require(u8"/", &CParser::S25))
1974 Если (Cursor[0] == '/' || (Cursor[0] == ' ' && Cursor.Pos > InputString && Cursor[-1] == '/'))
1975   Возвращает S68()
1976 Вызывает ULANG_GRAMMAR_RUN(Label(u8"/"))
1977 Если (Eat(u8"@"))
1978   Вызывает ULANG_GRAMMAR_RUN(Label(u8"@"))
1979 Цикл с условием — while (Eat(u8"/"))
1981   Объявляет — SText What = u8"/";
1982   Если (Eat(u8"("))
1984     Вызывает ULANG_GRAMMAR_RUN(Path())
1985     Вызывает ULANG_GRAMMAR_RUN(Require(u8":)", &CParser::S25))
1986     Записывает в What значение u8":)"
1988   Если (IsAlpha(Cursor[0]))
1990     Вызывает ULANG_GRAMMAR_RUN(Ident())
1991     Переходит к следующей итерации — continue;
1993   Возвращает S20(What)
1995 Если (Cursor[0] != '/')
1996   Возвращает SText(Start.Pos, Cursor.Pos)
1997 Возвращает S25(u8"/")
```

<a id="sym-1593741"></a>

## Verse::Grammar::CParser::Label

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 1999 · function

```
ResultOf<SText> Verse::Grammar::CParser::Label(SText What)
```

AST · строки 1999–2011

```
2002 Объявляет — auto Pos0 = Cursor.Pos;
2003 Если (IsAlnum(Cursor[0]))
2005   Вызывает Next(1)
2006   Цикл с условием — while (IsAlnum(Cursor[0]) || Cursor[0] == '-' || Cursor[0] == '.')
2007     Вызывает Next(1)
2008   Возвращает SText(Pos0, Cursor.Pos)
2010 Возвращает S26(What)
```

<a id="sym-1593742"></a>

## Verse::Grammar::CParser::LineCmt

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2014 · function

```
ResultOf<CaptureType> Verse::Grammar::CParser::LineCmt()
```

AST · строки 2014–2025

```
2017 Вызывает ULANG_ASSERT(Cursor[0] == '#')
2018 Вызывает Next(1)
2019 Объявляет — CaptureType Capture;
2020 Вызывает ULANG_GRAMMAR_RUN(Text<EPlace::LineCmt>(Capture))
2021 Если (Ending())
2022   Возвращает Capture
2023 Иначе
2024   Возвращает S03()
```

<a id="sym-1593743"></a>

## Verse::Grammar::CParser::BlockCmt

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2026 · function

```
ResultOf<CaptureType> Verse::Grammar::CParser::BlockCmt()
```

AST · строки 2026–2040

```
2029 Вызывает ULANG_ASSERT(Cursor[0] == '<' && Cursor[1] == '#' && Cursor[2] != '>')
2030 Объявляет — auto Start = Cursor;
2031 Вызывает Next(2)
2032 Объявляет — CaptureType Capture;
2033 Вызывает ULANG_GRAMMAR_RUN(Text<EPlace::BlockCmt>(Capture))
2034 Если (Cursor[0] == '#' && Cursor[1] == '>')
2035   Возвращает Next(2), Capture
2036 Иначе
2036   Если (Cursor[0] == 0)
2037     Возвращает Cursor = Start, S04()
2038   Иначе
2039     Возвращает S02()
```

<a id="sym-1593744"></a>

## Verse::Grammar::CParser::IndCmt

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2041 · function

```
ResultOf<CaptureType> Verse::Grammar::CParser::IndCmt()
```

AST · строки 2041–2068

```
2044 Вызывает ULANG_ASSERT(Cursor[0] == '<' && Cursor[1] == '#' && Cursor[2] == '>')
2045 Вызывает Next(3)
2046 Объявляет — CaptureType Capture;
2047 Вызывает ULANG_GRAMMAR_RUN(Text<EPlace::LineCmt>(Capture))
2048 Если (Ending())
2050   Вызывает ULANG_GRAMMAR_LET(SavedContext, Ind())
2051   Вызывает ULANG_GRAMMAR_RUN(Text<EPlace::IndCmt>(Capture))
2052   Вызывает ULANG_GRAMMAR_RUN(Ded(SavedContext, &CParser::S06))
2064   Возвращает Capture
2066 Иначе
2067   Возвращает S06()
```

<a id="sym-1593745"></a>

## Verse::Grammar::CParser::Text

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2070 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Text(CaptureType & Capture,EPlace GenPlace=ParsePlace)
```

AST · строки 2070–2162

```
2080 Цикл — for (;;)
2082   Объявляет — auto Start = Cursor;
2083   Цикл — for (uint64_t n; (n = EncodedLength<ParsePlace>(Cursor.Pos)) != 0;)
2084     Вызывает Next(n)
2085   Если (Cursor.Pos != Start.Pos)
2086     Вызывает Gen.Text(Capture, Snip(Start), GenPlace)
2087   Объявляет — auto SpecialStart = Cursor;
2088   Выбор ветви — switch (Cursor[0])
2090     Ветка '\r'
2091     Ветка '\n'
2092       Если (ParsePlace == EPlace::Content || ParsePlace == EPlace::IndCmt)
2094         Вызывает ULANG_GRAMMAR_RUN(Scan(Capture, GenPlace))
2095         Если (Ending())
2096           Возвращает SNothing{}
2097         Переходит к следующей итерации — continue;
2099       Иначе
2099         Если (ParsePlace == EPlace::BlockCmt)
2101           Вызывает NewLine(Capture, GenPlace)
2102           Переходит к следующей итерации — continue;
2104         Иначе
2105           Возвращает SNothing{}
2106     Ветка '#'
2107       Если (Cursor[1] != '>')
2109         Вызывает ULANG_GRAMMAR_LET(Commentary, LineCmt())
2110         Вызывает Gen.LineCmt(Capture, Snip(SpecialStart), GenPlace, Commentary)
2111         Переходит к следующей итерации — continue;
2113       Иначе
2113         Если (ParsePlace == EPlace::BlockCmt)
2114           Возвращает SNothing{}
2115         Иначе
2116           Возвращает S05()
2117     Ветка '<'
2118       Если (Cursor[1] != '#')
2120         Возвращает SNothing{}
2122       Иначе
2122         Если (Cursor[2] != '>')
2124           Вызывает ULANG_GRAMMAR_LET(Commentary, BlockCmt())
2125           Вызывает Gen.BlockCmt(Capture, Snip(SpecialStart), GenPlace, Commentary)
2126           Переходит к следующей итерации — continue;
2128         Иначе
2128           Если (ParsePlace == EPlace::Space || ParsePlace == EPlace::Content || ParsePlace == EPlace::IndCmt)
2130             Вызывает ULANG_GRAMMAR_LET(Commentary, IndCmt())
2131             Вызывает Gen.IndCmt(Capture, Snip(SpecialStart), GenPlace, Commentary)
2132             Переходит к следующей итерации — continue;
2134           Иначе
2136             Вызывает Next(3)
2137             Вызывает Gen.Text(Capture, Snip(SpecialStart), GenPlace)
2138             Переходит к следующей итерации — continue;
2140     Ветка '\\'
2144       Если (ParsePlace == EPlace::String || ParsePlace == EPlace::Content)
2146         Вызывает Next(1)
2147         Если (Cursor[0] && IsStringBackslashLiteral(Cursor[0], Cursor[1]))
2149           Объявляет — auto Backslashed = Cursor[0];
2150           Вызывает Next(1)
2151           Вызывает Gen.StringBackslash(Capture, Snip(SpecialStart), GenPlace, Backslashed)
2153           Переходит к следующей итерации — continue;
2155         Иначе
2156           Возвращает S34()
2158     Ветка default
2159       Возвращает SNothing{}
```

<a id="sym-1593746"></a>

## Verse::Grammar::CParser::Interp

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2163 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::Interp()
```

AST · строки 2163–2173

```
2166 Вызывает ULANG_ASSERT(Cursor[0] == '{')
2167 Объявляет — auto Start = Cursor;
2168 Вызывает Next(1)
2169 Вызывает ULANG_GRAMMAR_LET(Block0, List(u8"}", &CParser::S86, Cursor, CaptureType(), EPunctuation::None, Cursor))
2171 Вызывает ULANG_GRAMMAR_RUN(RequireClose(Start, u8"{", u8"}", &CParser::S86))
2172 Возвращает Block0
```

<a id="sym-1593747"></a>

## Verse::Grammar::CParser::Ampersand

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2174 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::Ampersand()
```

AST · строки 2174–2202

```
2177 Вызывает ULANG_ASSERT(Cursor[0] == '&')
2178 Вызывает Next(1)
2179 Объявляет — auto ExprStart = Cursor;
2180 Вызывает ULANG_GRAMMAR_LET(Leading, Space())
2181 Объявляет — auto SavedContext = Context;
2182 Записывает в Context.LinePrefix значение true
2183 Вызывает ULANG_GRAMMAR_LET(Block0, WhenExpr( u8"&", EPrec::Def, EPrec::Def, nullptr, Leading, [&](SExpr& Expr) -> ResultOf<SBlockInternal> { ApplyTrailing(Expr, true); auto SemicolonStart = Cursor; bool Semicolon = Eat(u8";"); auto Block0 = SingletonBlock(ExprStart, Expr); if (!Ending() && !Semicolon) return S57(); if (Semicolon) Gen.Semicolon(Block0.ElementsTrailing, Snip(SemicolonStart)); ApplyTrailing(Block0, Cursor); return Block0; }, AllTokens))
2200 Записывает в Context значение SavedContext
2201 Возвращает Block0
```

<a id="sym-1593748"></a>

## Verse::Grammar::CParser::Ampersand::__anon3587fef90f02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2186 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::Ampersand::__anon3587fef90f02(SExpr& Expr)
```

Лямбда AST · строки 2186–2198

```
2186 Захват лямбды — [&]
2187 Вызывает ApplyTrailing(Expr, true)
2188 Объявляет — auto SemicolonStart = Cursor;
2189 Объявляет — bool Semicolon = Eat(u8";");
2190 Объявляет — auto Block0 = SingletonBlock(ExprStart, Expr);
2191 Если (!Ending() && !Semicolon)
2192   Возвращает S57()
2193 Если (Semicolon)
2194   Вызывает Gen.Semicolon(Block0.ElementsTrailing, Snip(SemicolonStart))
2196 Вызывает ApplyTrailing(Block0, Cursor)
2197 Возвращает Block0
```

<a id="sym-1593749"></a>

## Verse::Grammar::CParser::String

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2204 · function

```
ResultOf<SyntaxesType> Verse::Grammar::CParser::String(SCursor TextStart,CaptureType Leading=CaptureType ())
```

AST · строки 2204–2254

```
2210 Объявляет — SyntaxesType Splices;
2211 Цикл — for (;;)
2213   Вызывает ULANG_GRAMMAR_RUN(Text<Place>(Leading))
2214   Если (Cursor.Pos != TextStart.Pos)
2216     Вызывает ULANG_GRAMMAR_LET(S, Gen.StringLiteral(Snip(TextStart), Leading))
2217     Вызывает Gen.SyntaxesAppend(Splices, S)
2219   Объявляет — auto SpecialStart = Cursor;
2220   Выбор ветви — switch (Cursor[0])
2222     Ветка '{'
2224       Вызывает ULANG_GRAMMAR_LET(Block0, Interp())
2225       Вызывает ULANG_GRAMMAR_LET( S, Gen.StringInterpolate(Snip(SpecialStart), Place, 1, Block0))
2227       Вызывает Gen.SyntaxesAppend(Splices, S)
2228       Выходит из ближайшего цикла или switch — break;
2230     Ветка '&'
2232       Вызывает ULANG_GRAMMAR_LET(Block0, Ampersand())
2233       Вызывает ULANG_GRAMMAR_LET( S, Gen.StringInterpolate(Snip(SpecialStart), Place, 0, Block0))
2235       Вызывает Gen.SyntaxesAppend(Splices, S)
2236       Выходит из ближайшего цикла или switch — break;
2238     Ветка '<'
2241       Если (Cursor[1] != '/')
2243         Вызывает ULANG_GRAMMAR_LET(e, Markup())
2244         Вызывает Gen.SyntaxesAppend(Splices, e)
2245         Выходит из ближайшего цикла или switch — break;
2247       Операция — [[fallthrough]];
2248     Ветка default
2249       Возвращает Splices
2251   Записывает в TextStart значение Cursor
2252   Записывает в Leading значение CaptureType()
```

<a id="sym-1593750"></a>

## Verse::Grammar::CParser::Contents

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2257 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::Contents(bool TrimLeading)
```

AST · строки 2257–2290

```
2260 Объявляет — auto Start = Cursor;
2261 Вызывает ULANG_GRAMMAR_LET( Leading, Space( EPlace::Content))
2265 Если (TrimLeading && Ending())
2266   Вызывает Gen.MarkupTrim(Leading)
2267 Вызывает ULANG_GRAMMAR_RUN(Scan(Leading, EPlace::Content))
2268 Если (Cursor[0] != '~')
2270   Вызывает ULANG_GRAMMAR_LET(Splices, String<EPlace::Content>(Start, Leading))
2271   Если (Cursor[0] == '~')
2272     Возвращает S58()
2273   Возвращает Gen.Content(Snip(Start), Splices)
2275 Иначе
2277   Вызывает Next(1)
2278   Вызывает Gen.MarkupTrim(Leading)
2279   Объявляет — SyntaxesType Results;
2280   Тело цикла — do
2282     Объявляет — auto ElementStart = Cursor;
2283     Вызывает ULANG_GRAMMAR_LET(Splices, String<EPlace::Content>(Cursor))
2284     Вызывает ULANG_GRAMMAR_LET(S, Gen.Content(Snip(ElementStart), Splices))
2285     Вызывает Gen.SyntaxesAppend(Results, S)
2280   Условие продолжения — (Eat(u8"~"))
2288   Возвращает Gen.Contents(Snip(Start), Leading, Results)
```

<a id="sym-1593751"></a>

## Verse::Grammar::CParser::Trimmed

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2291 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::Trimmed(bool TrimLeading)
```

AST · строки 2291–2301

```
2295 Объявляет — auto SavedContext = Context;
2296 Записывает в Context.TrimInd значение Cursor.LineStart
2297 Записывает в Context.Nest значение true
2298 Вызывает ULANG_GRAMMAR_LET(Result, Contents(TrimLeading))
2299 Записывает в Context значение SavedContext
2300 Возвращает Result
```

<a id="sym-1593752"></a>

## Verse::Grammar::CParser::SingletonBlock

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2305 · function

```
SBlockInternal Verse::Grammar::CParser::SingletonBlock(const SSnippet & Snippet,const SyntaxType & Syntax,const CaptureType & PunctuationLeading=CaptureType (),EPunctuation Punctuation=EPunctuation::None)
```

AST · строки 2305–2314

```
2309 Объявляет — SBlockInternal Block0(Snippet);
2310 Записывает в Block0.PunctuationLeading значение PunctuationLeading
2311 Записывает в Block0.Punctuation значение Punctuation
2312 Вызывает Gen.SyntaxesAppend(Block0.Elements, Syntax)
2313 Возвращает Block0
```

<a id="sym-1593753"></a>

## Verse::Grammar::CParser::SingletonBlock

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2316 · function

```
SBlockInternal Verse::Grammar::CParser::SingletonBlock(const SCursor & BlockStart,SExpr & Expr,const CaptureType & PunctuationLeading=CaptureType (),EPunctuation Punctuation=EPunctuation::None)
```

AST · строки 2316–2324

```
2320 Объявляет — auto Block0 = SingletonBlock(SnipFinished(BlockStart, Expr), *Expr, PunctuationLeading, Punctuation);
2322 Вызывает Block0.BlockTrailing.MoveFrom(Expr.Trailing)
2323 Возвращает Block0
```

<a id="sym-1593754"></a>

## Verse::Grammar::CParser::IndList

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2325 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::IndList(SCursor Start,const CaptureType & PunctuationLeading,EPunctuation Punctuation,SCursor LeadingStart,const CaptureType & Leading=CaptureType ())
```

AST · строки 2325–2339

```
2332 Вызывает ULANG_GRAMMAR_LET(SavedContext, Ind())
2333 Вызывает ULANG_GRAMMAR_LET(Block0, List(u8"", &CParser::S88, Start, PunctuationLeading, Punctuation, LeadingStart, Leading))
2336 Вызывает ULANG_GRAMMAR_RUN(Ded(SavedContext, &CParser::S88void))
2337 Вызывает ULANG_GRAMMAR_RUN(SpaceTrailing(Block0.BlockTrailing))
2338 Возвращает Block0
```

<a id="sym-1593755"></a>

## Verse::Grammar::CParser::BlockHelper

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2341 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::BlockHelper(SText What,EPrec Prec,SExpr & OuterExpr,SCursor BlockStart,CaptureType PunctuationLeading,bool AllowOpen,bool AllowInd,bool AllowCommas,bool * Fails=nullptr)
```

AST · строки 2341–2428

```
2349 Выбор ветви — switch (uint8_t(Cursor.Token))
2351   Ветка SToken::NewLine()
2352   Ветка SToken::End()
2354     Вызывает ULANG_GRAMMAR_LET(ScanToken, ScanKey(PunctuationLeading, BracePostfixes))
2355     Если (!ScanToken)
2357       Если (AllowInd)
2358         Возвращает IndList(BlockStart, PunctuationLeading, EPunctuation::Ind, Cursor)
2360       Переходит к метке — goto bad;
2362     Операция — [[fallthrough]];
2364   Ветка SToken(u8"{")
2366     Объявляет — auto BraceStart = Cursor;
2367     Вызывает EatToken()
2368     Вызывает ULANG_GRAMMAR_LET(Block0, List(u8"}", &CParser::S84, Cursor, PunctuationLeading, EPunctuation::Braces, Cursor))
2371     Вызывает ULANG_GRAMMAR_RUN(RequireClose(BraceStart, u8"{", u8"}", &CParser::S84))
2372     Записывает в Block0.BlockSnippet значение Snip(BlockStart)
2373     Вызывает ULANG_GRAMMAR_RUN(SpaceTrailing(Block0.BlockTrailing))
2374     Возвращает Block0
2376   Ветка SToken(u8".")
2378     Если (AllowOpen && (IsSpace(Cursor[1]) /*|| IsEnding(Cursor[1])*/))
2380       Вызывает EatToken()
2382       Вызывает ULANG_GRAMMAR_LET(Middle, Space())
2386       Возвращает WhenExpr(What, EPrec::Def, EPrec::Def, &OuterExpr, Middle, [&](SExpr& Right) -> ResultOf<SBlockInternal> { return SingletonBlock(BlockStart, Right, PunctuationLeading, EPunctuation::Dot); })
2393     Переходит к метке — goto bad;
2395   Ветка SToken(u8":")
2397     Если (AllowOpen)
2399       Объявляет — auto ColonStart = Cursor;
2400       Вызывает EatToken()
2401       Объявляет — auto MiddleStart = Cursor;
2402       Вызывает ULANG_GRAMMAR_LET(Middle, Space())
2403       Если (Ending())
2404         Возвращает IndList(BlockStart, PunctuationLeading, EPunctuation::Colon, MiddleStart, Middle)
2406       Записывает в Cursor значение ColonStart
2408     Операция — [[fallthrough]];
2410   Ветка default
2411     Если (Prec != EPrec::Nothing)
2413       Если (AllowCommas)
2414         Возвращает Commas(What, Prec, BlockStart, PunctuationLeading, &CParser::S71)
2416       Иначе
2417         Возвращает WhenExpr(What, Prec, Prec, &OuterExpr, PunctuationLeading, [&](SExpr& Right) -> ResultOf<SBlockInternal> { return SingletonBlock(BlockStart, Right); })
2422     Операция — bad: if (!Fails) return S71(What); else return *Fails = true, SBlockInternal{};
```

<a id="sym-1593756"></a>

## Verse::Grammar::CParser::BlockHelper::__anon3587fef91002

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2387 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::BlockHelper::__anon3587fef91002(SExpr& Right)
```

Лямбда AST · строки 2387–2391

```
2387 Захват лямбды — [&]
2388 Возвращает SingletonBlock(BlockStart, Right, PunctuationLeading, EPunctuation::Dot)
```

<a id="sym-1593757"></a>

## Verse::Grammar::CParser::BlockHelper::__anon3587fef91102

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2418 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::BlockHelper::__anon3587fef91102(SExpr& Right)
```

Лямбда AST · строки 2418–2420

```
2418 Захват лямбды — [&]
2419 Возвращает SingletonBlock(BlockStart, Right)
```

<a id="sym-1593758"></a>

## Verse::Grammar::CParser::Block

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2429 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::Block(SText What,SExpr & OuterExpr,SCursor BlockStart,const CaptureType & PunctuationLeading,bool & Fails)
```

Возвращает результат BlockHelper с аргументами What, EPrec::Nothing, OuterExpr, BlockStart, PunctuationLeading, true, false, false, &Fails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2429–2438

```
2436 Возвращает BlockHelper(What, EPrec::Nothing, OuterExpr, BlockStart, PunctuationLeading, true, false, false, &Fails)
```

<a id="sym-1593759"></a>

## Verse::Grammar::CParser::BraceInd

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2439 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::BraceInd(SText What,EPrec Prec,SExpr & OuterExpr)
```

AST · строки 2439–2446

```
2442 Объявляет — auto BlockStart = Cursor;
2443 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
2444 Возвращает BlockHelper(What, Prec, OuterExpr, BlockStart, PunctuationLeading, false, true, false)
```

<a id="sym-1593760"></a>

## Verse::Grammar::CParser::KeyBlock

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2447 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::KeyBlock(EPrec Prec,SExpr & OuterExpr,SCursor BlockStart,const CaptureType & TokenLeading,SText Token,const CaptureType & PunctuationLeading)
```

AST · строки 2447–2460

```
2454 Вызывает ULANG_GRAMMAR_LET(Block0, BlockHelper(Token, Prec, OuterExpr, BlockStart, PunctuationLeading, true, false, false))
2457 Записывает в Block0.Token значение Token
2458 Записывает в Block0.TokenLeading значение TokenLeading
2459 Возвращает Block0
```

<a id="sym-1593761"></a>

## Verse::Grammar::CParser::KeyBlockDefs

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2461 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::KeyBlockDefs(SExpr & OuterExpr,SCursor BlockStart,const CaptureType & TokenLeading,SText Token)
```

AST · строки 2461–2473

```
2466 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
2467 Вызывает ULANG_GRAMMAR_LET(Block0, BlockHelper(Token, EPrec::Def, OuterExpr, BlockStart, PunctuationLeading, true, false, true))
2470 Записывает в Block0.Token значение Token
2471 Записывает в Block0.TokenLeading значение TokenLeading
2472 Возвращает Block0
```

<a id="sym-1593762"></a>

## Verse::Grammar::CParser::WhenBraceCall

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2475 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::WhenBraceCall(const char8_t * What,EPrec Prec,SExpr & OuterExpr,const CallableType & Func)
```

AST · строки 2475–2496

```
2481 Объявляет — auto BlockStart = Cursor;
2482 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
2483 Если (Cursor.Token == SToken(u8"{") || Cursor.Token == SToken::NewLine())
2485   Вызывает ULANG_GRAMMAR_LET(RightBlock, BlockHelper(What, Prec, OuterExpr, BlockStart, PunctuationLeading, false, false, false))
2488   Возвращает Func(RightBlock)
2490 Иначе
2491   Возвращает WhenExpr(What, Prec, Prec, &OuterExpr, PunctuationLeading, [&](SExpr& RightExpr) -> ResultOf<SNothing> { auto RightBlock = SingletonBlock(BlockStart, RightExpr); return Func(RightBlock); })
```

<a id="sym-1593763"></a>

## Verse::Grammar::CParser::WhenBraceCall::__anon3587fef91202

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2492 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::WhenBraceCall::__anon3587fef91202(SExpr& RightExpr)
```

Лямбда AST · строки 2492–2495

```
2492 Захват лямбды — [&]
2493 Объявляет — auto RightBlock = SingletonBlock(BlockStart, RightExpr);
2494 Возвращает Func(RightBlock)
```

<a id="sym-1593764"></a>

## Verse::Grammar::CParser::QualIdentQualified

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2499 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::QualIdentQualified(SExpr & Target,const SCursor & Start,SBlockInternal & Block0)
```

AST · строки 2499–2513

```
2502 Вызывает ULANG_GRAMMAR_RUN(Space(Block0.PunctuationTrailing))
2503 Записывает в Block0.BlockSnippet значение Snip(Start)
2504 Записывает в Block0.Punctuation значение EPunctuation::Qualifier
2505 Если (IsAlpha(Cursor[0]))
2507   Вызывает ULANG_GRAMMAR_LET(Id, Ident())
2508   Записывает в Target.MarkupTag значение Id
2509   Возвращает Gen.QualIdent(Snip(Start), Block0, Id)
2511 Иначе
2512   Возвращает S23(u8":)")
```

<a id="sym-1593765"></a>

## Verse::Grammar::CParser::QualIdent

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2514 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::QualIdent(SText What,SExpr & Target,bool AllowParenthesis)
```

AST · строки 2514–2545

```
2520 Объявляет — auto Start = Cursor;
2521 Если (IsAlpha(Cursor[0]))
2523   Вызывает ULANG_GRAMMAR_LET(Id, Ident())
2524   Записывает в Target.MarkupTag значение Id
2525   Возвращает Gen.Ident(Snip(Start), Id, u8"", u8"")
2527 Иначе
2527   Если (Cursor[0] == '(')
2529     Вызывает EatToken()
2530     Вызывает ULANG_GRAMMAR_LET(Block0, List(u8")", &CParser::S81, Cursor, CaptureType(), EPunctuation::Parens, Cursor))
2533     Если (Eat(u8":)"))
2534       Возвращает QualIdentQualified(Target, Start, Block0)
2535     Иначе
2535       Если (AllowParenthesis)
2537         Вызывает ULANG_GRAMMAR_RUN(RequireClose(Start, u8"(", u8")", &CParser::S81))
2538         Записывает в Block0.BlockSnippet значение Snip(Start)
2539         Возвращает Gen.Parenthesis(Block0)
2541       Иначе
2542         Возвращает S23(u8":)")
2544 Возвращает S20(What)
```

<a id="sym-1593766"></a>

## Verse::Grammar::CParser::SInvoke::SInvoke

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2566 · function

```
Verse::Grammar::CParser::SInvoke::SInvoke(SText What0,SExpr & OuterExpr0,SCursor Start0,SToken StartToken0,STokenSet InTokens0,STokenSet PostTokens0,SCall * FirstCall0=nullptr,SCall * LastCall0=nullptr)
```

AST · строки 2566–2580

```
2569 Инициализирует — : SExpr(EPrec::Base, Start0, &OuterExpr0, OuterExpr0.MarkupStart ? InvokePostfixes | MarkupPostfixes : InvokePostfixes) , What(What0) , StartToken(StartToken0) , InTokens(InTokens0) , PostTokens(PostTokens0) , FirstCall(FirstCall0) , LastCall(LastCall0) , Of(nullptr) , Clauses{nullptr, nullptr, nullptr} , PriorClause(nullptr)
2580 Пустое тело функции.
```

<a id="sym-1593767"></a>

## Verse::Grammar::CParser::SInvoke::UpdateLastCall

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2581 · function

```
void Verse::Grammar::CParser::SInvoke::UpdateLastCall(SCall * NewCall)
```

AST · строки 2581–2588

```
2583 Если (LastCall)
2584   Записывает в LastCall->OuterCall значение NewCall
2585 Иначе
2586   Записывает в FirstCall значение NewCall
2587 Записывает в LastCall значение NewCall
```

<a id="sym-1593768"></a>

## Verse::Grammar::CParser::SInvoke::OnFinish

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2589 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::SInvoke::OnFinish(CParser & Parser)
```

AST · строки 2589–2659

```
2591 Вызывает Parser.CheckToken()
2592 Записывает в this->Trailing значение STrailing{ LastCall ? *LastCall->CallParameter.BlockTrailing.TrailingStart : PriorClause ? *PriorClause->BlockTrailing.TrailingStart : Parser.Cursor, CaptureType()}
2597 Вызывает ULANG_GRAMMAR_RUN(SExpr::OnFinish(Parser))
2598 Если (Clauses[0])
2600   Вызывает ULANG_ASSERT(PriorClause)
2602   Вызывает ULANG_GRAMMAR_RUN(Parser.UpdateFrom( *this->OuterExpr, PriorClause->BlockTrailing, Parser.Gen.Invoke(Parser.SnipFinished(this->Start, *PriorClause), Parser.ApplyTrailing(*this->OuterExpr), *Clauses[0], Clauses[1], Clauses[2])))
2609   Если (!FirstCall)
2610     Возвращает SNothing{}
2611   Объявляет — SInvoke NewTarget{ u8"nested macro invocation", *this->OuterExpr, this->Start, SToken::None(), STokenSet{u8"do"}, STokenSet{u8"until", u8"catch"}, FirstCall, LastCall };
2621   Если (!this->ExprStop)
2622     Возвращает Parser.Invoke(NewTarget, Parser.Cursor, CaptureType())
2623   Иначе
2624     Возвращает NewTarget.OnFinish(Parser)
2626 Иначе
2626   Если (!StartToken)
2631     Если (!this->OuterExpr)
2633       Возвращает SNothing{}
2636     Вызывает ULANG_GRAMMAR_LET( InsertCall, Parser.FinishExpr(SToken::None(), EPrec::Call, *this->OuterExpr))
2639     Если (!InsertCall)
2640       Возвращает Parser.S61(FirstCall ? FirstCall->CallWhat : u8"macro end")
2641     Цикл — for (auto Call = FirstCall; Call; Call = Call->OuterCall)
2643       Записывает в Call->CallParameter.BlockSnippet значение Snip(SPoint::Start(Call->CallParameter.BlockSnippet), *Call->CallParameter.BlockTrailing.TrailingStart)
2646       Вызывает ULANG_GRAMMAR_RUN(Parser.UpdateFrom( *InsertCall, Call->CallParameter.BlockTrailing, Parser.Gen.Call( Snip(InsertCall->Start, SPoint::Stop(Call->CallParameter.BlockSnippet)), Call->CallMode, Parser.ApplyTrailing(*InsertCall), Call->CallParameter)))
2654     Возвращает SNothing{}
2656   Иначе
2657     Возвращает Parser.S76( What)
```

<a id="sym-1593769"></a>

## Verse::Grammar::CParser::InvokeClause

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2662 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeClause(SInvoke & Target,uint64_t WhichClause,SCursor BlockStart,SBlockInternal & Block0,SCursor NextBlockStart,const CaptureType & NextTokenLeading=CaptureType ())
```

AST · строки 2662–2712

```
2668 Объявляет — auto Specifiers = SyntaxesType{};
2669 Объявляет — const SSnippet* FirstSpecifier = nullptr;
2670 Цикл с условием — while (auto Call = Target.FirstCall)
2672   Записывает в Target.FirstCall значение Target.FirstCall->OuterCall
2673   Вызывает ApplyTrailing(Call->CallParameter, Call->CallTrailingStop)
2674   Если (Call->CallMode == EMode::Open)
2676     Вызывает ULANG_ASSERT(!Target.Clauses[0] && !Target.Clauses[1] && !Target.Clauses[2])
2677     Если (FirstSpecifier)
2678       Записывает в Call->CallParameter.BlockSnippet значение Snip(SPoint::Start(*FirstSpecifier), SPoint::Stop(Call->CallParameter.BlockSnippet))
2681     Записывает в Call->CallParameter.Specifiers значение Specifiers
2682     Записывает в Target.Clauses[0] значение &Call->CallParameter
2683     Записывает в Target.Of значение nullptr
2684     Возвращает InvokeClause(Target, WhichClause, BlockStart, Block0, NextBlockStart, NextTokenLeading)
2687   Иначе
2687     Если (Call->CallMode == EMode::With)
2689       Если (!Gen.SyntaxesLength(Specifiers))
2690         Записывает в FirstSpecifier значение &Call->CallParameter.BlockSnippet
2691       Вызывает ULANG_GRAMMAR_LET(E, Gen.Parenthesis(Call->CallParameter))
2692       Вызывает Gen.SyntaxesAppend(Specifiers, E)
2694     Иначе
2695       Вызывает ULANG_UNREACHABLE()
2697 Если (Target.PriorClause)
2698   Вызывает ApplyTrailing(*Target.PriorClause, FirstSpecifier ? SPoint::Start(*FirstSpecifier) : BlockStart)
2701 Если (FirstSpecifier)
2702   Записывает в Block0.BlockSnippet значение Snip(SPoint::Start(*FirstSpecifier), SPoint::Stop(Block0.BlockSnippet))
2704 Записывает в Block0.Specifiers значение Specifiers
2705 Записывает в Target.LastCall значение nullptr
2706 Записывает в Target.Clauses[WhichClause] значение &Block0
2707 Записывает в Target.PriorClause значение Block0.BlockSnippet ? &Block0 : Target.PriorClause
2708 Если (!Target.ExprStop)
2709   Возвращает Invoke(Target, NextBlockStart, NextTokenLeading)
2710 Иначе
2711   Возвращает Target.OnFinish(*this)
```

<a id="sym-1593770"></a>

## Verse::Grammar::CParser::InvokeParens

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2714 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeParens(SInvoke & Target,const SCursor & BlockStart)
```

AST · строки 2714–2747

```
2717 Объявляет — SCursor PostfixStart = Cursor;
2718 Вызывает EatToken()
2719 Вызывает ULANG_GRAMMAR_LET(Block0, List(u8")", &CParser::S82, Cursor, CaptureType(), EPunctuation::Parens, Cursor))
2721 Если (Eat(u8":)"))
2725   Вызывает ULANG_GRAMMAR_LET(InsertExpr, FinishExpr(SToken::None(), EPrec::Prefix, Target))
2727   Если (!InsertExpr || !InsertExpr->QualIdentTarget)
2728     Возвращает CParser::S82(u8":)")
2729   Записывает в InsertExpr->QualIdentTarget->Start значение PostfixStart
2730   Вызывает ULANG_GRAMMAR_LET(Id, QualIdentQualified(*InsertExpr, PostfixStart, Block0))
2732   Вызывает ULANG_GRAMMAR_RUN(UpdateSpaceTrailing(*InsertExpr->QualIdentTarget, Id))
2733   Возвращает SNothing{}
2735 Вызывает ULANG_GRAMMAR_RUN(RequireClose(PostfixStart, u8"(", u8")", &CParser::S82))
2736 Записывает в Block0.BlockSnippet значение Snip(BlockStart)
2737 Объявляет — auto NewCall = SCall{u8"(", Cursor, EMode::Open, Block0};
2738 Вызывает ULANG_GRAMMAR_RUN(SpaceTrailing(NewCall.CallParameter.BlockTrailing))
2739 Записывает в NewCall.CallTrailingStop значение Cursor
2740 Вызывает Target.UpdateLastCall(&NewCall)
2741 Записывает в Target.Of значение &NewCall
2742 Записывает в Target.AllowPostfixes значение (Target.AllowPostfixes & ~ParenPostfixes) | Target.InTokens
2744 Если (Target.StartToken == SToken(u8"if"))
2745   Записывает в Target.AllowPostfixes значение Target.AllowPostfixes & ~WithPostfixes
2746 Возвращает Invoke(Target, Cursor)
```

<a id="sym-1593771"></a>

## Verse::Grammar::CParser::InvokeLess

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2749 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeLess(SInvoke & Target,const SCursor & BlockStart,const CaptureType & TokenLeading)
```

AST · строки 2749–2826

```
2754 Объявляет — auto PostfixToken = Cursor.Token;
2755 Объявляет — SText CallToken;
2756 Объявляет — CaptureType PunctuationLeading;
2757 Если (PostfixToken == SToken(u8"with"))
2759   Вызывает EatToken()
2760   Записывает в CallToken значение u8"with"
2761   Вызывает ULANG_GRAMMAR_RUN(Space(PunctuationLeading))
2762   Если (Cursor.Token != SToken(u8"<"))
2763     Возвращает S78()
2765 Вызывает EatToken()
2766 Вызывает ULANG_GRAMMAR_LET(Leading, Space())
2774 Объявляет — bool GotLess = false;
2775 Объявляет — auto LessExpr = SWhenExpr(EPrec::Less, &Target, AllowLess, Cursor, Leading, [&](SExpr& LessExpr) -> ResultOf<SNothing> { // We get here only if we parse a Less expression a<b, not // if we parse a specifier. ULANG_ASSERT(GotLess); auto& InsertExpr = *LessExpr.OuterExpr; // Dynamic, not necessarily Target. return UpdateFrom( InsertExpr, LessExpr.Trailing, Gen.InfixToken(SnipFinished(InsertExpr.Start, LessExpr), PostfixToken->PostfixMode, ApplyTrailing(InsertExpr), PostfixToken->Symbol, *LessExpr)); });
2790 Возвращает WhenExpr( u8"<", EPrec::Choose, EPrec::Less, &LessExpr, CaptureType(), [&](SExpr& RightExpr) -> ResultOf<SNothing> { ULANG_GRAMMAR_RUN( UpdateFrom(LessExpr, RightExpr.Trailing, *RightExpr)); if (Eat(u8">")) { // Parsed a specifier. Abandon LessExpr. auto RightSyntax = Gen.Leading(Leading, ApplyTrailing(LessExpr)); auto SpecifierBlock = SingletonBlock(Snip(BlockStart, Cursor), RightSyntax, PunctuationLeading, EPunctuation::AngleBrackets); SpecifierBlock.Token = CallToken; SpecifierBlock.TokenLeading = TokenLeading; auto NewCall = SCall{u8"<", Cursor, EMode::With, SpecifierBlock}; ULANG_GRAMMAR_RUN( SpaceTrailing(NewCall.CallParameter.BlockTrailing)); NewCall.CallTrailingStop = Cursor; Target.UpdateLastCall(&NewCall); return Invoke(Target, Cursor); } else if (PostfixToken != SToken(u8"with")) { // We parsed a Less expression a<b so figure out where it lands and // finish parsing it. GotLess = true; ULANG_GRAMMAR_SET(LessExpr.OuterExpr, FinishExpr(SToken(u8"<"), EPrec::Less, Target)); if (!LessExpr.OuterExpr) return S61(u8"<"); return Postfix(u8"<", EPrec::Less, LessExpr); // Trigger's LessExpr's SWhenExpr. } else return S79(); })
```

<a id="sym-1593772"></a>

## Verse::Grammar::CParser::InvokeLess::__anon3587fef91302

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2777 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeLess::__anon3587fef91302(SExpr& LessExpr)
```

Лямбда AST · строки 2777–2789

```
2777 Захват лямбды — [&]
2780 Вызывает ULANG_ASSERT(GotLess)
2781 Объявляет — auto& InsertExpr = *LessExpr.OuterExpr;
2783 Возвращает UpdateFrom( InsertExpr, LessExpr.Trailing, Gen.InfixToken(SnipFinished(InsertExpr.Start, LessExpr), PostfixToken->PostfixMode, ApplyTrailing(InsertExpr), PostfixToken->Symbol, *LessExpr))
```

<a id="sym-1593773"></a>

## Verse::Grammar::CParser::InvokeLess::__anon3587fef91402

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2792 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeLess::__anon3587fef91402(SExpr& RightExpr)
```

Лямбда AST · строки 2792–2825

```
2792 Захват лямбды — [&]
2793 Вызывает ULANG_GRAMMAR_RUN( UpdateFrom(LessExpr, RightExpr.Trailing, *RightExpr))
2795 Если (Eat(u8">"))
2798   Объявляет — auto RightSyntax = Gen.Leading(Leading, ApplyTrailing(LessExpr));
2799   Объявляет — auto SpecifierBlock = SingletonBlock(Snip(BlockStart, Cursor), RightSyntax, PunctuationLeading, EPunctuation::AngleBrackets);
2802   Записывает в SpecifierBlock.Token значение CallToken
2803   Записывает в SpecifierBlock.TokenLeading значение TokenLeading
2804   Объявляет — auto NewCall = SCall{u8"<", Cursor, EMode::With, SpecifierBlock};
2805   Вызывает ULANG_GRAMMAR_RUN( SpaceTrailing(NewCall.CallParameter.BlockTrailing))
2807   Записывает в NewCall.CallTrailingStop значение Cursor
2808   Вызывает Target.UpdateLastCall(&NewCall)
2809   Возвращает Invoke(Target, Cursor)
2811 Иначе
2811   Если (PostfixToken != SToken(u8"with"))
2815     Записывает в GotLess значение true
2816     Вызывает ULANG_GRAMMAR_SET(LessExpr.OuterExpr, FinishExpr(SToken(u8"<"), EPrec::Less, Target))
2818     Если (!LessExpr.OuterExpr)
2819       Возвращает S61(u8"<")
2820     Возвращает Postfix(u8"<", EPrec::Less, LessExpr)
2823   Иначе
2824     Возвращает S79()
```

<a id="sym-1593774"></a>

## Verse::Grammar::CParser::InvokeBlock

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2828 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeBlock(SInvoke & Target,const SCursor & BlockStart,const CaptureType & TokenLeading)
```

AST · строки 2828–2848

```
2833 Объявляет — bool Fails = false;
2834 Вызывает ULANG_GRAMMAR_LET(Block0, Block(u8"macro invocation", Target, BlockStart, TokenLeading, Fails))
2836 Если (!Fails)
2838   Записывает в Target.AllowPostfixes значение (Target.AllowPostfixes & ~ParenPostfixes & ~BlockPostfixes) | Target.InTokens | Target.PostTokens
2840   Если (Target.Of)
2841     Записывает в Target.AllowPostfixes значение Target.AllowPostfixes & ~Target.InTokens
2842   Если (Target.StartToken == SToken(u8"if"))
2844     Записывает в Target.AllowPostfixes значение Target.AllowPostfixes & ~WithPostfixes
2845   Возвращает InvokeClause(Target, Target.Of != 0, BlockStart, Block0, Cursor)
2847 Возвращает Target.OnFinish(*this)
```

<a id="sym-1593775"></a>

## Verse::Grammar::CParser::InvokeDoThen

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2850 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeDoThen(SInvoke & Target,const SCursor & BlockStart,const CaptureType & TokenLeading)
```

AST · строки 2850–2864

```
2855 Объявляет — auto PostfixToken = Cursor.Token;
2856 Вызывает EatToken()
2857 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
2858 Вызывает ULANG_GRAMMAR_LET(Block0, KeyBlock(EPrec::Def, Target, BlockStart, TokenLeading, PostfixToken->Symbol, PunctuationLeading))
2861 Записывает в Target.AllowPostfixes значение (Target.AllowPostfixes & ~Target.InTokens) | Target.PostTokens
2863 Возвращает InvokeClause(Target, 1, BlockStart, Block0, Cursor)
```

<a id="sym-1593776"></a>

## Verse::Grammar::CParser::InvokeUntil

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2866 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeUntil(SInvoke & Target,const SCursor & BlockStart,const CaptureType & TokenLeading)
```

AST · строки 2866–2878

```
2870 Объявляет — auto PostfixToken = Cursor.Token;
2871 Вызывает EatToken()
2872 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
2873 Вызывает ULANG_GRAMMAR_LET(Block0, KeyBlock(EPrec::Def, Target, BlockStart, TokenLeading, PostfixToken->Symbol, PunctuationLeading))
2876 Записывает в Target.AllowPostfixes значение STokenSet{}
2877 Возвращает InvokeClause(Target, 2, BlockStart, Block0, Cursor)
```

<a id="sym-1593777"></a>

## Verse::Grammar::CParser::InvokeCatch

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2880 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeCatch(SInvoke & Target,const SCursor & BlockStart,const CaptureType & TokenLeading)
```

AST · строки 2880–2906

```
2886 Вызывает EatToken()
2887 Объявляет — auto CatchExpr = SWhenExpr(EPrec::Base, &Target, AllTokens, BlockStart, TokenLeading, [&](SExpr& CatchExpr) -> ResultOf<SNothing> { auto Block0 = SingletonBlock(BlockStart, CatchExpr); return InvokeClause(Target, 2, BlockStart, Block0, *CatchExpr.Finished); });
2894 Вызывает ULANG_GRAMMAR_RUN(UpdateSpaceTrailing( CatchExpr, Gen.Native(Snip(BlockStart), u8"catch")))
2896 Объявляет — SInvoke CatchTarget{ u8"catch", CatchExpr, BlockStart, SToken(u8"catch"), STokenSet{u8"do"}, STokenSet{u8"until", u8"catch"} };
2902 Вызывает ULANG_GRAMMAR_RUN(Invoke(CatchTarget, Cursor))
2903 Если (!CatchExpr.Finished)
2904   Вызывает CatchExpr.OnFinish(*this)
2905 Возвращает SNothing()
```

<a id="sym-1593778"></a>

## Verse::Grammar::CParser::InvokeCatch::__anon3587fef91502

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2889 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeCatch::__anon3587fef91502(SExpr& CatchExpr)
```

Лямбда AST · строки 2889–2893

```
2889 Захват лямбды — [&]
2890 Объявляет — auto Block0 = SingletonBlock(BlockStart, CatchExpr);
2891 Возвращает InvokeClause(Target, 2, BlockStart, Block0, *CatchExpr.Finished)
```

<a id="sym-1593779"></a>

## Verse::Grammar::CParser::InvokeElse

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2908 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeElse(SInvoke & Target,const SCursor & BlockStart,const CaptureType & TokenLeading)
```

AST · строки 2908–2938

```
2912 Объявляет — auto PostfixToken = Cursor.Token;
2913 Вызывает EatToken()
2914 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
2915 Записывает в Target.AllowPostfixes значение STokenSet{}
2916 Если (Cursor.Token == SToken(u8"if"))
2921   Возвращает WhenExpr( u8"else if", EPrec::Base, EPrec::Base, &Target, PunctuationLeading, [&](SExpr& ElseExpr) -> ResultOf<SNothing> { Target.ExprStop = ElseExpr.ExprStop; auto ElseBlock = SingletonBlock(BlockStart, ElseExpr); ElseBlock.Token = PostfixToken->Symbol; ElseBlock.TokenLeading = TokenLeading; return InvokeClause(Target, 2, BlockStart, ElseBlock, Cursor); })
2931 Иначе
2933   Вызывает ULANG_GRAMMAR_LET(ElseBlock, KeyBlock(EPrec::Def, Target, BlockStart, TokenLeading, PostfixToken->Symbol, PunctuationLeading))
2936   Возвращает InvokeClause(Target, 2, BlockStart, ElseBlock, Cursor)
```

<a id="sym-1593780"></a>

## Verse::Grammar::CParser::InvokeElse::__anon3587fef91602

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2923 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeElse::__anon3587fef91602(SExpr& ElseExpr)
```

Лямбда AST · строки 2923–2929

```
2923 Захват лямбды — [&]
2924 Записывает в Target.ExprStop значение ElseExpr.ExprStop
2925 Объявляет — auto ElseBlock = SingletonBlock(BlockStart, ElseExpr);
2926 Записывает в ElseBlock.Token значение PostfixToken->Symbol
2927 Записывает в ElseBlock.TokenLeading значение TokenLeading
2928 Возвращает InvokeClause(Target, 2, BlockStart, ElseBlock, Cursor)
```

<a id="sym-1593781"></a>

## Verse::Grammar::CParser::InvokeSeq

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 2941 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeSeq(SInvoke & Target,const SCursor & BlockStart,const CaptureType & TokenLeading)
```

AST · строки 2941–3018

```
2944 Объявляет — auto PostfixStart = Cursor;
2945 Если (!Target.Clauses[0] || Target.FirstCall)
2949   Объявляет — SBlockInternal Block0{Snip()};
2950   Возвращает InvokeClause(Target, Target.FirstCall != nullptr, BlockStart, Block0, BlockStart, TokenLeading)
2953 Вызывает EatToken()
2954 Если (!Target.OuterExpr->MarkupTag)
2955   Возвращает S40()
2956 Если (Target.PriorClause)
2957   Вызывает ApplyTrailing(*Target.PriorClause, BlockStart)
2959 Записывает в Target.OuterExpr->MarkupFinished значение true
2960 Объявляет — CaptureType PreContent, PostContent;
2961 Если (PostfixToken == SToken(u8","))
2963   Вызывает ULANG_GRAMMAR_LET(InnerContent, MarkupExpr(Target.OuterExpr, PostfixStart))
2965   Возвращает InvokeMarkup(Target, TokenLeading, CaptureType(), InnerContent, CaptureType())
2968 Если (PostfixToken == SToken(u8";"))
2970   Вызывает Gen.MarkupStart(PreContent, Snip(PostfixStart))
2971   Вызывает ULANG_GRAMMAR_LET(Content, Trimmed(false))
2972   Объявляет — SCursor ContentsEnd = Cursor;
2973   Вызывает ULANG_GRAMMAR_RUN(Require(u8">", &CParser::S51))
2974   Вызывает Gen.MarkupStop(PostContent, Snip(ContentsEnd))
2975   Возвращает InvokeMarkup(Target, TokenLeading, PreContent, Content, PostContent)
2978 Если (PostfixToken == SToken(u8">"))
2980   Вызывает Gen.MarkupStart(PreContent, Snip(PostfixStart))
2981   Вызывает ULANG_GRAMMAR_LET(Content, Trimmed(true))
2982   Объявляет — SCursor PostStart = Cursor;
2983   Вызывает ULANG_GRAMMAR_RUN(Require(u8"<", &CParser::S52))
2984   Вызывает Gen.MarkupStart(PostContent, Snip(PostStart))
2985   Цикл — for (auto* ExpectMarkup = Target.OuterExpr; ExpectMarkup; ExpectMarkup = ExpectMarkup->OuterMarkup)
2988     Вызывает ULANG_GRAMMAR_RUN(Require(u8"/", &CParser::S44))
2989     Если (!IsAlpha(Cursor[0]))
2990       Возвращает S44(ExpectMarkup->MarkupTag)
2991     Объявляет — auto TagStart = Cursor;
2992     Вызывает ULANG_GRAMMAR_LET(EndTag, Ident())
2993     Если (EndTag != ExpectMarkup->MarkupTag)
2994       Возвращает S43(ExpectMarkup->MarkupTag, EndTag)
2995     Объявляет — auto TagSnippet = Snip(TagStart);
2996     Вызывает Gen.MarkupTag(PostContent, TagSnippet)
2997     Вызывает ULANG_GRAMMAR_RUN(Space(PostContent))
2999   Объявляет — SCursor PostEnd = Cursor;
3000   Вызывает ULANG_GRAMMAR_RUN(Require(u8">", &CParser::S44))
3001   Вызывает Gen.MarkupStop(PostContent, Snip(PostEnd))
3002   Возвращает InvokeMarkup(Target, TokenLeading, PreContent, Content, PostContent)
3005 Если (PostfixToken == SToken(u8":>"))
3007   Вызывает Gen.MarkupStart(PreContent, Snip(PostfixStart))
3008   Вызывает ULANG_GRAMMAR_RUN(Space(PreContent))
3009   Если (!Ending())
3010     Возвращает S46()
3011   Вызывает ULANG_GRAMMAR_LET(SavedContext, Ind())
3012   Вызывает ULANG_GRAMMAR_LET(Content, Contents(true))
3013   Вызывает ULANG_GRAMMAR_RUN(Ded(SavedContext, &CParser::S54))
3014   Вызывает ULANG_GRAMMAR_RUN(Space(PostContent))
3015   Возвращает InvokeMarkup(Target, TokenLeading, PreContent, Content, PostContent)
```

<a id="sym-1593782"></a>

## Verse::Grammar::CParser::InvokeNewLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3020 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeNewLine(SInvoke & Target,const SCursor & BlockStart,CaptureType & TokenLeading)
```

AST · строки 3020–3030

```
3023 Вызывает ULANG_GRAMMAR_LET( ScanToken, ScanKey(TokenLeading, Target.AllowPostfixes & STokenSet{u8"catch", u8"do", u8"else", u8"then", u8"until", u8"with", u8"{", u8">", u8":>", u8",", u8";"}))
3027 Если (ScanToken)
3028   Возвращает Invoke(Target, BlockStart, TokenLeading)
3029 Возвращает Target.OnFinish(*this)
```

<a id="sym-1593783"></a>

## Verse::Grammar::CParser::Invoke

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3032 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Invoke(SInvoke & Target,SCursor BlockStart,CaptureType TokenLeading=CaptureType ())
```

AST · строки 3032–3108

```
3044 Вызывает ULANG_ASSERT(CheckToken())
3045 Если (!Target.AllowPostfixes.Has(Cursor.Token))
3046   Возвращает Target.OnFinish(*this)
3049 Выбор ветви — switch (uint8_t(Cursor.Token))
3051   Ветка SToken(u8"(")
3053     Возвращает InvokeParens(Target, BlockStart)
3055   Ветка SToken(u8"<")
3056   Ветка SToken(u8"with")
3058     Возвращает InvokeLess(Target, BlockStart, TokenLeading)
3060   Ветка SToken(u8"{")
3061   Ветка SToken(u8".")
3062   Ветка SToken(u8":")
3063   Ветка SToken(u8"in")
3065     Возвращает InvokeBlock(Target, BlockStart, TokenLeading)
3067   Ветка SToken(u8"do")
3068   Ветка SToken(u8"then")
3070     Возвращает InvokeDoThen(Target, BlockStart, TokenLeading)
3072   Ветка SToken(u8"until")
3074     Возвращает InvokeUntil(Target, BlockStart, TokenLeading)
3076   Ветка SToken(u8"catch")
3078     Возвращает InvokeCatch(Target, BlockStart, TokenLeading)
3080   Ветка SToken(u8"else")
3082     Возвращает InvokeElse(Target, BlockStart, TokenLeading)
3084   Ветка SToken(u8",")
3086     Возвращает InvokeSeq<SToken(u8",")>(Target, BlockStart, TokenLeading)
3088   Ветка SToken(u8";")
3090     Возвращает InvokeSeq<SToken(u8";")>(Target, BlockStart, TokenLeading)
3092   Ветка SToken(u8">")
3094     Возвращает InvokeSeq<SToken(u8">")>(Target, BlockStart, TokenLeading)
3096   Ветка SToken(u8":>")
3098     Возвращает InvokeSeq<SToken(u8":>")>(Target, BlockStart, TokenLeading)
3100   Ветка SToken::NewLine()
3102     Возвращает InvokeNewLine(Target, BlockStart, TokenLeading)
3104   Ветка default
3105     Выходит из ближайшего цикла или switch — break;
3107 Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593784"></a>

## Verse::Grammar::CParser::InvokeMarkup

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3111 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InvokeMarkup(SInvoke & InvokeTarget,const CaptureType & TokenLeading,const CaptureType & PreContent,SyntaxType & Content,const CaptureType & PostContent)
```

AST · строки 3111–3128

```
3117 Объявляет — auto& MarkupExpr = *InvokeTarget.OuterExpr;
3118 Объявляет — auto NoTrailing = STrailing{Cursor, CaptureType()};
3119 Вызывает ULANG_GRAMMAR_RUN(UpdateFrom( MarkupExpr, NoTrailing, Gen.InvokeMarkup(Snip(*MarkupExpr.MarkupStart), !MarkupExpr.OuterMarkup ? u8"<" : u8",", MarkupExpr.ExprLeading, ApplyTrailing(MarkupExpr), InvokeTarget.Clauses[0], InvokeTarget.Clauses[1], TokenLeading, PreContent, Content, PostContent)))
3126 Записывает в MarkupExpr.ExprLeading значение CaptureType()
3127 Возвращает MarkupExpr.OnFinish(*this)
```

<a id="sym-1593785"></a>

## Verse::Grammar::CParser::Markup

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3129 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::Markup()
```

AST · строки 3129–3136

```
3132 Вызывает ULANG_ASSERT(Cursor[0] == '<')
3133 Объявляет — auto Start = Cursor;
3134 Вызывает Next(1)
3135 Возвращает MarkupExpr(nullptr, Start)
```

<a id="sym-1593786"></a>

## Verse::Grammar::CParser::InChoose

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3147 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InChoose(SExpr & PostfixExpr,SCursor Start,const SIns * Ins=nullptr)
```

AST · строки 3147–3184

```
3152 Объявляет — TScopedGuard ExprDepthGuard(ExprDepth, ExprDepth + 1);
3153 Если (ExprDepth > VERSE_MAX_EXPR_DEPTH)
3154   Возвращает S99()
3157 Объявляет — auto InToken = Cursor.Token;
3158 Если (InPrefixes.Has(Cursor.Token))
3160   Вызывает EatToken()
3161   Объявляет — auto NextStart = Cursor;
3162   Вызывает ULANG_GRAMMAR_LET(NextLeading, Space())
3163   Объявляет — auto NextIn = SIns{Start, InToken, NextStart, NextLeading, Ins};
3164   Возвращает InChoose(PostfixExpr, Cursor, &NextIn)
3166 Вызывает ULANG_GRAMMAR_RUN(WhenExpr( InToken->Symbol, EPrec::Choose, EPrec::Choose, &PostfixExpr, CaptureType(), [&](SExpr& Right) -> ResultOf<SNothing> { auto NewRight = *Right; for (; Ins; Ins = Ins->NextIns) { auto RightBlock = SingletonBlock(SnipFinished(Ins->NextStart, Right), Gen.Leading(Ins->NextLeading, NewRight)); ULANG_GRAMMAR_SET(NewRight, Gen.PrefixToken(SnipFinished(Ins->Start, Right), Ins->InToken->PrefixMode, Ins->InToken->Symbol, RightBlock, false)); } return UpdateFrom(PostfixExpr, Right.Trailing, NewRight); }))
3183 Возвращает SNothing{}
```

<a id="sym-1593787"></a>

## Verse::Grammar::CParser::InChoose::__anon3587fef91702

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3168 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::InChoose::__anon3587fef91702(SExpr& Right)
```

Лямбда AST · строки 3168–3182

```
3168 Захват лямбды — [&]
3169 Объявляет — auto NewRight = *Right;
3170 Цикл — for (; Ins; Ins = Ins->NextIns)
3172   Объявляет — auto RightBlock = SingletonBlock(SnipFinished(Ins->NextStart, Right), Gen.Leading(Ins->NextLeading, NewRight));
3175   Вызывает ULANG_GRAMMAR_SET(NewRight, Gen.PrefixToken(SnipFinished(Ins->Start, Right), Ins->InToken->PrefixMode, Ins->InToken->Symbol, RightBlock, false))
3181 Возвращает UpdateFrom(PostfixExpr, Right.Trailing, NewRight)
```

<a id="sym-1593788"></a>

## Verse::Grammar::CParser::DefPostfix

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3185 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::DefPostfix(SExpr & Target)
```

AST · строки 3185–3201

```
3189 Объявляет — auto DefineToken = Cursor.Token;
3190 Если (DefPostfixes.Has(DefineToken))
3192   Вызывает EatToken()
3193   Вызывает ULANG_GRAMMAR_LET(Right, BraceInd(DefineToken->Symbol, EPrec::Def, Target))
3195   Вызывает ULANG_GRAMMAR_RUN(UpdateFrom( Target, Right.BlockTrailing, Gen.InfixBlock(SnipFinished(Target.Start, Right), ApplyTrailing(Target), DefineToken->Symbol, Right)))
3200 Возвращает SNothing{}
```

<a id="sym-1593789"></a>

## Verse::Grammar::CParser::Digit

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3203 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::Digit(SExpr & Target)
```

AST · строки 3203–3217

```
3205 Если (Cursor[0] == '0' && Cursor[1] == 'o' && IsHex(Cursor[2]))
3207   Вызывает ULANG_GRAMMAR_LET(c, Char8())
3208   Возвращает Gen.Char8(Snip(Target.Start), c)
3210 Иначе
3210   Если (Cursor[0] == '0' && Cursor[1] == 'u' && IsHex(Cursor[2]))
3212     Вызывает ULANG_GRAMMAR_LET(c, Char32())
3213     Возвращает Gen.Char32(Snip(Target.Start), c, true, false)
3215   Иначе
3216     Возвращает Num()
```

<a id="sym-1593790"></a>

## Verse::Grammar::CParser::Quote

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3219 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::Quote(SExpr & Target)
```

AST · строки 3219–3226

```
3222 Вызывает Next(1)
3223 Вызывает ULANG_GRAMMAR_LET(Capture, String<EPlace::String>(Cursor))
3224 Вызывает ULANG_GRAMMAR_RUN(Require(u8"\"", &CParser::S32))
3225 Возвращает Gen.String(Snip(Target.Start), Capture)
```

<a id="sym-1593791"></a>

## Verse::Grammar::CParser::Attribute

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3228 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Attribute(SText What,EPrec Prec,SExpr & Target)
```

AST · строки 3228–3269

```
3231 Вызывает EatToken()
3232 Объявляет — TResult<SyntaxType, SNothing> AttrSyntax;
3236 Объявляет — auto RightExpr = SWhenExpr(EPrec::Expr, &Target, AllTokens, Cursor, CaptureType(), [&](SExpr& RightExpr) { return UpdateFrom(Target, RightExpr.Trailing, Gen.PrefixAttribute( SnipFinished(Target.Start, RightExpr), *AttrSyntax, *RightExpr)); });
3246 Вызывает ULANG_GRAMMAR_LET(AttrLeading, Space())
3247 Вызывает ULANG_GRAMMAR_RUN(WhenExpr( u8"@", EPrec::Call, EPrec::Prefix, nullptr, AttrLeading, [&](SExpr& AttrExpr) -> ResultOf<SNothing> { ApplyTrailing(AttrExpr, true); AttrSyntax = *AttrExpr; return SNothing{}; }, AllTokens, &CParser::S71, &RightExpr))
3257 Если (!RightExpr.ExprSyntax)
3259   Вызывает ULANG_GRAMMAR_RUN(Scan(RightExpr.ExprLeading))
3260   Записывает в RightExpr.Start значение Cursor
3261   Если (Cursor[0] != '@' && Cursor[0] != '(' && !IsAlnum(Cursor[0]))
3262     Возвращает S67()
3263   Вызывает ULANG_GRAMMAR_RUN( Base(What, Prec, RightExpr, &CParser::S71, &CParser::S60))
3266 Вызывает ULANG_GRAMMAR_RUN( Postfix(What, Prec, RightExpr, &CParser::S71, &CParser::S60))
3268 Возвращает RightExpr.Result
```

<a id="sym-1593792"></a>

## Verse::Grammar::CParser::Attribute::__anon3587fef91802

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3238 · function

```
Verse::Grammar::CParser::Attribute::__anon3587fef91802(SExpr& RightExpr)
```

Лямбда AST · строки 3238–3243

```
3238 Захват лямбды — [&]
3239 Возвращает UpdateFrom(Target, RightExpr.Trailing, Gen.PrefixAttribute( SnipFinished(Target.Start, RightExpr), *AttrSyntax, *RightExpr))
```

<a id="sym-1593793"></a>

## Verse::Grammar::CParser::Attribute::__anon3587fef91902

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3249 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Attribute::__anon3587fef91902(SExpr& AttrExpr)
```

Лямбда AST · строки 3249–3253

```
3249 Захват лямбды — [&]
3250 Вызывает ApplyTrailing(AttrExpr, true)
3251 Записывает в AttrSyntax значение *AttrExpr
3252 Возвращает SNothing{}
```

<a id="sym-1593794"></a>

## Verse::Grammar::CParser::Path

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3271 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::Path(SExpr & Target)
```

AST · строки 3271–3276

```
3274 Вызывает ULANG_GRAMMAR_LET(P, Path())
3275 Возвращает Gen.Path(Snip(Target.Start), P)
```

<a id="sym-1593795"></a>

## Verse::Grammar::CParser::In

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3278 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::In(SExpr & Target)
```

AST · строки 3278–3301

```
3286 Объявляет — SToken BaseToken = Cursor.Token;
3287 Объявляет — auto PostfixExpr = SWhenExpr( EPrec::Def, &Target, AllTokens, Cursor, CaptureType(), [&](SExpr& PostfixExpr) -> ResultOf<SNothing> { // This runs when In or Postfix below finishes PostfixExpr. ULANG_GRAMMAR_RUN( UpdateFrom(Target, PostfixExpr.Trailing, *PostfixExpr)); return DefPostfix(Target); }, nullptr);
3298 Вызывает ULANG_GRAMMAR_RUN(InChoose(PostfixExpr, Target.Start))
3299 Вызывает ULANG_GRAMMAR_RUN(Postfix(BaseToken->Symbol, EPrec::NotEq, PostfixExpr))
3300 Возвращает SNothing{}
```

<a id="sym-1593796"></a>

## Verse::Grammar::CParser::In::__anon3587fef91a02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3289 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::In::__anon3587fef91a02(SExpr& PostfixExpr)
```

Лямбда AST · строки 3289–3294

```
3289 Захват лямбды — [&]
3291 Вызывает ULANG_GRAMMAR_RUN( UpdateFrom(Target, PostfixExpr.Trailing, *PostfixExpr))
3293 Возвращает DefPostfix(Target)
```

<a id="sym-1593797"></a>

## Verse::Grammar::CParser::VarKeyword

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3303 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::VarKeyword(SExpr & Target)
```

AST · строки 3303–3365

```
3309 Объявляет — SToken BaseToken = Cursor.Token;
3310 Объявляет — bool bIsVar = BaseToken == SToken(u8"var");
3311 Объявляет — bool bIsSet = BaseToken == SToken(u8"set");
3312 Объявляет — bool bLive = BaseToken == SToken(u8"live");
3313 Вызывает EatToken()
3314 Объявляет — SyntaxesType Attributes;
3316 Если (bIsVar)
3318   Цикл с условием — while (true)
3320     Вызывает ULANG_GRAMMAR_LET(StartingSpace, Space())
3321     Если (Cursor.Token != SToken(u8"<"))
3323       Выходит из ближайшего цикла или switch — break;
3326     Вызывает EatToken()
3327     Вызывает ULANG_GRAMMAR_RUN(Space())
3328     Вызывает ULANG_GRAMMAR_RUN(WhenExpr(u8"<", EPrec::Choose, EPrec::Less, &Target, StartingSpace, [&](SExpr& Expr) -> ResultOf<SNothing> { ApplyTrailing(Expr, true); Gen.SyntaxesAppend(Attributes, *Expr); return SNothing{}; }))
3335     Вызывает ULANG_GRAMMAR_RUN(Space())
3336     Вызывает ULANG_GRAMMAR_RUN(RequireClose(Cursor, u8"<", u8">", &CParser::S85))
3339 Объявляет — auto ChooseStart = Cursor;
3340 Вызывает ULANG_GRAMMAR_LET(Middle, Space())
3341 Если (bIsVar || bIsSet)
3343   Если (Cursor.Token == SToken(u8"live"))
3345     Вызывает EatToken()
3346     Записывает в bLive значение true
3347     Записывает в ChooseStart значение Cursor
3348     Вызывает ULANG_GRAMMAR_RUN(Space())
3351 Возвращает WhenExpr( BaseToken->Symbol, EPrec::Choose, EPrec::Choose, &Target, Middle, [&](SExpr& Choose) -> ResultOf<SNothing> { auto ChooseBlock = SingletonBlock(ChooseStart, Choose); ULANG_GRAMMAR_RUN(UpdateFrom( Target, ChooseBlock.BlockTrailing, Gen.PrefixToken(SnipFinished(Target.Start, Choose), BaseToken->PrefixMode, BaseToken->Symbol, ChooseBlock, false, Attributes, bLive))); if (DefPostfixes.Has( Cursor.Token)) // Translate "set x=3" to "set{x}:=3". return DefPostfix(Target); return SNothing{}; })
```

<a id="sym-1593798"></a>

## Verse::Grammar::CParser::VarKeyword::__anon3587fef91b02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3330 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::VarKeyword::__anon3587fef91b02(SExpr& Expr)
```

Лямбда AST · строки 3330–3334

```
3330 Захват лямбды — [&]
3331 Вызывает ApplyTrailing(Expr, true)
3332 Вызывает Gen.SyntaxesAppend(Attributes, *Expr)
3333 Возвращает SNothing{}
```

<a id="sym-1593799"></a>

## Verse::Grammar::CParser::VarKeyword::__anon3587fef91c02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3353 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::VarKeyword::__anon3587fef91c02(SExpr& Choose)
```

Лямбда AST · строки 3353–3364

```
3353 Захват лямбды — [&]
3354 Объявляет — auto ChooseBlock = SingletonBlock(ChooseStart, Choose);
3355 Вызывает ULANG_GRAMMAR_RUN(UpdateFrom( Target, ChooseBlock.BlockTrailing, Gen.PrefixToken(SnipFinished(Target.Start, Choose), BaseToken->PrefixMode, BaseToken->Symbol, ChooseBlock, false, Attributes, bLive)))
3360 Если (DefPostfixes.Has( Cursor.Token))
3362   Возвращает DefPostfix(Target)
3363 Возвращает SNothing{}
```

<a id="sym-1593800"></a>

## Verse::Grammar::CParser::Not

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3367 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Not(SExpr & Target)
```

AST · строки 3367–3385

```
3371 Объявляет — SToken BaseToken = Cursor.Token;
3372 Вызывает EatToken()
3373 Объявляет — auto RightStart = Cursor;
3374 Вызывает ULANG_GRAMMAR_LET(Middle, Space())
3375 Возвращает WhenExpr( BaseToken->Symbol, BaseToken->PrefixPrec, BaseToken->PrefixPrec, &Target, Middle, [&](SExpr& RightExpr) { auto RightBlock = SingletonBlock(RightStart, RightExpr); return UpdateFrom( Target, RightBlock.BlockTrailing, Gen.PrefixToken(SnipFinished(Target.Start, RightExpr), BaseToken->PrefixMode, BaseToken->Symbol, RightBlock, false)); })
```

<a id="sym-1593801"></a>

## Verse::Grammar::CParser::Not::__anon3587fef91d02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3377 · function

```
Verse::Grammar::CParser::Not::__anon3587fef91d02(SExpr& RightExpr)
```

Лямбда AST · строки 3377–3384

```
3377 Захват лямбды — [&]
3378 Объявляет — auto RightBlock = SingletonBlock(RightStart, RightExpr);
3379 Возвращает UpdateFrom( Target, RightBlock.BlockTrailing, Gen.PrefixToken(SnipFinished(Target.Start, RightExpr), BaseToken->PrefixMode, BaseToken->Symbol, RightBlock, false))
```

<a id="sym-1593802"></a>

## Verse::Grammar::CParser::Ampersand

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3387 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Ampersand(SExpr & Target)
```

AST · строки 3387–3400

```
3390 Объявляет — SToken BaseToken = Cursor.Token;
3391 Вызывает EatToken()
3392 Вызывает ULANG_GRAMMAR_LET(Middle, Space())
3393 Возвращает WhenExpr( u8"&", BaseToken->PrefixPrec, BaseToken->PrefixPrec, &Target, Middle, [&](SExpr& Right) { return UpdateFrom( Target, Right.Trailing, Gen.Escape(SnipFinished(Target.Start, Right), *Right)); })
```

<a id="sym-1593803"></a>

## Verse::Grammar::CParser::Ampersand::__anon3587fef91e02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3395 · function

```
Verse::Grammar::CParser::Ampersand::__anon3587fef91e02(SExpr& Right)
```

Лямбда AST · строки 3395–3399

```
3395 Захват лямбды — [&]
3396 Возвращает UpdateFrom( Target, Right.Trailing, Gen.Escape(SnipFinished(Target.Start, Right), *Right))
```

<a id="sym-1593804"></a>

## Verse::Grammar::CParser::Arithmetic

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3402 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Arithmetic(SExpr & Target)
```

AST · строки 3402–3417

```
3405 Объявляет — SToken BaseToken = Cursor.Token;
3406 Вызывает EatToken()
3407 Возвращает WhenBraceCall( BaseToken->Symbol, BaseToken->PrefixPrec, Target, [&](SBlockInternal& RightBlock) -> ResultOf<SNothing> { return UpdateFrom( Target, RightBlock.BlockTrailing, Gen.PrefixToken(SnipFinished(Target.Start, RightBlock), BaseToken->PrefixMode, BaseToken->Symbol, RightBlock, RightBlock.Punctuation == EPunctuation::Braces)); })
```

<a id="sym-1593805"></a>

## Verse::Grammar::CParser::Arithmetic::__anon3587fef91f02

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3409 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Arithmetic::__anon3587fef91f02(SBlockInternal& RightBlock)
```

Лямбда AST · строки 3409–3416

```
3409 Захват лямбды — [&]
3410 Возвращает UpdateFrom( Target, RightBlock.BlockTrailing, Gen.PrefixToken(SnipFinished(Target.Start, RightBlock), BaseToken->PrefixMode, BaseToken->Symbol, RightBlock, RightBlock.Punctuation == EPunctuation::Braces))
```

<a id="sym-1593806"></a>

## Verse::Grammar::CParser::LeftBracket

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3419 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::LeftBracket(SExpr & Target)
```

AST · строки 3419–3435

```
3422 Объявляет — SToken BaseToken = Cursor.Token;
3423 Вызывает EatToken()
3424 Вызывает ULANG_GRAMMAR_LET(Left, List(u8"]", &CParser::S85, Cursor, CaptureType(), EPunctuation::None, Cursor))
3426 Вызывает ULANG_GRAMMAR_RUN(RequireClose(Target.Start, u8"[", u8"]", &CParser::S85))
3427 Возвращает WhenBraceCall( u8"[]", BaseToken->PrefixPrec, Target, [&](SBlockInternal& Right) -> ResultOf<SNothing> { return UpdateFrom( Target, Right.BlockTrailing, Gen.PrefixBrackets(SnipFinished(Target.Start, Right), Left, Right)); })
```

<a id="sym-1593807"></a>

## Verse::Grammar::CParser::LeftBracket::__anon3587fef92002

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3429 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::LeftBracket::__anon3587fef92002(SBlockInternal& Right)
```

Лямбда AST · строки 3429–3434

```
3429 Захват лямбды — [&]
3430 Возвращает UpdateFrom( Target, Right.BlockTrailing, Gen.PrefixBrackets(SnipFinished(Target.Start, Right), Left, Right))
```

<a id="sym-1593808"></a>

## Verse::Grammar::CParser::If

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3437 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::If(SExpr & Target)
```

AST · строки 3437–3453

```
3441 Записывает в Target.MarkupTag значение u8"if"
3443 Вызывает EatToken()
3444 Вызывает ULANG_GRAMMAR_RUN( UpdateSpaceTrailing(Target, Gen.Native(Snip(Target.Start), u8"if")))
3446 Объявляет — SInvoke IfTarget{u8"if", Target, Target.Start, SToken(u8"if"), STokenSet{u8"then"}, STokenSet{u8"else"}};
3452 Возвращает Invoke(IfTarget, Cursor)
```

<a id="sym-1593809"></a>

## Verse::Grammar::CParser::ControlFlowKeyword

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3455 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::ControlFlowKeyword(SExpr & Target)
```

AST · строки 3455–3472

```
3458 Объявляет — SToken BaseToken = Cursor.Token;
3459 Вызывает EatToken()
3460 Объявляет — SBlockInternal Right;
3461 Записывает в Right.BlockTrailing.TrailingStart значение Cursor
3462 Вызывает ULANG_GRAMMAR_SET(Right.BlockTrailing.TrailingCapture, Space())
3463 Если (!StopDef.Has(Cursor.Token))
3464   Вызывает ULANG_GRAMMAR_SET(Right, KeyBlock(EPrec::Def, Target, *Right.BlockTrailing.TrailingStart, CaptureType(), u8"", Right.BlockTrailing.TrailingCapture))
3468 Возвращает UpdateFrom(Target, Right.BlockTrailing, Gen.PrefixToken(SnipFinished(Target.Start, Right), BaseToken->PrefixMode, BaseToken->Symbol, Right, false))
```

<a id="sym-1593810"></a>

## Verse::Grammar::CParser::Base

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3474 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Base(SText What,EPrec Prec,SExpr & Target,ErrorType (CParser::* OnTokenError)(SText),ErrorType (CParser::* OnPrecError)(SText,SText))
```

AST с фрагментами · строки 3474–3586

```
3480 Вызывает ULANG_ASSERT(CheckToken())
3481 Если (Prec > Cursor.Token->PrefixPrec)
3483   Возвращает (Cursor.Token->PrefixPrec == EPrec::Never) ? (this->*OnTokenError)(What) : (this->*OnPrecError)(What, Cursor.Token->Symbol)
3487 Выбор ветви — switch (uint8_t(Cursor.Token))
3489   Ветка SToken::Digit()
3491     Возвращает UpdateSpaceTrailing(Target, Digit(Target))
3493   Ветка SToken(u8"\"")
3495     Возвращает UpdateSpaceTrailing(Target, Quote(Target))
3497   Ветка SToken(u8"'")
3500     Возвращает UpdateSpaceTrailing(Target, CharLit())
3502   Ветка SToken::Alpha()
3503   Ветка SToken(u8"(")
3504   Ветка SToken(u8"at")
3505   Ветка SToken( u8"of")
3507   Ветка SToken(u8"to")
3508   Ветка SToken(u8"next")
3509   Ветка SToken(u8"over")
3510   Ветка SToken(u8"when")
3511   Ветка SToken(u8"while")
3512   Ветка SToken(u8"and")
3513   Ветка SToken(u8"or")
3515     Возвращает UpdateSpaceTrailing( Target, QualIdent(What, Target, /*AllowParenthesis*/ true))
3518   Ветка SToken(u8"@")
3520     Возвращает Attribute(What, Prec, Target)
3522   Ветка SToken(u8"<")
3524     Возвращает UpdateSpaceTrailing(Target, Markup())
3526   Ветка SToken(u8"/")
3528     Возвращает UpdateSpaceTrailing(Target, Path(Target))
3530   Ветка SToken(u8":")
3531   Ветка SToken(u8"in")
3533     Возвращает In(Target)
3535   Ветка SToken(u8"var")
3536   Ветка SToken(u8"set")
3537   Ветка SToken(u8"ref")
3538   Ветка SToken(u8"alias")
3539   Ветка SToken(u8"live")
3541     Возвращает VarKeyword(Target)
3543   Ветка SToken(u8"..")
3544   Ветка SToken(u8"not")
3546     Возвращает Not(Target)
3548   Ветка SToken(u8"&")
3550     Возвращает Ampersand(Target)
3552   Ветка SToken(u8"^")
3553   Ветка SToken(u8"?")
3554   Ветка SToken(u8"+")
3555   Ветка SToken(u8"-")
3556   Ветка SToken(u8"*")
3558     Возвращает Arithmetic(Target)
3560   Ветка SToken(u8"[")
3562     Возвращает LeftBracket(Target)
3564   Ветка SToken(u8"if")
3566     Возвращает If(Target)
3568   Ветка SToken(u8"return")
3569   Ветка SToken(u8"yield")
3570   Ветка SToken(u8"break")
3571   Ветка SToken(u8"continue")
3573     Возвращает ControlFlowKeyword(Target)
3575   Ветка SToken(u8"!")
3577     Возвращает S62()
3579   Ветка default
3581     Выходит из ближайшего цикла или switch — break;
3584 Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593811"></a>

## Verse::Grammar::CParser::PostfixBinaryOperator

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3588 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixBinaryOperator(const SToken PostfixToken,SExpr & Target)
```

AST · строки 3588–3616

```
3601 Записывает в Target.MarkupTag значение u8""
3602 Вызывает EatToken()
3603 Объявляет — CaptureType Leading;
3604 Вызывает ULANG_GRAMMAR_RUN(Scan(Leading))
3605 Возвращает WhenExpr( PostfixToken->Symbol, PostfixToken->PostfixRightPrec(), PostfixToken->PostfixRightPrec(), &Target, Leading, [&](SExpr& Right) -> ResultOf<SNothing> { return UpdateFrom(Target, Right.Trailing, Gen.InfixToken(SnipFinished(Target.Start, Right), PostfixToken->PostfixMode, ApplyTrailing(Target), PostfixToken->Symbol, *Right)); }, PostfixToken->PostfixAllowMask)
```

<a id="sym-1593812"></a>

## Verse::Grammar::CParser::PostfixBinaryOperator::__anon3587fef92102

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3608 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixBinaryOperator::__anon3587fef92102(SExpr& Right)
```

Лямбда AST · строки 3608–3614

```
3608 Захват лямбды — [&]
3609 Возвращает UpdateFrom(Target, Right.Trailing, Gen.InfixToken(SnipFinished(Target.Start, Right), PostfixToken->PostfixMode, ApplyTrailing(Target), PostfixToken->Symbol, *Right))
```

<a id="sym-1593813"></a>

## Verse::Grammar::CParser::PostfixRef

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3618 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixRef(const SToken PostfixToken,SExpr & Target)
```

AST · строки 3618–3627

```
3622 Записывает в Target.MarkupTag значение u8""
3623 Вызывает EatToken()
3624 Возвращает UpdateSpaceTrailing( Target, Gen.PostfixToken(Snip(Target.Start), PostfixToken->PostfixMode, ApplyTrailing(Target), PostfixToken->Symbol))
```

<a id="sym-1593814"></a>

## Verse::Grammar::CParser::PostfixLeftBracket

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3629 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixLeftBracket(const SCursor & PostfixStart,SExpr & Target)
```

AST · строки 3629–3643

```
3634 Записывает в Target.MarkupTag значение u8""
3635 Вызывает EatToken()
3636 Вызывает ULANG_GRAMMAR_LET(Block0, List(u8"]", &CParser::S83, Cursor, CaptureType(), EPunctuation::Brackets, Cursor))
3638 Вызывает ULANG_GRAMMAR_RUN(RequireClose(Target.Start, u8"[", u8"]", &CParser::S83))
3639 Записывает в Block0.BlockSnippet значение Snip(PostfixStart)
3640 Возвращает UpdateSpaceTrailing(Target, Gen.Call(Snip(Target.Start), EMode::Closed, ApplyTrailing(Target), Block0))
```

<a id="sym-1593815"></a>

## Verse::Grammar::CParser::PostfixAttribute

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3645 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixAttribute(const SToken PostfixToken,SExpr & Target)
```

AST · строки 3645–3658

```
3649 Вызывает EatToken()
3650 Вызывает ULANG_GRAMMAR_LET(Leading, Space())
3651 Возвращает WhenExpr(PostfixToken->Symbol, EPrec::Call, EPrec::Call, &Target, Leading, [&](SExpr& Right) -> ResultOf<SNothing> { return UpdateFrom(Target, Right.Trailing, Gen.PostfixAttribute( SnipFinished(Target.Start, Right), ApplyTrailing(Target), *Right)); })
```

<a id="sym-1593816"></a>

## Verse::Grammar::CParser::PostfixAttribute::__anon3587fef92202

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3652 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixAttribute::__anon3587fef92202(SExpr& Right)
```

Лямбда AST · строки 3652–3657

```
3652 Захват лямбды — [&]
3653 Возвращает UpdateFrom(Target, Right.Trailing, Gen.PostfixAttribute( SnipFinished(Target.Start, Right), ApplyTrailing(Target), *Right))
```

<a id="sym-1593817"></a>

## Verse::Grammar::CParser::PostfixAtOf

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3660 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixAtOf(const SCursor & PostfixStart,const SToken PostfixToken,SExpr & Target)
```

AST · строки 3660–3674

```
3664 Записывает в Target.MarkupTag значение u8""
3665 Вызывает EatToken()
3666 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
3667 Вызывает ULANG_GRAMMAR_LET(Right, KeyBlock(EPrec::Fun, Target, PostfixStart, CaptureType(), PostfixToken->Symbol, PunctuationLeading))
3670 Возвращает UpdateFrom(Target, Right.BlockTrailing, Gen.Call(SnipFinished(Target.Start, Right), PostfixToken->PostfixMode, ApplyTrailing(Target), Right))
```

<a id="sym-1593818"></a>

## Verse::Grammar::CParser::PostfixArrow

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3676 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixArrow(const SToken PostfixToken,SExpr & Target)
```

AST · строки 3676–3688

```
3680 Вызывает EatToken()
3681 Вызывает ULANG_GRAMMAR_LET(Right, BraceInd(PostfixToken->Symbol, PostfixToken->PostfixRightPrec(), Target))
3684 Возвращает UpdateFrom(Target, Right.BlockTrailing, Gen.InfixBlock(SnipFinished(Target.Start, Right), ApplyTrailing(Target), PostfixToken->Symbol, Right))
```

<a id="sym-1593819"></a>

## Verse::Grammar::CParser::PostfixDotBlock

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3690 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixDotBlock(CaptureType & TokenLeading,const SToken PostfixToken,SExpr & Target)
```

AST · строки 3690–3702

```
3694 Записывает в Target.MarkupTag значение u8""
3695 Вызывает EatToken()
3696 Вызывает Gen.CaptureAppend(Target.Trailing.TrailingCapture, TokenLeading)
3697 Вызывает ULANG_GRAMMAR_LET(Id, QualIdent(u8".", Target, false))
3698 Возвращает UpdateSpaceTrailing( Target, Gen.InfixToken(Snip(Target.Start), PostfixToken->PostfixMode, ApplyTrailing(Target), PostfixToken->Symbol, Id))
```

<a id="sym-1593820"></a>

## Verse::Grammar::CParser::PostfixIs

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3704 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixIs(const SCursor & PostfixStart,CaptureType & TokenLeading,SExpr & Target)
```

AST · строки 3704–3716

```
3708 Вызывает EatToken()
3709 Вызывает ULANG_GRAMMAR_LET(PunctuationLeading, Space())
3710 Вызывает ULANG_GRAMMAR_LET(Right, KeyBlock(EPrec::Def, Target, PostfixStart, TokenLeading, u8"is", PunctuationLeading))
3713 Возвращает UpdateFrom(Target, Right.BlockTrailing, Gen.InfixBlock(SnipFinished(Target.Start, Right), ApplyTrailing(Target), u8"is", Right))
```

<a id="sym-1593821"></a>

## Verse::Grammar::CParser::PostfixWhere

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3718 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixWhere(const SCursor & PostfixStart,CaptureType & TokenLeading,const SToken PostfixToken,SExpr & Target)
```

AST · строки 3718–3732

```
3725 Вызывает EatToken()
3726 Вызывает ULANG_GRAMMAR_LET(Right, KeyBlockDefs(Target, PostfixStart, TokenLeading, PostfixToken->Symbol))
3728 Возвращает UpdateFrom(Target, Right.BlockTrailing, Gen.InfixBlock(SnipFinished(Target.Start, Right), ApplyTrailing(Target), PostfixToken->Symbol, Right))
```

<a id="sym-1593822"></a>

## Verse::Grammar::CParser::PostfixMacroInvoke

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3734 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::PostfixMacroInvoke(const SCursor & PostfixStart,CaptureType & TokenLeading,const SToken PostfixToken,EPrec Prec,SExpr & Target)
```

AST · строки 3734–3767

```
3741 Объявляет — SInvoke InvokeTarget{ u8"macro invocation", Target, Target.Start, SToken::None(), STokenSet{u8"do"}, STokenSet{u8"until", u8"catch"} };
3747 Вызывает ULANG_GRAMMAR_RUN(Invoke(InvokeTarget, PostfixStart, TokenLeading))
3748 Если (Cursor.Pos == PostfixStart.Pos && InPrefixes.Has(PostfixToken))
3750   Если (Prec > EPrec::Def)
3752     Записывает в Cursor значение PostfixStart
3753     Возвращает Target.OnFinish(*this)
3756   Вызывает ULANG_GRAMMAR_RUN( WhenExpr(PostfixToken->Symbol, EPrec::Def, EPrec::Def, &Target, CaptureType(), [&](SExpr& InExpr) { auto InBlock = SingletonBlock(InExpr.Start, InExpr); return UpdateFrom( Target, InBlock.BlockTrailing, Gen.InfixBlock(SnipFinished(Target.Start, InExpr), ApplyTrailing(Target), u8"", InBlock)); }))
3766 Возвращает SNothing{}
```

<a id="sym-1593823"></a>

## Verse::Grammar::CParser::PostfixMacroInvoke::__anon3587fef92302

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3758 · function

```
Verse::Grammar::CParser::PostfixMacroInvoke::__anon3587fef92302(SExpr& InExpr)
```

Лямбда AST · строки 3758–3764

```
3758 Захват лямбды — [&]
3759 Объявляет — auto InBlock = SingletonBlock(InExpr.Start, InExpr);
3760 Возвращает UpdateFrom( Target, InBlock.BlockTrailing, Gen.InfixBlock(SnipFinished(Target.Start, InExpr), ApplyTrailing(Target), u8"", InBlock))
```

<a id="sym-1593824"></a>

## Verse::Grammar::CParser::Postfix

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3769 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Postfix(SText,EPrec Prec,SExpr & Target,ErrorType (CParser::*)(SText)=& CParser::S71,ErrorType (CParser::*)(SText,SText)=& CParser::S60)
```

AST · строки 3769–3925

```
3774 Цикл с условием — while (!Target.Finished)
3776   Объявляет — SCursor PostfixStart = Cursor;
3777   Объявляет — CaptureType TokenLeading = {};
3778   Объявляет — SToken PostfixToken = Cursor.Token;
3779   Операция — token_leading_loop: ULANG_ASSERT(CheckToken());
3781   Если (!(Prec <= PostfixToken->PostfixTokenPrec || (Target.MarkupStart && MarkupPostfixes.Has(PostfixToken))))
3783     Записывает в Cursor значение PostfixStart
3784     Возвращает Target.OnFinish(*this)
3786   Если (!Target.AllowPostfixes.Has( Cursor.Token))
3789     Возвращает S61(PostfixToken->Symbol)
3790   Выбор ветви — switch (uint8_t(Cursor.Token))
3792     Ветка SToken(u8"&")
3794       Если (Cursor[1] == '&')
3795         Возвращает S62()
3796       Вызывает ULANG_GRAMMAR_RUN(PostfixBinaryOperator(PostfixToken, Target))
3797       Переходит к следующей итерации — continue;
3799     Ветка SToken(u8"|")
3801       Если (Cursor[1] == '|')
3802         Возвращает S62()
3803       Вызывает ULANG_GRAMMAR_RUN(PostfixBinaryOperator(PostfixToken, Target))
3804       Переходит к следующей итерации — continue;
3806     Ветка SToken(u8">")
3808       Если (Target.MarkupStart)
3809         Переходит к метке — goto markup_postfix;
3810       Вызывает ULANG_GRAMMAR_RUN(PostfixBinaryOperator(PostfixToken, Target))
3811       Переходит к следующей итерации — continue;
3813     Ветка SToken(u8"*")
3814     Ветка SToken(u8"/")
3815     Ветка SToken(u8"+")
3816     Ветка SToken(u8"-")
3817     Ветка SToken(u8"to")
3818     Ветка SToken(u8"..")
3819     Ветка SToken(u8"->")
3820     Ветка SToken(u8">=")
3821     Ветка SToken(u8"<=")
3822     Ветка SToken(u8"<>")
3823     Ветка SToken(u8"=")
3824     Ветка SToken(u8"and")
3825     Ветка SToken(u8"or")
3827       Вызывает ULANG_GRAMMAR_RUN(PostfixBinaryOperator(PostfixToken, Target))
3828       Переходит к следующей итерации — continue;
3830     Ветка SToken(u8"^")
3831     Ветка SToken(u8"?")
3832     Ветка SToken(u8"ref")
3834       Вызывает ULANG_GRAMMAR_RUN(PostfixRef(PostfixToken, Target))
3835       Переходит к следующей итерации — continue;
3837     Ветка SToken(u8"[")
3839       Вызывает ULANG_GRAMMAR_RUN(PostfixLeftBracket(PostfixStart, Target))
3840       Переходит к следующей итерации — continue;
3842     Ветка SToken(u8"@")
3844       Вызывает ULANG_GRAMMAR_RUN(PostfixAttribute(PostfixToken, Target))
3845       Переходит к следующей итерации — continue;
3847     Ветка SToken(u8"at")
3848     Ветка SToken(u8"of")
3850       Вызывает ULANG_GRAMMAR_RUN(PostfixAtOf(PostfixStart, PostfixToken, Target))
3851       Переходит к следующей итерации — continue;
3853     Ветка SToken(u8"=>")
3854     Ветка SToken(u8":=")
3855     Ветка SToken(u8"next")
3857       Вызывает ULANG_GRAMMAR_RUN(PostfixArrow(PostfixToken, Target))
3858       Переходит к следующей итерации — continue;
3860     Ветка SToken(u8".")
3862       Если (!IsSpace(Cursor[1]) /*&& !IsEnding(Cursor[1])*/)
3864         Вызывает ULANG_GRAMMAR_RUN( PostfixDotBlock(TokenLeading, PostfixToken, Target))
3866         Переходит к следующей итерации — continue;
3868       Операция — [[fallthrough]];
3870     Ветка SToken(u8"{")
3871     Ветка SToken(u8":")
3872     Ветка SToken(u8"<")
3873     Ветка SToken(u8"(")
3874     Ветка SToken(u8"in")
3875     Ветка SToken(u8"with")
3876     Ветка SToken(u8":>")
3877     Ветка SToken(u8";")
3878     Ветка SToken(u8",")
3879       Операция — markup_postfix: { ULANG_GRAMMAR_RUN(PostfixMacroInvoke(PostfixStart, TokenLeading, PostfixToken, Prec, Target)); continue; }
3885     Ветка SToken(u8"is")
3887       Вызывает ULANG_GRAMMAR_RUN(PostfixIs(PostfixStart, TokenLeading, Target))
3888       Переходит к следующей итерации — continue;
3890     Ветка SToken(u8"over")
3891     Ветка SToken(u8"when")
3892     Ветка SToken(u8"where")
3893     Ветка SToken(u8"while")
3895       Вызывает ULANG_GRAMMAR_RUN( PostfixWhere(PostfixStart, TokenLeading, PostfixToken, Target))
3897       Переходит к следующей итерации — continue;
3899     Ветка SToken::NewLine()
3901       Вызывает ULANG_GRAMMAR_SET( PostfixToken, ScanKey(TokenLeading, STokenSet{u8"is", u8"with", u8"{", u8">", u8":>", u8".", u8",", u8";"}))
3905       Переходит к метке — goto token_leading_loop;
3907     Ветка SToken(u8"==")
3909       Возвращает S65()
3911     Ветка SToken(u8"+=")
3912     Ветка SToken(u8"-=")
3913     Ветка SToken(u8"*=")
3914     Ветка SToken(u8"/=")
3916       Возвращает S66(PostfixToken->Symbol)
3918     Ветка default
3920       Вызывает ULANG_UNREACHABLE()
3924 Возвращает SNothing{}
```

<a id="sym-1593825"></a>

## Verse::Grammar::CParser::FinishExpr

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3926 · function

```
ResultOf<SExpr * > Verse::Grammar::CParser::FinishExpr(SToken Token,EPrec FinishPrec,SExpr & SourceExpr)
```

AST · строки 3926–3944

```
3932 Вызывает ULANG_ASSERT(FinishPrec >= EPrec::Def)
3934 Цикл — for (auto Expr = &SourceExpr; Expr; Expr = Expr->OuterExpr)
3936   Если (Expr->FinishPrec <= FinishPrec)
3937     Если (Token == SToken::None() || Expr->AllowPostfixes.Has(Token))
3938       Возвращает Expr
3939   Записывает в Expr->ExprStop значение true
3940   Если (!Expr->Finished)
3941     Вызывает ULANG_GRAMMAR_RUN(Expr->OnFinish(*this))
3943 Возвращает nullptr
```

<a id="sym-1593826"></a>

## Verse::Grammar::CParser::SWhenExpr::SWhenExpr

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3951 · function

```
Verse::Grammar::CParser::SWhenExpr::SWhenExpr(EPrec FinishPrec0,SExpr * OuterExpr0,STokenSet PostfixAllow0,const SCursor & Start0,const CaptureType & ExprLeading0,const CallableType & Callable0,SExpr * QualIdentTarget0=nullptr)
```

AST · строки 3951–3959

```
3954 Инициализирует — : SExpr(FinishPrec0, Start0, OuterExpr0, PostfixAllow0, QualIdentTarget0) , _Func(Callable0)
3958 Записывает в this->ExprLeading значение ExprLeading0
```

<a id="sym-1593827"></a>

## Verse::Grammar::CParser::SWhenExpr::Parse

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3960 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::SWhenExpr::Parse(CParser & Parser,SText What,EPrec ParsePrec,ErrorType (CParser::* OnTokenError)(SText),ErrorType (CParser::* OnPrecError)(SText,SText))
```

AST · строки 3960–3973

```
3964 Объявляет — TScopedGuard ExprDepthGuard(Parser.ExprDepth, Parser.ExprDepth + 1);
3965 Если (Parser.ExprDepth > VERSE_MAX_EXPR_DEPTH)
3966   Возвращает Parser.S99()
3967 Вызывает ULANG_GRAMMAR_RUN( Parser.Base(What, ParsePrec, *this, OnTokenError, OnPrecError))
3969 Вызывает ULANG_GRAMMAR_RUN( Parser.Postfix(What, ParsePrec, *this, OnTokenError, OnPrecError))
3971 Вызывает ULANG_ASSERT(this->Finished)
3972 Возвращает SNothing{}
```

<a id="sym-1593828"></a>

## Verse::Grammar::CParser::SWhenExpr::OnFinish

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3974 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::SWhenExpr::OnFinish(CParser & Parser)
```

AST · строки 3974–3981

```
3976 Вызывает ULANG_GRAMMAR_RUN(SExpr::OnFinish(Parser))
3977 Записывает в this->ExprSyntax значение Parser.Gen.Leading(this->ExprLeading, **this)
3978 Вызывает ULANG_GRAMMAR_SET(Result, _Func(*this))
3979 Вызывает ULANG_ASSERT(!this->Trailing)
3980 Возвращает SNothing{}
```

<a id="sym-1593829"></a>

## Verse::Grammar::CParser::SWhenExpr

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3984 · prototype

```
Verse::Grammar::CParser::SWhenExpr(EPrec,SExpr *,STokenSet,const SCursor &,const CaptureType &,const CallableType &,SExpr * e=nullptr,bool b=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1593830"></a>

## Verse::Grammar::CParser::WhenExpr

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 3989 · function

```
SWhenExpr<CallableType>::ResultType Verse::Grammar::CParser::WhenExpr(SText What,EPrec ParsePrec,EPrec FinishPrec,SExpr * OuterExpr,const CaptureType & ExprLeading,const CallableType & Func,STokenSet AllowPostfixes=AllTokens,ErrorType (CParser::* OnTokenError)(SText)=& CParser::S71,SExpr * QualIdentTarget0=nullptr)
```

AST · строки 3989–4002

```
3997 Объявляет — auto Target = SWhenExpr(FinishPrec, OuterExpr, AllowPostfixes, Cursor, ExprLeading, Func, QualIdentTarget0);
3999 Вызывает ULANG_GRAMMAR_RUN( Target.Parse(*this, What, ParsePrec, OnTokenError, &CParser::S60))
4001 Возвращает Target.Result
```

<a id="sym-1593831"></a>

## Verse::Grammar::CParser::MarkupExpr

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4003 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::MarkupExpr(SExpr * OuterMarkup,SCursor MarkupStart)
```

AST · строки 4003–4021

```
4005 Объявляет — CaptureType Leading;
4006 Вызывает ULANG_GRAMMAR_RUN(Scan(Leading))
4007 Если (Cursor[0] == '/')
4008   Возвращает S42()
4009 Объявляет — auto Expr = SWhenExpr(EPrec::Call, nullptr, AllTokens, Cursor, Leading, [&](SExpr& Expr) -> ResultOf<SNothing> { Expr.Trailing = STrailing{}; return SNothing{}; });
4014 Записывает в Expr.MarkupStart значение MarkupStart
4015 Записывает в Expr.OuterMarkup значение OuterMarkup
4016 Вызывает ULANG_GRAMMAR_RUN(Expr.Parse(*this, u8"markup", EPrec::Call, &CParser::S74, &CParser::S64))
4018 Если (!Expr.MarkupFinished)
4019   Возвращает S41()
4020 Возвращает *Expr
```

<a id="sym-1593832"></a>

## Verse::Grammar::CParser::MarkupExpr::__anon3587fef92402

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4010 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::MarkupExpr::__anon3587fef92402(SExpr& Expr)
```

Лямбда AST · строки 4010–4013

```
4010 Захват лямбды — [&]
4011 Записывает в Expr.Trailing значение STrailing{}
4012 Возвращает SNothing{}
```

<a id="sym-1593833"></a>

## Verse::Grammar::CParser::Commas

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4024 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::Commas(SText What,EPrec Prec,SCursor Start,CaptureType & Leading,ErrorType (CParser::* OnTokenError)(SText))
```

AST · строки 4024–4052

```
4029 Объявляет — SBlockInternal Block0;
4030 Цикл — for (;;)
4032   Объявляет — bool More = false;
4033   Вызывает ULANG_GRAMMAR_RUN(WhenExpr( What, Prec, Prec, nullptr, Leading, [&](SExpr& Expr) -> ResultOf<SNothing> { More = Eat(u8","); if (More) ApplyTrailing(Expr, true); else Block0.BlockSnippet = Snip(Start, *Expr.Trailing.TrailingStart), Block0.BlockTrailing.MoveFrom(Expr.Trailing); Leading = CaptureType(); Gen.SyntaxesAppend(Block0.Elements, *Expr); return SNothing{}; }, AllTokens, OnTokenError))
4047   Если (!More)
4048     Возвращает Block0
4049   Записывает в Block0.Form значение EForm::Commas
4050   Вызывает ULANG_GRAMMAR_RUN(Scan(Leading))
```

<a id="sym-1593834"></a>

## Verse::Grammar::CParser::Commas::__anon3587fef92502

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4035 · function

```
ResultOf<SNothing> Verse::Grammar::CParser::Commas::__anon3587fef92502(SExpr& Expr)
```

Лямбда AST · строки 4035–4045

```
4035 Захват лямбды — [&]
4036 Записывает в More значение Eat(u8",")
4037 Если (More)
4038   Вызывает ApplyTrailing(Expr, true)
4039 Иначе
4040   Операция — Block0.BlockSnippet = Snip(Start, *Expr.Trailing.TrailingStart), Block0.BlockTrailing.MoveFrom(Expr.Trailing)
4042 Записывает в Leading значение CaptureType()
4043 Вызывает Gen.SyntaxesAppend(Block0.Elements, *Expr)
4044 Возвращает SNothing{}
```

<a id="sym-1593835"></a>

## Verse::Grammar::CParser::List

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4053 · function

```
ResultOf<SBlockInternal> Verse::Grammar::CParser::List(SText What,ErrorType (CParser::* OnTokenError)(SText),SCursor BlockStart,const CaptureType & PunctuationLeading,EPunctuation Punctuation,SCursor CommasStart,const CaptureType & Leading=CaptureType ())
```

AST · строки 4053–4124

```
4063 Объявляет — auto SavedContext = Context;
4064 Объявляет — bool Some = false;
4065 Записывает в Context.LinePrefix значение false
4066 Объявляет — auto ListBlock = SBlockInternal{};
4067 Записывает в ListBlock.Form значение EForm::List
4068 Записывает в ListBlock.PunctuationLeading значение PunctuationLeading
4069 Записывает в ListBlock.Punctuation значение Punctuation
4070 Записывает в ListBlock.ElementsTrailing значение Leading
4071 Вызывает ULANG_GRAMMAR_RUN(Scan(ListBlock.ElementsTrailing))
4072 Если (!StopList.Has(Cursor.Token))
4073   Цикл — for (;;)
4075     Вызывает ULANG_GRAMMAR_LET(CommasBlock, Commas(What, EPrec::Expr, CommasStart, ListBlock.ElementsTrailing, OnTokenError))
4078     Вызывает ApplyTrailing(CommasBlock, Cursor)
4079     Записывает в CommasBlock.BlockSnippet значение Snip(CommasStart)
4080     Объявляет — bool More = false;
4081     Если (Cursor.Token == SToken(u8";") || Ending())
4086       Объявляет — auto SemicolonStart = Cursor;
4087       Если (Eat(u8";"))
4088         Вызывает Gen.Semicolon(CommasBlock.ElementsTrailing, Snip(SemicolonStart))
4089       Вызывает ULANG_GRAMMAR_LET(SemicolonTrailing, Space())
4090       Вызывает Gen.CaptureAppend(CommasBlock.ElementsTrailing, SemicolonTrailing)
4093       Записывает в CommasBlock.BlockSnippet значение Snip(CommasStart)
4094       Записывает в CommasStart значение Cursor
4095       Вызывает ULANG_GRAMMAR_RUN(Scan(ListBlock.ElementsTrailing))
4096       Записывает в More значение !StopList.Has(Cursor.Token)
4098     Если (More || Some)
4101       Записывает в Some значение true
4102       Вызывает ULANG_GRAMMAR_LET(CommasSyntax, Gen.Parenthesis(CommasBlock))
4103       Вызывает Gen.SyntaxesAppend(ListBlock.Elements, CommasSyntax)
4105     Иначе
4108       Вызывает Gen.CaptureAppend(CommasBlock.ElementsTrailing, ListBlock.ElementsTrailing)
4110       Записывает в ListBlock.Form значение CommasBlock.Form
4111       Записывает в ListBlock.Elements значение CommasBlock.Elements
4112       Записывает в ListBlock.ElementsTrailing значение CommasBlock.ElementsTrailing
4114     Если (!More)
4115       Выходит из ближайшего цикла или switch — break;
4117 Если (StopList.Has(Cursor.Token))
4119   Записывает в Context значение SavedContext
4120   Записывает в ListBlock.BlockSnippet значение Snip(BlockStart)
4121   Возвращает ListBlock
4123 Возвращает S77()
```

<a id="sym-1593836"></a>

## Verse::Grammar::CParser::File

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4125 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::File()
```

AST · строки 4125–4139

```
4129 Если (uint8_t(Cursor[0]) == 0xEF)
4131   Если (uint8_t(Cursor[1]) == 0xBB && uint8_t(Cursor[2]) == 0xBF)
4132     Вызывает Next(3)
4133   Иначе
4134     Возвращает S01()
4136 Вызывает ULANG_GRAMMAR_LET(Block0, List(u8"", &CParser::S70, Cursor, CaptureType(), EPunctuation::None, Cursor))
4138 Возвращает Gen.File(Block0)
```

<a id="sym-1593837"></a>

## Verse::Grammar::CParser::CheckResult

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4140 · function

```
ResultOf<SyntaxType> Verse::Grammar::CParser::CheckResult(const ResultOf<SyntaxType> & Result)
```

AST · строки 4140–4148

```
4142 Вызывает ULANG_GRAMMAR_LET(Syntax, Result)
4143 Если (Cursor[0] != 0)
4144   Возвращает S70(u8"")
4145 Если (uint64_t(Cursor.Pos - InputString) != InputLength)
4146   Возвращает S01()
4147 Возвращает Syntax
```

<a id="sym-1593838"></a>

## Verse::Grammar::TGenerate::TGenerate

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4173 · function

```
Verse::Grammar::TGenerate::TGenerate(const ArgTypes &...Args)
```

AST · строки 4173–4174

```
4174 Инициализирует — : GeneratorType(Args...)
4174 Пустое тело функции.
```

<a id="sym-1593839"></a>

## Verse::Grammar::TGenerate::Units

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4179 · function

```
TResult<SyntaxType,ErrorType> Verse::Grammar::TGenerate::Units(const SSnippet & Snippet,const SyntaxType & Num,SText Units) const
```

AST · строки 4179–4187

```
4181 Вызывает ULANG_GRAMMAR_LET(UnitsIdent, this->Ident(SSnippet{}, u8"units'", Units, u8"'"))
4183 Объявляет — SyntaxesType Parameters;
4184 Вызывает this->SyntaxesAppend(Parameters, Num)
4185 Возвращает this->Call(Snippet, EMode::Open, UnitsIdent, SBlockInternal{Snippet, Parameters})
```

<a id="sym-1593840"></a>

## Verse::Grammar::TGenerate::Parenthesis

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4188 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::Parenthesis(const SBlockInternal & Block) const
```

AST · строки 4188–4197

```
4190 Если (this->SyntaxesLength(Block.Elements) != 1)
4192   Вызывает ULANG_GRAMMAR_LET(Macro, this->Native(SSnippet{}, u8"array"))
4193   Возвращает this->Invoke(Block.BlockSnippet, Macro, Block, nullptr, nullptr)
4195 Иначе
4196   Возвращает this->SyntaxesElement(Block.Elements, 0)
```

<a id="sym-1593841"></a>

## Verse::Grammar::TGenerate::StringInterpolate

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4198 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::StringInterpolate(const SSnippet & Snippet,EPlace Place,bool,const SBlockInternal & Block) const
```

AST · строки 4198–4208

```
4202 Вызывает ULANG_ASSERT(Place == EPlace::String || Place == EPlace::Content)
4203 Вызывает ULANG_GRAMMAR_LET(FunctionSyntax, this->Native(SSnippet{}, Place == EPlace::String ? u8"ToString" : u8"ToMarkup"))
4207 Возвращает this->Call(Snippet, EMode::Open, FunctionSyntax, Block)
```

<a id="sym-1593842"></a>

## Verse::Grammar::TGenerate::String

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4209 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::String(const SSnippet & Snippet,const SyntaxesType & Splices) const
```

AST · строки 4209–4220

```
4212 Если (this->SyntaxesLength(Splices) == 1)
4213   Возвращает this->SyntaxesElement(Splices, 0)
4214 Если (this->SyntaxesLength(Splices) == 0)
4215   Возвращает this->Parenthesis(SBlockInternal{})
4216 Вызывает ULANG_GRAMMAR_LET(FunctionSyntax, this->Native(SSnippet{}, u8"Concatenate"))
4218 Возвращает this->Call(Snippet, EMode::Open, FunctionSyntax, SBlockInternal{SSnippet{}, Splices, EForm::Commas})
```

<a id="sym-1593843"></a>

## Verse::Grammar::TGenerate::Content

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4221 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::Content(const SSnippet & Snippet,const SyntaxesType & Splices) const
```

Возвращает результат String с аргументами Snippet, Splices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4221–4225

```
4224 Возвращает String(Snippet, Splices)
```

<a id="sym-1593844"></a>

## Verse::Grammar::TGenerate::Contents

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4226 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::Contents(const SSnippet & Snippet,const CaptureType &,const SyntaxesType & Splices) const
```

AST · строки 4226–4233

```
4230 Вызывает ULANG_GRAMMAR_LET(Macro, this->Native(SSnippet{}, u8"array"))
4231 Возвращает this->Invoke(Snippet, Macro, SBlockInternal{SSnippet{}, Splices}, nullptr, nullptr)
```

<a id="sym-1593845"></a>

## Verse::Grammar::TGenerate::InvokeMarkup

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4235 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::InvokeMarkup(const SSnippet & Snippet,SText,const CaptureType &,const SyntaxType & Macro,SBlockInternal * Clause,SBlockInternal * DoClause,const CaptureType &,const CaptureType &,const SyntaxType & Content,const CaptureType &) const
```

AST · строки 4235–4258

```
4242 Вызывает ULANG_GRAMMAR_LET(DefineMacro, this->Native(SSnippet{}, u8"operator':='"))
4243 Вызывает ULANG_GRAMMAR_LET(ContentIdent, this->Ident(SSnippet{}, u8"Content", u8"", u8""))
4245 Объявляет — SBlockInternal DefineClause;
4246 Вызывает this->SyntaxesAppend(DefineClause.Elements, ContentIdent)
4247 Объявляет — SBlockInternal DefineDoClause;
4248 Вызывает this->SyntaxesAppend(DefineDoClause.Elements, Content)
4249 Вызывает ULANG_GRAMMAR_LET(ContentSyntax, this->Invoke(SSnippet{}, DefineMacro, DefineClause, &DefineDoClause, nullptr))
4252 Объявляет — auto LastClause = !Clause ? SBlockInternal{} : DoClause ? *DoClause : *Clause;
4255 Вызывает this->SyntaxesAppend(LastClause.Elements, ContentSyntax)
4256 Возвращает this->Invoke(Snippet, Macro, !DoClause ? LastClause : *Clause, DoClause ? &LastClause : nullptr, nullptr)
```

<a id="sym-1593846"></a>

## Verse::Grammar::TGenerate::PrefixToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4260 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::PrefixToken(const SSnippet & Snippet,EMode Mode,SText Symbol,const SBlockInternal & Block,bool Lift,const SyntaxesType &={}) const
```

AST · строки 4260–4277

```
4264 Если (Symbol == u8"in")
4265   Записывает в Symbol значение u8":"
4266 Если (Lift)
4267   Возвращает this->Err(Snippet, "S98", "Feature is not currently supported")
4268 Вызывает ULANG_GRAMMAR_LET(Macro, /*IsAlnum(Symbol[0])? this->Ident(SSnippet{},Symbol,u8"",u8""):*/ this->Ident(SSnippet{}, u8"prefix'", Symbol, u8"'"))
4271 Если (Mode == EMode::Open || Mode == EMode::Closed)
4272   Возвращает this->Call(Snippet, Mode, Macro, Block)
4273 Иначе
4273   Если (Mode == EMode::With)
4274     Возвращает this->Invoke(Snippet, Macro, Block, nullptr, nullptr)
4275   Иначе
4276     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593847"></a>

## Verse::Grammar::TGenerate::PrefixBrackets

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4278 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::PrefixBrackets(const SSnippet & Snippet,const SBlockInternal & Left,const SBlockInternal & Right) const
```

AST · строки 4278–4299

```
4282 Если (Right.Punctuation == EPunctuation::Braces)
4283   Возвращает this->Err(Snippet, "S98", "Feature is not currently supported")
4284 Если (this->SyntaxesLength(Left.Elements) == 0)
4286   Вызывает ULANG_GRAMMAR_LET(Macro, this->Ident(SSnippet{}, u8"prefix'[]'", u8"", u8""))
4288   Возвращает this->Call(Snippet, EMode::Closed, Macro, Right)
4290 Вызывает ULANG_GRAMMAR_LET(Macro, this->Ident(SSnippet{}, u8"operator'[]'", u8"", u8""))
4292 Объявляет — SBlockInternal Parameters;
4293 Вызывает ULANG_GRAMMAR_LET(LeftSyntax, this->Parenthesis(Left))
4294 Вызывает this->SyntaxesAppend(Parameters.Elements, LeftSyntax)
4295 Вызывает ULANG_GRAMMAR_LET(RightSyntax, this->Parenthesis(Right))
4296 Вызывает this->SyntaxesAppend(Parameters.Elements, RightSyntax)
4297 Записывает в Parameters.Form значение EForm::Commas
4298 Возвращает this->Call(Snippet, EMode::Closed, Macro, Parameters)
```

<a id="sym-1593848"></a>

## Verse::Grammar::TGenerate::PostfixToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4300 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::PostfixToken(const SSnippet & Snippet,EMode Mode,const SyntaxType & Left,SText Symbol) const
```

AST · строки 4300–4314

```
4304 Вызывает ULANG_GRAMMAR_LET(Macro, this->Ident(SSnippet{}, u8"operator'", Symbol, u8"'"))
4306 Объявляет — SBlockInternal Parameters;
4307 Вызывает this->SyntaxesAppend(Parameters.Elements, Left)
4308 Если (Mode == EMode::Open || Mode == EMode::Closed)
4309   Возвращает this->Call(Snippet, Mode, Macro, Parameters)
4310 Иначе
4310   Если (Mode == EMode::With)
4311     Возвращает this->Invoke(Snippet, Macro, Parameters, nullptr, nullptr)
4312   Иначе
4313     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593849"></a>

## Verse::Grammar::TGenerate::InfixToken

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4315 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::InfixToken(const SSnippet & Snippet,EMode Mode,const SyntaxType & Left,SText Symbol,const SyntaxType & Right) const
```

AST · строки 4315–4333

```
4319 Если (Symbol == u8"to")
4320   Записывает в Symbol значение u8"->"
4321 Вызывает ULANG_GRAMMAR_LET(Macro, this->Ident(SSnippet{}, u8"operator'", Symbol, u8"'"))
4323 Объявляет — SBlockInternal Parameters;
4324 Вызывает this->SyntaxesAppend(Parameters.Elements, Left)
4325 Вызывает this->SyntaxesAppend(Parameters.Elements, Right)
4326 Если (Mode == EMode::Closed || Mode == EMode::Open)
4327   Возвращает Parameters.Form = EForm::Commas, this->Call(Snippet, Mode, Macro, Parameters)
4329 Иначе
4329   Если (Mode == EMode::With)
4330     Возвращает this->Invoke(Snippet, Macro, Parameters, nullptr, nullptr)
4331   Иначе
4332     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593850"></a>

## Verse::Grammar::TGenerate::InfixBlock

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4334 · function

```
ResultOf<SyntaxType> Verse::Grammar::TGenerate::InfixBlock(const SSnippet & Snippet,const SyntaxType & LeftSyntax,SText Symbol,const SBlockInternal & Right) const
```

AST · строки 4334–4345

```
4338 Если (Symbol == u8"" || Symbol == u8"is" || Symbol == u8"=")
4339   Записывает в Symbol значение u8":="
4340 Объявляет — SBlockInternal LeftBlock;
4341 Вызывает this->SyntaxesAppend(LeftBlock.Elements, LeftSyntax)
4342 Вызывает ULANG_GRAMMAR_LET(Macro, this->Ident(SSnippet{}, u8"operator'", Symbol, u8"'"))
4344 Возвращает this->Invoke(Snippet, Macro, LeftBlock, &Right, nullptr)
```

<a id="sym-1593851"></a>

## Verse::Grammar::TGenerate::Leading

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4346 · function

```
SyntaxType Verse::Grammar::TGenerate::Leading(const CaptureType &,const SyntaxType & Syntax) const
```

AST · строки 4346–4350

```
4349 Возвращает Syntax
```

<a id="sym-1593852"></a>

## Verse::Grammar::TGenerate::Trailing

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4351 · function

```
SyntaxType Verse::Grammar::TGenerate::Trailing(const SyntaxType & Syntax,const CaptureType &) const
```

AST · строки 4351–4355

```
4354 Возвращает Syntax
```

<a id="sym-1593853"></a>

## Verse::Grammar::TGenerate::File

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4356 · function

```
TResult<SyntaxType,ErrorType> Verse::Grammar::TGenerate::File(const SBlockInternal & Block) const
```

Возвращает результат Parenthesis с аргументами Block. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4356–4359

```
4358 Возвращает Parenthesis(Block)
```

<a id="sym-1593854"></a>

## Verse::Grammar::TGenerate::Text

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4364 · function

```
void Verse::Grammar::TGenerate::Text(CaptureType & Capture,const SSnippet & Snippet,EPlace Place) const
```

AST · строки 4364–4368

```
4366 Если (Place == EPlace::Content || Place == EPlace::String)
4367   Вызывает this->GeneratorType::Text(Capture, Snippet, Place)
```

<a id="sym-1593855"></a>

## Verse::Grammar::TGenerate::NewLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4369 · function

```
void Verse::Grammar::TGenerate::NewLine(CaptureType & Capture,const SSnippet &,EPlace Place) const
```

AST · строки 4369–4379

```
4372 Если (Place == EPlace::Content)
4374   Объявляет — char8_t Char8 = '\n';
4375   Объявляет — SSnippet NewSnippet = {};
4376   Записывает в NewSnippet.Text значение SText{&Char8, &Char8 + 1}
4377   Вызывает this->GeneratorType::Text(Capture, NewSnippet, Place)
```

<a id="sym-1593856"></a>

## Verse::Grammar::TGenerate::StringBackslash

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4380 · function

```
void Verse::Grammar::TGenerate::StringBackslash(CaptureType & Capture,const SSnippet &,EPlace Place,char8_t Backslashed) const
```

AST · строки 4380–4394

```
4383 Если (Place == EPlace::Content || Place == EPlace::String)
4386   Объявляет — char8_t Char8 = Backslashed == 'n' ? '\n' : Backslashed == 'r' ? '\r' : Backslashed == 't' ? '\t' : Backslashed;
4390   Объявляет — SSnippet NewSnippet = {};
4391   Записывает в NewSnippet.Text значение SText{&Char8, &Char8 + 1}
4392   Вызывает this->GeneratorType::Text(Capture, NewSnippet, Place)
```

<a id="sym-1593857"></a>

## Verse::Grammar::TGenerate::LineCmt

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4397 · function

```
void Verse::Grammar::TGenerate::LineCmt(CaptureType &,const SSnippet &,EPlace,const CaptureType &) const
```

AST · строки 4397–4398

```
4398 Пустое тело функции.
```

<a id="sym-1593858"></a>

## Verse::Grammar::TGenerate::BlockCmt

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4399 · function

```
void Verse::Grammar::TGenerate::BlockCmt(CaptureType &,const SSnippet &,EPlace,const CaptureType &) const
```

AST · строки 4399–4400

```
4400 Пустое тело функции.
```

<a id="sym-1593859"></a>

## Verse::Grammar::TGenerate::IndCmt

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4401 · function

```
void Verse::Grammar::TGenerate::IndCmt(CaptureType &,const SSnippet &,EPlace,const CaptureType &) const
```

AST · строки 4401–4402

```
4402 Пустое тело функции.
```

<a id="sym-1593860"></a>

## Verse::Grammar::TGenerate::Indent

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4403 · function

```
void Verse::Grammar::TGenerate::Indent(CaptureType &,const SSnippet &,EPlace) const
```

AST · строки 4403–4404

```
4404 Пустое тело функции.
```

<a id="sym-1593861"></a>

## Verse::Grammar::TGenerate::BlankLine

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4405 · function

```
void Verse::Grammar::TGenerate::BlankLine(CaptureType &,const SSnippet &,EPlace) const
```

AST · строки 4405–4406

```
4406 Пустое тело функции.
```

<a id="sym-1593862"></a>

## Verse::Grammar::TGenerate::Semicolon

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4407 · function

```
void Verse::Grammar::TGenerate::Semicolon(CaptureType &,const SSnippet &) const
```

AST · строки 4407–4408

```
4408 Пустое тело функции.
```

<a id="sym-1593863"></a>

## Verse::Grammar::TGenerate::MarkupTrim

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4409 · function

```
void Verse::Grammar::TGenerate::MarkupTrim(CaptureType & Capture) const
```

AST · строки 4409–4409

```
4409 Записывает в Capture значение CaptureType()
```

<a id="sym-1593864"></a>

## Verse::Grammar::TGenerate::MarkupStart

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4410 · function

```
void Verse::Grammar::TGenerate::MarkupStart(CaptureType &,const SSnippet &) const
```

AST · строки 4410–4411

```
4411 Пустое тело функции.
```

<a id="sym-1593865"></a>

## Verse::Grammar::TGenerate::MarkupTag

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4412 · function

```
void Verse::Grammar::TGenerate::MarkupTag(CaptureType &,const SSnippet &) const
```

AST · строки 4412–4413

```
4413 Пустое тело функции.
```

<a id="sym-1593866"></a>

## Verse::Grammar::TGenerate::MarkupStop

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4414 · function

```
void Verse::Grammar::TGenerate::MarkupStop(CaptureType &,const SSnippet &) const
```

AST · строки 4414–4415

```
4415 Пустое тело функции.
```

<a id="sym-1593867"></a>

## Verse::Grammar::TGenerate::LinePrefix

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4416 · function

```
void Verse::Grammar::TGenerate::LinePrefix(CaptureType &,const SSnippet &) const
```

AST · строки 4416–4417

```
4417 Пустое тело функции.
```

<a id="sym-1593868"></a>

## Verse::Grammar::File

Source/Runtime/VerseCompiler/Public/uLang/Parser/VerseGrammar.h, строка 4425 · function

```
TResult<typename GeneratorType::SyntaxType,typename GeneratorType::ErrorType> Verse::Grammar::File(GeneratorType & Gen,uint64_t n,const char8_t * s,uint64_t Line=1)
```

AST · строки 4425–4429

```
4427 Объявляет — auto Parser = CParser(Gen, n, s, Line);
4428 Возвращает Parser.CheckResult(Parser.File())
```

<a id="sym-1593869"></a>

## uLang::DigestGenerator::Generate

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/DigestGenerator.h, строка 21 · prototype

```
bool uLang::DigestGenerator::Generate(CSemanticProgram & Program,const CAstPackage & Package,bool bIncludeInternalDefinitions,bool bIncludeEpicInternalDefinitions,const TSRef<CDiagnostics> & Diagnostics,const CUTF8String * Notes,CUTF8String & OutDigestCode,TArray<const CAstPackage * > & OutDigestPackageDependencies)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591506)

Комментарий исходника

```
Generates a text digest for a given program and a package within it
```

<a id="sym-1593870"></a>

## uLang::GenerateIr

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/IRGenerator.h, строка 22 · prototype

```
bool uLang::GenerateIr(const TSRef<CSemanticProgram> & Program,const TSRef<CDiagnostics> & Diagnostics,SBuildParams::EWhichVM TargetVM)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591656)

Комментарий исходника

```
Stand-alone IR generator, use _AstProject to fill in _IrProject in CSemanticProgram
```

<a id="sym-1593871"></a>

## uLang::CIrGeneratorPass::~CIrGeneratorPass

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/IRGeneratorPass.h, строка 17 · function

```
uLang::CIrGeneratorPass::~CIrGeneratorPass()
```

Передаёт управление ULANG_ASSERTF с аргументами !_Program, "Destructor called without clean up.". Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает ULANG_ASSERTF(!_Program, "Destructor called without clean up.")
```

<a id="sym-1593872"></a>

## uLang::CIrGeneratorPass::Initialize

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/IRGeneratorPass.h, строка 22 · function

```
void uLang::CIrGeneratorPass::Initialize(const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 22–28

```
24 Вызывает ULANG_ASSERTF(!_Program, "Initialize called without a paired clean up.")
25 Записывает в _Program значение ProgramContext._Program
26 Записывает в _Diagnostics значение BuildContext._Diagnostics
27 Записывает в _TargetVM значение BuildContext._Params._TargetVM
```

<a id="sym-1593873"></a>

## uLang::CIrGeneratorPass::CleanUp

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/IRGeneratorPass.h, строка 30 · function

```
void uLang::CIrGeneratorPass::CleanUp(void)
```

AST · строки 30–34

```
32 Вызывает _Program.Reset()
33 Вызывает _Diagnostics.Reset()
```

<a id="sym-1593874"></a>

## uLang::CIrGeneratorPass::ProcessAst

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/IRGeneratorPass.h, строка 37 · function

```
void uLang::CIrGeneratorPass::ProcessAst() const
```

AST · строки 37–42

```
39 Вызывает ULANG_ASSERTF(_Program, "ProcesAst called without initializing.")
41 Вызывает GenerateIr(_Program.AsRef(), _Diagnostics.AsRef(), _TargetVM)
```

<a id="sym-1593875"></a>

## uLang::CSemanticAnalyzer::CSemanticAnalyzer

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzer.h, строка 27 · prototype

```
uLang::CSemanticAnalyzer::CSemanticAnalyzer(const TSRef<CSemanticProgram> &,const SBuildContext &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592340)

<a id="sym-1593876"></a>

## uLang::CSemanticAnalyzer::~CSemanticAnalyzer

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzer.h, строка 28 · prototype

```
uLang::CSemanticAnalyzer::~CSemanticAnalyzer()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592341)

<a id="sym-1593877"></a>

## uLang::CSemanticAnalyzer::ProcessVst

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzer.h, строка 30 · prototype

```
bool uLang::CSemanticAnalyzer::ProcessVst(const Verse::Vst::Project & Vst,const ESemanticPass Stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1593878"></a>

## uLang::CSemanticAnalyzer::GetSemanticProgram

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzer.h, строка 32 · prototype

```
const TSRef<CSemanticProgram> & uLang::CSemanticAnalyzer::GetSemanticProgram() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592343)

<a id="sym-1593879"></a>

## uLang::CSemanticAnalyzerPass::~CSemanticAnalyzerPass

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzerPass.h, строка 17 · function

```
uLang::CSemanticAnalyzerPass::~CSemanticAnalyzerPass()
```

AST · строки 17–20

```
19 Вызывает ULANG_ASSERTF(!_Context.IsValid(), "Destructor called without clean up.")
```

<a id="sym-1593880"></a>

## uLang::CSemanticAnalyzerPass::Initialize

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzerPass.h, строка 22 · function

```
void uLang::CSemanticAnalyzerPass::Initialize(const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

AST · строки 22–26

```
24 Вызывает ULANG_ASSERTF(!_Context.IsValid(), "Initialize called without a paired clean up.")
25 Записывает в _Context значение TUPtr<CSemanticAnalyzer>::New(ProgramContext._Program, BuildContext)
```

<a id="sym-1593881"></a>

## uLang::CSemanticAnalyzerPass::CleanUp

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzerPass.h, строка 28 · function

```
void uLang::CSemanticAnalyzerPass::CleanUp(void)
```

Передаёт управление _Context.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает _Context.Reset()
```

<a id="sym-1593882"></a>

## uLang::CSemanticAnalyzerPass::ProcessVst

Source/Runtime/VerseCompiler/Public/uLang/SemanticAnalyzer/SemanticAnalyzerPass.h, строка 34 · function

```
TSRef<CSemanticProgram> uLang::CSemanticAnalyzerPass::ProcessVst(const Verse::Vst::Project & Vst,const ESemanticPass Pass) const
```

AST · строки 34–39

```
36 Вызывает ULANG_ASSERTF(_Context.IsValid(), "ProcessVst called without initializing.")
37 Вызывает _Context->ProcessVst(Vst, Pass)
38 Возвращает _Context->GetSemanticProgram()
```

<a id="sym-1593883"></a>

## uLang::SAccessLevel::SAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessLevel.h, строка 39 · function

```
uLang::SAccessLevel::SAccessLevel()
```

AST · строки 39–41

```
40 Инициализирует — : _Kind(SAccessLevel::EKind::Internal)
41 Пустое тело функции.
```

<a id="sym-1593884"></a>

## uLang::SAccessLevel::SAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessLevel.h, строка 42 · function

```
uLang::SAccessLevel::SAccessLevel(SAccessLevel::EKind Kind)
```

AST · строки 42–44

```
43 Инициализирует — : _Kind(Kind)
44 Пустое тело функции.
```

<a id="sym-1593885"></a>

## uLang::SAccessLevel::SAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessLevel.h, строка 45 · prototype

```
uLang::SAccessLevel::SAccessLevel(const SAccessLevel &)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1593886"></a>

## uLang::SAccessLevel::operator =

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessLevel.h, строка 46 · prototype

```
SAccessLevel & uLang::SAccessLevel::operator =(const SAccessLevel &)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1593887"></a>

## uLang::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessLevel.h, строка 48 · function

```
bool uLang::operator !=(const SAccessLevel & Lhs,const SAccessLevel & Rhs)
```

AST · строки 48–52

```
50 Возвращает Lhs._Kind != Rhs._Kind || Lhs._Scopes != Rhs._Scopes
```

<a id="sym-1593888"></a>

## uLang::SAccessLevel::AsCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessLevel.h, строка 54 · prototype

```
CUTF8String uLang::SAccessLevel::AsCode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592344)

<a id="sym-1593889"></a>

## uLang::SAccessLevel::KindAsCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessLevel.h, строка 56 · function

```
const char * uLang::SAccessLevel::KindAsCString(SAccessLevel::EKind AccessLevelKind)
```

AST · строки 56–68

```
58 Выбор ветви — switch (AccessLevelKind)
60   Ветка SAccessLevel::EKind::Public
60     Возвращает "public"
61   Ветка SAccessLevel::EKind::Internal
61     Возвращает "internal"
62   Ветка SAccessLevel::EKind::Protected
62     Возвращает "protected"
63   Ветка SAccessLevel::EKind::Private
63     Возвращает "private"
64   Ветка SAccessLevel::EKind::Scoped
64     Возвращает "scoped"
65   Ветка SAccessLevel::EKind::EpicInternal
65     Возвращает "epic_internal"
66   Ветка default
66     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593890"></a>

## uLang::SAccessibilityScope::IsUniversal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 37 · function

```
bool uLang::SAccessibilityScope::IsUniversal() const
```

Результат определяет оператор == для левого операнда _Kind и правого операнда SAccessibilityScope::EKind::Universal.

AST · строки 37–37

```
37 Возвращает _Kind == SAccessibilityScope::EKind::Universal
```

<a id="sym-1593891"></a>

## uLang::SAccessibilityScope::IsEpicInternal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 38 · function

```
bool uLang::SAccessibilityScope::IsEpicInternal() const
```

Результат определяет оператор == для левого операнда _Kind и правого операнда SAccessibilityScope::EKind::EpicInternal.

AST · строки 38–38

```
38 Возвращает _Kind == SAccessibilityScope::EKind::EpicInternal
```

<a id="sym-1593892"></a>

## uLang::SAccessibilityScope::IsVisibleInDigest

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 40 · function

```
bool uLang::SAccessibilityScope::IsVisibleInDigest(SDigestScope DigestScope) const
```

AST · строки 40–50

```
42 Выбор ветви — switch (_Kind)
44   Ветка EKind::Universal
44     Возвращает true
45   Ветка EKind::EpicInternal
45     Возвращает DigestScope.bEpicInternal
46   Ветка EKind::Scope
46     Возвращает DigestScope.bInternal
47   Ветка default
48     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1593893"></a>

## uLang::SAccessibilityScope::IsMoreAccessibleThan

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 52 · function

```
bool uLang::SAccessibilityScope::IsMoreAccessibleThan(const SAccessibilityScope & Other,const uint32_t UploadedAtFnVersion) const
```

AST · строки 52–52

```
52 Возвращает !IsSubsetOf(Other, UploadedAtFnVersion)
```

<a id="sym-1593894"></a>

## uLang::SAccessibilityScope::IsLessAccessibleThan

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 53 · function

```
bool uLang::SAccessibilityScope::IsLessAccessibleThan(const SAccessibilityScope & Other,const uint32_t UploadedAtFnVersion) const
```

Возвращает результат Other.IsMoreAccessibleThan с аргументами *this, UploadedAtFnVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Other.IsMoreAccessibleThan(*this, UploadedAtFnVersion)
```

<a id="sym-1593895"></a>

## uLang::SAccessibilityScope::IsSubsetOf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 54 · prototype

```
bool uLang::SAccessibilityScope::IsSubsetOf(const SAccessibilityScope & Other,const uint32_t UploadedAtFnVersion) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592346)

<a id="sym-1593896"></a>

## uLang::SAccessibilityScope::Describe

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 55 · prototype

```
CUTF8String uLang::SAccessibilityScope::Describe() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592345)

<a id="sym-1593897"></a>

## uLang::GetAccessibilityScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 58 · prototype

```
SAccessibilityScope uLang::GetAccessibilityScope(const CDefinition & Definition,const SAccessLevel & InitialAccessLevel)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592348)

<a id="sym-1593898"></a>

## uLang::GetAccessibilityScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 59 · prototype

```
SAccessibilityScope uLang::GetAccessibilityScope(const CDefinition & Definition)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592351)

<a id="sym-1593899"></a>

## uLang::GetConstructorAccessibilityScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 61 · prototype

```
SAccessibilityScope uLang::GetConstructorAccessibilityScope(const CClassDefinition & Class)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592352)

<a id="sym-1593900"></a>

## uLang::GetConstructorAccessibilityScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AccessibilityScope.h, строка 62 · prototype

```
SAccessibilityScope uLang::GetConstructorAccessibilityScope(const CInterface & Interface)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592353)

<a id="sym-1593901"></a>

## uLang::PrintAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AstPrinter.h, строка 12 · prototype

```
CUTF8String uLang::PrintAst(const CSemanticProgram & Program,const CAstNode & RootNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592369)

<a id="sym-1593902"></a>

## uLang::SAttribute::GetTextValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 30 · prototype

```
TOptional<CUTF8String> uLang::SAttribute::GetTextValue() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592374)

<a id="sym-1593903"></a>

## uLang::IsAttributeHack

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 33 · prototype

```
bool uLang::IsAttributeHack(const SAttribute &,const CClass * AttributeClass,const CSemanticProgram &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592372)

<a id="sym-1593904"></a>

## uLang::IsAttributeHack

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 34 · prototype

```
bool uLang::IsAttributeHack(const SAttribute &,const CFunction * AttributeFunction,const CSemanticProgram &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592373)

<a id="sym-1593905"></a>

## uLang::FindAttributeHack

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 37 · function

```
TIterator uLang::FindAttributeHack(TIterator First,TIterator Last,const ClassOrFunction * AttributeClassOrFunction,const CSemanticProgram & Program)
```

AST · строки 37–47

```
39 Цикл — for (; First != Last; ++First)
41   Если (IsAttributeHack(*First, AttributeClassOrFunction, Program))
43     Выходит из ближайшего цикла или switch — break;
46 Возвращает First
```

<a id="sym-1593906"></a>

## uLang::CAttributable::HasAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 55 · function

```
bool uLang::CAttributable::HasAttributes() const
```

AST · строки 55–55

```
55 Возвращает _Attributes.Num() > 0
```

<a id="sym-1593907"></a>

## uLang::CAttributable::HasAttributeClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 56 · prototype

```
UE_API bool uLang::CAttributable::HasAttributeClass(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592375)

<a id="sym-1593908"></a>

## uLang::CAttributable::HasAttributeSubclass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 57 · prototype

```
UE_API bool uLang::CAttributable::HasAttributeSubclass(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592376)

<a id="sym-1593909"></a>

## uLang::CAttributable::GetAttributeClassCount

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 59 · prototype

```
UE_API int32_t uLang::CAttributable::GetAttributeClassCount(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592377)

<a id="sym-1593910"></a>

## uLang::CAttributable::GetAttributesWithAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 61 · prototype

```
UE_API TArray<const CExpressionBase * > uLang::CAttributable::GetAttributesWithAttribute(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592378)

<a id="sym-1593911"></a>

## uLang::CAttributable::FindAttributeExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 63 · prototype

```
UE_API const CExpressionBase * uLang::CAttributable::FindAttributeExpr(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592385)

<a id="sym-1593912"></a>

## uLang::CAttributable::FindAttributeSubclassExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 64 · prototype

```
UE_API const CExpressionBase * uLang::CAttributable::FindAttributeSubclassExpr(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592386)

<a id="sym-1593913"></a>

## uLang::CAttributable::FindAttributeExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 65 · prototype

```
UE_API const TArray<CExpressionBase * > uLang::CAttributable::FindAttributeExprs(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592387)

<a id="sym-1593914"></a>

## uLang::CAttributable::FindAttributeSubclassExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 66 · prototype

```
UE_API const TArray<CExpressionBase * > uLang::CAttributable::FindAttributeSubclassExprs(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592388)

<a id="sym-1593915"></a>

## uLang::CAttributable::FindAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 68 · prototype

```
UE_API TOptional<SAttribute> uLang::CAttributable::FindAttribute(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592382)

<a id="sym-1593916"></a>

## uLang::CAttributable::FindAttributeHack

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 69 · prototype

```
UE_API TOptional<SAttribute> uLang::CAttributable::FindAttributeHack(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592383)

<a id="sym-1593917"></a>

## uLang::CAttributable::FindAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 70 · prototype

```
UE_API TArray<SAttribute> uLang::CAttributable::FindAttributes(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592384)

<a id="sym-1593918"></a>

## uLang::CAttributable::AddAttributeClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 72 · prototype

```
UE_API void uLang::CAttributable::AddAttributeClass(const CClass * AttributeClass)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592389)

<a id="sym-1593919"></a>

## uLang::CAttributable::AddAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 73 · prototype

```
UE_API void uLang::CAttributable::AddAttribute(SAttribute Attribute)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592390)

<a id="sym-1593920"></a>

## uLang::CAttributable::RemoveAttributeClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 74 · prototype

```
UE_API void uLang::CAttributable::RemoveAttributeClass(const CClass * AttributeClass,const CSemanticProgram & Program)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592391)

<a id="sym-1593921"></a>

## uLang::CAttributable::GetAttributeTextValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 77 · prototype

```
UE_API TOptional<CUTF8String> uLang::CAttributable::GetAttributeTextValue(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592393)

Комментарий исходника

```
@HACK: SOL-972, We need full proper support for compile-time evaluation of attribute types
```

<a id="sym-1593922"></a>

## uLang::CAttributable::GetAttributeTextValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 78 · prototype

```
UE_API TOptional<CUTF8String> uLang::CAttributable::GetAttributeTextValue(const TArray<SAttribute> & Attributes,const CClass * AttributeClass,const CSemanticProgram & Program)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592392)

<a id="sym-1593923"></a>

## uLang::CAttributable::operator =

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 100 · prototype

```
CAttributable & uLang::CAttributable::operator =(const CAttributable & Other)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1593924"></a>

## uLang::CAttributable::operator =

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 101 · prototype

```
CAttributable & uLang::CAttributable::operator =(CAttributable && Other)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1593925"></a>

## uLang::CAttributable::HasAttributeClassHack

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 103 · prototype

```
UE_API bool uLang::CAttributable::HasAttributeClassHack(const CClass * AttributeClass,const CSemanticProgram &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592394)

<a id="sym-1593926"></a>

## uLang::CAttributable::HasAttributeFunctionHack

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 104 · prototype

```
UE_API bool uLang::CAttributable::HasAttributeFunctionHack(const CFunction * AttributeFunction,const CSemanticProgram &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592395)

<a id="sym-1593927"></a>

## uLang::CAttributable::IsAttributeClassImpl

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 109 · prototype

```
bool uLang::CAttributable::IsAttributeClassImpl(const SAttribute & Attr,const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592379)

<a id="sym-1593928"></a>

## uLang::CAttributable::FindAttributeImpl

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 111 · prototype

```
TOptional<int32_t> uLang::CAttributable::FindAttributeImpl(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592380)

<a id="sym-1593929"></a>

## uLang::CAttributable::FindAttributesImpl

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Attributable.h, строка 113 · prototype

```
TArray<int32_t> uLang::CAttributable::FindAttributesImpl(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592381)

<a id="sym-1593930"></a>

## uLang::GetAvailableAttributeVersion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AvailableAttributeUtils.h, строка 17 · prototype

```
TOptional<uint64_t> uLang::GetAvailableAttributeVersion(const SAttribute & AvailableAttribute,const CSemanticProgram & SemanticProgram)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592400)

<a id="sym-1593931"></a>

## uLang::GetAvailableAttributeVersion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AvailableAttributeUtils.h, строка 18 · prototype

```
TOptional<uint64_t> uLang::GetAvailableAttributeVersion(const CDefinition & Definition,const CSemanticProgram & SemanticProgram)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592401)

<a id="sym-1593932"></a>

## uLang::CalculateCombinedAvailableAttributeVersion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AvailableAttributeUtils.h, строка 19 · prototype

```
TOptional<uint64_t> uLang::CalculateCombinedAvailableAttributeVersion(const CDefinition & Definition,const CSemanticProgram & SemanticProgram)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592402)

<a id="sym-1593933"></a>

## uLang::IsDefinitionAvailableAtVersion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/AvailableAttributeUtils.h, строка 20 · prototype

```
bool uLang::IsDefinitionAvailableAtVersion(const CDefinition & Definition,uint64_t Version,const CSemanticProgram & SemanticProgram)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592404)

<a id="sym-1593934"></a>

## uLang::CCaptureControlScope::CCaptureControlScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureControlScope.h, строка 14 · function

```
uLang::CCaptureControlScope::CCaptureControlScope(CScope * Parent,CSemanticProgram & Program)
```

AST · строки 14–17

```
15 Инициализирует — : CControlScope{Parent, Program}
16 Пустое тело функции.
```

<a id="sym-1593935"></a>

## uLang::CCaptureControlScope::AsScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureControlScope.h, строка 19 · function

```
CScope * uLang::CCaptureControlScope::AsScope()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 19–19

```
19 Возвращает this
```

<a id="sym-1593936"></a>

## uLang::CCaptureControlScope::AsCaptureScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureControlScope.h, строка 21 · function

```
const CCaptureScope * uLang::CCaptureControlScope::AsCaptureScopeNullable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 21–21

```
21 Возвращает this
```

<a id="sym-1593937"></a>

## uLang::CCaptureControlScope::GetParentCaptureScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureControlScope.h, строка 23 · function

```
CCaptureScope * uLang::CCaptureControlScope::GetParentCaptureScope() const
```

Возвращает результат _Parent->GetCaptureScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает _Parent->GetCaptureScope()
```

<a id="sym-1593938"></a>

## uLang::CCaptureScope::~CCaptureScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 16 · prototype

```
uLang::CCaptureScope::~CCaptureScope()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1593939"></a>

## uLang::CCaptureScope::AsScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 18 · prototype

```
CScope * uLang::CCaptureScope::AsScope()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593940"></a>

## uLang::CCaptureScope::GetParentCaptureScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 20 · prototype

```
CCaptureScope * uLang::CCaptureScope::GetParentCaptureScope() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1593941"></a>

## uLang::CCaptureScope::HasEmptyTransitiveCaptures

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 22 · function

```
bool uLang::CCaptureScope::HasEmptyTransitiveCaptures() const
```

AST · строки 22–25

```
24 Возвращает _bEmptyTransitiveCaptures
```

<a id="sym-1593942"></a>

## uLang::CCaptureScope::NumCaptures

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 27 · function

```
uint32_t uLang::CCaptureScope::NumCaptures() const
```

Возвращает результат _Captures.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает _Captures.Num()
```

<a id="sym-1593943"></a>

## uLang::CCaptureScope::GetCaptures

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 32 · function

```
TArray<const CDefinition * > uLang::CCaptureScope::GetCaptures() const
```

AST · строки 32–40

```
34 Объявляет — TArray<const CDefinition*> Captures(static_cast<int32_t>(_Captures.Num()));
35 Перебор — for (auto [Definition, Index] : _Captures)
37   Записывает в Captures[Index] значение Definition
39 Возвращает Captures
```

<a id="sym-1593944"></a>

## uLang::CCaptureScope::GetCapture

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 42 · function

```
const uint32_t * uLang::CCaptureScope::GetCapture(const CDefinition & Definition) const
```

Возвращает результат _Captures.Find с аргументами &Definition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает _Captures.Find(&Definition)
```

<a id="sym-1593945"></a>

## uLang::CCaptureScope::MaybeAddCapture

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 50 · prototype

```
void uLang::CCaptureScope::MaybeAddCapture(const CDefinition &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592405)

Комментарий исходника

```
Add a definition to the captures of the ancestor capture scope where
the argument definition is free, but not free in the ancestor capture
scopes's enclosing capture scope.
```

<a id="sym-1593946"></a>

## uLang::CCaptureScope::AddAncestorCapture

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 52 · prototype

```
void uLang::CCaptureScope::AddAncestorCapture(const CDefinition & Definition,const CCaptureScope & DefinitionCaptureScope)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592406)

<a id="sym-1593947"></a>

## uLang::CCaptureScope::AddCapture

Source/Runtime/VerseCompiler/Public/uLang/Semantics/CaptureScope.h, строка 55 · function

```
void uLang::CCaptureScope::AddCapture(const CDefinition & Definition)
```

AST · строки 55–58

```
57 Вызывает _Captures.FindOrInsert(&Definition, _Captures.Num())
```

<a id="sym-1593948"></a>

## uLang::CControlScope::CControlScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ControlScope.h, строка 17 · function

```
uLang::CControlScope::CControlScope(CScope * Parent,CSemanticProgram & Program)
```

AST · строки 17–20

```
18 Инициализирует — : CLogicalScope{EKind::ControlScope, Parent, Program}
19 Пустое тело функции.
```

<a id="sym-1593949"></a>

## uLang::CControlScope::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ControlScope.h, строка 23 · function

```
CSymbol uLang::CControlScope::GetScopeName() const
```

AST · строки 23–23

```
23 Возвращает {}
```

<a id="sym-1593950"></a>

## uLang::CControlScope::AsCaptureScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ControlScope.h, строка 26 · function

```
const CCaptureScope * uLang::CControlScope::AsCaptureScopeNullable() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-1593951"></a>

## uLang::SClassVarAccessorFunctions::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 34 · function

```
uLang::SClassVarAccessorFunctions::operator bool() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Getters.Num() && Setters.Num()
```

<a id="sym-1593952"></a>

## uLang::IsExternallyWritable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 49 · function

```
bool uLang::IsExternallyWritable(EPersistenceExternalAccess Arg)
```

AST · строки 49–52

```
51 Возвращает static_cast<std::uint8_t>(Arg) & static_cast<std::uint8_t>(EPersistenceExternalAccess::Write)
```

<a id="sym-1593953"></a>

## uLang::IsExternallyReadable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 54 · function

```
bool uLang::IsExternallyReadable(EPersistenceExternalAccess Arg)
```

AST · строки 54–57

```
56 Возвращает static_cast<std::uint8_t>(Arg) & static_cast<std::uint8_t>(EPersistenceExternalAccess::Read)
```

<a id="sym-1593954"></a>

## uLang::GetPersistenceExternalAccess

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 59 · prototype

```
UE_API EPersistenceExternalAccess uLang::GetPersistenceExternalAccess(const CAttributable &,const CSemanticProgram &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592407)

<a id="sym-1593955"></a>

## uLang::CDataDefinition::CDataDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 79 · function

```
uLang::CDataDefinition::CDataDefinition(const CSymbol & IdentName,CScope & EnclosingScope)
```

AST · строки 79–82

```
80 Инициализирует — : CDataDefinition(IdentName, EnclosingScope, nullptr)
81 Пустое тело функции.
```

<a id="sym-1593956"></a>

## uLang::CDataDefinition::CDataDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 84 · function

```
uLang::CDataDefinition::CDataDefinition(const CSymbol & IdentName,CScope & EnclosingScope,const CTypeBase * Type)
```

AST · строки 84–88

```
85 Инициализирует — : CDefinition(StaticDefinitionKind, EnclosingScope, IdentName) , _Type(Type)
87 Пустое тело функции.
```

<a id="sym-1593957"></a>

## uLang::CDataDefinition::SetPrototypeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 91 · function

```
void uLang::CDataDefinition::SetPrototypeDefinition(const CDataDefinition & PrototypeDefinition)
```

Передаёт управление CDefinition::SetPrototypeDefinition с аргументами PrototypeDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает CDefinition::SetPrototypeDefinition(PrototypeDefinition)
```

<a id="sym-1593958"></a>

## uLang::CDataDefinition::GetPrototypeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 92 · function

```
const CDataDefinition * uLang::CDataDefinition::GetPrototypeDefinition() const
```

AST · строки 92–92

```
92 Возвращает static_cast<const CDataDefinition*>(CDefinition::GetPrototypeDefinition())
```

<a id="sym-1593959"></a>

## uLang::CDataDefinition::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 94 · prototype

```
UE_API void uLang::CDataDefinition::SetAstNode(CExprDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592408)

<a id="sym-1593960"></a>

## uLang::CDataDefinition::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 95 · prototype

```
UE_API CExprDefinition * uLang::CDataDefinition::GetAstNode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592409)

<a id="sym-1593961"></a>

## uLang::CDataDefinition::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 97 · prototype

```
UE_API void uLang::CDataDefinition::SetIrNode(CExprDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592410)

<a id="sym-1593962"></a>

## uLang::CDataDefinition::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 98 · prototype

```
UE_API CExprDefinition * uLang::CDataDefinition::GetIrNode(bool bForce=false) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592411)

<a id="sym-1593963"></a>

## uLang::CDataDefinition::IsNativeRepresentation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 100 · prototype

```
UE_API bool uLang::CDataDefinition::IsNativeRepresentation() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592412)

<a id="sym-1593964"></a>

## uLang::CDataDefinition::SetType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 102 · function

```
void uLang::CDataDefinition::SetType(const CTypeBase * Type)
```

Выполняет присваивание _Type из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в _Type значение Type
```

<a id="sym-1593965"></a>

## uLang::CDataDefinition::GetType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 103 · function

```
const CTypeBase * uLang::CDataDefinition::GetType() const
```

AST · строки 103–103

```
103 Возвращает _Type
```

<a id="sym-1593966"></a>

## uLang::CDataDefinition::GetScopePath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 105 · prototype

```
UE_API void uLang::CDataDefinition::GetScopePath(uLang::CUTF8StringBuilder & OutBuilder,uLang::UTF8Char SeparatorChar='.',CScope::EPathMode Mode=CScope::EPathMode::Default) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1593967"></a>

## uLang::CDataDefinition::GetScopePath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 106 · prototype

```
UE_API CUTF8String uLang::CDataDefinition::GetScopePath(uLang::UTF8Char SeparatorChar='.',CScope::EPathMode Mode=CScope::EPathMode::Default) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592414)

<a id="sym-1593968"></a>

## uLang::CDataDefinition::SetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 108 · function

```
void uLang::CDataDefinition::SetOverriddenDefinition(const CDataDefinition & OverriddenDefinition)
```

Передаёт управление CDefinition::SetOverriddenDefinition с аргументами OverriddenDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает CDefinition::SetOverriddenDefinition(OverriddenDefinition)
```

<a id="sym-1593969"></a>

## uLang::CDataDefinition::GetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 109 · function

```
const CDataDefinition * uLang::CDataDefinition::GetOverriddenDefinition() const
```

AST · строки 109–113

```
111 Объявляет — const CDefinition* OverriddenDefinition = CDefinition::GetOverriddenDefinition();
112 Возвращает OverriddenDefinition ? &OverriddenDefinition->AsChecked<CDataDefinition>() : nullptr
```

<a id="sym-1593970"></a>

## uLang::CDataDefinition::GetBaseOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 114 · function

```
const CDataDefinition & uLang::CDataDefinition::GetBaseOverriddenDefinition() const
```

Границы Ctags · строки 114–117

```
116 Возвращает CDefinition::GetBaseOverriddenDefinition().AsChecked<CDataDefinition>()
```

<a id="sym-1593971"></a>

## uLang::CDataDefinition::GetBaseClassOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 118 · function

```
const CDataDefinition & uLang::CDataDefinition::GetBaseClassOverriddenDefinition() const
```

Границы Ctags · строки 118–121

```
120 Возвращает CDefinition::GetBaseClassOverriddenDefinition().AsChecked<CDataDefinition>()
```

<a id="sym-1593972"></a>

## uLang::CDataDefinition::SetHasInitializer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 123 · function

```
void uLang::CDataDefinition::SetHasInitializer()
```

AST · строки 123–127

```
125 Вызывает ULANG_ASSERT(GetPrototypeDefinition() == this)
126 Записывает в _bHasInitializer значение true
```

<a id="sym-1593973"></a>

## uLang::CDataDefinition::HasInitializer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 128 · function

```
bool uLang::CDataDefinition::HasInitializer() const
```

AST · строки 128–131

```
130 Возвращает GetPrototypeDefinition()->_bHasInitializer
```

<a id="sym-1593974"></a>

## uLang::CDataDefinition::SetVarAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 133 · function

```
void uLang::CDataDefinition::SetVarAccessLevel(TOptional<SAccessLevel> && AccessLevel)
```

AST · строки 133–138

```
135 Вызывает ULANG_ASSERT(GetPrototypeDefinition() == this)
136 Вызывает ULANG_ASSERT(IsVar())
137 Записывает в _VarAccessLevel значение Move(AccessLevel)
```

<a id="sym-1593975"></a>

## uLang::CDataDefinition::SetIsVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 140 · function

```
void uLang::CDataDefinition::SetIsVar()
```

AST · строки 140–144

```
142 Вызывает ULANG_ASSERT(GetPrototypeDefinition() == this)
143 Записывает в _bIsVar значение true
```

<a id="sym-1593976"></a>

## uLang::CDataDefinition::SetValueDomainEffects

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 146 · function

```
void uLang::CDataDefinition::SetValueDomainEffects(SEffectSet ValueDomainEffects)
```

Выполняет присваивание _ValueDomainEffects из ValueDomainEffects. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в _ValueDomainEffects значение ValueDomainEffects
```

<a id="sym-1593977"></a>

## uLang::CDataDefinition::SetIsLiveValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 151 · function

```
void uLang::CDataDefinition::SetIsLiveValue(bool bIsLiveValue)
```

Выполняет присваивание _bIsLiveValue из bIsLiveValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в _bIsLiveValue значение bIsLiveValue
```

<a id="sym-1593978"></a>

## uLang::CDataDefinition::SelfVarAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 156 · function

```
const TOptional<SAccessLevel> & uLang::CDataDefinition::SelfVarAccessLevel() const
```

Границы Ctags · строки 156–160

```
158 Вызывает ULANG_ASSERT(IsVar())
159 Возвращает GetPrototypeDefinition()->_VarAccessLevel
```

<a id="sym-1593979"></a>

## uLang::CDataDefinition::IsVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 162 · function

```
bool uLang::CDataDefinition::IsVar() const
```

AST · строки 162–165

```
164 Возвращает GetPrototypeDefinition()->_bIsVar
```

<a id="sym-1593980"></a>

## uLang::CDataDefinition::ValueDomainEffects

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 167 · function

```
SEffectSet uLang::CDataDefinition::ValueDomainEffects() const
```

AST · строки 167–170

```
169 Возвращает _ValueDomainEffects
```

<a id="sym-1593981"></a>

## uLang::CDataDefinition::IsLive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 172 · function

```
bool uLang::CDataDefinition::IsLive() const
```

AST · строки 172–176

```
174 Объявляет — const CDataDefinition* PrototypeDefinition = GetPrototypeDefinition();
175 Возвращает PrototypeDefinition->_ValueDomainEffects.HasAny(EEffect::reads) || PrototypeDefinition->_bIsLiveValue
```

<a id="sym-1593982"></a>

## uLang::CDataDefinition::IsLiveValueDomain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 178 · function

```
bool uLang::CDataDefinition::IsLiveValueDomain() const
```

AST · строки 178–181

```
180 Возвращает GetPrototypeDefinition()->_ValueDomainEffects.HasAny(EEffect::reads)
```

<a id="sym-1593983"></a>

## uLang::CDataDefinition::IsLiveValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 183 · function

```
bool uLang::CDataDefinition::IsLiveValue() const
```

AST · строки 183–186

```
185 Возвращает GetPrototypeDefinition()->_bIsLiveValue
```

<a id="sym-1593984"></a>

## uLang::CDataDefinition::DerivedVarAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 188 · function

```
SAccessLevel uLang::CDataDefinition::DerivedVarAccessLevel() const
```

AST · строки 188–192

```
190 Вызывает ULANG_ASSERT(IsVar())
191 Возвращает GetDefinitionAccessibilityRoot().AsChecked<CDataDefinition>().SelfVarAccessLevel().Get(DefaultVarAccessLevelKind)
```

<a id="sym-1593985"></a>

## uLang::CDataDefinition::IsVarWritableFrom

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 194 · prototype

```
UE_API bool uLang::CDataDefinition::IsVarWritableFrom(const CScope &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592415)

<a id="sym-1593986"></a>

## uLang::CDataDefinition::GetDefinitionVarAccessibilityRoot

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 196 · function

```
const CDataDefinition & uLang::CDataDefinition::GetDefinitionVarAccessibilityRoot() const
```

Границы Ctags · строки 196–199

```
198 Возвращает GetDefinitionAccessibilityRoot().AsChecked<CDataDefinition>()
```

<a id="sym-1593987"></a>

## uLang::CDataDefinition::IsModuleScopedVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 201 · prototype

```
UE_API bool uLang::CDataDefinition::IsModuleScopedVar() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592416)

<a id="sym-1593988"></a>

## uLang::CDataDefinition::GetPersistenceExternalAccess

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 203 · prototype

```
UE_API EPersistenceExternalAccess uLang::CDataDefinition::GetPersistenceExternalAccess() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592417)

<a id="sym-1593989"></a>

## uLang::CDataDefinition::MarkPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 205 · prototype

```
UE_API void uLang::CDataDefinition::MarkPersistenceCompatConstraint() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592418)

<a id="sym-1593990"></a>

## uLang::CDataDefinition::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 207 · prototype

```
UE_API bool uLang::CDataDefinition::IsPersistenceCompatConstraint() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592419)

<a id="sym-1593991"></a>

## uLang::CDataDefinition::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 209 · function

```
bool uLang::CDataDefinition::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–209

```
209 Возвращает false
```

<a id="sym-1593992"></a>

## uLang::CDataDefinition::CanHaveCustomAccessors

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 212 · prototype

```
UE_API bool uLang::CDataDefinition::CanHaveCustomAccessors() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592420)

<a id="sym-1593993"></a>

## uLang::CDataDefinition::HasPredictsAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 214 · prototype

```
UE_API bool uLang::CDataDefinition::HasPredictsAttribute() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592421)

<a id="sym-1593994"></a>

## uLang::CDataDefinition::CanBeAccessedFromPredicts

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 215 · prototype

```
UE_API bool uLang::CDataDefinition::CanBeAccessedFromPredicts() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592422)

<a id="sym-1593995"></a>

## uLang::CDataDefinition::InstantiateDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 217 · prototype

```
UE_API void uLang::CDataDefinition::InstantiateDefinition(CScope & InstPositiveScope,CScope & InstNegativeScope,const CNormalType & InstType,const TArray<STypeVariableSubstitution> & Substitutions) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592423)

<a id="sym-1593996"></a>

## uLang::CDataDefinition::CreateNegativeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/DataDefinition.h, строка 218 · prototype

```
UE_API void uLang::CDataDefinition::CreateNegativeDefinition(CScope & NegativeScope) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592424)

<a id="sym-1593997"></a>

## uLang::SQualifier::GetConstrainedQualifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 54 · prototype

```
SQualifier uLang::SQualifier::GetConstrainedQualifier() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592425)

<a id="sym-1593998"></a>

## uLang::SQualifier::GetNominalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 56 · function

```
const CNominalType * uLang::SQualifier::GetNominalType() const
```

AST · строки 56–63

```
58 Если (_Type == EType::NominalType)
60   Возвращает U._NominalType
62 Возвращает nullptr
```

<a id="sym-1593999"></a>

## uLang::SQualifier::GetLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 64 · function

```
const CLogicalScope * uLang::SQualifier::GetLogicalScope() const
```

AST · строки 64–70

```
65 Если (_Type == EType::LogicalScope)
67   Возвращает U._LogicalScope
69 Возвращает nullptr
```

<a id="sym-1594000"></a>

## uLang::SQualifier::NominalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 71 · function

```
SQualifier uLang::SQualifier::NominalType(const CNominalType * NominalType)
```

AST · строки 71–74

```
73 Возвращает { .U = {._NominalType = NominalType},._Type = EType::NominalType }
```

