# Записи 254001–255000

[По модулям](README.md) · [Предыдущий том](symbols-0254.md) · [Следующий том](symbols-0256.md)

<a id="sym-254001"></a>

## UE::Learning::FrameAttribute::Private::Log

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 488 · function

```
void UE::Learning::FrameAttribute::Private::Log(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 488–496

```
490 Вызывает check(Out.Num() == In.Num())
491 Объявляет — const int32 ValueNum = Out.Num();
492 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
494   Записывает в Out[ValueIdx] значение FMath::Loge(In[ValueIdx])
```

<a id="sym-254002"></a>

## UE::Learning::FrameAttribute::Private::Exp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 498 · function

```
void UE::Learning::FrameAttribute::Private::Exp(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 498–506

```
500 Вызывает check(Out.Num() == In.Num())
501 Объявляет — const int32 ValueNum = Out.Num();
502 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
504   Записывает в Out[ValueIdx] значение FMath::Exp(In[ValueIdx])
```

<a id="sym-254003"></a>

## UE::Learning::FrameAttribute::Private::Sqrt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 508 · function

```
void UE::Learning::FrameAttribute::Private::Sqrt(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 508–516

```
510 Вызывает check(Out.Num() == In.Num())
511 Объявляет — const int32 ValueNum = Out.Num();
512 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
514   Записывает в Out[ValueIdx] значение FMath::Sqrt(In[ValueIdx])
```

<a id="sym-254004"></a>

## UE::Learning::FrameAttribute::Private::Sin

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 518 · function

```
void UE::Learning::FrameAttribute::Private::Sin(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 518–526

```
520 Вызывает check(Out.Num() == In.Num())
521 Объявляет — const int32 ValueNum = Out.Num();
522 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
524   Записывает в Out[ValueIdx] значение FMath::Sin(In[ValueIdx])
```

<a id="sym-254005"></a>

## UE::Learning::FrameAttribute::Private::Cos

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 528 · function

```
void UE::Learning::FrameAttribute::Private::Cos(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 528–536

```
530 Вызывает check(Out.Num() == In.Num())
531 Объявляет — const int32 ValueNum = Out.Num();
532 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
534   Записывает в Out[ValueIdx] значение FMath::Cos(In[ValueIdx])
```

<a id="sym-254006"></a>

## UE::Learning::FrameAttribute::Private::Atan2

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 538 · function

```
void UE::Learning::FrameAttribute::Private::Atan2(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> InY,const TLearningArrayView<1,const float> InX)
```

AST · строки 538–547

```
540 Вызывает check(Out.Num() == InY.Num())
541 Вызывает check(Out.Num() == InX.Num())
542 Объявляет — const int32 ValueNum = Out.Num();
543 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
545   Записывает в Out[ValueIdx] значение FMath::Atan2(InY[ValueIdx], InX[ValueIdx])
```

<a id="sym-254007"></a>

## UE::Learning::FrameAttribute::Private::NegInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 549 · function

```
void UE::Learning::FrameAttribute::Private::NegInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 549–556

```
551 Объявляет — const int32 ValueNum = InOut.Num();
552 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
554   Записывает в InOut[ValueIdx] значение -InOut[ValueIdx]
```

<a id="sym-254008"></a>

## UE::Learning::FrameAttribute::Private::RepeatFirstRangeEntryInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 558 · function

```
void UE::Learning::FrameAttribute::Private::RepeatFirstRangeEntryInplace(TLearningArrayView<1,float> InOut,const TLearningArrayView<1,const int32> RangeOffsets,const TLearningArrayView<1,const int32> RangeLengths)
```

AST · строки 558–574

```
563 Объявляет — const int32 RangeNum = RangeOffsets.Num();
565 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
567   Объявляет — const int32 RangeOffset = RangeOffsets[RangeIdx];
568   Объявляет — const int32 RangeLength = RangeLengths[RangeIdx];
569   Цикл — for (int32 ValueIdx = RangeOffset; ValueIdx < RangeOffset + RangeLength; ValueIdx++)
571     Записывает в InOut[ValueIdx] значение InOut[RangeOffset]
```

<a id="sym-254009"></a>

## UE::Learning::FrameAttribute::Private::InvInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 576 · function

```
void UE::Learning::FrameAttribute::Private::InvInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 576–583

```
578 Объявляет — const int32 ValueNum = InOut.Num();
579 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
581   Записывает в InOut[ValueIdx] значение 1.0f / InOut[ValueIdx]
```

<a id="sym-254010"></a>

## UE::Learning::FrameAttribute::Private::AbsInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 585 · function

```
void UE::Learning::FrameAttribute::Private::AbsInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 585–592

```
587 Объявляет — const int32 ValueNum = InOut.Num();
588 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
590   Записывает в InOut[ValueIdx] значение FMath::Abs(InOut[ValueIdx])
```

<a id="sym-254011"></a>

## UE::Learning::FrameAttribute::Private::LogInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 594 · function

```
void UE::Learning::FrameAttribute::Private::LogInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 594–601

```
596 Объявляет — const int32 ValueNum = InOut.Num();
597 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
599   Записывает в InOut[ValueIdx] значение FMath::Loge(InOut[ValueIdx])
```

<a id="sym-254012"></a>

## UE::Learning::FrameAttribute::Private::ExpInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 603 · function

```
void UE::Learning::FrameAttribute::Private::ExpInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 603–610

```
605 Объявляет — const int32 ValueNum = InOut.Num();
606 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
608   Записывает в InOut[ValueIdx] значение FMath::Exp(InOut[ValueIdx])
```

<a id="sym-254013"></a>

## UE::Learning::FrameAttribute::Private::SqrtInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 612 · function

```
void UE::Learning::FrameAttribute::Private::SqrtInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 612–625

```
614 Ветка препроцессора — #if UE_LEARNING_ISPC
615   Вызывает ispc::LearningFrameAttributeSqrtInplace( InOut.GetData(), InOut.Num())
618   Ветка препроцессора — #else
619     Объявляет — const int32 ValueNum = InOut.Num();
620     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
622       Записывает в InOut[ValueIdx] значение FMath::Sqrt(InOut[ValueIdx])
```

<a id="sym-254014"></a>

## UE::Learning::FrameAttribute::Private::ApproxAcosInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 627 · function

```
void UE::Learning::FrameAttribute::Private::ApproxAcosInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 627–640

```
629 Ветка препроцессора — #if UE_LEARNING_ISPC
630   Вызывает ispc::LearningFrameAttributeApproxAcosInplace( InOut.GetData(), InOut.Num())
633   Ветка препроцессора — #else
634     Объявляет — const int32 ValueNum = InOut.Num();
635     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
637       Записывает в InOut[ValueIdx] значение ApproxAcos(InOut[ValueIdx])
```

<a id="sym-254015"></a>

## UE::Learning::FrameAttribute::Private::NormalizeInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 642 · function

```
void UE::Learning::FrameAttribute::Private::NormalizeInplace(TLearningArrayView<2,float> InOut,const float Eps=UE_SMALL_NUMBER)
```

AST · строки 642–661

```
644 Объявляет — const int32 ChannelNum = InOut.Num<0>();
645 Объявляет — const int32 FrameNum = InOut.Num<1>();
646 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
648   Объявляет — float LengthSquared = 0.0f;
649   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
651     Обновляет LengthSquared операцией += с InOut[ChannelIdx][FrameIdx] * InOut[ChannelIdx][FrameIdx]
654   Объявляет — const float Length = FMath::Sqrt(LengthSquared);
656   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
658     Записывает в InOut[ChannelIdx][FrameIdx] значение InOut[ChannelIdx][FrameIdx] / FMath::Max(Length, Eps)
```

<a id="sym-254016"></a>

## UE::Learning::FrameAttribute::Private::LengthSquared

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 663 · function

```
void UE::Learning::FrameAttribute::Private::LengthSquared(TLearningArrayView<1,float> InOut,const TLearningArrayView<1,const float> In)
```

AST · строки 663–679

```
665 Вызывает check(InOut.Num() == In.Num())
667 Ветка препроцессора — #if UE_LEARNING_ISPC
668   Вызывает ispc::LearningFrameAttributeLengthSquared( InOut.GetData(), In.GetData(), InOut.Num())
672   Ветка препроцессора — #else
673     Объявляет — const int32 ValueNum = InOut.Num();
674     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
676       Обновляет InOut[ValueIdx] операцией += с In[ValueIdx] * In[ValueIdx]
```

<a id="sym-254017"></a>

## UE::Learning::FrameAttribute::Private::Normalize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 681 · function

```
void UE::Learning::FrameAttribute::Private::Normalize(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In,const float Eps=UE_SMALL_NUMBER)
```

AST · строки 681–703

```
683 Вызывает check(Out.Num<0>() == In.Num<0>())
684 Вызывает check(Out.Num<1>() == In.Num<1>())
686 Объявляет — const int32 ChannelNum = In.Num<0>();
687 Объявляет — const int32 FrameNum = In.Num<1>();
688 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
690   Объявляет — float LengthSquared = 0.0f;
691   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
693     Обновляет LengthSquared операцией += с In[ChannelIdx][FrameIdx] * In[ChannelIdx][FrameIdx]
696   Объявляет — const float Length = FMath::Sqrt(LengthSquared);
698   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
700     Записывает в Out[ChannelIdx][FrameIdx] значение In[ChannelIdx][FrameIdx] / FMath::Max(Length, UE_SMALL_NUMBER)
```

<a id="sym-254018"></a>

## UE::Learning::FrameAttribute::Private::AddConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 705 · function

```
void UE::Learning::FrameAttribute::Private::AddConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 705–713

```
707 Вызывает check(Out.Num() == Lhs.Num())
708 Объявляет — const int32 ValueNum = Out.Num();
709 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
711   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] + Rhs
```

<a id="sym-254019"></a>

## UE::Learning::FrameAttribute::Private::SubConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 715 · function

```
void UE::Learning::FrameAttribute::Private::SubConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 715–723

```
717 Вызывает check(Out.Num() == Lhs.Num())
718 Объявляет — const int32 ValueNum = Out.Num();
719 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
721   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] - Rhs
```

<a id="sym-254020"></a>

## UE::Learning::FrameAttribute::Private::MulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 725 · function

```
void UE::Learning::FrameAttribute::Private::MulConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 725–733

```
727 Вызывает check(Out.Num() == Lhs.Num())
728 Объявляет — const int32 ValueNum = Out.Num();
729 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
731   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] * Rhs
```

<a id="sym-254021"></a>

## UE::Learning::FrameAttribute::Private::DivConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 735 · function

```
void UE::Learning::FrameAttribute::Private::DivConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 735–743

```
737 Вызывает check(Out.Num() == Lhs.Num())
738 Объявляет — const int32 ValueNum = Out.Num();
739 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
741   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] / Rhs
```

<a id="sym-254022"></a>

## UE::Learning::FrameAttribute::Private::MaxConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 745 · function

```
void UE::Learning::FrameAttribute::Private::MaxConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 745–753

```
747 Вызывает check(Out.Num() == Lhs.Num())
748 Объявляет — const int32 ValueNum = Out.Num();
749 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
751   Записывает в Out[ValueIdx] значение FMath::Max(Lhs[ValueIdx], Rhs)
```

<a id="sym-254023"></a>

## UE::Learning::FrameAttribute::Private::MinConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 755 · function

```
void UE::Learning::FrameAttribute::Private::MinConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 755–763

```
757 Вызывает check(Out.Num() == Lhs.Num())
758 Объявляет — const int32 ValueNum = Out.Num();
759 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
761   Записывает в Out[ValueIdx] значение FMath::Min(Lhs[ValueIdx], Rhs)
```

<a id="sym-254024"></a>

## UE::Learning::FrameAttribute::Private::ConstantSub

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 765 · function

```
void UE::Learning::FrameAttribute::Private::ConstantSub(TLearningArrayView<1,float> Out,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 765–773

```
767 Вызывает check(Out.Num() == Rhs.Num())
768 Объявляет — const int32 ValueNum = Out.Num();
769 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
771   Записывает в Out[ValueIdx] значение Lhs - Rhs[ValueIdx]
```

<a id="sym-254025"></a>

## UE::Learning::FrameAttribute::Private::ConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 775 · function

```
void UE::Learning::FrameAttribute::Private::ConstantDiv(TLearningArrayView<1,float> Out,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 775–783

```
777 Вызывает check(Out.Num() == Rhs.Num())
778 Объявляет — const int32 ValueNum = Out.Num();
779 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
781   Записывает в Out[ValueIdx] значение Lhs / Rhs[ValueIdx]
```

<a id="sym-254026"></a>

## UE::Learning::FrameAttribute::Private::ConstantDot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 785 · function

```
void UE::Learning::FrameAttribute::Private::ConstantDot(TLearningArrayView<1,float> InOut,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 785–802

```
787 Вызывает check(InOut.Num() == Rhs.Num())
789 Ветка препроцессора — #if UE_LEARNING_ISPC
790   Вызывает ispc::LearningFrameAttributeConstantDot( InOut.GetData(), Lhs, Rhs.GetData(), InOut.Num())
795   Ветка препроцессора — #else
796     Объявляет — const int32 ValueNum = InOut.Num();
797     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
799       Обновляет InOut[ValueIdx] операцией += с Lhs * Rhs[ValueIdx]
```

<a id="sym-254027"></a>

## UE::Learning::FrameAttribute::Private::ConstantDistSquared

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 804 · function

```
void UE::Learning::FrameAttribute::Private::ConstantDistSquared(TLearningArrayView<1,float> InOut,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 804–821

```
806 Вызывает check(InOut.Num() == Rhs.Num())
808 Ветка препроцессора — #if UE_LEARNING_ISPC
809   Вызывает ispc::LearningFrameAttributeConstantDistSquared( InOut.GetData(), Lhs, Rhs.GetData(), InOut.Num())
814   Ветка препроцессора — #else
815     Объявляет — const int32 ValueNum = InOut.Num();
816     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
818       Обновляет InOut[ValueIdx] операцией += с FMath::Square(Lhs - Rhs[ValueIdx])
```

<a id="sym-254028"></a>

## UE::Learning::FrameAttribute::Private::AddConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 823 · function

```
void UE::Learning::FrameAttribute::Private::AddConstantInplace(TLearningArrayView<1,float> InOut,const float Value)
```

AST · строки 823–837

```
825 Ветка препроцессора — #if UE_LEARNING_ISPC
826   Вызывает ispc::LearningFrameAttributeAddConstantInplace( InOut.GetData(), Value, InOut.Num())
830   Ветка препроцессора — #else
831     Объявляет — const int32 ValueNum = InOut.Num();
832     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
834       Обновляет InOut[ValueIdx] операцией += с Value
```

<a id="sym-254029"></a>

## UE::Learning::FrameAttribute::Private::SubConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 839 · function

```
void UE::Learning::FrameAttribute::Private::SubConstantInplace(TLearningArrayView<1,float> InOut,const float Value)
```

AST · строки 839–853

```
841 Ветка препроцессора — #if UE_LEARNING_ISPC
842   Вызывает ispc::LearningFrameAttributeSubConstantInplace( InOut.GetData(), Value, InOut.Num())
846   Ветка препроцессора — #else
847     Объявляет — const int32 ValueNum = InOut.Num();
848     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
850       Обновляет InOut[ValueIdx] операцией -= с Value
```

<a id="sym-254030"></a>

## UE::Learning::FrameAttribute::Private::MulConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 855 · function

```
void UE::Learning::FrameAttribute::Private::MulConstantInplace(TLearningArrayView<1,float> InOut,const float Value)
```

AST · строки 855–869

```
857 Ветка препроцессора — #if UE_LEARNING_ISPC
858   Вызывает ispc::LearningFrameAttributeMulConstantInplace( InOut.GetData(), Value, InOut.Num())
862   Ветка препроцессора — #else
863     Объявляет — const int32 ValueNum = InOut.Num();
864     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
866       Обновляет InOut[ValueIdx] операцией *= с Value
```

<a id="sym-254031"></a>

## UE::Learning::FrameAttribute::Private::DivConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 871 · function

```
void UE::Learning::FrameAttribute::Private::DivConstantInplace(TLearningArrayView<1,float> InOut,const float Value)
```

AST · строки 871–885

```
873 Ветка препроцессора — #if UE_LEARNING_ISPC
874   Вызывает ispc::LearningFrameAttributeDivConstantInplace( InOut.GetData(), Value, InOut.Num())
878   Ветка препроцессора — #else
879     Объявляет — const int32 ValueNum = InOut.Num();
880     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
882       Обновляет InOut[ValueIdx] операцией /= с Value
```

<a id="sym-254032"></a>

## UE::Learning::FrameAttribute::Private::LogicalAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 887 · function

```
void UE::Learning::FrameAttribute::Private::LogicalAnd(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 887–896

```
889 Вызывает check(Out.Num() == Lhs.Num())
890 Вызывает check(Out.Num() == Rhs.Num())
891 Объявляет — const int32 ValueNum = Out.Num();
892 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
894   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] && Rhs[ValueIdx]
```

<a id="sym-254033"></a>

## UE::Learning::FrameAttribute::Private::LogicalOr

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 898 · function

```
void UE::Learning::FrameAttribute::Private::LogicalOr(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 898–907

```
900 Вызывает check(Out.Num() == Lhs.Num())
901 Вызывает check(Out.Num() == Rhs.Num())
902 Объявляет — const int32 ValueNum = Out.Num();
903 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
905   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] || Rhs[ValueIdx]
```

<a id="sym-254034"></a>

## UE::Learning::FrameAttribute::Private::LogicalNot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 909 · function

```
void UE::Learning::FrameAttribute::Private::LogicalNot(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 909–917

```
911 Вызывает check(Out.Num() == In.Num())
912 Объявляет — const int32 ValueNum = Out.Num();
913 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
915   Записывает в Out[ValueIdx] значение !In[ValueIdx]
```

<a id="sym-254035"></a>

## UE::Learning::FrameAttribute::Private::Gt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 919 · function

```
void UE::Learning::FrameAttribute::Private::Gt(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 919–928

```
921 Вызывает check(Out.Num() == Lhs.Num())
922 Вызывает check(Out.Num() == Rhs.Num())
923 Объявляет — const int32 ValueNum = Out.Num();
924 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
926   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] > Rhs[ValueIdx]
```

<a id="sym-254036"></a>

## UE::Learning::FrameAttribute::Private::Ge

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 930 · function

```
void UE::Learning::FrameAttribute::Private::Ge(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 930–939

```
932 Вызывает check(Out.Num() == Lhs.Num())
933 Вызывает check(Out.Num() == Rhs.Num())
934 Объявляет — const int32 ValueNum = Out.Num();
935 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
937   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] >= Rhs[ValueIdx]
```

<a id="sym-254037"></a>

## UE::Learning::FrameAttribute::Private::Lt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 941 · function

```
void UE::Learning::FrameAttribute::Private::Lt(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 941–950

```
943 Вызывает check(Out.Num() == Lhs.Num())
944 Вызывает check(Out.Num() == Rhs.Num())
945 Объявляет — const int32 ValueNum = Out.Num();
946 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
948   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] < Rhs[ValueIdx]
```

<a id="sym-254038"></a>

## UE::Learning::FrameAttribute::Private::Le

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 952 · function

```
void UE::Learning::FrameAttribute::Private::Le(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 952–961

```
954 Вызывает check(Out.Num() == Lhs.Num())
955 Вызывает check(Out.Num() == Rhs.Num())
956 Объявляет — const int32 ValueNum = Out.Num();
957 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
959   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] <= Rhs[ValueIdx]
```

<a id="sym-254039"></a>

## UE::Learning::FrameAttribute::Private::Eq

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 963 · function

```
void UE::Learning::FrameAttribute::Private::Eq(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 963–972

```
965 Вызывает check(Out.Num() == Lhs.Num())
966 Вызывает check(Out.Num() == Rhs.Num())
967 Объявляет — const int32 ValueNum = Out.Num();
968 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
970   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] == Rhs[ValueIdx]
```

<a id="sym-254040"></a>

## UE::Learning::FrameAttribute::Private::Neq

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 974 · function

```
void UE::Learning::FrameAttribute::Private::Neq(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 974–983

```
976 Вызывает check(Out.Num() == Lhs.Num())
977 Вызывает check(Out.Num() == Rhs.Num())
978 Объявляет — const int32 ValueNum = Out.Num();
979 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
981   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] != Rhs[ValueIdx]
```

<a id="sym-254041"></a>

## UE::Learning::FrameAttribute::Private::GtConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 985 · function

```
void UE::Learning::FrameAttribute::Private::GtConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 985–993

```
987 Вызывает check(Out.Num() == Lhs.Num())
988 Объявляет — const int32 ValueNum = Out.Num();
989 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
991   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] > Rhs
```

<a id="sym-254042"></a>

## UE::Learning::FrameAttribute::Private::GeConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 995 · function

```
void UE::Learning::FrameAttribute::Private::GeConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 995–1003

```
997 Вызывает check(Out.Num() == Lhs.Num())
998 Объявляет — const int32 ValueNum = Out.Num();
999 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1001   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] >= Rhs
```

<a id="sym-254043"></a>

## UE::Learning::FrameAttribute::Private::LtConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1005 · function

```
void UE::Learning::FrameAttribute::Private::LtConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 1005–1013

```
1007 Вызывает check(Out.Num() == Lhs.Num())
1008 Объявляет — const int32 ValueNum = Out.Num();
1009 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1011   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] < Rhs
```

<a id="sym-254044"></a>

## UE::Learning::FrameAttribute::Private::LeConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1015 · function

```
void UE::Learning::FrameAttribute::Private::LeConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 1015–1023

```
1017 Вызывает check(Out.Num() == Lhs.Num())
1018 Объявляет — const int32 ValueNum = Out.Num();
1019 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1021   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] <= Rhs
```

<a id="sym-254045"></a>

## UE::Learning::FrameAttribute::Private::EqConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1025 · function

```
void UE::Learning::FrameAttribute::Private::EqConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 1025–1033

```
1027 Вызывает check(Out.Num() == Lhs.Num())
1028 Объявляет — const int32 ValueNum = Out.Num();
1029 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1031   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] == Rhs
```

<a id="sym-254046"></a>

## UE::Learning::FrameAttribute::Private::NeqConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1035 · function

```
void UE::Learning::FrameAttribute::Private::NeqConstant(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const float Rhs)
```

AST · строки 1035–1043

```
1037 Вызывает check(Out.Num() == Lhs.Num())
1038 Объявляет — const int32 ValueNum = Out.Num();
1039 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1041   Записывает в Out[ValueIdx] значение Lhs[ValueIdx] != Rhs
```

<a id="sym-254047"></a>

## UE::Learning::FrameAttribute::Private::ConstantGt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1045 · function

```
void UE::Learning::FrameAttribute::Private::ConstantGt(TLearningArrayView<1,float> Out,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 1045–1053

```
1047 Вызывает check(Out.Num() == Rhs.Num())
1048 Объявляет — const int32 ValueNum = Out.Num();
1049 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1051   Записывает в Out[ValueIdx] значение Lhs > Rhs[ValueIdx]
```

<a id="sym-254048"></a>

## UE::Learning::FrameAttribute::Private::ConstantGe

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1055 · function

```
void UE::Learning::FrameAttribute::Private::ConstantGe(TLearningArrayView<1,float> Out,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 1055–1063

```
1057 Вызывает check(Out.Num() == Rhs.Num())
1058 Объявляет — const int32 ValueNum = Out.Num();
1059 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1061   Записывает в Out[ValueIdx] значение Lhs >= Rhs[ValueIdx]
```

<a id="sym-254049"></a>

## UE::Learning::FrameAttribute::Private::ConstantLt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1065 · function

```
void UE::Learning::FrameAttribute::Private::ConstantLt(TLearningArrayView<1,float> Out,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 1065–1073

```
1067 Вызывает check(Out.Num() == Rhs.Num())
1068 Объявляет — const int32 ValueNum = Out.Num();
1069 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1071   Записывает в Out[ValueIdx] значение Lhs < Rhs[ValueIdx]
```

<a id="sym-254050"></a>

## UE::Learning::FrameAttribute::Private::ConstantLe

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1075 · function

```
void UE::Learning::FrameAttribute::Private::ConstantLe(TLearningArrayView<1,float> Out,const float Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 1075–1083

```
1077 Вызывает check(Out.Num() == Rhs.Num())
1078 Объявляет — const int32 ValueNum = Out.Num();
1079 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1081   Записывает в Out[ValueIdx] значение Lhs <= Rhs[ValueIdx]
```

<a id="sym-254051"></a>

## UE::Learning::FrameAttribute::Private::FilterWithKernel

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1085 · function

```
void UE::Learning::FrameAttribute::Private::FilterWithKernel(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In,const TLearningArrayView<1,const float> Kernel)
```

AST · строки 1085–1116

```
1087 Вызывает check(Kernel.Num() % 2 == 1)
1089 Ветка препроцессора — #if UE_LEARNING_ISPC
1091   Вызывает ispc::LearningFilterWithKernel(Out.GetData(), In.GetData(), Kernel.GetData(), In.Num(), Kernel.Num())
1093   Ветка препроцессора — #else
1094     Объявляет — const int32 KernelNum = Kernel.Num();
1095     Объявляет — const int32 KernelHalfWidth = FMath::DivideAndRoundDown(KernelNum, 2);
1097     Объявляет — const int32 ValueNum = Out.Num();
1098     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1100       Объявляет — float Total = 0.0f;
1101       Записывает в Out[ValueIdx] значение 0.0f
1103       Цикл — for (int32 Offset = -KernelHalfWidth; Offset <= +KernelHalfWidth; Offset++)
1105         Если (ValueIdx + Offset >= 0 && ValueIdx + Offset < ValueNum)
1107           Объявляет — const float Weight = Kernel[Offset + KernelHalfWidth];
1108           Обновляет Out[ValueIdx] операцией += с Weight * In[ValueIdx + Offset]
1109           Обновляет Total операцией += с Weight
1113       Записывает в Out[ValueIdx] значение Out[ValueIdx] / Total
```

<a id="sym-254052"></a>

## UE::Learning::FrameAttribute::Private::GaussianKernel

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1118 · function

```
void UE::Learning::FrameAttribute::Private::GaussianKernel(TLearningArrayView<1,float> Kernel,const float StdInFrames)
```

AST · строки 1118–1128

```
1120 Вызывает check(Kernel.Num() % 2 == 1)
1122 Объявляет — const int32 KernelSize = Kernel.Num();
1124 Цикл — for (int32 KernelIdx = 0; KernelIdx < KernelSize; KernelIdx++)
1126   Записывает в Kernel[KernelIdx] значение FMath::Exp(-FMath::Square(((float)KernelIdx + 0.5f - ((float)KernelSize / 2.0f)) / FMath::Max(StdInFrames, UE_SMALL_NUMBER)))
```

<a id="sym-254053"></a>

## UE::Learning::FrameAttribute::Private::FilterMajorityVote

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1130 · function

```
void UE::Learning::FrameAttribute::Private::FilterMajorityVote(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In,const int32 FilterWidthInFrames)
```

AST · строки 1130–1158

```
1132 Вызывает check(Out.Num() == In.Num())
1133 Вызывает check(FilterWidthInFrames >= 0)
1135 Объявляет — const int32 FilerHalfWidth = FMath::DivideAndRoundDown(FilterWidthInFrames, 2);
1137 Ветка препроцессора — #if UE_LEARNING_ISPC
1139   Вызывает ispc::LearningFilterMajorityVote(Out.GetData(), In.GetData(), In.Num(), FilerHalfWidth)
1141   Ветка препроцессора — #else
1142     Объявляет — const int32 ValueNum = Out.Num();
1143     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1145       Объявляет — int32 Total = 0;
1147       Цикл — for (int32 Offset = -FilerHalfWidth; Offset <= +FilerHalfWidth; Offset++)
1149         Если (ValueIdx + Offset >= 0 && ValueIdx + Offset < ValueNum)
1151           Обновляет Total операцией += с In[ValueIdx + Offset] ? 1 : -1
1155       Записывает в Out[ValueIdx] значение Total > 0
```

<a id="sym-254054"></a>

## UE::Learning::FrameAttribute::Private::SavGolKernel

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1160 · function

```
void UE::Learning::FrameAttribute::Private::SavGolKernel(TLearningArrayView<1,float> Kernel,const int32 PolynomialDegree,bool bGaussianWindowed)
```

AST · строки 1160–1208

```
1162 Вызывает check(Kernel.Num() % 2 == 1)
1164 Объявляет — const int32 KernelSize = Kernel.Num();
1165 Объявляет — const int32 Order = PolynomialDegree + 1;
1167 Объявляет — TLearningArray<2, float> Lhs;
1168 Вызывает Lhs.SetNumUninitialized({ KernelSize, Order })
1169 Цикл — for (int32 KernelIdx = 0; KernelIdx < KernelSize; KernelIdx++)
1171   Цикл — for (int32 OrderIdx = 0; OrderIdx < Order; OrderIdx++)
1173     Записывает в Lhs[KernelIdx][OrderIdx] значение FMath::Pow((float)KernelIdx, (float)OrderIdx)
1177 Если (bGaussianWindowed)
1179   Цикл — for (int32 KernelIdx = 0; KernelIdx < KernelSize; KernelIdx++)
1181     Объявляет — const float Weight = FMath::Exp(-FMath::Square(((float)KernelIdx + 0.5f - ((float)KernelSize / 2.0f)) / (1.5f * KernelSize)));
1183     Цикл — for (int32 OrderIdx = 0; OrderIdx < Order; OrderIdx++)
1185       Обновляет Lhs[KernelIdx][OrderIdx] операцией *= с Weight
1190 Объявляет — TLearningArray<2, float> Rhs;
1191 Вызывает Rhs.SetNumZeroed({ KernelSize, 1 })
1192 Записывает в Rhs[KernelSize / 2][0] значение 1.0f
1194 Объявляет — TLearningArray<2, float> Coeff;
1195 Вызывает Coeff.SetNumZeroed({ Order, 1 })
1197 Записывает в OutEigenMatrix(Coeff).noalias() значение InEigenMatrix(Lhs).bdcSvd(Eigen::ComputeThinU | Eigen::ComputeThinV).solve(InEigenMatrix(Rhs))
1199 Вызывает Array::Zero(Kernel)
1201 Цикл — for (int32 KernelIdx = 0; KernelIdx < KernelSize; KernelIdx++)
1203   Цикл — for (int32 OrderIdx = 0; OrderIdx < Order; OrderIdx++)
1205     Обновляет Kernel[KernelIdx] операцией += с Coeff[OrderIdx][0] * FMath::Pow((float)KernelIdx, (float)OrderIdx)
```

<a id="sym-254055"></a>

## UE::Learning::FrameAttribute::Private::Mean

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1210 · function

```
void UE::Learning::FrameAttribute::Private::Mean(float & OutMean,const TLearningArrayView<1,const float> In)
```

AST · строки 1210–1219

```
1212 Объявляет — const int32 Num = In.Num();
1214 Записывает в OutMean значение 0.0f
1215 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1217   Обновляет OutMean операцией += с (In[Idx] - OutMean) / (Idx + 1)
```

<a id="sym-254056"></a>

## UE::Learning::FrameAttribute::Private::MeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1221 · function

```
void UE::Learning::FrameAttribute::Private::MeanStd(float & OutMean,float & OutStd,const TLearningArrayView<1,const float> In)
```

AST · строки 1221–1233

```
1223 Объявляет — const int32 Num = In.Num();
1225 Записывает в OutMean значение 0.0f
1226 Записывает в OutStd значение 0.0f
1227 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1229   Обновляет OutStd операцией += с (((float)Idx / Num) / (Idx + 1)) * FMath::Square(In[Idx] - OutMean)
1230   Обновляет OutMean операцией += с (In[Idx] - OutMean) / (Idx + 1)
1232 Записывает в OutStd значение FMath::Sqrt(OutStd)
```

<a id="sym-254057"></a>

## UE::Learning::FrameAttribute::Private::AngularMean

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1235 · function

```
void UE::Learning::FrameAttribute::Private::AngularMean(float & OutMean,const TLearningArrayView<1,const float> In)
```

AST · строки 1235–1249

```
1237 Объявляет — const int32 Num = In.Num();
1239 Объявляет — float MeanSin = 0.0f;
1240 Объявляет — float MeanCos = 0.0f;
1242 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1244   Обновляет MeanSin операцией += с (FMath::Sin(In[Idx]) - MeanSin) / (Idx + 1)
1245   Обновляет MeanCos операцией += с (FMath::Cos(In[Idx]) - MeanCos) / (Idx + 1)
1248 Записывает в OutMean значение FMath::Atan2(MeanSin, MeanCos)
```

<a id="sym-254058"></a>

## UE::Learning::FrameAttribute::Private::AngularMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1251 · function

```
void UE::Learning::FrameAttribute::Private::AngularMeanStd(float & OutMean,float & OutStd,const TLearningArrayView<1,const float> In)
```

AST · строки 1251–1263

```
1253 Вызывает AngularMean(OutMean, In)
1255 Объявляет — const int32 Num = In.Num();
1257 Записывает в OutStd значение 0.0f
1258 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1260   Обновляет OutStd операцией += с FMath::Square(FMath::FindDeltaAngleRadians(OutMean, In[Idx])) / Num
1262 Записывает в OutStd значение FMath::Sqrt(OutStd)
```

<a id="sym-254059"></a>

## UE::Learning::FrameAttribute::Private::LogMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1265 · function

```
void UE::Learning::FrameAttribute::Private::LogMeanStd(float & OutMean,float & OutLogStd,const TLearningArrayView<1,const float> In)
```

AST · строки 1265–1279

```
1267 Объявляет — const int32 Num = In.Num();
1269 Записывает в OutMean значение 0.0f
1270 Записывает в OutLogStd значение 0.0f
1271 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1273   Объявляет — const float Value = FMath::Loge(FMath::Max(In[Idx], UE_SMALL_NUMBER));
1274   Обновляет OutLogStd операцией += с (((float)Idx / Num) / (Idx + 1)) * FMath::Square(Value - OutMean)
1275   Обновляет OutMean операцией += с (Value - OutMean) / (Idx + 1)
1277 Записывает в OutMean значение FMath::Exp(OutMean)
1278 Записывает в OutLogStd значение FMath::Sqrt(OutLogStd)
```

<a id="sym-254060"></a>

## UE::Learning::FrameAttribute::Private::MinMax

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1281 · function

```
void UE::Learning::FrameAttribute::Private::MinMax(float & OutMin,float & OutMax,const TLearningArrayView<1,const float> In)
```

AST · строки 1281–1292

```
1283 Объявляет — const int32 Num = In.Num();
1285 Записывает в OutMin значение +UE_MAX_FLT
1286 Записывает в OutMax значение -UE_MAX_FLT
1287 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1289   Записывает в OutMin значение FMath::Min(OutMin, In[Idx])
1290   Записывает в OutMax значение FMath::Max(OutMax, In[Idx])
```

<a id="sym-254061"></a>

## UE::Learning::FrameAttribute::Private::LocationDistanceTraveled

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1294 · function

```
void UE::Learning::FrameAttribute::Private::LocationDistanceTraveled(float & OutDistance,const TLearningArrayView<1,const float> InX,const TLearningArrayView<1,const float> InY,const TLearningArrayView<1,const float> InZ)
```

AST · строки 1294–1313

```
1300 Вызывает check(InX.Num() == InY.Num())
1301 Вызывает check(InX.Num() == InZ.Num())
1303 Объявляет — const int32 Num = InX.Num();
1305 Записывает в OutDistance значение 0.0f
1306 Цикл — for (int32 Idx = 0; Idx < Num - 1; Idx++)
1308   Обновляет OutDistance операцией += с FMath::Sqrt( FMath::Square(InX[Idx + 1] - InX[Idx + 0]) + FMath::Square(InY[Idx + 1] - InY[Idx + 0]) + FMath::Square(InZ[Idx + 1] - InZ[Idx + 0]))
```

<a id="sym-254062"></a>

## UE::Learning::FrameAttribute::Private::QuatAngleTraveled

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1315 · function

```
void UE::Learning::FrameAttribute::Private::QuatAngleTraveled(float & OutAngle,const TLearningArrayView<1,const float> InX,const TLearningArrayView<1,const float> InY,const TLearningArrayView<1,const float> InZ,const TLearningArrayView<1,const float> InW)
```

AST · строки 1315–1341

```
1322 Вызывает check(InX.Num() == InY.Num())
1323 Вызывает check(InX.Num() == InZ.Num())
1324 Вызывает check(InX.Num() == InW.Num())
1326 Объявляет — const int32 Num = InX.Num();
1328 Записывает в OutAngle значение 0.0f
1329 Цикл — for (int32 Idx = 0; Idx < Num - 1; Idx++)
1331   Обновляет OutAngle операцией += с FQuat4f( InX[Idx + 1], InY[Idx + 1], InZ[Idx + 1], InW[Idx + 1]).AngularDistance(FQuat4f( InX[Idx + 0], InY[Idx + 0], InZ[Idx + 0], InW[Idx + 0]))
```

<a id="sym-254063"></a>

## UE::Learning::FrameAttribute::Private::QuatInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1343 · function

```
void UE::Learning::FrameAttribute::Private::QuatInv(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 1343–1359

```
1345 Вызывает check(Out.Num<0>() == 4)
1346 Вызывает check(In.Num<0>() == 4)
1347 Вызывает check(Out.Num<1>() == In.Num<1>())
1349 Объявляет — const int32 ValueNum = Out.Num<1>();
1350 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1352   Объявляет — const FQuat4f InValue = FQuat4f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx], In[3][ValueIdx]);
1353   Объявляет — const FQuat4f OutValue = InValue.Inverse();
1354   Записывает в Out[0][ValueIdx] значение OutValue.X
1355   Записывает в Out[1][ValueIdx] значение OutValue.Y
1356   Записывает в Out[2][ValueIdx] значение OutValue.Z
1357   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254064"></a>

## UE::Learning::FrameAttribute::Private::QuatAbs

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1361 · function

```
void UE::Learning::FrameAttribute::Private::QuatAbs(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 1361–1377

```
1363 Вызывает check(Out.Num<0>() == 4)
1364 Вызывает check(In.Num<0>() == 4)
1365 Вызывает check(Out.Num<1>() == In.Num<1>())
1367 Объявляет — const int32 ValueNum = Out.Num<1>();
1368 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1370   Объявляет — const FQuat4f InValue = FQuat4f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx], In[3][ValueIdx]);
1371   Объявляет — const FQuat4f OutValue = InValue.GetShortestArcWith(FQuat4f::Identity);
1372   Записывает в Out[0][ValueIdx] значение OutValue.X
1373   Записывает в Out[1][ValueIdx] значение OutValue.Y
1374   Записывает в Out[2][ValueIdx] значение OutValue.Z
1375   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254065"></a>

## UE::Learning::FrameAttribute::Private::QuatToRotationVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1379 · function

```
void UE::Learning::FrameAttribute::Private::QuatToRotationVector(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 1379–1394

```
1381 Вызывает check(Out.Num<0>() == 3)
1382 Вызывает check(In.Num<0>() == 4)
1383 Вызывает check(Out.Num<1>() == In.Num<1>())
1385 Объявляет — const int32 ValueNum = Out.Num<1>();
1386 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1388   Объявляет — const FQuat4f InValue = FQuat4f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx], In[3][ValueIdx]);
1389   Объявляет — const FVector3f OutValue = InValue.ToRotationVector();
1390   Записывает в Out[0][ValueIdx] значение OutValue.X
1391   Записывает в Out[1][ValueIdx] значение OutValue.Y
1392   Записывает в Out[2][ValueIdx] значение OutValue.Z
```

<a id="sym-254066"></a>

## UE::Learning::FrameAttribute::Private::QuatFromRotationVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1396 · function

```
void UE::Learning::FrameAttribute::Private::QuatFromRotationVector(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 1396–1412

```
1398 Вызывает check(Out.Num<0>() == 4)
1399 Вызывает check(In.Num<0>() == 3)
1400 Вызывает check(Out.Num<1>() == In.Num<1>())
1402 Объявляет — const int32 ValueNum = Out.Num<1>();
1403 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1405   Объявляет — const FVector3f InValue = FVector3f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx]);
1406   Объявляет — const FQuat4f OutValue = FQuat4f::MakeFromRotationVector(InValue);
1407   Записывает в Out[0][ValueIdx] значение OutValue.X
1408   Записывает в Out[1][ValueIdx] значение OutValue.Y
1409   Записывает в Out[2][ValueIdx] значение OutValue.Z
1410   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254067"></a>

## UE::Learning::FrameAttribute::Private::QuatFromBasisDirections

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1415 · function

```
void UE::Learning::FrameAttribute::Private::QuatFromBasisDirections(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,TLearningArrayView<1,float> OutW,const TLearningArrayView<1,const float> InForwardX,const TLearningArrayView<1,const float> InForwardY,const TLearningArrayView<1,const float> InForwardZ,const TLearningArrayView<1,const float> InRightX,const TLearningArrayView<1,const float> InRightY,const TLearningArrayView<1,const float> InRightZ,const TLearningArrayView<1,const float> InUpX,const TLearningArrayView<1,const float> InUpY,const TLearningArrayView<1,const float> InUpZ,const int32 Iterations=30,const float Eps=UE_SMALL_NUMBER)
```

AST · строки 1415–1460

```
1432 Объявляет — const int32 ValueNum = OutX.Num();
1434 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1436   Объявляет — const FVector3f C0 = FVector3f(InForwardX[ValueIdx], InForwardY[ValueIdx], InForwardZ[ValueIdx]);
1437   Объявляет — const FVector3f C1 = FVector3f(InRightX[ValueIdx], InRightY[ValueIdx], InRightZ[ValueIdx]);
1438   Объявляет — const FVector3f C2 = FVector3f(InUpX[ValueIdx], InUpY[ValueIdx], InUpZ[ValueIdx]);
1439   Объявляет — const float MLen = C0.Length() + C1.Length() + C2.Length() + Eps;
1441   Объявляет — FQuat4f Q = FQuat4f::Identity;
1443   Цикл — for (int32 Iteration = 0; Iteration < Iterations; Iteration++)
1445     Объявляет — const FVector3f R0 = Q.RotateVector(FVector3f::ForwardVector);
1446     Объявляет — const FVector3f R1 = Q.RotateVector(FVector3f::RightVector);
1447     Объявляет — const FVector3f R2 = Q.RotateVector(FVector3f::UpVector);
1449     Объявляет — const float W = MLen + R0.Dot(C0) + R1.Dot(C1) + R2.Dot(C2);
1450     Объявляет — const FVector3f V = R0.Cross(C0) + R1.Cross(C1) + R2.Cross(C2);
1452     Записывает в Q значение FQuat4f(V.X, V.Y, V.Z, W).GetNormalized() * Q
1455   Записывает в OutX[ValueIdx] значение Q.X
1456   Записывает в OutY[ValueIdx] значение Q.Y
1457   Записывает в OutZ[ValueIdx] значение Q.Z
1458   Записывает в OutW[ValueIdx] значение Q.W
```

<a id="sym-254068"></a>

## UE::Learning::FrameAttribute::Private::QuatFromPitchYawRoll

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1462 · function

```
void UE::Learning::FrameAttribute::Private::QuatFromPitchYawRoll(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,TLearningArrayView<1,float> OutW,const TLearningArrayView<1,const float> InPitch,const TLearningArrayView<1,const float> InYaw,const TLearningArrayView<1,const float> InRoll)
```

AST · строки 1462–1485

```
1471 Объявляет — const int32 ValueNum = OutX.Num();
1473 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1475   Объявляет — const FQuat4f OutValue = FRotator3f( FMath::RadiansToDegrees(InPitch[ValueIdx]), FMath::RadiansToDegrees(InYaw[ValueIdx]), FMath::RadiansToDegrees(InRoll[ValueIdx])).Quaternion();
1480   Записывает в OutX[ValueIdx] значение OutValue.X
1481   Записывает в OutY[ValueIdx] значение OutValue.Y
1482   Записывает в OutZ[ValueIdx] значение OutValue.Z
1483   Записывает в OutW[ValueIdx] значение OutValue.W
```

<a id="sym-254069"></a>

## UE::Learning::FrameAttribute::Private::QuatMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1487 · function

```
void UE::Learning::FrameAttribute::Private::QuatMul(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,TLearningArrayView<1,float> OutW,const TLearningArrayView<1,const float> LhsX,const TLearningArrayView<1,const float> LhsY,const TLearningArrayView<1,const float> LhsZ,const TLearningArrayView<1,const float> LhsW,const TLearningArrayView<1,const float> RhsX,const TLearningArrayView<1,const float> RhsY,const TLearningArrayView<1,const float> RhsZ,const TLearningArrayView<1,const float> RhsW)
```

AST · строки 1487–1512

```
1501 Объявляет — const int32 ValueNum = OutX.Num();
1502 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1504   Объявляет — const FQuat4f Lhs = FQuat4f(LhsX[ValueIdx], LhsY[ValueIdx], LhsZ[ValueIdx], LhsW[ValueIdx]);
1505   Объявляет — const FQuat4f Rhs = FQuat4f(RhsX[ValueIdx], RhsY[ValueIdx], RhsZ[ValueIdx], RhsW[ValueIdx]);
1506   Объявляет — const FQuat4f Out = Lhs * Rhs;
1507   Записывает в OutX[ValueIdx] значение Out.X
1508   Записывает в OutY[ValueIdx] значение Out.Y
1509   Записывает в OutZ[ValueIdx] значение Out.Z
1510   Записывает в OutW[ValueIdx] значение Out.W
```

<a id="sym-254070"></a>

## UE::Learning::FrameAttribute::Private::QuatMulInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1514 · function

```
void UE::Learning::FrameAttribute::Private::QuatMulInv(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,TLearningArrayView<1,float> OutW,const TLearningArrayView<1,const float> LhsX,const TLearningArrayView<1,const float> LhsY,const TLearningArrayView<1,const float> LhsZ,const TLearningArrayView<1,const float> LhsW,const TLearningArrayView<1,const float> RhsX,const TLearningArrayView<1,const float> RhsY,const TLearningArrayView<1,const float> RhsZ,const TLearningArrayView<1,const float> RhsW)
```

AST · строки 1514–1539

```
1528 Объявляет — const int32 ValueNum = OutX.Num();
1529 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1531   Объявляет — const FQuat4f Lhs = FQuat4f(LhsX[ValueIdx], LhsY[ValueIdx], LhsZ[ValueIdx], LhsW[ValueIdx]);
1532   Объявляет — const FQuat4f Rhs = FQuat4f(RhsX[ValueIdx], RhsY[ValueIdx], RhsZ[ValueIdx], RhsW[ValueIdx]);
1533   Объявляет — const FQuat4f Out = Lhs * Rhs.Inverse();
1534   Записывает в OutX[ValueIdx] значение Out.X
1535   Записывает в OutY[ValueIdx] значение Out.Y
1536   Записывает в OutZ[ValueIdx] значение Out.Z
1537   Записывает в OutW[ValueIdx] значение Out.W
```

<a id="sym-254071"></a>

## UE::Learning::FrameAttribute::Private::QuatInvMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1541 · function

```
void UE::Learning::FrameAttribute::Private::QuatInvMul(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,TLearningArrayView<1,float> OutW,const TLearningArrayView<1,const float> LhsX,const TLearningArrayView<1,const float> LhsY,const TLearningArrayView<1,const float> LhsZ,const TLearningArrayView<1,const float> LhsW,const TLearningArrayView<1,const float> RhsX,const TLearningArrayView<1,const float> RhsY,const TLearningArrayView<1,const float> RhsZ,const TLearningArrayView<1,const float> RhsW)
```

AST · строки 1541–1566

```
1555 Объявляет — const int32 ValueNum = OutX.Num();
1556 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1558   Объявляет — const FQuat4f Lhs = FQuat4f(LhsX[ValueIdx], LhsY[ValueIdx], LhsZ[ValueIdx], LhsW[ValueIdx]);
1559   Объявляет — const FQuat4f Rhs = FQuat4f(RhsX[ValueIdx], RhsY[ValueIdx], RhsZ[ValueIdx], RhsW[ValueIdx]);
1560   Объявляет — const FQuat4f Out = Lhs.Inverse() * Rhs;
1561   Записывает в OutX[ValueIdx] значение Out.X
1562   Записывает в OutY[ValueIdx] значение Out.Y
1563   Записывает в OutZ[ValueIdx] значение Out.Z
1564   Записывает в OutW[ValueIdx] значение Out.W
```

<a id="sym-254072"></a>

## UE::Learning::FrameAttribute::Private::QuatRotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1568 · function

```
void UE::Learning::FrameAttribute::Private::QuatRotate(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,const TLearningArrayView<1,const float> LhsX,const TLearningArrayView<1,const float> LhsY,const TLearningArrayView<1,const float> LhsZ,const TLearningArrayView<1,const float> LhsW,const TLearningArrayView<1,const float> RhsX,const TLearningArrayView<1,const float> RhsY,const TLearningArrayView<1,const float> RhsZ)
```

AST · строки 1568–1590

```
1580 Объявляет — const int32 ValueNum = OutX.Num();
1581 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1583   Объявляет — const FQuat4f Lhs = FQuat4f(LhsX[ValueIdx], LhsY[ValueIdx], LhsZ[ValueIdx], LhsW[ValueIdx]);
1584   Объявляет — const FVector3f Rhs = FVector3f(RhsX[ValueIdx], RhsY[ValueIdx], RhsZ[ValueIdx]);
1585   Объявляет — const FVector3f Out = Lhs.RotateVector(Rhs);
1586   Записывает в OutX[ValueIdx] значение Out.X
1587   Записывает в OutY[ValueIdx] значение Out.Y
1588   Записывает в OutZ[ValueIdx] значение Out.Z
```

<a id="sym-254073"></a>

## UE::Learning::FrameAttribute::Private::QuatUnrotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1592 · function

```
void UE::Learning::FrameAttribute::Private::QuatUnrotate(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,const TLearningArrayView<1,const float> LhsX,const TLearningArrayView<1,const float> LhsY,const TLearningArrayView<1,const float> LhsZ,const TLearningArrayView<1,const float> LhsW,const TLearningArrayView<1,const float> RhsX,const TLearningArrayView<1,const float> RhsY,const TLearningArrayView<1,const float> RhsZ)
```

AST · строки 1592–1614

```
1604 Объявляет — const int32 ValueNum = OutX.Num();
1605 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1607   Объявляет — const FQuat4f Lhs = FQuat4f(LhsX[ValueIdx], LhsY[ValueIdx], LhsZ[ValueIdx], LhsW[ValueIdx]);
1608   Объявляет — const FVector3f Rhs = FVector3f(RhsX[ValueIdx], RhsY[ValueIdx], RhsZ[ValueIdx]);
1609   Объявляет — const FVector3f Out = Lhs.UnrotateVector(Rhs);
1610   Записывает в OutX[ValueIdx] значение Out.X
1611   Записывает в OutY[ValueIdx] значение Out.Y
1612   Записывает в OutZ[ValueIdx] значение Out.Z
```

<a id="sym-254074"></a>

## UE::Learning::FrameAttribute::Private::QuatBetween

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1616 · function

```
void UE::Learning::FrameAttribute::Private::QuatBetween(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,TLearningArrayView<1,float> OutW,const TLearningArrayView<1,const float> LhsX,const TLearningArrayView<1,const float> LhsY,const TLearningArrayView<1,const float> LhsZ,const TLearningArrayView<1,const float> RhsX,const TLearningArrayView<1,const float> RhsY,const TLearningArrayView<1,const float> RhsZ)
```

AST · строки 1616–1639

```
1628 Объявляет — const int32 ValueNum = OutX.Num();
1629 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1631   Объявляет — const FVector3f Lhs = FVector3f(LhsX[ValueIdx], LhsY[ValueIdx], LhsZ[ValueIdx]);
1632   Объявляет — const FVector3f Rhs = FVector3f(RhsX[ValueIdx], RhsY[ValueIdx], RhsZ[ValueIdx]);
1633   Объявляет — const FQuat4f Out = FQuat4f::FindBetween(Lhs, Rhs);
1634   Записывает в OutX[ValueIdx] значение Out.X
1635   Записывает в OutY[ValueIdx] значение Out.Y
1636   Записывает в OutZ[ValueIdx] значение Out.Z
1637   Записывает в OutW[ValueIdx] значение Out.W
```

<a id="sym-254075"></a>

## UE::Learning::FrameAttribute::Private::QuatMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1641 · function

```
void UE::Learning::FrameAttribute::Private::QuatMulConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FQuat4f Rhs)
```

AST · строки 1641–1657

```
1643 Вызывает check(Out.Num<0>() == 4)
1644 Вызывает check(Lhs.Num<0>() == 4)
1645 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
1647 Объявляет — const int32 ValueNum = Out.Num<1>();
1648 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1650   Объявляет — const FQuat4f LhsValue = FQuat4f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx], Lhs[3][ValueIdx]);
1651   Объявляет — const FQuat4f OutValue = LhsValue * Rhs;
1652   Записывает в Out[0][ValueIdx] значение OutValue.X
1653   Записывает в Out[1][ValueIdx] значение OutValue.Y
1654   Записывает в Out[2][ValueIdx] значение OutValue.Z
1655   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254076"></a>

## UE::Learning::FrameAttribute::Private::QuatInvMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1659 · function

```
void UE::Learning::FrameAttribute::Private::QuatInvMulConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FQuat4f Rhs)
```

AST · строки 1659–1675

```
1661 Вызывает check(Out.Num<0>() == 4)
1662 Вызывает check(Lhs.Num<0>() == 4)
1663 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
1665 Объявляет — const int32 ValueNum = Out.Num<1>();
1666 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1668   Объявляет — const FQuat4f LhsValue = FQuat4f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx], Lhs[3][ValueIdx]);
1669   Объявляет — const FQuat4f OutValue = LhsValue.Inverse() * Rhs;
1670   Записывает в Out[0][ValueIdx] значение OutValue.X
1671   Записывает в Out[1][ValueIdx] значение OutValue.Y
1672   Записывает в Out[2][ValueIdx] значение OutValue.Z
1673   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254077"></a>

## UE::Learning::FrameAttribute::Private::QuatMulInvConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1677 · function

```
void UE::Learning::FrameAttribute::Private::QuatMulInvConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FQuat4f Rhs)
```

AST · строки 1677–1693

```
1679 Вызывает check(Out.Num<0>() == 4)
1680 Вызывает check(Lhs.Num<0>() == 4)
1681 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
1683 Объявляет — const int32 ValueNum = Out.Num<1>();
1684 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1686   Объявляет — const FQuat4f LhsValue = FQuat4f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx], Lhs[3][ValueIdx]);
1687   Объявляет — const FQuat4f OutValue = LhsValue * Rhs.Inverse();
1688   Записывает в Out[0][ValueIdx] значение OutValue.X
1689   Записывает в Out[1][ValueIdx] значение OutValue.Y
1690   Записывает в Out[2][ValueIdx] значение OutValue.Z
1691   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254078"></a>

## UE::Learning::FrameAttribute::Private::QuatRotateConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1695 · function

```
void UE::Learning::FrameAttribute::Private::QuatRotateConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FVector3f Rhs)
```

AST · строки 1695–1710

```
1697 Вызывает check(Out.Num<0>() == 3)
1698 Вызывает check(Lhs.Num<0>() == 4)
1699 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
1701 Объявляет — const int32 ValueNum = Out.Num<1>();
1702 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1704   Объявляет — const FQuat4f LhsValue = FQuat4f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx], Lhs[3][ValueIdx]);
1705   Объявляет — const FVector3f OutValue = LhsValue.RotateVector(Rhs);
1706   Записывает в Out[0][ValueIdx] значение OutValue.X
1707   Записывает в Out[1][ValueIdx] значение OutValue.Y
1708   Записывает в Out[2][ValueIdx] значение OutValue.Z
```

<a id="sym-254079"></a>

## UE::Learning::FrameAttribute::Private::QuatUnrotateConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1712 · function

```
void UE::Learning::FrameAttribute::Private::QuatUnrotateConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FVector3f Rhs)
```

AST · строки 1712–1727

```
1714 Вызывает check(Out.Num<0>() == 3)
1715 Вызывает check(Lhs.Num<0>() == 4)
1716 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
1718 Объявляет — const int32 ValueNum = Out.Num<1>();
1719 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1721   Объявляет — const FQuat4f LhsValue = FQuat4f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx], Lhs[3][ValueIdx]);
1722   Объявляет — const FVector3f OutValue = LhsValue.RotateVector(Rhs);
1723   Записывает в Out[0][ValueIdx] значение OutValue.X
1724   Записывает в Out[1][ValueIdx] значение OutValue.Y
1725   Записывает в Out[2][ValueIdx] значение OutValue.Z
```

<a id="sym-254080"></a>

## UE::Learning::FrameAttribute::Private::QuatBetweenConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1729 · function

```
void UE::Learning::FrameAttribute::Private::QuatBetweenConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FVector3f Rhs)
```

AST · строки 1729–1745

```
1731 Вызывает check(Out.Num<0>() == 4)
1732 Вызывает check(Lhs.Num<0>() == 3)
1733 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
1735 Объявляет — const int32 ValueNum = Out.Num<1>();
1736 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1738   Объявляет — const FVector3f LhsValue = FVector3f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx]);
1739   Объявляет — const FQuat4f OutValue = FQuat4f::FindBetween(LhsValue, Rhs);
1740   Записывает в Out[0][ValueIdx] значение OutValue.X
1741   Записывает в Out[1][ValueIdx] значение OutValue.Y
1742   Записывает в Out[2][ValueIdx] значение OutValue.Z
1743   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254081"></a>

## UE::Learning::FrameAttribute::Private::QuatApproxShortestAngleBetweenConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1747 · function

```
void UE::Learning::FrameAttribute::Private::QuatApproxShortestAngleBetweenConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FQuat4f Rhs)
```

AST · строки 1747–1770

```
1749 Вызывает check(Out.Num<0>() == 1)
1750 Вызывает check(Lhs.Num<0>() == 4)
1751 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
1753 Объявляет — const int32 ValueNum = Out.Num<1>();
1754 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1756   Объявляет — const float DotProduct0 = Lhs[0][ValueIdx] * +Rhs.X + Lhs[1][ValueIdx] * +Rhs.Y + Lhs[2][ValueIdx] * +Rhs.Z + Lhs[3][ValueIdx] * +Rhs.W;
1762   Объявляет — const float DotProduct1 = Lhs[0][ValueIdx] * -Rhs.X + Lhs[1][ValueIdx] * -Rhs.Y + Lhs[2][ValueIdx] * -Rhs.Z + Lhs[3][ValueIdx] * -Rhs.W;
1768   Записывает в Out[0][ValueIdx] значение ApproxAcos(FMath::Max(DotProduct0, DotProduct1))
```

<a id="sym-254082"></a>

## UE::Learning::FrameAttribute::Private::QuatConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1772 · function

```
void UE::Learning::FrameAttribute::Private::QuatConstantMul(TLearningArrayView<2,float> Out,const FQuat4f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 1772–1788

```
1774 Вызывает check(Out.Num<0>() == 4)
1775 Вызывает check(Rhs.Num<0>() == 4)
1776 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
1778 Объявляет — const int32 ValueNum = Out.Num<1>();
1779 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1781   Объявляет — const FQuat4f RhsValue = FQuat4f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx], Rhs[3][ValueIdx]);
1782   Объявляет — const FQuat4f OutValue = Lhs * RhsValue;
1783   Записывает в Out[0][ValueIdx] значение OutValue.X
1784   Записывает в Out[1][ValueIdx] значение OutValue.Y
1785   Записывает в Out[2][ValueIdx] значение OutValue.Z
1786   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254083"></a>

## UE::Learning::FrameAttribute::Private::QuatConstantInvMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1790 · function

```
void UE::Learning::FrameAttribute::Private::QuatConstantInvMul(TLearningArrayView<2,float> Out,const FQuat4f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 1790–1806

```
1792 Вызывает check(Out.Num<0>() == 4)
1793 Вызывает check(Rhs.Num<0>() == 4)
1794 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
1796 Объявляет — const int32 ValueNum = Out.Num<1>();
1797 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1799   Объявляет — const FQuat4f RhsValue = FQuat4f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx], Rhs[3][ValueIdx]);
1800   Объявляет — const FQuat4f OutValue = Lhs.Inverse() * RhsValue;
1801   Записывает в Out[0][ValueIdx] значение OutValue.X
1802   Записывает в Out[1][ValueIdx] значение OutValue.Y
1803   Записывает в Out[2][ValueIdx] значение OutValue.Z
1804   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254084"></a>

## UE::Learning::FrameAttribute::Private::QuatConstantMulInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1808 · function

```
void UE::Learning::FrameAttribute::Private::QuatConstantMulInv(TLearningArrayView<2,float> Out,const FQuat4f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 1808–1824

```
1810 Вызывает check(Out.Num<0>() == 4)
1811 Вызывает check(Rhs.Num<0>() == 4)
1812 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
1814 Объявляет — const int32 ValueNum = Out.Num<1>();
1815 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1817   Объявляет — const FQuat4f RhsValue = FQuat4f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx], Rhs[3][ValueIdx]);
1818   Объявляет — const FQuat4f OutValue = Lhs * RhsValue.Inverse();
1819   Записывает в Out[0][ValueIdx] значение OutValue.X
1820   Записывает в Out[1][ValueIdx] значение OutValue.Y
1821   Записывает в Out[2][ValueIdx] значение OutValue.Z
1822   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254085"></a>

## UE::Learning::FrameAttribute::Private::QuatConstantRotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1826 · function

```
void UE::Learning::FrameAttribute::Private::QuatConstantRotate(TLearningArrayView<2,float> Out,const FQuat4f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 1826–1841

```
1828 Вызывает check(Out.Num<0>() == 3)
1829 Вызывает check(Rhs.Num<0>() == 3)
1830 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
1832 Объявляет — const int32 ValueNum = Out.Num<1>();
1833 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1835   Объявляет — const FVector3f RhsValue = FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]);
1836   Объявляет — const FVector3f OutValue = Lhs.RotateVector(RhsValue);
1837   Записывает в Out[0][ValueIdx] значение OutValue.X
1838   Записывает в Out[1][ValueIdx] значение OutValue.Y
1839   Записывает в Out[2][ValueIdx] значение OutValue.Z
```

<a id="sym-254086"></a>

## UE::Learning::FrameAttribute::Private::QuatConstantUnrotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1843 · function

```
void UE::Learning::FrameAttribute::Private::QuatConstantUnrotate(TLearningArrayView<2,float> Out,const FQuat4f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 1843–1858

```
1845 Вызывает check(Out.Num<0>() == 3)
1846 Вызывает check(Rhs.Num<0>() == 3)
1847 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
1849 Объявляет — const int32 ValueNum = Out.Num<1>();
1850 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1852   Объявляет — const FVector3f RhsValue = FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]);
1853   Объявляет — const FVector3f OutValue = Lhs.UnrotateVector(RhsValue);
1854   Записывает в Out[0][ValueIdx] значение OutValue.X
1855   Записывает в Out[1][ValueIdx] значение OutValue.Y
1856   Записывает в Out[2][ValueIdx] значение OutValue.Z
```

<a id="sym-254087"></a>

## UE::Learning::FrameAttribute::Private::QuatConstantBetween

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1860 · function

```
void UE::Learning::FrameAttribute::Private::QuatConstantBetween(TLearningArrayView<2,float> Out,const FVector3f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 1860–1876

```
1862 Вызывает check(Out.Num<0>() == 4)
1863 Вызывает check(Rhs.Num<0>() == 3)
1864 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
1866 Объявляет — const int32 ValueNum = Out.Num<1>();
1867 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1869   Объявляет — const FVector3f RhsValue = FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]);
1870   Объявляет — const FQuat4f OutValue = FQuat4f::FindBetween(Lhs, RhsValue);
1871   Записывает в Out[0][ValueIdx] значение OutValue.X
1872   Записывает в Out[1][ValueIdx] значение OutValue.Y
1873   Записывает в Out[2][ValueIdx] значение OutValue.Z
1874   Записывает в Out[3][ValueIdx] значение OutValue.W
```

<a id="sym-254088"></a>

## UE::Learning::FrameAttribute::Private::QuatPitch

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1878 · function

```
void UE::Learning::FrameAttribute::Private::QuatPitch(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 1878–1890

```
1880 Вызывает check(Out.Num<0>() == 1)
1881 Вызывает check(In.Num<0>() == 4)
1882 Вызывает check(Out.Num<1>() == In.Num<1>())
1884 Объявляет — const int32 ValueNum = Out.Num<1>();
1885 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1887   Объявляет — const FQuat4f InValue = FQuat4f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx], In[3][ValueIdx]);
1888   Записывает в Out[0][ValueIdx] значение FMath::DegreesToRadians(InValue.Rotator().Pitch)
```

<a id="sym-254089"></a>

## UE::Learning::FrameAttribute::Private::QuatYaw

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1892 · function

```
void UE::Learning::FrameAttribute::Private::QuatYaw(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 1892–1904

```
1894 Вызывает check(Out.Num<0>() == 1)
1895 Вызывает check(In.Num<0>() == 4)
1896 Вызывает check(Out.Num<1>() == In.Num<1>())
1898 Объявляет — const int32 ValueNum = Out.Num<1>();
1899 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1901   Объявляет — const FQuat4f InValue = FQuat4f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx], In[3][ValueIdx]);
1902   Записывает в Out[0][ValueIdx] значение FMath::DegreesToRadians(InValue.Rotator().Yaw)
```

<a id="sym-254090"></a>

## UE::Learning::FrameAttribute::Private::QuatRoll

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1906 · function

```
void UE::Learning::FrameAttribute::Private::QuatRoll(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 1906–1918

```
1908 Вызывает check(Out.Num<0>() == 1)
1909 Вызывает check(In.Num<0>() == 4)
1910 Вызывает check(Out.Num<1>() == In.Num<1>())
1912 Объявляет — const int32 ValueNum = Out.Num<1>();
1913 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1915   Объявляет — const FQuat4f InValue = FQuat4f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx], In[3][ValueIdx]);
1916   Записывает в Out[0][ValueIdx] значение FMath::DegreesToRadians(InValue.Rotator().Roll)
```

<a id="sym-254091"></a>

## UE::Learning::FrameAttribute::Private::WrapAngleInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1920 · function

```
void UE::Learning::FrameAttribute::Private::WrapAngleInplace(TLearningArrayView<1,float> InOut)
```

AST · строки 1920–1927

```
1922 Объявляет — const int32 ValueNum = InOut.Num();
1923 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1925   Записывает в InOut[ValueIdx] значение FMath::Wrap(InOut[ValueIdx], -UE_PI, UE_PI)
```

<a id="sym-254092"></a>

## UE::Learning::FrameAttribute::Private::AngleToDirection3D

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1929 · function

```
void UE::Learning::FrameAttribute::Private::AngleToDirection3D(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,const TLearningArrayView<1,const float> In)
```

AST · строки 1929–1942

```
1935 Объявляет — const int32 ValueNum = In.Num();
1936 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1938   Записывает в OutX[ValueIdx] значение FMath::Cos(In[ValueIdx])
1939   Записывает в OutY[ValueIdx] значение FMath::Sin(In[ValueIdx])
1940   Записывает в OutZ[ValueIdx] значение 0.0f
```

<a id="sym-254093"></a>

## UE::Learning::FrameAttribute::Private::Direction3DToAngle

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1944 · function

```
void UE::Learning::FrameAttribute::Private::Direction3DToAngle(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> InX,const TLearningArrayView<1,const float> InY)
```

AST · строки 1944–1954

```
1949 Объявляет — const int32 ValueNum = Out.Num();
1950 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1952   Записывает в Out[ValueIdx] значение FMath::Atan2(InY[ValueIdx], InX[ValueIdx])
```

<a id="sym-254094"></a>

## UE::Learning::FrameAttribute::Private::InertializationDistanceConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1956 · function

```
void UE::Learning::FrameAttribute::Private::InertializationDistanceConstant(TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,const float> Locations,const TLearningArrayView<1,const float> Velocities,const float Location,const float Velocity,const float BlendTime,const float LocWeight,const float VelWeight)
```

AST · строки 1956–1991

```
1966 Вызывает check(OutValues.Num() == Locations.Num())
1967 Вызывает check(OutValues.Num() == Velocities.Num())
1969 Ветка препроцессора — #if UE_LEARNING_ISPC
1970   Вызывает ispc::LearningInertializationDistanceConstant( OutValues.GetData(), Locations.GetData(), Velocities.GetData(), OutValues.Num(), Location, Velocity, BlendTime, LocWeight, VelWeight)
1980   Ветка препроцессора — #else
1981     Объявляет — const int32 ValueNum = OutValues.Num();
1983     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1985       Объявляет — const float Integral = InertializationIntegralMagnitude(Locations[ValueIdx] - Location, Velocities[ValueIdx] - Velocity, BlendTime);
1986       Объявляет — const float MaxVelocity = InertializationMaximumVelocityMagnitude(Locations[ValueIdx] - Location, Velocities[ValueIdx] - Velocity, BlendTime);
1988       Записывает в OutValues[ValueIdx] значение LocWeight * Integral + VelWeight * MaxVelocity
```

<a id="sym-254095"></a>

## UE::Learning::FrameAttribute::Private::Vector4Length

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 1995 · function

```
float UE::Learning::FrameAttribute::Private::Vector4Length(const FVector4f X)
```

Возвращает результат FMath::Sqrt с аргументами X.X * X.X + X.Y * X.Y + X.Z * X.Z + X.W * X.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1995–1998

```
1997 Возвращает FMath::Sqrt(X.X * X.X + X.Y * X.Y + X.Z * X.Z + X.W * X.W)
```

<a id="sym-254096"></a>

## UE::Learning::FrameAttribute::Private::Vector4Normalize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2000 · function

```
FVector4f UE::Learning::FrameAttribute::Private::Vector4Normalize(const FVector4f X)
```

AST · строки 2000–2003

```
2002 Возвращает X / Vector4Length(X)
```

<a id="sym-254097"></a>

## UE::Learning::FrameAttribute::Private::DominantEigenVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2005 · function

```
FVector4f UE::Learning::FrameAttribute::Private::DominantEigenVector(const FMatrix44f & A,const FVector4f V0)
```

AST · строки 2005–2022

```
2010 Объявляет — FVector4f V = V0;
2012 Цикл — for (int32 Iteration = 0; Iteration < 20; Iteration++)
2015   Объявляет — const FVector4f Av = A.TransformFVector4(V);
2018   Записывает в V значение Vector4Normalize(Av)
2021 Возвращает V
```

<a id="sym-254098"></a>

## UE::Learning::FrameAttribute::Private::QuatMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2024 · function

```
void UE::Learning::FrameAttribute::Private::QuatMeanStd(FQuat4f & OutMean,FVector3f & OutStd,const TLearningArrayView<2,const float> In)
```

AST · строки 2024–2074

```
2026 Вызывает check(In.Num<0>() == 4)
2028 Объявляет — const int32 Num = In.Num<1>();
2030 Объявляет — FMatrix44f Accum;
2031 Вызывает FPlatformMemory::Memzero(&Accum, sizeof(FMatrix44f))
2033 Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
2035   Объявляет — const FQuat4f Q = FQuat4f(In[0][Idx], In[1][Idx], In[2][Idx], In[3][Idx]);
2039   Обновляет Accum.M[0][0] операцией += с ((Q.X * Q.X) - Accum.M[0][0]) / (Idx + 1)
2040   Обновляет Accum.M[0][1] операцией += с ((Q.X * Q.Y) - Accum.M[0][1]) / (Idx + 1)
2041   Обновляет Accum.M[0][2] операцией += с ((Q.X * Q.Z) - Accum.M[0][2]) / (Idx + 1)
2042   Обновляет Accum.M[0][3] операцией += с ((Q.X * Q.W) - Accum.M[0][3]) / (Idx + 1)
2044   Обновляет Accum.M[1][0] операцией += с ((Q.Y * Q.X) - Accum.M[1][0]) / (Idx + 1)
2045   Обновляет Accum.M[1][1] операцией += с ((Q.Y * Q.Y) - Accum.M[1][1]) / (Idx + 1)
2046   Обновляет Accum.M[1][2] операцией += с ((Q.Y * Q.Z) - Accum.M[1][2]) / (Idx + 1)
2047   Обновляет Accum.M[1][3] операцией += с ((Q.Y * Q.W) - Accum.M[1][3]) / (Idx + 1)
2049   Обновляет Accum.M[2][0] операцией += с ((Q.Z * Q.X) - Accum.M[2][0]) / (Idx + 1)
2050   Обновляет Accum.M[2][1] операцией += с ((Q.Z * Q.Y) - Accum.M[2][1]) / (Idx + 1)
2051   Обновляет Accum.M[2][2] операцией += с ((Q.Z * Q.Z) - Accum.M[2][2]) / (Idx + 1)
2052   Обновляет Accum.M[2][3] операцией += с ((Q.Z * Q.W) - Accum.M[2][3]) / (Idx + 1)
2054   Обновляет Accum.M[3][0] операцией += с ((Q.W * Q.X) - Accum.M[3][0]) / (Idx + 1)
2055   Обновляет Accum.M[3][1] операцией += с ((Q.W * Q.Y) - Accum.M[3][1]) / (Idx + 1)
2056   Обновляет Accum.M[3][2] операцией += с ((Q.W * Q.Z) - Accum.M[3][2]) / (Idx + 1)
2057   Обновляет Accum.M[3][3] операцией += с ((Q.W * Q.W) - Accum.M[3][3]) / (Idx + 1)
2060 Объявляет — const FVector4f AverageQuat = DominantEigenVector(Accum, FVector4f(0.0f, 0.0f, 0.0f, 1.0f) );
2061 Записывает в OutMean значение FQuat4f(AverageQuat.X, AverageQuat.Y, AverageQuat.Z, AverageQuat.W)
2062 Вызывает check(OutMean.IsNormalized())
2064 Записывает в OutStd значение FVector3f::ZeroVector
2065 Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
2067   Объявляет — const FQuat4f Q = FQuat4f(In[0][Idx], In[1][Idx], In[2][Idx], In[3][Idx]);
2068   Объявляет — const FQuat4f Diff = (Q * OutMean.Inverse()).GetShortestArcWith(FQuat4f::Identity);
2069   Обновляет OutStd операцией += с FMath::Square(Diff.ToRotationVector()) / Num
2071 Записывает в OutStd.X значение FMath::Sqrt(OutStd.X)
2072 Записывает в OutStd.Y значение FMath::Sqrt(OutStd.Y)
2073 Записывает в OutStd.Z значение FMath::Sqrt(OutStd.Z)
```

<a id="sym-254099"></a>

## UE::Learning::FrameAttribute::Private::TransformInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2077 · function

```
void UE::Learning::FrameAttribute::Private::TransformInv(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> In)
```

AST · строки 2077–2105

```
2081 Вызывает check(Out.Num<0>() == 10)
2082 Вызывает check(In.Num<0>() == 10)
2083 Вызывает check(Out.Num<1>() == In.Num<1>())
2085 Объявляет — const int32 ValueNum = In.Num<1>();
2087 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2089   Объявляет — const FTransform3f T = FTransform3f( FQuat4f(In[3][ValueIdx], In[4][ValueIdx], In[5][ValueIdx], In[6][ValueIdx]), FVector3f(In[0][ValueIdx], In[1][ValueIdx], In[2][ValueIdx]), FVector3f(In[7][ValueIdx], In[8][ValueIdx], In[9][ValueIdx])).Inverse();
2094   Записывает в Out[0][ValueIdx] значение T.GetLocation().X
2095   Записывает в Out[1][ValueIdx] значение T.GetLocation().Y
2096   Записывает в Out[2][ValueIdx] значение T.GetLocation().Z
2097   Записывает в Out[3][ValueIdx] значение T.GetRotation().X
2098   Записывает в Out[4][ValueIdx] значение T.GetRotation().Y
2099   Записывает в Out[5][ValueIdx] значение T.GetRotation().Z
2100   Записывает в Out[6][ValueIdx] значение T.GetRotation().W
2101   Записывает в Out[7][ValueIdx] значение T.GetScale3D().X
2102   Записывает в Out[8][ValueIdx] значение T.GetScale3D().Y
2103   Записывает в Out[9][ValueIdx] значение T.GetScale3D().Z
```

<a id="sym-254100"></a>

## UE::Learning::FrameAttribute::Private::TransformApplyConstantLocation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2107 · function

```
void UE::Learning::FrameAttribute::Private::TransformApplyConstantLocation(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FVector3f & Rhs)
```

AST · строки 2107–2129

```
2112 Вызывает check(Out.Num<0>() == 3)
2113 Вызывает check(Lhs.Num<0>() == 10)
2114 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
2116 Объявляет — const int32 ValueNum = Lhs.Num<1>();
2118 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2120   Объявляет — const FVector3f V = FTransform3f( FQuat4f(Lhs[3][ValueIdx], Lhs[4][ValueIdx], Lhs[5][ValueIdx], Lhs[6][ValueIdx]), FVector3f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx]), FVector3f(Lhs[7][ValueIdx], Lhs[8][ValueIdx], Lhs[9][ValueIdx])).TransformPosition(Rhs);
2125   Записывает в Out[0][ValueIdx] значение V.X
2126   Записывает в Out[1][ValueIdx] значение V.Y
2127   Записывает в Out[2][ValueIdx] значение V.Z
```

<a id="sym-254101"></a>

## UE::Learning::FrameAttribute::Private::TransformApplyConstantDirection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2131 · function

```
void UE::Learning::FrameAttribute::Private::TransformApplyConstantDirection(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FVector3f & Rhs)
```

AST · строки 2131–2153

```
2136 Вызывает check(Out.Num<0>() == 3)
2137 Вызывает check(Lhs.Num<0>() == 10)
2138 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
2140 Объявляет — const int32 ValueNum = Lhs.Num<1>();
2142 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2144   Объявляет — const FVector3f V = FTransform3f( FQuat4f(Lhs[3][ValueIdx], Lhs[4][ValueIdx], Lhs[5][ValueIdx], Lhs[6][ValueIdx]), FVector3f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx]), FVector3f(Lhs[7][ValueIdx], Lhs[8][ValueIdx], Lhs[9][ValueIdx])).TransformVectorNoScale(Rhs);
2149   Записывает в Out[0][ValueIdx] значение V.X
2150   Записывает в Out[1][ValueIdx] значение V.Y
2151   Записывает в Out[2][ValueIdx] значение V.Z
```

<a id="sym-254102"></a>

## UE::Learning::FrameAttribute::Private::TransformConstantApply

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2155 · function

```
void UE::Learning::FrameAttribute::Private::TransformConstantApply(TLearningArrayView<2,float> Out,const FTransform3f & Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 2155–2174

```
2160 Вызывает check(Out.Num<0>() == 3)
2161 Вызывает check(Rhs.Num<0>() == 3)
2162 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
2164 Объявляет — const int32 ValueNum = Rhs.Num<1>();
2166 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2168   Объявляет — const FVector3f V = Lhs.TransformPosition(FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]));
2170   Записывает в Out[0][ValueIdx] значение V.X
2171   Записывает в Out[1][ValueIdx] значение V.Y
2172   Записывает в Out[2][ValueIdx] значение V.Z
```

<a id="sym-254103"></a>

## UE::Learning::FrameAttribute::Private::TransformConstantApplyNoTranslation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2176 · function

```
void UE::Learning::FrameAttribute::Private::TransformConstantApplyNoTranslation(TLearningArrayView<2,float> Out,const FTransform3f & Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 2176–2195

```
2181 Вызывает check(Out.Num<0>() == 3)
2182 Вызывает check(Rhs.Num<0>() == 3)
2183 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
2185 Объявляет — const int32 ValueNum = Rhs.Num<1>();
2187 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2189   Объявляет — const FVector3f V = Lhs.TransformVector(FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]));
2191   Записывает в Out[0][ValueIdx] значение V.X
2192   Записывает в Out[1][ValueIdx] значение V.Y
2193   Записывает в Out[2][ValueIdx] значение V.Z
```

<a id="sym-254104"></a>

## UE::Learning::FrameAttribute::Private::TransformConstantApplyNoTranslationScale

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2197 · function

```
void UE::Learning::FrameAttribute::Private::TransformConstantApplyNoTranslationScale(TLearningArrayView<2,float> Out,const FTransform3f & Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 2197–2216

```
2202 Вызывает check(Out.Num<0>() == 3)
2203 Вызывает check(Rhs.Num<0>() == 3)
2204 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
2206 Объявляет — const int32 ValueNum = Rhs.Num<1>();
2208 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2210   Объявляет — const FVector3f V = Lhs.TransformVectorNoScale(FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]));
2212   Записывает в Out[0][ValueIdx] значение V.X
2213   Записывает в Out[1][ValueIdx] значение V.Y
2214   Записывает в Out[2][ValueIdx] значение V.Z
```

<a id="sym-254105"></a>

## UE::Learning::FrameAttribute::Private::TransformMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2218 · function

```
void UE::Learning::FrameAttribute::Private::TransformMul(TLearningArrayView<1,float> OutPosX,TLearningArrayView<1,float> OutPosY,TLearningArrayView<1,float> OutPosZ,TLearningArrayView<1,float> OutRotX,TLearningArrayView<1,float> OutRotY,TLearningArrayView<1,float> OutRotZ,TLearningArrayView<1,float> OutRotW,TLearningArrayView<1,float> OutSclX,TLearningArrayView<1,float> OutSclY,TLearningArrayView<1,float> OutSclZ,const TLearningArrayView<1,const float> LhsPosX,const TLearningArrayView<1,const float> LhsPosY,const TLearningArrayView<1,const float> LhsPosZ,const TLearningArrayView<1,const float> LhsRotX,const TLearningArrayView<1,const float> LhsRotY,const TLearningArrayView<1,const float> LhsRotZ,const TLearningArrayView<1,const float> LhsRotW,const TLearningArrayView<1,const float> LhsSclX,const TLearningArrayView<1,const float> LhsSclY,const TLearningArrayView<1,const float> LhsSclZ,const TLearningArrayView<1,const float> RhsPosX,const TLearningArrayView<1,const float> RhsPosY,const TLearningArrayView<1,const float> RhsPosZ,const TLearningArrayView<1,const float> RhsRotX,const TLearningArrayView<1,const float> RhsRotY,const TLearningArrayView<1,const float> RhsRotZ,const TLearningArrayView<1,const float> RhsRotW,const TLearningArrayView<1,const float> RhsSclX,const TLearningArrayView<1,const float> RhsSclY,const TLearningArrayView<1,const float> RhsSclZ)
```

AST · строки 2218–2277

```
2250 Объявляет — const int32 ValueNum = OutPosX.Num();
2252 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2254   Объявляет — const FTransform3f L = FTransform3f( FQuat4f(LhsRotX[ValueIdx], LhsRotY[ValueIdx], LhsRotZ[ValueIdx], LhsRotW[ValueIdx]), FVector3f(LhsPosX[ValueIdx], LhsPosY[ValueIdx], LhsPosZ[ValueIdx]), FVector3f(LhsSclX[ValueIdx], LhsSclY[ValueIdx], LhsSclZ[ValueIdx]));
2259   Объявляет — const FTransform3f R = FTransform3f( FQuat4f(RhsRotX[ValueIdx], RhsRotY[ValueIdx], RhsRotZ[ValueIdx], RhsRotW[ValueIdx]), FVector3f(RhsPosX[ValueIdx], RhsPosY[ValueIdx], RhsPosZ[ValueIdx]), FVector3f(RhsSclX[ValueIdx], RhsSclY[ValueIdx], RhsSclZ[ValueIdx]));
2264   Объявляет — const FTransform3f O = L * R;
2266   Записывает в OutPosX[ValueIdx] значение O.GetLocation().X
2267   Записывает в OutPosY[ValueIdx] значение O.GetLocation().Y
2268   Записывает в OutPosZ[ValueIdx] значение O.GetLocation().Z
2269   Записывает в OutRotX[ValueIdx] значение O.GetRotation().X
2270   Записывает в OutRotY[ValueIdx] значение O.GetRotation().Y
2271   Записывает в OutRotZ[ValueIdx] значение O.GetRotation().Z
2272   Записывает в OutRotW[ValueIdx] значение O.GetRotation().W
2273   Записывает в OutSclX[ValueIdx] значение O.GetScale3D().X
2274   Записывает в OutSclY[ValueIdx] значение O.GetScale3D().Y
2275   Записывает в OutSclZ[ValueIdx] значение O.GetScale3D().Z
```

<a id="sym-254106"></a>

## UE::Learning::FrameAttribute::Private::TransformDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2278 · function

```
void UE::Learning::FrameAttribute::Private::TransformDiv(TLearningArrayView<1,float> OutPosX,TLearningArrayView<1,float> OutPosY,TLearningArrayView<1,float> OutPosZ,TLearningArrayView<1,float> OutRotX,TLearningArrayView<1,float> OutRotY,TLearningArrayView<1,float> OutRotZ,TLearningArrayView<1,float> OutRotW,TLearningArrayView<1,float> OutSclX,TLearningArrayView<1,float> OutSclY,TLearningArrayView<1,float> OutSclZ,const TLearningArrayView<1,const float> LhsPosX,const TLearningArrayView<1,const float> LhsPosY,const TLearningArrayView<1,const float> LhsPosZ,const TLearningArrayView<1,const float> LhsRotX,const TLearningArrayView<1,const float> LhsRotY,const TLearningArrayView<1,const float> LhsRotZ,const TLearningArrayView<1,const float> LhsRotW,const TLearningArrayView<1,const float> LhsSclX,const TLearningArrayView<1,const float> LhsSclY,const TLearningArrayView<1,const float> LhsSclZ,const TLearningArrayView<1,const float> RhsPosX,const TLearningArrayView<1,const float> RhsPosY,const TLearningArrayView<1,const float> RhsPosZ,const TLearningArrayView<1,const float> RhsRotX,const TLearningArrayView<1,const float> RhsRotY,const TLearningArrayView<1,const float> RhsRotZ,const TLearningArrayView<1,const float> RhsRotW,const TLearningArrayView<1,const float> RhsSclX,const TLearningArrayView<1,const float> RhsSclY,const TLearningArrayView<1,const float> RhsSclZ)
```

AST · строки 2278–2337

```
2310 Объявляет — const int32 ValueNum = OutPosX.Num();
2312 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2314   Объявляет — const FTransform3f L = FTransform3f( FQuat4f(LhsRotX[ValueIdx], LhsRotY[ValueIdx], LhsRotZ[ValueIdx], LhsRotW[ValueIdx]), FVector3f(LhsPosX[ValueIdx], LhsPosY[ValueIdx], LhsPosZ[ValueIdx]), FVector3f(LhsSclX[ValueIdx], LhsSclY[ValueIdx], LhsSclZ[ValueIdx]));
2319   Объявляет — const FTransform3f R = FTransform3f( FQuat4f(RhsRotX[ValueIdx], RhsRotY[ValueIdx], RhsRotZ[ValueIdx], RhsRotW[ValueIdx]), FVector3f(RhsPosX[ValueIdx], RhsPosY[ValueIdx], RhsPosZ[ValueIdx]), FVector3f(RhsSclX[ValueIdx], RhsSclY[ValueIdx], RhsSclZ[ValueIdx]));
2324   Объявляет — const FTransform3f O = L * R.Inverse();
2326   Записывает в OutPosX[ValueIdx] значение O.GetLocation().X
2327   Записывает в OutPosY[ValueIdx] значение O.GetLocation().Y
2328   Записывает в OutPosZ[ValueIdx] значение O.GetLocation().Z
2329   Записывает в OutRotX[ValueIdx] значение O.GetRotation().X
2330   Записывает в OutRotY[ValueIdx] значение O.GetRotation().Y
2331   Записывает в OutRotZ[ValueIdx] значение O.GetRotation().Z
2332   Записывает в OutRotW[ValueIdx] значение O.GetRotation().W
2333   Записывает в OutSclX[ValueIdx] значение O.GetScale3D().X
2334   Записывает в OutSclY[ValueIdx] значение O.GetScale3D().Y
2335   Записывает в OutSclZ[ValueIdx] значение O.GetScale3D().Z
```

<a id="sym-254107"></a>

## UE::Learning::FrameAttribute::Private::TransformMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2339 · function

```
void UE::Learning::FrameAttribute::Private::TransformMulConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FTransform3f Rhs)
```

AST · строки 2339–2370

```
2344 Вызывает check(Out.Num<0>() == 10)
2345 Вызывает check(Lhs.Num<0>() == 10)
2346 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
2348 Объявляет — const int32 ValueNum = Out.Num<1>();
2350 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2352   Объявляет — const FTransform3f L = FTransform3f( FQuat4f(Lhs[3][ValueIdx], Lhs[4][ValueIdx], Lhs[5][ValueIdx], Lhs[6][ValueIdx]), FVector3f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx]), FVector3f(Lhs[7][ValueIdx], Lhs[8][ValueIdx], Lhs[9][ValueIdx]));
2357   Объявляет — const FTransform3f O = L * Rhs;
2359   Записывает в Out[0][ValueIdx] значение O.GetLocation().X
2360   Записывает в Out[1][ValueIdx] значение O.GetLocation().Y
2361   Записывает в Out[2][ValueIdx] значение O.GetLocation().Z
2362   Записывает в Out[3][ValueIdx] значение O.GetRotation().X
2363   Записывает в Out[4][ValueIdx] значение O.GetRotation().Y
2364   Записывает в Out[5][ValueIdx] значение O.GetRotation().Z
2365   Записывает в Out[6][ValueIdx] значение O.GetRotation().W
2366   Записывает в Out[7][ValueIdx] значение O.GetScale3D().X
2367   Записывает в Out[8][ValueIdx] значение O.GetScale3D().Y
2368   Записывает в Out[9][ValueIdx] значение O.GetScale3D().Z
```

<a id="sym-254108"></a>

## UE::Learning::FrameAttribute::Private::TransformDivConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2372 · function

```
void UE::Learning::FrameAttribute::Private::TransformDivConstant(TLearningArrayView<2,float> Out,const TLearningArrayView<2,const float> Lhs,const FTransform3f Rhs)
```

AST · строки 2372–2403

```
2377 Вызывает check(Out.Num<0>() == 10)
2378 Вызывает check(Lhs.Num<0>() == 10)
2379 Вызывает check(Out.Num<1>() == Lhs.Num<1>())
2381 Объявляет — const int32 ValueNum = Out.Num<1>();
2383 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2385   Объявляет — const FTransform3f L = FTransform3f( FQuat4f(Lhs[3][ValueIdx], Lhs[4][ValueIdx], Lhs[5][ValueIdx], Lhs[6][ValueIdx]), FVector3f(Lhs[0][ValueIdx], Lhs[1][ValueIdx], Lhs[2][ValueIdx]), FVector3f(Lhs[7][ValueIdx], Lhs[8][ValueIdx], Lhs[9][ValueIdx]));
2390   Объявляет — const FTransform3f O = L * Rhs.Inverse();
2392   Записывает в Out[0][ValueIdx] значение O.GetLocation().X
2393   Записывает в Out[1][ValueIdx] значение O.GetLocation().Y
2394   Записывает в Out[2][ValueIdx] значение O.GetLocation().Z
2395   Записывает в Out[3][ValueIdx] значение O.GetRotation().X
2396   Записывает в Out[4][ValueIdx] значение O.GetRotation().Y
2397   Записывает в Out[5][ValueIdx] значение O.GetRotation().Z
2398   Записывает в Out[6][ValueIdx] значение O.GetRotation().W
2399   Записывает в Out[7][ValueIdx] значение O.GetScale3D().X
2400   Записывает в Out[8][ValueIdx] значение O.GetScale3D().Y
2401   Записывает в Out[9][ValueIdx] значение O.GetScale3D().Z
```

<a id="sym-254109"></a>

## UE::Learning::FrameAttribute::Private::TransformConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2405 · function

```
void UE::Learning::FrameAttribute::Private::TransformConstantMul(TLearningArrayView<2,float> Out,const FTransform3f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 2405–2436

```
2410 Вызывает check(Out.Num<0>() == 10)
2411 Вызывает check(Rhs.Num<0>() == 10)
2412 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
2414 Объявляет — const int32 ValueNum = Out.Num<1>();
2416 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2418   Объявляет — const FTransform3f R = FTransform3f( FQuat4f(Rhs[3][ValueIdx], Rhs[4][ValueIdx], Rhs[5][ValueIdx], Rhs[6][ValueIdx]), FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]), FVector3f(Rhs[7][ValueIdx], Rhs[8][ValueIdx], Rhs[9][ValueIdx]));
2423   Объявляет — const FTransform3f O = Lhs * R;
2425   Записывает в Out[0][ValueIdx] значение O.GetLocation().X
2426   Записывает в Out[1][ValueIdx] значение O.GetLocation().Y
2427   Записывает в Out[2][ValueIdx] значение O.GetLocation().Z
2428   Записывает в Out[3][ValueIdx] значение O.GetRotation().X
2429   Записывает в Out[4][ValueIdx] значение O.GetRotation().Y
2430   Записывает в Out[5][ValueIdx] значение O.GetRotation().Z
2431   Записывает в Out[6][ValueIdx] значение O.GetRotation().W
2432   Записывает в Out[7][ValueIdx] значение O.GetScale3D().X
2433   Записывает в Out[8][ValueIdx] значение O.GetScale3D().Y
2434   Записывает в Out[9][ValueIdx] значение O.GetScale3D().Z
```

<a id="sym-254110"></a>

## UE::Learning::FrameAttribute::Private::TransformConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2438 · function

```
void UE::Learning::FrameAttribute::Private::TransformConstantDiv(TLearningArrayView<2,float> Out,const FTransform3f Lhs,const TLearningArrayView<2,const float> Rhs)
```

AST · строки 2438–2469

```
2443 Вызывает check(Out.Num<0>() == 10)
2444 Вызывает check(Rhs.Num<0>() == 10)
2445 Вызывает check(Out.Num<1>() == Rhs.Num<1>())
2447 Объявляет — const int32 ValueNum = Out.Num<1>();
2449 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2451   Объявляет — const FTransform3f R = FTransform3f( FQuat4f(Rhs[3][ValueIdx], Rhs[4][ValueIdx], Rhs[5][ValueIdx], Rhs[6][ValueIdx]), FVector3f(Rhs[0][ValueIdx], Rhs[1][ValueIdx], Rhs[2][ValueIdx]), FVector3f(Rhs[7][ValueIdx], Rhs[8][ValueIdx], Rhs[9][ValueIdx]));
2456   Объявляет — const FTransform3f O = Lhs * R.Inverse();
2458   Записывает в Out[0][ValueIdx] значение O.GetLocation().X
2459   Записывает в Out[1][ValueIdx] значение O.GetLocation().Y
2460   Записывает в Out[2][ValueIdx] значение O.GetLocation().Z
2461   Записывает в Out[3][ValueIdx] значение O.GetRotation().X
2462   Записывает в Out[4][ValueIdx] значение O.GetRotation().Y
2463   Записывает в Out[5][ValueIdx] значение O.GetRotation().Z
2464   Записывает в Out[6][ValueIdx] значение O.GetRotation().W
2465   Записывает в Out[7][ValueIdx] значение O.GetScale3D().X
2466   Записывает в Out[8][ValueIdx] значение O.GetScale3D().Y
2467   Записывает в Out[9][ValueIdx] значение O.GetScale3D().Z
```

<a id="sym-254111"></a>

## UE::Learning::FrameAttribute::Private::TransformMake

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2471 · function

```
void UE::Learning::FrameAttribute::Private::TransformMake(TLearningArrayView<1,float> OutPosX,TLearningArrayView<1,float> OutPosY,TLearningArrayView<1,float> OutPosZ,TLearningArrayView<1,float> OutRotX,TLearningArrayView<1,float> OutRotY,TLearningArrayView<1,float> OutRotZ,TLearningArrayView<1,float> OutRotW,TLearningArrayView<1,float> OutSclX,TLearningArrayView<1,float> OutSclY,TLearningArrayView<1,float> OutSclZ,const TLearningArrayView<1,const float> InPosX,const TLearningArrayView<1,const float> InPosY,const TLearningArrayView<1,const float> InPosZ,const TLearningArrayView<1,const float> InRotX,const TLearningArrayView<1,const float> InRotY,const TLearningArrayView<1,const float> InRotZ,const TLearningArrayView<1,const float> InRotW)
```

AST · строки 2471–2502

```
2490 Вызывает Private::Copy(OutPosX, InPosX)
2491 Вызывает Private::Copy(OutPosY, InPosY)
2492 Вызывает Private::Copy(OutPosZ, InPosZ)
2494 Вызывает Private::Copy(OutRotX, InRotX)
2495 Вызывает Private::Copy(OutRotY, InRotY)
2496 Вызывает Private::Copy(OutRotZ, InRotZ)
2497 Вызывает Private::Copy(OutRotW, InRotW)
2499 Вызывает Private::Set(OutSclX, 1.0f)
2500 Вызывает Private::Set(OutSclY, 1.0f)
2501 Вызывает Private::Set(OutSclZ, 1.0f)
```

<a id="sym-254112"></a>

## UE::Learning::FrameAttribute::Private::TransformMake

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2504 · function

```
void UE::Learning::FrameAttribute::Private::TransformMake(TLearningArrayView<1,float> OutPosX,TLearningArrayView<1,float> OutPosY,TLearningArrayView<1,float> OutPosZ,TLearningArrayView<1,float> OutRotX,TLearningArrayView<1,float> OutRotY,TLearningArrayView<1,float> OutRotZ,TLearningArrayView<1,float> OutRotW,TLearningArrayView<1,float> OutSclX,TLearningArrayView<1,float> OutSclY,TLearningArrayView<1,float> OutSclZ,const TLearningArrayView<1,const float> InPosX,const TLearningArrayView<1,const float> InPosY,const TLearningArrayView<1,const float> InPosZ,const TLearningArrayView<1,const float> InRotX,const TLearningArrayView<1,const float> InRotY,const TLearningArrayView<1,const float> InRotZ,const TLearningArrayView<1,const float> InRotW,const TLearningArrayView<1,const float> InSclX,const TLearningArrayView<1,const float> InSclY,const TLearningArrayView<1,const float> InSclZ)
```

AST · строки 2504–2538

```
2526 Вызывает Private::Copy(OutPosX, InPosX)
2527 Вызывает Private::Copy(OutPosY, InPosY)
2528 Вызывает Private::Copy(OutPosZ, InPosZ)
2530 Вызывает Private::Copy(OutRotX, InRotX)
2531 Вызывает Private::Copy(OutRotY, InRotY)
2532 Вызывает Private::Copy(OutRotZ, InRotZ)
2533 Вызывает Private::Copy(OutRotW, InRotW)
2535 Вызывает Private::Copy(OutSclX, InSclX)
2536 Вызывает Private::Copy(OutSclY, InSclY)
2537 Вызывает Private::Copy(OutSclZ, InSclZ)
```

<a id="sym-254113"></a>

## UE::Learning::FFrameAttribute::Check

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2542 · function

```
void UE::Learning::FFrameAttribute::Check() const
```

AST · строки 2542–2546

```
2544 Вызывает FrameRangeSet.Check()
2545 Вызывает check(AttributeData.Num<1>() == FrameRangeSet.GetTotalFrameNum())
```

<a id="sym-254114"></a>

## UE::Learning::FFrameAttribute::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2548 · function

```
void UE::Learning::FFrameAttribute::Empty()
```

AST · строки 2548–2548

```
2548 Вызывает FrameRangeSet.Empty()
2548 Вызывает AttributeData.Empty()
```

<a id="sym-254115"></a>

## UE::Learning::FFrameAttribute::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2549 · function

```
bool UE::Learning::FFrameAttribute::IsEmpty() const
```

Возвращает результат FrameRangeSet.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2549–2549

```
2549 Возвращает FrameRangeSet.IsEmpty()
```

<a id="sym-254116"></a>

## UE::Learning::FFrameAttribute::GetFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2551 · function

```
const FFrameRangeSet & UE::Learning::FFrameAttribute::GetFrameRangeSet() const
```

Границы Ctags · строки 2551–2551

```
2551 Возвращает FrameRangeSet
```

<a id="sym-254117"></a>

## UE::Learning::FFrameAttribute::GetTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2552 · function

```
int32 UE::Learning::FFrameAttribute::GetTotalFrameNum() const
```

AST · строки 2552–2552

```
2552 Возвращает AttributeData.Num<1>()
```

<a id="sym-254118"></a>

## UE::Learning::FFrameAttribute::GetTotalRangeNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2553 · function

```
int32 UE::Learning::FFrameAttribute::GetTotalRangeNum() const
```

Возвращает результат FrameRangeSet.GetTotalRangeNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2553–2553

```
2553 Возвращает FrameRangeSet.GetTotalRangeNum()
```

<a id="sym-254119"></a>

## UE::Learning::FFrameAttribute::GetChannelNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2554 · function

```
int32 UE::Learning::FFrameAttribute::GetChannelNum() const
```

AST · строки 2554–2554

```
2554 Возвращает AttributeData.Num<0>()
```

<a id="sym-254120"></a>

## UE::Learning::FFrameAttribute::GetAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2556 · function

```
TLearningArrayView<2,const float> UE::Learning::FFrameAttribute::GetAttributeData() const
```

AST · строки 2556–2556

```
2556 Возвращает AttributeData
```

<a id="sym-254121"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2558 · function

```
TLearningArrayView<1,const float> UE::Learning::FFrameAttribute::GetChannelAttributeData(const int32 ChannelIdx) const
```

Возвращает результат индексирования AttributeData значением ChannelIdx. Проверка допустимости индекса внутри оператора [] зависит от типа AttributeData.

AST · строки 2558–2558

```
2558 Возвращает AttributeData[ChannelIdx]
```

<a id="sym-254122"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2560 · function

```
const float & UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame(const int32 ChannelIdx,const int32 RangeFrameIdx) const
```

Границы Ctags · строки 2560–2560

```
2560 Возвращает AttributeData[ChannelIdx][RangeFrameIdx]
```

<a id="sym-254123"></a>

## UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2562 · function

```
TLearningArrayView<1,const float> UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData(const int32 ChannelIdx,const int32 EntryIdx,const int32 RangeIdx) const
```

AST · строки 2562–2565

```
2564 Возвращает AttributeData[ChannelIdx].Slice(FrameRangeSet.GetEntryRangeOffset(EntryIdx, RangeIdx), FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx))
```

<a id="sym-254124"></a>

## UE::Learning::FFrameAttribute::GetChannelRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2567 · function

```
TLearningArrayView<1,const float> UE::Learning::FFrameAttribute::GetChannelRangeAttributeData(const int32 ChannelIdx,const int32 RangeOffset,const int32 RangeLength) const
```

AST · строки 2567–2570

```
2569 Возвращает AttributeData[ChannelIdx].Slice(RangeOffset, RangeLength)
```

<a id="sym-254125"></a>

## UE::Learning::FFrameAttribute::GetAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2572 · function

```
TLearningArrayView<2,float> UE::Learning::FFrameAttribute::GetAttributeData()
```

AST · строки 2572–2572

```
2572 Возвращает AttributeData
```

<a id="sym-254126"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2574 · function

```
TLearningArrayView<1,float> UE::Learning::FFrameAttribute::GetChannelAttributeData(const int32 ChannelIdx)
```

Возвращает результат индексирования AttributeData значением ChannelIdx. Проверка допустимости индекса внутри оператора [] зависит от типа AttributeData.

AST · строки 2574–2574

```
2574 Возвращает AttributeData[ChannelIdx]
```

<a id="sym-254127"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2576 · function

```
float & UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame(const int32 ChannelIdx,const int32 RangeFrameIdx)
```

Границы Ctags · строки 2576–2576

```
2576 Возвращает AttributeData[ChannelIdx][RangeFrameIdx]
```

<a id="sym-254128"></a>

## UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2578 · function

```
TLearningArrayView<1,float> UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData(const int32 ChannelIdx,const int32 EntryIdx,const int32 RangeIdx)
```

AST · строки 2578–2581

```
2580 Возвращает AttributeData[ChannelIdx].Slice(FrameRangeSet.GetEntryRangeOffset(EntryIdx, RangeIdx), FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx))
```

<a id="sym-254129"></a>

## UE::Learning::FFrameAttribute::GetChannelRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2583 · function

```
TLearningArrayView<1,float> UE::Learning::FFrameAttribute::GetChannelRangeAttributeData(const int32 ChannelIdx,const int32 RangeOffset,const int32 RangeLength)
```

AST · строки 2583–2586

```
2585 Возвращает AttributeData[ChannelIdx].Slice(RangeOffset, RangeLength)
```

<a id="sym-254130"></a>

## UE::Learning::FrameAttribute::Equal

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2590 · function

```
bool UE::Learning::FrameAttribute::Equal(const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 2590–2593

```
2592 Возвращает FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet) && Private::Equal(Lhs.AttributeData.Flatten(), Rhs.AttributeData.Flatten())
```

<a id="sym-254131"></a>

## UE::Learning::FrameAttribute::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2595 · function

```
void UE::Learning::FrameAttribute::Intersection(FFrameAttribute & OutFrameAttribute,const FFrameAttribute & FrameAttribute,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 2595–2638

```
2597 Если (FrameRangeSet::Equal(FrameAttribute.FrameRangeSet, FrameRangeSet))
2599   Записывает в OutFrameAttribute значение FrameAttribute
2600   Завершает вызов без значения
2604 Объявляет — TLearningArray<1, int32> LhsOffsets;
2605 Объявляет — TLearningArray<1, int32> RhsOffsets;
2606 Вызывает LhsOffsets.SetNumUninitialized({ FrameAttribute.FrameRangeSet.GetTotalRangeNum() + FrameRangeSet.GetTotalRangeNum() })
2607 Вызывает RhsOffsets.SetNumUninitialized({ FrameAttribute.FrameRangeSet.GetTotalRangeNum() + FrameRangeSet.GetTotalRangeNum() })
2609 Объявляет — const int32 OutTotalRangeNum = UE::Learning::FrameRangeSet::IntersectionWithOffsets( OutFrameAttribute.FrameRangeSet, LhsOffsets, RhsOffsets, FrameAttribute.FrameRangeSet, FrameRangeSet);
2617 Вызывает LhsOffsets.SetNumUninitialized({ OutTotalRangeNum })
2618 Вызывает RhsOffsets.SetNumUninitialized({ OutTotalRangeNum })
2620 Объявляет — const int32 ChannelNum = FrameAttribute.GetChannelNum();
2621 Объявляет — const int32 TotalFrameNum = OutFrameAttribute.FrameRangeSet.GetTotalFrameNum();
2623 Вызывает OutFrameAttribute.AttributeData.SetNumUninitialized({ ChannelNum, TotalFrameNum })
2625 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
2627   Цикл — for (int32 RangeIdx = 0; RangeIdx < OutTotalRangeNum; RangeIdx++)
2629     Объявляет — const int32 OutOffset = OutFrameAttribute.FrameRangeSet.GetAllRangeOffsets()[RangeIdx];
2630     Объявляет — const int32 LhsOffset = LhsOffsets[RangeIdx];
2631     Объявляет — const int32 Length = OutFrameAttribute.FrameRangeSet.GetAllRangeLengths()[RangeIdx];
2633     Вызывает Private::Copy( OutFrameAttribute.GetChannelRangeAttributeData(ChannelIdx, OutOffset, Length), FrameAttribute.GetChannelRangeAttributeData(ChannelIdx, LhsOffset, Length))
```

<a id="sym-254132"></a>

## UE::Learning::FrameAttribute::NonZeroFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2640 · function

```
void UE::Learning::FrameAttribute::NonZeroFrameRangeSet(FFrameRangeSet & OutFrameRangeSet,const FFrameAttribute & FrameAttribute,const int32 ChannelIdx)
```

AST · строки 2640–2697

```
2642 Вызывает check(ChannelIdx >= 0 && ChannelIdx < FrameAttribute.GetChannelNum())
2644 Объявляет — const int32 EntryNum = FrameAttribute.FrameRangeSet.GetEntryNum();
2646 Вызывает OutFrameRangeSet.Empty()
2648 Объявляет — TArray<int32> AddedRangeStarts;
2649 Объявляет — TArray<int32> AddedRangeLengths;
2651 Объявляет — int32 RangeOffset = 0;
2652 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
2654   Объявляет — const int32 RangeNum = FrameAttribute.FrameRangeSet.GetEntryRangeNum(EntryIdx);
2655   Объявляет — const int32 Sequence = FrameAttribute.FrameRangeSet.GetEntrySequence(EntryIdx);
2657   Вызывает AddedRangeStarts.Reset()
2658   Вызывает AddedRangeLengths.Reset()
2660   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
2662     Объявляет — const int32 FrameNum = FrameAttribute.FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx);
2663     Объявляет — const int32 StartFrame = FrameAttribute.FrameRangeSet.GetEntryRangeStart(EntryIdx, RangeIdx);
2664     Объявляет — const int32 FrameOffset = FrameAttribute.FrameRangeSet.GetEntryRangeOffset(EntryIdx, RangeIdx);
2666     Объявляет — int32 StartFrameIndex = INDEX_NONE;
2668     Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2670       Объявляет — const float FrameValue = FrameAttribute.GetChannelAttributeDataAtFrame(ChannelIdx, FrameOffset + FrameIdx);
2672       Если (StartFrameIndex == INDEX_NONE && FrameValue == 1.0f)
2674         Записывает в StartFrameIndex значение FrameIdx
2676       Иначе
2676         Если (StartFrameIndex == INDEX_NONE && FrameValue == 0.0f)
2677         Иначе
2677           Если (StartFrameIndex != INDEX_NONE && FrameValue == 1.0f)
2678           Иначе
2678             Если (StartFrameIndex != INDEX_NONE && FrameValue == 0.0f)
2680               Вызывает check(FrameIdx - StartFrameIndex > 0)
2681               Вызывает AddedRangeStarts.Add(StartFrame + StartFrameIndex)
2682               Вызывает AddedRangeLengths.Add(FrameIdx - StartFrameIndex)
2683               Записывает в StartFrameIndex значение INDEX_NONE
2687     Если (StartFrameIndex != INDEX_NONE)
2689       Вызывает check(FrameNum - StartFrameIndex > 0)
2690       Вызывает AddedRangeStarts.Add(StartFrame + StartFrameIndex)
2691       Вызывает AddedRangeLengths.Add(FrameNum - StartFrameIndex)
2695   Вызывает OutFrameRangeSet.AddEntry(Sequence, AddedRangeStarts, AddedRangeLengths)
```

<a id="sym-254133"></a>

## UE::Learning::FrameAttribute::Concat

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2699 · function

```
void UE::Learning::FrameAttribute::Concat(FFrameAttribute & Out,const TArrayView<const ConstFrameAttributePtr> In)
```

AST · строки 2699–2739

```
2701 Объявляет — const int32 Num = In.Num();
2703 Объявляет — int32 TotalChannelNum = 0;
2704 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
2706   Обновляет TotalChannelNum операцией += с In[Idx]->GetChannelNum()
2709 Вызывает NaryOp(Out, TotalChannelNum, In, [Num]( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); int32 ChannelOffset = 0; for (int32 Idx = 0; Idx < Num; Idx++) { const int32 ChannelNum = In[Idx]->GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Copy( Out.GetChannelRangeAttributeData(ChannelOffset + ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[Idx]->GetChannelRangeAttributeData(ChannelIdx, InRangeOffsets[Idx][RangeIdx], RangeLengths[RangeIdx])); } } ChannelOffset += ChannelNum; } check(ChannelOffset == Out.GetChannelNum()); })
```

<a id="sym-254134"></a>

## UE::Learning::FrameAttribute::Concat::__anon377f79440102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2714 · function

```
UE::Learning::FrameAttribute::Concat::__anon377f79440102( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 2714–2738

```
2709 Захват лямбды — [Num]
2716 Объявляет — const int32 RangeNum = RangeLengths.Num();
2718 Объявляет — int32 ChannelOffset = 0;
2720 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
2722   Объявляет — const int32 ChannelNum = In[Idx]->GetChannelNum();
2724   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
2726     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
2728       Вызывает Private::Copy( Out.GetChannelRangeAttributeData(ChannelOffset + ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[Idx]->GetChannelRangeAttributeData(ChannelIdx, InRangeOffsets[Idx][RangeIdx], RangeLengths[RangeIdx]))
2734   Обновляет ChannelOffset операцией += с ChannelNum
2737 Вызывает check(ChannelOffset == Out.GetChannelNum())
```

<a id="sym-254135"></a>

## UE::Learning::FrameAttribute::ReduceOp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2741 · function

```
void UE::Learning::FrameAttribute::ReduceOp(const FFrameAttribute & In,const ReduceOpFunction Op)
```

AST · строки 2741–2746

```
2745 Вызывает Op(In, In.FrameRangeSet.GetAllRangeOffsets(), In.FrameRangeSet.GetAllRangeLengths())
```

<a id="sym-254136"></a>

## UE::Learning::FrameAttribute::NullaryOp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2748 · function

```
void UE::Learning::FrameAttribute::NullaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const FFrameRangeSet & FrameRangeSet,const NullaryOpFunction Op)
```

AST · строки 2748–2758

```
2754 Записывает в Out.FrameRangeSet значение FrameRangeSet
2755 Вызывает Out.AttributeData.SetNumUninitialized({ OutChannelNum, FrameRangeSet.GetTotalFrameNum() })
2757 Вызывает Op(Out, Out.FrameRangeSet.GetAllRangeOffsets(), Out.FrameRangeSet.GetAllRangeLengths())
```

<a id="sym-254137"></a>

## UE::Learning::FrameAttribute::UnaryOp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2760 · function

```
void UE::Learning::FrameAttribute::UnaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const FFrameAttribute & In,const UnaryOpFunction Op)
```

AST · строки 2760–2770

```
2766 Записывает в Out.FrameRangeSet значение In.FrameRangeSet
2767 Вызывает Out.AttributeData.SetNumUninitialized({ OutChannelNum, In.FrameRangeSet.GetTotalFrameNum() })
2769 Вызывает Op(Out, In, Out.FrameRangeSet.GetAllRangeOffsets(), Out.FrameRangeSet.GetAllRangeLengths())
```

<a id="sym-254138"></a>

## UE::Learning::FrameAttribute::InplaceOp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2772 · function

```
void UE::Learning::FrameAttribute::InplaceOp(FFrameAttribute & InOut,const InplaceOpFunction Op)
```

AST · строки 2772–2777

```
2776 Вызывает Op(InOut, InOut.FrameRangeSet.GetAllRangeOffsets(), InOut.FrameRangeSet.GetAllRangeLengths())
```

<a id="sym-254139"></a>

## UE::Learning::FrameAttribute::BinaryOp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2779 · function

```
void UE::Learning::FrameAttribute::BinaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs,const BinaryOpFunction Op)
```

AST · строки 2779–2828

```
2788 Если (FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet))
2790   Записывает в Out.FrameRangeSet значение Lhs.FrameRangeSet
2791   Вызывает Out.AttributeData.SetNumUninitialized({ OutChannelNum, Lhs.GetTotalFrameNum() })
2793   Вызывает Op(Out, Lhs, Rhs, Out.FrameRangeSet.GetAllRangeOffsets(), Lhs.FrameRangeSet.GetAllRangeOffsets(), Rhs.FrameRangeSet.GetAllRangeOffsets(), Out.FrameRangeSet.GetAllRangeLengths())
2799   Завершает вызов без значения
2804 Объявляет — TLearningArray<1, int32> LhsRangeOffsets;
2805 Объявляет — TLearningArray<1, int32> RhsRangeOffsets;
2806 Вызывает LhsRangeOffsets.SetNumUninitialized({ Lhs.FrameRangeSet.GetTotalRangeNum() + Rhs.FrameRangeSet.GetTotalRangeNum() })
2807 Вызывает RhsRangeOffsets.SetNumUninitialized({ Lhs.FrameRangeSet.GetTotalRangeNum() + Rhs.FrameRangeSet.GetTotalRangeNum() })
2809 Объявляет — const int32 OutTotalRangeNum = UE::Learning::FrameRangeSet::IntersectionWithOffsets( Out.FrameRangeSet, LhsRangeOffsets, RhsRangeOffsets, Lhs.FrameRangeSet, Rhs.FrameRangeSet);
2817 Вызывает LhsRangeOffsets.SetNumUninitialized({ OutTotalRangeNum })
2818 Вызывает RhsRangeOffsets.SetNumUninitialized({ OutTotalRangeNum })
2821 Вызывает Out.AttributeData.SetNumUninitialized({ OutChannelNum, Out.FrameRangeSet.GetTotalFrameNum() })
2823 Вызывает Op(Out, Lhs, Rhs, Out.FrameRangeSet.GetAllRangeOffsets(), LhsRangeOffsets, RhsRangeOffsets, Out.FrameRangeSet.GetAllRangeLengths())
```

<a id="sym-254140"></a>

## UE::Learning::FrameAttribute::NaryOp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2830 · function

```
void UE::Learning::FrameAttribute::NaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const TArrayView<const ConstFrameAttributePtr> Inputs,const NaryOpFunction Op)
```

AST · строки 2830–2878

```
2836 Если (Inputs.Num() == 0)
2838   Вызывает Out.Empty()
2839   Вызывает Op(Out, {}, {}, {}, {})
2840   Завершает вызов без значения
2845 Объявляет — const int32 InputNum = Inputs.Num();
2847 Объявляет — bool bAllEqual = true;
2848 Цикл — for (int32 InputIdx = 1; InputIdx < InputNum; InputIdx++)
2850   Обновляет bAllEqual операцией &= с FrameRangeSet::Equal(Inputs[0]->FrameRangeSet, Inputs[InputIdx]->FrameRangeSet)
2853 Если (bAllEqual)
2855   Записывает в Out.FrameRangeSet значение Inputs[0]->FrameRangeSet
2856   Вызывает Out.AttributeData.SetNumUninitialized({ OutChannelNum, Inputs[0]->FrameRangeSet.GetTotalFrameNum() })
2858   Объявляет — TArray<TLearningArrayView<1, const int32>, TInlineAllocator<8>> InputRangeOffsetsViews;
2859   Вызывает InputRangeOffsetsViews.SetNumUninitialized(InputNum)
2860   Цикл — for (int32 InputIdx = 0; InputIdx < InputNum; InputIdx++)
2862     Записывает в InputRangeOffsetsViews[InputIdx] значение Inputs[InputIdx]->FrameRangeSet.GetAllRangeOffsets()
2865   Вызывает Op(Out, Inputs, Out.FrameRangeSet.GetAllRangeOffsets(), InputRangeOffsetsViews, Out.FrameRangeSet.GetAllRangeLengths())
2870 Иначе
2874   Вызывает checkNoEntry()
2875   Вызывает Out.Empty()
2876   Завершает вызов без значения
```

<a id="sym-254141"></a>

## UE::Learning::FrameAttribute::FindMinimum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2880 · function

```
bool UE::Learning::FrameAttribute::FindMinimum(int32 & OutChannelIdx,int32 & OutFrameIdx,float & OutMinimumValue,const FFrameAttribute & In)
```

AST · строки 2880–2887

```
2886 Возвращает Private::FindMinimum(OutChannelIdx, OutFrameIdx, OutMinimumValue, In.GetAttributeData())
```

<a id="sym-254142"></a>

## UE::Learning::FrameAttribute::FindMaximum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2889 · function

```
bool UE::Learning::FrameAttribute::FindMaximum(int32 & OutChannelIdx,int32 & OutFrameIdx,float & OutMaximumValue,const FFrameAttribute & In)
```

AST · строки 2889–2896

```
2895 Возвращает Private::FindMaximum(OutChannelIdx, OutFrameIdx, OutMaximumValue, In.GetAttributeData())
```

<a id="sym-254143"></a>

## UE::Learning::FrameAttribute::Select

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2898 · function

```
void UE::Learning::FrameAttribute::Select(FFrameAttribute & Out,const FFrameAttribute & Cond,const FFrameAttribute & True,const FFrameAttribute & False)
```

AST · строки 2898–2929

```
2900 Вызывает check(Cond.GetChannelNum() == 1)
2901 Вызывает check(True.GetChannelNum() == False.GetChannelNum())
2903 Объявляет — const int32 ChannelNum = True.GetChannelNum();
2905 Вызывает NaryOp(Out, ChannelNum, { (ConstFrameAttributePtr)&Cond, (ConstFrameAttributePtr)&True, (ConstFrameAttributePtr)&False }, [ChannelNum]( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Select( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(ChannelIdx, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(ChannelIdx, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254144"></a>

## UE::Learning::FrameAttribute::Select::__anon377f79440202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2913 · function

```
UE::Learning::FrameAttribute::Select::__anon377f79440202( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 2913–2928

```
2908 Захват лямбды — [ChannelNum]
2915 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
2917   Объявляет — const int32 RangeNum = RangeLengths.Num();
2919   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
2921     Вызывает Private::Select( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(ChannelIdx, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(ChannelIdx, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254145"></a>

## UE::Learning::FrameAttribute::Zeros

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2931 · function

```
void UE::Learning::FrameAttribute::Zeros(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const int32 ChannelNum)
```

AST · строки 2931–2936

```
2933 Записывает в Out.FrameRangeSet значение FrameRangeSet
2934 Вызывает Out.AttributeData.SetNumUninitialized({ ChannelNum, FrameRangeSet.GetTotalFrameNum() })
2935 Вызывает Private::Zero(Out.AttributeData.Flatten())
```

<a id="sym-254146"></a>

## UE::Learning::FrameAttribute::Ones

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2938 · function

```
void UE::Learning::FrameAttribute::Ones(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const int32 ChannelNum)
```

AST · строки 2938–2943

```
2940 Записывает в Out.FrameRangeSet значение FrameRangeSet
2941 Вызывает Out.AttributeData.SetNumUninitialized({ ChannelNum, FrameRangeSet.GetTotalFrameNum() })
2942 Вызывает Private::Set(Out.AttributeData.Flatten(), 1.0f)
```

<a id="sym-254147"></a>

## UE::Learning::FrameAttribute::Fill

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2945 · function

```
void UE::Learning::FrameAttribute::Fill(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const TLearningArrayView<1,const float> Values)
```

AST · строки 2945–2955

```
2947 Объявляет — const int32 ChannelNum = Values.Num();
2949 Записывает в Out.FrameRangeSet значение FrameRangeSet
2950 Вызывает Out.AttributeData.SetNumUninitialized({ ChannelNum, FrameRangeSet.GetTotalFrameNum() })
2951 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
2953   Вызывает Private::Set(Out.AttributeData[ChannelIdx], Values[ChannelIdx])
```

<a id="sym-254148"></a>

## UE::Learning::FrameAttribute::Add

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2957 · function

```
void UE::Learning::FrameAttribute::Add(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 2957–2996

```
2959 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
2961 Если (FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet))
2963   Записывает в Out.FrameRangeSet значение Lhs.FrameRangeSet
2964   Вызывает Out.AttributeData.SetNumUninitialized({ Lhs.GetChannelNum(), Lhs.GetTotalFrameNum() })
2966   Вызывает Private::Add( Out.GetAttributeData().Flatten(), Lhs.GetAttributeData().Flatten(), Rhs.GetAttributeData().Flatten())
2971   Завершает вызов без значения
2974 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Add( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254149"></a>

## UE::Learning::FrameAttribute::Add::__anon377f79440302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2981 · function

```
UE::Learning::FrameAttribute::Add::__anon377f79440302( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 2981–2995

```
2974 Захват лямбды — []
2983 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
2984 Объявляет — const int32 RangeNum = RangeLengths.Num();
2985 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
2987   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
2989     Вызывает Private::Add( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254150"></a>

## UE::Learning::FrameAttribute::Sub

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 2998 · function

```
void UE::Learning::FrameAttribute::Sub(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 2998–3037

```
3000 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
3002 Если (FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet))
3004   Записывает в Out.FrameRangeSet значение Lhs.FrameRangeSet
3005   Вызывает Out.AttributeData.SetNumUninitialized({ Lhs.GetChannelNum(), Lhs.GetTotalFrameNum() })
3007   Вызывает Private::Sub( Out.GetAttributeData().Flatten(), Lhs.GetAttributeData().Flatten(), Rhs.GetAttributeData().Flatten())
3012   Завершает вызов без значения
3015 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Sub( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254151"></a>

## UE::Learning::FrameAttribute::Sub::__anon377f79440402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3022 · function

```
UE::Learning::FrameAttribute::Sub::__anon377f79440402( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3022–3036

```
3015 Захват лямбды — []
3024 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3025 Объявляет — const int32 RangeNum = RangeLengths.Num();
3026 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3028   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3030     Вызывает Private::Sub( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254152"></a>

## UE::Learning::FrameAttribute::Mul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3039 · function

```
void UE::Learning::FrameAttribute::Mul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3039–3078

```
3041 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
3043 Если (FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet))
3045   Записывает в Out.FrameRangeSet значение Lhs.FrameRangeSet
3046   Вызывает Out.AttributeData.SetNumUninitialized({ Lhs.GetChannelNum(), Lhs.GetTotalFrameNum() })
3048   Вызывает Private::Mul( Out.GetAttributeData().Flatten(), Lhs.GetAttributeData().Flatten(), Rhs.GetAttributeData().Flatten())
3053   Завершает вызов без значения
3056 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Mul( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254153"></a>

## UE::Learning::FrameAttribute::Mul::__anon377f79440502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3063 · function

```
UE::Learning::FrameAttribute::Mul::__anon377f79440502( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3063–3077

```
3056 Захват лямбды — []
3065 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3066 Объявляет — const int32 RangeNum = RangeLengths.Num();
3067 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3069   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3071     Вызывает Private::Mul( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254154"></a>

## UE::Learning::FrameAttribute::Div

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3080 · function

```
void UE::Learning::FrameAttribute::Div(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3080–3119

```
3082 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
3084 Если (FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet))
3086   Записывает в Out.FrameRangeSet значение Lhs.FrameRangeSet
3087   Вызывает Out.AttributeData.SetNumUninitialized({ Lhs.GetChannelNum(), Lhs.GetTotalFrameNum() })
3089   Вызывает Private::Div( Out.GetAttributeData().Flatten(), Lhs.GetAttributeData().Flatten(), Rhs.GetAttributeData().Flatten())
3094   Завершает вызов без значения
3097 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Div( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254155"></a>

## UE::Learning::FrameAttribute::Div::__anon377f79440602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3104 · function

```
UE::Learning::FrameAttribute::Div::__anon377f79440602( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3104–3118

```
3097 Захват лямбды — []
3106 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3107 Объявляет — const int32 RangeNum = RangeLengths.Num();
3108 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3110   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3112     Вызывает Private::Div( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254156"></a>

## UE::Learning::FrameAttribute::Max

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3122 · function

```
void UE::Learning::FrameAttribute::Max(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3122–3161

```
3124 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
3126 Если (FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet))
3128   Записывает в Out.FrameRangeSet значение Lhs.FrameRangeSet
3129   Вызывает Out.AttributeData.SetNumUninitialized({ Lhs.GetChannelNum(), Lhs.GetTotalFrameNum() })
3131   Вызывает Private::Max( Out.GetAttributeData().Flatten(), Lhs.GetAttributeData().Flatten(), Rhs.GetAttributeData().Flatten())
3136   Завершает вызов без значения
3139 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Max( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254157"></a>

## UE::Learning::FrameAttribute::Max::__anon377f79440702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3146 · function

```
UE::Learning::FrameAttribute::Max::__anon377f79440702( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3146–3160

```
3139 Захват лямбды — []
3148 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3149 Объявляет — const int32 RangeNum = RangeLengths.Num();
3150 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3152   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3154     Вызывает Private::Max( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254158"></a>

## UE::Learning::FrameAttribute::Min

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3163 · function

```
void UE::Learning::FrameAttribute::Min(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3163–3202

```
3165 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
3167 Если (FrameRangeSet::Equal(Lhs.FrameRangeSet, Rhs.FrameRangeSet))
3169   Записывает в Out.FrameRangeSet значение Lhs.FrameRangeSet
3170   Вызывает Out.AttributeData.SetNumUninitialized({ Lhs.GetChannelNum(), Lhs.GetTotalFrameNum() })
3172   Вызывает Private::Min( Out.GetAttributeData().Flatten(), Lhs.GetAttributeData().Flatten(), Rhs.GetAttributeData().Flatten())
3177   Завершает вызов без значения
3180 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Min( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254159"></a>

## UE::Learning::FrameAttribute::Min::__anon377f79440802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3187 · function

```
UE::Learning::FrameAttribute::Min::__anon377f79440802( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3187–3201

```
3180 Захват лямбды — []
3189 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3190 Объявляет — const int32 RangeNum = RangeLengths.Num();
3191 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3193   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3195     Вызывает Private::Min( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254160"></a>

## UE::Learning::FrameAttribute::Dot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3204 · function

```
void UE::Learning::FrameAttribute::Dot(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3204–3233

```
3206 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
3208 Вызывает BinaryOp(Out, 1, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::Zero(Out.GetAttributeData().Flatten()); const int32 ChannelNum = Lhs.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Dot( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254161"></a>

## UE::Learning::FrameAttribute::Dot::__anon377f79440902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3215 · function

```
UE::Learning::FrameAttribute::Dot::__anon377f79440902( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3215–3232

```
3208 Захват лямбды — []
3217 Вызывает Private::Zero(Out.GetAttributeData().Flatten())
3219 Объявляет — const int32 ChannelNum = Lhs.GetChannelNum();
3220 Объявляет — const int32 RangeNum = RangeLengths.Num();
3222 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3224   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3226     Вызывает Private::Dot( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254162"></a>

## UE::Learning::FrameAttribute::Cross

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3235 · function

```
void UE::Learning::FrameAttribute::Cross(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3235–3265

```
3237 Вызывает check(Lhs.GetChannelNum() == 3)
3238 Вызывает check(Rhs.GetChannelNum() == 3)
3240 Вызывает BinaryOp(Out, 3, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Cross( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254163"></a>

## UE::Learning::FrameAttribute::Cross::__anon377f79440a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3247 · function

```
UE::Learning::FrameAttribute::Cross::__anon377f79440a02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3247–3264

```
3240 Захват лямбды — []
3249 Объявляет — const int32 RangeNum = RangeLengths.Num();
3251 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3253   Вызывает Private::Cross( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254164"></a>

## UE::Learning::FrameAttribute::Copy

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3267 · function

```
void UE::Learning::FrameAttribute::Copy(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3267–3277

```
3269 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::Copy(Out.AttributeData.Flatten(), In.AttributeData.Flatten()); })
```

<a id="sym-254165"></a>

## UE::Learning::FrameAttribute::Copy::__anon377f79440b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3273 · function

```
UE::Learning::FrameAttribute::Copy::__anon377f79440b02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3273–3276

```
3269 Захват лямбды — []
3275 Вызывает Private::Copy(Out.AttributeData.Flatten(), In.AttributeData.Flatten())
```

<a id="sym-254166"></a>

## UE::Learning::FrameAttribute::Repeat

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3279 · function

```
void UE::Learning::FrameAttribute::Repeat(FFrameAttribute & Out,const int32 ChannelNum,const FFrameAttribute & In)
```

AST · строки 3279–3295

```
3281 Вызывает check(In.GetChannelNum() == 1)
3282 Вызывает check(ChannelNum > 0)
3284 Вызывает UnaryOp(Out, ChannelNum, In, [ChannelNum]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Copy(Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(0)); } })
```

<a id="sym-254167"></a>

## UE::Learning::FrameAttribute::Repeat::__anon377f79440c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3288 · function

```
UE::Learning::FrameAttribute::Repeat::__anon377f79440c02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3288–3294

```
3284 Захват лямбды — [ChannelNum]
3290 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3292   Вызывает Private::Copy(Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(0))
```

<a id="sym-254168"></a>

## UE::Learning::FrameAttribute::Neg

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3297 · function

```
void UE::Learning::FrameAttribute::Neg(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3297–3314

```
3299 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Neg( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254169"></a>

## UE::Learning::FrameAttribute::Neg::__anon377f79440d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3303 · function

```
UE::Learning::FrameAttribute::Neg::__anon377f79440d02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3303–3313

```
3299 Захват лямбды — []
3305 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3307 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3309   Вызывает Private::Neg( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254170"></a>

## UE::Learning::FrameAttribute::Inv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3316 · function

```
void UE::Learning::FrameAttribute::Inv(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3316–3333

```
3318 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Inv( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254171"></a>

## UE::Learning::FrameAttribute::Inv::__anon377f79440e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3322 · function

```
UE::Learning::FrameAttribute::Inv::__anon377f79440e02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3322–3332

```
3318 Захват лямбды — []
3324 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3326 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3328   Вызывает Private::Inv( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254172"></a>

## UE::Learning::FrameAttribute::Abs

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3335 · function

```
void UE::Learning::FrameAttribute::Abs(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3335–3352

```
3337 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Abs( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254173"></a>

## UE::Learning::FrameAttribute::Abs::__anon377f79440f02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3341 · function

```
UE::Learning::FrameAttribute::Abs::__anon377f79440f02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3341–3351

```
3337 Захват лямбды — []
3343 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3345 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3347   Вызывает Private::Abs( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254174"></a>

## UE::Learning::FrameAttribute::Log

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3354 · function

```
void UE::Learning::FrameAttribute::Log(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3354–3371

```
3356 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Log( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254175"></a>

## UE::Learning::FrameAttribute::Log::__anon377f79441002

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3360 · function

```
UE::Learning::FrameAttribute::Log::__anon377f79441002( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3360–3370

```
3356 Захват лямбды — []
3362 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3364 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3366   Вызывает Private::Log( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254176"></a>

## UE::Learning::FrameAttribute::Exp

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3373 · function

```
void UE::Learning::FrameAttribute::Exp(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3373–3390

```
3375 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Exp( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254177"></a>

## UE::Learning::FrameAttribute::Exp::__anon377f79441102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3379 · function

```
UE::Learning::FrameAttribute::Exp::__anon377f79441102( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3379–3389

```
3375 Захват лямбды — []
3381 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3383 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3385   Вызывает Private::Exp( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254178"></a>

## UE::Learning::FrameAttribute::Sqrt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3392 · function

```
void UE::Learning::FrameAttribute::Sqrt(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3392–3409

```
3394 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Sqrt( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254179"></a>

## UE::Learning::FrameAttribute::Sqrt::__anon377f79441202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3398 · function

```
UE::Learning::FrameAttribute::Sqrt::__anon377f79441202( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3398–3408

```
3394 Захват лямбды — []
3400 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3402 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3404   Вызывает Private::Sqrt( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254180"></a>

## UE::Learning::FrameAttribute::Sin

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3411 · function

```
void UE::Learning::FrameAttribute::Sin(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3411–3428

```
3413 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Sin( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254181"></a>

## UE::Learning::FrameAttribute::Sin::__anon377f79441302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3417 · function

```
UE::Learning::FrameAttribute::Sin::__anon377f79441302( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3417–3427

```
3413 Захват лямбды — []
3419 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3421 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3423   Вызывает Private::Sin( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254182"></a>

## UE::Learning::FrameAttribute::Cos

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3430 · function

```
void UE::Learning::FrameAttribute::Cos(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3430–3447

```
3432 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Cos( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254183"></a>

## UE::Learning::FrameAttribute::Cos::__anon377f79441402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3436 · function

```
UE::Learning::FrameAttribute::Cos::__anon377f79441402( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3436–3446

```
3432 Захват лямбды — []
3438 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3440 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3442   Вызывает Private::Cos( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254184"></a>

## UE::Learning::FrameAttribute::Atan2

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3449 · function

```
void UE::Learning::FrameAttribute::Atan2(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3449–3473

```
3451 Вызывает check(Lhs.GetChannelNum() == 1)
3452 Вызывает check(Rhs.GetChannelNum() == 1)
3454 Вызывает BinaryOp(Out, 1, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Atan2( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254185"></a>

## UE::Learning::FrameAttribute::Atan2::__anon377f79441502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3461 · function

```
UE::Learning::FrameAttribute::Atan2::__anon377f79441502( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3461–3472

```
3454 Захват лямбды — []
3463 Объявляет — const int32 RangeNum = RangeLengths.Num();
3465 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3467   Вызывает Private::Atan2( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254186"></a>

## UE::Learning::FrameAttribute::NegInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3475 · function

```
void UE::Learning::FrameAttribute::NegInplace(FFrameAttribute & InOut)
```

AST · строки 3475–3490

```
3477 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::NegInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254187"></a>

## UE::Learning::FrameAttribute::NegInplace::__anon377f79441602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3480 · function

```
UE::Learning::FrameAttribute::NegInplace::__anon377f79441602( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3480–3489

```
3477 Захват лямбды — []
3482 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3484 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3486   Вызывает Private::NegInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254188"></a>

## UE::Learning::FrameAttribute::RepeatFirstRangeEntryInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3492 · function

```
void UE::Learning::FrameAttribute::RepeatFirstRangeEntryInplace(FFrameAttribute & InOut)
```

AST · строки 3492–3509

```
3494 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::RepeatFirstRangeEntryInplace( InOut.GetChannelAttributeData(ChannelIdx), RangeOffsets, RangeLengths); } })
```

<a id="sym-254189"></a>

## UE::Learning::FrameAttribute::RepeatFirstRangeEntryInplace::__anon377f79441702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3497 · function

```
UE::Learning::FrameAttribute::RepeatFirstRangeEntryInplace::__anon377f79441702( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3497–3508

```
3494 Захват лямбды — []
3499 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3501 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3503   Вызывает Private::RepeatFirstRangeEntryInplace( InOut.GetChannelAttributeData(ChannelIdx), RangeOffsets, RangeLengths)
```

<a id="sym-254190"></a>

## UE::Learning::FrameAttribute::InvInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3511 · function

```
void UE::Learning::FrameAttribute::InvInplace(FFrameAttribute & InOut)
```

AST · строки 3511–3526

```
3513 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::InvInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254191"></a>

## UE::Learning::FrameAttribute::InvInplace::__anon377f79441802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3516 · function

```
UE::Learning::FrameAttribute::InvInplace::__anon377f79441802( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3516–3525

```
3513 Захват лямбды — []
3518 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3520 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3522   Вызывает Private::InvInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254192"></a>

## UE::Learning::FrameAttribute::AbsInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3528 · function

```
void UE::Learning::FrameAttribute::AbsInplace(FFrameAttribute & InOut)
```

AST · строки 3528–3543

```
3530 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::AbsInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254193"></a>

## UE::Learning::FrameAttribute::AbsInplace::__anon377f79441902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3533 · function

```
UE::Learning::FrameAttribute::AbsInplace::__anon377f79441902( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3533–3542

```
3530 Захват лямбды — []
3535 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3537 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3539   Вызывает Private::AbsInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254194"></a>

## UE::Learning::FrameAttribute::LogInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3545 · function

```
void UE::Learning::FrameAttribute::LogInplace(FFrameAttribute & InOut)
```

AST · строки 3545–3560

```
3547 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::LogInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254195"></a>

## UE::Learning::FrameAttribute::LogInplace::__anon377f79441a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3550 · function

```
UE::Learning::FrameAttribute::LogInplace::__anon377f79441a02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3550–3559

```
3547 Захват лямбды — []
3552 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3554 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3556   Вызывает Private::LogInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254196"></a>

## UE::Learning::FrameAttribute::ExpInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3562 · function

```
void UE::Learning::FrameAttribute::ExpInplace(FFrameAttribute & InOut)
```

AST · строки 3562–3577

```
3564 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ExpInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254197"></a>

## UE::Learning::FrameAttribute::ExpInplace::__anon377f79441b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3567 · function

```
UE::Learning::FrameAttribute::ExpInplace::__anon377f79441b02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3567–3576

```
3564 Захват лямбды — []
3569 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3571 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3573   Вызывает Private::ExpInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254198"></a>

## UE::Learning::FrameAttribute::SqrtInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3579 · function

```
void UE::Learning::FrameAttribute::SqrtInplace(FFrameAttribute & InOut)
```

AST · строки 3579–3594

```
3581 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::SqrtInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254199"></a>

## UE::Learning::FrameAttribute::SqrtInplace::__anon377f79441c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3584 · function

```
UE::Learning::FrameAttribute::SqrtInplace::__anon377f79441c02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3584–3593

```
3581 Захват лямбды — []
3586 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3588 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3590   Вызывает Private::SqrtInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254200"></a>

## UE::Learning::FrameAttribute::ApproxAcosInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3596 · function

```
void UE::Learning::FrameAttribute::ApproxAcosInplace(FFrameAttribute & InOut)
```

AST · строки 3596–3611

```
3598 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ApproxAcosInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254201"></a>

## UE::Learning::FrameAttribute::ApproxAcosInplace::__anon377f79441d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3601 · function

```
UE::Learning::FrameAttribute::ApproxAcosInplace::__anon377f79441d02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3601–3610

```
3598 Захват лямбды — []
3603 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3605 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3607   Вызывает Private::ApproxAcosInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254202"></a>

## UE::Learning::FrameAttribute::NormalizeInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3613 · function

```
void UE::Learning::FrameAttribute::NormalizeInplace(FFrameAttribute & InOut)
```

AST · строки 3613–3623

```
3615 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::NormalizeInplace(InOut.GetAttributeData()); })
```

<a id="sym-254203"></a>

## UE::Learning::FrameAttribute::NormalizeInplace::__anon377f79441e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3618 · function

```
UE::Learning::FrameAttribute::NormalizeInplace::__anon377f79441e02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3618–3622

```
3615 Захват лямбды — []
3620 Вызывает Private::NormalizeInplace(InOut.GetAttributeData())
```

<a id="sym-254204"></a>

## UE::Learning::FrameAttribute::Length

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3625 · function

```
void UE::Learning::FrameAttribute::Length(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3625–3646

```
3627 Вызывает UnaryOp(Out, 1, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); Private::Zero(Out.GetAttributeData().Flatten()); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::LengthSquared( Out.GetChannelAttributeData(0), In.GetChannelAttributeData(ChannelIdx)); } Private::SqrtInplace(Out.GetChannelAttributeData(0)); })
```

<a id="sym-254205"></a>

## UE::Learning::FrameAttribute::Length::__anon377f79441f02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3631 · function

```
UE::Learning::FrameAttribute::Length::__anon377f79441f02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3631–3645

```
3627 Захват лямбды — []
3633 Объявляет — const int32 ChannelNum = In.GetChannelNum();
3635 Вызывает Private::Zero(Out.GetAttributeData().Flatten())
3637 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3639   Вызывает Private::LengthSquared( Out.GetChannelAttributeData(0), In.GetChannelAttributeData(ChannelIdx))
3644 Вызывает Private::SqrtInplace(Out.GetChannelAttributeData(0))
```

<a id="sym-254206"></a>

## UE::Learning::FrameAttribute::Normalize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3648 · function

```
void UE::Learning::FrameAttribute::Normalize(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 3648–3659

```
3650 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::Normalize(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254207"></a>

## UE::Learning::FrameAttribute::Normalize::__anon377f79442002

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3654 · function

```
UE::Learning::FrameAttribute::Normalize::__anon377f79442002( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3654–3658

```
3650 Захват лямбды — []
3656 Вызывает Private::Normalize(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254208"></a>

## UE::Learning::FrameAttribute::Index

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3661 · function

```
void UE::Learning::FrameAttribute::Index(FFrameAttribute & Out,const FFrameAttribute & In,const int32 ChannelIdx)
```

AST · строки 3661–3675

```
3663 Вызывает check(ChannelIdx >= 0)
3664 Вызывает check(ChannelIdx < In.GetChannelNum())
3666 Вызывает UnaryOp(Out, 1, In, [ChannelIdx]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::Copy(Out.GetChannelAttributeData(0), In.GetChannelAttributeData(ChannelIdx)); })
```

<a id="sym-254209"></a>

## UE::Learning::FrameAttribute::Index::__anon377f79442102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3670 · function

```
UE::Learning::FrameAttribute::Index::__anon377f79442102( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3670–3674

```
3666 Захват лямбды — [ChannelIdx]
3672 Вызывает Private::Copy(Out.GetChannelAttributeData(0), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254210"></a>

## UE::Learning::FrameAttribute::Slice

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3677 · function

```
void UE::Learning::FrameAttribute::Slice(FFrameAttribute & Out,const FFrameAttribute & In,const int32 StartChannelIdx,const int32 ChannelNum)
```

AST · строки 3677–3695

```
3679 Вызывает check(StartChannelIdx >= 0)
3680 Вызывает check(StartChannelIdx + ChannelNum <= In.GetChannelNum())
3682 Вызывает UnaryOp(Out, ChannelNum, In, [StartChannelIdx, ChannelNum]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { check(Out.GetChannelNum() == ChannelNum); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Copy(Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx + StartChannelIdx)); } })
```

<a id="sym-254211"></a>

## UE::Learning::FrameAttribute::Slice::__anon377f79442202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3686 · function

```
UE::Learning::FrameAttribute::Slice::__anon377f79442202( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3686–3694

```
3682 Захват лямбды — [StartChannelIdx, ChannelNum]
3688 Вызывает check(Out.GetChannelNum() == ChannelNum)
3689 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3691   Вызывает Private::Copy(Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx + StartChannelIdx))
```

<a id="sym-254212"></a>

## UE::Learning::FrameAttribute::AddConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3697 · function

```
void UE::Learning::FrameAttribute::AddConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3697–3717

```
3699 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
3701 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::AddConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254213"></a>

## UE::Learning::FrameAttribute::AddConstant::__anon377f79442302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3705 · function

```
UE::Learning::FrameAttribute::AddConstant::__anon377f79442302( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3705–3716

```
3701 Захват лямбды — [Rhs]
3707 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3709 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3711   Вызывает Private::AddConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254214"></a>

## UE::Learning::FrameAttribute::SubConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3719 · function

```
void UE::Learning::FrameAttribute::SubConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3719–3739

```
3721 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
3723 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::SubConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254215"></a>

## UE::Learning::FrameAttribute::SubConstant::__anon377f79442402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3727 · function

```
UE::Learning::FrameAttribute::SubConstant::__anon377f79442402( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3727–3738

```
3723 Захват лямбды — [Rhs]
3729 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3731 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3733   Вызывает Private::SubConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254216"></a>

## UE::Learning::FrameAttribute::MulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3741 · function

```
void UE::Learning::FrameAttribute::MulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3741–3761

```
3743 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
3745 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::MulConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254217"></a>

## UE::Learning::FrameAttribute::MulConstant::__anon377f79442502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3749 · function

```
UE::Learning::FrameAttribute::MulConstant::__anon377f79442502( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3749–3760

```
3745 Захват лямбды — [Rhs]
3751 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3753 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3755   Вызывает Private::MulConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254218"></a>

## UE::Learning::FrameAttribute::DivConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3763 · function

```
void UE::Learning::FrameAttribute::DivConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3763–3783

```
3765 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
3767 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::DivConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254219"></a>

## UE::Learning::FrameAttribute::DivConstant::__anon377f79442602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3771 · function

```
UE::Learning::FrameAttribute::DivConstant::__anon377f79442602( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3771–3782

```
3767 Захват лямбды — [Rhs]
3773 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3775 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3777   Вызывает Private::DivConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254220"></a>

## UE::Learning::FrameAttribute::MaxConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3785 · function

```
void UE::Learning::FrameAttribute::MaxConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3785–3805

```
3787 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
3789 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::MaxConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254221"></a>

## UE::Learning::FrameAttribute::MaxConstant::__anon377f79442702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3793 · function

```
UE::Learning::FrameAttribute::MaxConstant::__anon377f79442702( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3793–3804

```
3789 Захват лямбды — [Rhs]
3795 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3797 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3799   Вызывает Private::MaxConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254222"></a>

## UE::Learning::FrameAttribute::MinConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3807 · function

```
void UE::Learning::FrameAttribute::MinConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3807–3827

```
3809 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
3811 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::MinConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254223"></a>

## UE::Learning::FrameAttribute::MinConstant::__anon377f79442802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3815 · function

```
UE::Learning::FrameAttribute::MinConstant::__anon377f79442802( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3815–3826

```
3811 Захват лямбды — [Rhs]
3817 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3819 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3821   Вызывает Private::MinConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254224"></a>

## UE::Learning::FrameAttribute::ConstantAdd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3829 · function

```
void UE::Learning::FrameAttribute::ConstantAdd(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

Возвращает результат AddConstant с аргументами Out, Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3829–3833

```
3832 Возвращает AddConstant(Out, Rhs, Lhs)
```

<a id="sym-254225"></a>

## UE::Learning::FrameAttribute::ConstantSub

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3835 · function

```
void UE::Learning::FrameAttribute::ConstantSub(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3835–3855

```
3837 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
3839 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantSub( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254226"></a>

## UE::Learning::FrameAttribute::ConstantSub::__anon377f79442902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3843 · function

```
UE::Learning::FrameAttribute::ConstantSub::__anon377f79442902( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3843–3854

```
3839 Захват лямбды — [Lhs]
3845 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3847 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3849   Вызывает Private::ConstantSub( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254227"></a>

## UE::Learning::FrameAttribute::ConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3857 · function

```
void UE::Learning::FrameAttribute::ConstantMul(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

Возвращает результат MulConstant с аргументами Out, Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3857–3861

```
3860 Возвращает MulConstant(Out, Rhs, Lhs)
```

<a id="sym-254228"></a>

## UE::Learning::FrameAttribute::ConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3863 · function

```
void UE::Learning::FrameAttribute::ConstantDiv(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3863–3883

```
3865 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
3867 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantDiv( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254229"></a>

## UE::Learning::FrameAttribute::ConstantDiv::__anon377f79442a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3871 · function

```
UE::Learning::FrameAttribute::ConstantDiv::__anon377f79442a02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3871–3882

```
3867 Захват лямбды — [Lhs]
3873 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
3875 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3877   Вызывает Private::ConstantDiv( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254230"></a>

## UE::Learning::FrameAttribute::ConstantMax

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3885 · function

```
void UE::Learning::FrameAttribute::ConstantMax(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

Возвращает результат MaxConstant с аргументами Out, Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3885–3889

```
3888 Возвращает MaxConstant(Out, Rhs, Lhs)
```

<a id="sym-254231"></a>

## UE::Learning::FrameAttribute::ConstantMin

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3891 · function

```
void UE::Learning::FrameAttribute::ConstantMin(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

Возвращает результат MinConstant с аргументами Out, Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3891–3895

```
3894 Возвращает MinConstant(Out, Rhs, Lhs)
```

<a id="sym-254232"></a>

## UE::Learning::FrameAttribute::ConstantDot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3897 · function

```
void UE::Learning::FrameAttribute::ConstantDot(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3897–3919

```
3899 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
3901 Вызывает UnaryOp(Out, 1, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); Private::Zero(Out.GetAttributeData().Flatten()); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantDot( Out.GetChannelAttributeData(0), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254233"></a>

## UE::Learning::FrameAttribute::ConstantDot::__anon377f79442b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3905 · function

```
UE::Learning::FrameAttribute::ConstantDot::__anon377f79442b02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3905–3918

```
3901 Захват лямбды — [Lhs]
3907 Объявляет — const int32 ChannelNum = In.GetChannelNum();
3909 Вызывает Private::Zero(Out.GetAttributeData().Flatten())
3911 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3913   Вызывает Private::ConstantDot( Out.GetChannelAttributeData(0), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254234"></a>

## UE::Learning::FrameAttribute::ConstantSquaredDist

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3921 · function

```
void UE::Learning::FrameAttribute::ConstantSquaredDist(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3921–3943

```
3923 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
3925 Вызывает UnaryOp(Out, 1, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); Private::Zero(Out.GetAttributeData().Flatten()); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantDistSquared( Out.GetChannelAttributeData(0), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254235"></a>

## UE::Learning::FrameAttribute::ConstantSquaredDist::__anon377f79442c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3929 · function

```
UE::Learning::FrameAttribute::ConstantSquaredDist::__anon377f79442c02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3929–3942

```
3925 Захват лямбды — [Lhs]
3931 Объявляет — const int32 ChannelNum = In.GetChannelNum();
3933 Вызывает Private::Zero(Out.GetAttributeData().Flatten())
3935 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3937   Вызывает Private::ConstantDistSquared( Out.GetChannelAttributeData(0), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254236"></a>

## UE::Learning::FrameAttribute::ConstantDist

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3945 · function

```
void UE::Learning::FrameAttribute::ConstantDist(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 3945–3969

```
3947 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
3949 Вызывает UnaryOp(Out, 1, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); Private::Zero(Out.GetAttributeData().Flatten()); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantDistSquared( Out.GetChannelAttributeData(0), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } Private::SqrtInplace(Out.GetChannelAttributeData(0)); })
```

<a id="sym-254237"></a>

## UE::Learning::FrameAttribute::ConstantDist::__anon377f79442d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3953 · function

```
UE::Learning::FrameAttribute::ConstantDist::__anon377f79442d02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3953–3968

```
3949 Захват лямбды — [Lhs]
3955 Объявляет — const int32 ChannelNum = In.GetChannelNum();
3957 Вызывает Private::Zero(Out.GetAttributeData().Flatten())
3959 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3961   Вызывает Private::ConstantDistSquared( Out.GetChannelAttributeData(0), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
3967 Вызывает Private::SqrtInplace(Out.GetChannelAttributeData(0))
```

<a id="sym-254238"></a>

## UE::Learning::FrameAttribute::AddConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3971 · function

```
void UE::Learning::FrameAttribute::AddConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3971–3989

```
3973 Вызывает check(InOut.GetChannelNum() == Rhs.Num())
3975 Вызывает InplaceOp(InOut, [Rhs]( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::AddConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254239"></a>

## UE::Learning::FrameAttribute::AddConstantInplace::__anon377f79442e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3978 · function

```
UE::Learning::FrameAttribute::AddConstantInplace::__anon377f79442e02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3978–3988

```
3975 Захват лямбды — [Rhs]
3980 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
3982 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
3984   Вызывает Private::AddConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254240"></a>

## UE::Learning::FrameAttribute::SubConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3991 · function

```
void UE::Learning::FrameAttribute::SubConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 3991–4009

```
3993 Вызывает check(InOut.GetChannelNum() == Rhs.Num())
3995 Вызывает InplaceOp(InOut, [Rhs]( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::SubConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254241"></a>

## UE::Learning::FrameAttribute::SubConstantInplace::__anon377f79442f02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 3998 · function

```
UE::Learning::FrameAttribute::SubConstantInplace::__anon377f79442f02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 3998–4008

```
3995 Захват лямбды — [Rhs]
4000 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
4002 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4004   Вызывает Private::SubConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254242"></a>

## UE::Learning::FrameAttribute::MulConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4011 · function

```
void UE::Learning::FrameAttribute::MulConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4011–4029

```
4013 Вызывает check(InOut.GetChannelNum() == Rhs.Num())
4015 Вызывает InplaceOp(InOut, [Rhs]( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::MulConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254243"></a>

## UE::Learning::FrameAttribute::MulConstantInplace::__anon377f79443002

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4018 · function

```
UE::Learning::FrameAttribute::MulConstantInplace::__anon377f79443002( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4018–4028

```
4015 Захват лямбды — [Rhs]
4020 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
4022 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4024   Вызывает Private::MulConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254244"></a>

## UE::Learning::FrameAttribute::DivConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4031 · function

```
void UE::Learning::FrameAttribute::DivConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4031–4049

```
4033 Вызывает check(InOut.GetChannelNum() == Rhs.Num())
4035 Вызывает InplaceOp(InOut, [Rhs]( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::DivConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254245"></a>

## UE::Learning::FrameAttribute::DivConstantInplace::__anon377f79443102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4038 · function

```
UE::Learning::FrameAttribute::DivConstantInplace::__anon377f79443102( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4038–4048

```
4035 Захват лямбды — [Rhs]
4040 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
4042 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4044   Вызывает Private::DivConstantInplace( InOut.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254246"></a>

## UE::Learning::FrameAttribute::Sum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4051 · function

```
void UE::Learning::FrameAttribute::Sum(FFrameAttribute & Out,const TArrayView<const ConstFrameAttributePtr> Inputs)
```

AST · строки 4051–4073

```
4053 Объявляет — const int32 InputNum = Inputs.Num();
4055 Если (InputNum == 0)
4057   Вызывает Out.Empty()
4059 Иначе
4059   Если (InputNum == 1)
4061     Записывает в Out значение *Inputs[0]
4063   Иначе
4065     Объявляет — FFrameAttribute Tmp = *Inputs[0];
4067     Цикл — for (int32 InputIdx = 1; InputIdx < InputNum; InputIdx++)
4069       Вызывает Add(Out, Tmp, *Inputs[InputIdx])
4070       Записывает в Tmp значение Out
```

<a id="sym-254247"></a>

## UE::Learning::FrameAttribute::Prod

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4075 · function

```
void UE::Learning::FrameAttribute::Prod(FFrameAttribute & Out,const TArrayView<const ConstFrameAttributePtr> Inputs)
```

AST · строки 4075–4097

```
4077 Объявляет — const int32 InputNum = Inputs.Num();
4079 Если (InputNum == 0)
4081   Вызывает Out.Empty()
4083 Иначе
4083   Если (InputNum == 1)
4085     Записывает в Out значение *Inputs[0]
4087   Иначе
4089     Объявляет — FFrameAttribute Tmp = *Inputs[0];
4091     Цикл — for (int32 InputIdx = 1; InputIdx < InputNum; InputIdx++)
4093       Вызывает Mul(Out, Tmp, *Inputs[InputIdx])
4094       Записывает в Tmp значение Out
```

<a id="sym-254248"></a>

## UE::Learning::FrameAttribute::LogicalAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4099 · function

```
void UE::Learning::FrameAttribute::LogicalAnd(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4099–4125

```
4101 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4103 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::LogicalAnd( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254249"></a>

## UE::Learning::FrameAttribute::LogicalAnd::__anon377f79443202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4110 · function

```
UE::Learning::FrameAttribute::LogicalAnd::__anon377f79443202( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4110–4124

```
4103 Захват лямбды — []
4112 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4113 Объявляет — const int32 RangeNum = RangeLengths.Num();
4114 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4116   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4118     Вызывает Private::LogicalAnd( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254250"></a>

## UE::Learning::FrameAttribute::LogicalOr

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4127 · function

```
void UE::Learning::FrameAttribute::LogicalOr(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4127–4153

```
4129 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4131 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::LogicalOr( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254251"></a>

## UE::Learning::FrameAttribute::LogicalOr::__anon377f79443302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4138 · function

```
UE::Learning::FrameAttribute::LogicalOr::__anon377f79443302( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4138–4152

```
4131 Захват лямбды — []
4140 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4141 Объявляет — const int32 RangeNum = RangeLengths.Num();
4142 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4144   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4146     Вызывает Private::LogicalOr( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254252"></a>

## UE::Learning::FrameAttribute::LogicalNot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4155 · function

```
void UE::Learning::FrameAttribute::LogicalNot(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 4155–4172

```
4157 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::LogicalNot( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254253"></a>

## UE::Learning::FrameAttribute::LogicalNot::__anon377f79443402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4161 · function

```
UE::Learning::FrameAttribute::LogicalNot::__anon377f79443402( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4161–4171

```
4157 Захват лямбды — []
4163 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4165 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4167   Вызывает Private::LogicalNot( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254254"></a>

## UE::Learning::FrameAttribute::Gt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4174 · function

```
void UE::Learning::FrameAttribute::Gt(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4174–4200

```
4176 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4178 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Gt( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254255"></a>

## UE::Learning::FrameAttribute::Gt::__anon377f79443502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4185 · function

```
UE::Learning::FrameAttribute::Gt::__anon377f79443502( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4185–4199

```
4178 Захват лямбды — []
4187 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4188 Объявляет — const int32 RangeNum = RangeLengths.Num();
4189 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4191   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4193     Вызывает Private::Gt( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254256"></a>

## UE::Learning::FrameAttribute::Ge

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4202 · function

```
void UE::Learning::FrameAttribute::Ge(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4202–4228

```
4204 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4206 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Ge( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254257"></a>

## UE::Learning::FrameAttribute::Ge::__anon377f79443602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4213 · function

```
UE::Learning::FrameAttribute::Ge::__anon377f79443602( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4213–4227

```
4206 Захват лямбды — []
4215 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4216 Объявляет — const int32 RangeNum = RangeLengths.Num();
4217 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4219   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4221     Вызывает Private::Ge( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254258"></a>

## UE::Learning::FrameAttribute::Lt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4230 · function

```
void UE::Learning::FrameAttribute::Lt(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4230–4256

```
4232 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4234 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Lt( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254259"></a>

## UE::Learning::FrameAttribute::Lt::__anon377f79443702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4241 · function

```
UE::Learning::FrameAttribute::Lt::__anon377f79443702( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4241–4255

```
4234 Захват лямбды — []
4243 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4244 Объявляет — const int32 RangeNum = RangeLengths.Num();
4245 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4247   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4249     Вызывает Private::Lt( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254260"></a>

## UE::Learning::FrameAttribute::Le

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4258 · function

```
void UE::Learning::FrameAttribute::Le(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4258–4284

```
4260 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4262 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Le( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254261"></a>

## UE::Learning::FrameAttribute::Le::__anon377f79443802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4269 · function

```
UE::Learning::FrameAttribute::Le::__anon377f79443802( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4269–4283

```
4262 Захват лямбды — []
4271 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4272 Объявляет — const int32 RangeNum = RangeLengths.Num();
4273 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4275   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4277     Вызывает Private::Le( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254262"></a>

## UE::Learning::FrameAttribute::Eq

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4286 · function

```
void UE::Learning::FrameAttribute::Eq(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4286–4312

```
4288 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4290 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Eq( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254263"></a>

## UE::Learning::FrameAttribute::Eq::__anon377f79443902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4297 · function

```
UE::Learning::FrameAttribute::Eq::__anon377f79443902( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4297–4311

```
4290 Захват лямбды — []
4299 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4300 Объявляет — const int32 RangeNum = RangeLengths.Num();
4301 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4303   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4305     Вызывает Private::Eq( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254264"></a>

## UE::Learning::FrameAttribute::Neq

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4314 · function

```
void UE::Learning::FrameAttribute::Neq(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4314–4340

```
4316 Вызывает check(Lhs.GetChannelNum() == Rhs.GetChannelNum())
4318 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::Neq( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } } })
```

<a id="sym-254265"></a>

## UE::Learning::FrameAttribute::Neq::__anon377f79443a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4325 · function

```
UE::Learning::FrameAttribute::Neq::__anon377f79443a02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4325–4339

```
4318 Захват лямбды — []
4327 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4328 Объявляет — const int32 RangeNum = RangeLengths.Num();
4329 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4331   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4333     Вызывает Private::Neq( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254266"></a>

## UE::Learning::FrameAttribute::GtConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4342 · function

```
void UE::Learning::FrameAttribute::GtConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4342–4362

```
4344 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
4346 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::GtConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254267"></a>

## UE::Learning::FrameAttribute::GtConstant::__anon377f79443b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4350 · function

```
UE::Learning::FrameAttribute::GtConstant::__anon377f79443b02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4350–4361

```
4346 Захват лямбды — [Rhs]
4352 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4354 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4356   Вызывает Private::GtConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254268"></a>

## UE::Learning::FrameAttribute::GeConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4364 · function

```
void UE::Learning::FrameAttribute::GeConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4364–4384

```
4366 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
4368 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::GeConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254269"></a>

## UE::Learning::FrameAttribute::GeConstant::__anon377f79443c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4372 · function

```
UE::Learning::FrameAttribute::GeConstant::__anon377f79443c02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4372–4383

```
4368 Захват лямбды — [Rhs]
4374 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4376 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4378   Вызывает Private::GeConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254270"></a>

## UE::Learning::FrameAttribute::LtConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4386 · function

```
void UE::Learning::FrameAttribute::LtConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4386–4406

```
4388 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
4390 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::LtConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254271"></a>

## UE::Learning::FrameAttribute::LtConstant::__anon377f79443d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4394 · function

```
UE::Learning::FrameAttribute::LtConstant::__anon377f79443d02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4394–4405

```
4390 Захват лямбды — [Rhs]
4396 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4398 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4400   Вызывает Private::LtConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254272"></a>

## UE::Learning::FrameAttribute::LeConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4408 · function

```
void UE::Learning::FrameAttribute::LeConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4408–4428

```
4410 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
4412 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::LeConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254273"></a>

## UE::Learning::FrameAttribute::LeConstant::__anon377f79443e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4416 · function

```
UE::Learning::FrameAttribute::LeConstant::__anon377f79443e02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4416–4427

```
4412 Захват лямбды — [Rhs]
4418 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4420 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4422   Вызывает Private::LeConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254274"></a>

## UE::Learning::FrameAttribute::EqConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4430 · function

```
void UE::Learning::FrameAttribute::EqConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4430–4450

```
4432 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
4434 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::EqConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254275"></a>

## UE::Learning::FrameAttribute::EqConstant::__anon377f79443f02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4438 · function

```
UE::Learning::FrameAttribute::EqConstant::__anon377f79443f02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4438–4449

```
4434 Захват лямбды — [Rhs]
4440 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4442 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4444   Вызывает Private::EqConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254276"></a>

## UE::Learning::FrameAttribute::NeqConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4452 · function

```
void UE::Learning::FrameAttribute::NeqConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 4452–4472

```
4454 Вызывает check(Lhs.GetChannelNum() == Rhs.Num())
4456 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::NeqConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx]); } })
```

<a id="sym-254277"></a>

## UE::Learning::FrameAttribute::NeqConstant::__anon377f79444002

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4460 · function

```
UE::Learning::FrameAttribute::NeqConstant::__anon377f79444002( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4460–4471

```
4456 Захват лямбды — [Rhs]
4462 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4464 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4466   Вызывает Private::NeqConstant( Out.GetChannelAttributeData(ChannelIdx), In.GetChannelAttributeData(ChannelIdx), Rhs[ChannelIdx])
```

<a id="sym-254278"></a>

## UE::Learning::FrameAttribute::ConstantGt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4474 · function

```
void UE::Learning::FrameAttribute::ConstantGt(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4474–4494

```
4476 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
4478 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantGt( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254279"></a>

## UE::Learning::FrameAttribute::ConstantGt::__anon377f79444102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4482 · function

```
UE::Learning::FrameAttribute::ConstantGt::__anon377f79444102( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4482–4493

```
4478 Захват лямбды — [Lhs]
4484 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4486 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4488   Вызывает Private::ConstantGt( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254280"></a>

## UE::Learning::FrameAttribute::ConstantGe

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4496 · function

```
void UE::Learning::FrameAttribute::ConstantGe(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4496–4516

```
4498 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
4500 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantGe( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254281"></a>

## UE::Learning::FrameAttribute::ConstantGe::__anon377f79444202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4504 · function

```
UE::Learning::FrameAttribute::ConstantGe::__anon377f79444202( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4504–4515

```
4500 Захват лямбды — [Lhs]
4506 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4508 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4510   Вызывает Private::ConstantGe( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254282"></a>

## UE::Learning::FrameAttribute::ConstantLt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4518 · function

```
void UE::Learning::FrameAttribute::ConstantLt(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4518–4538

```
4520 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
4522 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantLt( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254283"></a>

## UE::Learning::FrameAttribute::ConstantLt::__anon377f79444302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4526 · function

```
UE::Learning::FrameAttribute::ConstantLt::__anon377f79444302( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4526–4537

```
4522 Захват лямбды — [Lhs]
4528 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4530 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4532   Вызывает Private::ConstantLt( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254284"></a>

## UE::Learning::FrameAttribute::ConstantLe

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4540 · function

```
void UE::Learning::FrameAttribute::ConstantLe(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4540–4560

```
4542 Вызывает check(Lhs.Num() == Rhs.GetChannelNum())
4544 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::ConstantLe( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254285"></a>

## UE::Learning::FrameAttribute::ConstantLe::__anon377f79444402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4548 · function

```
UE::Learning::FrameAttribute::ConstantLe::__anon377f79444402( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4548–4559

```
4544 Захват лямбды — [Lhs]
4550 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4552 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4554   Вызывает Private::ConstantLe( Out.GetChannelAttributeData(ChannelIdx), Lhs[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254286"></a>

## UE::Learning::FrameAttribute::ConstantEq

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4562 · function

```
void UE::Learning::FrameAttribute::ConstantEq(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

Возвращает результат EqConstant с аргументами Out, Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4562–4566

```
4565 Возвращает EqConstant(Out, Rhs, Lhs)
```

<a id="sym-254287"></a>

## UE::Learning::FrameAttribute::ConstantNeq

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4568 · function

```
void UE::Learning::FrameAttribute::ConstantNeq(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

Возвращает результат NeqConstant с аргументами Out, Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4568–4572

```
4571 Возвращает NeqConstant(Out, Rhs, Lhs)
```

<a id="sym-254288"></a>

## UE::Learning::FrameAttribute::FilterGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4574 · function

```
void UE::Learning::FrameAttribute::FilterGaussian(FFrameAttribute & Out,const FFrameAttribute & In,const float StdInFrames)
```

AST · строки 4574–4602

```
4576 Вызывает check(StdInFrames >= 0.0f)
4579 Объявляет — TArray<float, TInlineAllocator<128>> Kernel;
4580 Вызывает Kernel.SetNumUninitialized(FMath::RoundToInt(StdInFrames * 3.0f) * 2 + 1)
4581 Вызывает Private::GaussianKernel(Kernel, StdInFrames)
4583 Вызывает UnaryOp(Out, In.GetChannelNum(), In, [&Kernel]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::FilterWithKernel( Out.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Kernel); } } })
```

<a id="sym-254289"></a>

## UE::Learning::FrameAttribute::FilterGaussian::__anon377f79444502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4587 · function

```
UE::Learning::FrameAttribute::FilterGaussian::__anon377f79444502( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4587–4601

```
4583 Захват лямбды — [&Kernel]
4589 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4590 Объявляет — const int32 RangeNum = RangeLengths.Num();
4591 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4593   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4595     Вызывает Private::FilterWithKernel( Out.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Kernel)
```

<a id="sym-254290"></a>

## UE::Learning::FrameAttribute::FilterMajorityVote

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4604 · function

```
void UE::Learning::FrameAttribute::FilterMajorityVote(FFrameAttribute & Out,const FFrameAttribute & In,const int32 FilterWidthFrames)
```

AST · строки 4604–4627

```
4606 Вызывает check(FilterWidthFrames >= 0)
4608 Вызывает UnaryOp(Out, In.GetChannelNum(), In, [FilterWidthFrames]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::FilterMajorityVote( Out.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), FilterWidthFrames); } } })
```

<a id="sym-254291"></a>

## UE::Learning::FrameAttribute::FilterMajorityVote::__anon377f79444602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4612 · function

```
UE::Learning::FrameAttribute::FilterMajorityVote::__anon377f79444602( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4612–4626

```
4608 Захват лямбды — [FilterWidthFrames]
4614 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4615 Объявляет — const int32 RangeNum = RangeLengths.Num();
4616 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4618   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4620     Вызывает Private::FilterMajorityVote( Out.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), FilterWidthFrames)
```

<a id="sym-254292"></a>

## UE::Learning::FrameAttribute::FilterSavGol

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4629 · function

```
void UE::Learning::FrameAttribute::FilterSavGol(FFrameAttribute & Out,const FFrameAttribute & In,const int32 FilterWidthFrames,const int32 PolynomialDegree,const bool bGaussianWindowed)
```

AST · строки 4629–4658

```
4631 Вызывает check(FilterWidthFrames >= 0)
4632 Вызывает check(PolynomialDegree >= 0)
4635 Объявляет — TArray<float, TInlineAllocator<128>> Kernel;
4636 Вызывает Kernel.SetNumUninitialized((FilterWidthFrames / 2) * 2 + 1)
4637 Вызывает Private::SavGolKernel(Kernel, PolynomialDegree, bGaussianWindowed)
4639 Вызывает UnaryOp(Out, In.GetChannelNum(), In, [&Kernel]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::FilterWithKernel( Out.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Kernel); } } })
```

<a id="sym-254293"></a>

## UE::Learning::FrameAttribute::FilterSavGol::__anon377f79444702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4643 · function

```
UE::Learning::FrameAttribute::FilterSavGol::__anon377f79444702( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4643–4657

```
4639 Захват лямбды — [&Kernel]
4645 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
4646 Объявляет — const int32 RangeNum = RangeLengths.Num();
4647 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4649   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4651     Вызывает Private::FilterWithKernel( Out.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(ChannelIdx, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Kernel)
```

<a id="sym-254294"></a>

## UE::Learning::FrameAttribute::Mean

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4660 · function

```
void UE::Learning::FrameAttribute::Mean(TLearningArrayView<1,float> OutMean,const FFrameAttribute & In)
```

AST · строки 4660–4676

```
4662 Вызывает check(OutMean.Num() == In.GetChannelNum())
4664 Вызывает ReduceOp(In, [&OutMean]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::Mean(OutMean[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254295"></a>

## UE::Learning::FrameAttribute::Mean::__anon377f79444802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4667 · function

```
UE::Learning::FrameAttribute::Mean::__anon377f79444802( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4667–4675

```
4664 Захват лямбды — [&OutMean]
4669 Объявляет — const int32 ChannelNum = In.GetChannelNum();
4671 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4673   Вызывает Private::Mean(OutMean[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254296"></a>

## UE::Learning::FrameAttribute::MeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4678 · function

```
void UE::Learning::FrameAttribute::MeanStd(TLearningArrayView<1,float> OutMean,TLearningArrayView<1,float> OutStd,const FFrameAttribute & In)
```

AST · строки 4678–4695

```
4680 Вызывает check(OutMean.Num() == In.GetChannelNum())
4681 Вызывает check(OutStd.Num() == In.GetChannelNum())
4683 Вызывает ReduceOp(In, [&OutMean, &OutStd]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::MeanStd(OutMean[ChannelIdx], OutStd[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254297"></a>

## UE::Learning::FrameAttribute::MeanStd::__anon377f79444902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4686 · function

```
UE::Learning::FrameAttribute::MeanStd::__anon377f79444902( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4686–4694

```
4683 Захват лямбды — [&OutMean, &OutStd]
4688 Объявляет — const int32 ChannelNum = In.GetChannelNum();
4690 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4692   Вызывает Private::MeanStd(OutMean[ChannelIdx], OutStd[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254298"></a>

## UE::Learning::FrameAttribute::AngularMean

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4697 · function

```
void UE::Learning::FrameAttribute::AngularMean(TLearningArrayView<1,float> OutMean,const FFrameAttribute & In)
```

AST · строки 4697–4713

```
4699 Вызывает check(OutMean.Num() == In.GetChannelNum())
4701 Вызывает ReduceOp(In, [&OutMean]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::AngularMean(OutMean[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254299"></a>

## UE::Learning::FrameAttribute::AngularMean::__anon377f79444a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4704 · function

```
UE::Learning::FrameAttribute::AngularMean::__anon377f79444a02( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4704–4712

```
4701 Захват лямбды — [&OutMean]
4706 Объявляет — const int32 ChannelNum = In.GetChannelNum();
4708 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4710   Вызывает Private::AngularMean(OutMean[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254300"></a>

## UE::Learning::FrameAttribute::AngularMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4715 · function

```
void UE::Learning::FrameAttribute::AngularMeanStd(TLearningArrayView<1,float> OutMean,TLearningArrayView<1,float> OutStd,const FFrameAttribute & In)
```

AST · строки 4715–4732

```
4717 Вызывает check(OutMean.Num() == In.GetChannelNum())
4718 Вызывает check(OutStd.Num() == In.GetChannelNum())
4720 Вызывает ReduceOp(In, [&OutMean, &OutStd]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::AngularMeanStd(OutMean[ChannelIdx], OutStd[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254301"></a>

## UE::Learning::FrameAttribute::AngularMeanStd::__anon377f79444b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4723 · function

```
UE::Learning::FrameAttribute::AngularMeanStd::__anon377f79444b02( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4723–4731

```
4720 Захват лямбды — [&OutMean, &OutStd]
4725 Объявляет — const int32 ChannelNum = In.GetChannelNum();
4727 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4729   Вызывает Private::AngularMeanStd(OutMean[ChannelIdx], OutStd[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254302"></a>

## UE::Learning::FrameAttribute::LogMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4734 · function

```
void UE::Learning::FrameAttribute::LogMeanStd(TLearningArrayView<1,float> OutMean,TLearningArrayView<1,float> OutLogStd,const FFrameAttribute & In)
```

AST · строки 4734–4751

```
4736 Вызывает check(OutMean.Num() == In.GetChannelNum())
4737 Вызывает check(OutLogStd.Num() == In.GetChannelNum())
4739 Вызывает ReduceOp(In, [&OutMean, &OutLogStd]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::LogMeanStd(OutMean[ChannelIdx], OutLogStd[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254303"></a>

## UE::Learning::FrameAttribute::LogMeanStd::__anon377f79444c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4742 · function

```
UE::Learning::FrameAttribute::LogMeanStd::__anon377f79444c02( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4742–4750

```
4739 Захват лямбды — [&OutMean, &OutLogStd]
4744 Объявляет — const int32 ChannelNum = In.GetChannelNum();
4746 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4748   Вызывает Private::LogMeanStd(OutMean[ChannelIdx], OutLogStd[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254304"></a>

## UE::Learning::FrameAttribute::MinMax

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4753 · function

```
void UE::Learning::FrameAttribute::MinMax(TLearningArrayView<1,float> OutMin,TLearningArrayView<1,float> OutMax,const FFrameAttribute & In)
```

AST · строки 4753–4770

```
4755 Вызывает check(OutMin.Num() == In.GetChannelNum())
4756 Вызывает check(OutMax.Num() == In.GetChannelNum())
4758 Вызывает ReduceOp(In, [&OutMin, &OutMax]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = In.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::MinMax(OutMin[ChannelIdx], OutMax[ChannelIdx], In.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254305"></a>

## UE::Learning::FrameAttribute::MinMax::__anon377f79444d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4761 · function

```
UE::Learning::FrameAttribute::MinMax::__anon377f79444d02( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4761–4769

```
4758 Захват лямбды — [&OutMin, &OutMax]
4763 Объявляет — const int32 ChannelNum = In.GetChannelNum();
4765 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
4767   Вызывает Private::MinMax(OutMin[ChannelIdx], OutMax[ChannelIdx], In.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254306"></a>

## UE::Learning::FrameAttribute::QuatMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4772 · function

```
void UE::Learning::FrameAttribute::QuatMul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4772–4805

```
4774 Вызывает check(Lhs.GetChannelNum() == 4)
4775 Вызывает check(Rhs.GetChannelNum() == 4)
4777 Вызывает BinaryOp(Out, 4, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatMul( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254307"></a>

## UE::Learning::FrameAttribute::QuatMul::__anon377f79444e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4784 · function

```
UE::Learning::FrameAttribute::QuatMul::__anon377f79444e02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4784–4804

```
4777 Захват лямбды — []
4786 Объявляет — const int32 RangeNum = RangeLengths.Num();
4788 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4790   Вызывает Private::QuatMul( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254308"></a>

## UE::Learning::FrameAttribute::QuatDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4807 · function

```
void UE::Learning::FrameAttribute::QuatDiv(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

Передаёт управление QuatMulInv с аргументами Out, Lhs, Rhs. Сам вызов записан как отдельная инструкция.

AST · строки 4807–4810

```
4809 Вызывает QuatMulInv(Out, Lhs, Rhs)
```

<a id="sym-254309"></a>

## UE::Learning::FrameAttribute::QuatInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4812 · function

```
void UE::Learning::FrameAttribute::QuatInv(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 4812–4824

```
4814 Вызывает check(In.GetChannelNum() == 4)
4816 Вызывает UnaryOp(Out, 4, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatInv(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254310"></a>

## UE::Learning::FrameAttribute::QuatInv::__anon377f79444f02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4820 · function

```
UE::Learning::FrameAttribute::QuatInv::__anon377f79444f02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4820–4823

```
4816 Захват лямбды — []
4822 Вызывает Private::QuatInv(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254311"></a>

## UE::Learning::FrameAttribute::QuatAbs

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4826 · function

```
void UE::Learning::FrameAttribute::QuatAbs(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 4826–4838

```
4828 Вызывает check(In.GetChannelNum() == 4)
4830 Вызывает UnaryOp(Out, 4, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatAbs(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254312"></a>

## UE::Learning::FrameAttribute::QuatAbs::__anon377f79445002

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4834 · function

```
UE::Learning::FrameAttribute::QuatAbs::__anon377f79445002( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4834–4837

```
4830 Захват лямбды — []
4836 Вызывает Private::QuatAbs(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254313"></a>

## UE::Learning::FrameAttribute::QuatToRotationVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4840 · function

```
void UE::Learning::FrameAttribute::QuatToRotationVector(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 4840–4852

```
4842 Вызывает check(In.GetChannelNum() == 4)
4844 Вызывает UnaryOp(Out, 3, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatToRotationVector(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254314"></a>

## UE::Learning::FrameAttribute::QuatToRotationVector::__anon377f79445102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4848 · function

```
UE::Learning::FrameAttribute::QuatToRotationVector::__anon377f79445102( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4848–4851

```
4844 Захват лямбды — []
4850 Вызывает Private::QuatToRotationVector(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254315"></a>

## UE::Learning::FrameAttribute::QuatFromRotationVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4854 · function

```
void UE::Learning::FrameAttribute::QuatFromRotationVector(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 4854–4866

```
4856 Вызывает check(In.GetChannelNum() == 3)
4858 Вызывает UnaryOp(Out, 4, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatFromRotationVector(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254316"></a>

## UE::Learning::FrameAttribute::QuatFromRotationVector::__anon377f79445202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4862 · function

```
UE::Learning::FrameAttribute::QuatFromRotationVector::__anon377f79445202( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4862–4865

```
4858 Захват лямбды — []
4864 Вызывает Private::QuatFromRotationVector(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254317"></a>

## UE::Learning::FrameAttribute::QuatFromPitchYawRoll

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4868 · function

```
void UE::Learning::FrameAttribute::QuatFromPitchYawRoll(FFrameAttribute & Out,const FFrameAttribute & Pitch,const FFrameAttribute & Yaw,const FFrameAttribute & Roll)
```

AST · строки 4868–4899

```
4870 Вызывает check(Pitch.GetChannelNum() == 1)
4871 Вызывает check(Yaw.GetChannelNum() == 1)
4872 Вызывает check(Roll.GetChannelNum() == 1)
4874 Вызывает NaryOp(Out, 4, { (ConstFrameAttributePtr)&Pitch, (ConstFrameAttributePtr)&Yaw, (ConstFrameAttributePtr)&Roll }, []( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatFromPitchYawRoll( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(0, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(0, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254318"></a>

## UE::Learning::FrameAttribute::QuatFromPitchYawRoll::__anon377f79445302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4882 · function

```
UE::Learning::FrameAttribute::QuatFromPitchYawRoll::__anon377f79445302( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4882–4898

```
4877 Захват лямбды — []
4884 Объявляет — const int32 RangeNum = RangeLengths.Num();
4886 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4888   Вызывает Private::QuatFromPitchYawRoll( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(0, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(0, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254319"></a>

## UE::Learning::FrameAttribute::QuatFromBasisDirections

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4901 · function

```
void UE::Learning::FrameAttribute::QuatFromBasisDirections(FFrameAttribute & Out,const FFrameAttribute & Forward,const FFrameAttribute & Right,const FFrameAttribute & Up)
```

AST · строки 4901–4940

```
4903 Вызывает check(Forward.GetChannelNum() == 3)
4904 Вызывает check(Right.GetChannelNum() == 3)
4905 Вызывает check(Up.GetChannelNum() == 3)
4907 Вызывает NaryOp(Out, 4, { (ConstFrameAttributePtr)&Forward, (ConstFrameAttributePtr)&Right, (ConstFrameAttributePtr)&Up }, []( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatFromBasisDirections( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(1, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(2, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(0, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(1, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(2, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(0, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(1, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(2, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254320"></a>

## UE::Learning::FrameAttribute::QuatFromBasisDirections::__anon377f79445402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4915 · function

```
UE::Learning::FrameAttribute::QuatFromBasisDirections::__anon377f79445402( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4915–4939

```
4910 Захват лямбды — []
4917 Объявляет — const int32 RangeNum = RangeLengths.Num();
4919 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4921   Вызывает Private::QuatFromBasisDirections( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(1, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(2, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(0, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(1, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(2, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(0, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(1, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(2, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254321"></a>

## UE::Learning::FrameAttribute::QuatInvMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4942 · function

```
void UE::Learning::FrameAttribute::QuatInvMul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4942–4975

```
4944 Вызывает check(Lhs.GetChannelNum() == 4)
4945 Вызывает check(Rhs.GetChannelNum() == 4)
4947 Вызывает BinaryOp(Out, 4, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatInvMul( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254322"></a>

## UE::Learning::FrameAttribute::QuatInvMul::__anon377f79445502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4954 · function

```
UE::Learning::FrameAttribute::QuatInvMul::__anon377f79445502( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4954–4974

```
4947 Захват лямбды — []
4956 Объявляет — const int32 RangeNum = RangeLengths.Num();
4958 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4960   Вызывает Private::QuatInvMul( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254323"></a>

## UE::Learning::FrameAttribute::QuatMulInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4977 · function

```
void UE::Learning::FrameAttribute::QuatMulInv(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 4977–5010

```
4979 Вызывает check(Lhs.GetChannelNum() == 4)
4980 Вызывает check(Rhs.GetChannelNum() == 4)
4982 Вызывает BinaryOp(Out, 4, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatMulInv( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254324"></a>

## UE::Learning::FrameAttribute::QuatMulInv::__anon377f79445602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 4989 · function

```
UE::Learning::FrameAttribute::QuatMulInv::__anon377f79445602( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 4989–5009

```
4982 Захват лямбды — []
4991 Объявляет — const int32 RangeNum = RangeLengths.Num();
4993 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
4995   Вызывает Private::QuatMulInv( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254325"></a>

## UE::Learning::FrameAttribute::QuatRotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5012 · function

```
void UE::Learning::FrameAttribute::QuatRotate(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5012–5043

```
5014 Вызывает check(Lhs.GetChannelNum() == 4)
5015 Вызывает check(Rhs.GetChannelNum() == 3)
5017 Вызывает BinaryOp(Out, 3, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatRotate( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254326"></a>

## UE::Learning::FrameAttribute::QuatRotate::__anon377f79445702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5024 · function

```
UE::Learning::FrameAttribute::QuatRotate::__anon377f79445702( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5024–5042

```
5017 Захват лямбды — []
5026 Объявляет — const int32 RangeNum = RangeLengths.Num();
5028 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5030   Вызывает Private::QuatRotate( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254327"></a>

## UE::Learning::FrameAttribute::QuatUnrotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5045 · function

```
void UE::Learning::FrameAttribute::QuatUnrotate(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5045–5076

```
5047 Вызывает check(Lhs.GetChannelNum() == 4)
5048 Вызывает check(Rhs.GetChannelNum() == 3)
5050 Вызывает BinaryOp(Out, 3, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatUnrotate( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254328"></a>

## UE::Learning::FrameAttribute::QuatUnrotate::__anon377f79445802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5057 · function

```
UE::Learning::FrameAttribute::QuatUnrotate::__anon377f79445802( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5057–5075

```
5050 Захват лямбды — []
5059 Объявляет — const int32 RangeNum = RangeLengths.Num();
5061 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5063   Вызывает Private::QuatUnrotate( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254329"></a>

## UE::Learning::FrameAttribute::QuatBetween

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5078 · function

```
void UE::Learning::FrameAttribute::QuatBetween(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5078–5109

```
5080 Вызывает check(Lhs.GetChannelNum() == 3)
5081 Вызывает check(Rhs.GetChannelNum() == 3)
5083 Вызывает BinaryOp(Out, 4, Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatBetween( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254330"></a>

## UE::Learning::FrameAttribute::QuatBetween::__anon377f79445902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5090 · function

```
UE::Learning::FrameAttribute::QuatBetween::__anon377f79445902( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5090–5108

```
5083 Захват лямбды — []
5092 Объявляет — const int32 RangeNum = RangeLengths.Num();
5094 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5096   Вызывает Private::QuatBetween( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254331"></a>

## UE::Learning::FrameAttribute::QuatMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5111 · function

```
void UE::Learning::FrameAttribute::QuatMulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

AST · строки 5111–5126

```
5113 Вызывает check(Lhs.GetChannelNum() == 4)
5115 Вызывает UnaryOp(Out, 4, Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatMulConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs); })
```

<a id="sym-254332"></a>

## UE::Learning::FrameAttribute::QuatMulConstant::__anon377f79445a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5119 · function

```
UE::Learning::FrameAttribute::QuatMulConstant::__anon377f79445a02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5119–5125

```
5115 Захват лямбды — [Rhs]
5121 Вызывает Private::QuatMulConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs)
```

<a id="sym-254333"></a>

## UE::Learning::FrameAttribute::QuatDivConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5128 · function

```
void UE::Learning::FrameAttribute::QuatDivConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

Передаёт управление QuatMulInvConstant с аргументами Out, Lhs, Rhs. Сам вызов записан как отдельная инструкция.

AST · строки 5128–5131

```
5130 Вызывает QuatMulInvConstant(Out, Lhs, Rhs)
```

<a id="sym-254334"></a>

## UE::Learning::FrameAttribute::QuatInvMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5133 · function

```
void UE::Learning::FrameAttribute::QuatInvMulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

AST · строки 5133–5148

```
5135 Вызывает check(Lhs.GetChannelNum() == 4)
5137 Вызывает UnaryOp(Out, 4, Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatInvMulConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs); })
```

<a id="sym-254335"></a>

## UE::Learning::FrameAttribute::QuatInvMulConstant::__anon377f79445b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5141 · function

```
UE::Learning::FrameAttribute::QuatInvMulConstant::__anon377f79445b02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5141–5147

```
5137 Захват лямбды — [Rhs]
5143 Вызывает Private::QuatInvMulConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs)
```

<a id="sym-254336"></a>

## UE::Learning::FrameAttribute::QuatMulInvConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5150 · function

```
void UE::Learning::FrameAttribute::QuatMulInvConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

AST · строки 5150–5165

```
5152 Вызывает check(Lhs.GetChannelNum() == 4)
5154 Вызывает UnaryOp(Out, 4, Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatMulInvConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs); })
```

<a id="sym-254337"></a>

## UE::Learning::FrameAttribute::QuatMulInvConstant::__anon377f79445c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5158 · function

```
UE::Learning::FrameAttribute::QuatMulInvConstant::__anon377f79445c02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5158–5164

```
5154 Захват лямбды — [Rhs]
5160 Вызывает Private::QuatMulInvConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs)
```

<a id="sym-254338"></a>

## UE::Learning::FrameAttribute::QuatRotateConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5167 · function

```
void UE::Learning::FrameAttribute::QuatRotateConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f Rhs)
```

AST · строки 5167–5182

```
5169 Вызывает check(Lhs.GetChannelNum() == 4)
5171 Вызывает UnaryOp(Out, 3, Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatRotateConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs); })
```

<a id="sym-254339"></a>

## UE::Learning::FrameAttribute::QuatRotateConstant::__anon377f79445d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5175 · function

```
UE::Learning::FrameAttribute::QuatRotateConstant::__anon377f79445d02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5175–5181

```
5171 Захват лямбды — [Rhs]
5177 Вызывает Private::QuatRotateConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs)
```

<a id="sym-254340"></a>

## UE::Learning::FrameAttribute::QuatUnrotateConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5184 · function

```
void UE::Learning::FrameAttribute::QuatUnrotateConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f Rhs)
```

AST · строки 5184–5199

```
5186 Вызывает check(Lhs.GetChannelNum() == 4)
5188 Вызывает UnaryOp(Out, 3, Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatUnrotateConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs); })
```

<a id="sym-254341"></a>

## UE::Learning::FrameAttribute::QuatUnrotateConstant::__anon377f79445e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5192 · function

```
UE::Learning::FrameAttribute::QuatUnrotateConstant::__anon377f79445e02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5192–5198

```
5188 Захват лямбды — [Rhs]
5194 Вызывает Private::QuatUnrotateConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs)
```

<a id="sym-254342"></a>

## UE::Learning::FrameAttribute::QuatBetweenConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5201 · function

```
void UE::Learning::FrameAttribute::QuatBetweenConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f Rhs)
```

AST · строки 5201–5216

```
5203 Вызывает check(Lhs.GetChannelNum() == 3)
5205 Вызывает UnaryOp(Out, 4, Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatBetweenConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs); })
```

<a id="sym-254343"></a>

## UE::Learning::FrameAttribute::QuatBetweenConstant::__anon377f79445f02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5209 · function

```
UE::Learning::FrameAttribute::QuatBetweenConstant::__anon377f79445f02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5209–5215

```
5205 Захват лямбды — [Rhs]
5211 Вызывает Private::QuatBetweenConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs)
```

<a id="sym-254344"></a>

## UE::Learning::FrameAttribute::QuatApproxShortestAngleBetweenConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5218 · function

```
void UE::Learning::FrameAttribute::QuatApproxShortestAngleBetweenConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

AST · строки 5218–5233

```
5220 Вызывает check(Lhs.GetChannelNum() == 4)
5222 Вызывает UnaryOp(Out, 1, Lhs, [Rhs]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatApproxShortestAngleBetweenConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs); })
```

<a id="sym-254345"></a>

## UE::Learning::FrameAttribute::QuatApproxShortestAngleBetweenConstant::__anon377f79446002

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5226 · function

```
UE::Learning::FrameAttribute::QuatApproxShortestAngleBetweenConstant::__anon377f79446002( FFrameAttribute& Out, const FFrameAttribute& Lhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5226–5232

```
5222 Захват лямбды — [Rhs]
5228 Вызывает Private::QuatApproxShortestAngleBetweenConstant( Out.GetAttributeData(), Lhs.GetAttributeData(), Rhs)
```

<a id="sym-254346"></a>

## UE::Learning::FrameAttribute::QuatConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5235 · function

```
void UE::Learning::FrameAttribute::QuatConstantMul(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5235–5250

```
5237 Вызывает check(Rhs.GetChannelNum() == 4)
5239 Вызывает UnaryOp(Out, 4, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatConstantMul( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData()); })
```

<a id="sym-254347"></a>

## UE::Learning::FrameAttribute::QuatConstantMul::__anon377f79446102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5243 · function

```
UE::Learning::FrameAttribute::QuatConstantMul::__anon377f79446102( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5243–5249

```
5239 Захват лямбды — [Lhs]
5245 Вызывает Private::QuatConstantMul( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData())
```

<a id="sym-254348"></a>

## UE::Learning::FrameAttribute::QuatConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5252 · function

```
void UE::Learning::FrameAttribute::QuatConstantDiv(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

Передаёт управление QuatConstantMulInv с аргументами Out, Lhs, Rhs. Сам вызов записан как отдельная инструкция.

AST · строки 5252–5255

```
5254 Вызывает QuatConstantMulInv(Out, Lhs, Rhs)
```

<a id="sym-254349"></a>

## UE::Learning::FrameAttribute::QuatConstantInvMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5257 · function

```
void UE::Learning::FrameAttribute::QuatConstantInvMul(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5257–5272

```
5259 Вызывает check(Rhs.GetChannelNum() == 4)
5261 Вызывает UnaryOp(Out, 4, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatConstantInvMul( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData()); })
```

<a id="sym-254350"></a>

## UE::Learning::FrameAttribute::QuatConstantInvMul::__anon377f79446202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5265 · function

```
UE::Learning::FrameAttribute::QuatConstantInvMul::__anon377f79446202( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5265–5271

```
5261 Захват лямбды — [Lhs]
5267 Вызывает Private::QuatConstantInvMul( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData())
```

<a id="sym-254351"></a>

## UE::Learning::FrameAttribute::QuatConstantMulInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5274 · function

```
void UE::Learning::FrameAttribute::QuatConstantMulInv(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5274–5289

```
5276 Вызывает check(Rhs.GetChannelNum() == 4)
5278 Вызывает UnaryOp(Out, 4, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatConstantMulInv( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData()); })
```

<a id="sym-254352"></a>

## UE::Learning::FrameAttribute::QuatConstantMulInv::__anon377f79446302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5282 · function

```
UE::Learning::FrameAttribute::QuatConstantMulInv::__anon377f79446302( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5282–5288

```
5278 Захват лямбды — [Lhs]
5284 Вызывает Private::QuatConstantMulInv( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData())
```

<a id="sym-254353"></a>

## UE::Learning::FrameAttribute::QuatConstantRotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5291 · function

```
void UE::Learning::FrameAttribute::QuatConstantRotate(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5291–5306

```
5293 Вызывает check(Rhs.GetChannelNum() == 3)
5295 Вызывает UnaryOp(Out, 3, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatConstantRotate( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData()); })
```

<a id="sym-254354"></a>

## UE::Learning::FrameAttribute::QuatConstantRotate::__anon377f79446402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5299 · function

```
UE::Learning::FrameAttribute::QuatConstantRotate::__anon377f79446402( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5299–5305

```
5295 Захват лямбды — [Lhs]
5301 Вызывает Private::QuatConstantRotate( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData())
```

<a id="sym-254355"></a>

## UE::Learning::FrameAttribute::QuatConstantUnrotate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5308 · function

```
void UE::Learning::FrameAttribute::QuatConstantUnrotate(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5308–5323

```
5310 Вызывает check(Rhs.GetChannelNum() == 3)
5312 Вызывает UnaryOp(Out, 3, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatConstantUnrotate( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData()); })
```

<a id="sym-254356"></a>

## UE::Learning::FrameAttribute::QuatConstantUnrotate::__anon377f79446502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5316 · function

```
UE::Learning::FrameAttribute::QuatConstantUnrotate::__anon377f79446502( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5316–5322

```
5312 Захват лямбды — [Lhs]
5318 Вызывает Private::QuatConstantUnrotate( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData())
```

<a id="sym-254357"></a>

## UE::Learning::FrameAttribute::QuatConstantBetween

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5325 · function

```
void UE::Learning::FrameAttribute::QuatConstantBetween(FFrameAttribute & Out,const FVector3f Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5325–5340

```
5327 Вызывает check(Rhs.GetChannelNum() == 3)
5329 Вызывает UnaryOp(Out, 4, Rhs, [Lhs]( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatConstantBetween( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData()); })
```

<a id="sym-254358"></a>

## UE::Learning::FrameAttribute::QuatConstantBetween::__anon377f79446602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5333 · function

```
UE::Learning::FrameAttribute::QuatConstantBetween::__anon377f79446602( FFrameAttribute& Out, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5333–5339

```
5329 Захват лямбды — [Lhs]
5335 Вызывает Private::QuatConstantBetween( Out.GetAttributeData(), Lhs, Rhs.GetAttributeData())
```

<a id="sym-254359"></a>

## UE::Learning::FrameAttribute::QuatMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5342 · function

```
void UE::Learning::FrameAttribute::QuatMeanStd(FQuat4f & OutMean,FVector3f & OutStd,const FFrameAttribute & In)
```

AST · строки 5342–5353

```
5344 Вызывает check(In.GetChannelNum() == 4)
5346 Вызывает ReduceOp(In, [&OutMean, &OutStd]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatMeanStd(OutMean, OutStd, In.GetAttributeData()); })
```

<a id="sym-254360"></a>

## UE::Learning::FrameAttribute::QuatMeanStd::__anon377f79446702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5349 · function

```
UE::Learning::FrameAttribute::QuatMeanStd::__anon377f79446702( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5349–5352

```
5346 Захват лямбды — [&OutMean, &OutStd]
5351 Вызывает Private::QuatMeanStd(OutMean, OutStd, In.GetAttributeData())
```

<a id="sym-254361"></a>

## UE::Learning::FrameAttribute::QuatPitch

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5355 · function

```
void UE::Learning::FrameAttribute::QuatPitch(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5355–5367

```
5357 Вызывает check(In.GetChannelNum() == 4)
5359 Вызывает UnaryOp(Out, 1, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatPitch(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254362"></a>

## UE::Learning::FrameAttribute::QuatPitch::__anon377f79446802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5363 · function

```
UE::Learning::FrameAttribute::QuatPitch::__anon377f79446802( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5363–5366

```
5359 Захват лямбды — []
5365 Вызывает Private::QuatPitch(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254363"></a>

## UE::Learning::FrameAttribute::QuatYaw

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5369 · function

```
void UE::Learning::FrameAttribute::QuatYaw(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5369–5381

```
5371 Вызывает check(In.GetChannelNum() == 4)
5373 Вызывает UnaryOp(Out, 1, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatYaw(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254364"></a>

## UE::Learning::FrameAttribute::QuatYaw::__anon377f79446902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5377 · function

```
UE::Learning::FrameAttribute::QuatYaw::__anon377f79446902( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5377–5380

```
5373 Захват лямбды — []
5379 Вызывает Private::QuatYaw(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254365"></a>

## UE::Learning::FrameAttribute::QuatRoll

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5383 · function

```
void UE::Learning::FrameAttribute::QuatRoll(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5383–5395

```
5385 Вызывает check(In.GetChannelNum() == 4)
5387 Вызывает UnaryOp(Out, 1, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::QuatRoll(Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254366"></a>

## UE::Learning::FrameAttribute::QuatRoll::__anon377f79446a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5391 · function

```
UE::Learning::FrameAttribute::QuatRoll::__anon377f79446a02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5391–5394

```
5387 Захват лямбды — []
5393 Вызывает Private::QuatRoll(Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254367"></a>

## UE::Learning::FrameAttribute::WrapAngleInplace

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5398 · function

```
void UE::Learning::FrameAttribute::WrapAngleInplace(FFrameAttribute & InOut)
```

AST · строки 5398–5413

```
5400 Вызывает InplaceOp(InOut, []( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = InOut.GetChannelNum(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { Private::WrapAngleInplace( InOut.GetChannelAttributeData(ChannelIdx)); } })
```

<a id="sym-254368"></a>

## UE::Learning::FrameAttribute::WrapAngleInplace::__anon377f79446b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5403 · function

```
UE::Learning::FrameAttribute::WrapAngleInplace::__anon377f79446b02( FFrameAttribute& InOut, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5403–5412

```
5400 Захват лямбды — []
5405 Объявляет — const int32 ChannelNum = InOut.GetChannelNum();
5407 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
5409   Вызывает Private::WrapAngleInplace( InOut.GetChannelAttributeData(ChannelIdx))
```

<a id="sym-254369"></a>

## UE::Learning::FrameAttribute::AngleToDirection3D

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5415 · function

```
void UE::Learning::FrameAttribute::AngleToDirection3D(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5415–5431

```
5417 Вызывает check(In.GetChannelNum() == 1)
5419 Вызывает UnaryOp(Out, 3, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::AngleToDirection3D( Out.GetChannelAttributeData(0), Out.GetChannelAttributeData(1), Out.GetChannelAttributeData(2), In.GetChannelAttributeData(0)); })
```

<a id="sym-254370"></a>

## UE::Learning::FrameAttribute::AngleToDirection3D::__anon377f79446c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5423 · function

```
UE::Learning::FrameAttribute::AngleToDirection3D::__anon377f79446c02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5423–5430

```
5419 Захват лямбды — []
5425 Вызывает Private::AngleToDirection3D( Out.GetChannelAttributeData(0), Out.GetChannelAttributeData(1), Out.GetChannelAttributeData(2), In.GetChannelAttributeData(0))
```

<a id="sym-254371"></a>

## UE::Learning::FrameAttribute::Direction3DToAngle

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5433 · function

```
void UE::Learning::FrameAttribute::Direction3DToAngle(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5433–5448

```
5435 Вызывает check(In.GetChannelNum() == 3)
5437 Вызывает UnaryOp(Out, 1, In, []( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::Direction3DToAngle( Out.GetChannelAttributeData(0), In.GetChannelAttributeData(0), In.GetChannelAttributeData(1)); })
```

<a id="sym-254372"></a>

## UE::Learning::FrameAttribute::Direction3DToAngle::__anon377f79446d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5441 · function

```
UE::Learning::FrameAttribute::Direction3DToAngle::__anon377f79446d02( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5441–5447

```
5437 Захват лямбды — []
5443 Вызывает Private::Direction3DToAngle( Out.GetChannelAttributeData(0), In.GetChannelAttributeData(0), In.GetChannelAttributeData(1))
```

<a id="sym-254373"></a>

## UE::Learning::FrameAttribute::TransformMake

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5450 · function

```
void UE::Learning::FrameAttribute::TransformMake(FFrameAttribute & Out,const FFrameAttribute & Location,const FFrameAttribute & Rotation,const FFrameAttribute & Scale)
```

AST · строки 5450–5496

```
5452 Вызывает check(Location.GetChannelNum() == 3)
5453 Вызывает check(Rotation.GetChannelNum() == 4)
5454 Вызывает check(Scale.GetChannelNum() == 3)
5456 Вызывает NaryOp(Out, 10, { (ConstFrameAttributePtr)&Location, (ConstFrameAttributePtr)&Rotation, (ConstFrameAttributePtr)&Scale }, []( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::TransformMake( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(1, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(2, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(0, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(1, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(2, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(3, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(0, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(1, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(2, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254374"></a>

## UE::Learning::FrameAttribute::TransformMake::__anon377f79446e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5464 · function

```
UE::Learning::FrameAttribute::TransformMake::__anon377f79446e02( FFrameAttribute& Out, const TArrayView<const ConstFrameAttributePtr> In, const TLearningArrayView<1, const int32> OutRangeOffsets, const TArrayView<const TLearningArrayView<1, const int32>> InRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5464–5495

```
5459 Захват лямбды — []
5466 Объявляет — const int32 RangeNum = RangeLengths.Num();
5468 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5470   Вызывает Private::TransformMake( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(0, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(1, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[0]->GetChannelRangeAttributeData(2, InRangeOffsets[0][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(0, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(1, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(2, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[1]->GetChannelRangeAttributeData(3, InRangeOffsets[1][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(0, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(1, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]), In[2]->GetChannelRangeAttributeData(2, InRangeOffsets[2][RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254375"></a>

## UE::Learning::FrameAttribute::TransformMake

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5498 · function

```
void UE::Learning::FrameAttribute::TransformMake(FFrameAttribute & Out,const FFrameAttribute & Location,const FFrameAttribute & Rotation)
```

AST · строки 5498–5538

```
5500 Вызывает check(Location.GetChannelNum() == 3)
5501 Вызывает check(Rotation.GetChannelNum() == 4)
5503 Вызывает BinaryOp(Out, 10, Location, Rotation, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::TransformMake( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254376"></a>

## UE::Learning::FrameAttribute::TransformMake::__anon377f79446f02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5510 · function

```
UE::Learning::FrameAttribute::TransformMake::__anon377f79446f02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5510–5537

```
5503 Захват лямбды — []
5512 Объявляет — const int32 RangeNum = RangeLengths.Num();
5514 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5516   Вызывает Private::TransformMake( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254377"></a>

## UE::Learning::FrameAttribute::TransformMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5540 · function

```
void UE::Learning::FrameAttribute::TransformMul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5540–5593

```
5542 Вызывает check(Lhs.GetChannelNum() == 10)
5543 Вызывает check(Rhs.GetChannelNum() == 10)
5545 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::TransformMul( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(4, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(5, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(6, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(7, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(8, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(9, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(4, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(5, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(6, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(7, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(8, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(9, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254378"></a>

## UE::Learning::FrameAttribute::TransformMul::__anon377f79447002

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5553 · function

```
UE::Learning::FrameAttribute::TransformMul::__anon377f79447002( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5553–5592

```
5545 Захват лямбды — []
5554 Объявляет — const int32 RangeNum = RangeLengths.Num();
5556 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5558   Вызывает Private::TransformMul( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(4, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(5, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(6, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(7, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(8, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(9, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(4, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(5, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(6, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(7, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(8, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(9, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254379"></a>

## UE::Learning::FrameAttribute::TransformDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5595 · function

```
void UE::Learning::FrameAttribute::TransformDiv(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5595–5649

```
5597 Вызывает check(Lhs.GetChannelNum() == 10)
5598 Вызывает check(Rhs.GetChannelNum() == 10)
5601 Вызывает BinaryOp(Out, Lhs.GetChannelNum(), Lhs, Rhs, []( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeLengths.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::TransformDiv( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(4, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(5, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(6, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(7, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(8, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(9, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(4, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(5, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(6, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(7, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(8, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(9, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254380"></a>

## UE::Learning::FrameAttribute::TransformDiv::__anon377f79447102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5609 · function

```
UE::Learning::FrameAttribute::TransformDiv::__anon377f79447102( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5609–5648

```
5601 Захват лямбды — []
5610 Объявляет — const int32 RangeNum = RangeLengths.Num();
5612 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5614   Вызывает Private::TransformDiv( Out.GetChannelRangeAttributeData(0, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(1, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(2, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(3, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(4, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(5, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(6, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(7, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(8, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Out.GetChannelRangeAttributeData(9, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(0, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(1, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(2, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(3, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(4, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(5, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(6, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(7, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(8, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(9, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(0, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(1, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(2, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(3, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(4, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(5, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(6, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(7, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(8, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(9, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254381"></a>

## UE::Learning::FrameAttribute::TransformMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5651 · function

```
void UE::Learning::FrameAttribute::TransformMulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FTransform3f & Rhs)
```

AST · строки 5651–5666

```
5653 Вызывает check(Lhs.GetChannelNum() == 10)
5655 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [&Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformMulConstant( Out.GetAttributeData(), In.GetAttributeData(), Rhs); })
```

<a id="sym-254382"></a>

## UE::Learning::FrameAttribute::TransformMulConstant::__anon377f79447202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5660 · function

```
UE::Learning::FrameAttribute::TransformMulConstant::__anon377f79447202( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5660–5665

```
5655 Захват лямбды — [&Rhs]
5661 Вызывает Private::TransformMulConstant( Out.GetAttributeData(), In.GetAttributeData(), Rhs)
```

<a id="sym-254383"></a>

## UE::Learning::FrameAttribute::TransformDivConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5668 · function

```
void UE::Learning::FrameAttribute::TransformDivConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FTransform3f & Rhs)
```

AST · строки 5668–5683

```
5670 Вызывает check(Lhs.GetChannelNum() == 10)
5672 Вызывает UnaryOp(Out, Lhs.GetChannelNum(), Lhs, [&Rhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformDivConstant( Out.GetAttributeData(), In.GetAttributeData(), Rhs); })
```

<a id="sym-254384"></a>

## UE::Learning::FrameAttribute::TransformDivConstant::__anon377f79447302

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5677 · function

```
UE::Learning::FrameAttribute::TransformDivConstant::__anon377f79447302( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5677–5682

```
5672 Захват лямбды — [&Rhs]
5678 Вызывает Private::TransformDivConstant( Out.GetAttributeData(), In.GetAttributeData(), Rhs)
```

<a id="sym-254385"></a>

## UE::Learning::FrameAttribute::TransformConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5685 · function

```
void UE::Learning::FrameAttribute::TransformConstantMul(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5685–5700

```
5687 Вызывает check(Rhs.GetChannelNum() == 10)
5689 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [&Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformConstantMul( Out.GetAttributeData(), Lhs, In.GetAttributeData()); })
```

<a id="sym-254386"></a>

## UE::Learning::FrameAttribute::TransformConstantMul::__anon377f79447402

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5694 · function

```
UE::Learning::FrameAttribute::TransformConstantMul::__anon377f79447402( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5694–5699

```
5689 Захват лямбды — [&Lhs]
5695 Вызывает Private::TransformConstantMul( Out.GetAttributeData(), Lhs, In.GetAttributeData())
```

<a id="sym-254387"></a>

## UE::Learning::FrameAttribute::TransformConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5702 · function

```
void UE::Learning::FrameAttribute::TransformConstantDiv(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5702–5717

```
5704 Вызывает check(Rhs.GetChannelNum() == 10)
5706 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [&Lhs]( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformConstantDiv( Out.GetAttributeData(), Lhs, In.GetAttributeData()); })
```

<a id="sym-254388"></a>

## UE::Learning::FrameAttribute::TransformConstantDiv::__anon377f79447502

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5711 · function

```
UE::Learning::FrameAttribute::TransformConstantDiv::__anon377f79447502( FFrameAttribute& Out, const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5711–5716

```
5706 Захват лямбды — [&Lhs]
5712 Вызывает Private::TransformConstantDiv( Out.GetAttributeData(), Lhs, In.GetAttributeData())
```

<a id="sym-254389"></a>

## UE::Learning::FrameAttribute::TransformInv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5719 · function

```
void UE::Learning::FrameAttribute::TransformInv(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5719–5733

```
5721 Вызывает check(In.GetChannelNum() == 10)
5723 Вызывает UnaryOp(Out, In.GetChannelNum(), In, []( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformInv( Out.GetAttributeData(), In.GetAttributeData()); })
```

<a id="sym-254390"></a>

## UE::Learning::FrameAttribute::TransformInv::__anon377f79447602

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5727 · function

```
UE::Learning::FrameAttribute::TransformInv::__anon377f79447602( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5727–5732

```
5723 Захват лямбды — []
5729 Вызывает Private::TransformInv( Out.GetAttributeData(), In.GetAttributeData())
```

<a id="sym-254391"></a>

## UE::Learning::FrameAttribute::TransformLocation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5735 · function

```
void UE::Learning::FrameAttribute::TransformLocation(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5735–5739

```
5737 Вызывает check(In.GetChannelNum() == 10)
5738 Вызывает Slice(Out, In, 0, 3)
```

<a id="sym-254392"></a>

## UE::Learning::FrameAttribute::TransformRotation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5741 · function

```
void UE::Learning::FrameAttribute::TransformRotation(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5741–5745

```
5743 Вызывает check(In.GetChannelNum() == 10)
5744 Вызывает Slice(Out, In, 3, 4)
```

<a id="sym-254393"></a>

## UE::Learning::FrameAttribute::TransformScale

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5747 · function

```
void UE::Learning::FrameAttribute::TransformScale(FFrameAttribute & Out,const FFrameAttribute & In)
```

AST · строки 5747–5751

```
5749 Вызывает check(In.GetChannelNum() == 10)
5750 Вызывает Slice(Out, In, 7, 3)
```

<a id="sym-254394"></a>

## UE::Learning::FrameAttribute::TransformApplyConstantLocation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5753 · function

```
void UE::Learning::FrameAttribute::TransformApplyConstantLocation(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f & Rhs)
```

AST · строки 5753–5768

```
5755 Вызывает check(Lhs.GetChannelNum() == 10)
5757 Вызывает UnaryOp(Out, 3, Lhs, [Rhs]( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformApplyConstantLocation( Out.GetAttributeData(), In.GetAttributeData(), Rhs); })
```

<a id="sym-254395"></a>

## UE::Learning::FrameAttribute::TransformApplyConstantLocation::__anon377f79447702

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5761 · function

```
UE::Learning::FrameAttribute::TransformApplyConstantLocation::__anon377f79447702( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5761–5767

```
5757 Захват лямбды — [Rhs]
5763 Вызывает Private::TransformApplyConstantLocation( Out.GetAttributeData(), In.GetAttributeData(), Rhs)
```

<a id="sym-254396"></a>

## UE::Learning::FrameAttribute::TransformApplyConstantDirection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5770 · function

```
void UE::Learning::FrameAttribute::TransformApplyConstantDirection(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f & Rhs)
```

AST · строки 5770–5785

```
5772 Вызывает check(Lhs.GetChannelNum() == 10)
5774 Вызывает UnaryOp(Out, 3, Lhs, [Rhs]( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformApplyConstantDirection( Out.GetAttributeData(), In.GetAttributeData(), Rhs); })
```

<a id="sym-254397"></a>

## UE::Learning::FrameAttribute::TransformApplyConstantDirection::__anon377f79447802

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5778 · function

```
UE::Learning::FrameAttribute::TransformApplyConstantDirection::__anon377f79447802( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5778–5784

```
5774 Захват лямбды — [Rhs]
5780 Вызывает Private::TransformApplyConstantDirection( Out.GetAttributeData(), In.GetAttributeData(), Rhs)
```

<a id="sym-254398"></a>

## UE::Learning::FrameAttribute::TransformConstantApply

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5787 · function

```
void UE::Learning::FrameAttribute::TransformConstantApply(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5787–5802

```
5789 Вызывает check(Rhs.GetChannelNum() == 3)
5791 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformConstantApply( Out.GetAttributeData(), Lhs, In.GetAttributeData()); })
```

<a id="sym-254399"></a>

## UE::Learning::FrameAttribute::TransformConstantApply::__anon377f79447902

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5795 · function

```
UE::Learning::FrameAttribute::TransformConstantApply::__anon377f79447902( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5795–5801

```
5791 Захват лямбды — [Lhs]
5797 Вызывает Private::TransformConstantApply( Out.GetAttributeData(), Lhs, In.GetAttributeData())
```

<a id="sym-254400"></a>

## UE::Learning::FrameAttribute::TransformConstantApplyNoTranslation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5804 · function

```
void UE::Learning::FrameAttribute::TransformConstantApplyNoTranslation(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5804–5817

```
5806 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformConstantApplyNoTranslation( Out.GetAttributeData(), Lhs, In.GetAttributeData()); })
```

<a id="sym-254401"></a>

## UE::Learning::FrameAttribute::TransformConstantApplyNoTranslation::__anon377f79447a02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5810 · function

```
UE::Learning::FrameAttribute::TransformConstantApplyNoTranslation::__anon377f79447a02( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5810–5816

```
5806 Захват лямбды — [Lhs]
5812 Вызывает Private::TransformConstantApplyNoTranslation( Out.GetAttributeData(), Lhs, In.GetAttributeData())
```

<a id="sym-254402"></a>

## UE::Learning::FrameAttribute::TransformConstantApplyNoTranslationScale

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5819 · function

```
void UE::Learning::FrameAttribute::TransformConstantApplyNoTranslationScale(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

AST · строки 5819–5832

```
5821 Вызывает UnaryOp(Out, Rhs.GetChannelNum(), Rhs, [Lhs]( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { Private::TransformConstantApplyNoTranslationScale( Out.GetAttributeData(), Lhs, In.GetAttributeData()); })
```

<a id="sym-254403"></a>

## UE::Learning::FrameAttribute::TransformConstantApplyNoTranslationScale::__anon377f79447b02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5825 · function

```
UE::Learning::FrameAttribute::TransformConstantApplyNoTranslationScale::__anon377f79447b02( UE::Learning::FFrameAttribute& Out, const UE::Learning::FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5825–5831

```
5821 Захват лямбды — [Lhs]
5827 Вызывает Private::TransformConstantApplyNoTranslationScale( Out.GetAttributeData(), Lhs, In.GetAttributeData())
```

<a id="sym-254404"></a>

## UE::Learning::FrameAttribute::InertializationDistanceConstant

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5834 · function

```
void UE::Learning::FrameAttribute::InertializationDistanceConstant(FFrameAttribute & Out,const FFrameAttribute & LhsPos,const FFrameAttribute & LhsVel,const TArrayView<const float> RhsLoc,const TArrayView<const float> RhsVel,const float BlendTime,const float LocWeight,const float VelWeight)
```

AST · строки 5834–5899

```
5844 Вызывает check(LhsPos.GetChannelNum() == LhsVel.GetChannelNum())
5845 Вызывает check(LhsPos.GetChannelNum() == RhsLoc.Num())
5846 Вызывает check(LhsPos.GetChannelNum() == RhsVel.Num())
5848 Объявляет — const int32 ChannelNum = LhsPos.GetChannelNum();
5850 Если (FrameRangeSet::Equal(LhsPos.FrameRangeSet, LhsVel.FrameRangeSet))
5852   Записывает в Out.FrameRangeSet значение LhsPos.FrameRangeSet
5853   Вызывает Out.AttributeData.SetNumUninitialized({ ChannelNum, LhsPos.GetTotalFrameNum() })
5855   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
5857     Вызывает Private::InertializationDistanceConstant( Out.GetChannelAttributeData(ChannelIdx), LhsPos.GetChannelAttributeData(ChannelIdx), LhsVel.GetChannelAttributeData(ChannelIdx), RhsLoc[ChannelIdx], RhsVel[ChannelIdx], BlendTime, LocWeight, VelWeight)
5868   Завершает вызов без значения
5871 Вызывает BinaryOp(Out, ChannelNum, LhsPos, LhsVel, [RhsLoc, RhsVel, BlendTime, LocWeight, VelWeight]( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 ChannelNum = Out.GetChannelNum(); const int32 RangeNum = RangeLengths.Num(); for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++) { for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::InertializationDistanceConstant( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), RhsLoc[ChannelIdx], RhsVel[ChannelIdx], BlendTime, LocWeight, VelWeight); } } })
```

<a id="sym-254405"></a>

## UE::Learning::FrameAttribute::InertializationDistanceConstant::__anon377f79447c02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5878 · function

```
UE::Learning::FrameAttribute::InertializationDistanceConstant::__anon377f79447c02( FFrameAttribute& Out, const FFrameAttribute& Lhs, const FFrameAttribute& Rhs, const TLearningArrayView<1, const int32> OutRangeOffsets, const TLearningArrayView<1, const int32> LhsRangeOffsets, const TLearningArrayView<1, const int32> RhsRangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5878–5898

```
5871 Захват лямбды — [RhsLoc, RhsVel, BlendTime, LocWeight, VelWeight]
5880 Объявляет — const int32 ChannelNum = Out.GetChannelNum();
5881 Объявляет — const int32 RangeNum = RangeLengths.Num();
5883 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
5885   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5887     Вызывает Private::InertializationDistanceConstant( Out.GetChannelRangeAttributeData(ChannelIdx, OutRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Lhs.GetChannelRangeAttributeData(ChannelIdx, LhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), Rhs.GetChannelRangeAttributeData(ChannelIdx, RhsRangeOffsets[RangeIdx], RangeLengths[RangeIdx]), RhsLoc[ChannelIdx], RhsVel[ChannelIdx], BlendTime, LocWeight, VelWeight)
```

<a id="sym-254406"></a>

## UE::Learning::FrameAttribute::LocationDistanceTraveled

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5901 · function

```
void UE::Learning::FrameAttribute::LocationDistanceTraveled(TArrayView<float> OutDistancesTraveled,const FFrameAttribute & In)
```

AST · строки 5901–5922

```
5903 Вызывает check(In.GetChannelNum() == 3)
5904 Вызывает check(OutDistancesTraveled.Num() == In.FrameRangeSet.GetTotalRangeNum())
5906 Вызывает ReduceOp(In, [&OutDistancesTraveled]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeOffsets.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::LocationDistanceTraveled( OutDistancesTraveled[RangeIdx], In.GetChannelRangeAttributeData(0, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(1, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(2, RangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254407"></a>

## UE::Learning::FrameAttribute::LocationDistanceTraveled::__anon377f79447d02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5909 · function

```
UE::Learning::FrameAttribute::LocationDistanceTraveled::__anon377f79447d02( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5909–5921

```
5906 Захват лямбды — [&OutDistancesTraveled]
5911 Объявляет — const int32 RangeNum = RangeOffsets.Num();
5913 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5915   Вызывает Private::LocationDistanceTraveled( OutDistancesTraveled[RangeIdx], In.GetChannelRangeAttributeData(0, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(1, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(2, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254408"></a>

## UE::Learning::FrameAttribute::QuatAngleTraveled

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5924 · function

```
void UE::Learning::FrameAttribute::QuatAngleTraveled(TArrayView<float> OutAnglesTraveled,const FFrameAttribute & In)
```

AST · строки 5924–5946

```
5926 Вызывает check(In.GetChannelNum() == 4)
5927 Вызывает check(OutAnglesTraveled.Num() == In.FrameRangeSet.GetTotalRangeNum())
5929 Вызывает ReduceOp(In, [&OutAnglesTraveled]( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths) { const int32 RangeNum = RangeOffsets.Num(); for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++) { Private::QuatAngleTraveled( OutAnglesTraveled[RangeIdx], In.GetChannelRangeAttributeData(0, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(1, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(2, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(3, RangeOffsets[RangeIdx], RangeLengths[RangeIdx])); } })
```

<a id="sym-254409"></a>

## UE::Learning::FrameAttribute::QuatAngleTraveled::__anon377f79447e02

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5932 · function

```
UE::Learning::FrameAttribute::QuatAngleTraveled::__anon377f79447e02( const FFrameAttribute& In, const TLearningArrayView<1, const int32> RangeOffsets, const TLearningArrayView<1, const int32> RangeLengths)
```

Лямбда AST · строки 5932–5945

```
5929 Захват лямбды — [&OutAnglesTraveled]
5934 Объявляет — const int32 RangeNum = RangeOffsets.Num();
5936 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5938   Вызывает Private::QuatAngleTraveled( OutAnglesTraveled[RangeIdx], In.GetChannelRangeAttributeData(0, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(1, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(2, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]), In.GetChannelRangeAttributeData(3, RangeOffsets[RangeIdx], RangeLengths[RangeIdx]))
```

<a id="sym-254410"></a>

## UE::Learning::FrameAttribute::ExtractPhase

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 5949 · function

```
void UE::Learning::FrameAttribute::ExtractPhase(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const FFrameSet & ZeroPhaseFrames,const FFrameSet & HalfPhaseFrames,const EPhaseExtrapolationMode Extrapolation)
```

AST · строки 5949–6148

```
5956 Записывает в Out.FrameRangeSet значение FrameRangeSet
5957 Вызывает Out.AttributeData.SetNumUninitialized({ 1, FrameRangeSet.GetTotalFrameNum() })
5959 Объявляет — FFrameSet LhsFrames;
5959 Вызывает FrameRangeSet::Intersection(LhsFrames, ZeroPhaseFrames, FrameRangeSet)
5960 Объявляет — FFrameSet RhsFrames;
5960 Вызывает FrameRangeSet::Intersection(RhsFrames, HalfPhaseFrames, FrameRangeSet)
5962 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
5964 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
5966   Объявляет — const int32 SequenceIdx = FrameRangeSet.GetEntrySequence(EntryIdx);
5967   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
5969   Объявляет — const int32 LhsEntryIdx = LhsFrames.FindSequenceEntry(SequenceIdx);
5970   Объявляет — const int32 RhsEntryIdx = RhsFrames.FindSequenceEntry(SequenceIdx);
5973   Если (RhsEntryIdx == INDEX_NONE)
5975     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5977       Вызывает Array::Set(Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx), 0.0f)
5979     Переходит к следующей итерации — continue;
5983   Если (LhsEntryIdx == INDEX_NONE)
5985     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5987       Вызывает Array::Set(Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx), UE_PI)
5989     Переходит к следующей итерации — continue;
5992   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
5994     Объявляет — const int32 RangeStart = FrameRangeSet.GetEntryRangeStart(EntryIdx, RangeIdx);
5995     Объявляет — const int32 RangeStop = FrameRangeSet.GetEntryRangeStop(EntryIdx, RangeIdx);
5996     Объявляет — const int32 RangeLength = FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx);
5998     Объявляет — int32 LhsStart = 0, RhsStart = 0;
5999     Объявляет — int32 LhsFrameNum = 0, RhsFrameNum = 0;
6000     Вызывает LhsFrames.FindFramesInRange(LhsStart, LhsFrameNum, LhsEntryIdx, RangeStart, RangeLength)
6001     Вызывает RhsFrames.FindFramesInRange(RhsStart, RhsFrameNum, RhsEntryIdx, RangeStart, RangeLength)
6003     Объявляет — int32 LhsIdx = LhsStart;
6004     Объявляет — int32 RhsIdx = RhsStart;
6008     Если (RhsFrameNum == 0)
6010       Вызывает Array::Set(Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx), 0.0f)
6011       Переходит к следующей итерации — continue;
6014     Если (LhsFrameNum == 0)
6016       Вызывает Array::Set(Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx), UE_PI)
6017       Переходит к следующей итерации — continue;
6020     Объявляет — int32 LhsFrame = LhsFrames.GetEntryFrame(LhsEntryIdx, LhsIdx);
6021     Объявляет — int32 RhsFrame = RhsFrames.GetEntryFrame(RhsEntryIdx, RhsIdx);
6022     Объявляет — int32 LastFrame = RangeStart;
6023     Объявляет — int32 InitialFrame = INDEX_NONE;
6024     Объявляет — bool bLhsActive = false;
6027     Если (LhsFrame < RhsFrame)
6029       Записывает в InitialFrame значение LhsFrame
6030       Записывает в LastFrame значение LhsFrame
6031       Записывает в bLhsActive значение true
6032       Операция — LhsIdx++
6034     Иначе
6036       Записывает в InitialFrame значение RhsFrame
6037       Записывает в LastFrame значение RhsFrame
6038       Записывает в bLhsActive значение false
6039       Операция — RhsIdx++
6043     Цикл с условием — while (LhsIdx < LhsStart + LhsFrameNum && RhsIdx < RhsStart + RhsFrameNum)
6045       Записывает в LhsFrame значение LhsFrames.GetEntryFrame(LhsEntryIdx, LhsIdx)
6046       Записывает в RhsFrame значение RhsFrames.GetEntryFrame(RhsEntryIdx, RhsIdx)
6048       Если (LhsFrame < RhsFrame)
6050         Если (!bLhsActive)
6052           Цикл — for (int32 Idx = 0; Idx < LhsFrame - LastFrame + 1; Idx++)
6054             Записывает в Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - RangeStart + Idx] значение FMath::Wrap(FMath::Lerp(UE_PI, UE_TWO_PI, (float)(Idx) / FMath::Max(LhsFrame - LastFrame, UE_SMALL_NUMBER)), -UE_PI, UE_PI)
6057           Записывает в LastFrame значение LhsFrame
6058           Записывает в bLhsActive значение true
6060         Операция — LhsIdx++
6062       Иначе
6064         Если (bLhsActive)
6066           Цикл — for (int32 Idx = 0; Idx < RhsFrame - LastFrame + 1; Idx++)
6068             Записывает в Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - RangeStart + Idx] значение FMath::Lerp(0.0f, UE_PI, (float)(Idx) / FMath::Max(RhsFrame - LastFrame, UE_SMALL_NUMBER))
6071           Записывает в LastFrame значение RhsFrame
6072           Записывает в bLhsActive значение false
6074         Операция — RhsIdx++
6079     Цикл с условием — while (LhsIdx < LhsStart + LhsFrameNum)
6081       Записывает в LhsFrame значение LhsFrames.GetEntryFrame(LhsEntryIdx, LhsIdx)
6083       Если (!bLhsActive)
6085         Цикл — for (int32 Idx = 0; Idx < LhsFrame - LastFrame + 1; Idx++)
6087           Записывает в Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - RangeStart + Idx] значение FMath::Wrap(FMath::Lerp(UE_PI, UE_TWO_PI, (float)(Idx) / FMath::Max(LhsFrame - LastFrame, UE_SMALL_NUMBER)), -UE_PI, UE_PI)
6090         Записывает в LastFrame значение LhsFrame
6091         Записывает в bLhsActive значение true
6093       Операция — LhsIdx++
6097     Цикл с условием — while (RhsIdx < RhsStart + RhsFrameNum)
6099       Записывает в RhsFrame значение RhsFrames.GetEntryFrame(RhsEntryIdx, RhsIdx)
6101       Если (bLhsActive)
6103         Цикл — for (int32 Idx = 0; Idx < RhsFrame - LastFrame + 1; Idx++)
6105           Записывает в Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - RangeStart + Idx] значение FMath::Lerp(0.0f, UE_PI, (float)(Idx) / FMath::Max(RhsFrame - LastFrame, UE_SMALL_NUMBER))
6108         Записывает в LastFrame значение RhsFrame
6109         Записывает в bLhsActive значение false
6111       Операция — RhsIdx++
6116     Если (Extrapolation == EPhaseExtrapolationMode::Repeat)
6118       Объявляет — const float InitialValue = Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[InitialFrame - RangeStart];
6119       Вызывает Array::Set(Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx).Slice(0, InitialFrame - RangeStart), InitialValue)
6121       Объявляет — const float FinalValue = Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - RangeStart];
6122       Вызывает Array::Set(Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx).Slice(LastFrame - RangeStart, RangeStop - LastFrame), FinalValue)
6124     Иначе
6124       Если (Extrapolation == EPhaseExtrapolationMode::Extrapolate)
6126         Объявляет — const float InitialValue0 = Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[InitialFrame + 0 - RangeStart];
6127         Объявляет — const float InitialValue1 = Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[InitialFrame + 1 - RangeStart];
6128         Цикл — for (int32 Idx = 0; Idx < InitialFrame - RangeStart; Idx++)
6130           Записывает в Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[Idx] значение FMath::Wrap( InitialValue0 - (InitialFrame - RangeStart - Idx) * (InitialValue1 - InitialValue0), -UE_PI, UE_PI)
6134         Объявляет — const float FinalValue0 = Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - 1 - RangeStart];
6135         Объявляет — const float FinalValue1 = Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - 0 - RangeStart];
6136         Цикл — for (int32 Idx = 0; Idx < RangeStop - LastFrame; Idx++)
6138           Записывает в Out.GetChannelEntryRangeAttributeData(0, EntryIdx, RangeIdx)[LastFrame - RangeStart + Idx] значение FMath::Wrap( FinalValue0 + (Idx + 1) * (FinalValue1 - FinalValue0), -UE_PI, UE_PI)
6142       Иначе
6144         Вызывает checkNoEntry()
```

<a id="sym-254411"></a>

## UE::Learning::FrameRangeSet::Private::ContainsSorted

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 16 · function

```
bool UE::Learning::FrameRangeSet::Private::ContainsSorted(const TLearningArrayView<1,const int32> Elements,const int32 Element)
```

AST · строки 16–55

```
18 Объявляет — const int32 Num = Elements.Num();
20 Ветка препроцессора — #if UE_LEARNING_ISPC
21   Возвращает ispc::LearningContainsSorted(Elements.GetData(), Element, Num)
22   Ветка препроцессора — #else
23     Если (Num <= 512)
25       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
27         Если (Elements[Idx] == Element)
27           Возвращает true
29       Возвращает false
32     Объявляет — int32 Low = 0;
33     Объявляет — int32 High = Num - 1;
35     Цикл с условием — while (Low <= High)
37       Объявляет — const int32 Mid = Low + (High - Low) / 2;
39       Если (Elements[Mid] == Element)
41         Возвращает true
43       Иначе
43         Если (Elements[Mid] < Element)
45           Записывает в Low значение Mid + 1
47         Иначе
49           Записывает в High значение Mid - 1
53     Возвращает false
```

<a id="sym-254412"></a>

## UE::Learning::FrameRangeSet::Private::FindSorted

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 57 · function

```
int32 UE::Learning::FrameRangeSet::Private::FindSorted(const TLearningArrayView<1,const int32> Elements,const int32 Element)
```

AST · строки 57–96

```
59 Объявляет — const int32 Num = Elements.Num();
61 Ветка препроцессора — #if UE_LEARNING_ISPC
62   Возвращает ispc::LearningFindSorted(Elements.GetData(), Element, Num)
63   Ветка препроцессора — #else
64     Если (Num <= 512)
66       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
68         Если (Elements[Idx] == Element)
68           Возвращает Idx
70       Возвращает INDEX_NONE
73     Объявляет — int32 Low = 0;
74     Объявляет — int32 High = Num - 1;
76     Цикл с условием — while (Low <= High)
78       Объявляет — const int32 Mid = Low + (High - Low) / 2;
80       Если (Elements[Mid] == Element)
82         Возвращает Mid
84       Иначе
84         Если (Elements[Mid] < Element)
86           Записывает в Low значение Mid + 1
88         Иначе
90           Записывает в High значение Mid - 1
94     Возвращает INDEX_NONE
```

<a id="sym-254413"></a>

## UE::Learning::FrameRangeSet::Private::FramesCheck

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 98 · function

```
void UE::Learning::FrameRangeSet::Private::FramesCheck(const TLearningArrayView<1,const int32> Frames)
```

AST · строки 98–105

```
100 Объявляет — const int32 FrameNum = Frames.Num();
101 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum - 1; FrameIdx++)
103   Вызывает check(Frames[FrameIdx + 0] < Frames[FrameIdx + 1])
```

<a id="sym-254414"></a>

## UE::Learning::FrameRangeSet::Private::RangesCheck

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 107 · function

```
void UE::Learning::FrameRangeSet::Private::RangesCheck(const TLearningArrayView<1,const int32> Starts,const TLearningArrayView<1,const int32> Lengths)
```

AST · строки 107–120

```
111 Вызывает check(Starts.Num() == Lengths.Num())
113 Объявляет — const int32 RangeNum = Starts.Num();
114 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum - 1; RangeIdx++)
116   Вызывает check(Lengths[RangeIdx + 0] > 0)
117   Вызывает check(Lengths[RangeIdx + 1] > 0)
118   Вызывает check(Starts[RangeIdx + 0] + Lengths[RangeIdx + 0] <= Starts[RangeIdx + 1])
```

<a id="sym-254415"></a>

## UE::Learning::FrameRangeSet::Private::OffsetsCheck

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 122 · function

```
void UE::Learning::FrameRangeSet::Private::OffsetsCheck(const TLearningArrayView<1,const int32> Offsets,const int32 MinimumOffset,const int32 MaximumOffset)
```

AST · строки 122–136

```
127 Объявляет — const int32 FrameNum = Offsets.Num();
128 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum - 1; FrameIdx++)
130   Вызывает check(Offsets[FrameIdx + 0] >= MinimumOffset)
131   Вызывает check(Offsets[FrameIdx + 1] >= MinimumOffset)
132   Вызывает check(Offsets[FrameIdx + 0] < MaximumOffset)
133   Вызывает check(Offsets[FrameIdx + 1] < MaximumOffset)
134   Вызывает check(Offsets[FrameIdx + 0] < Offsets[FrameIdx + 1])
```

<a id="sym-254416"></a>

## UE::Learning::FrameRangeSet::Private::ComputeRangeOffsets

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 138 · function

```
void UE::Learning::FrameRangeSet::Private::ComputeRangeOffsets(TLearningArrayView<1,int32> Offsets,const TLearningArrayView<1,const int32> Lengths,const int32 InitialOffset=0)
```

AST · строки 138–160

```
143 Вызывает check(Offsets.Num() == Lengths.Num())
145 Ветка препроцессора — #if UE_LEARNING_ISPC
146   Возвращает ispc::LearningComputeRangeOffsets( Offsets.GetData(), Lengths.GetData(), Lengths.Num(), InitialOffset)
151   Ветка препроцессора — #else
152     Объявляет — const int32 RangeNum = Lengths.Num();
153     Объявляет — int32 Offset = InitialOffset;
154     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
156       Записывает в Offsets[RangeIdx] значение Offset
157       Обновляет Offset операцией += с Lengths[RangeIdx]
```

<a id="sym-254417"></a>

## UE::Learning::FrameRangeSet::Private::FramesCopy

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 162 · function

```
void UE::Learning::FrameRangeSet::Private::FramesCopy(const TLearningArrayView<1,int32> DstFrames,const TLearningArrayView<1,const int32> SrcFrames)
```

AST · строки 162–181

```
166 Вызывает check(DstFrames.Num() == SrcFrames.Num())
168 Ветка препроцессора — #if UE_LEARNING_ISPC
169   Возвращает ispc::LearningFramesCopy( DstFrames.GetData(), SrcFrames.GetData(), DstFrames.Num())
173   Ветка препроцессора — #else
175     Объявляет — const int32 FrameNum = DstFrames.Num();
176     Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
178       Записывает в DstFrames[FrameIdx] значение SrcFrames[FrameIdx]
```

<a id="sym-254418"></a>

## UE::Learning::FrameRangeSet::Private::RangesCopy

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 183 · function

```
void UE::Learning::FrameRangeSet::Private::RangesCopy(const TLearningArrayView<1,int32> DstStarts,const TLearningArrayView<1,int32> DstLengths,const TLearningArrayView<1,const int32> SrcStarts,const TLearningArrayView<1,const int32> SrcLengths)
```

AST · строки 183–209

```
189 Вызывает check(DstStarts.Num() == DstLengths.Num())
190 Вызывает check(SrcStarts.Num() == SrcLengths.Num())
191 Вызывает check(DstStarts.Num() == SrcStarts.Num())
193 Ветка препроцессора — #if UE_LEARNING_ISPC
194   Возвращает ispc::LearningRangesCopy( DstStarts.GetData(), DstLengths.GetData(), SrcStarts.GetData(), SrcLengths.GetData(), DstStarts.Num())
200   Ветка препроцессора — #else
202     Объявляет — const int32 RangeNum = DstStarts.Num();
203     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
205       Записывает в DstStarts[RangeIdx] значение SrcStarts[RangeIdx]
206       Записывает в DstLengths[RangeIdx] значение SrcLengths[RangeIdx]
```

<a id="sym-254419"></a>

## UE::Learning::FrameRangeSet::Private::RangesCopyFrames

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 211 · function

```
void UE::Learning::FrameRangeSet::Private::RangesCopyFrames(const TLearningArrayView<1,int32> DstStarts,const TLearningArrayView<1,int32> DstLengths,const TLearningArrayView<1,const int32> SrcFrames)
```

AST · строки 211–233

```
216 Вызывает check(DstStarts.Num() == DstLengths.Num())
217 Вызывает check(DstStarts.Num() == SrcFrames.Num())
219 Ветка препроцессора — #if UE_LEARNING_ISPC
220   Возвращает ispc::LearningRangesCopyFrames( DstStarts.GetData(), DstLengths.GetData(), SrcFrames.GetData(), DstStarts.Num())
225   Ветка препроцессора — #else
226     Объявляет — const int32 RangeNum = DstStarts.Num();
227     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
229       Записывает в DstStarts[RangeIdx] значение SrcFrames[RangeIdx]
230       Записывает в DstLengths[RangeIdx] значение 1
```

<a id="sym-254420"></a>

## UE::Learning::FrameRangeSet::Private::RangesEqual

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 235 · function

```
bool UE::Learning::FrameRangeSet::Private::RangesEqual(const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 235–266

```
241 Вызывает check(LhsStarts.Num() == LhsLengths.Num())
242 Вызывает check(RhsStarts.Num() == RhsLengths.Num())
244 Ветка препроцессора — #if UE_LEARNING_ISPC
245   Возвращает ispc::LearningRangesEqual( LhsStarts.GetData(), LhsLengths.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsStarts.Num(), RhsStarts.Num())
252   Ветка препроцессора — #else
253     Если (LhsStarts.Num() != RhsStarts.Num())
253       Возвращает false
255     Объявляет — const int32 RangeNum = LhsStarts.Num();
256     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
258       Если (LhsStarts[RangeIdx] != RhsStarts[RangeIdx] || LhsLengths[RangeIdx] != RhsLengths[RangeIdx])
260         Возвращает false
264     Возвращает true
```

<a id="sym-254421"></a>

## UE::Learning::FrameRangeSet::Private::RangesContains

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 268 · function

```
bool UE::Learning::FrameRangeSet::Private::RangesContains(const TLearningArrayView<1,const int32> Starts,const TLearningArrayView<1,const int32> Lengths,const int32 Frame)
```

AST · строки 268–292

```
273 Вызывает check(Starts.Num() == Lengths.Num())
275 Ветка препроцессора — #if UE_LEARNING_ISPC
276   Возвращает ispc::LearningRangesContains( Starts.GetData(), Lengths.GetData(), Frame, Starts.Num())
281   Ветка препроцессора — #else
282     Объявляет — const int32 RangeNum = Starts.Num();
283     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
285       Если (Frame >= Starts[RangeIdx] && Frame < Starts[RangeIdx] + Lengths[RangeIdx])
287         Возвращает true
290     Возвращает false
```

<a id="sym-254422"></a>

## UE::Learning::FrameRangeSet::Private::RangesIntersectsRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 294 · function

```
bool UE::Learning::FrameRangeSet::Private::RangesIntersectsRange(const TLearningArrayView<1,const int32> Starts,const TLearningArrayView<1,const int32> Lengths,const int32 Start,const int32 Length)
```

AST · строки 294–320

```
300 Вызывает check(Starts.Num() == Lengths.Num())
302 Ветка препроцессора — #if UE_LEARNING_ISPC
303   Возвращает ispc::LearningRangesIntersectsRange( Starts.GetData(), Lengths.GetData(), Start, Length, Starts.Num())
309   Ветка препроцессора — #else
310     Объявляет — const int32 RangeNum = Starts.Num();
311     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
313       Если (Starts[RangeIdx] < Start + Length && Start < Starts[RangeIdx] + Lengths[RangeIdx])
315         Возвращает true
318     Возвращает false
```

<a id="sym-254423"></a>

## UE::Learning::FrameRangeSet::Private::RangesContainsRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 322 · function

```
bool UE::Learning::FrameRangeSet::Private::RangesContainsRange(const TLearningArrayView<1,const int32> Starts,const TLearningArrayView<1,const int32> Lengths,const int32 Start,const int32 Length)
```

AST · строки 322–348

```
328 Вызывает check(Starts.Num() == Lengths.Num())
330 Ветка препроцессора — #if UE_LEARNING_ISPC
331   Возвращает ispc::LearningRangesContainsRange( Starts.GetData(), Lengths.GetData(), Start, Length, Starts.Num())
337   Ветка препроцессора — #else
338     Объявляет — const int32 RangeNum = Starts.Num();
339     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
341       Если (Starts[RangeIdx] <= Start && Start + Length <= Starts[RangeIdx] + Lengths[RangeIdx])
343         Возвращает true
346     Возвращает false
```

<a id="sym-254424"></a>

## UE::Learning::FrameRangeSet::Private::RangesContainsTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 350 · function

```
bool UE::Learning::FrameRangeSet::Private::RangesContainsTime(const TLearningArrayView<1,const int32> Starts,const TLearningArrayView<1,const int32> Lengths,const float Time,const float FrameDeltaTime,const float Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 350–381

```
357 Вызывает check(Starts.Num() == Lengths.Num())
359 Ветка препроцессора — #if UE_LEARNING_ISPC
360   Возвращает ispc::LearningRangesContainsTime( Starts.GetData(), Lengths.GetData(), Starts.Num(), Time, FrameDeltaTime, Tolerance)
367   Ветка препроцессора — #else
368     Объявляет — const int32 RangeNum = Starts.Num();
369     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
371       Объявляет — const float StartTime = Starts[RangeIdx] * FrameDeltaTime;
372       Объявляет — const float EndTime = (Starts[RangeIdx] + Lengths[RangeIdx] - 1) * FrameDeltaTime;
374       Если (Time >= StartTime - Tolerance && Time < EndTime + Tolerance)
376         Возвращает true
379     Возвращает false
```

<a id="sym-254425"></a>

## UE::Learning::FrameRangeSet::Private::RangesFind

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 383 · function

```
bool UE::Learning::FrameRangeSet::Private::RangesFind(int32 & OutRangeIdx,int32 & OutRangeFrame,const TLearningArrayView<1,const int32> Starts,const TLearningArrayView<1,const int32> Lengths,const int32 Frame)
```

AST · строки 383–416

```
390 Вызывает check(Starts.Num() == Lengths.Num())
392 Ветка препроцессора — #if UE_LEARNING_ISPC
393   Возвращает ispc::LearningRangesFind( OutRangeIdx, OutRangeFrame, Starts.GetData(), Lengths.GetData(), Frame, Starts.Num())
400   Ветка препроцессора — #else
401     Объявляет — const int32 RangeNum = Starts.Num();
402     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
404       Если (Frame >= Starts[RangeIdx] && Frame < Starts[RangeIdx] + Lengths[RangeIdx])
406         Записывает в OutRangeIdx значение RangeIdx
407         Записывает в OutRangeFrame значение Frame - Starts[RangeIdx]
408         Возвращает true
412     Записывает в OutRangeIdx значение INDEX_NONE
413     Записывает в OutRangeFrame значение INDEX_NONE
414     Возвращает false
```

<a id="sym-254426"></a>

## UE::Learning::FrameRangeSet::Private::RangesFindTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 418 · function

```
bool UE::Learning::FrameRangeSet::Private::RangesFindTime(int32 & OutRangeIdx,float & OutRangeTime,const TLearningArrayView<1,const int32> Starts,const TLearningArrayView<1,const int32> Lengths,const float Time,const float FrameDeltaTime,const float Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 418–459

```
427 Вызывает check(Starts.Num() == Lengths.Num())
429 Ветка препроцессора — #if UE_LEARNING_ISPC
430   Возвращает ispc::LearningRangesFindTime( OutRangeIdx, OutRangeTime, Starts.GetData(), Lengths.GetData(), Starts.Num(), Time, FrameDeltaTime, Tolerance)
439   Ветка препроцессора — #else
440     Объявляет — const int32 RangeNum = Starts.Num();
441     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
443       Объявляет — const float StartTime = Starts[RangeIdx] * FrameDeltaTime;
444       Объявляет — const float EndTime = (Starts[RangeIdx] + Lengths[RangeIdx] - 1) * FrameDeltaTime;
445       Объявляет — const float Duration = (Lengths[RangeIdx] - 1) * FrameDeltaTime;
447       Если (Time >= StartTime - Tolerance && Time < EndTime + Tolerance)
449         Записывает в OutRangeIdx значение RangeIdx
450         Записывает в OutRangeTime значение FMath::Clamp(Time - StartTime, 0.0f, Duration)
451         Возвращает true
455     Записывает в OutRangeIdx значение INDEX_NONE
456     Записывает в OutRangeTime значение -1.0f
457     Возвращает false
```

<a id="sym-254427"></a>

## UE::Learning::FrameRangeSet::Private::FramesRangesUnion

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 462 · function

```
int32 UE::Learning::FrameRangeSet::Private::FramesRangesUnion(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,const TLearningArrayView<1,const int32> LhsFrames,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 462–653

```
469 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::FramesRangesUnion)
471 Ветка препроцессора — #if UE_LEARNING_ISPC
472   Возвращает ispc::LearningFramesRangesUnion( OutStarts.GetData(), OutLengths.GetData(), LhsFrames.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsFrames.Num(), RhsStarts.Num())
480   Ветка препроцессора — #else
481     Вызывает FramesCheck(LhsFrames)
482     Вызывает RangesCheck(RhsStarts, RhsLengths)
484     Если (LhsFrames.IsEmpty())
486       Вызывает RangesCopy( OutStarts.Slice(0, RhsStarts.Num()), OutLengths.Slice(0, RhsLengths.Num()), RhsStarts, RhsLengths)
492       Возвращает RhsLengths.Num()
495     Если (RhsStarts.IsEmpty())
497       Вызывает RangesCopyFrames( OutStarts.Slice(0, LhsFrames.Num()), OutLengths.Slice(0, LhsFrames.Num()), LhsFrames)
502       Возвращает LhsFrames.Num()
506     Объявляет — const int32 LhsNum = LhsFrames.Num();
507     Объявляет — const int32 RhsNum = RhsStarts.Num();
510     Объявляет — bool bOutActive = false;
511     Объявляет — bool bLhsActive = false;
512     Объявляет — bool bRhsActive = false;
515     Объявляет — int32 LhsIndex = 0;
516     Объявляет — int32 RhsIndex = 0;
517     Объявляет — int32 OutIndex = 0;
520     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum * 2)
523       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
524       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
527       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsFrames[LhsIndex / 2] : LhsFrames[LhsIndex / 2] + 1;
528       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
531       Если (LhsT < RhsT)
534         Если (!bOutActive && bLhsActiveNext)
536           Записывает в bOutActive значение true
537           Записывает в OutStarts[OutIndex] значение LhsT
540         Иначе
540           Если (bOutActive && !bLhsActiveNext && !bRhsActive)
543             Записывает в bOutActive значение false
544             Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
545             Операция — OutIndex++
548         Записывает в bLhsActive значение bLhsActiveNext
549         Операция — LhsIndex++
552       Иначе
552         Если (RhsT < LhsT)
555           Если (!bOutActive && bRhsActiveNext)
557             Записывает в bOutActive значение true
558             Записывает в OutStarts[OutIndex] значение RhsT
561           Иначе
561             Если (bOutActive && !bLhsActive && !bRhsActiveNext)
563               Записывает в bOutActive значение false
564               Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
565               Операция — OutIndex++
568           Записывает в bRhsActive значение bRhsActiveNext
569           Операция — RhsIndex++
572         Иначе
574           Вызывает check(LhsT == RhsT)
577           Если (!bOutActive && (bLhsActiveNext || bRhsActiveNext))
579             Записывает в bOutActive значение true
580             Записывает в OutStarts[OutIndex] значение LhsT
583           Иначе
583             Если (bOutActive && !(bLhsActiveNext || bRhsActiveNext))
585               Записывает в bOutActive значение false
586               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
587               Операция — OutIndex++
590           Записывает в bLhsActive значение bLhsActiveNext
591           Записывает в bRhsActive значение bRhsActiveNext
592           Операция — LhsIndex++
592           Операция — RhsIndex++
597     Цикл с условием — while (LhsIndex < LhsNum * 2)
599       Вызывает check(RhsIndex == RhsNum * 2)
601       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
602       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsFrames[LhsIndex / 2] : LhsFrames[LhsIndex / 2] + 1;
605       Если (!bOutActive && bLhsActiveNext)
607         Записывает в bOutActive значение true
608         Записывает в OutStarts[OutIndex] значение LhsT
611       Иначе
611         Если (bOutActive && !bLhsActiveNext)
613           Записывает в bOutActive значение false
614           Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
615           Операция — OutIndex++
618       Записывает в bLhsActive значение bLhsActiveNext
619       Операция — LhsIndex++
623     Цикл с условием — while (RhsIndex < RhsNum * 2)
625       Вызывает check(LhsIndex == LhsNum * 2)
627       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
628       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
631       Если (!bOutActive && bRhsActiveNext)
633         Записывает в bOutActive значение true
634         Записывает в OutStarts[OutIndex] значение RhsT
637       Иначе
637         Если (bOutActive && !bRhsActiveNext)
639           Записывает в bOutActive значение false
640           Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
641           Операция — OutIndex++
644       Записывает в bRhsActive значение bRhsActiveNext
645       Операция — RhsIndex++
648     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
651     Возвращает OutIndex
```

<a id="sym-254428"></a>

## UE::Learning::FrameRangeSet::Private::FramesRangesIntersection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 655 · function

```
int32 UE::Learning::FrameRangeSet::Private::FramesRangesIntersection(TLearningArrayView<1,int32> OutFrames,const TLearningArrayView<1,const int32> LhsFrames,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 655–742

```
661 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::FramesRangesIntersection)
663 Ветка препроцессора — #if UE_LEARNING_ISPC
664   Возвращает ispc::LearningFramesRangesIntersection( OutFrames.GetData(), LhsFrames.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsFrames.Num(), RhsStarts.Num())
671   Ветка препроцессора — #else
672     Вызывает FramesCheck(LhsFrames)
673     Вызывает RangesCheck(RhsStarts, RhsLengths)
675     Если (LhsFrames.IsEmpty())
675       Возвращает 0
676     Если (RhsStarts.IsEmpty())
676       Возвращает 0
679     Объявляет — const int32 LhsNum = LhsFrames.Num();
680     Объявляет — const int32 RhsNum = RhsStarts.Num();
683     Объявляет — bool bRhsActive = false;
686     Объявляет — int32 LhsIndex = 0;
687     Объявляет — int32 RhsIndex = 0;
688     Объявляет — int32 OutIndex = 0;
691     Цикл с условием — while (LhsIndex < LhsNum && RhsIndex < RhsNum * 2)
694       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
697       Объявляет — const int32 LhsT = LhsFrames[LhsIndex];
698       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
701       Если (LhsT < RhsT)
704         Если (bRhsActive)
706           Записывает в OutFrames[OutIndex] значение LhsT
707           Операция — OutIndex++
710         Операция — LhsIndex++
713       Иначе
713         Если (RhsT < LhsT)
715           Записывает в bRhsActive значение bRhsActiveNext
716           Операция — RhsIndex++
719         Иначе
721           Вызывает check(LhsT == RhsT)
723           Записывает в bRhsActive значение bRhsActiveNext
724           Операция — RhsIndex++
727           Если (bRhsActive)
729             Записывает в OutFrames[OutIndex] значение LhsT
730             Операция — OutIndex++
733           Операция — LhsIndex++
737     Вызывает FramesCheck(OutFrames.Slice(0, OutIndex))
740     Возвращает OutIndex
```

<a id="sym-254429"></a>

## UE::Learning::FrameRangeSet::Private::FramesRangesDifference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 744 · function

```
int32 UE::Learning::FrameRangeSet::Private::FramesRangesDifference(TLearningArrayView<1,int32> OutFrames,const TLearningArrayView<1,const int32> LhsFrames,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 744–836

```
750 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::FramesRangesDifference)
752 Ветка препроцессора — #if UE_LEARNING_ISPC
753   Возвращает ispc::LearningFramesRangesDifference( OutFrames.GetData(), LhsFrames.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsFrames.Num(), RhsStarts.Num())
760   Ветка препроцессора — #else
761     Вызывает FramesCheck(LhsFrames)
762     Вызывает RangesCheck(RhsStarts, RhsLengths)
764     Если (LhsFrames.IsEmpty())
764       Возвращает 0
766     Если (RhsStarts.IsEmpty())
768       Вызывает FramesCopy(OutFrames.Slice(0, LhsFrames.Num()), LhsFrames)
769       Возвращает LhsFrames.Num()
773     Объявляет — const int32 LhsNum = LhsFrames.Num();
774     Объявляет — const int32 RhsNum = RhsStarts.Num();
777     Объявляет — bool bRhsActive = false;
780     Объявляет — int32 LhsIndex = 0;
781     Объявляет — int32 RhsIndex = 0;
782     Объявляет — int32 OutIndex = 0;
785     Цикл с условием — while (LhsIndex < LhsNum && RhsIndex < RhsNum * 2)
788       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
791       Объявляет — const int32 LhsT = LhsFrames[LhsIndex];
792       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
795       Если (LhsT < RhsT)
798         Если (!bRhsActive)
800           Записывает в OutFrames[OutIndex] значение LhsT
801           Операция — OutIndex++
804         Операция — LhsIndex++
807       Иначе
807         Если (RhsT < LhsT)
809           Записывает в bRhsActive значение bRhsActiveNext
810           Операция — RhsIndex++
813         Иначе
815           Вызывает check(LhsT == RhsT)
817           Записывает в bRhsActive значение bRhsActiveNext
818           Операция — RhsIndex++
821           Если (!bRhsActive)
823             Записывает в OutFrames[OutIndex] значение LhsT
824             Операция — OutIndex++
827           Операция — LhsIndex++
831     Вызывает FramesCheck(OutFrames.Slice(0, OutIndex))
834     Возвращает OutIndex
```

<a id="sym-254430"></a>

## UE::Learning::FrameRangeSet::Private::RangesFramesDifference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 839 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesFramesDifference(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsFrames)
```

AST · строки 839–993

```
846 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::RangesFramesDifference)
848 Ветка препроцессора — #if UE_LEARNING_ISPC
849   Возвращает ispc::LearningRangesFramesDifference( OutStarts.GetData(), OutLengths.GetData(), LhsStarts.GetData(), LhsLengths.GetData(), RhsFrames.GetData(), LhsStarts.Num(), RhsFrames.Num())
857   Ветка препроцессора — #else
858     Вызывает RangesCheck(LhsStarts, LhsLengths)
859     Вызывает FramesCheck(RhsFrames)
861     Если (LhsStarts.IsEmpty())
861       Возвращает 0
863     Если (RhsFrames.IsEmpty())
865       Вызывает RangesCopy( OutStarts.Slice(0, LhsStarts.Num()), OutLengths.Slice(0, LhsLengths.Num()), LhsStarts, LhsLengths)
871       Возвращает LhsLengths.Num()
875     Объявляет — const int32 LhsNum = LhsStarts.Num();
876     Объявляет — const int32 RhsNum = RhsFrames.Num();
879     Объявляет — bool bOutActive = false;
880     Объявляет — bool bLhsActive = false;
881     Объявляет — bool bRhsActive = false;
884     Объявляет — int32 LhsIndex = 0;
885     Объявляет — int32 RhsIndex = 0;
886     Объявляет — int32 OutIndex = 0;
889     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum * 2)
892       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
893       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
896       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
897       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsFrames[RhsIndex / 2] : RhsFrames[RhsIndex / 2] + 1;
900       Если (LhsT < RhsT)
903         Если (!bOutActive && !bRhsActive && bLhsActiveNext)
905           Записывает в bOutActive значение true
906           Записывает в OutStarts[OutIndex] значение LhsT
909         Иначе
909           Если (bOutActive && !bLhsActiveNext)
911             Записывает в bOutActive значение false
912             Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
913             Операция — OutIndex++
916         Записывает в bLhsActive значение bLhsActiveNext
917         Операция — LhsIndex++
920       Иначе
920         Если (RhsT < LhsT)
923           Если (!bOutActive && bLhsActive && !bRhsActiveNext)
925             Записывает в bOutActive значение true
926             Записывает в OutStarts[OutIndex] значение RhsT
929           Иначе
929             Если (bOutActive && bRhsActiveNext)
931               Записывает в bOutActive значение false
932               Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
933               Операция — OutIndex++
936           Записывает в bRhsActive значение bRhsActiveNext
937           Операция — RhsIndex++
940         Иначе
942           Вызывает check(LhsT == RhsT)
945           Если (!bOutActive && bLhsActiveNext && !bRhsActiveNext)
947             Записывает в bOutActive значение true
948             Записывает в OutStarts[OutIndex] значение LhsT
951           Иначе
951             Если (bOutActive && bRhsActiveNext)
953               Записывает в bOutActive значение false
954               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
955               Операция — OutIndex++
958           Записывает в bLhsActive значение bLhsActiveNext
959           Записывает в bRhsActive значение bRhsActiveNext
960           Операция — LhsIndex++
960           Операция — RhsIndex++
965     Цикл с условием — while (LhsIndex < LhsNum * 2)
967       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
968       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
971       Если (!bOutActive && bLhsActiveNext)
973         Записывает в bOutActive значение true
974         Записывает в OutStarts[OutIndex] значение LhsT
977       Иначе
977         Если (bOutActive && !bLhsActiveNext)
979           Записывает в bOutActive значение false
980           Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
981           Операция — OutIndex++
984       Записывает в bLhsActive значение bLhsActiveNext
985       Операция — LhsIndex++
988     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
991     Возвращает OutIndex
```

<a id="sym-254431"></a>

## UE::Learning::FrameRangeSet::Private::RangesUnion

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 996 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesUnion(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 996–1201

```
1004 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::RangesUnion)
1006 Ветка препроцессора — #if UE_LEARNING_ISPC
1007   Возвращает ispc::LearningRangesUnion( OutStarts.GetData(), OutLengths.GetData(), LhsStarts.GetData(), LhsLengths.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsStarts.Num(), RhsStarts.Num())
1016   Ветка препроцессора — #else
1017     Вызывает RangesCheck(LhsStarts, LhsLengths)
1018     Вызывает RangesCheck(RhsStarts, RhsLengths)
1020     Если (LhsStarts.IsEmpty())
1022       Вызывает RangesCopy( OutStarts.Slice(0, RhsStarts.Num()), OutLengths.Slice(0, RhsLengths.Num()), RhsStarts, RhsLengths)
1028       Возвращает RhsLengths.Num()
1031     Если (RhsStarts.IsEmpty())
1033       Вызывает RangesCopy( OutStarts.Slice(0, LhsStarts.Num()), OutLengths.Slice(0, LhsLengths.Num()), LhsStarts, LhsLengths)
1039       Возвращает LhsLengths.Num()
1042     Если (RangesEqual(LhsStarts, LhsLengths, RhsStarts, RhsLengths))
1044       Вызывает RangesCopy( OutStarts.Slice(0, LhsStarts.Num()), OutLengths.Slice(0, LhsLengths.Num()), LhsStarts, LhsLengths)
1050       Возвращает LhsLengths.Num()
1054     Объявляет — const int32 LhsNum = LhsStarts.Num();
1055     Объявляет — const int32 RhsNum = RhsStarts.Num();
1058     Объявляет — bool bOutActive = false;
1059     Объявляет — bool bLhsActive = false;
1060     Объявляет — bool bRhsActive = false;
1063     Объявляет — int32 LhsIndex = 0;
1064     Объявляет — int32 RhsIndex = 0;
1065     Объявляет — int32 OutIndex = 0;
1068     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum * 2)
1071       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1072       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
1075       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1076       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
1079       Если (LhsT < RhsT)
1082         Если (!bOutActive && bLhsActiveNext)
1084           Записывает в bOutActive значение true
1085           Записывает в OutStarts[OutIndex] значение LhsT
1088         Иначе
1088           Если (bOutActive && !bLhsActiveNext && !bRhsActive)
1091             Записывает в bOutActive значение false
1092             Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1093             Операция — OutIndex++
1096         Записывает в bLhsActive значение bLhsActiveNext
1097         Операция — LhsIndex++
1100       Иначе
1100         Если (RhsT < LhsT)
1103           Если (!bOutActive && bRhsActiveNext)
1105             Записывает в bOutActive значение true
1106             Записывает в OutStarts[OutIndex] значение RhsT
1109           Иначе
1109             Если (bOutActive && !bLhsActive && !bRhsActiveNext)
1111               Записывает в bOutActive значение false
1112               Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
1113               Операция — OutIndex++
1116           Записывает в bRhsActive значение bRhsActiveNext
1117           Операция — RhsIndex++
1120         Иначе
1122           Вызывает check(LhsT == RhsT)
1125           Если (!bOutActive && (bLhsActiveNext || bRhsActiveNext))
1127             Записывает в bOutActive значение true
1128             Записывает в OutStarts[OutIndex] значение LhsT
1131           Иначе
1131             Если (bOutActive && !(bLhsActiveNext || bRhsActiveNext))
1133               Записывает в bOutActive значение false
1134               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1135               Операция — OutIndex++
1138           Записывает в bLhsActive значение bLhsActiveNext
1139           Записывает в bRhsActive значение bRhsActiveNext
1140           Операция — LhsIndex++
1140           Операция — RhsIndex++
1145     Цикл с условием — while (LhsIndex < LhsNum * 2)
1147       Вызывает check(RhsIndex == RhsNum * 2)
1149       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1150       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1153       Если (!bOutActive && bLhsActiveNext)
1155         Записывает в bOutActive значение true
1156         Записывает в OutStarts[OutIndex] значение LhsT
1159       Иначе
1159         Если (bOutActive && !bLhsActiveNext)
1161           Записывает в bOutActive значение false
1162           Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1163           Операция — OutIndex++
1166       Записывает в bLhsActive значение bLhsActiveNext
1167       Операция — LhsIndex++
1171     Цикл с условием — while (RhsIndex < RhsNum * 2)
1173       Вызывает check(LhsIndex == LhsNum * 2)
1175       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
1176       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
1179       Если (!bOutActive && bRhsActiveNext)
1181         Записывает в bOutActive значение true
1182         Записывает в OutStarts[OutIndex] значение RhsT
1185       Иначе
1185         Если (bOutActive && !bRhsActiveNext)
1187           Записывает в bOutActive значение false
1188           Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
1189           Операция — OutIndex++
1192       Записывает в bRhsActive значение bRhsActiveNext
1193       Операция — RhsIndex++
1196     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
1199     Возвращает OutIndex
```

<a id="sym-254432"></a>

## UE::Learning::FrameRangeSet::Private::RangesIntersection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 1203 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesIntersection(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 1203–1336

```
1211 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::RangesIntersection)
1213 Ветка препроцессора — #if UE_LEARNING_ISPC
1214   Возвращает ispc::LearningRangesIntersection( OutStarts.GetData(), OutLengths.GetData(), LhsStarts.GetData(), LhsLengths.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsStarts.Num(), RhsStarts.Num())
1223   Ветка препроцессора — #else
1224     Вызывает RangesCheck(LhsStarts, LhsLengths)
1225     Вызывает RangesCheck(RhsStarts, RhsLengths)
1227     Если (LhsStarts.IsEmpty())
1227       Возвращает 0
1228     Если (RhsStarts.IsEmpty())
1228       Возвращает 0
1230     Если (RangesEqual(LhsStarts, LhsLengths, RhsStarts, RhsLengths))
1232       Вызывает RangesCopy( OutStarts.Slice(0, LhsStarts.Num()), OutLengths.Slice(0, LhsLengths.Num()), LhsStarts, LhsLengths)
1238       Возвращает LhsLengths.Num()
1242     Объявляет — const int32 LhsNum = LhsStarts.Num();
1243     Объявляет — const int32 RhsNum = RhsStarts.Num();
1246     Объявляет — bool bOutActive = false;
1247     Объявляет — bool bLhsActive = false;
1248     Объявляет — bool bRhsActive = false;
1251     Объявляет — int32 LhsIndex = 0;
1252     Объявляет — int32 RhsIndex = 0;
1253     Объявляет — int32 OutIndex = 0;
1256     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum * 2)
1259       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1260       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
1263       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1264       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
1267       Если (LhsT < RhsT)
1270         Если (!bOutActive && bRhsActive && bLhsActiveNext)
1272           Записывает в bOutActive значение true
1273           Записывает в OutStarts[OutIndex] значение LhsT
1276         Иначе
1276           Если (bOutActive && !bLhsActiveNext)
1278             Записывает в bOutActive значение false
1279             Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1280             Операция — OutIndex++
1283         Записывает в bLhsActive значение bLhsActiveNext
1284         Операция — LhsIndex++
1287       Иначе
1287         Если (RhsT < LhsT)
1290           Если (!bOutActive && bLhsActive && bRhsActiveNext)
1292             Записывает в bOutActive значение true
1293             Записывает в OutStarts[OutIndex] значение RhsT
1296           Иначе
1296             Если (bOutActive && !bRhsActiveNext)
1298               Записывает в bOutActive значение false
1299               Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
1300               Операция — OutIndex++
1303           Записывает в bRhsActive значение bRhsActiveNext
1304           Операция — RhsIndex++
1307         Иначе
1309           Вызывает check(LhsT == RhsT)
1312           Если (!bOutActive && (bLhsActiveNext && bRhsActiveNext))
1314             Записывает в bOutActive значение true
1315             Записывает в OutStarts[OutIndex] значение LhsT
1318           Иначе
1318             Если (bOutActive && (!bLhsActiveNext || !bRhsActiveNext))
1320               Записывает в bOutActive значение false
1321               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1322               Операция — OutIndex++
1325           Записывает в bLhsActive значение bLhsActiveNext
1326           Записывает в bRhsActive значение bRhsActiveNext
1327           Операция — LhsIndex++
1327           Операция — RhsIndex++
1331     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
1334     Возвращает OutIndex
```

<a id="sym-254433"></a>

## UE::Learning::FrameRangeSet::Private::RangesTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 1338 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesTotalFrameNum(const TLearningArrayView<1,const int32> RangeLengths)
```

AST · строки 1338–1353

```
1340 Ветка препроцессора — #if UE_LEARNING_ISPC
1341   Возвращает ispc::LearningRangesTotalFrameNum(RangeLengths.GetData(), RangeLengths.Num())
1342   Ветка препроцессора — #else
1343     Объявляет — int32 Total = 0;
1345     Объявляет — const int32 RangeNum = RangeLengths.Num();
1346     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
1348       Обновляет Total операцией += с RangeLengths[RangeIdx]
1351     Возвращает Total
```

<a id="sym-254434"></a>

## UE::Learning::FrameRangeSet::Private::RangesIntersectionWithOffsets

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 1355 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesIntersectionWithOffsets(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,TLearningArrayView<1,int32> OutLhsOffsets,TLearningArrayView<1,int32> OutRhsOffsets,const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths,const int32 LhsEntryOffset,const int32 RhsEntryOffset)
```

AST · строки 1355–1549

```
1367 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::RangesIntersectionWithOffsets)
1369 Ветка препроцессора — #if UE_LEARNING_ISPC
1370   Возвращает ispc::LearningRangesIntersectionWithOffsets( OutStarts.GetData(), OutLengths.GetData(), OutLhsOffsets.GetData(), OutRhsOffsets.GetData(), LhsStarts.GetData(), LhsLengths.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsEntryOffset, RhsEntryOffset, LhsStarts.Num(), RhsStarts.Num())
1383   Ветка препроцессора — #else
1384     Вызывает RangesCheck(LhsStarts, LhsLengths)
1385     Вызывает RangesCheck(RhsStarts, RhsLengths)
1387     Если (LhsStarts.IsEmpty())
1387       Возвращает 0
1388     Если (RhsStarts.IsEmpty())
1388       Возвращает 0
1390     Если (RangesEqual(LhsStarts, LhsLengths, RhsStarts, RhsLengths))
1392       Вызывает RangesCopy( OutStarts.Slice(0, LhsStarts.Num()), OutLengths.Slice(0, LhsLengths.Num()), LhsStarts, LhsLengths)
1398       Вызывает ComputeRangeOffsets(OutLhsOffsets.Slice(0, LhsStarts.Num()), LhsLengths, LhsEntryOffset)
1399       Вызывает ComputeRangeOffsets(OutRhsOffsets.Slice(0, RhsStarts.Num()), RhsLengths, RhsEntryOffset)
1400       Вызывает OffsetsCheck(OutLhsOffsets.Slice(0, LhsStarts.Num()), LhsEntryOffset, LhsEntryOffset + RangesTotalFrameNum(LhsLengths))
1401       Вызывает OffsetsCheck(OutRhsOffsets.Slice(0, RhsStarts.Num()), RhsEntryOffset, RhsEntryOffset + RangesTotalFrameNum(RhsLengths))
1402       Возвращает LhsLengths.Num()
1406     Объявляет — const int32 LhsNum = LhsStarts.Num();
1407     Объявляет — const int32 RhsNum = RhsStarts.Num();
1410     Объявляет — bool bOutActive = false;
1411     Объявляет — bool bLhsActive = false;
1412     Объявляет — bool bRhsActive = false;
1415     Объявляет — int32 LhsIndex = 0;
1416     Объявляет — int32 RhsIndex = 0;
1417     Объявляет — int32 OutIndex = 0;
1420     Объявляет — int32 LhsOffset = LhsEntryOffset;
1421     Объявляет — int32 RhsOffset = RhsEntryOffset;
1422     Объявляет — int32 LhsActiveStart = INDEX_NONE;
1423     Объявляет — int32 RhsActiveStart = INDEX_NONE;
1424     Объявляет — int32 LhsActiveOffset = INDEX_NONE;
1425     Объявляет — int32 RhsActiveOffset = INDEX_NONE;
1428     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum * 2)
1431       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1432       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
1435       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1436       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
1439       Если (LhsT < RhsT)
1442         Если (!bOutActive && bRhsActive && bLhsActiveNext)
1444           Записывает в bOutActive значение true
1445           Записывает в OutStarts[OutIndex] значение LhsT
1448         Иначе
1448           Если (bOutActive && !bLhsActiveNext)
1450             Вызывает check(bLhsActive)
1451             Вызывает check(bRhsActive)
1452             Вызывает check(LhsActiveStart != INDEX_NONE)
1453             Вызывает check(LhsActiveOffset != INDEX_NONE)
1454             Вызывает check(RhsActiveStart != INDEX_NONE)
1455             Вызывает check(RhsActiveOffset != INDEX_NONE)
1457             Записывает в bOutActive значение false
1458             Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1459             Записывает в OutLhsOffsets[OutIndex] значение LhsActiveOffset + (OutStarts[OutIndex] - LhsActiveStart)
1460             Записывает в OutRhsOffsets[OutIndex] значение RhsActiveOffset + (OutStarts[OutIndex] - RhsActiveStart)
1461             Операция — OutIndex++
1464         Записывает в bLhsActive значение bLhsActiveNext
1465         Записывает в LhsActiveStart значение bLhsActive ? LhsStarts[LhsIndex / 2] : INDEX_NONE
1466         Записывает в LhsActiveOffset значение bLhsActive ? LhsOffset : INDEX_NONE
1467         Обновляет LhsOffset операцией += с bLhsActive ? 0 : LhsLengths[LhsIndex / 2]
1468         Операция — LhsIndex++
1471       Иначе
1471         Если (RhsT < LhsT)
1474           Если (!bOutActive && bLhsActive && bRhsActiveNext)
1476             Записывает в bOutActive значение true
1477             Записывает в OutStarts[OutIndex] значение RhsT
1480           Иначе
1480             Если (bOutActive && !bRhsActiveNext)
1482               Вызывает check(bLhsActive)
1483               Вызывает check(bRhsActive)
1484               Вызывает check(LhsActiveStart != INDEX_NONE)
1485               Вызывает check(LhsActiveOffset != INDEX_NONE)
1486               Вызывает check(RhsActiveStart != INDEX_NONE)
1487               Вызывает check(RhsActiveOffset != INDEX_NONE)
1489               Записывает в bOutActive значение false
1490               Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
1491               Записывает в OutLhsOffsets[OutIndex] значение LhsActiveOffset + (OutStarts[OutIndex] - LhsActiveStart)
1492               Записывает в OutRhsOffsets[OutIndex] значение RhsActiveOffset + (OutStarts[OutIndex] - RhsActiveStart)
1493               Операция — OutIndex++
1496           Записывает в bRhsActive значение bRhsActiveNext
1497           Записывает в RhsActiveStart значение bRhsActive ? RhsStarts[RhsIndex / 2] : INDEX_NONE
1498           Записывает в RhsActiveOffset значение bRhsActive ? RhsOffset : INDEX_NONE
1499           Обновляет RhsOffset операцией += с bRhsActive ? 0 : RhsLengths[RhsIndex / 2]
1500           Операция — RhsIndex++
1503         Иначе
1505           Вызывает check(LhsT == RhsT)
1508           Если (!bOutActive && (bLhsActiveNext && bRhsActiveNext))
1510             Записывает в bOutActive значение true
1511             Записывает в OutStarts[OutIndex] значение LhsT
1514           Иначе
1514             Если (bOutActive && (!bLhsActiveNext || !bRhsActiveNext))
1516               Вызывает check(bLhsActive)
1517               Вызывает check(bRhsActive)
1518               Вызывает check(LhsActiveStart != INDEX_NONE)
1519               Вызывает check(LhsActiveOffset != INDEX_NONE)
1520               Вызывает check(RhsActiveStart != INDEX_NONE)
1521               Вызывает check(RhsActiveOffset != INDEX_NONE)
1523               Записывает в bOutActive значение false
1524               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1525               Записывает в OutLhsOffsets[OutIndex] значение LhsActiveOffset + (OutStarts[OutIndex] - LhsActiveStart)
1526               Записывает в OutRhsOffsets[OutIndex] значение RhsActiveOffset + (OutStarts[OutIndex] - RhsActiveStart)
1527               Операция — OutIndex++
1530           Записывает в bLhsActive значение bLhsActiveNext
1531           Записывает в LhsActiveStart значение bLhsActive ? LhsStarts[LhsIndex / 2] : INDEX_NONE
1532           Записывает в LhsActiveOffset значение bLhsActive ? LhsOffset : INDEX_NONE
1533           Записывает в bRhsActive значение bRhsActiveNext
1534           Записывает в RhsActiveStart значение bRhsActive ? RhsStarts[RhsIndex / 2] : INDEX_NONE
1535           Записывает в RhsActiveOffset значение bRhsActive ? RhsOffset : INDEX_NONE
1536           Обновляет LhsOffset операцией += с bLhsActive ? 0 : LhsLengths[LhsIndex / 2]
1537           Обновляет RhsOffset операцией += с bRhsActive ? 0 : RhsLengths[RhsIndex / 2]
1538           Операция — LhsIndex++
1538           Операция — RhsIndex++
1542     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
1543     Вызывает OffsetsCheck(OutLhsOffsets.Slice(0, OutIndex), LhsEntryOffset, LhsEntryOffset + RangesTotalFrameNum(LhsLengths))
1544     Вызывает OffsetsCheck(OutRhsOffsets.Slice(0, OutIndex), RhsEntryOffset, RhsEntryOffset + RangesTotalFrameNum(RhsLengths))
1547     Возвращает OutIndex
```

<a id="sym-254435"></a>

## UE::Learning::FrameRangeSet::Private::RangesDifference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 1551 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesDifference(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 1551–1712

```
1559 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::RangesDifference)
1561 Ветка препроцессора — #if UE_LEARNING_ISPC
1562   Возвращает ispc::LearningRangesDifference( OutStarts.GetData(), OutLengths.GetData(), LhsStarts.GetData(), LhsLengths.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsStarts.Num(), RhsStarts.Num())
1571   Ветка препроцессора — #else
1572     Вызывает RangesCheck(LhsStarts, LhsLengths)
1573     Вызывает RangesCheck(RhsStarts, RhsLengths)
1575     Если (LhsStarts.IsEmpty())
1575       Возвращает 0
1577     Если (RhsStarts.IsEmpty())
1579       Вызывает RangesCopy( OutStarts.Slice(0, LhsStarts.Num()), OutLengths.Slice(0, LhsLengths.Num()), LhsStarts, LhsLengths)
1585       Возвращает LhsLengths.Num()
1588     Если (RangesEqual(LhsStarts, LhsLengths, RhsStarts, RhsLengths))
1590       Возвращает 0
1594     Объявляет — const int32 LhsNum = LhsStarts.Num();
1595     Объявляет — const int32 RhsNum = RhsStarts.Num();
1598     Объявляет — bool bOutActive = false;
1599     Объявляет — bool bLhsActive = false;
1600     Объявляет — bool bRhsActive = false;
1603     Объявляет — int32 LhsIndex = 0;
1604     Объявляет — int32 RhsIndex = 0;
1605     Объявляет — int32 OutIndex = 0;
1608     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum * 2)
1611       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1612       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
1615       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1616       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
1619       Если (LhsT < RhsT)
1622         Если (!bOutActive && !bRhsActive && bLhsActiveNext)
1624           Записывает в bOutActive значение true
1625           Записывает в OutStarts[OutIndex] значение LhsT
1628         Иначе
1628           Если (bOutActive && !bLhsActiveNext)
1630             Записывает в bOutActive значение false
1631             Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1632             Операция — OutIndex++
1635         Записывает в bLhsActive значение bLhsActiveNext
1636         Операция — LhsIndex++
1639       Иначе
1639         Если (RhsT < LhsT)
1642           Если (!bOutActive && bLhsActive && !bRhsActiveNext)
1644             Записывает в bOutActive значение true
1645             Записывает в OutStarts[OutIndex] значение RhsT
1648           Иначе
1648             Если (bOutActive && bRhsActiveNext)
1650               Записывает в bOutActive значение false
1651               Записывает в OutLengths[OutIndex] значение RhsT - OutStarts[OutIndex]
1652               Операция — OutIndex++
1655           Записывает в bRhsActive значение bRhsActiveNext
1656           Операция — RhsIndex++
1659         Иначе
1661           Вызывает check(LhsT == RhsT)
1664           Если (!bOutActive && bLhsActiveNext && !bRhsActiveNext)
1666             Записывает в bOutActive значение true
1667             Записывает в OutStarts[OutIndex] значение LhsT
1670           Иначе
1670             Если (bOutActive && bRhsActiveNext)
1672               Записывает в bOutActive значение false
1673               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1674               Операция — OutIndex++
1677           Записывает в bLhsActive значение bLhsActiveNext
1678           Записывает в bRhsActive значение bRhsActiveNext
1679           Операция — LhsIndex++
1679           Операция — RhsIndex++
1684     Цикл с условием — while (LhsIndex < LhsNum * 2)
1686       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1687       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1690       Если (!bOutActive && bLhsActiveNext)
1692         Записывает в bOutActive значение true
1693         Записывает в OutStarts[OutIndex] значение LhsT
1696       Иначе
1696         Если (bOutActive && !bLhsActiveNext)
1698           Записывает в bOutActive значение false
1699           Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1700           Операция — OutIndex++
1703       Записывает в bLhsActive значение bLhsActiveNext
1704       Операция — LhsIndex++
1707     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
1710     Возвращает OutIndex
```

<a id="sym-254436"></a>

## UE::Learning::FrameRangeSet::Private::RangesIntersects

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 1714 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesIntersects(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsStarts,const TLearningArrayView<1,const int32> RhsLengths)
```

AST · строки 1714–1860

```
1722 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::RangesIntersects)
1724 Ветка препроцессора — #if UE_LEARNING_ISPC
1725   Возвращает ispc::LearningRangesIntersects( OutStarts.GetData(), OutLengths.GetData(), LhsStarts.GetData(), LhsLengths.GetData(), RhsStarts.GetData(), RhsLengths.GetData(), LhsStarts.Num(), RhsStarts.Num())
1734   Ветка препроцессора — #else
1735     Вызывает RangesCheck(LhsStarts, LhsLengths)
1736     Вызывает RangesCheck(RhsStarts, RhsLengths)
1738     Если (LhsStarts.IsEmpty())
1738       Возвращает 0
1739     Если (RhsStarts.IsEmpty())
1739       Возвращает 0
1741     Если (RangesEqual(LhsStarts, LhsLengths, RhsStarts, RhsLengths))
1743       Вызывает RangesCopy( OutStarts.Slice(0, LhsStarts.Num()), OutLengths.Slice(0, LhsLengths.Num()), LhsStarts, LhsLengths)
1749       Возвращает LhsLengths.Num()
1753     Объявляет — const int32 LhsNum = LhsStarts.Num();
1754     Объявляет — const int32 RhsNum = RhsStarts.Num();
1757     Объявляет — bool bOutActive = false;
1758     Объявляет — bool bRhsActive = false;
1759     Объявляет — bool bIntersects = false;
1762     Объявляет — int32 LhsIndex = 0;
1763     Объявляет — int32 RhsIndex = 0;
1764     Объявляет — int32 OutIndex = 0;
1767     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum * 2)
1770       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1771       Объявляет — const bool bRhsActiveNext = RhsIndex % 2 == 0;
1774       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1775       Объявляет — const int32 RhsT = bRhsActiveNext ? RhsStarts[RhsIndex / 2] : RhsStarts[RhsIndex / 2] + RhsLengths[RhsIndex / 2];
1778       Если (LhsT < RhsT)
1781         Если (!bOutActive && bLhsActiveNext)
1783           Записывает в bIntersects значение bRhsActive
1784           Записывает в bOutActive значение true
1785           Записывает в OutStarts[OutIndex] значение LhsT
1788         Иначе
1788           Если (bOutActive && !bLhsActiveNext)
1790             Записывает в bOutActive значение false
1791             Если (bIntersects)
1793               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1794               Операция — OutIndex++
1798         Операция — LhsIndex++
1801       Иначе
1801         Если (RhsT < LhsT)
1804           Если (bOutActive && bRhsActiveNext)
1806             Записывает в bIntersects значение true
1809           Записывает в bRhsActive значение bRhsActiveNext
1810           Операция — RhsIndex++
1813         Иначе
1815           Вызывает check(LhsT == RhsT)
1818           Если (!bOutActive && bLhsActiveNext)
1820             Записывает в bIntersects значение bRhsActiveNext
1821             Записывает в bOutActive значение true
1822             Записывает в OutStarts[OutIndex] значение LhsT
1825           Иначе
1825             Если (bOutActive && !bLhsActiveNext)
1827               Записывает в bOutActive значение false
1828               Если (bIntersects)
1830                 Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1831                 Операция — OutIndex++
1835           Записывает в bRhsActive значение bRhsActiveNext
1836           Операция — LhsIndex++
1836           Операция — RhsIndex++
1841     Если (bOutActive && bIntersects)
1844       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1845       Вызывает check(!bLhsActiveNext)
1848       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1851       Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1852       Операция — OutIndex++
1855     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
1858     Возвращает OutIndex
```

<a id="sym-254437"></a>

## UE::Learning::FrameRangeSet::Private::RangesFramesIntersects

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 1862 · function

```
int32 UE::Learning::FrameRangeSet::Private::RangesFramesIntersects(TLearningArrayView<1,int32> OutStarts,TLearningArrayView<1,int32> OutLengths,const TLearningArrayView<1,const int32> LhsStarts,const TLearningArrayView<1,const int32> LhsLengths,const TLearningArrayView<1,const int32> RhsFrames)
```

AST · строки 1862–1991

```
1869 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Private::RangesFramesIntersects)
1871 Ветка препроцессора — #if UE_LEARNING_ISPC
1872   Возвращает ispc::LearningRangesFramesIntersects( OutStarts.GetData(), OutLengths.GetData(), LhsStarts.GetData(), LhsLengths.GetData(), RhsFrames.GetData(), LhsStarts.Num(), RhsFrames.Num())
1880   Ветка препроцессора — #else
1881     Вызывает RangesCheck(LhsStarts, LhsLengths)
1882     Вызывает FramesCheck(RhsFrames)
1884     Если (LhsStarts.IsEmpty())
1884       Возвращает 0
1885     Если (RhsFrames.IsEmpty())
1885       Возвращает 0
1888     Объявляет — const int32 LhsNum = LhsStarts.Num();
1889     Объявляет — const int32 RhsNum = RhsFrames.Num();
1892     Объявляет — bool bOutActive = false;
1893     Объявляет — bool bIntersects = false;
1896     Объявляет — int32 LhsIndex = 0;
1897     Объявляет — int32 RhsIndex = 0;
1898     Объявляет — int32 OutIndex = 0;
1901     Цикл с условием — while (LhsIndex < LhsNum * 2 && RhsIndex < RhsNum)
1904       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1907       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1908       Объявляет — const int32 RhsT = RhsFrames[RhsIndex];
1911       Если (LhsT < RhsT)
1914         Если (!bOutActive && bLhsActiveNext)
1916           Записывает в bIntersects значение false
1917           Записывает в bOutActive значение true
1918           Записывает в OutStarts[OutIndex] значение LhsT
1921         Иначе
1921           Если (bOutActive && !bLhsActiveNext)
1923             Записывает в bOutActive значение false
1924             Если (bIntersects)
1926               Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1927               Операция — OutIndex++
1931         Операция — LhsIndex++
1934       Иначе
1934         Если (RhsT < LhsT)
1937           Если (bOutActive)
1939             Записывает в bIntersects значение true
1942           Операция — RhsIndex++
1945         Иначе
1947           Вызывает check(LhsT == RhsT)
1950           Если (!bOutActive && bLhsActiveNext)
1952             Записывает в bIntersects значение true
1953             Записывает в bOutActive значение true
1954             Записывает в OutStarts[OutIndex] значение LhsT
1957           Иначе
1957             Если (bOutActive && !bLhsActiveNext)
1959               Записывает в bOutActive значение false
1960               Если (bIntersects)
1962                 Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1963                 Операция — OutIndex++
1967           Операция — LhsIndex++
1967           Операция — RhsIndex++
1972     Если (bOutActive && bIntersects)
1975       Объявляет — const bool bLhsActiveNext = LhsIndex % 2 == 0;
1976       Вызывает check(!bLhsActiveNext)
1979       Объявляет — const int32 LhsT = bLhsActiveNext ? LhsStarts[LhsIndex / 2] : LhsStarts[LhsIndex / 2] + LhsLengths[LhsIndex / 2];
1982       Записывает в OutLengths[OutIndex] значение LhsT - OutStarts[OutIndex]
1983       Операция — OutIndex++
1986     Вызывает RangesCheck(OutStarts.Slice(0, OutIndex), OutLengths.Slice(0, OutIndex))
1989     Возвращает OutIndex
```

<a id="sym-254438"></a>

## UE::Learning::FFrameRangeSet::Check

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 1995 · function

```
void UE::Learning::FFrameRangeSet::Check() const
```

AST с фрагментами · строки 1995–2013

```
1997 Вызывает check(EntrySequences.Num() == EntryRangeOffsets.Num())
1998 Вызывает check(EntrySequences.Num() == EntryRangeNums.Num())
1999 Вызывает check(RangeStarts.Num() == RangeLengths.Num())
2000 Вызывает check(RangeStarts.Num() == RangeOffsets.Num())
2002 Объявляет — const int32 EntryNum = GetEntryNum();
2003 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum - 1; EntryIdx++)
2005   Вызывает check(EntrySequences[EntryIdx + 0] < EntrySequences[EntryIdx + 1])
2008 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
2010   Вызывает check(EntryRangeNums[EntryIdx] > 0)
2011   Вызывает FrameRangeSet::Private::RangesCheck(GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx))
```

<a id="sym-254439"></a>

## UE::Learning::FFrameRangeSet::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2015 · function

```
bool UE::Learning::FFrameRangeSet::IsEmpty() const
```

Возвращает результат EntrySequences.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2015–2015

```
2015 Возвращает EntrySequences.IsEmpty()
```

<a id="sym-254440"></a>

## UE::Learning::FFrameRangeSet::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2017 · function

```
void UE::Learning::FFrameRangeSet::Empty()
```

AST · строки 2017–2025

```
2019 Вызывает EntrySequences.Empty()
2020 Вызывает EntryRangeOffsets.Empty()
2021 Вызывает EntryRangeNums.Empty()
2022 Вызывает RangeStarts.Empty()
2023 Вызывает RangeLengths.Empty()
2024 Вызывает RangeOffsets.Empty()
```

<a id="sym-254441"></a>

## UE::Learning::FFrameRangeSet::GetEntryNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2027 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntryNum() const
```

Возвращает результат EntrySequences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2027–2027

```
2027 Возвращает EntrySequences.Num()
```

<a id="sym-254442"></a>

## UE::Learning::FFrameRangeSet::GetEntrySequences

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2028 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntrySequences() const
```

AST · строки 2028–2028

```
2028 Возвращает EntrySequences
```

<a id="sym-254443"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeNums

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2029 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeNums() const
```

AST · строки 2029–2029

```
2029 Возвращает EntryRangeNums
```

<a id="sym-254444"></a>

## UE::Learning::FFrameRangeSet::GetEntrySequence

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2030 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntrySequence(const int32 EntryIdx) const
```

Возвращает результат индексирования EntrySequences значением EntryIdx. Проверка допустимости индекса внутри оператора [] зависит от типа EntrySequences.

AST · строки 2030–2030

```
2030 Возвращает EntrySequences[EntryIdx]
```

<a id="sym-254445"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2031 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntryRangeNum(const int32 EntryIdx) const
```

Возвращает результат индексирования EntryRangeNums значением EntryIdx. Проверка допустимости индекса внутри оператора [] зависит от типа EntryRangeNums.

AST · строки 2031–2031

```
2031 Возвращает EntryRangeNums[EntryIdx]
```

<a id="sym-254446"></a>

## UE::Learning::FFrameRangeSet::GetEntryTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2033 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntryTotalFrameNum(const int32 EntryIdx) const
```

AST · строки 2033–2041

```
2035 Объявляет — const int32 EntryRangeNum = GetEntryRangeNum(EntryIdx);
2036 Возвращает EntryRangeNum == 0 ? 0 : GetEntryRangeOffset(EntryIdx, EntryRangeNum - 1) - GetEntryRangeOffset(EntryIdx, 0) + GetEntryRangeLength(EntryIdx, EntryRangeNum - 1)
```

<a id="sym-254447"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStarts

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2043 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeStarts(const int32 EntryIdx) const
```

Возвращает результат RangeStarts.Slice с аргументами EntryRangeOffsets[EntryIdx], EntryRangeNums[EntryIdx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2043–2043

```
2043 Возвращает RangeStarts.Slice(EntryRangeOffsets[EntryIdx], EntryRangeNums[EntryIdx])
```

<a id="sym-254448"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeLengths

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2044 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeLengths(const int32 EntryIdx) const
```

Возвращает результат RangeLengths.Slice с аргументами EntryRangeOffsets[EntryIdx], EntryRangeNums[EntryIdx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2044–2044

```
2044 Возвращает RangeLengths.Slice(EntryRangeOffsets[EntryIdx], EntryRangeNums[EntryIdx])
```

<a id="sym-254449"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeOffsets

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2045 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeOffsets(const int32 EntryIdx) const
```

Возвращает результат RangeOffsets.Slice с аргументами EntryRangeOffsets[EntryIdx], EntryRangeNums[EntryIdx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2045–2045

```
2045 Возвращает RangeOffsets.Slice(EntryRangeOffsets[EntryIdx], EntryRangeNums[EntryIdx])
```

<a id="sym-254450"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStart

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2046 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntryRangeStart(const int32 EntryIdx,const int32 RangeIdx) const
```

AST · строки 2046–2046

```
2046 Возвращает RangeStarts[EntryRangeOffsets[EntryIdx] + RangeIdx]
```

<a id="sym-254451"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeLength

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2047 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntryRangeLength(const int32 EntryIdx,const int32 RangeIdx) const
```

AST · строки 2047–2047

```
2047 Возвращает RangeLengths[EntryRangeOffsets[EntryIdx] + RangeIdx]
```

<a id="sym-254452"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStop

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2048 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntryRangeStop(const int32 EntryIdx,const int32 RangeIdx) const
```

AST · строки 2048–2048

```
2048 Возвращает RangeStarts[EntryRangeOffsets[EntryIdx] + RangeIdx] + RangeLengths[EntryRangeOffsets[EntryIdx] + RangeIdx]
```

<a id="sym-254453"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeOffset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2049 · function

```
int32 UE::Learning::FFrameRangeSet::GetEntryRangeOffset(const int32 EntryIdx,const int32 RangeIdx) const
```

AST · строки 2049–2049

```
2049 Возвращает RangeOffsets[EntryRangeOffsets[EntryIdx] + RangeIdx]
```

<a id="sym-254454"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStartTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2051 · function

```
float UE::Learning::FFrameRangeSet::GetEntryRangeStartTime(const int32 EntryIdx,const int32 RangeIdx,const float FrameDeltaTime) const
```

AST · строки 2051–2054

```
2053 Возвращает GetEntryRangeStart(EntryIdx, RangeIdx) * FrameDeltaTime
```

<a id="sym-254455"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeEndTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2056 · function

```
float UE::Learning::FFrameRangeSet::GetEntryRangeEndTime(const int32 EntryIdx,const int32 RangeIdx,const float FrameDeltaTime) const
```

AST · строки 2056–2059

```
2058 Возвращает (GetEntryRangeStart(EntryIdx, RangeIdx) + GetEntryRangeLength(EntryIdx, RangeIdx) - 1) * FrameDeltaTime
```

<a id="sym-254456"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeDuration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2061 · function

```
float UE::Learning::FFrameRangeSet::GetEntryRangeDuration(const int32 EntryIdx,const int32 RangeIdx,const float FrameDeltaTime) const
```

AST · строки 2061–2064

```
2063 Возвращает (GetEntryRangeLength(EntryIdx, RangeIdx) - 1) * FrameDeltaTime
```

<a id="sym-254457"></a>

## UE::Learning::FFrameRangeSet::GetTotalRangeNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2066 · function

```
int32 UE::Learning::FFrameRangeSet::GetTotalRangeNum() const
```

Возвращает результат RangeStarts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2066–2066

```
2066 Возвращает RangeStarts.Num()
```

<a id="sym-254458"></a>

## UE::Learning::FFrameRangeSet::GetAllRangeStarts

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2068 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetAllRangeStarts() const
```

AST · строки 2068–2068

```
2068 Возвращает RangeStarts
```

<a id="sym-254459"></a>

## UE::Learning::FFrameRangeSet::GetAllRangeLengths

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2069 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetAllRangeLengths() const
```

AST · строки 2069–2069

```
2069 Возвращает RangeLengths
```

<a id="sym-254460"></a>

## UE::Learning::FFrameRangeSet::GetAllRangeOffsets

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2070 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetAllRangeOffsets() const
```

AST · строки 2070–2070

```
2070 Возвращает RangeOffsets
```

<a id="sym-254461"></a>

## UE::Learning::FFrameRangeSet::GetTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2072 · function

```
int32 UE::Learning::FFrameRangeSet::GetTotalFrameNum() const
```

AST · строки 2072–2076

```
2074 Объявляет — const int32 RangeNum = GetTotalRangeNum();
2075 Возвращает RangeNum == 0 ? 0 : RangeOffsets[RangeNum - 1] + RangeLengths[RangeNum - 1]
```

<a id="sym-254462"></a>

## UE::Learning::FFrameRangeSet::GetAverageFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2078 · function

```
float UE::Learning::FFrameRangeSet::GetAverageFrameNum() const
```

AST · строки 2078–2081

```
2080 Возвращает GetTotalRangeNum() == 0 ? 0 : (float)GetTotalFrameNum() / (float)GetTotalRangeNum()
```

<a id="sym-254463"></a>

## UE::Learning::FFrameRangeSet::GetMinFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2083 · function

```
int32 UE::Learning::FFrameRangeSet::GetMinFrameNum() const
```

AST · строки 2083–2093

```
2085 Объявляет — const int32 RangeNum = GetTotalRangeNum();
2086 Если (RangeNum == 0)
2086   Возвращает 0
2087 Объявляет — int32 Minimum = INT32_MAX;
2088 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
2090   Записывает в Minimum значение FMath::Min(Minimum, RangeLengths[RangeIdx])
2092 Возвращает Minimum
```

<a id="sym-254464"></a>

## UE::Learning::FFrameRangeSet::GetMaxFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2095 · function

```
int32 UE::Learning::FFrameRangeSet::GetMaxFrameNum() const
```

AST · строки 2095–2105

```
2097 Объявляет — const int32 RangeNum = GetTotalRangeNum();
2098 Если (RangeNum == 0)
2098   Возвращает 0
2099 Объявляет — int32 Maximum = INT32_MIN;
2100 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
2102   Записывает в Maximum значение FMath::Max(Maximum, RangeLengths[RangeIdx])
2104 Возвращает Maximum
```

<a id="sym-254465"></a>

## UE::Learning::FFrameRangeSet::ContainsSequence

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2107 · function

```
bool UE::Learning::FFrameRangeSet::ContainsSequence(const int32 Sequence) const
```

Возвращает результат FrameRangeSet::Private::ContainsSorted с аргументами EntrySequences, Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2107–2110

```
2109 Возвращает FrameRangeSet::Private::ContainsSorted(EntrySequences, Sequence)
```

<a id="sym-254466"></a>

## UE::Learning::FFrameRangeSet::Contains

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2112 · function

```
bool UE::Learning::FFrameRangeSet::Contains(const int32 Sequence,const int32 Frame) const
```

AST · строки 2112–2120

```
2114 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
2116 Возвращает EntryIdx != INDEX_NONE && FrameRangeSet::Private::RangesContains( GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Frame)
```

<a id="sym-254467"></a>

## UE::Learning::FFrameRangeSet::EntryContains

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2122 · function

```
bool UE::Learning::FFrameRangeSet::EntryContains(const int32 EntryIdx,const int32 Frame) const
```

AST · строки 2122–2128

```
2124 Возвращает FrameRangeSet::Private::RangesContains( GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Frame)
```

<a id="sym-254468"></a>

## UE::Learning::FFrameRangeSet::IntersectsRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2130 · function

```
bool UE::Learning::FFrameRangeSet::IntersectsRange(const int32 Sequence,const int32 Start,const int32 Length) const
```

AST · строки 2130–2139

```
2132 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
2134 Возвращает EntryIdx != INDEX_NONE && FrameRangeSet::Private::RangesIntersectsRange( GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Start, Length)
```

<a id="sym-254469"></a>

## UE::Learning::FFrameRangeSet::EntryContainsRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2141 · function

```
bool UE::Learning::FFrameRangeSet::EntryContainsRange(const int32 EntryIdx,const int32 Start,const int32 Length) const
```

AST · строки 2141–2147

```
2143 Возвращает FrameRangeSet::Private::RangesContainsRange( GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Start, Length)
```

<a id="sym-254470"></a>

## UE::Learning::FFrameRangeSet::EntryIntersectsRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2149 · function

```
bool UE::Learning::FFrameRangeSet::EntryIntersectsRange(const int32 EntryIdx,const int32 Start,const int32 Length) const
```

AST · строки 2149–2156

```
2151 Возвращает FrameRangeSet::Private::RangesIntersectsRange( GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Start, Length)
```

<a id="sym-254471"></a>

## UE::Learning::FFrameRangeSet::ContainsTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2158 · function

```
bool UE::Learning::FFrameRangeSet::ContainsTime(const int32 Sequence,const float Time,const float FrameDeltaTime,const float Tolerance) const
```

AST · строки 2158–2168

```
2160 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
2162 Возвращает EntryIdx != INDEX_NONE && FrameRangeSet::Private::RangesContainsTime( GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Time, FrameDeltaTime, Tolerance)
```

<a id="sym-254472"></a>

## UE::Learning::FFrameRangeSet::FindSequenceEntry

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2170 · function

```
int32 UE::Learning::FFrameRangeSet::FindSequenceEntry(const int32 Sequence) const
```

Возвращает результат FrameRangeSet::Private::FindSorted с аргументами EntrySequences, Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2170–2173

```
2172 Возвращает FrameRangeSet::Private::FindSorted(EntrySequences, Sequence)
```

<a id="sym-254473"></a>

## UE::Learning::FFrameRangeSet::Find

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2175 · function

```
bool UE::Learning::FFrameRangeSet::Find(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,const int32 Sequence,const int32 Frame) const
```

AST · строки 2175–2201

```
2177 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
2179 Если (EntryIdx != INDEX_NONE)
2181   Объявляет — int32 FoundRangeIdx = INDEX_NONE;
2182   Объявляет — int32 FoundRangeFrame = INDEX_NONE;
2183   Если (FrameRangeSet::Private::RangesFind( FoundRangeIdx, FoundRangeFrame, GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Frame))
2190     Записывает в OutEntryIdx значение EntryIdx
2191     Записывает в OutRangeIdx значение FoundRangeIdx
2192     Записывает в OutRangeFrame значение FoundRangeFrame
2193     Возвращает true
2197 Записывает в OutEntryIdx значение INDEX_NONE
2198 Записывает в OutRangeIdx значение INDEX_NONE
2199 Записывает в OutRangeFrame значение INDEX_NONE
2200 Возвращает false
```

<a id="sym-254474"></a>

## UE::Learning::FFrameRangeSet::FindTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2203 · function

```
bool UE::Learning::FFrameRangeSet::FindTime(int32 & OutEntryIdx,int32 & OutRangeIdx,float & OutRangeTime,const int32 Sequence,const float Time,const float FrameDeltaTime,const float Tolerance) const
```

AST · строки 2203–2231

```
2205 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
2207 Если (EntryIdx != INDEX_NONE)
2209   Объявляет — int32 FoundRangeIdx = INDEX_NONE;
2210   Объявляет — float FoundRangeTime = -1.0f;
2211   Если (FrameRangeSet::Private::RangesFindTime( FoundRangeIdx, FoundRangeTime, GetEntryRangeStarts(EntryIdx), GetEntryRangeLengths(EntryIdx), Time, FrameDeltaTime, Tolerance))
2220     Записывает в OutEntryIdx значение EntryIdx
2221     Записывает в OutRangeIdx значение FoundRangeIdx
2222     Записывает в OutRangeTime значение FoundRangeTime
2223     Возвращает true
2227 Записывает в OutEntryIdx значение INDEX_NONE
2228 Записывает в OutRangeIdx значение INDEX_NONE
2229 Записывает в OutRangeTime значение -1.0f
2230 Возвращает false
```

<a id="sym-254475"></a>

## UE::Learning::FFrameRangeSet::FindTotalRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2233 · function

```
bool UE::Learning::FFrameRangeSet::FindTotalRange(int32 & OutEntryIdx,int32 & OutRangeIdx,const int32 TotalRangeIdx) const
```

AST · строки 2233–2253

```
2235 Объявляет — const int32 EntryNum = GetEntryNum();
2237 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
2239   Объявляет — const int32 RangeOffset = EntryRangeOffsets[EntryIdx];
2240   Объявляет — const int32 RangeNum = EntryRangeNums[EntryIdx];
2242   Если (TotalRangeIdx >= RangeOffset && TotalRangeIdx < RangeOffset + RangeNum)
2244     Записывает в OutEntryIdx значение EntryIdx
2245     Записывает в OutRangeIdx значение TotalRangeIdx - RangeOffset
2246     Возвращает true
2250 Записывает в OutEntryIdx значение INDEX_NONE
2251 Записывает в OutRangeIdx значение INDEX_NONE
2252 Возвращает false
```

<a id="sym-254476"></a>

## UE::Learning::FFrameRangeSet::FindOffset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2255 · function

```
bool UE::Learning::FFrameRangeSet::FindOffset(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,const int32 Offset) const
```

AST · строки 2255–2283

```
2257 Объявляет — const int32 EntryNum = GetEntryNum();
2259 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
2261   Объявляет — const int32 RangeNum = GetEntryRangeNum(EntryIdx);
2263   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
2265     Объявляет — const int32 RangeStart = GetEntryRangeStart(EntryIdx, RangeIdx);
2266     Объявляет — const int32 RangeLength = GetEntryRangeLength(EntryIdx, RangeIdx);
2267     Объявляет — const int32 RangeOffset = GetEntryRangeOffset(EntryIdx, RangeIdx);
2269     Если (Offset >= RangeOffset && Offset < RangeOffset + RangeLength)
2271       Записывает в OutEntryIdx значение EntryIdx
2272       Записывает в OutRangeIdx значение RangeIdx
2273       Записывает в OutRangeFrame значение Offset - RangeOffset
2274       Возвращает true
2279 Записывает в OutEntryIdx значение INDEX_NONE
2280 Записывает в OutRangeIdx значение INDEX_NONE
2281 Записывает в OutRangeFrame значение INDEX_NONE
2282 Возвращает false
```

<a id="sym-254477"></a>

## UE::Learning::FFrameRangeSet::AddEntry

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2285 · function

```
void UE::Learning::FFrameRangeSet::AddEntry(const int32 InSequence,const TLearningArrayView<1,const int32> InStarts,const TLearningArrayView<1,const int32> InLengths)
```

AST · строки 2285–2320

```
2290 Вызывает check(InStarts.Num() == InLengths.Num())
2291 Вызывает check(!ContainsSequence(InSequence))
2292 Вызывает UE::Learning::FrameRangeSet::Private::RangesCheck(InStarts, InLengths)
2294 Если (InStarts.IsEmpty())
2294   Завершает вызов без значения
2296 Объявляет — const int32 CurrRangeNum = RangeStarts.Num();
2297 Объявляет — const int32 AddRangeNum = InStarts.Num();
2298 Вызывает RangeStarts.SetNumUninitialized({ CurrRangeNum + AddRangeNum })
2299 Вызывает RangeLengths.SetNumUninitialized({ CurrRangeNum + AddRangeNum })
2300 Вызывает RangeOffsets.SetNumUninitialized({ CurrRangeNum + AddRangeNum })
2301 Вызывает FrameRangeSet::Private::RangesCopy( RangeStarts.Slice(CurrRangeNum, AddRangeNum), RangeLengths.Slice(CurrRangeNum, AddRangeNum), InStarts, InLengths)
2306 Цикл — for (int32 Idx = CurrRangeNum; Idx < CurrRangeNum + AddRangeNum; Idx++)
2308   Записывает в RangeOffsets[Idx] значение Idx == 0 ? 0 : RangeOffsets[Idx - 1] + RangeLengths[Idx - 1]
2311 Объявляет — const int32 CurrEntryNum = EntrySequences.Num();
2312 Вызывает EntrySequences.SetNumUninitialized({ CurrEntryNum + 1 })
2313 Вызывает EntryRangeOffsets.SetNumUninitialized({ CurrEntryNum + 1 })
2314 Вызывает EntryRangeNums.SetNumUninitialized({ CurrEntryNum + 1 })
2315 Записывает в EntrySequences[CurrEntryNum] значение InSequence
2316 Записывает в EntryRangeOffsets[CurrEntryNum] значение CurrRangeNum
2317 Записывает в EntryRangeNums[CurrEntryNum] значение AddRangeNum
2319 Вызывает Check()
```

<a id="sym-254478"></a>

## UE::Learning::FrameRangeSet::Equal

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2324 · function

```
bool UE::Learning::FrameRangeSet::Equal(const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

AST · строки 2324–2347

```
2326 Ветка препроцессора — #if UE_LEARNING_ISPC
2327   Возвращает Lhs.EntrySequences.Num() == Rhs.EntrySequences.Num() && Lhs.RangeStarts.Num() == Rhs.RangeStarts.Num() && ispc::LearningInt32ArraysEqual(Lhs.EntrySequences.GetData(), Rhs.EntrySequences.GetData(), Lhs.EntrySequences.Num()) && ispc::LearningInt32ArraysEqual(Lhs.EntryRangeOffsets.GetData(), Rhs.EntryRangeOffsets.GetData(), Lhs.EntryRangeOffsets.Num()) && ispc::LearningInt32ArraysEqual(Lhs.EntryRangeNums.GetData(), Rhs.EntryRangeNums.GetData(), Lhs.EntryRangeNums.Num()) && ispc::LearningInt32ArraysEqual(Lhs.RangeStarts.GetData(), Rhs.RangeStarts.GetData(), Lhs.RangeStarts.Num()) && ispc::LearningInt32ArraysEqual(Lhs.RangeLengths.GetData(), Rhs.RangeLengths.GetData(), Lhs.RangeLengths.Num()) && ispc::LearningInt32ArraysEqual(Lhs.RangeOffsets.GetData(), Rhs.RangeOffsets.GetData(), Lhs.RangeOffsets.Num())
2336   Ветка препроцессора — #else
2337     Возвращает Lhs.EntrySequences.Num() == Rhs.EntrySequences.Num() && Lhs.RangeStarts.Num() == Rhs.RangeStarts.Num() && Array::Equal(Lhs.EntrySequences, Rhs.EntrySequences) && Array::Equal(Lhs.EntryRangeOffsets, Rhs.EntryRangeOffsets) && Array::Equal(Lhs.EntryRangeNums, Rhs.EntryRangeNums) && Array::Equal(Lhs.RangeStarts, Rhs.RangeStarts) && Array::Equal(Lhs.RangeLengths, Rhs.RangeLengths) && Array::Equal(Lhs.RangeOffsets, Rhs.RangeOffsets)
```

<a id="sym-254479"></a>

## UE::Learning::FrameRangeSet::Union

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2349 · function

```
void UE::Learning::FrameRangeSet::Union(FFrameRangeSet & OutFrameRangeSet,const FFrameSet & FrameSet,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 2349–2500

```
2351 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Union)
2353 Вызывает FrameSet.Check()
2353 Вызывает FrameRangeSet.Check()
2355 Если (FrameSet.IsEmpty())
2355   Записывает в OutFrameRangeSet значение FrameRangeSet
2355   Завершает вызов без значения
2359 Объявляет — const int32 LhsEntryNum = FrameSet.GetEntryNum();
2360 Объявляет — const int32 RhsEntryNum = FrameRangeSet.GetEntryNum();
2361 Объявляет — const int32 LhsRangeNum = FrameSet.GetTotalFrameNum();
2362 Объявляет — const int32 RhsRangeNum = FrameRangeSet.GetTotalRangeNum();
2365 Вызывает OutFrameRangeSet.EntrySequences.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
2366 Вызывает OutFrameRangeSet.EntryRangeOffsets.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
2367 Вызывает OutFrameRangeSet.EntryRangeNums.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
2368 Вызывает OutFrameRangeSet.RangeStarts.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2369 Вызывает OutFrameRangeSet.RangeLengths.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2372 Объявляет — int32 OutIndex = 0;
2373 Объявляет — int32 LhsIndex = 0;
2374 Объявляет — int32 RhsIndex = 0;
2377 Объявляет — int32 RangeIndex = 0;
2380 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
2383   Если (FrameSet.GetEntrySequence(LhsIndex) < FrameRangeSet.GetEntrySequence(RhsIndex))
2385     Вызывает check(FrameSet.GetEntryFrameNum(LhsIndex) > 0)
2388     Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameSet.GetEntrySequence(LhsIndex)
2389     Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2390     Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение FrameSet.GetEntryFrameNum(LhsIndex)
2392     Вызывает FrameRangeSet::Private::RangesCopyFrames( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, FrameSet.GetEntryFrameNum(LhsIndex)), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, FrameSet.GetEntryFrameNum(LhsIndex)), FrameSet.GetEntryFrames(LhsIndex))
2397     Обновляет RangeIndex операцией += с FrameSet.GetEntryFrameNum(LhsIndex)
2398     Операция — OutIndex++
2399     Операция — LhsIndex++
2402   Иначе
2402     Если (FrameRangeSet.GetEntrySequence(RhsIndex) < FrameSet.GetEntrySequence(LhsIndex))
2404       Вызывает check(FrameRangeSet.GetEntryRangeNum(RhsIndex) > 0)
2407       Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameRangeSet.GetEntrySequence(RhsIndex)
2408       Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2409       Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение FrameRangeSet.GetEntryRangeNum(RhsIndex)
2411       Вызывает FrameRangeSet::Private::RangesCopy( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(RhsIndex)), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(RhsIndex)), FrameRangeSet.GetEntryRangeStarts(RhsIndex), FrameRangeSet.GetEntryRangeLengths(RhsIndex))
2417       Обновляет RangeIndex операцией += с FrameRangeSet.GetEntryRangeNum(RhsIndex)
2418       Операция — OutIndex++
2419       Операция — RhsIndex++
2422     Иначе
2424       Вызывает check(FrameSet.GetEntryFrameNum(LhsIndex) > 0)
2425       Вызывает check(FrameRangeSet.GetEntryRangeNum(RhsIndex) > 0)
2428       Объявляет — const int32 RangeNum = FrameRangeSet::Private::FramesRangesUnion( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, OutFrameRangeSet.RangeStarts.Num() - RangeIndex), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, OutFrameRangeSet.RangeLengths.Num() - RangeIndex), FrameSet.GetEntryFrames(LhsIndex), FrameRangeSet.GetEntryRangeStarts(RhsIndex), FrameRangeSet.GetEntryRangeLengths(RhsIndex));
2435       Вызывает check(RangeNum > 0)
2436       Вызывает check(RangeNum <= FrameSet.GetEntryFrameNum(LhsIndex) + FrameRangeSet.GetEntryRangeNum(RhsIndex))
2438       Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameSet.GetEntrySequence(LhsIndex)
2439       Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2440       Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение RangeNum
2441       Обновляет RangeIndex операцией += с RangeNum
2442       Операция — OutIndex++
2443       Операция — LhsIndex++
2444       Операция — RhsIndex++
2449 Цикл с условием — while (LhsIndex < LhsEntryNum)
2451   Вызывает check(RhsIndex == RhsEntryNum)
2452   Вызывает check(FrameSet.GetEntryFrameNum(LhsIndex) > 0)
2455   Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameSet.GetEntrySequence(LhsIndex)
2456   Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2457   Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение FrameSet.GetEntryFrameNum(LhsIndex)
2459   Вызывает FrameRangeSet::Private::RangesCopyFrames( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, FrameSet.GetEntryFrameNum(LhsIndex)), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, FrameSet.GetEntryFrameNum(LhsIndex)), FrameSet.GetEntryFrames(LhsIndex))
2464   Обновляет RangeIndex операцией += с FrameSet.GetEntryFrameNum(LhsIndex)
2465   Операция — OutIndex++
2466   Операция — LhsIndex++
2470 Цикл с условием — while (RhsIndex < RhsEntryNum)
2472   Вызывает check(LhsIndex == LhsEntryNum)
2473   Вызывает check(FrameRangeSet.GetEntryRangeNum(RhsIndex) > 0)
2476   Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameRangeSet.GetEntrySequence(RhsIndex)
2477   Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2478   Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение FrameRangeSet.GetEntryRangeNum(RhsIndex)
2480   Вызывает FrameRangeSet::Private::RangesCopy( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(RhsIndex)), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(RhsIndex)), FrameRangeSet.GetEntryRangeStarts(RhsIndex), FrameRangeSet.GetEntryRangeLengths(RhsIndex))
2486   Обновляет RangeIndex операцией += с FrameRangeSet.GetEntryRangeNum(RhsIndex)
2487   Операция — OutIndex++
2488   Операция — RhsIndex++
2492 Вызывает OutFrameRangeSet.EntrySequences.SetNumUninitialized({ OutIndex })
2493 Вызывает OutFrameRangeSet.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
2494 Вызывает OutFrameRangeSet.EntryRangeNums.SetNumUninitialized({ OutIndex })
2495 Вызывает OutFrameRangeSet.RangeStarts.SetNumUninitialized({ RangeIndex })
2496 Вызывает OutFrameRangeSet.RangeLengths.SetNumUninitialized({ RangeIndex })
2497 Вызывает OutFrameRangeSet.RangeOffsets.SetNumUninitialized({ RangeIndex })
2498 Вызывает Private::ComputeRangeOffsets(OutFrameRangeSet.RangeOffsets, OutFrameRangeSet.RangeLengths)
2499 Вызывает OutFrameRangeSet.Check()
```

<a id="sym-254480"></a>

## UE::Learning::FrameRangeSet::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2502 · function

```
void UE::Learning::FrameRangeSet::Intersection(FFrameSet & OutFrameSet,const FFrameSet & FrameSet,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 2502–2575

```
2504 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Intersection)
2506 Вызывает FrameSet.Check()
2506 Вызывает FrameRangeSet.Check()
2508 Если (FrameSet.IsEmpty())
2508   Вызывает OutFrameSet.Empty()
2508   Завершает вызов без значения
2509 Если (FrameRangeSet.IsEmpty())
2509   Вызывает OutFrameSet.Empty()
2509   Завершает вызов без значения
2511 Объявляет — const int32 LhsEntryNum = FrameSet.GetEntryNum();
2512 Объявляет — const int32 RhsEntryNum = FrameRangeSet.GetEntryNum();
2513 Объявляет — const int32 LhsFrameNum = FrameSet.GetTotalFrameNum();
2516 Вызывает OutFrameSet.EntrySequences.SetNumUninitialized({ LhsEntryNum })
2517 Вызывает OutFrameSet.EntryFrameOffsets.SetNumUninitialized({ LhsEntryNum })
2518 Вызывает OutFrameSet.EntryFrameNums.SetNumUninitialized({ LhsEntryNum })
2519 Вызывает OutFrameSet.Frames.SetNumUninitialized({ LhsFrameNum })
2522 Объявляет — int32 OutIndex = 0;
2523 Объявляет — int32 LhsIndex = 0;
2524 Объявляет — int32 RhsIndex = 0;
2527 Объявляет — int32 FrameIndex = 0;
2530 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
2533   Если (FrameSet.GetEntrySequence(LhsIndex) < FrameRangeSet.GetEntrySequence(RhsIndex))
2535     Операция — LhsIndex++
2538   Иначе
2538     Если (FrameRangeSet.GetEntrySequence(RhsIndex) < FrameSet.GetEntrySequence(LhsIndex))
2540       Операция — RhsIndex++
2543     Иначе
2545       Вызывает check(FrameRangeSet.GetEntrySequence(RhsIndex) == FrameSet.GetEntrySequence(LhsIndex))
2548       Объявляет — const int32 EventNum = Private::FramesRangesIntersection( OutFrameSet.Frames.Slice(FrameIndex, OutFrameSet.Frames.Num() - FrameIndex), FrameSet.GetEntryFrames(LhsIndex), FrameRangeSet.GetEntryRangeStarts(RhsIndex), FrameRangeSet.GetEntryRangeLengths(RhsIndex));
2554       Вызывает check(EventNum <= FrameSet.GetEntryFrameNum(LhsIndex))
2556       Если (EventNum > 0)
2558         Записывает в OutFrameSet.EntrySequences[OutIndex] значение FrameSet.GetEntrySequence(LhsIndex)
2559         Записывает в OutFrameSet.EntryFrameOffsets[OutIndex] значение FrameIndex
2560         Записывает в OutFrameSet.EntryFrameNums[OutIndex] значение EventNum
2561         Обновляет FrameIndex операцией += с EventNum
2562         Операция — OutIndex++
2565       Операция — LhsIndex++
2565       Операция — RhsIndex++
2570 Вызывает OutFrameSet.EntrySequences.SetNumUninitialized({ OutIndex })
2571 Вызывает OutFrameSet.EntryFrameOffsets.SetNumUninitialized({ OutIndex })
2572 Вызывает OutFrameSet.EntryFrameNums.SetNumUninitialized({ OutIndex })
2573 Вызывает OutFrameSet.Frames.SetNumUninitialized({ FrameIndex })
2574 Вызывает OutFrameSet.Check()
```

<a id="sym-254481"></a>

## UE::Learning::FrameRangeSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2577 · function

```
void UE::Learning::FrameRangeSet::Difference(FFrameSet & OutFrameSet,const FFrameSet & FrameSet,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 2577–2686

```
2579 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Difference)
2581 Вызывает FrameSet.Check()
2581 Вызывает FrameRangeSet.Check()
2583 Если (FrameSet.IsEmpty())
2583   Вызывает OutFrameSet.Empty()
2583   Завершает вызов без значения
2584 Если (FrameRangeSet.IsEmpty())
2584   Записывает в OutFrameSet значение FrameSet
2584   Завершает вызов без значения
2586 Объявляет — const int32 LhsEntryNum = FrameSet.GetEntryNum();
2587 Объявляет — const int32 RhsEntryNum = FrameRangeSet.GetEntryNum();
2588 Объявляет — const int32 LhsFrameNum = FrameSet.GetTotalFrameNum();
2591 Вызывает OutFrameSet.EntrySequences.SetNumUninitialized({ LhsEntryNum })
2592 Вызывает OutFrameSet.EntryFrameOffsets.SetNumUninitialized({ LhsEntryNum })
2593 Вызывает OutFrameSet.EntryFrameNums.SetNumUninitialized({ LhsEntryNum })
2594 Вызывает OutFrameSet.Frames.SetNumUninitialized({ LhsFrameNum })
2597 Объявляет — int32 OutIndex = 0;
2598 Объявляет — int32 LhsIndex = 0;
2599 Объявляет — int32 RhsIndex = 0;
2602 Объявляет — int32 FrameIndex = 0;
2605 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
2608   Если (FrameSet.GetEntrySequence(LhsIndex) < FrameRangeSet.GetEntrySequence(RhsIndex))
2611     Если (FrameSet.GetEntryFrameNum(LhsIndex) > 0)
2613       Записывает в OutFrameSet.EntrySequences[OutIndex] значение FrameSet.GetEntrySequence(LhsIndex)
2614       Записывает в OutFrameSet.EntryFrameOffsets[OutIndex] значение FrameIndex
2615       Записывает в OutFrameSet.EntryFrameNums[OutIndex] значение FrameSet.GetEntryFrameNum(LhsIndex)
2617       Вызывает FrameRangeSet::Private::FramesCopy( OutFrameSet.Frames.Slice(FrameIndex, FrameSet.GetEntryFrameNum(LhsIndex)), FrameSet.GetEntryFrames(LhsIndex))
2621       Обновляет FrameIndex операцией += с FrameSet.GetEntryFrameNum(LhsIndex)
2622       Операция — OutIndex++
2625     Операция — LhsIndex++
2628   Иначе
2628     Если (FrameRangeSet.GetEntrySequence(RhsIndex) < FrameSet.GetEntrySequence(LhsIndex))
2630       Операция — RhsIndex++
2633     Иначе
2635       Вызывает check(FrameRangeSet.GetEntrySequence(RhsIndex) == FrameSet.GetEntrySequence(LhsIndex))
2638       Объявляет — const int32 EventNum = Private::FramesRangesDifference( OutFrameSet.Frames.Slice(FrameIndex, OutFrameSet.Frames.Num() - FrameIndex), FrameSet.GetEntryFrames(LhsIndex), FrameRangeSet.GetEntryRangeStarts(RhsIndex), FrameRangeSet.GetEntryRangeLengths(RhsIndex));
2644       Вызывает check(EventNum <= FrameSet.GetEntryFrameNum(LhsIndex))
2646       Если (EventNum > 0)
2648         Записывает в OutFrameSet.EntrySequences[OutIndex] значение FrameSet.GetEntrySequence(LhsIndex)
2649         Записывает в OutFrameSet.EntryFrameOffsets[OutIndex] значение FrameIndex
2650         Записывает в OutFrameSet.EntryFrameNums[OutIndex] значение EventNum
2651         Обновляет FrameIndex операцией += с EventNum
2652         Операция — OutIndex++
2655       Операция — LhsIndex++
2655       Операция — RhsIndex++
2660 Цикл с условием — while (LhsIndex < LhsEntryNum)
2663   Если (FrameSet.GetEntryFrameNum(LhsIndex) > 0)
2665     Записывает в OutFrameSet.EntrySequences[OutIndex] значение FrameSet.GetEntrySequence(LhsIndex)
2666     Записывает в OutFrameSet.EntryFrameOffsets[OutIndex] значение FrameIndex
2667     Записывает в OutFrameSet.EntryFrameNums[OutIndex] значение FrameSet.GetEntryFrameNum(LhsIndex)
2669     Вызывает FrameRangeSet::Private::FramesCopy( OutFrameSet.Frames.Slice(FrameIndex, FrameSet.GetEntryFrameNum(LhsIndex)), FrameSet.GetEntryFrames(LhsIndex))
2673     Обновляет FrameIndex операцией += с FrameSet.GetEntryFrameNum(LhsIndex)
2674     Операция — OutIndex++
2677   Операция — LhsIndex++
2681 Вызывает OutFrameSet.EntrySequences.SetNumUninitialized({ OutIndex })
2682 Вызывает OutFrameSet.EntryFrameOffsets.SetNumUninitialized({ OutIndex })
2683 Вызывает OutFrameSet.EntryFrameNums.SetNumUninitialized({ OutIndex })
2684 Вызывает OutFrameSet.Frames.SetNumUninitialized({ FrameIndex })
2685 Вызывает OutFrameSet.Check()
```

<a id="sym-254482"></a>

## UE::Learning::FrameRangeSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2688 · function

```
void UE::Learning::FrameRangeSet::Difference(FFrameRangeSet & OutFrameRangeSet,const FFrameRangeSet & FrameRangeSet,const FFrameSet & FrameSet)
```

AST · строки 2688–2804

```
2690 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Difference)
2692 Вызывает FrameRangeSet.Check()
2692 Вызывает FrameSet.Check()
2694 Если (FrameRangeSet.IsEmpty())
2694   Вызывает OutFrameRangeSet.Empty()
2694   Завершает вызов без значения
2695 Если (FrameSet.IsEmpty())
2695   Записывает в OutFrameRangeSet значение FrameRangeSet
2695   Завершает вызов без значения
2697 Объявляет — const int32 LhsEntryNum = FrameRangeSet.GetEntryNum();
2698 Объявляет — const int32 RhsEntryNum = FrameSet.GetEntryNum();
2699 Объявляет — const int32 LhsRangeNum = FrameRangeSet.GetTotalRangeNum();
2700 Объявляет — const int32 RhsRangeNum = FrameSet.GetTotalFrameNum();
2703 Вызывает OutFrameRangeSet.EntrySequences.SetNumUninitialized({ LhsEntryNum })
2704 Вызывает OutFrameRangeSet.EntryRangeOffsets.SetNumUninitialized({ LhsEntryNum })
2705 Вызывает OutFrameRangeSet.EntryRangeNums.SetNumUninitialized({ LhsEntryNum })
2706 Вызывает OutFrameRangeSet.RangeStarts.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2707 Вызывает OutFrameRangeSet.RangeLengths.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2710 Объявляет — int32 OutIndex = 0;
2711 Объявляет — int32 LhsIndex = 0;
2712 Объявляет — int32 RhsIndex = 0;
2715 Объявляет — int32 RangeIndex = 0;
2718 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
2721   Если (FrameRangeSet.GetEntrySequence(LhsIndex) < FrameSet.GetEntrySequence(RhsIndex))
2723     Вызывает check(FrameRangeSet.GetEntryRangeNum(LhsIndex) > 0)
2726     Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameRangeSet.GetEntrySequence(LhsIndex)
2727     Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2728     Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение FrameRangeSet.GetEntryRangeNum(LhsIndex)
2730     Вызывает FrameRangeSet::Private::RangesCopy( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(LhsIndex)), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(LhsIndex)), FrameRangeSet.GetEntryRangeStarts(LhsIndex), FrameRangeSet.GetEntryRangeLengths(LhsIndex))
2736     Обновляет RangeIndex операцией += с FrameRangeSet.GetEntryRangeNum(LhsIndex)
2737     Операция — OutIndex++
2738     Операция — LhsIndex++
2741   Иначе
2741     Если (FrameSet.GetEntrySequence(RhsIndex) < FrameRangeSet.GetEntrySequence(LhsIndex))
2743       Операция — RhsIndex++
2746     Иначе
2748       Вызывает check(FrameRangeSet.GetEntryRangeNum(LhsIndex) > 0)
2749       Вызывает check(FrameSet.GetEntryFrameNum(RhsIndex) > 0)
2752       Объявляет — const int32 RangeNum = FrameRangeSet::Private::RangesFramesDifference( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, OutFrameRangeSet.RangeStarts.Num() - RangeIndex), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, OutFrameRangeSet.RangeLengths.Num() - RangeIndex), FrameRangeSet.GetEntryRangeStarts(LhsIndex), FrameRangeSet.GetEntryRangeLengths(LhsIndex), FrameSet.GetEntryFrames(RhsIndex));
2759       Вызывает check(RangeNum <= FrameRangeSet.GetEntryRangeNum(LhsIndex) + FrameSet.GetEntryFrameNum(RhsIndex))
2761       Если (RangeNum > 0)
2763         Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameRangeSet.GetEntrySequence(LhsIndex)
2764         Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2765         Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение RangeNum
2766         Обновляет RangeIndex операцией += с RangeNum
2767         Операция — OutIndex++
2770       Операция — LhsIndex++
2770       Операция — RhsIndex++
2775 Цикл с условием — while (LhsIndex < LhsEntryNum)
2777   Вызывает check(FrameRangeSet.GetEntryRangeNum(LhsIndex) > 0)
2780   Записывает в OutFrameRangeSet.EntrySequences[OutIndex] значение FrameRangeSet.GetEntrySequence(LhsIndex)
2781   Записывает в OutFrameRangeSet.EntryRangeOffsets[OutIndex] значение RangeIndex
2782   Записывает в OutFrameRangeSet.EntryRangeNums[OutIndex] значение FrameRangeSet.GetEntryRangeNum(LhsIndex)
2784   Вызывает FrameRangeSet::Private::RangesCopy( OutFrameRangeSet.RangeStarts.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(LhsIndex)), OutFrameRangeSet.RangeLengths.Slice(RangeIndex, FrameRangeSet.GetEntryRangeNum(LhsIndex)), FrameRangeSet.GetEntryRangeStarts(LhsIndex), FrameRangeSet.GetEntryRangeLengths(LhsIndex))
2790   Обновляет RangeIndex операцией += с FrameRangeSet.GetEntryRangeNum(LhsIndex)
2791   Операция — OutIndex++
2792   Операция — LhsIndex++
2796 Вызывает OutFrameRangeSet.EntrySequences.SetNumUninitialized({ OutIndex })
2797 Вызывает OutFrameRangeSet.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
2798 Вызывает OutFrameRangeSet.EntryRangeNums.SetNumUninitialized({ OutIndex })
2799 Вызывает OutFrameRangeSet.RangeStarts.SetNumUninitialized({ RangeIndex })
2800 Вызывает OutFrameRangeSet.RangeLengths.SetNumUninitialized({ RangeIndex })
2801 Вызывает OutFrameRangeSet.RangeOffsets.SetNumUninitialized({ RangeIndex })
2802 Вызывает Private::ComputeRangeOffsets(OutFrameRangeSet.RangeOffsets, OutFrameRangeSet.RangeLengths)
2803 Вызывает OutFrameRangeSet.Check()
```

<a id="sym-254483"></a>

## UE::Learning::FrameRangeSet::Union

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2806 · function

```
void UE::Learning::FrameRangeSet::Union(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

AST · строки 2806–2962

```
2808 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Union)
2810 Вызывает Lhs.Check()
2810 Вызывает Rhs.Check()
2812 Если (Lhs.IsEmpty())
2812   Записывает в Out значение Rhs
2812   Завершает вызов без значения
2813 Если (Rhs.IsEmpty())
2813   Записывает в Out значение Lhs
2813   Завершает вызов без значения
2814 Если (Equal(Lhs, Rhs))
2814   Записывает в Out значение Lhs
2814   Завершает вызов без значения
2818 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
2819 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
2820 Объявляет — const int32 LhsRangeNum = Lhs.GetTotalRangeNum();
2821 Объявляет — const int32 RhsRangeNum = Rhs.GetTotalRangeNum();
2824 Вызывает Out.EntrySequences.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
2825 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
2826 Вызывает Out.EntryRangeNums.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
2827 Вызывает Out.RangeStarts.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2828 Вызывает Out.RangeLengths.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2831 Объявляет — int32 OutIndex = 0;
2832 Объявляет — int32 LhsIndex = 0;
2833 Объявляет — int32 RhsIndex = 0;
2836 Объявляет — int32 RangeIndex = 0;
2839 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
2842   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
2844     Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
2847     Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
2848     Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
2849     Записывает в Out.EntryRangeNums[OutIndex] значение Lhs.GetEntryRangeNum(LhsIndex)
2851     Вызывает FrameRangeSet::Private::RangesCopy( Out.RangeStarts.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Out.RangeLengths.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex))
2857     Обновляет RangeIndex операцией += с Lhs.GetEntryRangeNum(LhsIndex)
2858     Операция — OutIndex++
2859     Операция — LhsIndex++
2862   Иначе
2862     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
2864       Вызывает check(Rhs.GetEntryRangeNum(RhsIndex) > 0)
2867       Записывает в Out.EntrySequences[OutIndex] значение Rhs.GetEntrySequence(RhsIndex)
2868       Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
2869       Записывает в Out.EntryRangeNums[OutIndex] значение Rhs.GetEntryRangeNum(RhsIndex)
2871       Вызывает FrameRangeSet::Private::RangesCopy( Out.RangeStarts.Slice(RangeIndex, Rhs.GetEntryRangeNum(RhsIndex)), Out.RangeLengths.Slice(RangeIndex, Rhs.GetEntryRangeNum(RhsIndex)), Rhs.GetEntryRangeStarts(RhsIndex), Rhs.GetEntryRangeLengths(RhsIndex))
2877       Обновляет RangeIndex операцией += с Rhs.GetEntryRangeNum(RhsIndex)
2878       Операция — OutIndex++
2879       Операция — RhsIndex++
2882     Иначе
2884       Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
2885       Вызывает check(Rhs.GetEntryRangeNum(RhsIndex) > 0)
2888       Объявляет — const int32 RangeNum = FrameRangeSet::Private::RangesUnion( Out.RangeStarts.Slice(RangeIndex, Out.RangeStarts.Num() - RangeIndex), Out.RangeLengths.Slice(RangeIndex, Out.RangeLengths.Num() - RangeIndex), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex), Rhs.GetEntryRangeStarts(RhsIndex), Rhs.GetEntryRangeLengths(RhsIndex));
2896       Вызывает check(RangeNum > 0)
2897       Вызывает check(RangeNum <= Lhs.GetEntryRangeNum(LhsIndex) + Rhs.GetEntryRangeNum(RhsIndex))
2899       Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
2900       Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
2901       Записывает в Out.EntryRangeNums[OutIndex] значение RangeNum
2902       Обновляет RangeIndex операцией += с RangeNum
2903       Операция — OutIndex++
2904       Операция — LhsIndex++
2905       Операция — RhsIndex++
2910 Цикл с условием — while (LhsIndex < LhsEntryNum)
2912   Вызывает check(RhsIndex == RhsEntryNum)
2913   Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
2916   Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
2917   Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
2918   Записывает в Out.EntryRangeNums[OutIndex] значение Lhs.GetEntryRangeNum(LhsIndex)
2920   Вызывает FrameRangeSet::Private::RangesCopy( Out.RangeStarts.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Out.RangeLengths.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex))
2926   Обновляет RangeIndex операцией += с Lhs.GetEntryRangeNum(LhsIndex)
2927   Операция — OutIndex++
2928   Операция — LhsIndex++
2932 Цикл с условием — while (RhsIndex < RhsEntryNum)
2934   Вызывает check(LhsIndex == LhsEntryNum)
2935   Вызывает check(Rhs.GetEntryRangeNum(RhsIndex) > 0)
2938   Записывает в Out.EntrySequences[OutIndex] значение Rhs.GetEntrySequence(RhsIndex)
2939   Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
2940   Записывает в Out.EntryRangeNums[OutIndex] значение Rhs.GetEntryRangeNum(RhsIndex)
2942   Вызывает FrameRangeSet::Private::RangesCopy( Out.RangeStarts.Slice(RangeIndex, Rhs.GetEntryRangeNum(RhsIndex)), Out.RangeLengths.Slice(RangeIndex, Rhs.GetEntryRangeNum(RhsIndex)), Rhs.GetEntryRangeStarts(RhsIndex), Rhs.GetEntryRangeLengths(RhsIndex))
2948   Обновляет RangeIndex операцией += с Rhs.GetEntryRangeNum(RhsIndex)
2949   Операция — OutIndex++
2950   Операция — RhsIndex++
2954 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
2955 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
2956 Вызывает Out.EntryRangeNums.SetNumUninitialized({ OutIndex })
2957 Вызывает Out.RangeStarts.SetNumUninitialized({ RangeIndex })
2958 Вызывает Out.RangeLengths.SetNumUninitialized({ RangeIndex })
2959 Вызывает Out.RangeOffsets.SetNumUninitialized({ RangeIndex })
2960 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
2961 Вызывает Out.Check()
```

<a id="sym-254484"></a>

## UE::Learning::FrameRangeSet::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 2964 · function

```
void UE::Learning::FrameRangeSet::Intersection(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

AST · строки 2964–3046

```
2966 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Intersection)
2968 Вызывает Lhs.Check()
2968 Вызывает Rhs.Check()
2970 Если (Lhs.IsEmpty())
2970   Вызывает Out.Empty()
2970   Завершает вызов без значения
2971 Если (Rhs.IsEmpty())
2971   Вызывает Out.Empty()
2971   Завершает вызов без значения
2972 Если (Equal(Lhs, Rhs))
2972   Записывает в Out значение Lhs
2972   Завершает вызов без значения
2974 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
2975 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
2976 Объявляет — const int32 LhsRangeNum = Lhs.GetTotalRangeNum();
2977 Объявляет — const int32 RhsRangeNum = Rhs.GetTotalRangeNum();
2980 Вызывает Out.EntrySequences.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
2981 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
2982 Вызывает Out.EntryRangeNums.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
2983 Вызывает Out.RangeStarts.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2984 Вызывает Out.RangeLengths.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
2987 Объявляет — int32 OutIndex = 0;
2988 Объявляет — int32 LhsIndex = 0;
2989 Объявляет — int32 RhsIndex = 0;
2992 Объявляет — int32 RangeIndex = 0;
2995 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
2998   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
3000     Операция — LhsIndex++
3003   Иначе
3003     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
3005       Операция — RhsIndex++
3008     Иначе
3010       Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
3011       Вызывает check(Rhs.GetEntryRangeNum(RhsIndex) > 0)
3014       Объявляет — const int32 RangeNum = FrameRangeSet::Private::RangesIntersection( Out.RangeStarts.Slice(RangeIndex, Out.RangeStarts.Num() - RangeIndex), Out.RangeLengths.Slice(RangeIndex, Out.RangeLengths.Num() - RangeIndex), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex), Rhs.GetEntryRangeStarts(RhsIndex), Rhs.GetEntryRangeLengths(RhsIndex));
3022       Вызывает check(RangeNum <= Lhs.GetEntryRangeNum(LhsIndex) + Rhs.GetEntryRangeNum(RhsIndex))
3024       Если (RangeNum > 0)
3026         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
3027         Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
3028         Записывает в Out.EntryRangeNums[OutIndex] значение RangeNum
3029         Обновляет RangeIndex операцией += с RangeNum
3030         Операция — OutIndex++
3033       Операция — LhsIndex++
3033       Операция — RhsIndex++
3038 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
3039 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
3040 Вызывает Out.EntryRangeNums.SetNumUninitialized({ OutIndex })
3041 Вызывает Out.RangeStarts.SetNumUninitialized({ RangeIndex })
3042 Вызывает Out.RangeLengths.SetNumUninitialized({ RangeIndex })
3043 Вызывает Out.RangeOffsets.SetNumUninitialized({ RangeIndex })
3044 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
3045 Вызывает Out.Check()
```

<a id="sym-254485"></a>

## UE::Learning::FrameRangeSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3048 · function

```
void UE::Learning::FrameRangeSet::Difference(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

AST · строки 3048–3166

```
3050 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Difference)
3052 Вызывает Lhs.Check()
3052 Вызывает Rhs.Check()
3054 Если (Lhs.IsEmpty())
3054   Вызывает Out.Empty()
3054   Завершает вызов без значения
3055 Если (Rhs.IsEmpty())
3055   Записывает в Out значение Lhs
3055   Завершает вызов без значения
3056 Если (Equal(Lhs, Rhs))
3056   Вызывает Out.Empty()
3056   Завершает вызов без значения
3058 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
3059 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
3060 Объявляет — const int32 LhsRangeNum = Lhs.GetTotalRangeNum();
3061 Объявляет — const int32 RhsRangeNum = Rhs.GetTotalRangeNum();
3064 Вызывает Out.EntrySequences.SetNumUninitialized({ LhsEntryNum })
3065 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ LhsEntryNum })
3066 Вызывает Out.EntryRangeNums.SetNumUninitialized({ LhsEntryNum })
3067 Вызывает Out.RangeStarts.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
3068 Вызывает Out.RangeLengths.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
3071 Объявляет — int32 OutIndex = 0;
3072 Объявляет — int32 LhsIndex = 0;
3073 Объявляет — int32 RhsIndex = 0;
3076 Объявляет — int32 RangeIndex = 0;
3079 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
3082   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
3084     Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
3087     Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
3088     Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
3089     Записывает в Out.EntryRangeNums[OutIndex] значение Lhs.GetEntryRangeNum(LhsIndex)
3091     Вызывает FrameRangeSet::Private::RangesCopy( Out.RangeStarts.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Out.RangeLengths.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex))
3097     Обновляет RangeIndex операцией += с Lhs.GetEntryRangeNum(LhsIndex)
3098     Операция — OutIndex++
3099     Операция — LhsIndex++
3102   Иначе
3102     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
3104       Операция — RhsIndex++
3107     Иначе
3109       Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
3110       Вызывает check(Rhs.GetEntryRangeNum(RhsIndex) > 0)
3113       Объявляет — const int32 RangeNum = FrameRangeSet::Private::RangesDifference( Out.RangeStarts.Slice(RangeIndex, Out.RangeStarts.Num() - RangeIndex), Out.RangeLengths.Slice(RangeIndex, Out.RangeLengths.Num() - RangeIndex), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex), Rhs.GetEntryRangeStarts(RhsIndex), Rhs.GetEntryRangeLengths(RhsIndex));
3121       Вызывает check(RangeNum <= Lhs.GetEntryRangeNum(LhsIndex) + Rhs.GetEntryRangeNum(RhsIndex))
3123       Если (RangeNum > 0)
3125         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
3126         Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
3127         Записывает в Out.EntryRangeNums[OutIndex] значение RangeNum
3128         Обновляет RangeIndex операцией += с RangeNum
3129         Операция — OutIndex++
3132       Операция — LhsIndex++
3132       Операция — RhsIndex++
3137 Цикл с условием — while (LhsIndex < LhsEntryNum)
3139   Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
3142   Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
3143   Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
3144   Записывает в Out.EntryRangeNums[OutIndex] значение Lhs.GetEntryRangeNum(LhsIndex)
3146   Вызывает FrameRangeSet::Private::RangesCopy( Out.RangeStarts.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Out.RangeLengths.Slice(RangeIndex, Lhs.GetEntryRangeNum(LhsIndex)), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex))
3152   Обновляет RangeIndex операцией += с Lhs.GetEntryRangeNum(LhsIndex)
3153   Операция — OutIndex++
3154   Операция — LhsIndex++
3158 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
3159 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
3160 Вызывает Out.EntryRangeNums.SetNumUninitialized({ OutIndex })
3161 Вызывает Out.RangeStarts.SetNumUninitialized({ RangeIndex })
3162 Вызывает Out.RangeLengths.SetNumUninitialized({ RangeIndex })
3163 Вызывает Out.RangeOffsets.SetNumUninitialized({ RangeIndex })
3164 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
3165 Вызывает Out.Check()
```

<a id="sym-254486"></a>

## UE::Learning::FrameRangeSet::IntersectionWithOffsets

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3168 · function

```
int32 UE::Learning::FrameRangeSet::IntersectionWithOffsets(FFrameRangeSet & Out,TLearningArrayView<1,int32> OutLhsOffsets,TLearningArrayView<1,int32> OutRhsOffsets,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

AST · строки 3168–3281

```
3175 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::IntersectionWithOffsets)
3177 Вызывает Lhs.Check()
3177 Вызывает Rhs.Check()
3179 Если (Equal(Lhs, Rhs))
3181   Записывает в Out значение Lhs
3182   Вызывает Array::Copy(OutLhsOffsets.Slice(0, Lhs.GetTotalRangeNum()), Lhs.GetAllRangeOffsets())
3183   Вызывает Array::Copy(OutRhsOffsets.Slice(0, Rhs.GetTotalRangeNum()), Rhs.GetAllRangeOffsets())
3184   Возвращает Out.GetTotalRangeNum()
3187 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
3188 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
3189 Объявляет — const int32 LhsRangeNum = Lhs.GetTotalRangeNum();
3190 Объявляет — const int32 RhsRangeNum = Rhs.GetTotalRangeNum();
3193 Вызывает Out.EntrySequences.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
3194 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
3195 Вызывает Out.EntryRangeNums.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
3196 Вызывает Out.RangeStarts.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
3197 Вызывает Out.RangeLengths.SetNumUninitialized({ LhsRangeNum + RhsRangeNum })
3200 Объявляет — int32 OutIndex = 0;
3201 Объявляет — int32 LhsIndex = 0;
3202 Объявляет — int32 RhsIndex = 0;
3205 Объявляет — int32 RangeIndex = 0;
3208 Объявляет — int32 OutIntersectionIdx = 0;
3209 Объявляет — int32 LhsOffset = 0;
3210 Объявляет — int32 RhsOffset = 0;
3213 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
3216   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
3218     Обновляет LhsOffset операцией += с Lhs.GetEntryTotalFrameNum(LhsIndex)
3219     Операция — LhsIndex++
3222   Иначе
3222     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
3224       Обновляет RhsOffset операцией += с Rhs.GetEntryTotalFrameNum(RhsIndex)
3225       Операция — RhsIndex++
3228     Иначе
3230       Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
3231       Вызывает check(Rhs.GetEntryRangeNum(RhsIndex) > 0)
3234       Объявляет — const int32 RangeNum = FrameRangeSet::Private::RangesIntersectionWithOffsets( Out.RangeStarts.Slice(RangeIndex, Out.RangeStarts.Num() - RangeIndex), Out.RangeLengths.Slice(RangeIndex, Out.RangeLengths.Num() - RangeIndex), OutLhsOffsets.Slice(RangeIndex, OutLhsOffsets.Num() - RangeIndex), OutRhsOffsets.Slice(RangeIndex, OutRhsOffsets.Num() - RangeIndex), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex), Rhs.GetEntryRangeStarts(RhsIndex), Rhs.GetEntryRangeLengths(RhsIndex), LhsOffset, RhsOffset);
3246       Вызывает Private::OffsetsCheck(OutLhsOffsets.Slice(0, RangeIndex + RangeNum), 0, LhsOffset + Lhs.GetEntryTotalFrameNum(LhsIndex))
3247       Вызывает Private::OffsetsCheck(OutRhsOffsets.Slice(0, RangeIndex + RangeNum), 0, RhsOffset + Rhs.GetEntryTotalFrameNum(RhsIndex))
3249       Вызывает check(RangeNum <= Lhs.GetEntryRangeNum(LhsIndex) + Rhs.GetEntryRangeNum(RhsIndex))
3251       Если (RangeNum > 0)
3253         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
3254         Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
3255         Записывает в Out.EntryRangeNums[OutIndex] значение RangeNum
3256         Обновляет RangeIndex операцией += с RangeNum
3257         Операция — OutIndex++
3260       Обновляет LhsOffset операцией += с Lhs.GetEntryTotalFrameNum(LhsIndex)
3261       Обновляет RhsOffset операцией += с Rhs.GetEntryTotalFrameNum(RhsIndex)
3262       Операция — LhsIndex++
3262       Операция — RhsIndex++
3267 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
3268 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
3269 Вызывает Out.EntryRangeNums.SetNumUninitialized({ OutIndex })
3270 Вызывает Out.RangeStarts.SetNumUninitialized({ RangeIndex })
3271 Вызывает Out.RangeLengths.SetNumUninitialized({ RangeIndex })
3272 Вызывает Out.RangeOffsets.SetNumUninitialized({ RangeIndex })
3273 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
3274 Вызывает Out.Check()
3276 Вызывает Private::OffsetsCheck(OutLhsOffsets.Slice(0, RangeIndex), 0, Lhs.GetTotalFrameNum())
3277 Вызывает Private::OffsetsCheck(OutRhsOffsets.Slice(0, RangeIndex), 0, Rhs.GetTotalFrameNum())
3279 Вызывает check(RangeIndex == Out.GetTotalRangeNum())
3280 Возвращает RangeIndex
```

<a id="sym-254487"></a>

## UE::Learning::FrameRangeSet::Bounds

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3283 · function

```
void UE::Learning::FrameRangeSet::Bounds(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 3283–3307

```
3285 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3287 Вызывает Out.EntrySequences.SetNumUninitialized({ EntryNum })
3288 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ EntryNum })
3289 Вызывает Out.EntryRangeNums.SetNumUninitialized({ EntryNum })
3290 Вызывает Out.RangeStarts.SetNumUninitialized({ EntryNum })
3291 Вызывает Out.RangeLengths.SetNumUninitialized({ EntryNum })
3293 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3295   Записывает в Out.EntrySequences[EntryIdx] значение FrameRangeSet.GetEntrySequence(EntryIdx)
3296   Записывает в Out.EntryRangeOffsets[EntryIdx] значение EntryIdx
3297   Записывает в Out.EntryRangeNums[EntryIdx] значение 1
3298   Записывает в Out.RangeStarts[EntryIdx] значение FrameRangeSet.GetEntryRangeStart(EntryIdx, 0)
3299   Записывает в Out.RangeLengths[EntryIdx] значение FrameRangeSet.GetEntryRangeStop(EntryIdx, FrameRangeSet.GetEntryRangeNum(EntryIdx) - 1) - FrameRangeSet.GetEntryRangeStart(EntryIdx, 0)
3304 Вызывает Out.RangeOffsets.SetNumUninitialized({ EntryNum })
3305 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
3306 Вызывает Out.Check()
```

<a id="sym-254488"></a>

## UE::Learning::FrameRangeSet::Bounds

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3309 · function

```
void UE::Learning::FrameRangeSet::Bounds(FFrameRangeSet & Out,const FFrameSet & FrameSet)
```

AST · строки 3309–3333

```
3311 Объявляет — const int32 EntryNum = FrameSet.GetEntryNum();
3313 Вызывает Out.EntrySequences.SetNumUninitialized({ EntryNum })
3314 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ EntryNum })
3315 Вызывает Out.EntryRangeNums.SetNumUninitialized({ EntryNum })
3316 Вызывает Out.RangeStarts.SetNumUninitialized({ EntryNum })
3317 Вызывает Out.RangeLengths.SetNumUninitialized({ EntryNum })
3319 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3321   Записывает в Out.EntrySequences[EntryIdx] значение FrameSet.GetEntrySequence(EntryIdx)
3322   Записывает в Out.EntryRangeOffsets[EntryIdx] значение EntryIdx
3323   Записывает в Out.EntryRangeNums[EntryIdx] значение 1
3324   Записывает в Out.RangeStarts[EntryIdx] значение FrameSet.GetEntryFrame(EntryIdx, 0)
3325   Записывает в Out.RangeLengths[EntryIdx] значение FrameSet.GetEntryFrame(EntryIdx, FrameSet.GetEntryFrameNum(EntryIdx) - 1) + 1 - FrameSet.GetEntryFrame(EntryIdx, 0)
3330 Вызывает Out.RangeOffsets.SetNumUninitialized({ EntryNum })
3331 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
3332 Вызывает Out.Check()
```

<a id="sym-254489"></a>

## UE::Learning::FrameRangeSet::Intersects

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3335 · function

```
void UE::Learning::FrameRangeSet::Intersects(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

AST · строки 3335–3416

```
3337 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Intersects)
3339 Вызывает Lhs.Check()
3339 Вызывает Rhs.Check()
3341 Если (Lhs.IsEmpty())
3341   Вызывает Out.Empty()
3341   Завершает вызов без значения
3342 Если (Rhs.IsEmpty())
3342   Вызывает Out.Empty()
3342   Завершает вызов без значения
3343 Если (Equal(Lhs, Rhs))
3343   Записывает в Out значение Lhs
3343   Завершает вызов без значения
3345 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
3346 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
3347 Объявляет — const int32 LhsRangeNum = Lhs.GetTotalRangeNum();
3350 Вызывает Out.EntrySequences.SetNumUninitialized({ LhsEntryNum })
3351 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ LhsEntryNum })
3352 Вызывает Out.EntryRangeNums.SetNumUninitialized({ LhsEntryNum })
3353 Вызывает Out.RangeStarts.SetNumUninitialized({ LhsRangeNum })
3354 Вызывает Out.RangeLengths.SetNumUninitialized({ LhsRangeNum })
3357 Объявляет — int32 OutIndex = 0;
3358 Объявляет — int32 LhsIndex = 0;
3359 Объявляет — int32 RhsIndex = 0;
3362 Объявляет — int32 RangeIndex = 0;
3365 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
3368   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
3370     Операция — LhsIndex++
3373   Иначе
3373     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
3375       Операция — RhsIndex++
3378     Иначе
3380       Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
3381       Вызывает check(Rhs.GetEntryRangeNum(RhsIndex) > 0)
3384       Объявляет — const int32 RangeNum = FrameRangeSet::Private::RangesIntersects( Out.RangeStarts.Slice(RangeIndex, Out.RangeStarts.Num() - RangeIndex), Out.RangeLengths.Slice(RangeIndex, Out.RangeLengths.Num() - RangeIndex), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex), Rhs.GetEntryRangeStarts(RhsIndex), Rhs.GetEntryRangeLengths(RhsIndex));
3392       Вызывает check(RangeNum <= Lhs.GetEntryRangeNum(LhsIndex))
3394       Если (RangeNum > 0)
3396         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
3397         Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
3398         Записывает в Out.EntryRangeNums[OutIndex] значение RangeNum
3399         Обновляет RangeIndex операцией += с RangeNum
3400         Операция — OutIndex++
3403       Операция — LhsIndex++
3403       Операция — RhsIndex++
3408 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
3409 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
3410 Вызывает Out.EntryRangeNums.SetNumUninitialized({ OutIndex })
3411 Вызывает Out.RangeStarts.SetNumUninitialized({ RangeIndex })
3412 Вызывает Out.RangeLengths.SetNumUninitialized({ RangeIndex })
3413 Вызывает Out.RangeOffsets.SetNumUninitialized({ RangeIndex })
3414 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
3415 Вызывает Out.Check()
```

<a id="sym-254490"></a>

## UE::Learning::FrameRangeSet::Intersects

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3418 · function

```
void UE::Learning::FrameRangeSet::Intersects(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameSet & Rhs)
```

AST · строки 3418–3497

```
3420 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameRangeSet::Intersects)
3422 Вызывает Lhs.Check()
3422 Вызывает Rhs.Check()
3424 Если (Lhs.IsEmpty())
3424   Вызывает Out.Empty()
3424   Завершает вызов без значения
3425 Если (Rhs.IsEmpty())
3425   Вызывает Out.Empty()
3425   Завершает вызов без значения
3427 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
3428 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
3429 Объявляет — const int32 LhsRangeNum = Lhs.GetTotalRangeNum();
3432 Вызывает Out.EntrySequences.SetNumUninitialized({ LhsEntryNum })
3433 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ LhsEntryNum })
3434 Вызывает Out.EntryRangeNums.SetNumUninitialized({ LhsEntryNum })
3435 Вызывает Out.RangeStarts.SetNumUninitialized({ LhsRangeNum })
3436 Вызывает Out.RangeLengths.SetNumUninitialized({ LhsRangeNum })
3439 Объявляет — int32 OutIndex = 0;
3440 Объявляет — int32 LhsIndex = 0;
3441 Объявляет — int32 RhsIndex = 0;
3444 Объявляет — int32 RangeIndex = 0;
3447 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
3450   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
3452     Операция — LhsIndex++
3455   Иначе
3455     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
3457       Операция — RhsIndex++
3460     Иначе
3462       Вызывает check(Lhs.GetEntryRangeNum(LhsIndex) > 0)
3463       Вызывает check(Rhs.GetEntryFrameNum(RhsIndex) > 0)
3466       Объявляет — const int32 RangeNum = FrameRangeSet::Private::RangesFramesIntersects( Out.RangeStarts.Slice(RangeIndex, Out.RangeStarts.Num() - RangeIndex), Out.RangeLengths.Slice(RangeIndex, Out.RangeLengths.Num() - RangeIndex), Lhs.GetEntryRangeStarts(LhsIndex), Lhs.GetEntryRangeLengths(LhsIndex), Rhs.GetEntryFrames(RhsIndex));
3473       Вызывает check(RangeNum <= Lhs.GetEntryRangeNum(LhsIndex))
3475       Если (RangeNum > 0)
3477         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
3478         Записывает в Out.EntryRangeOffsets[OutIndex] значение RangeIndex
3479         Записывает в Out.EntryRangeNums[OutIndex] значение RangeNum
3480         Обновляет RangeIndex операцией += с RangeNum
3481         Операция — OutIndex++
3484       Операция — LhsIndex++
3484       Операция — RhsIndex++
3489 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
3490 Вызывает Out.EntryRangeOffsets.SetNumUninitialized({ OutIndex })
3491 Вызывает Out.EntryRangeNums.SetNumUninitialized({ OutIndex })
3492 Вызывает Out.RangeStarts.SetNumUninitialized({ RangeIndex })
3493 Вызывает Out.RangeLengths.SetNumUninitialized({ RangeIndex })
3494 Вызывает Out.RangeOffsets.SetNumUninitialized({ RangeIndex })
3495 Вызывает Private::ComputeRangeOffsets(Out.RangeOffsets, Out.RangeLengths)
3496 Вызывает Out.Check()
```

<a id="sym-254491"></a>

## UE::Learning::FrameRangeSet::TrimStart

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3499 · function

```
void UE::Learning::FrameRangeSet::TrimStart(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 TrimFrameNum)
```

Передаёт управление Trim с аргументами Out, FrameRangeSet, TrimFrameNum, 0. Сам вызов записан как отдельная инструкция.

AST · строки 3499–3502

```
3501 Вызывает Trim(Out, FrameRangeSet, TrimFrameNum, 0)
```

<a id="sym-254492"></a>

## UE::Learning::FrameRangeSet::TrimEnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3504 · function

```
void UE::Learning::FrameRangeSet::TrimEnd(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 TrimFrameNum)
```

Передаёт управление Trim с аргументами Out, FrameRangeSet, 0, TrimFrameNum. Сам вызов записан как отдельная инструкция.

AST · строки 3504–3507

```
3506 Вызывает Trim(Out, FrameRangeSet, 0, TrimFrameNum)
```

<a id="sym-254493"></a>

## UE::Learning::FrameRangeSet::Trim

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3509 · function

```
void UE::Learning::FrameRangeSet::Trim(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 TrimStartFrameNum,const int32 TrimEndFrameNum)
```

AST · строки 3509–3545

```
3511 Вызывает check(TrimStartFrameNum >= 0)
3512 Вызывает check(TrimEndFrameNum >= 0)
3513 Вызывает FrameRangeSet.Check()
3515 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3517 Вызывает Out.Empty()
3519 Объявляет — TArray<int32, TInlineAllocator<64>> RangeStartsAdded;
3520 Объявляет — TArray<int32, TInlineAllocator<64>> RangeLengthsAdded;
3522 Объявляет — int32 RangeOffset = 0;
3523 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3525   Объявляет — const int32 Sequence = FrameRangeSet.GetEntrySequence(EntryIdx);
3526   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3528   Вызывает RangeStartsAdded.Reset()
3529   Вызывает RangeLengthsAdded.Reset()
3530   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3532     Объявляет — const int32 RangeStart = FrameRangeSet.GetEntryRangeStart(EntryIdx, RangeIdx) + TrimStartFrameNum;
3533     Объявляет — const int32 RangeLength = FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx) - TrimStartFrameNum - TrimEndFrameNum;
3534     Если (RangeLength > 0)
3536       Вызывает RangeStartsAdded.Add(RangeStart)
3537       Вызывает RangeLengthsAdded.Add(RangeLength)
3541   Вызывает Out.AddEntry(Sequence, RangeStartsAdded, RangeLengthsAdded)
3544 Вызывает Out.Check()
```

<a id="sym-254494"></a>

## UE::Learning::FrameRangeSet::PadStart

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3547 · function

```
void UE::Learning::FrameRangeSet::PadStart(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 PadFrameNum)
```

Передаёт управление Pad с аргументами Out, FrameRangeSet, PadFrameNum, 0. Сам вызов записан как отдельная инструкция.

AST · строки 3547–3550

```
3549 Вызывает Pad(Out, FrameRangeSet, PadFrameNum, 0)
```

<a id="sym-254495"></a>

## UE::Learning::FrameRangeSet::PadEnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3552 · function

```
void UE::Learning::FrameRangeSet::PadEnd(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 PadFrameNum)
```

Передаёт управление Pad с аргументами Out, FrameRangeSet, 0, PadFrameNum. Сам вызов записан как отдельная инструкция.

AST · строки 3552–3555

```
3554 Вызывает Pad(Out, FrameRangeSet, 0, PadFrameNum)
```

<a id="sym-254496"></a>

## UE::Learning::FrameRangeSet::Pad

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3557 · function

```
void UE::Learning::FrameRangeSet::Pad(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 PadStartFrameNum,int32 PadEndFrameNum)
```

AST · строки 3557–3625

```
3559 Вызывает check(PadStartFrameNum >= 0)
3560 Вызывает check(PadEndFrameNum >= 0)
3561 Вызывает FrameRangeSet.Check()
3563 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3565 Вызывает Out.Empty()
3567 Объявляет — TArray<int32, TInlineAllocator<64>> RangeStartsAdded;
3568 Объявляет — TArray<int32, TInlineAllocator<64>> RangeLengthsAdded;
3570 Объявляет — int32 RangeOffset = 0;
3571 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3573   Объявляет — const int32 Sequence = FrameRangeSet.GetEntrySequence(EntryIdx);
3574   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3576   Вызывает RangeStartsAdded.Reset()
3577   Вызывает RangeLengthsAdded.Reset()
3579   Объявляет — bool bRangeActive = false;
3580   Объявляет — int32 RangeActiveStart = INDEX_NONE;
3581   Объявляет — int32 RangeActiveLength = INDEX_NONE;
3583   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3585     Если (!bRangeActive)
3587       Записывает в bRangeActive значение true
3588       Записывает в RangeActiveStart значение FrameRangeSet.GetEntryRangeStart(EntryIdx, RangeIdx) - PadStartFrameNum
3589       Записывает в RangeActiveLength значение FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx) + PadStartFrameNum + PadEndFrameNum
3592     Если (RangeIdx < RangeNum - 1)
3594       Объявляет — const int32 NextRangeStart = FrameRangeSet.GetEntryRangeStart(EntryIdx, RangeIdx + 1) - PadStartFrameNum;
3595       Объявляет — const int32 NextRangeLength = FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx + 1) + PadStartFrameNum + PadEndFrameNum;
3597       Если (NextRangeStart < RangeActiveStart + RangeActiveLength)
3599         Записывает в RangeActiveLength значение NextRangeStart + NextRangeLength - RangeActiveStart
3600         Переходит к следующей итерации — continue;
3602       Иначе
3604         Вызывает RangeStartsAdded.Add(RangeActiveStart)
3605         Вызывает RangeLengthsAdded.Add(RangeActiveLength)
3606         Записывает в bRangeActive значение false
3607         Записывает в RangeActiveStart значение INDEX_NONE
3608         Записывает в RangeActiveLength значение INDEX_NONE
3611     Иначе
3613       Вызывает RangeStartsAdded.Add(RangeActiveStart)
3614       Вызывает RangeLengthsAdded.Add(RangeActiveLength)
3615       Записывает в bRangeActive значение false
3616       Записывает в RangeActiveStart значение INDEX_NONE
3617       Записывает в RangeActiveLength значение INDEX_NONE
3621   Вызывает Out.AddEntry(Sequence, RangeStartsAdded, RangeLengthsAdded)
3624 Вызывает Out.Check()
```

<a id="sym-254497"></a>

## UE::Learning::FrameRangeSet::GatherRanges

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3627 · function

```
void UE::Learning::FrameRangeSet::GatherRanges(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const FIndexSet Indices)
```

AST · строки 3627–3662

```
3629 Вызывает FrameRangeSet.Check()
3631 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3633 Вызывает Out.Empty()
3635 Объявляет — TArray<int32, TInlineAllocator<64>> RangeStartsAdded;
3636 Объявляет — TArray<int32, TInlineAllocator<64>> RangeLengthsAdded;
3638 Объявляет — int32 RangeOffset = 0;
3639 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3641   Объявляет — const int32 Sequence = FrameRangeSet.GetEntrySequence(EntryIdx);
3642   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3644   Вызывает RangeStartsAdded.Reset()
3645   Вызывает RangeLengthsAdded.Reset()
3647   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3649     Если (Indices.Contains(RangeOffset))
3651       Вызывает RangeStartsAdded.Add(FrameRangeSet.GetEntryRangeStart(EntryIdx, RangeIdx))
3652       Вызывает RangeLengthsAdded.Add(FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx))
3655     Операция — RangeOffset++
3658   Вызывает Out.AddEntry(Sequence, RangeStartsAdded, RangeLengthsAdded)
3661 Вызывает Out.Check()
```

<a id="sym-254498"></a>

## UE::Learning::FrameRangeSet::MakeFromFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3664 · function

```
void UE::Learning::FrameRangeSet::MakeFromFrameSet(FFrameRangeSet & OutFrameRangeSet,const FFrameSet & FrameSet)
```

AST · строки 3664–3674

```
3666 Записывает в OutFrameRangeSet.EntrySequences значение FrameSet.EntrySequences
3667 Записывает в OutFrameRangeSet.EntryRangeNums значение FrameSet.EntryFrameNums
3668 Записывает в OutFrameRangeSet.EntryRangeOffsets значение FrameSet.EntryFrameOffsets
3669 Записывает в OutFrameRangeSet.RangeStarts значение FrameSet.Frames
3670 Вызывает OutFrameRangeSet.RangeLengths.SetNumUninitialized({ FrameSet.GetTotalFrameNum() })
3671 Вызывает OutFrameRangeSet.RangeOffsets.SetNumUninitialized({ FrameSet.GetTotalFrameNum() })
3672 Вызывает Array::Set(OutFrameRangeSet.RangeLengths, 1)
3673 Вызывает Private::ComputeRangeOffsets(OutFrameRangeSet.RangeOffsets, OutFrameRangeSet.RangeLengths)
```

<a id="sym-254499"></a>

## UE::Learning::FrameRangeSet::MakeFrameSetFromRangeStarts

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3676 · function

```
void UE::Learning::FrameRangeSet::MakeFrameSetFromRangeStarts(FFrameSet & OutFrameSet,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 3676–3682

```
3678 Записывает в OutFrameSet.EntrySequences значение FrameRangeSet.EntrySequences
3679 Записывает в OutFrameSet.EntryFrameOffsets значение FrameRangeSet.EntryRangeOffsets
3680 Записывает в OutFrameSet.EntryFrameNums значение FrameRangeSet.EntryRangeNums
3681 Записывает в OutFrameSet.Frames значение FrameRangeSet.RangeStarts
```

<a id="sym-254500"></a>

## UE::Learning::FrameRangeSet::MakeFrameSetFromRangeEnds

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3684 · function

```
void UE::Learning::FrameRangeSet::MakeFrameSetFromRangeEnds(FFrameSet & OutFrameSet,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 3684–3696

```
3686 Записывает в OutFrameSet.EntrySequences значение FrameRangeSet.EntrySequences
3687 Записывает в OutFrameSet.EntryFrameOffsets значение FrameRangeSet.EntryRangeOffsets
3688 Записывает в OutFrameSet.EntryFrameNums значение FrameRangeSet.EntryRangeNums
3690 Объявляет — const int32 RangeNum = FrameRangeSet.RangeStarts.Num();
3691 Вызывает OutFrameSet.Frames.SetNumUninitialized({ RangeNum })
3692 Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3694   Записывает в OutFrameSet.Frames[RangeIdx] значение FrameRangeSet.RangeStarts[RangeIdx] + FrameRangeSet.RangeLengths[RangeIdx] - 1
```

<a id="sym-254501"></a>

## UE::Learning::FrameRangeSet::MakeFrameSetFromRangeInterval

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3698 · function

```
void UE::Learning::FrameRangeSet::MakeFrameSetFromRangeInterval(FFrameSet & OutFrameSet,const FFrameRangeSet & FrameRangeSet,const int32 IntervalFrames)
```

AST · строки 3698–3746

```
3700 Вызывает check(IntervalFrames > 0)
3702 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3704 Записывает в OutFrameSet.EntrySequences значение FrameRangeSet.EntrySequences
3705 Вызывает OutFrameSet.EntryFrameOffsets.SetNumUninitialized({ EntryNum })
3706 Вызывает OutFrameSet.EntryFrameNums.SetNumUninitialized({ EntryNum })
3707 Вызывает Array::Zero(OutFrameSet.EntryFrameOffsets)
3708 Вызывает Array::Zero(OutFrameSet.EntryFrameNums)
3710 Объявляет — int32 TotalFrameNum = 0;
3711 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3713   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3715   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3717     Вызывает check(FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx) > 0)
3718     Обновляет TotalFrameNum операцией += с (FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx) - 1) / IntervalFrames + 1
3722 Вызывает OutFrameSet.Frames.SetNumUninitialized({ TotalFrameNum })
3724 Объявляет — int32 FrameOffset = 0;
3725 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3727   Записывает в OutFrameSet.EntryFrameOffsets[EntryIdx] значение FrameOffset
3729   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3731   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3733     Объявляет — const int32 RangeLength = FrameRangeSet.GetEntryRangeLength(EntryIdx, RangeIdx);
3734     Объявляет — const int32 RangeStart = FrameRangeSet.GetEntryRangeStart(EntryIdx, RangeIdx);
3736     Цикл — for (int32 FrameIdx = RangeStart; FrameIdx < RangeStart + RangeLength; FrameIdx += IntervalFrames)
3738       Операция — OutFrameSet.EntryFrameNums[EntryIdx]++
3739       Записывает в OutFrameSet.Frames[FrameOffset] значение FrameIdx
3740       Операция — FrameOffset++
3745 Вызывает check(FrameOffset == TotalFrameNum)
```

<a id="sym-254502"></a>

## UE::Learning::FrameRangeSet::RangesBeforeFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3748 · function

```
void UE::Learning::FrameRangeSet::RangesBeforeFrameSet(FFrameRangeSet & OutFrameRangeSet,const FFrameRangeSet & FrameRangeSet,const FFrameSet & FrameSet)
```

AST · строки 3748–3792

```
3750 Вызывает OutFrameRangeSet.Empty()
3752 Объявляет — const int32 RangeSetEntryNum = FrameRangeSet.GetEntryNum();
3753 Объявляет — const int32 FrameSetEntryNum = FrameSet.GetEntryNum();
3755 Объявляет — TArray<int32, TInlineAllocator<64>> RangeStartsAdded;
3756 Объявляет — TArray<int32, TInlineAllocator<64>> RangeLengthsAdded;
3758 Объявляет — int32 RangeOffset = 0;
3759 Цикл — for (int32 RangeSetEntryIdx = 0; RangeSetEntryIdx < RangeSetEntryNum; RangeSetEntryIdx++)
3761   Объявляет — const int32 Sequence = FrameRangeSet.GetEntrySequence(RangeSetEntryIdx);
3762   Объявляет — const int32 FrameSetEntryIdx = FrameSet.FindSequenceEntry(Sequence);
3764   Если (FrameSetEntryIdx != INDEX_NONE)
3766     Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(RangeSetEntryIdx);
3767     Объявляет — const int32 FrameNum = FrameSet.GetEntryFrameNum(FrameSetEntryIdx);
3769     Вызывает RangeStartsAdded.Reset()
3770     Вызывает RangeLengthsAdded.Reset()
3771     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3773       Объявляет — const int32 RangeStart = FrameRangeSet.GetEntryRangeStart(RangeSetEntryIdx, RangeIdx);
3774       Объявляет — const int32 RangeLength = FrameRangeSet.GetEntryRangeLength(RangeSetEntryIdx, RangeIdx);
3776       Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3778         Объявляет — const int32 Frame = FrameSet.GetEntryFrame(FrameSetEntryIdx, FrameIdx);
3779         Если (Frame > RangeStart && Frame < RangeStart + RangeLength)
3781           Вызывает RangeStartsAdded.Add(RangeStart)
3782           Вызывает RangeLengthsAdded.Add(Frame - RangeStart)
3787     Вызывает OutFrameRangeSet.AddEntry(Sequence, RangeStartsAdded, RangeLengthsAdded)
3791 Вызывает OutFrameRangeSet.Check()
```

<a id="sym-254503"></a>

## UE::Learning::FrameRangeSet::RangesAfterFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3794 · function

```
void UE::Learning::FrameRangeSet::RangesAfterFrameSet(FFrameRangeSet & OutFrameRangeSet,const FFrameRangeSet & FrameRangeSet,const FFrameSet & FrameSet)
```

AST · строки 3794–3838

```
3796 Вызывает OutFrameRangeSet.Empty()
3798 Объявляет — const int32 RangeSetEntryNum = FrameRangeSet.GetEntryNum();
3799 Объявляет — const int32 FrameSetEntryNum = FrameSet.GetEntryNum();
3801 Объявляет — TArray<int32, TInlineAllocator<64>> RangeStartsAdded;
3802 Объявляет — TArray<int32, TInlineAllocator<64>> RangeLengthsAdded;
3804 Объявляет — int32 RangeOffset = 0;
3805 Цикл — for (int32 RangeSetEntryIdx = 0; RangeSetEntryIdx < RangeSetEntryNum; RangeSetEntryIdx++)
3807   Объявляет — const int32 Sequence = FrameRangeSet.GetEntrySequence(RangeSetEntryIdx);
3808   Объявляет — const int32 FrameSetEntryIdx = FrameSet.FindSequenceEntry(Sequence);
3810   Если (FrameSetEntryIdx != INDEX_NONE)
3812     Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(RangeSetEntryIdx);
3813     Объявляет — const int32 FrameNum = FrameSet.GetEntryFrameNum(FrameSetEntryIdx);
3815     Вызывает RangeStartsAdded.Reset()
3816     Вызывает RangeLengthsAdded.Reset()
3817     Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3819       Объявляет — const int32 RangeStart = FrameRangeSet.GetEntryRangeStart(RangeSetEntryIdx, RangeIdx);
3820       Объявляет — const int32 RangeLength = FrameRangeSet.GetEntryRangeLength(RangeSetEntryIdx, RangeIdx);
3822       Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3824         Объявляет — const int32 Frame = FrameSet.GetEntryFrame(FrameSetEntryIdx, FrameIdx);
3825         Если (Frame >= RangeStart && Frame < RangeStart + RangeLength)
3827           Вызывает RangeStartsAdded.Add(Frame)
3828           Вызывает RangeLengthsAdded.Add(RangeLength - (Frame - RangeStart))
3833     Вызывает OutFrameRangeSet.AddEntry(Sequence, RangeStartsAdded, RangeLengthsAdded)
3837 Вызывает OutFrameRangeSet.Check()
```

<a id="sym-254504"></a>

## UE::Learning::FrameRangeSet::AllRangeEntries

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3840 · function

```
void UE::Learning::FrameRangeSet::AllRangeEntries(TLearningArrayView<1,int32> OutRangeEntries,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 3840–3858

```
3844 Вызывает check(OutRangeEntries.Num() == FrameRangeSet.GetTotalRangeNum())
3846 Объявляет — const int32 TotalRangeNum = FrameRangeSet.GetTotalRangeNum();
3847 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3849 Объявляет — int32 RangeOffset = 0;
3850 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3852   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3853   Вызывает Array::Set(OutRangeEntries.Slice(RangeOffset, RangeNum), EntryIdx)
3854   Обновляет RangeOffset операцией += с RangeNum
3857 Вызывает check(RangeOffset == TotalRangeNum)
```

<a id="sym-254505"></a>

## UE::Learning::FrameRangeSet::AllRangeIndices

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3860 · function

```
void UE::Learning::FrameRangeSet::AllRangeIndices(TLearningArrayView<1,int32> OutRangeIndices,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 3860–3881

```
3864 Вызывает check(OutRangeIndices.Num() == FrameRangeSet.GetTotalRangeNum())
3866 Объявляет — const int32 TotalRangeNum = FrameRangeSet.GetTotalRangeNum();
3867 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3869 Объявляет — int32 RangeOffset = 0;
3870 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3872   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3873   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3875     Записывает в OutRangeIndices[RangeOffset + RangeIdx] значение RangeIdx
3877   Обновляет RangeOffset операцией += с RangeNum
3880 Вызывает check(RangeOffset == TotalRangeNum)
```

<a id="sym-254506"></a>

## UE::Learning::FrameRangeSet::AllRangeSequences

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3883 · function

```
void UE::Learning::FrameRangeSet::AllRangeSequences(TLearningArrayView<1,int32> OutRangeSequences,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 3883–3901

```
3887 Вызывает check(OutRangeSequences.Num() == FrameRangeSet.GetTotalRangeNum())
3889 Объявляет — const int32 TotalRangeNum = FrameRangeSet.GetTotalRangeNum();
3890 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3892 Объявляет — int32 RangeOffset = 0;
3893 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3895   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3896   Вызывает Array::Set(OutRangeSequences.Slice(RangeOffset, RangeNum), FrameRangeSet.GetEntrySequence(EntryIdx))
3897   Обновляет RangeOffset операцией += с RangeNum
3900 Вызывает check(RangeOffset == TotalRangeNum)
```

<a id="sym-254507"></a>

## UE::Learning::FrameRangeSet::AllRangeStartTimes

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3903 · function

```
void UE::Learning::FrameRangeSet::AllRangeStartTimes(TLearningArrayView<1,float> OutRangeStartTimes,const FFrameRangeSet & FrameRangeSet,const float FrameDeltaTime)
```

AST · строки 3903–3915

```
3908 Вызывает check(OutRangeStartTimes.Num() == FrameRangeSet.GetTotalRangeNum())
3910 Объявляет — const int32 TotalRangeNum = FrameRangeSet.GetTotalRangeNum();
3911 Цикл — for (int32 RangeIdx = 0; RangeIdx < TotalRangeNum; RangeIdx++)
3913   Записывает в OutRangeStartTimes[RangeIdx] значение FrameRangeSet.RangeStarts[RangeIdx] * FrameDeltaTime
```

<a id="sym-254508"></a>

## UE::Learning::FrameRangeSet::AllRangeEndTimes

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3917 · function

```
void UE::Learning::FrameRangeSet::AllRangeEndTimes(TLearningArrayView<1,float> OutRangeEndTimes,const FFrameRangeSet & FrameRangeSet,const float FrameDeltaTime)
```

AST · строки 3917–3929

```
3922 Вызывает check(OutRangeEndTimes.Num() == FrameRangeSet.GetTotalRangeNum())
3924 Объявляет — const int32 TotalRangeNum = FrameRangeSet.GetTotalRangeNum();
3925 Цикл — for (int32 RangeIdx = 0; RangeIdx < TotalRangeNum; RangeIdx++)
3927   Записывает в OutRangeEndTimes[RangeIdx] значение (FrameRangeSet.RangeStarts[RangeIdx] + FrameRangeSet.RangeLengths[RangeIdx] - 1) * FrameDeltaTime
```

<a id="sym-254509"></a>

## UE::Learning::FrameRangeSet::AllRangeDurations

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3931 · function

```
void UE::Learning::FrameRangeSet::AllRangeDurations(TLearningArrayView<1,float> OutRangeDurations,const FFrameRangeSet & FrameRangeSet,const float FrameDeltaTime)
```

AST · строки 3931–3943

```
3936 Вызывает check(OutRangeDurations.Num() == FrameRangeSet.GetTotalRangeNum())
3938 Объявляет — const int32 TotalRangeNum = FrameRangeSet.GetTotalRangeNum();
3939 Цикл — for (int32 RangeIdx = 0; RangeIdx < TotalRangeNum; RangeIdx++)
3941   Записывает в OutRangeDurations[RangeIdx] значение (FrameRangeSet.RangeLengths[RangeIdx] - 1) * FrameDeltaTime
```

<a id="sym-254510"></a>

## UE::Learning::FrameRangeSet::ForEachRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3945 · function

```
void UE::Learning::FrameRangeSet::ForEachRange(const FFrameRangeSet & FrameRangeSet,const TFunctionRef<void (const int32 TotalRangeIdx,const int32 EntryIdx,const int32 RangeIdx)> Body)
```

AST · строки 3945–3969

```
3952 Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
3954 Объявляет — int32 TotalRangeIdx = 0;
3955 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
3957   Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
3959   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
3961     Вызывает Body( TotalRangeIdx, EntryIdx, RangeIdx)
3966     Операция — TotalRangeIdx++
```

<a id="sym-254511"></a>

## UE::Learning::FrameRangeSet::ParallelForEachRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3971 · function

```
void UE::Learning::FrameRangeSet::ParallelForEachRange(const FFrameRangeSet & FrameRangeSet,const TFunctionRef<void (const int32 TotalRangeIdx,const int32 EntryIdx,const int32 RangeIdx)> Body)
```

AST · строки 3971–3995

```
3978 Объявляет — const int32 TotalRangeNum = FrameRangeSet.GetTotalRangeNum();
3980 Объявляет — TLearningArray<1, int32> RangeEntries;
3981 Объявляет — TLearningArray<1, int32> RangeIndices;
3983 Вызывает RangeEntries.SetNumUninitialized({ TotalRangeNum })
3984 Вызывает RangeIndices.SetNumUninitialized({ TotalRangeNum })
3986 Вызывает AllRangeEntries(RangeEntries, FrameRangeSet)
3987 Вызывает AllRangeIndices(RangeIndices, FrameRangeSet)
3989 Вызывает ParallelFor(TotalRangeNum, [&Body, &RangeEntries, &RangeIndices](const int32 TotalRangeIdx) { Body( TotalRangeIdx, RangeEntries[TotalRangeIdx], RangeIndices[TotalRangeIdx]); })
```

<a id="sym-254512"></a>

## UE::Learning::FrameRangeSet::ParallelForEachRange::__anon55d879890102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameRangeSet.cpp, строка 3989 · function

```
UE::Learning::FrameRangeSet::ParallelForEachRange::__anon55d879890102(const int32 TotalRangeIdx)
```

Лямбда AST · строки 3989–3994

```
3989 Захват лямбды — [&Body, &RangeEntries, &RangeIndices]
3990 Вызывает Body( TotalRangeIdx, RangeEntries[TotalRangeIdx], RangeIndices[TotalRangeIdx])
```

<a id="sym-254513"></a>

## UE::Learning::FrameSet::Private::ContainsSorted

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 15 · function

```
bool UE::Learning::FrameSet::Private::ContainsSorted(const TLearningArrayView<1,const int32> Elements,const int32 Element)
```

AST · строки 15–54

```
17 Объявляет — const int32 Num = Elements.Num();
19 Ветка препроцессора — #if UE_LEARNING_ISPC
20   Возвращает ispc::LearningContainsSorted(Elements.GetData(), Element, Num)
21   Ветка препроцессора — #else
22     Если (Num <= 512)
24       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
26         Если (Elements[Idx] == Element)
26           Возвращает true
28       Возвращает false
31     Объявляет — int32 Low = 0;
32     Объявляет — int32 High = Num - 1;
34     Цикл с условием — while (Low <= High)
36       Объявляет — const int32 Mid = Low + (High - Low) / 2;
38       Если (Elements[Mid] == Element)
40         Возвращает true
42       Иначе
42         Если (Elements[Mid] < Element)
44           Записывает в Low значение Mid + 1
46         Иначе
48           Записывает в High значение Mid - 1
52     Возвращает false
```

<a id="sym-254514"></a>

## UE::Learning::FrameSet::Private::FindSorted

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 56 · function

```
int32 UE::Learning::FrameSet::Private::FindSorted(const TLearningArrayView<1,const int32> Elements,const int32 Element)
```

AST · строки 56–95

```
58 Объявляет — const int32 Num = Elements.Num();
60 Ветка препроцессора — #if UE_LEARNING_ISPC
61   Возвращает ispc::LearningFindSorted(Elements.GetData(), Element, Num)
62   Ветка препроцессора — #else
63     Если (Num <= 512)
65       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
67         Если (Elements[Idx] == Element)
67           Возвращает Idx
69       Возвращает INDEX_NONE
72     Объявляет — int32 Low = 0;
73     Объявляет — int32 High = Num - 1;
75     Цикл с условием — while (Low <= High)
77       Объявляет — const int32 Mid = Low + (High - Low) / 2;
79       Если (Elements[Mid] == Element)
81         Возвращает Mid
83       Иначе
83         Если (Elements[Mid] < Element)
85           Записывает в Low значение Mid + 1
87         Иначе
89           Записывает в High значение Mid - 1
93     Возвращает INDEX_NONE
```

<a id="sym-254515"></a>

## UE::Learning::FrameSet::Private::FramesCheck

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 97 · function

```
void UE::Learning::FrameSet::Private::FramesCheck(const TLearningArrayView<1,const int32> Frames)
```

AST · строки 97–106

```
99 Объявляет — const int32 FrameNum = Frames.Num();
100 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum - 1; FrameIdx++)
102   Вызывает check(Frames[FrameIdx + 0] >= 0)
103   Вызывает check(Frames[FrameIdx + 1] >= 0)
104   Вызывает check(Frames[FrameIdx + 0] < Frames[FrameIdx + 1])
```

<a id="sym-254516"></a>

## UE::Learning::FrameSet::Private::FramesUnion

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 108 · function

```
int32 UE::Learning::FrameSet::Private::FramesUnion(TLearningArrayView<1,int32> OutFrames,const TLearningArrayView<1,const int32> LhsFrames,const TLearningArrayView<1,const int32> RhsFrames)
```

AST · строки 108–179

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameSet::Private::FramesUnion)
115 Вызывает FramesCheck(LhsFrames)
116 Вызывает FramesCheck(RhsFrames)
119 Объявляет — const int32 LhsNum = LhsFrames.Num();
120 Объявляет — const int32 RhsNum = RhsFrames.Num();
123 Объявляет — int32 LhsIndex = 0;
124 Объявляет — int32 RhsIndex = 0;
125 Объявляет — int32 OutIndex = 0;
128 Цикл с условием — while (LhsIndex < LhsNum && RhsIndex < RhsNum)
131   Объявляет — const int32 LhsT = LhsFrames[LhsIndex];
132   Объявляет — const int32 RhsT = RhsFrames[RhsIndex];
135   Если (LhsT < RhsT)
137     Записывает в OutFrames[OutIndex] значение LhsT
138     Операция — OutIndex++
139     Операция — LhsIndex++
142   Иначе
142     Если (RhsT < LhsT)
144       Записывает в OutFrames[OutIndex] значение RhsT
145       Операция — OutIndex++
146       Операция — RhsIndex++
149     Иначе
151       Вызывает check(LhsT == RhsT)
152       Записывает в OutFrames[OutIndex] значение LhsT
153       Операция — OutIndex++
154       Операция — LhsIndex++
155       Операция — RhsIndex++
160 Цикл с условием — while (LhsIndex < LhsNum)
162   Записывает в OutFrames[OutIndex] значение LhsFrames[LhsIndex]
163   Операция — OutIndex++
164   Операция — LhsIndex++
168 Цикл с условием — while (RhsIndex < RhsNum)
170   Записывает в OutFrames[OutIndex] значение RhsFrames[RhsIndex]
171   Операция — OutIndex++
172   Операция — RhsIndex++
175 Вызывает FramesCheck(OutFrames.Slice(0, OutIndex))
178 Возвращает OutIndex
```

<a id="sym-254517"></a>

## UE::Learning::FrameSet::Private::FramesIntersection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 181 · function

```
int32 UE::Learning::FrameSet::Private::FramesIntersection(TLearningArrayView<1,int32> OutFrames,const TLearningArrayView<1,const int32> LhsFrames,const TLearningArrayView<1,const int32> RhsFrames)
```

AST · строки 181–232

```
186 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameSet::Private::FramesIntersection)
188 Вызывает FramesCheck(LhsFrames)
189 Вызывает FramesCheck(RhsFrames)
192 Объявляет — const int32 LhsNum = LhsFrames.Num();
193 Объявляет — const int32 RhsNum = RhsFrames.Num();
196 Объявляет — int32 LhsIndex = 0;
197 Объявляет — int32 RhsIndex = 0;
198 Объявляет — int32 OutIndex = 0;
201 Цикл с условием — while (LhsIndex < LhsNum && RhsIndex < RhsNum)
204   Объявляет — const int32 LhsT = LhsFrames[LhsIndex];
205   Объявляет — const int32 RhsT = RhsFrames[RhsIndex];
208   Если (LhsT < RhsT)
210     Операция — LhsIndex++
213   Иначе
213     Если (RhsT < LhsT)
215       Операция — RhsIndex++
218     Иначе
220       Вызывает check(LhsT == RhsT)
221       Записывает в OutFrames[OutIndex] значение LhsT
222       Операция — OutIndex++
223       Операция — LhsIndex++
224       Операция — RhsIndex++
228 Вызывает FramesCheck(OutFrames.Slice(0, OutIndex))
231 Возвращает OutIndex
```

<a id="sym-254518"></a>

## UE::Learning::FrameSet::Private::FramesDifference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 234 · function

```
int32 UE::Learning::FrameSet::Private::FramesDifference(TLearningArrayView<1,int32> OutFrames,const TLearningArrayView<1,const int32> LhsFrames,const TLearningArrayView<1,const int32> RhsFrames)
```

AST · строки 234–293

```
239 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameSet::Private::FramesDifference)
241 Вызывает FramesCheck(LhsFrames)
242 Вызывает FramesCheck(RhsFrames)
245 Объявляет — const int32 LhsNum = LhsFrames.Num();
246 Объявляет — const int32 RhsNum = RhsFrames.Num();
249 Объявляет — int32 LhsIndex = 0;
250 Объявляет — int32 RhsIndex = 0;
251 Объявляет — int32 OutIndex = 0;
254 Цикл с условием — while (LhsIndex < LhsNum && RhsIndex < RhsNum)
257   Объявляет — const int32 LhsT = LhsFrames[LhsIndex];
258   Объявляет — const int32 RhsT = RhsFrames[RhsIndex];
261   Если (LhsT < RhsT)
263     Записывает в OutFrames[OutIndex] значение LhsT
264     Операция — OutIndex++
265     Операция — LhsIndex++
268   Иначе
268     Если (RhsT < LhsT)
270       Операция — RhsIndex++
273     Иначе
275       Вызывает check(LhsT == RhsT)
276       Операция — LhsIndex++
277       Операция — RhsIndex++
282 Цикл с условием — while (LhsIndex < LhsNum)
284   Записывает в OutFrames[OutIndex] значение LhsFrames[LhsIndex]
285   Операция — OutIndex++
286   Операция — LhsIndex++
289 Вызывает FramesCheck(OutFrames.Slice(0, OutIndex))
292 Возвращает OutIndex
```

<a id="sym-254519"></a>

## UE::Learning::FFrameSet::Check

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 297 · function

```
void UE::Learning::FFrameSet::Check() const
```

AST · строки 297–314

```
299 Вызывает check(EntrySequences.Num() == EntryFrameOffsets.Num())
300 Вызывает check(EntrySequences.Num() == EntryFrameNums.Num())
302 Объявляет — const int32 EntryNum = EntrySequences.Num();
304 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum - 1; EntryIdx++)
306   Вызывает check(EntrySequences[EntryIdx + 0] < EntrySequences[EntryIdx + 1])
309 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
311   Вызывает check(EntryFrameNums[EntryIdx] > 0)
312   Вызывает FrameSet::Private::FramesCheck(GetEntryFrames(EntryIdx))
```

<a id="sym-254520"></a>

## UE::Learning::FFrameSet::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 316 · function

```
bool UE::Learning::FFrameSet::IsEmpty() const
```

Возвращает результат EntrySequences.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–316

```
316 Возвращает EntrySequences.IsEmpty()
```

<a id="sym-254521"></a>

## UE::Learning::FFrameSet::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 318 · function

```
void UE::Learning::FFrameSet::Empty()
```

AST · строки 318–324

```
320 Вызывает EntrySequences.Empty()
321 Вызывает EntryFrameOffsets.Empty()
322 Вызывает EntryFrameNums.Empty()
323 Вызывает Frames.Empty()
```

<a id="sym-254522"></a>

## UE::Learning::FFrameSet::GetEntryNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 326 · function

```
int32 UE::Learning::FFrameSet::GetEntryNum() const
```

Возвращает результат EntrySequences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает EntrySequences.Num()
```

<a id="sym-254523"></a>

## UE::Learning::FFrameSet::GetEntrySequences

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 327 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetEntrySequences() const
```

AST · строки 327–327

```
327 Возвращает EntrySequences
```

<a id="sym-254524"></a>

## UE::Learning::FFrameSet::GetEntryFrameNums

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 328 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetEntryFrameNums() const
```

AST · строки 328–328

```
328 Возвращает EntryFrameNums
```

<a id="sym-254525"></a>

## UE::Learning::FFrameSet::GetEntrySequence

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 329 · function

```
int32 UE::Learning::FFrameSet::GetEntrySequence(const int32 EntryIdx) const
```

Возвращает результат индексирования EntrySequences значением EntryIdx. Проверка допустимости индекса внутри оператора [] зависит от типа EntrySequences.

AST · строки 329–329

```
329 Возвращает EntrySequences[EntryIdx]
```

<a id="sym-254526"></a>

## UE::Learning::FFrameSet::GetEntryFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 330 · function

```
int32 UE::Learning::FFrameSet::GetEntryFrameNum(const int32 EntryIdx) const
```

Возвращает результат индексирования EntryFrameNums значением EntryIdx. Проверка допустимости индекса внутри оператора [] зависит от типа EntryFrameNums.

AST · строки 330–330

```
330 Возвращает EntryFrameNums[EntryIdx]
```

<a id="sym-254527"></a>

## UE::Learning::FFrameSet::GetEntryFrames

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 331 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetEntryFrames(const int32 EntryIdx) const
```

Возвращает результат Frames.Slice с аргументами EntryFrameOffsets[EntryIdx], EntryFrameNums[EntryIdx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает Frames.Slice(EntryFrameOffsets[EntryIdx], EntryFrameNums[EntryIdx])
```

<a id="sym-254528"></a>

## UE::Learning::FFrameSet::GetEntryFrame

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 332 · function

```
int32 UE::Learning::FFrameSet::GetEntryFrame(const int32 EntryIdx,const int32 FrameIdx) const
```

AST · строки 332–332

```
332 Возвращает Frames[EntryFrameOffsets[EntryIdx] + FrameIdx]
```

<a id="sym-254529"></a>

## UE::Learning::FFrameSet::GetEntryFrameTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 333 · function

```
float UE::Learning::FFrameSet::GetEntryFrameTime(const int32 EntryIdx,const int32 FrameIdx,const float FrameDeltaTime) const
```

AST · строки 333–333

```
333 Возвращает GetEntryFrame(EntryIdx, FrameIdx) * FrameDeltaTime
```

<a id="sym-254530"></a>

## UE::Learning::FFrameSet::GetEntryOffset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 334 · function

```
int32 UE::Learning::FFrameSet::GetEntryOffset(const int32 EntryIdx) const
```

Возвращает результат индексирования EntryFrameOffsets значением EntryIdx. Проверка допустимости индекса внутри оператора [] зависит от типа EntryFrameOffsets.

AST · строки 334–334

```
334 Возвращает EntryFrameOffsets[EntryIdx]
```

<a id="sym-254531"></a>

## UE::Learning::FFrameSet::GetAllFrames

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 335 · function

```
TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetAllFrames() const
```

AST · строки 335–335

```
335 Возвращает Frames
```

<a id="sym-254532"></a>

## UE::Learning::FFrameSet::GetTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 337 · function

```
int32 UE::Learning::FFrameSet::GetTotalFrameNum() const
```

Возвращает результат Frames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает Frames.Num()
```

<a id="sym-254533"></a>

## UE::Learning::FFrameSet::ContainsSequence

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 339 · function

```
bool UE::Learning::FFrameSet::ContainsSequence(const int32 Sequence) const
```

Возвращает результат FrameSet::Private::ContainsSorted с аргументами EntrySequences, Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает FrameSet::Private::ContainsSorted(EntrySequences, Sequence)
```

<a id="sym-254534"></a>

## UE::Learning::FFrameSet::Contains

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 344 · function

```
bool UE::Learning::FFrameSet::Contains(const int32 Sequence,const int32 Frame) const
```

AST · строки 344–349

```
346 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
348 Возвращает EntryIdx != INDEX_NONE && GetEntryFrames(EntryIdx).Contains(Frame)
```

<a id="sym-254535"></a>

## UE::Learning::FFrameSet::FindSequenceEntry

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 351 · function

```
int32 UE::Learning::FFrameSet::FindSequenceEntry(const int32 Sequence) const
```

Возвращает результат FrameSet::Private::FindSorted с аргументами EntrySequences, Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает FrameSet::Private::FindSorted(EntrySequences, Sequence)
```

<a id="sym-254536"></a>

## UE::Learning::FFrameSet::Find

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 356 · function

```
bool UE::Learning::FFrameSet::Find(int32 & OutEntryIdx,int32 & OutFrameIdx,const int32 Sequence,const int32 Frame) const
```

AST · строки 356–374

```
358 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
360 Если (EntryIdx != INDEX_NONE)
362   Объявляет — const int32 FoundFrameIdx = FrameSet::Private::FindSorted(GetEntryFrames(EntryIdx), Frame);
363   Если (FoundFrameIdx != INDEX_NONE)
365     Записывает в OutEntryIdx значение EntryIdx
366     Записывает в OutFrameIdx значение FoundFrameIdx
367     Возвращает true
371 Записывает в OutEntryIdx значение INDEX_NONE
372 Записывает в OutFrameIdx значение INDEX_NONE
373 Возвращает false
```

<a id="sym-254537"></a>

## UE::Learning::FFrameSet::FindNearest

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 376 · function

```
bool UE::Learning::FFrameSet::FindNearest(int32 & OutEntryIdx,int32 & OutFrameIdx,int32 & OutFrameDifference,const int32 Sequence,const int32 Frame) const
```

AST · строки 376–406

```
378 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
380 Если (EntryIdx != INDEX_NONE)
382   Записывает в OutFrameDifference значение INT32_MAX
383   Записывает в OutEntryIdx значение INDEX_NONE
384   Записывает в OutFrameIdx значение INDEX_NONE
386   Объявляет — const int32 FrameNum = GetEntryFrameNum(EntryIdx);
387   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
389     Объявляет — const int32 FrameDifference = GetEntryFrame(EntryIdx, FrameIdx) - Frame;
391     Если (OutFrameDifference == INT32_MAX || FMath::Abs(FrameDifference) < FMath::Abs(OutFrameDifference))
393       Записывает в OutFrameDifference значение FrameDifference
394       Записывает в OutEntryIdx значение EntryIdx
395       Записывает в OutFrameIdx значение FrameIdx
399   Возвращает OutFrameDifference != INT32_MAX
402 Записывает в OutFrameDifference значение INT32_MAX
403 Записывает в OutEntryIdx значение INDEX_NONE
404 Записывает в OutFrameIdx значение INDEX_NONE
405 Возвращает false
```

<a id="sym-254538"></a>

## UE::Learning::FFrameSet::FindNearestInRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 408 · function

```
bool UE::Learning::FFrameSet::FindNearestInRange(int32 & OutEntryIdx,int32 & OutFrameIdx,int32 & OutFrameDifference,const int32 Sequence,const int32 Frame,const int32 RangeStart,const int32 RangeLength) const
```

AST · строки 408–444

```
410 Вызывает check(Frame >= RangeStart && Frame < RangeStart + RangeLength)
412 Объявляет — const int32 EntryIdx = FindSequenceEntry(Sequence);
414 Если (EntryIdx != INDEX_NONE)
416   Записывает в OutFrameDifference значение INT32_MAX
417   Записывает в OutEntryIdx значение INDEX_NONE
418   Записывает в OutFrameIdx значение INDEX_NONE
420   Объявляет — const int32 FrameNum = GetEntryFrameNum(EntryIdx);
421   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
423     Объявляет — const int32 EntryFrame = GetEntryFrame(EntryIdx, FrameIdx);
424     Если (EntryFrame >= RangeStart && EntryFrame < RangeStart + RangeLength)
426       Объявляет — const int32 FrameDifference = EntryFrame - Frame;
428       Если (OutFrameDifference == INT32_MAX || FMath::Abs(FrameDifference) < FMath::Abs(OutFrameDifference))
430         Записывает в OutFrameDifference значение FrameDifference
431         Записывает в OutEntryIdx значение EntryIdx
432         Записывает в OutFrameIdx значение FrameIdx
437   Возвращает OutFrameDifference != INT32_MAX
440 Записывает в OutFrameDifference значение INT32_MAX
441 Записывает в OutEntryIdx значение INDEX_NONE
442 Записывает в OutFrameIdx значение INDEX_NONE
443 Возвращает false
```

<a id="sym-254539"></a>

## UE::Learning::FFrameSet::FindOffset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 446 · function

```
bool UE::Learning::FFrameSet::FindOffset(int32 & OutEntryIdx,int32 & OutFrameIdx,const int32 Offset) const
```

AST · строки 446–465

```
448 Объявляет — const int32 EntryNum = GetEntryNum();
449 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
451   Объявляет — const int32 FrameNum = GetEntryFrameNum(EntryIdx);
452   Объявляет — const int32 FrameOffset = GetEntryOffset(EntryIdx);
454   Если (Offset >= FrameOffset && Offset < FrameOffset + FrameNum)
456     Записывает в OutEntryIdx значение EntryIdx
457     Записывает в OutFrameIdx значение Offset - FrameOffset
458     Возвращает true
462 Записывает в OutEntryIdx значение INDEX_NONE
463 Записывает в OutFrameIdx значение INDEX_NONE
464 Возвращает false
```

<a id="sym-254540"></a>

## UE::Learning::FFrameSet::FindFramesInRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 467 · function

```
bool UE::Learning::FFrameSet::FindFramesInRange(int32 & OutStartFrameIdx,int32 & OutFrameNum,const int32 EntryIdx,const int32 RangeStart,const int32 RangeLength) const
```

AST · строки 467–489

```
469 Записывает в OutStartFrameIdx значение INDEX_NONE
470 Записывает в OutFrameNum значение 0
472 Объявляет — const int32 FrameNum = GetEntryFrameNum(EntryIdx);
474 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
476   Объявляет — const int32 Frame = GetEntryFrame(EntryIdx, FrameIdx);
478   Если (Frame >= RangeStart && Frame < RangeStart + RangeLength)
480     Если (OutStartFrameIdx == INDEX_NONE)
482       Записывает в OutStartFrameIdx значение FrameIdx
484     Операция — OutFrameNum++
488 Возвращает OutStartFrameIdx != INDEX_NONE
```

<a id="sym-254541"></a>

## UE::Learning::FFrameSet::AddEntry

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 491 · function

```
void UE::Learning::FFrameSet::AddEntry(const int32 InSequence,const TLearningArrayView<1,const int32> InFrames)
```

AST · строки 491–514

```
495 Вызывает check(!EntrySequences.ArrayView().Contains(InSequence))
496 Вызывает FrameSet::Private::FramesCheck(InFrames)
498 Если (InFrames.IsEmpty())
498   Завершает вызов без значения
500 Объявляет — const int32 CurrFrameOffset = Frames.Num();
501 Объявляет — const int32 AddFrameNum = InFrames.Num();
502 Вызывает Frames.SetNumUninitialized({ CurrFrameOffset + AddFrameNum })
503 Вызывает Array::Copy(Frames.Slice(CurrFrameOffset, AddFrameNum), InFrames)
505 Объявляет — const int32 CurrEntryNum = EntrySequences.Num();
506 Вызывает EntrySequences.SetNumUninitialized({ CurrEntryNum + 1 })
507 Вызывает EntryFrameOffsets.SetNumUninitialized({ CurrEntryNum + 1 })
508 Вызывает EntryFrameNums.SetNumUninitialized({ CurrEntryNum + 1 })
509 Записывает в EntrySequences[CurrEntryNum] значение InSequence
510 Записывает в EntryFrameOffsets[CurrEntryNum] значение CurrFrameOffset
511 Записывает в EntryFrameNums[CurrEntryNum] значение AddFrameNum
513 Вызывает Check()
```

<a id="sym-254542"></a>

## UE::Learning::FrameSet::Equal

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 518 · function

```
bool UE::Learning::FrameSet::Equal(const FFrameSet & Lhs,const FFrameSet & Rhs)
```

AST · строки 518–527

```
520 Возвращает Lhs.EntrySequences.Num() == Rhs.EntrySequences.Num() && Lhs.Frames.Num() == Rhs.Frames.Num() && Array::Equal(Lhs.EntrySequences, Rhs.EntrySequences) && Array::Equal(Lhs.EntryFrameOffsets, Rhs.EntryFrameOffsets) && Array::Equal(Lhs.EntryFrameNums, Rhs.EntryFrameNums) && Array::Equal(Lhs.Frames, Rhs.Frames)
```

<a id="sym-254543"></a>

## UE::Learning::FrameSet::Union

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 529 · function

```
void UE::Learning::FrameSet::Union(FFrameSet & Out,const FFrameSet & Lhs,const FFrameSet & Rhs)
```

AST · строки 529–655

```
531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameSet::Union)
533 Если (Equal(Lhs, Rhs))
533   Записывает в Out значение Lhs
533   Завершает вызов без значения
535 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
536 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
537 Объявляет — const int32 LhsFrameNum = Lhs.GetTotalFrameNum();
538 Объявляет — const int32 RhsFrameNum = Rhs.GetTotalFrameNum();
541 Вызывает Out.EntrySequences.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
542 Вызывает Out.EntryFrameOffsets.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
543 Вызывает Out.EntryFrameNums.SetNumUninitialized({ LhsEntryNum + RhsEntryNum })
544 Вызывает Out.Frames.SetNumUninitialized({ LhsFrameNum + RhsFrameNum })
547 Объявляет — int32 OutIndex = 0;
548 Объявляет — int32 LhsIndex = 0;
549 Объявляет — int32 RhsIndex = 0;
552 Объявляет — int32 EventIndex = 0;
555 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
558   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
561     Если (Lhs.GetEntryFrameNum(LhsIndex) > 0)
563       Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
564       Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
565       Записывает в Out.EntryFrameNums[OutIndex] значение Lhs.GetEntryFrameNum(LhsIndex)
566       Вызывает Array::Copy(Out.Frames.Slice(EventIndex, Lhs.GetEntryFrameNum(LhsIndex)), Lhs.GetEntryFrames(LhsIndex))
567       Обновляет EventIndex операцией += с Lhs.GetEntryFrameNum(LhsIndex)
568       Операция — OutIndex++
571     Операция — LhsIndex++
574   Иначе
574     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
577       Если (Rhs.GetEntryFrameNum(RhsIndex) > 0)
579         Записывает в Out.EntrySequences[OutIndex] значение Rhs.GetEntrySequence(RhsIndex)
580         Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
581         Записывает в Out.EntryFrameNums[OutIndex] значение Rhs.GetEntryFrameNum(RhsIndex)
582         Вызывает Array::Copy(Out.Frames.Slice(EventIndex, Rhs.GetEntryFrameNum(RhsIndex)), Rhs.GetEntryFrames(RhsIndex))
583         Обновляет EventIndex операцией += с Rhs.GetEntryFrameNum(RhsIndex)
584         Операция — OutIndex++
587       Операция — RhsIndex++
590     Иначе
592       Вызывает check(Rhs.GetEntrySequence(RhsIndex) == Lhs.GetEntrySequence(LhsIndex))
595       Объявляет — const int32 FrameNum = Private::FramesUnion( Out.Frames.Slice(EventIndex, LhsFrameNum + RhsFrameNum - EventIndex), Lhs.GetEntryFrames(LhsIndex), Rhs.GetEntryFrames(RhsIndex));
600       Вызывает check(FrameNum <= Lhs.GetEntryFrameNum(LhsIndex) + Rhs.GetEntryFrameNum(RhsIndex))
602       Если (FrameNum > 0)
604         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
605         Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
606         Записывает в Out.EntryFrameNums[OutIndex] значение FrameNum
607         Обновляет EventIndex операцией += с FrameNum
608         Операция — OutIndex++
611       Операция — LhsIndex++
611       Операция — RhsIndex++
616 Цикл с условием — while (LhsIndex < LhsEntryNum)
619   Если (Lhs.GetEntryFrameNum(LhsIndex) > 0)
621     Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
622     Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
623     Записывает в Out.EntryFrameNums[OutIndex] значение Lhs.GetEntryFrameNum(LhsIndex)
624     Вызывает Array::Copy(Out.Frames.Slice(EventIndex, Lhs.GetEntryFrameNum(LhsIndex)), Lhs.GetEntryFrames(LhsIndex))
625     Обновляет EventIndex операцией += с Lhs.GetEntryFrameNum(LhsIndex)
626     Операция — OutIndex++
629   Операция — LhsIndex++
633 Цикл с условием — while (RhsIndex < RhsEntryNum)
636   Если (Rhs.GetEntryFrameNum(RhsIndex) > 0)
638     Записывает в Out.EntrySequences[OutIndex] значение Rhs.GetEntrySequence(RhsIndex)
639     Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
640     Записывает в Out.EntryFrameNums[OutIndex] значение Rhs.GetEntryFrameNum(RhsIndex)
641     Вызывает Array::Copy(Out.Frames.Slice(EventIndex, Rhs.GetEntryFrameNum(RhsIndex)), Rhs.GetEntryFrames(RhsIndex))
642     Обновляет EventIndex операцией += с Rhs.GetEntryFrameNum(RhsIndex)
643     Операция — OutIndex++
646   Операция — RhsIndex++
650 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
651 Вызывает Out.EntryFrameOffsets.SetNumUninitialized({ OutIndex })
652 Вызывает Out.EntryFrameNums.SetNumUninitialized({ OutIndex })
653 Вызывает Out.Frames.SetNumUninitialized({ EventIndex })
654 Вызывает Out.Check()
```

<a id="sym-254544"></a>

## UE::Learning::FrameSet::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 657 · function

```
void UE::Learning::FrameSet::Intersection(FFrameSet & Out,const FFrameSet & Lhs,const FFrameSet & Rhs)
```

AST · строки 657–727

```
659 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameSet::Intersection)
661 Если (Equal(Lhs, Rhs))
661   Записывает в Out значение Lhs
661   Завершает вызов без значения
663 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
664 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
665 Объявляет — const int32 LhsFrameNum = Lhs.GetTotalFrameNum();
666 Объявляет — const int32 RhsFrameNum = Rhs.GetTotalFrameNum();
669 Вызывает Out.EntrySequences.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
670 Вызывает Out.EntryFrameOffsets.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
671 Вызывает Out.EntryFrameNums.SetNumUninitialized({ FMath::Max(LhsEntryNum, RhsEntryNum) })
672 Вызывает Out.Frames.SetNumUninitialized({ LhsFrameNum + RhsFrameNum })
675 Объявляет — int32 OutIndex = 0;
676 Объявляет — int32 LhsIndex = 0;
677 Объявляет — int32 RhsIndex = 0;
680 Объявляет — int32 EventIndex = 0;
683 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
686   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
688     Операция — LhsIndex++
691   Иначе
691     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
693       Операция — RhsIndex++
696     Иначе
698       Вызывает check(Rhs.GetEntrySequence(RhsIndex) == Lhs.GetEntrySequence(LhsIndex))
701       Объявляет — const int32 FrameNum = Private::FramesIntersection( Out.Frames.Slice(EventIndex, LhsFrameNum + RhsFrameNum - EventIndex), Lhs.GetEntryFrames(LhsIndex), Rhs.GetEntryFrames(RhsIndex));
706       Вызывает check(FrameNum <= Lhs.GetEntryFrameNum(LhsIndex) + Rhs.GetEntryFrameNum(RhsIndex))
708       Если (FrameNum > 0)
710         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
711         Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
712         Записывает в Out.EntryFrameNums[OutIndex] значение FrameNum
713         Обновляет EventIndex операцией += с FrameNum
714         Операция — OutIndex++
717       Операция — LhsIndex++
717       Операция — RhsIndex++
722 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
723 Вызывает Out.EntryFrameOffsets.SetNumUninitialized({ OutIndex })
724 Вызывает Out.EntryFrameNums.SetNumUninitialized({ OutIndex })
725 Вызывает Out.Frames.SetNumUninitialized({ EventIndex })
726 Вызывает Out.Check()
```

<a id="sym-254545"></a>

## UE::Learning::FrameSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 729 · function

```
void UE::Learning::FrameSet::Difference(FFrameSet & Out,const FFrameSet & Lhs,const FFrameSet & Rhs)
```

AST · строки 729–827

```
731 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FrameSet::Difference)
733 Если (Equal(Lhs, Rhs))
733   Записывает в Out значение FFrameSet()
733   Завершает вызов без значения
735 Объявляет — const int32 LhsEntryNum = Lhs.GetEntryNum();
736 Объявляет — const int32 RhsEntryNum = Rhs.GetEntryNum();
737 Объявляет — const int32 LhsFrameNum = Lhs.GetTotalFrameNum();
738 Объявляет — const int32 RhsFrameNum = Rhs.GetTotalFrameNum();
741 Вызывает Out.EntrySequences.SetNumUninitialized({ LhsEntryNum })
742 Вызывает Out.EntryFrameOffsets.SetNumUninitialized({ LhsEntryNum })
743 Вызывает Out.EntryFrameNums.SetNumUninitialized({ LhsEntryNum })
744 Вызывает Out.Frames.SetNumUninitialized({ LhsFrameNum + RhsFrameNum })
747 Объявляет — int32 OutIndex = 0;
748 Объявляет — int32 LhsIndex = 0;
749 Объявляет — int32 RhsIndex = 0;
752 Объявляет — int32 EventIndex = 0;
755 Цикл с условием — while (LhsIndex < LhsEntryNum && RhsIndex < RhsEntryNum)
758   Если (Lhs.GetEntrySequence(LhsIndex) < Rhs.GetEntrySequence(RhsIndex))
761     Если (Lhs.GetEntryFrameNum(LhsIndex) > 0)
763       Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
764       Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
765       Записывает в Out.EntryFrameNums[OutIndex] значение Lhs.GetEntryFrameNum(LhsIndex)
766       Вызывает Array::Copy(Out.Frames.Slice(EventIndex, Lhs.GetEntryFrameNum(LhsIndex)), Lhs.GetEntryFrames(LhsIndex))
767       Обновляет EventIndex операцией += с Lhs.GetEntryFrameNum(LhsIndex)
768       Операция — OutIndex++
771     Операция — LhsIndex++
774   Иначе
774     Если (Rhs.GetEntrySequence(RhsIndex) < Lhs.GetEntrySequence(LhsIndex))
776       Операция — RhsIndex++
779     Иначе
781       Вызывает check(Rhs.GetEntrySequence(RhsIndex) == Lhs.GetEntrySequence(LhsIndex))
784       Объявляет — const int32 FrameNum = Private::FramesDifference( Out.Frames.Slice(EventIndex, LhsFrameNum + RhsFrameNum - EventIndex), Lhs.GetEntryFrames(LhsIndex), Rhs.GetEntryFrames(RhsIndex));
789       Вызывает check(FrameNum <= Lhs.GetEntryFrameNum(LhsIndex) + Rhs.GetEntryFrameNum(RhsIndex))
791       Если (FrameNum > 0)
793         Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
794         Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
795         Записывает в Out.EntryFrameNums[OutIndex] значение FrameNum
796         Обновляет EventIndex операцией += с FrameNum
797         Операция — OutIndex++
800       Операция — LhsIndex++
800       Операция — RhsIndex++
805 Цикл с условием — while (LhsIndex < LhsEntryNum)
808   Если (Lhs.GetEntryFrameNum(LhsIndex) > 0)
810     Записывает в Out.EntrySequences[OutIndex] значение Lhs.GetEntrySequence(LhsIndex)
811     Записывает в Out.EntryFrameOffsets[OutIndex] значение EventIndex
812     Записывает в Out.EntryFrameNums[OutIndex] значение Lhs.GetEntryFrameNum(LhsIndex)
813     Вызывает Array::Copy(Out.Frames.Slice(EventIndex, Lhs.GetEntryFrameNum(LhsIndex)), Lhs.GetEntryFrames(LhsIndex))
814     Обновляет EventIndex операцией += с Lhs.GetEntryFrameNum(LhsIndex)
815     Операция — OutIndex++
818   Операция — LhsIndex++
822 Вызывает Out.EntrySequences.SetNumUninitialized({ OutIndex })
823 Вызывает Out.EntryFrameOffsets.SetNumUninitialized({ OutIndex })
824 Вызывает Out.EntryFrameNums.SetNumUninitialized({ OutIndex })
825 Вызывает Out.Frames.SetNumUninitialized({ EventIndex })
826 Вызывает Out.Check()
```

<a id="sym-254546"></a>

## UE::Learning::FrameSet::AllFrameEntries

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 829 · function

```
void UE::Learning::FrameSet::AllFrameEntries(TLearningArrayView<1,int32> OutFrameEntries,const FFrameSet & FrameSet)
```

AST · строки 829–847

```
833 Вызывает check(OutFrameEntries.Num() == FrameSet.GetTotalFrameNum())
835 Объявляет — const int32 TotalFrameNum = FrameSet.GetTotalFrameNum();
836 Объявляет — const int32 EntryNum = FrameSet.GetEntryNum();
838 Объявляет — int32 FrameOffset = 0;
839 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
841   Объявляет — const int32 FrameNum = FrameSet.GetEntryFrameNum(EntryIdx);
842   Вызывает Array::Set(OutFrameEntries.Slice(FrameOffset, FrameNum), EntryIdx)
843   Обновляет FrameOffset операцией += с FrameNum
846 Вызывает check(FrameOffset == TotalFrameNum)
```

<a id="sym-254547"></a>

## UE::Learning::FrameSet::AllFrameIndices

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 849 · function

```
void UE::Learning::FrameSet::AllFrameIndices(TLearningArrayView<1,int32> OutFrameIndices,const FFrameSet & FrameSet)
```

AST · строки 849–870

```
853 Вызывает check(OutFrameIndices.Num() == FrameSet.GetTotalFrameNum())
855 Объявляет — const int32 TotalFrameNum = FrameSet.GetTotalFrameNum();
856 Объявляет — const int32 EntryNum = FrameSet.GetEntryNum();
858 Объявляет — int32 FrameOffset = 0;
859 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
861   Объявляет — const int32 FrameNum = FrameSet.GetEntryFrameNum(EntryIdx);
862   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
864     Записывает в OutFrameIndices[FrameOffset + FrameIdx] значение FrameIdx
866   Обновляет FrameOffset операцией += с FrameNum
869 Вызывает check(FrameOffset == TotalFrameNum)
```

<a id="sym-254548"></a>

## UE::Learning::FrameSet::AllFrameSequences

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 872 · function

```
void UE::Learning::FrameSet::AllFrameSequences(TLearningArrayView<1,int32> OutFrameSequences,const FFrameSet & FrameSet)
```

AST · строки 872–890

```
876 Вызывает check(OutFrameSequences.Num() == FrameSet.GetTotalFrameNum())
878 Объявляет — const int32 TotalFrameNum = FrameSet.GetTotalFrameNum();
879 Объявляет — const int32 EntryNum = FrameSet.GetEntryNum();
881 Объявляет — int32 FrameOffset = 0;
882 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
884   Объявляет — const int32 FrameNum = FrameSet.GetEntryFrameNum(EntryIdx);
885   Вызывает Array::Set(OutFrameSequences.Slice(FrameOffset, FrameNum), FrameSet.GetEntrySequence(EntryIdx))
886   Обновляет FrameOffset операцией += с FrameNum
889 Вызывает check(FrameOffset == TotalFrameNum)
```

<a id="sym-254549"></a>

## UE::Learning::FrameSet::AllFrameTimes

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 892 · function

```
void UE::Learning::FrameSet::AllFrameTimes(TLearningArrayView<1,float> OutFrameTimes,const FFrameSet & FrameSet,const float FrameDeltaTime)
```

AST · строки 892–904

```
897 Вызывает check(OutFrameTimes.Num() == FrameSet.GetTotalFrameNum())
899 Объявляет — const int32 TotalFrameNum = FrameSet.GetTotalFrameNum();
900 Цикл — for (int32 FrameIdx = 0; FrameIdx < TotalFrameNum; FrameIdx++)
902   Записывает в OutFrameTimes[FrameIdx] значение FrameSet.Frames[FrameIdx] * FrameDeltaTime
```

<a id="sym-254550"></a>

## UE::Learning::FrameSet::ForEachFrame

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 906 · function

```
void UE::Learning::FrameSet::ForEachFrame(const FFrameSet & FrameSet,const TFunctionRef<void (const int32 TotalFrameIdx,const int32 EntryIdx,const int32 FrameIdx)> Body)
```

AST · строки 906–926

```
913 Объявляет — const int32 EntryNum = FrameSet.GetEntryNum();
914 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
916   Объявляет — const int32 FrameNum = FrameSet.GetEntryFrameNum(EntryIdx);
917   Объявляет — const int32 FrameOffset = FrameSet.GetEntryOffset(EntryIdx);
918   Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
920     Вызывает Body( FrameOffset + FrameIdx, EntryIdx, FrameIdx)
```

<a id="sym-254551"></a>

## UE::Learning::FrameSet::ParallelForEachFrame

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 928 · function

```
void UE::Learning::FrameSet::ParallelForEachFrame(const FFrameSet & FrameSet,const TFunctionRef<void (const int32 TotalFrameIdx,const int32 EntryIdx,const int32 FrameIdx)> Body)
```

AST · строки 928–952

```
935 Объявляет — const int32 TotalFrameNum = FrameSet.GetTotalFrameNum();
937 Объявляет — TLearningArray<1, int32> FrameEntries;
938 Объявляет — TLearningArray<1, int32> FrameIndices;
940 Вызывает FrameEntries.SetNumUninitialized({ TotalFrameNum })
941 Вызывает FrameIndices.SetNumUninitialized({ TotalFrameNum })
943 Вызывает AllFrameEntries(FrameEntries, FrameSet)
944 Вызывает AllFrameIndices(FrameIndices, FrameSet)
946 Вызывает ParallelFor(TotalFrameNum, [&Body, &FrameEntries, &FrameIndices](const int32 TotalFrameIdx) { Body( TotalFrameIdx, FrameEntries[TotalFrameIdx], FrameIndices[TotalFrameIdx]); })
```

<a id="sym-254552"></a>

## UE::Learning::FrameSet::ParallelForEachFrame::__anon990c071c0102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameSet.cpp, строка 946 · function

```
UE::Learning::FrameSet::ParallelForEachFrame::__anon990c071c0102(const int32 TotalFrameIdx)
```

Лямбда AST · строки 946–951

```
946 Захват лямбды — [&Body, &FrameEntries, &FrameIndices]
947 Вызывает Body( TotalFrameIdx, FrameEntries[TotalFrameIdx], FrameIndices[TotalFrameIdx])
```

<a id="sym-254553"></a>

## UE::Learning::KMeans::InitCenters

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 13 · function

```
void UE::Learning::KMeans::InitCenters(TLearningArrayView<2,float> OutCenters,const TLearningArrayView<2,const float> Samples,const uint32 Seed)
```

AST · строки 13–37

```
18 Объявляет — const int32 SampleNum = Samples.Num<0>();
19 Объявляет — const int32 ClusterNum = OutCenters.Num<0>();
20 Объявляет — const int32 DimNum = OutCenters.Num<1>();
22 Ветка препроцессора — #if UE_LEARNING_ISPC
23   Вызывает ispc::LearningKMeansInitCenters( OutCenters.GetData(), Samples.GetData(), SampleNum, ClusterNum, DimNum, Seed)
30   Ветка препроцессора — #else
31     Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++)
33       Объявляет — const int32 SampleIdx = Random::IntInRange(Random::Int(Seed ^ ClusterIdx), 0, SampleNum - 1);
34       Вызывает Array::Copy(OutCenters[ClusterIdx], Samples[SampleIdx])
```

<a id="sym-254554"></a>

## UE::Learning::KMeans::InitBounds

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 39 · function

```
void UE::Learning::KMeans::InitBounds(TLearningArrayView<2,float> OutMins,TLearningArrayView<2,float> OutMaxs,const TLearningArrayView<2,const float> Samples,const uint32 Seed)
```

AST · строки 39–66

```
45 Объявляет — const int32 SampleNum = Samples.Num<0>();
46 Объявляет — const int32 ClusterNum = OutMins.Num<0>();
47 Объявляет — const int32 DimNum = OutMins.Num<1>();
49 Ветка препроцессора — #if UE_LEARNING_ISPC
50   Вызывает ispc::LearningKMeansInitBounds( OutMins.GetData(), OutMaxs.GetData(), Samples.GetData(), SampleNum, ClusterNum, DimNum, Seed)
58   Ветка препроцессора — #else
59     Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++)
61       Объявляет — const int32 SampleIdx = Random::IntInRange(Random::Int(Seed ^ ClusterIdx), 0, SampleNum - 1);
62       Вызывает Array::Copy(OutMins[ClusterIdx], Samples[SampleIdx])
63       Вызывает Array::Copy(OutMaxs[ClusterIdx], Samples[SampleIdx])
```

<a id="sym-254555"></a>

## UE::Learning::KMeans::UpdateAssignmentsFromCenters

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 68 · function

```
void UE::Learning::KMeans::UpdateAssignmentsFromCenters(TLearningArrayView<1,int32> OutAssignments,const TLearningArrayView<2,const float> Centers,const TLearningArrayView<2,const float> Samples,const bool bParallelEvaluation,const uint16 MinParallelBatchSize)
```

AST · строки 68–134

```
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::KMeans::UpdateAssignmentsFromCenters)
77 Объявляет — const int32 SampleNum = Samples.Num<0>();
78 Объявляет — const int32 ClusterNum = Centers.Num<0>();
79 Объявляет — const int32 DimNum = Samples.Num<1>();
81 Объявляет — auto UpdateAssignmentsFunction = [&](const int32 SliceStart, const int32 SliceNum) { #if UE_LEARNING_ISPC ispc::LearningKMeansUpdateAssignmentsFromCenters( OutAssignments.Slice(SliceStart, SliceNum).GetData(), Centers.GetData(), Samples.Slice(SliceStart, SliceNum).GetData(), SliceNum, ClusterNum, DimNum); #else for (int32 SampleIdx = SliceStart; SampleIdx < SliceStart + SliceNum; SampleIdx++) { float BestDistance = MAX_flt; int32 BestIndex = INDEX_NONE; for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++) { float CurrDistance = 0.0f; for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++) { CurrDistance += FMath::Square(Centers[ClusterIdx][DimIdx] - Samples[SampleIdx][DimIdx]); if (CurrDistance >= BestDistance) { break; } } if (CurrDistance < BestDistance) { BestDistance = CurrDistance; BestIndex = ClusterIdx; } } check(BestDistance != MAX_flt); check(BestIndex != INDEX_NONE); OutAssignments[SampleIdx] = BestIndex; } #endif };
126 Если (bParallelEvaluation && SampleNum > MinParallelBatchSize)
128   Вызывает SlicedParallelFor(SampleNum, MinParallelBatchSize, UpdateAssignmentsFunction)
130 Иначе
132   Вызывает UpdateAssignmentsFunction(0, SampleNum)
```

<a id="sym-254556"></a>

## UE::Learning::KMeans::UpdateAssignmentsFromCenters::__anon22a0c9640102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 82 · function

```
UE::Learning::KMeans::UpdateAssignmentsFromCenters::__anon22a0c9640102(const int32 SliceStart, const int32 SliceNum)
```

Лямбда AST · строки 82–124

```
81 Захват лямбды — [&]
83 Ветка препроцессора — #if UE_LEARNING_ISPC
84   Вызывает ispc::LearningKMeansUpdateAssignmentsFromCenters( OutAssignments.Slice(SliceStart, SliceNum).GetData(), Centers.GetData(), Samples.Slice(SliceStart, SliceNum).GetData(), SliceNum, ClusterNum, DimNum)
91   Ветка препроцессора — #else
92     Цикл — for (int32 SampleIdx = SliceStart; SampleIdx < SliceStart + SliceNum; SampleIdx++)
94       Объявляет — float BestDistance = MAX_flt;
95       Объявляет — int32 BestIndex = INDEX_NONE;
97       Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++)
99         Объявляет — float CurrDistance = 0.0f;
101         Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
103           Обновляет CurrDistance операцией += с FMath::Square(Centers[ClusterIdx][DimIdx] - Samples[SampleIdx][DimIdx])
105           Если (CurrDistance >= BestDistance)
107             Выходит из ближайшего цикла или switch — break;
111         Если (CurrDistance < BestDistance)
113           Записывает в BestDistance значение CurrDistance
114           Записывает в BestIndex значение ClusterIdx
118       Вызывает check(BestDistance != MAX_flt)
119       Вызывает check(BestIndex != INDEX_NONE)
121       Записывает в OutAssignments[SampleIdx] значение BestIndex
```

<a id="sym-254557"></a>

## UE::Learning::KMeans::UpdateAssignmentsFromBounds

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 136 · function

```
void UE::Learning::KMeans::UpdateAssignmentsFromBounds(TLearningArrayView<1,int32> OutAssignments,const TLearningArrayView<2,const float> Mins,const TLearningArrayView<2,const float> Maxs,const TLearningArrayView<2,const float> Samples,const bool bParallelEvaluation,const uint16 MinParallelBatchSize)
```

AST · строки 136–205

```
144 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::KMeans::UpdateAssignmentsFromBounds)
146 Объявляет — const int32 SampleNum = Samples.Num<0>();
147 Объявляет — const int32 ClusterNum = Mins.Num<0>();
148 Объявляет — const int32 DimNum = Samples.Num<1>();
150 Объявляет — auto UpdateAssignmentsFunction = [&](const int32 SliceStart, const int32 SliceNum) { #if UE_LEARNING_ISPC ispc::LearningKMeansUpdateAssignmentsFromBounds( OutAssignments.Slice(SliceStart, SliceNum).GetData(), Mins.GetData(), Maxs.GetData(), Samples.Slice(SliceStart, SliceNum).GetData(), SliceNum, ClusterNum, DimNum); #else for (int32 SampleIdx = SliceStart; SampleIdx < SliceStart + SliceNum; SampleIdx++) { float BestDistance = MAX_flt; int32 BestIndex = INDEX_NONE; for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++) { float CurrDistance = 0.0f; for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++) { float Center = (Maxs[ClusterIdx][DimIdx] - Mins[ClusterIdx][DimIdx]) / 2.0f + Mins[ClusterIdx][DimIdx]; CurrDistance += FMath::Abs(Center - Samples[SampleIdx][DimIdx]); if (CurrDistance >= BestDistance) { break; } } if (CurrDistance < BestDistance) { BestDistance = CurrDistance; BestIndex = ClusterIdx; } } check(BestDistance != MAX_flt); check(BestIndex != INDEX_NONE); OutAssignments[SampleIdx] = BestIndex; } #endif };
197 Если (bParallelEvaluation && SampleNum > MinParallelBatchSize)
199   Вызывает SlicedParallelFor(SampleNum, MinParallelBatchSize, UpdateAssignmentsFunction)
201 Иначе
203   Вызывает UpdateAssignmentsFunction(0, SampleNum)
```

<a id="sym-254558"></a>

## UE::Learning::KMeans::UpdateAssignmentsFromBounds::__anon22a0c9640202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 151 · function

```
UE::Learning::KMeans::UpdateAssignmentsFromBounds::__anon22a0c9640202(const int32 SliceStart, const int32 SliceNum)
```

Лямбда AST · строки 151–195

```
150 Захват лямбды — [&]
152 Ветка препроцессора — #if UE_LEARNING_ISPC
153   Вызывает ispc::LearningKMeansUpdateAssignmentsFromBounds( OutAssignments.Slice(SliceStart, SliceNum).GetData(), Mins.GetData(), Maxs.GetData(), Samples.Slice(SliceStart, SliceNum).GetData(), SliceNum, ClusterNum, DimNum)
161   Ветка препроцессора — #else
162     Цикл — for (int32 SampleIdx = SliceStart; SampleIdx < SliceStart + SliceNum; SampleIdx++)
164       Объявляет — float BestDistance = MAX_flt;
165       Объявляет — int32 BestIndex = INDEX_NONE;
167       Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++)
169         Объявляет — float CurrDistance = 0.0f;
171         Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
173           Объявляет — float Center = (Maxs[ClusterIdx][DimIdx] - Mins[ClusterIdx][DimIdx]) / 2.0f + Mins[ClusterIdx][DimIdx];
174           Обновляет CurrDistance операцией += с FMath::Abs(Center - Samples[SampleIdx][DimIdx])
176           Если (CurrDistance >= BestDistance)
178             Выходит из ближайшего цикла или switch — break;
182         Если (CurrDistance < BestDistance)
184           Записывает в BestDistance значение CurrDistance
185           Записывает в BestIndex значение ClusterIdx
189       Вызывает check(BestDistance != MAX_flt)
190       Вызывает check(BestIndex != INDEX_NONE)
192       Записывает в OutAssignments[SampleIdx] значение BestIndex
```

<a id="sym-254559"></a>

## UE::Learning::KMeans::CountClusterAssignments

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 207 · function

```
void UE::Learning::KMeans::CountClusterAssignments(TLearningArrayView<1,int32> OutAssignmentCounts,const TLearningArrayView<1,const int32> Assignments)
```

AST · строки 207–221

```
211 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::KMeans::CountClusterAssignments)
213 Объявляет — const int32 SampleNum = Assignments.Num();
215 Вызывает Array::Zero(OutAssignmentCounts)
217 Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
219   Операция — OutAssignmentCounts[Assignments[SampleIdx]]++
```

<a id="sym-254560"></a>

## UE::Learning::KMeans::UpdateCenters

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 223 · function

```
void UE::Learning::KMeans::UpdateCenters(TLearningArrayView<2,float> OutCenters,const TLearningArrayView<1,const int32> Assignments,const TLearningArrayView<1,const int32> AssignmentCounts,const TLearningArrayView<2,const float> Samples)
```

AST · строки 223–259

```
229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::KMeans::UpdateCenters)
231 Объявляет — const int32 SampleNum = Samples.Num<0>();
232 Объявляет — const int32 ClusterNum = OutCenters.Num<0>();
233 Объявляет — const int32 DimNum = Samples.Num<1>();
235 Ветка препроцессора — #if UE_LEARNING_ISPC
236   Вызывает ispc::LearningKMeansUpdateCenters( OutCenters.GetData(), Assignments.GetData(), AssignmentCounts.GetData(), Samples.GetData(), SampleNum, ClusterNum, DimNum)
244   Ветка препроцессора — #else
245     Вызывает Array::Zero(OutCenters)
247     Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
249       Объявляет — const int32 CenterIdx = Assignments[SampleIdx];
251       Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
253         Обновляет OutCenters[CenterIdx][DimIdx] операцией += с Samples[SampleIdx][DimIdx] / AssignmentCounts[CenterIdx]
258 Вызывает Array::Check(OutCenters)
```

<a id="sym-254561"></a>

## UE::Learning::KMeans::UpdateBounds

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 261 · function

```
void UE::Learning::KMeans::UpdateBounds(TLearningArrayView<2,float> OutMins,TLearningArrayView<2,float> OutMaxs,const TLearningArrayView<1,const int32> Assignments,const TLearningArrayView<2,const float> Samples)
```

AST · строки 261–297

```
267 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::KMeans::UpdateBounds)
269 Объявляет — const int32 SampleNum = Samples.Num<0>();
270 Объявляет — const int32 ClusterNum = OutMins.Num<0>();
271 Объявляет — const int32 DimNum = Samples.Num<1>();
273 Ветка препроцессора — #if UE_LEARNING_ISPC
274   Вызывает ispc::LearningKMeansUpdateBounds( OutMins.GetData(), OutMaxs.GetData(), Assignments.GetData(), Samples.GetData(), SampleNum, ClusterNum, DimNum)
282   Ветка препроцессора — #else
283     Вызывает Array::Set(OutMins, +MAX_flt)
284     Вызывает Array::Set(OutMaxs, -MAX_flt)
286     Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
288       Объявляет — const int32 CenterIdx = Assignments[SampleIdx];
290       Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
292         Записывает в OutMins[CenterIdx][DimIdx] значение FMath::Min(OutMins[CenterIdx][DimIdx], Samples[SampleIdx][DimIdx])
293         Записывает в OutMaxs[CenterIdx][DimIdx] значение FMath::Max(OutMaxs[CenterIdx][DimIdx], Samples[SampleIdx][DimIdx])
```

<a id="sym-254562"></a>

## UE::Learning::KMeans::ComputeClusteredIndex

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningKMeans.cpp, строка 299 · function

```
void UE::Learning::KMeans::ComputeClusteredIndex(TLearningArrayView<2,float> OutClusteredSamples,TLearningArrayView<1,int32> OutClusterStarts,TLearningArrayView<1,int32> OutClusterLengths,TLearningArrayView<1,int32> OutSampleMapping,TLearningArrayView<1,int32> OutInverseSampleMapping,const TLearningArrayView<1,const int32> Assignments,const TLearningArrayView<1,const int32> AssignmentCounts,const TLearningArrayView<2,const float> Samples)
```

AST · строки 299–357

```
309 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::KMeans::ComputeClusteredIndex)
311 Объявляет — const int32 SampleNum = Samples.Num<0>();
312 Объявляет — const int32 ClusterNum = OutClusterStarts.Num();
313 Объявляет — const int32 DimNum = Samples.Num<1>();
315 Ветка препроцессора — #if UE_LEARNING_ISPC
316   Вызывает ispc::LearningKMeansComputeClusteredIndex( OutClusteredSamples.GetData(), OutClusterStarts.GetData(), OutClusterLengths.GetData(), OutSampleMapping.GetData(), OutInverseSampleMapping.GetData(), Assignments.GetData(), AssignmentCounts.GetData(), Samples.GetData(), SampleNum, ClusterNum, DimNum)
328   Ветка препроцессора — #else
329     Объявляет — int32 ClusterOffset = 0;
330     Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++)
332       Записывает в OutClusterStarts[ClusterIdx] значение ClusterOffset
333       Обновляет ClusterOffset операцией += с AssignmentCounts[ClusterIdx]
337     Вызывает Array::Zero(OutClusterLengths)
339     Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
341       Объявляет — const int32 ClusterIdx = Assignments[SampleIdx];
342       Объявляет — const int32 SortedIdx = OutClusterStarts[ClusterIdx] + OutClusterLengths[ClusterIdx];
344       Вызывает Array::Copy(OutClusteredSamples[SortedIdx], Samples[SampleIdx])
345       Операция — OutClusterLengths[ClusterIdx]++
347       Записывает в OutSampleMapping[SampleIdx] значение SortedIdx
348       Записывает в OutInverseSampleMapping[SortedIdx] значение SampleIdx
352     Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterNum; ClusterIdx++)
354       Вызывает check(OutClusterLengths[ClusterIdx] == AssignmentCounts[ClusterIdx])
```

<a id="sym-254563"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogLearning)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-254564"></a>

## ULearningNeuralNetworkData::PostLoad

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 16 · function

```
void ULearningNeuralNetworkData::PostLoad()
```

AST · строки 16–21

```
18 Вызывает Super::PostLoad()
20 Вызывает UpdateNetwork()
```

<a id="sym-254565"></a>

## ULearningNeuralNetworkData::Init

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 23 · function

```
void ULearningNeuralNetworkData::Init(const int32 InInputSize,const int32 InOutputSize,const int32 InCompatibilityHash,const TArrayView<const uint8> InFileData)
```

AST · строки 23–31

```
25 Записывает в InputSize значение InInputSize
26 Записывает в OutputSize значение InOutputSize
27 Записывает в CompatibilityHash значение InCompatibilityHash
28 Записывает в FileData значение InFileData
29 Записывает в UpdateNumber значение 0
30 Вызывает UpdateNetwork()
```

<a id="sym-254566"></a>

## ULearningNeuralNetworkData::InitFrom

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 33 · function

```
void ULearningNeuralNetworkData::InitFrom(const ULearningNeuralNetworkData * OtherNetworkData)
```

AST · строки 33–41

```
35 Записывает в InputSize значение OtherNetworkData->InputSize
36 Записывает в OutputSize значение OtherNetworkData->OutputSize
37 Записывает в CompatibilityHash значение OtherNetworkData->CompatibilityHash
38 Записывает в FileData значение OtherNetworkData->FileData
39 Записывает в UpdateNumber значение 0
40 Вызывает UpdateNetwork()
```

<a id="sym-254567"></a>

## ULearningNeuralNetworkData::LoadFromSnapshot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 49 · function

```
bool ULearningNeuralNetworkData::LoadFromSnapshot(const TArrayView<const uint8> InBytes)
```

AST · строки 49–83

```
51 Если (!ensureMsgf(InBytes.Num() > sizeof(int32) * 6, TEXT("Snapshot format invalid. File not large enough.")))
53   Возвращает false
56 Объявляет — int64 Offset = 0;
58 Объявляет — int32 MagicNumber = 0;
59 Вызывает UE::Learning::DeserializeFromBytes(Offset, InBytes, MagicNumber)
60 Если (!ensureMsgf(MagicNumber == UE::Learning::NeuralNetwork::Private::MagicNumber, TEXT("Snapshot format invalid. Incorrect Magic Number. Got %i, expected %i."), MagicNumber, UE::Learning::NeuralNetwork::Private::MagicNumber))
62   Возвращает false
65 Объявляет — int32 VersionNumber = 0;
66 Вызывает UE::Learning::DeserializeFromBytes(Offset, InBytes, VersionNumber)
67 Если (!ensureMsgf(VersionNumber == UE::Learning::NeuralNetwork::Private::VersionNumber, TEXT("Snapshot format invalid. Unsupported version number. Got %i, expected %i."), VersionNumber, UE::Learning::NeuralNetwork::Private::VersionNumber))
69   Возвращает false
72 Вызывает UE::Learning::DeserializeFromBytes(Offset, InBytes, InputSize)
73 Вызывает UE::Learning::DeserializeFromBytes(Offset, InBytes, OutputSize)
74 Вызывает UE::Learning::DeserializeFromBytes(Offset, InBytes, CompatibilityHash)
76 Объявляет — int32 FileDataSize = 0;
77 Вызывает UE::Learning::DeserializeFromBytes(Offset, InBytes, FileDataSize)
78 Записывает в FileData значение InBytes.Slice(Offset, FileDataSize)
79 Операция — UpdateNumber++
81 Вызывает UpdateNetwork()
82 Возвращает true
```

<a id="sym-254568"></a>

## ULearningNeuralNetworkData::SaveToSnapshot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 85 · function

```
void ULearningNeuralNetworkData::SaveToSnapshot(TArrayView<uint8> OutBytes) const
```

AST · строки 85–95

```
87 Объявляет — int64 Offset = 0;
88 Вызывает UE::Learning::SerializeToBytes(Offset, OutBytes, UE::Learning::NeuralNetwork::Private::MagicNumber)
89 Вызывает UE::Learning::SerializeToBytes(Offset, OutBytes, UE::Learning::NeuralNetwork::Private::VersionNumber)
90 Вызывает UE::Learning::SerializeToBytes(Offset, OutBytes, InputSize)
91 Вызывает UE::Learning::SerializeToBytes(Offset, OutBytes, OutputSize)
92 Вызывает UE::Learning::SerializeToBytes(Offset, OutBytes, CompatibilityHash)
93 Вызывает UE::Learning::SerializeToBytes(Offset, OutBytes, FileData.Num())
94 Вызывает FMemory::Memcpy(OutBytes.Slice(Offset, FileData.Num()).GetData(), FileData.GetData(), FileData.Num())
```

<a id="sym-254569"></a>

## ULearningNeuralNetworkData::GetSnapshotByteNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 97 · function

```
int32 ULearningNeuralNetworkData::GetSnapshotByteNum() const
```

AST · строки 97–107

```
99 Возвращает sizeof(int32) + // Magic Number sizeof(int32) + // Version Number sizeof(int32) + // Input Size sizeof(int32) + // Output Size sizeof(int32) + // Compatibility Hash sizeof(int32) + // FileData size FileData.Num()
```

<a id="sym-254570"></a>

## ULearningNeuralNetworkData::GetNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 109 · function

```
TSharedPtr<UE::Learning::FNeuralNetwork> & ULearningNeuralNetworkData::GetNetwork()
```

Границы Ctags · строки 109–112

```
111 Возвращает Network
```

<a id="sym-254571"></a>

## ULearningNeuralNetworkData::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 114 · function

```
bool ULearningNeuralNetworkData::IsEmpty() const
```

AST · строки 114–117

```
116 Возвращает !Network.IsValid() || Network->IsEmpty()
```

<a id="sym-254572"></a>

## ULearningNeuralNetworkData::GetInputSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 119 · function

```
int32 ULearningNeuralNetworkData::GetInputSize() const
```

AST · строки 119–122

```
121 Возвращает InputSize
```

<a id="sym-254573"></a>

## ULearningNeuralNetworkData::GetOutputSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 124 · function

```
int32 ULearningNeuralNetworkData::GetOutputSize() const
```

AST · строки 124–127

```
126 Возвращает OutputSize
```

<a id="sym-254574"></a>

## ULearningNeuralNetworkData::GetCompatibilityHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 129 · function

```
int32 ULearningNeuralNetworkData::GetCompatibilityHash() const
```

AST · строки 129–132

```
131 Возвращает CompatibilityHash
```

<a id="sym-254575"></a>

## ULearningNeuralNetworkData::GetContentHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 134 · function

```
int32 ULearningNeuralNetworkData::GetContentHash() const
```

AST · строки 134–137

```
136 Возвращает ContentHash
```

<a id="sym-254576"></a>

## ULearningNeuralNetworkData::GetUpdateNumber

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 139 · function

```
int32 ULearningNeuralNetworkData::GetUpdateNumber() const
```

AST · строки 139–142

```
141 Возвращает UpdateNumber
```

<a id="sym-254577"></a>

## ULearningNeuralNetworkData::UpdateNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 144 · function

```
void ULearningNeuralNetworkData::UpdateNetwork()
```

AST · строки 144–184

```
146 Если (FileData.Num() > 0)
148   Если (!ModelData)
150     Записывает в ModelData значение NewObject<UNNEModelData>(this)
153   Вызывает ModelData->Init(TEXT("ubnne"), FileData)
155   Если (!Network)
157     Записывает в Network значение MakeShared<UE::Learning::FNeuralNetwork>()
160   Вызывает ensureMsgf(FModuleManager::Get().LoadModule(TEXT("NNERuntimeBasicCpu")), TEXT("Unable to load module for NNE runtime NNERuntimeBasicCpu."))
162   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> RuntimeCPU = UE::NNE::GetRuntime<INNERuntimeCPU>(TEXT("NNERuntimeBasicCpu"));
164   Объявляет — TSharedPtr<UE::NNE::IModelCPU> UpdatedModel = nullptr;
166   Если (ensureMsgf(RuntimeCPU.IsValid(), TEXT("Could not find requested NNE Runtime")))
168     Записывает в UpdatedModel значение RuntimeCPU->CreateModelCPU(ModelData)
173   Записывает в ContentHash значение CityHash32((const char*)FileData.GetData(), FileData.Num())
178   Ветка препроцессора — #if !WITH_EDITOR
179     Вызывает ModelData->ClearFileDataAndFileType()
182   Вызывает Network->UpdateModel(UpdatedModel, InputSize, OutputSize)
```

<a id="sym-254578"></a>

## UE::Learning::FNeuralNetwork::CreateInferenceObject

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 188 · function

```
TSharedRef<FNeuralNetworkInference> UE::Learning::FNeuralNetwork::CreateInferenceObject(const int32 MaxBatchSize,const FNeuralNetworkInferenceSettings & Settings)
```

AST · строки 188–206

```
193 Объявляет — TSharedRef<FNeuralNetworkInference> InferenceObject = MakeShared<FNeuralNetworkInference>( *Model, MaxBatchSize, InputSize, OutputSize, Settings);
201 Объявляет — UE::Learning::FScopeNullableWriteLock ScopeLock(&Lock);
202 Вызывает InferenceObjects.Emplace(InferenceObject.ToWeakPtr())
205 Возвращает InferenceObject
```

<a id="sym-254579"></a>

## UE::Learning::FNeuralNetwork::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 208 · function

```
bool UE::Learning::FNeuralNetwork::IsEmpty() const
```

Результат определяет оператор == для левого операнда Model и правого операнда nullptr.

AST · строки 208–211

```
210 Возвращает Model == nullptr
```

<a id="sym-254580"></a>

## UE::Learning::FNeuralNetwork::GetInputSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 213 · function

```
int32 UE::Learning::FNeuralNetwork::GetInputSize() const
```

AST · строки 213–216

```
215 Возвращает InputSize
```

<a id="sym-254581"></a>

## UE::Learning::FNeuralNetwork::GetOutputSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 218 · function

```
int32 UE::Learning::FNeuralNetwork::GetOutputSize() const
```

AST · строки 218–221

```
220 Возвращает OutputSize
```

<a id="sym-254582"></a>

## UE::Learning::FNeuralNetwork::UpdateModel

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 223 · function

```
void UE::Learning::FNeuralNetwork::UpdateModel(const TSharedPtr<NNE::IModelCPU> & InModel,const int32 InInputSize,const int32 InOutputSize)
```

AST · строки 223–255

```
225 Объявляет — UE::Learning::FScopeNullableWriteLock ScopeLock(&Lock);
229 Записывает в InputSize значение InInputSize
230 Записывает в OutputSize значение InOutputSize
231 Записывает в Model значение InModel
233 Если (Model)
238   Перебор — for (const TWeakPtr<UE::Learning::FNeuralNetworkInference>& InferenceObject : InferenceObjects)
240     Если (TSharedPtr<UE::Learning::FNeuralNetworkInference> InferenceObjectPtr = InferenceObject.Pin())
242       Вызывает InferenceObjectPtr->ReloadModelInstances(*Model, InputSize, OutputSize)
248   Вызывает InferenceObjects.RemoveAll( [](const TWeakPtr<UE::Learning::FNeuralNetworkInference>& InferenceObject) { return !InferenceObject.IsValid(); })
251 Иначе
253   Вызывает InferenceObjects.Empty()
```

<a id="sym-254583"></a>

## UE::Learning::FNeuralNetwork::UpdateModel::__anonf8c6a5d60102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 249 · function

```
UE::Learning::FNeuralNetwork::UpdateModel::__anonf8c6a5d60102(const TWeakPtr<UE::Learning::FNeuralNetworkInference>& InferenceObject)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — []
249 Возвращает !InferenceObject.IsValid()
```

<a id="sym-254584"></a>

## UE::Learning::FNeuralNetworkInference::FNeuralNetworkInference

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 257 · function

```
UE::Learning::FNeuralNetworkInference::FNeuralNetworkInference(UE::NNE::IModelCPU & InModel,const int32 InMaxBatchSize,const int32 InInputSize,const int32 InOutputSize,const FNeuralNetworkInferenceSettings & InSettings)
```

AST · строки 257–267

```
263 Инициализирует — : MaxBatchSize(InMaxBatchSize) , Settings(InSettings)
266 Вызывает ReloadModelInstances(InModel, InInputSize, InOutputSize)
```

<a id="sym-254585"></a>

## UE::Learning::FNeuralNetworkInference::ReloadModelInstances

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 269 · function

```
void UE::Learning::FNeuralNetworkInference::ReloadModelInstances(NNE::IModelCPU & InModel,const int32 InInputSize,const int32 InOutputSize)
```

AST · строки 269–296

```
271 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FNeuralNetworkInference::ReloadModelInstances)
273 Записывает в InputSize значение InInputSize
274 Записывает в OutputSize значение InOutputSize
276 Если (Settings.bParallelEvaluation)
278   Объявляет — const int32 IdealInferenceInstanceNum = ParallelForImpl::GetNumberOfThreadTasks(MaxBatchSize, Settings.MinParallelBatchSize, EParallelForFlags::None);
279   Объявляет — const int32 InferenceInstanceBatchSize = FMath::DivideAndRoundUp((int32)MaxBatchSize, IdealInferenceInstanceNum);
280   Объявляет — const int32 InferenceInstanceNum = FMath::DivideAndRoundUp((int32)MaxBatchSize, InferenceInstanceBatchSize);
282   Вызывает ModelInstances.Empty(InferenceInstanceNum)
284   Цикл — for (int32 InferenceInstanceIdx = 0; InferenceInstanceIdx < InferenceInstanceNum; InferenceInstanceIdx++)
286     Вызывает ModelInstances.Emplace(InModel.CreateModelInstanceCPU())
287     Вызывает ModelInstances.Last()->SetInputTensorShapes({ NNE::FTensorShape::Make({(uint32)InferenceInstanceBatchSize, (uint32)InputSize}) })
290 Иначе
292   Вызывает ModelInstances.Empty(1)
293   Вызывает ModelInstances.Emplace(InModel.CreateModelInstanceCPU())
294   Вызывает ModelInstances.Last()->SetInputTensorShapes({ NNE::FTensorShape::Make({(uint32)MaxBatchSize, (uint32)InputSize}) })
```

<a id="sym-254586"></a>

## UE::Learning::FNeuralNetworkInference::GetMaxBatchSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 298 · function

```
int32 UE::Learning::FNeuralNetworkInference::GetMaxBatchSize() const
```

AST · строки 298–301

```
300 Возвращает MaxBatchSize
```

<a id="sym-254587"></a>

## UE::Learning::FNeuralNetworkInference::GetInputSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 303 · function

```
int32 UE::Learning::FNeuralNetworkInference::GetInputSize() const
```

AST · строки 303–306

```
305 Возвращает InputSize
```

<a id="sym-254588"></a>

## UE::Learning::FNeuralNetworkInference::GetOutputSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 308 · function

```
int32 UE::Learning::FNeuralNetworkInference::GetOutputSize() const
```

AST · строки 308–311

```
310 Возвращает OutputSize
```

<a id="sym-254589"></a>

## UE::Learning::FNeuralNetworkInference::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 313 · function

```
void UE::Learning::FNeuralNetworkInference::Evaluate(TLearningArrayView<2,float> Output,const TLearningArrayView<2,const float> Input)
```

AST · строки 313–361

```
315 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FNeuralNetworkInference::Evaluate)
317 Вызывает check(Output.Num<0>() == Input.Num<0>())
318 Вызывает check(Input.Num<1>() == InputSize)
319 Вызывает check(Output.Num<1>() == OutputSize)
321 Объявляет — const int32 BatchSize = Output.Num<0>();
323 Вызывает check(BatchSize <= MaxBatchSize)
325 Если (BatchSize == 0)
325   Завершает вызов без значения
327 Вызывает Array::Check(Input)
329 Если (Settings.bParallelEvaluation && BatchSize > Settings.MinParallelBatchSize)
331   Объявляет — const int32 IdealInferenceInstanceNum = ParallelForImpl::GetNumberOfThreadTasks(BatchSize, Settings.MinParallelBatchSize, EParallelForFlags::None);
332   Объявляет — const int32 InferenceInstanceBatchSize = FMath::DivideAndRoundUp(BatchSize, IdealInferenceInstanceNum);
333   Объявляет — const int32 InferenceInstanceNum = FMath::DivideAndRoundUp(BatchSize, InferenceInstanceBatchSize);
335   Вызывает check(InferenceInstanceNum <= ModelInstances.Num())
337   Вызывает ParallelFor(InferenceInstanceNum, [this, Input, Output, BatchSize, InferenceInstanceBatchSize](int32 InferenceInstanceIdx) { const int32 StartIndex = InferenceInstanceIdx * InferenceInstanceBatchSize; const int32 StopIndex = FMath::Min((InferenceInstanceIdx + 1) * InferenceInstanceBatchSize, BatchSize); const int32 InstanceBatchSize = StopIndex - StartIndex; const TLearningArrayView<2, const float> InputSlice = Input.Slice(StartIndex, InstanceBatchSize); const TLearningArrayView<2, float> OutputSlice = Output.Slice(StartIndex, InstanceBatchSize); ModelInstances[InferenceInstanceIdx]->SetInputTensorShapes({ NNE::FTensorShape::Make({(uint32)InstanceBatchSize, (uint32)InputSize}) }); ModelInstances[InferenceInstanceIdx]->RunSync( { { (void*)InputSlice.GetData(), InputSlice.Num() * sizeof(float) } }, { { (void*)OutputSlice.GetData(), OutputSlice.Num() * sizeof(float) } }); })
352 Иначе
354   Вызывает ModelInstances[0]->SetInputTensorShapes({ NNE::FTensorShape::Make({(uint32)BatchSize, (uint32)InputSize}) })
355   Вызывает ModelInstances[0]->RunSync( { { (void*)Input.GetData(), Input.Num() * sizeof(float) } }, { { (void*)Output.GetData(), Output.Num() * sizeof(float) } })
360 Вызывает Array::Check(Output)
```

<a id="sym-254590"></a>

## UE::Learning::FNeuralNetworkInference::Evaluate::__anonf8c6a5d60202

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 338 · function

```
UE::Learning::FNeuralNetworkInference::Evaluate::__anonf8c6a5d60202(int32 InferenceInstanceIdx)
```

Лямбда AST · строки 338–350

```
337 Захват лямбды — [this, Input, Output, BatchSize, InferenceInstanceBatchSize]
339 Объявляет — const int32 StartIndex = InferenceInstanceIdx * InferenceInstanceBatchSize;
340 Объявляет — const int32 StopIndex = FMath::Min((InferenceInstanceIdx + 1) * InferenceInstanceBatchSize, BatchSize);
341 Объявляет — const int32 InstanceBatchSize = StopIndex - StartIndex;
343 Объявляет — const TLearningArrayView<2, const float> InputSlice = Input.Slice(StartIndex, InstanceBatchSize);
344 Объявляет — const TLearningArrayView<2, float> OutputSlice = Output.Slice(StartIndex, InstanceBatchSize);
346 Вызывает ModelInstances[InferenceInstanceIdx]->SetInputTensorShapes({ NNE::FTensorShape::Make({(uint32)InstanceBatchSize, (uint32)InputSize}) })
347 Вызывает ModelInstances[InferenceInstanceIdx]->RunSync( { { (void*)InputSlice.GetData(), InputSlice.Num() * sizeof(float) } }, { { (void*)OutputSlice.GetData(), OutputSlice.Num() * sizeof(float) } })
```

<a id="sym-254591"></a>

## UE::Learning::FNeuralNetworkFunction::FNeuralNetworkFunction

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 364 · function

```
UE::Learning::FNeuralNetworkFunction::FNeuralNetworkFunction(const int32 InMaxInstanceNum,const TSharedPtr<FNeuralNetwork> & InNeuralNetwork,const FNeuralNetworkInferenceSettings & InInferenceSettings)
```

AST · строки 364–375

```
368 Инициализирует — : MaxInstanceNum(InMaxInstanceNum) , NeuralNetwork(InNeuralNetwork) , InferenceSettings(InInferenceSettings)
372 Записывает в NeuralNetworkInference значение NeuralNetwork->CreateInferenceObject(InMaxInstanceNum, InInferenceSettings)
373 Вызывает InputBuffer.SetNumUninitialized({ MaxInstanceNum, InNeuralNetwork->GetInputSize() })
374 Вызывает OutputBuffer.SetNumUninitialized({ MaxInstanceNum, InNeuralNetwork->GetOutputSize() })
```

<a id="sym-254592"></a>

## UE::Learning::FNeuralNetworkFunction::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 377 · function

```
void UE::Learning::FNeuralNetworkFunction::Evaluate(TLearningArrayView<2,float> Output,const TLearningArrayView<2,const float> Input,const FIndexSet Instances)
```

AST · строки 377–412

```
385 Объявляет — FScopeNullableWriteLock ScopeLock(&EvaluationLock);
387 Объявляет — const int32 InstanceNum = Instances.Num();
389 Если (InstanceNum == 0)
389   Завершает вызов без значения
393 Вызывает Array::Check(Input, Instances)
395 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < InstanceNum; InstanceIdx++)
397   Вызывает Array::Copy(InputBuffer[InstanceIdx], Input[Instances[InstanceIdx]])
402 Вызывает NeuralNetworkInference->Evaluate(OutputBuffer.Slice(0, InstanceNum), InputBuffer.Slice(0, InstanceNum))
406 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < InstanceNum; InstanceIdx++)
408   Вызывает Array::Copy(Output[Instances[InstanceIdx]], OutputBuffer[InstanceIdx])
411 Вызывает Array::Check(Output, Instances)
```

<a id="sym-254593"></a>

## UE::Learning::FNeuralNetworkFunction::UpdateNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 414 · function

```
void UE::Learning::FNeuralNetworkFunction::UpdateNeuralNetwork(const TSharedPtr<FNeuralNetwork> & NewNeuralNetwork)
```

AST · строки 414–423

```
416 Если (NeuralNetwork != NewNeuralNetwork)
418   Вызывает check(NeuralNetwork->GetInputSize() == NewNeuralNetwork->GetInputSize())
419   Вызывает check(NeuralNetwork->GetOutputSize() == NewNeuralNetwork->GetOutputSize())
420   Записывает в NeuralNetwork значение NewNeuralNetwork
421   Записывает в NeuralNetworkInference значение NeuralNetwork->CreateInferenceObject(MaxInstanceNum, InferenceSettings)
```

<a id="sym-254594"></a>

## UE::Learning::FNeuralNetworkFunction::GetNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningNeuralNetwork.cpp, строка 425 · function

```
const TSharedPtr<FNeuralNetwork> & UE::Learning::FNeuralNetworkFunction::GetNeuralNetwork() const
```

Границы Ctags · строки 425–428

```
427 Возвращает NeuralNetwork
```

<a id="sym-254595"></a>

## UE::Learning::Observation::Private::ArraySerializeRaw

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 13 · function

```
void UE::Learning::Observation::Private::ArraySerializeRaw(FArchive & Ar,TArray<T> & Array)
```

AST · строки 13–28

```
15 Если (Ar.IsSaving())
17   Объявляет — int32 Num = Array.Num();
18   Операция — Ar << Num
19   Вызывает Ar.Serialize(Array.GetData(), Array.Num() * sizeof(T))
21 Иначе
21   Если (Ar.IsLoading())
23     Объявляет — int32 Num = 0;
24     Операция — Ar << Num
25     Вызывает Array.SetNumUninitialized(Num)
26     Вызывает Ar.Serialize(Array.GetData(), Array.Num() * sizeof(T))
```

<a id="sym-254596"></a>

## UE::Learning::Observation::Private::ContainsDuplicates

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 30 · function

```
bool UE::Learning::Observation::Private::ContainsDuplicates(const TArrayView<const FName> ElementNames)
```

AST · строки 30–35

```
32 Объявляет — TSet<FName, DefaultKeyFuncs<FName>, TInlineSetAllocator<32>> ElementNameSet;
33 Вызывает ElementNameSet.Append(ElementNames)
34 Возвращает ElementNames.Num() != ElementNameSet.Num()
```

<a id="sym-254597"></a>

## UE::Learning::Observation::Private::CheckAllValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 37 · function

```
bool UE::Learning::Observation::Private::CheckAllValid(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 37–44

```
39 Перебор — for (const FSchemaElement SubElement : Elements)
41   Если (!Schema.IsValid(SubElement))
41     Возвращает false
43 Возвращает true
```

<a id="sym-254598"></a>

## UE::Learning::Observation::Private::GetMaxObservationVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 46 · function

```
int32 UE::Learning::Observation::Private::GetMaxObservationVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 46–54

```
48 Объявляет — int32 Size = 0;
49 Перебор — for (const FSchemaElement SubElement : Elements)
51   Записывает в Size значение FMath::Max(Size, Schema.GetObservationVectorSize(SubElement))
53 Возвращает Size
```

<a id="sym-254599"></a>

## UE::Learning::Observation::Private::GetTotalObservationVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 56 · function

```
int32 UE::Learning::Observation::Private::GetTotalObservationVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 56–64

```
58 Объявляет — int32 Size = 0;
59 Перебор — for (const FSchemaElement SubElement : Elements)
61   Обновляет Size операцией += с Schema.GetObservationVectorSize(SubElement)
63 Возвращает Size
```

<a id="sym-254600"></a>

## UE::Learning::Observation::Private::GetTotalEncodedObservationVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 66 · function

```
int32 UE::Learning::Observation::Private::GetTotalEncodedObservationVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 66–74

```
68 Объявляет — int32 Size = 0;
69 Перебор — for (const FSchemaElement SubElement : Elements)
71   Обновляет Size операцией += с Schema.GetEncodedVectorSize(SubElement)
73 Возвращает Size
```

<a id="sym-254601"></a>

## UE::Learning::Observation::Private::GetTotalObservationDistributionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 76 · function

```
int32 UE::Learning::Observation::Private::GetTotalObservationDistributionVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 76–84

```
78 Объявляет — int32 Size = 0;
79 Перебор — for (const FSchemaElement SubElement : Elements)
81   Обновляет Size операцией += с Schema.GetObservationDistributionVectorSize(SubElement)
83 Возвращает Size
```

<a id="sym-254602"></a>

## UE::Learning::Observation::Private::CheckAllValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 86 · function

```
bool UE::Learning::Observation::Private::CheckAllValid(const FObject & Object,const TArrayView<const FObjectElement> Elements)
```

AST · строки 86–93

```
88 Перебор — for (const FObjectElement SubElement : Elements)
90   Если (!Object.IsValid(SubElement))
90     Возвращает false
92 Возвращает true
```

<a id="sym-254603"></a>

## UE::Learning::Observation::FSchema::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 102 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateNull(const FName Tag)
```

AST · строки 102–112

```
104 Объявляет — const int32 Index = Types.Add(EType::Null);
105 Вызывает Tags.Add(Tag)
106 Вызывает ObservationVectorSizes.Add(0)
107 Вызывает EncodedVectorSizes.Add(0)
108 Вызывает ObservationDistributionVectorSizes.Add(0)
109 Вызывает TypeDataIndices.Add(INDEX_NONE)
111 Возвращает { Index, Generation }
```

<a id="sym-254604"></a>

## UE::Learning::Observation::FSchema::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 114 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateContinuous(const FSchemaContinuousParameters Parameters,const FName Tag)
```

AST · строки 114–163

```
116 Вызывает check(Parameters.Num >= 0)
118 Объявляет — FContinuousData ElementData;
119 Записывает в ElementData.Num значение Parameters.Num
120 Записывает в ElementData.NormalizationOption значение Parameters.NormalizationOption
122 Если (Parameters.NormalizationOption == ENormalization::Manual)
124   Вызывает check(Parameters.Scales.Num() == Parameters.Num or Parameters.Scales.IsEmpty())
125   Вызывает check(Parameters.Offsets.Num() == Parameters.Num or Parameters.Offsets.IsEmpty())
127   Записывает в ElementData.NormalizationIndexOffset значение NormalizationScales.Num()
130   Если (Parameters.Scales.Num() == Parameters.Num)
132     Вызывает NormalizationScales.Append(Parameters.Scales.GetData(), Parameters.Scales.Num())
134   Иначе
136     Цикл — for (int32 i = 0; i < Parameters.Num; i++)
138       Вызывает NormalizationScales.Add(1.0f)
142   Если (Parameters.Offsets.Num() == Parameters.Num)
144     Вызывает NormalizationOffsets.Append(Parameters.Offsets.GetData(), Parameters.Offsets.Num())
146   Иначе
148     Цикл — for (int32 i = 0; i < Parameters.Num; i++)
150       Вызывает NormalizationOffsets.Add(0.0f)
155 Объявляет — const int32 Index = Types.Add(EType::Continuous);
156 Вызывает Tags.Add(Tag)
157 Вызывает ObservationVectorSizes.Add(Parameters.Num)
158 Вызывает EncodedVectorSizes.Add(Parameters.Num)
159 Вызывает ObservationDistributionVectorSizes.Add(Parameters.Num)
160 Вызывает TypeDataIndices.Add(ContinuousData.Add(ElementData))
162 Возвращает { Index, Generation }
```

<a id="sym-254605"></a>

## UE::Learning::Observation::FSchema::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 165 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateDiscreteExclusive(const FSchemaDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 165–178

```
167 Объявляет — FDiscreteExclusiveData ElementData;
168 Записывает в ElementData.Num значение Parameters.Num
170 Объявляет — const int32 Index = Types.Add(EType::DiscreteExclusive);
171 Вызывает Tags.Add(Tag)
172 Вызывает ObservationVectorSizes.Add(Parameters.Num)
173 Вызывает EncodedVectorSizes.Add(Parameters.Num)
174 Вызывает ObservationDistributionVectorSizes.Add(Parameters.Num)
175 Вызывает TypeDataIndices.Add(DiscreteExclusiveData.Add(ElementData))
177 Возвращает { Index, Generation }
```

<a id="sym-254606"></a>

## UE::Learning::Observation::FSchema::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 180 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateDiscreteInclusive(const FSchemaDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 180–193

```
182 Объявляет — FDiscreteInclusiveData ElementData;
183 Записывает в ElementData.Num значение Parameters.Num
185 Объявляет — const int32 Index = Types.Add(EType::DiscreteInclusive);
186 Вызывает Tags.Add(Tag)
187 Вызывает ObservationVectorSizes.Add(Parameters.Num)
188 Вызывает EncodedVectorSizes.Add(Parameters.Num)
189 Вызывает ObservationDistributionVectorSizes.Add(Parameters.Num)
190 Вызывает TypeDataIndices.Add(DiscreteInclusiveData.Add(ElementData))
192 Возвращает { Index, Generation }
```

<a id="sym-254607"></a>

## UE::Learning::Observation::FSchema::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 195 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateNamedDiscreteExclusive(const FSchemaNamedDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 195–214

```
197 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
199 Объявляет — FNamedDiscreteExclusiveData ElementData;
200 Записывает в ElementData.Num значение Parameters.ElementNames.Num()
201 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
203 Вызывает SubElementNames.Append(Parameters.ElementNames)
204 Цикл — for (int32 Idx = 0; Idx < ElementData.Num; Idx++)
204   Вызывает SubElementObjects.Add(FSchemaElement())
206 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteExclusive);
207 Вызывает Tags.Add(Tag)
208 Вызывает ObservationVectorSizes.Add(Parameters.ElementNames.Num())
209 Вызывает EncodedVectorSizes.Add(Parameters.ElementNames.Num())
210 Вызывает ObservationDistributionVectorSizes.Add(Parameters.ElementNames.Num())
211 Вызывает TypeDataIndices.Add(NamedDiscreteExclusiveData.Add(ElementData))
213 Возвращает { Index, Generation }
```

<a id="sym-254608"></a>

## UE::Learning::Observation::FSchema::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 216 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateNamedDiscreteInclusive(const FSchemaNamedDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 216–235

```
218 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
220 Объявляет — FNamedDiscreteInclusiveData ElementData;
221 Записывает в ElementData.Num значение Parameters.ElementNames.Num()
222 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
224 Вызывает SubElementNames.Append(Parameters.ElementNames)
225 Цикл — for (int32 Idx = 0; Idx < ElementData.Num; Idx++)
225   Вызывает SubElementObjects.Add(FSchemaElement())
227 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteInclusive);
228 Вызывает Tags.Add(Tag)
229 Вызывает ObservationVectorSizes.Add(Parameters.ElementNames.Num())
230 Вызывает EncodedVectorSizes.Add(Parameters.ElementNames.Num())
231 Вызывает ObservationDistributionVectorSizes.Add(Parameters.ElementNames.Num())
232 Вызывает TypeDataIndices.Add(NamedDiscreteInclusiveData.Add(ElementData))
234 Возвращает { Index, Generation }
```

<a id="sym-254609"></a>

## UE::Learning::Observation::FSchema::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 237 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateAnd(const FSchemaAndParameters Parameters,const FName Tag)
```

AST · строки 237–258

```
239 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
240 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
241 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
243 Объявляет — FAndData ElementData;
244 Записывает в ElementData.Num значение Parameters.Elements.Num()
245 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
247 Вызывает SubElementNames.Append(Parameters.ElementNames)
248 Вызывает SubElementObjects.Append(Parameters.Elements)
250 Объявляет — const int32 Index = Types.Add(EType::And);
251 Вызывает Tags.Add(Tag)
252 Вызывает ObservationVectorSizes.Add(Private::GetTotalObservationVectorSize(*this, Parameters.Elements))
253 Вызывает EncodedVectorSizes.Add(Private::GetTotalEncodedObservationVectorSize(*this, Parameters.Elements))
254 Вызывает ObservationDistributionVectorSizes.Add(Private::GetTotalObservationDistributionVectorSize(*this, Parameters.Elements))
255 Вызывает TypeDataIndices.Add(AndData.Add(ElementData))
257 Возвращает { Index, Generation }
```

<a id="sym-254610"></a>

## UE::Learning::Observation::FSchema::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 260 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateOrExclusive(const FSchemaOrExclusiveParameters Parameters,const FName Tag)
```

AST · строки 260–282

```
262 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
263 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
264 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
266 Объявляет — FOrExclusiveData ElementData;
267 Записывает в ElementData.Num значение Parameters.Elements.Num()
268 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
269 Записывает в ElementData.EncodingSize значение Parameters.EncodingSize
271 Вызывает SubElementNames.Append(Parameters.ElementNames)
272 Вызывает SubElementObjects.Append(Parameters.Elements)
274 Объявляет — const int32 Index = Types.Add(EType::OrExclusive);
275 Вызывает Tags.Add(Tag)
276 Вызывает ObservationVectorSizes.Add(Private::GetMaxObservationVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
277 Вызывает EncodedVectorSizes.Add(Parameters.EncodingSize + Parameters.Elements.Num())
278 Вызывает ObservationDistributionVectorSizes.Add(Private::GetTotalObservationDistributionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
279 Вызывает TypeDataIndices.Add(OrExclusiveData.Add(ElementData))
281 Возвращает { Index, Generation }
```

<a id="sym-254611"></a>

## UE::Learning::Observation::FSchema::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 284 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateOrInclusive(const FSchemaOrInclusiveParameters Parameters,const FName Tag)
```

AST · строки 284–308

```
286 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
287 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
288 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
290 Объявляет — FOrInclusiveData ElementData;
291 Записывает в ElementData.Num значение Parameters.Elements.Num()
292 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
293 Записывает в ElementData.AttentionEncodingSize значение Parameters.AttentionEncodingSize
294 Записывает в ElementData.AttentionHeadNum значение Parameters.AttentionHeadNum
295 Записывает в ElementData.ValueEncodingSize значение Parameters.ValueEncodingSize
297 Вызывает SubElementNames.Append(Parameters.ElementNames)
298 Вызывает SubElementObjects.Append(Parameters.Elements)
300 Объявляет — const int32 Index = Types.Add(EType::OrInclusive);
301 Вызывает Tags.Add(Tag)
302 Вызывает ObservationVectorSizes.Add(Private::GetTotalObservationVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
303 Вызывает EncodedVectorSizes.Add(Parameters.AttentionHeadNum * Parameters.ValueEncodingSize + Parameters.Elements.Num())
304 Вызывает ObservationDistributionVectorSizes.Add(Private::GetTotalObservationDistributionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
305 Вызывает TypeDataIndices.Add(OrInclusiveData.Add(ElementData))
307 Возвращает { Index, Generation }
```

<a id="sym-254612"></a>

## UE::Learning::Observation::FSchema::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 310 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateArray(const FSchemaArrayParameters Parameters,const FName Tag)
```

AST · строки 310–330

```
312 Вызывает check(Parameters.Num >= 0)
313 Вызывает check(IsValid(Parameters.Element))
315 Объявляет — FArrayData ElementData;
316 Записывает в ElementData.Num значение Parameters.Num
317 Записывает в ElementData.ElementIndex значение SubElementObjects.Num()
319 Вызывает SubElementNames.Add(NAME_None)
320 Вызывает SubElementObjects.Add(Parameters.Element)
322 Объявляет — const int32 Index = Types.Add(EType::Array);
323 Вызывает Tags.Add(Tag)
324 Вызывает ObservationVectorSizes.Add(GetObservationVectorSize(Parameters.Element) * Parameters.Num)
325 Вызывает EncodedVectorSizes.Add(GetEncodedVectorSize(Parameters.Element) * Parameters.Num)
326 Вызывает ObservationDistributionVectorSizes.Add(GetObservationDistributionVectorSize(Parameters.Element) * Parameters.Num)
327 Вызывает TypeDataIndices.Add(ArrayData.Add(ElementData))
329 Возвращает { Index, Generation }
```

<a id="sym-254613"></a>

## UE::Learning::Observation::FSchema::CreateSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 332 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateSet(const FSchemaSetParameters Parameters,const FName Tag)
```

AST · строки 332–354

```
334 Вызывает check(IsValid(Parameters.Element))
336 Объявляет — FSetData ElementData;
337 Записывает в ElementData.MaxNum значение Parameters.MaxNum
338 Записывает в ElementData.ElementIndex значение SubElementObjects.Num()
339 Записывает в ElementData.AttentionEncodingSize значение Parameters.AttentionEncodingSize
340 Записывает в ElementData.AttentionHeadNum значение Parameters.AttentionHeadNum
341 Записывает в ElementData.ValueEncodingSize значение Parameters.ValueEncodingSize
343 Вызывает SubElementNames.Add(NAME_None)
344 Вызывает SubElementObjects.Add(Parameters.Element)
346 Объявляет — const int32 Index = Types.Add(EType::Set);
347 Вызывает Tags.Add(Tag)
348 Вызывает ObservationVectorSizes.Add(GetObservationVectorSize(Parameters.Element) * Parameters.MaxNum + Parameters.MaxNum)
349 Вызывает EncodedVectorSizes.Add(Parameters.ValueEncodingSize * Parameters.AttentionHeadNum + 1)
350 Вызывает ObservationDistributionVectorSizes.Add(GetObservationDistributionVectorSize(Parameters.Element))
351 Вызывает TypeDataIndices.Add(SetData.Add(ElementData))
353 Возвращает { Index, Generation }
```

<a id="sym-254614"></a>

## UE::Learning::Observation::FSchema::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 356 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateEncoding(const FSchemaEncodingParameters Parameters,const FName Tag)
```

AST · строки 356–377

```
358 Вызывает check(IsValid(Parameters.Element))
360 Объявляет — FEncodingData ElementData;
361 Записывает в ElementData.ElementIndex значение SubElementObjects.Num()
362 Записывает в ElementData.EncodingSize значение Parameters.EncodingSize
363 Записывает в ElementData.LayerNum значение Parameters.LayerNum
364 Записывает в ElementData.ActivationFunction значение Parameters.ActivationFunction
366 Вызывает SubElementNames.Add(NAME_None)
367 Вызывает SubElementObjects.Add(Parameters.Element)
369 Объявляет — const int32 Index = Types.Add(EType::Encoding);
370 Вызывает Tags.Add(Tag)
371 Вызывает ObservationVectorSizes.Add(GetObservationVectorSize(Parameters.Element))
372 Вызывает EncodedVectorSizes.Add(Parameters.EncodingSize)
373 Вызывает ObservationDistributionVectorSizes.Add(GetObservationDistributionVectorSize(Parameters.Element))
374 Вызывает TypeDataIndices.Add(EncodingData.Add(ElementData))
376 Возвращает { Index, Generation }
```

<a id="sym-254615"></a>

## UE::Learning::Observation::FSchema::CreateConv1d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 379 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateConv1d(const FSchemaConv1dParameters Parameters,const FName Tag)
```

AST · строки 379–405

```
381 Объявляет — FConv1dData ElementData;
382 Записывает в ElementData.ElementIndex значение SubElementObjects.Num()
383 Записывает в ElementData.InputLength значение Parameters.InputLength
384 Записывает в ElementData.InChannels значение Parameters.InChannels
385 Записывает в ElementData.OutChannels значение Parameters.OutChannels
386 Записывает в ElementData.KernelSize значение Parameters.KernelSize
387 Записывает в ElementData.Padding значение Parameters.Padding
388 Записывает в ElementData.PaddingMode значение Parameters.PaddingMode
389 Записывает в ElementData.ActivationFunction значение Parameters.ActivationFunction
391 Вызывает SubElementNames.Add(NAME_None)
392 Вызывает SubElementObjects.Add(Parameters.Element)
394 Объявляет — const int32 Index = Types.Add(EType::Conv1d);
395 Вызывает Tags.Add(Tag)
397 Вызывает ObservationVectorSizes.Add(GetObservationVectorSize(Parameters.Element))
398 Объявляет — const int32 OutputLength = Parameters.InputLength + 2 * Parameters.Padding - Parameters.KernelSize + 1;
399 Вызывает EncodedVectorSizes.Add(OutputLength * Parameters.OutChannels)
400 Вызывает ObservationDistributionVectorSizes.Add(GetObservationDistributionVectorSize(Parameters.Element))
402 Вызывает TypeDataIndices.Add(Conv1dData.Add(ElementData))
404 Возвращает { Index, Generation }
```

<a id="sym-254616"></a>

## UE::Learning::Observation::FSchema::CreateConv2d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 407 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateConv2d(const FSchemaConv2dParameters Parameters,const FName Tag)
```

AST · строки 407–436

```
409 Объявляет — FConv2dData ElementData;
410 Записывает в ElementData.ElementIndex значение SubElementObjects.Num()
411 Записывает в ElementData.InputHeight значение Parameters.InputHeight
412 Записывает в ElementData.InputWidth значение Parameters.InputWidth
413 Записывает в ElementData.InChannels значение Parameters.InChannels
414 Записывает в ElementData.OutChannels значение Parameters.OutChannels
415 Записывает в ElementData.KernelSize значение Parameters.KernelSize
416 Записывает в ElementData.Stride значение Parameters.Stride
417 Записывает в ElementData.Padding значение Parameters.Padding
418 Записывает в ElementData.PaddingMode значение Parameters.PaddingMode
419 Записывает в ElementData.ActivationFunction значение Parameters.ActivationFunction
421 Вызывает SubElementNames.Add(NAME_None)
422 Вызывает SubElementObjects.Add(Parameters.Element)
424 Объявляет — const int32 Index = Types.Add(EType::Conv2d);
425 Вызывает Tags.Add(Tag)
427 Вызывает ObservationVectorSizes.Add(GetObservationVectorSize(Parameters.Element))
428 Объявляет — const int32 OutputHeight = (Parameters.InputHeight + 2 * Parameters.Padding - Parameters.KernelSize) / Parameters.Stride + 1;
429 Объявляет — const int32 OutputWidth = (Parameters.InputWidth + 2 * Parameters.Padding - Parameters.KernelSize) / Parameters.Stride + 1;
430 Вызывает EncodedVectorSizes.Add(OutputHeight * OutputWidth * Parameters.OutChannels)
431 Вызывает ObservationDistributionVectorSizes.Add(GetObservationDistributionVectorSize(Parameters.Element))
433 Вызывает TypeDataIndices.Add(Conv2dData.Add(ElementData))
435 Возвращает { Index, Generation }
```

<a id="sym-254617"></a>

## UE::Learning::Observation::FSchema::CreateSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 438 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateSparse(const FSchemaSparseParameters Parameters,const FName Tag)
```

AST · строки 438–451

```
440 Объявляет — FSparseData ElementData;
441 Записывает в ElementData.Num значение Parameters.Num
443 Объявляет — const int32 Index = Types.Add(EType::Sparse);
444 Вызывает Tags.Add(Tag)
445 Вызывает ObservationVectorSizes.Add(Parameters.Num)
446 Вызывает EncodedVectorSizes.Add(Parameters.Num)
447 Вызывает ObservationDistributionVectorSizes.Add(Parameters.Num)
448 Вызывает TypeDataIndices.Add(SparseData.Add(ElementData))
450 Возвращает { Index, Generation }
```

<a id="sym-254618"></a>

## UE::Learning::Observation::FSchema::CreateNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 453 · function

```
FSchemaElement UE::Learning::Observation::FSchema::CreateNamedSparse(const FSchemaNamedSparseParameters Parameters,const FName Tag)
```

AST · строки 453–472

```
455 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
457 Объявляет — FNamedSparseData ElementData;
458 Записывает в ElementData.Num значение Parameters.ElementNames.Num()
459 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
461 Вызывает SubElementNames.Append(Parameters.ElementNames)
462 Цикл — for (int32 Idx = 0; Idx < ElementData.Num; Idx++)
462   Вызывает SubElementObjects.Add(FSchemaElement())
464 Объявляет — const int32 Index = Types.Add(EType::NamedSparse);
465 Вызывает Tags.Add(Tag)
466 Вызывает ObservationVectorSizes.Add(Parameters.ElementNames.Num())
467 Вызывает EncodedVectorSizes.Add(Parameters.ElementNames.Num())
468 Вызывает ObservationDistributionVectorSizes.Add(Parameters.ElementNames.Num())
469 Вызывает TypeDataIndices.Add(NamedSparseData.Add(ElementData))
471 Возвращает { Index, Generation }
```

<a id="sym-254619"></a>

## UE::Learning::Observation::FSchema::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 474 · function

```
bool UE::Learning::Observation::FSchema::IsValid(const FSchemaElement Element) const
```

AST · строки 474–477

```
476 Возвращает Element.Generation == Generation && Element.Index != INDEX_NONE
```

<a id="sym-254620"></a>

## UE::Learning::Observation::FSchema::GetType

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 479 · function

```
EType UE::Learning::Observation::FSchema::GetType(const FSchemaElement Element) const
```

AST · строки 479–483

```
481 Вызывает check(IsValid(Element))
482 Возвращает Types[Element.Index]
```

<a id="sym-254621"></a>

## UE::Learning::Observation::FSchema::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 485 · function

```
FName UE::Learning::Observation::FSchema::GetTag(const FSchemaElement Element) const
```

AST · строки 485–489

```
487 Вызывает check(IsValid(Element))
488 Возвращает Tags[Element.Index]
```

<a id="sym-254622"></a>

## UE::Learning::Observation::FSchema::GetObservationVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 491 · function

```
int32 UE::Learning::Observation::FSchema::GetObservationVectorSize(const FSchemaElement Element) const
```

AST · строки 491–495

```
493 Вызывает check(IsValid(Element))
494 Возвращает ObservationVectorSizes[Element.Index]
```

<a id="sym-254623"></a>

## UE::Learning::Observation::FSchema::GetEncodedVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 497 · function

```
int32 UE::Learning::Observation::FSchema::GetEncodedVectorSize(const FSchemaElement Element) const
```

AST · строки 497–501

```
499 Вызывает check(IsValid(Element))
500 Возвращает EncodedVectorSizes[Element.Index]
```

<a id="sym-254624"></a>

## UE::Learning::Observation::FSchema::GetObservationDistributionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 503 · function

```
int32 UE::Learning::Observation::FSchema::GetObservationDistributionVectorSize(const FSchemaElement Element) const
```

AST · строки 503–507

```
505 Вызывает check(IsValid(Element))
506 Возвращает ObservationDistributionVectorSizes[Element.Index]
```

<a id="sym-254625"></a>

## UE::Learning::Observation::FSchema::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 509 · function

```
FSchemaContinuousParameters UE::Learning::Observation::FSchema::GetContinuous(const FSchemaElement Element) const
```

AST · строки 509–525

```
511 Вызывает check(IsValid(Element) && GetType(Element) == EType::Continuous)
512 Объявляет — const FContinuousData& ElementData = ContinuousData[TypeDataIndices[Element.Index]];
514 Объявляет — FSchemaContinuousParameters Parameters;
515 Записывает в Parameters.Num значение ElementData.Num
516 Записывает в Parameters.NormalizationOption значение ElementData.NormalizationOption
518 Если (Parameters.NormalizationOption == ENormalization::Manual)
520   Записывает в Parameters.Scales значение TArrayView<const float>(NormalizationScales.GetData() + ElementData.NormalizationIndexOffset, ElementData.Num)
521   Записывает в Parameters.Offsets значение TArrayView<const float>(NormalizationOffsets.GetData() + ElementData.NormalizationIndexOffset, ElementData.Num)
524 Возвращает Parameters
```

<a id="sym-254626"></a>

## UE::Learning::Observation::FSchema::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 527 · function

```
FSchemaDiscreteExclusiveParameters UE::Learning::Observation::FSchema::GetDiscreteExclusive(const FSchemaElement Element) const
```

AST · строки 527–535

```
529 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteExclusive)
530 Объявляет — const FDiscreteExclusiveData& ElementData = DiscreteExclusiveData[TypeDataIndices[Element.Index]];
532 Объявляет — FSchemaDiscreteExclusiveParameters Parameters;
533 Записывает в Parameters.Num значение ElementData.Num
534 Возвращает Parameters
```

<a id="sym-254627"></a>

## UE::Learning::Observation::FSchema::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 537 · function

```
FSchemaDiscreteInclusiveParameters UE::Learning::Observation::FSchema::GetDiscreteInclusive(const FSchemaElement Element) const
```

AST · строки 537–545

```
539 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteInclusive)
540 Объявляет — const FDiscreteInclusiveData& ElementData = DiscreteInclusiveData[TypeDataIndices[Element.Index]];
542 Объявляет — FSchemaDiscreteInclusiveParameters Parameters;
543 Записывает в Parameters.Num значение ElementData.Num
544 Возвращает Parameters
```

<a id="sym-254628"></a>

## UE::Learning::Observation::FSchema::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 547 · function

```
FSchemaNamedDiscreteExclusiveParameters UE::Learning::Observation::FSchema::GetNamedDiscreteExclusive(const FSchemaElement Element) const
```

AST · строки 547–555

```
549 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteExclusive)
550 Объявляет — const FNamedDiscreteExclusiveData& ElementData = NamedDiscreteExclusiveData[TypeDataIndices[Element.Index]];
552 Объявляет — FSchemaNamedDiscreteExclusiveParameters Parameters;
553 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
554 Возвращает Parameters
```

<a id="sym-254629"></a>

## UE::Learning::Observation::FSchema::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 557 · function

```
FSchemaNamedDiscreteInclusiveParameters UE::Learning::Observation::FSchema::GetNamedDiscreteInclusive(const FSchemaElement Element) const
```

AST · строки 557–565

```
559 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteInclusive)
560 Объявляет — const FNamedDiscreteInclusiveData& ElementData = NamedDiscreteInclusiveData[TypeDataIndices[Element.Index]];
562 Объявляет — FSchemaNamedDiscreteInclusiveParameters Parameters;
563 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
564 Возвращает Parameters
```

<a id="sym-254630"></a>

## UE::Learning::Observation::FSchema::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 567 · function

```
FSchemaAndParameters UE::Learning::Observation::FSchema::GetAnd(const FSchemaElement Element) const
```

AST · строки 567–576

```
569 Вызывает check(IsValid(Element) && GetType(Element) == EType::And)
570 Объявляет — const FAndData& ElementData = AndData[TypeDataIndices[Element.Index]];
572 Объявляет — FSchemaAndParameters Parameters;
573 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
574 Записывает в Parameters.Elements значение TArrayView<const FSchemaElement>(SubElementObjects.GetData() + ElementData.ElementsOffset, ElementData.Num)
575 Возвращает Parameters
```

<a id="sym-254631"></a>

## UE::Learning::Observation::FSchema::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 578 · function

```
FSchemaOrExclusiveParameters UE::Learning::Observation::FSchema::GetOrExclusive(const FSchemaElement Element) const
```

AST · строки 578–588

```
580 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrExclusive)
581 Объявляет — const FOrExclusiveData& ElementData = OrExclusiveData[TypeDataIndices[Element.Index]];
583 Объявляет — FSchemaOrExclusiveParameters Parameters;
584 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
585 Записывает в Parameters.Elements значение TArrayView<const FSchemaElement>(SubElementObjects.GetData() + ElementData.ElementsOffset, ElementData.Num)
586 Записывает в Parameters.EncodingSize значение ElementData.EncodingSize
587 Возвращает Parameters
```

<a id="sym-254632"></a>

## UE::Learning::Observation::FSchema::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 590 · function

```
FSchemaOrInclusiveParameters UE::Learning::Observation::FSchema::GetOrInclusive(const FSchemaElement Element) const
```

AST · строки 590–602

```
592 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrInclusive)
593 Объявляет — const FOrInclusiveData& ElementData = OrInclusiveData[TypeDataIndices[Element.Index]];
595 Объявляет — FSchemaOrInclusiveParameters Parameters;
596 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
597 Записывает в Parameters.Elements значение TArrayView<const FSchemaElement>(SubElementObjects.GetData() + ElementData.ElementsOffset, ElementData.Num)
598 Записывает в Parameters.AttentionEncodingSize значение ElementData.AttentionEncodingSize
599 Записывает в Parameters.AttentionHeadNum значение ElementData.AttentionHeadNum
600 Записывает в Parameters.ValueEncodingSize значение ElementData.ValueEncodingSize
601 Возвращает Parameters
```

<a id="sym-254633"></a>

## UE::Learning::Observation::FSchema::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 604 · function

```
FSchemaArrayParameters UE::Learning::Observation::FSchema::GetArray(const FSchemaElement Element) const
```

AST · строки 604–613

```
606 Вызывает check(IsValid(Element) && GetType(Element) == EType::Array)
607 Объявляет — const FArrayData& ElementData = ArrayData[TypeDataIndices[Element.Index]];
609 Объявляет — FSchemaArrayParameters Parameters;
610 Записывает в Parameters.Num значение ElementData.Num
611 Записывает в Parameters.Element значение SubElementObjects[ElementData.ElementIndex]
612 Возвращает Parameters
```

<a id="sym-254634"></a>

## UE::Learning::Observation::FSchema::GetSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 615 · function

```
FSchemaSetParameters UE::Learning::Observation::FSchema::GetSet(const FSchemaElement Element) const
```

AST · строки 615–627

```
617 Вызывает check(IsValid(Element) && GetType(Element) == EType::Set)
618 Объявляет — const FSetData& ElementData = SetData[TypeDataIndices[Element.Index]];
620 Объявляет — FSchemaSetParameters Parameters;
621 Записывает в Parameters.MaxNum значение ElementData.MaxNum
622 Записывает в Parameters.Element значение SubElementObjects[ElementData.ElementIndex]
623 Записывает в Parameters.AttentionEncodingSize значение ElementData.AttentionEncodingSize
624 Записывает в Parameters.AttentionHeadNum значение ElementData.AttentionHeadNum
625 Записывает в Parameters.ValueEncodingSize значение ElementData.ValueEncodingSize
626 Возвращает Parameters
```

<a id="sym-254635"></a>

## UE::Learning::Observation::FSchema::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 629 · function

```
FSchemaEncodingParameters UE::Learning::Observation::FSchema::GetEncoding(const FSchemaElement Element) const
```

AST · строки 629–640

```
631 Вызывает check(IsValid(Element) && GetType(Element) == EType::Encoding)
632 Объявляет — const FEncodingData& ElementData = EncodingData[TypeDataIndices[Element.Index]];
634 Объявляет — FSchemaEncodingParameters Parameters;
635 Записывает в Parameters.Element значение SubElementObjects[ElementData.ElementIndex]
636 Записывает в Parameters.EncodingSize значение ElementData.EncodingSize
637 Записывает в Parameters.LayerNum значение ElementData.LayerNum
638 Записывает в Parameters.ActivationFunction значение ElementData.ActivationFunction
639 Возвращает Parameters
```

<a id="sym-254636"></a>

## UE::Learning::Observation::FSchema::GetConv1d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 642 · function

```
FSchemaConv1dParameters UE::Learning::Observation::FSchema::GetConv1d(const FSchemaElement Element) const
```

AST · строки 642–657

```
644 Вызывает check(IsValid(Element) && GetType(Element) == EType::Conv1d)
645 Объявляет — const FConv1dData& ElementData = Conv1dData[TypeDataIndices[Element.Index]];
647 Объявляет — FSchemaConv1dParameters Parameters;
648 Записывает в Parameters.Element значение SubElementObjects[ElementData.ElementIndex]
649 Записывает в Parameters.InputLength значение ElementData.InputLength
650 Записывает в Parameters.InChannels значение ElementData.InChannels
651 Записывает в Parameters.OutChannels значение ElementData.OutChannels
652 Записывает в Parameters.KernelSize значение ElementData.KernelSize
653 Записывает в Parameters.Padding значение ElementData.Padding
654 Записывает в Parameters.PaddingMode значение ElementData.PaddingMode
655 Записывает в Parameters.ActivationFunction значение ElementData.ActivationFunction
656 Возвращает Parameters
```

<a id="sym-254637"></a>

## UE::Learning::Observation::FSchema::GetConv2d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 659 · function

```
FSchemaConv2dParameters UE::Learning::Observation::FSchema::GetConv2d(const FSchemaElement Element) const
```

AST · строки 659–676

```
661 Вызывает check(IsValid(Element) && GetType(Element) == EType::Conv2d)
662 Объявляет — const FConv2dData& ElementData = Conv2dData[TypeDataIndices[Element.Index]];
664 Объявляет — FSchemaConv2dParameters Parameters;
665 Записывает в Parameters.Element значение SubElementObjects[ElementData.ElementIndex]
666 Записывает в Parameters.InputHeight значение ElementData.InputHeight
667 Записывает в Parameters.InputWidth значение ElementData.InputWidth
668 Записывает в Parameters.InChannels значение ElementData.InChannels
669 Записывает в Parameters.OutChannels значение ElementData.OutChannels
670 Записывает в Parameters.KernelSize значение ElementData.KernelSize
671 Записывает в Parameters.Stride значение ElementData.Stride
672 Записывает в Parameters.Padding значение ElementData.Padding
673 Записывает в Parameters.PaddingMode значение ElementData.PaddingMode
674 Записывает в Parameters.ActivationFunction значение ElementData.ActivationFunction
675 Возвращает Parameters
```

<a id="sym-254638"></a>

## UE::Learning::Observation::FSchema::GetSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 678 · function

```
FSchemaSparseParameters UE::Learning::Observation::FSchema::GetSparse(const FSchemaElement Element) const
```

AST · строки 678–686

```
680 Вызывает check(IsValid(Element) && GetType(Element) == EType::Sparse)
681 Объявляет — const FSparseData& ElementData = SparseData[TypeDataIndices[Element.Index]];
683 Объявляет — FSchemaSparseParameters Parameters;
684 Записывает в Parameters.Num значение ElementData.Num
685 Возвращает Parameters
```

<a id="sym-254639"></a>

## UE::Learning::Observation::FSchema::GetNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 688 · function

```
FSchemaNamedSparseParameters UE::Learning::Observation::FSchema::GetNamedSparse(const FSchemaElement Element) const
```

AST · строки 688–696

```
690 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedSparse)
691 Объявляет — const FNamedSparseData& ElementData = NamedSparseData[TypeDataIndices[Element.Index]];
693 Объявляет — FSchemaNamedSparseParameters Parameters;
694 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
695 Возвращает Parameters
```

<a id="sym-254640"></a>

## UE::Learning::Observation::FSchema::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 698 · function

```
void UE::Learning::Observation::FSchema::SetGeneration(const uint32 InGeneration)
```

Выполняет присваивание Generation из InGeneration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 698–701

```
700 Записывает в Generation значение InGeneration
```

<a id="sym-254641"></a>

## UE::Learning::Observation::FSchema::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 703 · function

```
uint32 UE::Learning::Observation::FSchema::GetGeneration() const
```

AST · строки 703–706

```
705 Возвращает Generation
```

<a id="sym-254642"></a>

## UE::Learning::Observation::FSchema::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 708 · function

```
void UE::Learning::Observation::FSchema::Empty()
```

AST · строки 708–740

```
710 Вызывает Types.Empty()
711 Вызывает Tags.Empty()
712 Вызывает ObservationVectorSizes.Empty()
713 Вызывает EncodedVectorSizes.Empty()
714 Вызывает ObservationDistributionVectorSizes.Empty()
715 Вызывает TypeDataIndices.Empty()
717 Вызывает ContinuousData.Empty()
718 Вызывает DiscreteExclusiveData.Empty()
719 Вызывает DiscreteInclusiveData.Empty()
720 Вызывает NamedDiscreteExclusiveData.Empty()
721 Вызывает NamedDiscreteInclusiveData.Empty()
722 Вызывает AndData.Empty()
723 Вызывает OrExclusiveData.Empty()
724 Вызывает OrInclusiveData.Empty()
725 Вызывает ArrayData.Empty()
726 Вызывает SetData.Empty()
727 Вызывает EncodingData.Empty()
728 Вызывает Conv1dData.Empty()
729 Вызывает Conv2dData.Empty()
730 Вызывает SparseData.Empty()
731 Вызывает NamedSparseData.Empty()
733 Вызывает SubElementNames.Empty()
734 Вызывает SubElementObjects.Empty()
736 Вызывает NormalizationScales.Empty()
737 Вызывает NormalizationOffsets.Empty()
739 Операция — Generation++
```

<a id="sym-254643"></a>

## UE::Learning::Observation::FSchema::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 742 · function

```
bool UE::Learning::Observation::FSchema::IsEmpty() const
```

Возвращает результат Types.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает Types.IsEmpty()
```

<a id="sym-254644"></a>

## UE::Learning::Observation::FSchema::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 747 · function

```
void UE::Learning::Observation::FSchema::Reset()
```

AST · строки 747–779

```
749 Вызывает Types.Reset()
750 Вызывает Tags.Reset()
751 Вызывает ObservationVectorSizes.Reset()
752 Вызывает EncodedVectorSizes.Reset()
753 Вызывает ObservationDistributionVectorSizes.Reset()
754 Вызывает TypeDataIndices.Reset()
756 Вызывает ContinuousData.Reset()
757 Вызывает DiscreteExclusiveData.Reset()
758 Вызывает DiscreteInclusiveData.Reset()
759 Вызывает NamedDiscreteExclusiveData.Reset()
760 Вызывает NamedDiscreteInclusiveData.Reset()
761 Вызывает AndData.Reset()
762 Вызывает OrExclusiveData.Reset()
763 Вызывает OrInclusiveData.Reset()
764 Вызывает ArrayData.Reset()
765 Вызывает SetData.Reset()
766 Вызывает EncodingData.Reset()
767 Вызывает Conv1dData.Reset()
768 Вызывает Conv2dData.Reset()
769 Вызывает SparseData.Reset()
770 Вызывает NamedSparseData.Reset()
772 Вызывает SubElementNames.Reset()
773 Вызывает SubElementObjects.Reset()
775 Вызывает NormalizationScales.Reset()
776 Вызывает NormalizationOffsets.Reset()
778 Операция — Generation++
```

<a id="sym-254645"></a>

## UE::Learning::Observation::FSchema::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 781 · function

```
bool UE::Learning::Observation::FSchema::Serialize(FArchive & Ar)
```

AST · строки 781–879

```
783 Объявляет — static constexpr int32 Magic = 0x7db41964;
784 Объявляет — static constexpr int32 Version = 2;
786 Объявляет — int32 LoadMagic = 0;
787 Объявляет — int32 LoadVersion = Version;
789 Если (Ar.IsLoading())
791   Объявляет — int64 Offset = Ar.Tell();
792   Операция — Ar << LoadMagic
793   Если (!ensure(LoadMagic == Magic))
793     Вызывает Ar.Seek(Offset)
793     Вызывает Empty()
793     Возвращает false
794   Операция — Ar << LoadVersion
796   Если (LoadVersion > Version)
796     Вызывает Ar.Seek(Offset)
796     Вызывает Empty()
796     Возвращает false
798 Иначе
800   Объявляет — int32 SaveMagic = Magic;
801   Объявляет — int32 SaveVersion = Version;
802   Операция — Ar << SaveMagic
803   Операция — Ar << SaveVersion
806 Операция — Ar << Generation
808 Операция — Ar << Types
809 Операция — Ar << Tags
810 Операция — Ar << ObservationVectorSizes
811 Операция — Ar << EncodedVectorSizes
812 Операция — Ar << ObservationDistributionVectorSizes
813 Операция — Ar << TypeDataIndices
815 Если (LoadVersion == 0)
817   Объявляет — TArray<Private::FContinuousDataDeprecated> DeprecatedContinuousData;
818   Вызывает Private::ArraySerializeRaw(Ar, DeprecatedContinuousData)
820   Объявляет — int32 TotalSize = 0;
821   Перебор — for (const Private::FContinuousDataDeprecated& DeprecatedData : DeprecatedContinuousData)
823     Обновляет TotalSize операцией += с DeprecatedData.Num
826   Вызывает ContinuousData.Reserve(DeprecatedContinuousData.Num())
827   Вызывает NormalizationScales.Reserve(TotalSize)
828   Вызывает NormalizationOffsets.Reserve(TotalSize)
830   Перебор — for (const Private::FContinuousDataDeprecated& DeprecatedData : DeprecatedContinuousData)
832     Объявляет — FContinuousData CurrentData;
833     Записывает в CurrentData.Num значение DeprecatedData.Num
834     Записывает в CurrentData.NormalizationOption значение ENormalization::Manual
835     Записывает в CurrentData.NormalizationIndexOffset значение NormalizationScales.Num()
836     Вызывает ContinuousData.Add(CurrentData)
838     Цикл — for (int32 Idx = 0; Idx < DeprecatedData.Num; Idx++)
840       Вызывает NormalizationScales.Add(DeprecatedData.Scale)
841       Вызывает NormalizationOffsets.Add(0.0f)
845 Иначе
847   Вызывает Private::ArraySerializeRaw(Ar, ContinuousData)
850 Вызывает Private::ArraySerializeRaw(Ar, DiscreteExclusiveData)
851 Вызывает Private::ArraySerializeRaw(Ar, DiscreteInclusiveData)
852 Вызывает Private::ArraySerializeRaw(Ar, NamedDiscreteExclusiveData)
853 Вызывает Private::ArraySerializeRaw(Ar, NamedDiscreteInclusiveData)
854 Вызывает Private::ArraySerializeRaw(Ar, AndData)
855 Вызывает Private::ArraySerializeRaw(Ar, OrExclusiveData)
856 Вызывает Private::ArraySerializeRaw(Ar, OrInclusiveData)
857 Вызывает Private::ArraySerializeRaw(Ar, ArrayData)
858 Вызывает Private::ArraySerializeRaw(Ar, SetData)
859 Вызывает Private::ArraySerializeRaw(Ar, EncodingData)
860 Вызывает Private::ArraySerializeRaw(Ar, Conv1dData)
861 Вызывает Private::ArraySerializeRaw(Ar, Conv2dData)
863 Если (LoadVersion > 1)
865   Вызывает Private::ArraySerializeRaw(Ar, SparseData)
866   Вызывает Private::ArraySerializeRaw(Ar, NamedSparseData)
869 Операция — Ar << SubElementNames
870 Операция — Ar << SubElementObjects
872 Если (LoadVersion > 0)
874   Вызывает Private::ArraySerializeRaw(Ar, NormalizationScales)
875   Вызывает Private::ArraySerializeRaw(Ar, NormalizationOffsets)
878 Возвращает true
```

<a id="sym-254646"></a>

## UE::Learning::Observation::FObject::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 881 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateNull(const FName Tag)
```

AST · строки 881–896

```
883 Объявляет — const int32 Index = Types.Add(EType::Null);
884 Вызывает Tags.Add(Tag)
886 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
887 Вызывает ContinuousDataNums.Add(0)
889 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
890 Вызывает DiscreteDataNums.Add(0)
892 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
893 Вызывает SubElementDataNums.Add(0)
895 Возвращает { Index, Generation }
```

<a id="sym-254647"></a>

## UE::Learning::Observation::FObject::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 898 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateContinuous(const FObjectContinuousParameters Parameters,const FName Tag)
```

AST · строки 898–915

```
900 Объявляет — const int32 Index = Types.Add(EType::Continuous);
901 Вызывает Tags.Add(Tag)
903 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
904 Вызывает ContinuousDataNums.Add(Parameters.Values.Num())
906 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
907 Вызывает DiscreteDataNums.Add(0)
909 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
910 Вызывает SubElementDataNums.Add(0)
912 Вызывает ContinuousValues.Append(Parameters.Values)
914 Возвращает { Index, Generation }
```

<a id="sym-254648"></a>

## UE::Learning::Observation::FObject::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 917 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateDiscreteExclusive(const FObjectDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 917–934

```
919 Объявляет — const int32 Index = Types.Add(EType::DiscreteExclusive);
920 Вызывает Tags.Add(Tag)
922 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
923 Вызывает ContinuousDataNums.Add(0)
925 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
926 Вызывает DiscreteDataNums.Add(1)
928 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
929 Вызывает SubElementDataNums.Add(0)
931 Вызывает DiscreteValues.Add(Parameters.DiscreteIndex)
933 Возвращает { Index, Generation }
```

<a id="sym-254649"></a>

## UE::Learning::Observation::FObject::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 936 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateDiscreteInclusive(const FObjectDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 936–953

```
938 Объявляет — const int32 Index = Types.Add(EType::DiscreteInclusive);
939 Вызывает Tags.Add(Tag)
941 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
942 Вызывает ContinuousDataNums.Add(0)
944 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
945 Вызывает DiscreteDataNums.Add(Parameters.DiscreteIndices.Num())
947 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
948 Вызывает SubElementDataNums.Add(0)
950 Вызывает DiscreteValues.Append(Parameters.DiscreteIndices)
952 Возвращает { Index, Generation }
```

<a id="sym-254650"></a>

## UE::Learning::Observation::FObject::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 955 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateNamedDiscreteExclusive(const FObjectNamedDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 955–973

```
957 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteExclusive);
958 Вызывает Tags.Add(Tag)
960 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
961 Вызывает ContinuousDataNums.Add(0)
963 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
964 Вызывает DiscreteDataNums.Add(0)
966 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
967 Вызывает SubElementDataNums.Add(1)
969 Вызывает SubElementNames.Add(Parameters.ElementName)
970 Вызывает SubElementObjects.Add(FObjectElement())
972 Возвращает { Index, Generation }
```

<a id="sym-254651"></a>

## UE::Learning::Observation::FObject::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 975 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateNamedDiscreteInclusive(const FObjectNamedDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 975–995

```
977 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
979 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteInclusive);
980 Вызывает Tags.Add(Tag)
982 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
983 Вызывает ContinuousDataNums.Add(0)
985 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
986 Вызывает DiscreteDataNums.Add(0)
988 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
989 Вызывает SubElementDataNums.Add(Parameters.ElementNames.Num())
991 Вызывает SubElementNames.Append(Parameters.ElementNames)
992 Цикл — for (int32 Idx = 0; Idx < Parameters.ElementNames.Num(); Idx++)
992   Вызывает SubElementObjects.Add(FObjectElement())
994 Возвращает { Index, Generation }
```

<a id="sym-254652"></a>

## UE::Learning::Observation::FObject::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 997 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateAnd(const FObjectAndParameters Parameters,const FName Tag)
```

AST · строки 997–1019

```
999 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
1000 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
1001 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1003 Объявляет — const int32 Index = Types.Add(EType::And);
1004 Вызывает Tags.Add(Tag)
1006 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1007 Вызывает ContinuousDataNums.Add(0)
1009 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1010 Вызывает DiscreteDataNums.Add(0)
1012 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1013 Вызывает SubElementDataNums.Add(Parameters.Elements.Num())
1015 Вызывает SubElementNames.Append(Parameters.ElementNames)
1016 Вызывает SubElementObjects.Append(Parameters.Elements)
1018 Возвращает { Index, Generation }
```

<a id="sym-254653"></a>

## UE::Learning::Observation::FObject::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1021 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateOrExclusive(const FObjectOrExclusiveParameters Parameters,const FName Tag)
```

AST · строки 1021–1041

```
1023 Вызывает check(IsValid(Parameters.Element))
1025 Объявляет — const int32 Index = Types.Add(EType::OrExclusive);
1026 Вызывает Tags.Add(Tag)
1028 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1029 Вызывает ContinuousDataNums.Add(0)
1031 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1032 Вызывает DiscreteDataNums.Add(0)
1034 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1035 Вызывает SubElementDataNums.Add(1)
1037 Вызывает SubElementNames.Add(Parameters.ElementName)
1038 Вызывает SubElementObjects.Add(Parameters.Element)
1040 Возвращает { Index, Generation }
```

<a id="sym-254654"></a>

## UE::Learning::Observation::FObject::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1043 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateOrInclusive(const FObjectOrInclusiveParameters Parameters,const FName Tag)
```

AST · строки 1043–1065

```
1045 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
1046 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
1047 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1049 Объявляет — const int32 Index = Types.Add(EType::OrInclusive);
1050 Вызывает Tags.Add(Tag)
1052 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1053 Вызывает ContinuousDataNums.Add(0)
1055 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1056 Вызывает DiscreteDataNums.Add(0)
1058 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1059 Вызывает SubElementDataNums.Add(Parameters.Elements.Num())
1061 Вызывает SubElementNames.Append(Parameters.ElementNames)
1062 Вызывает SubElementObjects.Append(Parameters.Elements)
1064 Возвращает { Index, Generation }
```

<a id="sym-254655"></a>

## UE::Learning::Observation::FObject::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1067 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateArray(const FObjectArrayParameters Parameters,const FName Tag)
```

AST · строки 1067–1090

```
1069 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1071 Объявляет — const int32 Index = Types.Add(EType::Array);
1072 Вызывает Tags.Add(Tag)
1074 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1075 Вызывает ContinuousDataNums.Add(0)
1077 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1078 Вызывает DiscreteDataNums.Add(0)
1080 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1081 Вызывает SubElementDataNums.Add(Parameters.Elements.Num())
1083 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
1085   Вызывает SubElementNames.Add(NAME_Name)
1087 Вызывает SubElementObjects.Append(Parameters.Elements)
1089 Возвращает { Index, Generation }
```

<a id="sym-254656"></a>

## UE::Learning::Observation::FObject::CreateSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1092 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateSet(const FObjectSetParameters Parameters,const FName Tag)
```

AST · строки 1092–1115

```
1094 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1096 Объявляет — const int32 Index = Types.Add(EType::Set);
1097 Вызывает Tags.Add(Tag)
1099 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1100 Вызывает ContinuousDataNums.Add(0)
1102 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1103 Вызывает DiscreteDataNums.Add(0)
1105 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1106 Вызывает SubElementDataNums.Add(Parameters.Elements.Num())
1108 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
1110   Вызывает SubElementNames.Add(NAME_Name)
1112 Вызывает SubElementObjects.Append(Parameters.Elements)
1114 Возвращает { Index, Generation }
```

<a id="sym-254657"></a>

## UE::Learning::Observation::FObject::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1117 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateEncoding(const FObjectEncodingParameters Parameters,const FName Tag)
```

AST · строки 1117–1137

```
1119 Вызывает check(IsValid(Parameters.Element))
1121 Объявляет — const int32 Index = Types.Add(EType::Encoding);
1122 Вызывает Tags.Add(Tag)
1124 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1125 Вызывает ContinuousDataNums.Add(0)
1127 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1128 Вызывает DiscreteDataNums.Add(0)
1130 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1131 Вызывает SubElementDataNums.Add(1)
1133 Вызывает SubElementNames.Add(NAME_Name)
1134 Вызывает SubElementObjects.Add(Parameters.Element)
1136 Возвращает { Index, Generation }
```

<a id="sym-254658"></a>

## UE::Learning::Observation::FObject::CreateConv1d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1139 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateConv1d(const FObjectConv1dParameters Parameters,const FName Tag)
```

AST · строки 1139–1159

```
1141 Вызывает check(IsValid(Parameters.Element))
1143 Объявляет — const int32 Index = Types.Add(EType::Conv1d);
1144 Вызывает Tags.Add(Tag)
1146 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1147 Вызывает ContinuousDataNums.Add(0)
1149 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1150 Вызывает DiscreteDataNums.Add(0)
1152 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1153 Вызывает SubElementDataNums.Add(1)
1155 Вызывает SubElementNames.Add(NAME_Name)
1156 Вызывает SubElementObjects.Add(Parameters.Element)
1158 Возвращает { Index, Generation }
```

<a id="sym-254659"></a>

## UE::Learning::Observation::FObject::CreateConv2d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1161 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateConv2d(const FObjectConv2dParameters Parameters,const FName Tag)
```

AST · строки 1161–1181

```
1163 Вызывает check(IsValid(Parameters.Element))
1165 Объявляет — const int32 Index = Types.Add(EType::Conv2d);
1166 Вызывает Tags.Add(Tag)
1168 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1169 Вызывает ContinuousDataNums.Add(0)
1171 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1172 Вызывает DiscreteDataNums.Add(0)
1174 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1175 Вызывает SubElementDataNums.Add(1)
1177 Вызывает SubElementNames.Add(NAME_Name)
1178 Вызывает SubElementObjects.Add(Parameters.Element)
1180 Возвращает { Index, Generation }
```

<a id="sym-254660"></a>

## UE::Learning::Observation::FObject::CreateSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1184 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateSparse(const FObjectSparseParameters Parameters,const FName Tag)
```

AST · строки 1184–1204

```
1186 Вызывает check(Parameters.DiscreteIndices.Num() == Parameters.Values.Num())
1188 Объявляет — const int32 Index = Types.Add(EType::Sparse);
1189 Вызывает Tags.Add(Tag)
1191 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1192 Вызывает ContinuousDataNums.Add(Parameters.Values.Num())
1194 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1195 Вызывает DiscreteDataNums.Add(Parameters.DiscreteIndices.Num())
1197 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1198 Вызывает SubElementDataNums.Add(0)
1200 Вызывает DiscreteValues.Append(Parameters.DiscreteIndices)
1201 Вызывает ContinuousValues.Append(Parameters.Values)
1203 Возвращает { Index, Generation }
```

<a id="sym-254661"></a>

## UE::Learning::Observation::FObject::CreateNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1206 · function

```
FObjectElement UE::Learning::Observation::FObject::CreateNamedSparse(const FObjectNamedSparseParameters Parameters,const FName Tag)
```

AST · строки 1206–1229

```
1208 Вызывает check(Parameters.ElementNames.Num() == Parameters.Values.Num())
1209 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
1211 Объявляет — const int32 Index = Types.Add(EType::NamedSparse);
1212 Вызывает Tags.Add(Tag)
1214 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1215 Вызывает ContinuousDataNums.Add(Parameters.Values.Num())
1217 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1218 Вызывает DiscreteDataNums.Add(0)
1220 Вызывает SubElementDataOffsets.Add(SubElementObjects.Num())
1221 Вызывает SubElementDataNums.Add(Parameters.ElementNames.Num())
1223 Вызывает SubElementNames.Append(Parameters.ElementNames)
1224 Цикл — for (int32 Idx = 0; Idx < Parameters.ElementNames.Num(); Idx++)
1224   Вызывает SubElementObjects.Add(FObjectElement())
1226 Вызывает ContinuousValues.Append(Parameters.Values)
1228 Возвращает { Index, Generation }
```

<a id="sym-254662"></a>

## UE::Learning::Observation::FObject::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1231 · function

```
bool UE::Learning::Observation::FObject::IsValid(const FObjectElement Element) const
```

AST · строки 1231–1234

```
1233 Возвращает Element.Generation == Generation && Element.Index != INDEX_NONE
```

<a id="sym-254663"></a>

## UE::Learning::Observation::FObject::GetType

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1236 · function

```
EType UE::Learning::Observation::FObject::GetType(const FObjectElement Element) const
```

AST · строки 1236–1240

```
1238 Вызывает check(IsValid(Element))
1239 Возвращает Types[Element.Index]
```

<a id="sym-254664"></a>

## UE::Learning::Observation::FObject::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1242 · function

```
FName UE::Learning::Observation::FObject::GetTag(const FObjectElement Element) const
```

AST · строки 1242–1246

```
1244 Вызывает check(IsValid(Element))
1245 Возвращает Tags[Element.Index]
```

<a id="sym-254665"></a>

## UE::Learning::Observation::FObject::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1248 · function

```
FObjectContinuousParameters UE::Learning::Observation::FObject::GetContinuous(const FObjectElement Element) const
```

AST · строки 1248–1255

```
1250 Вызывает check(IsValid(Element) && GetType(Element) == EType::Continuous)
1252 Объявляет — FObjectContinuousParameters Parameters;
1253 Записывает в Parameters.Values значение TArrayView<const float>(ContinuousValues.GetData() + ContinuousDataOffsets[Element.Index], ContinuousDataNums[Element.Index])
1254 Возвращает Parameters
```

<a id="sym-254666"></a>

## UE::Learning::Observation::FObject::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1257 · function

```
FObjectDiscreteExclusiveParameters UE::Learning::Observation::FObject::GetDiscreteExclusive(const FObjectElement Element) const
```

AST · строки 1257–1264

```
1259 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteExclusive)
1261 Объявляет — FObjectDiscreteExclusiveParameters Parameters;
1262 Записывает в Parameters.DiscreteIndex значение DiscreteValues[DiscreteDataOffsets[Element.Index]]
1263 Возвращает Parameters
```

<a id="sym-254667"></a>

## UE::Learning::Observation::FObject::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1266 · function

```
FObjectDiscreteInclusiveParameters UE::Learning::Observation::FObject::GetDiscreteInclusive(const FObjectElement Element) const
```

AST · строки 1266–1273

```
1268 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteInclusive)
1270 Объявляет — FObjectDiscreteInclusiveParameters Parameters;
1271 Записывает в Parameters.DiscreteIndices значение TArrayView<const int32>(DiscreteValues.GetData() + DiscreteDataOffsets[Element.Index], DiscreteDataNums[Element.Index])
1272 Возвращает Parameters
```

<a id="sym-254668"></a>

## UE::Learning::Observation::FObject::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1275 · function

```
FObjectNamedDiscreteExclusiveParameters UE::Learning::Observation::FObject::GetNamedDiscreteExclusive(const FObjectElement Element) const
```

AST · строки 1275–1282

```
1277 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteExclusive)
1279 Объявляет — FObjectNamedDiscreteExclusiveParameters Parameters;
1280 Записывает в Parameters.ElementName значение SubElementNames[SubElementDataOffsets[Element.Index]]
1281 Возвращает Parameters
```

<a id="sym-254669"></a>

## UE::Learning::Observation::FObject::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1284 · function

```
FObjectNamedDiscreteInclusiveParameters UE::Learning::Observation::FObject::GetNamedDiscreteInclusive(const FObjectElement Element) const
```

AST · строки 1284–1291

```
1286 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteInclusive)
1288 Объявляет — FObjectNamedDiscreteInclusiveParameters Parameters;
1289 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1290 Возвращает Parameters
```

<a id="sym-254670"></a>

## UE::Learning::Observation::FObject::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1293 · function

```
FObjectAndParameters UE::Learning::Observation::FObject::GetAnd(const FObjectElement Element) const
```

AST · строки 1293–1301

```
1295 Вызывает check(IsValid(Element) && GetType(Element) == EType::And)
1297 Объявляет — FObjectAndParameters Parameters;
1298 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1299 Записывает в Parameters.Elements значение TArrayView<const FObjectElement>(SubElementObjects.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1300 Возвращает Parameters
```

<a id="sym-254671"></a>

## UE::Learning::Observation::FObject::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1303 · function

```
FObjectOrExclusiveParameters UE::Learning::Observation::FObject::GetOrExclusive(const FObjectElement Element) const
```

AST · строки 1303–1311

```
1305 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrExclusive)
1307 Объявляет — FObjectOrExclusiveParameters Parameters;
1308 Записывает в Parameters.ElementName значение SubElementNames[SubElementDataOffsets[Element.Index]]
1309 Записывает в Parameters.Element значение SubElementObjects[SubElementDataOffsets[Element.Index]]
1310 Возвращает Parameters
```

<a id="sym-254672"></a>

## UE::Learning::Observation::FObject::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1313 · function

```
FObjectOrInclusiveParameters UE::Learning::Observation::FObject::GetOrInclusive(const FObjectElement Element) const
```

AST · строки 1313–1321

```
1315 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrInclusive)
1317 Объявляет — FObjectOrInclusiveParameters Parameters;
1318 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1319 Записывает в Parameters.Elements значение TArrayView<const FObjectElement>(SubElementObjects.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1320 Возвращает Parameters
```

<a id="sym-254673"></a>

## UE::Learning::Observation::FObject::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1323 · function

```
FObjectArrayParameters UE::Learning::Observation::FObject::GetArray(const FObjectElement Element) const
```

AST · строки 1323–1330

```
1325 Вызывает check(IsValid(Element) && GetType(Element) == EType::Array)
1327 Объявляет — FObjectArrayParameters Parameters;
1328 Записывает в Parameters.Elements значение TArrayView<const FObjectElement>(SubElementObjects.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1329 Возвращает Parameters
```

<a id="sym-254674"></a>

## UE::Learning::Observation::FObject::GetSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1332 · function

```
FObjectSetParameters UE::Learning::Observation::FObject::GetSet(const FObjectElement Element) const
```

AST · строки 1332–1339

```
1334 Вызывает check(IsValid(Element) && GetType(Element) == EType::Set)
1336 Объявляет — FObjectSetParameters Parameters;
1337 Записывает в Parameters.Elements значение TArrayView<const FObjectElement>(SubElementObjects.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1338 Возвращает Parameters
```

<a id="sym-254675"></a>

## UE::Learning::Observation::FObject::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1341 · function

```
FObjectEncodingParameters UE::Learning::Observation::FObject::GetEncoding(const FObjectElement Element) const
```

AST · строки 1341–1348

```
1343 Вызывает check(IsValid(Element) && GetType(Element) == EType::Encoding)
1345 Объявляет — FObjectEncodingParameters Parameters;
1346 Записывает в Parameters.Element значение SubElementObjects[SubElementDataOffsets[Element.Index]]
1347 Возвращает Parameters
```

<a id="sym-254676"></a>

## UE::Learning::Observation::FObject::GetConv1d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1350 · function

```
FObjectConv1dParameters UE::Learning::Observation::FObject::GetConv1d(const FObjectElement Element) const
```

AST · строки 1350–1357

```
1352 Вызывает check(IsValid(Element) && GetType(Element) == EType::Conv1d)
1354 Объявляет — FObjectConv1dParameters Parameters;
1355 Записывает в Parameters.Element значение SubElementObjects[SubElementDataOffsets[Element.Index]]
1356 Возвращает Parameters
```

<a id="sym-254677"></a>

## UE::Learning::Observation::FObject::GetConv2d

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1359 · function

```
FObjectConv2dParameters UE::Learning::Observation::FObject::GetConv2d(const FObjectElement Element) const
```

AST · строки 1359–1366

```
1361 Вызывает check(IsValid(Element) && GetType(Element) == EType::Conv2d)
1363 Объявляет — FObjectConv2dParameters Parameters;
1364 Записывает в Parameters.Element значение SubElementObjects[SubElementDataOffsets[Element.Index]]
1365 Возвращает Parameters
```

<a id="sym-254678"></a>

## UE::Learning::Observation::FObject::GetSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1368 · function

```
FObjectSparseParameters UE::Learning::Observation::FObject::GetSparse(const FObjectElement Element) const
```

AST · строки 1368–1376

```
1370 Вызывает check(IsValid(Element) && GetType(Element) == EType::Sparse)
1372 Объявляет — FObjectSparseParameters Parameters;
1373 Записывает в Parameters.DiscreteIndices значение TArrayView<const int32>(DiscreteValues.GetData() + DiscreteDataOffsets[Element.Index], DiscreteDataNums[Element.Index])
1374 Записывает в Parameters.Values значение TArrayView<const float>(ContinuousValues.GetData() + ContinuousDataOffsets[Element.Index], ContinuousDataNums[Element.Index])
1375 Возвращает Parameters
```

<a id="sym-254679"></a>

## UE::Learning::Observation::FObject::GetNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1378 · function

```
FObjectNamedSparseParameters UE::Learning::Observation::FObject::GetNamedSparse(const FObjectElement Element) const
```

AST · строки 1378–1386

```
1380 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedSparse)
1382 Объявляет — FObjectNamedSparseParameters Parameters;
1383 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + SubElementDataOffsets[Element.Index], SubElementDataNums[Element.Index])
1384 Записывает в Parameters.Values значение TArrayView<const float>(ContinuousValues.GetData() + ContinuousDataOffsets[Element.Index], ContinuousDataNums[Element.Index])
1385 Возвращает Parameters
```

<a id="sym-254680"></a>

## UE::Learning::Observation::FObject::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1388 · function

```
void UE::Learning::Observation::FObject::SetGeneration(const uint32 InGeneration)
```

Выполняет присваивание Generation из InGeneration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1388–1391

```
1390 Записывает в Generation значение InGeneration
```

<a id="sym-254681"></a>

## UE::Learning::Observation::FObject::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1393 · function

```
uint32 UE::Learning::Observation::FObject::GetGeneration() const
```

AST · строки 1393–1396

```
1395 Возвращает Generation
```

<a id="sym-254682"></a>

## UE::Learning::Observation::FObject::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1398 · function

```
void UE::Learning::Observation::FObject::Empty()
```

AST · строки 1398–1418

```
1400 Вызывает Types.Empty()
1401 Вызывает Tags.Empty()
1403 Вызывает ContinuousDataOffsets.Empty()
1404 Вызывает ContinuousDataNums.Empty()
1406 Вызывает DiscreteDataOffsets.Empty()
1407 Вызывает DiscreteDataNums.Empty()
1409 Вызывает SubElementDataOffsets.Empty()
1410 Вызывает SubElementDataNums.Empty()
1412 Вызывает ContinuousValues.Empty()
1413 Вызывает DiscreteValues.Empty()
1414 Вызывает SubElementNames.Empty()
1415 Вызывает SubElementObjects.Empty()
1417 Операция — Generation++
```

<a id="sym-254683"></a>

## UE::Learning::Observation::FObject::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1420 · function

```
bool UE::Learning::Observation::FObject::IsEmpty() const
```

Возвращает результат Types.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1420–1423

```
1422 Возвращает Types.IsEmpty()
```

<a id="sym-254684"></a>

## UE::Learning::Observation::FObject::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1425 · function

```
void UE::Learning::Observation::FObject::Reset()
```

AST · строки 1425–1445

```
1427 Вызывает Types.Reset()
1428 Вызывает Tags.Reset()
1430 Вызывает ContinuousDataOffsets.Reset()
1431 Вызывает ContinuousDataNums.Reset()
1433 Вызывает DiscreteDataOffsets.Reset()
1434 Вызывает DiscreteDataNums.Reset()
1436 Вызывает SubElementDataOffsets.Reset()
1437 Вызывает SubElementDataNums.Reset()
1439 Вызывает ContinuousValues.Reset()
1440 Вызывает DiscreteValues.Reset()
1441 Вызывает SubElementNames.Reset()
1442 Вызывает SubElementObjects.Reset()
1444 Операция — Generation++
```

<a id="sym-254685"></a>

## UE::Learning::Observation::FObject::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1447 · function

```
bool UE::Learning::Observation::FObject::Serialize(FArchive & Ar)
```

AST · строки 1447–1490

```
1449 Объявляет — static constexpr int32 Magic = 0xf71282d9;
1450 Объявляет — static constexpr int32 Version = 0;
1452 Если (Ar.IsLoading())
1454   Объявляет — int64 Offset = Ar.Tell();
1455   Объявляет — int32 LoadMagic = 0;
1456   Объявляет — int32 LoadVersion = 0;
1457   Операция — Ar << LoadMagic
1458   Если (!ensure(LoadMagic == Magic))
1458     Вызывает Ar.Seek(Offset)
1458     Вызывает Empty()
1458     Возвращает false
1459   Операция — Ar << LoadVersion
1460   Если (!ensure(LoadVersion == Version))
1460     Вызывает Ar.Seek(Offset)
1460     Вызывает Empty()
1460     Возвращает false
1462 Иначе
1464   Объявляет — int32 SaveMagic = Magic;
1465   Объявляет — int32 SaveVersion = Version;
1466   Операция — Ar << SaveMagic
1467   Операция — Ar << SaveVersion
1470 Операция — Ar << Generation
1472 Операция — Ar << Types
1473 Операция — Ar << Tags
1475 Операция — Ar << ContinuousDataOffsets
1476 Операция — Ar << ContinuousDataNums
1478 Операция — Ar << DiscreteDataOffsets
1479 Операция — Ar << DiscreteDataNums
1481 Операция — Ar << SubElementDataOffsets
1482 Операция — Ar << SubElementDataNums
1484 Операция — Ar << ContinuousValues
1485 Операция — Ar << DiscreteValues
1486 Операция — Ar << SubElementNames
1487 Операция — Ar << SubElementObjects
1489 Возвращает true
```

<a id="sym-254686"></a>

## UE::Learning::Observation::Private::GetNNEActivationFunction

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1494 · function

```
NNE::RuntimeBasic::FModelBuilder::EActivationFunction UE::Learning::Observation::Private::GetNNEActivationFunction(const EEncodingActivationFunction ActivationFunction)
```

AST · строки 1494–1504

```
1496 Выбор ветви — switch (ActivationFunction)
1498   Ветка EEncodingActivationFunction::ReLU
1498     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
1499   Ветка EEncodingActivationFunction::ELU
1499     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ELU
1500   Ветка EEncodingActivationFunction::TanH
1500     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::TanH
1501   Ветка EEncodingActivationFunction::GELU
1501     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::GELU
1502   Ветка default
1502     Вызывает checkNoEntry()
1502     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
```

<a id="sym-254687"></a>

## UE::Learning::Observation::Private::GetNNEPaddingMode

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1506 · function

```
NNE::RuntimeBasic::FModelBuilder::EPaddingMode UE::Learning::Observation::Private::GetNNEPaddingMode(const EPaddingMode PaddingMode)
```

AST · строки 1506–1514

```
1508 Выбор ветви — switch (PaddingMode)
1510   Ветка EPaddingMode::Zeros
1510     Возвращает NNE::RuntimeBasic::FModelBuilder::EPaddingMode::Zeros
1511   Ветка EPaddingMode::Circular
1511     Возвращает NNE::RuntimeBasic::FModelBuilder::EPaddingMode::Circular
1512   Ветка default
1512     Вызывает checkNoEntry()
1512     Возвращает NNE::RuntimeBasic::FModelBuilder::EPaddingMode::Zeros
```

<a id="sym-254688"></a>

## UE::Learning::Observation::Private::HashFNameStable

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1516 · function

```
int32 UE::Learning::Observation::Private::HashFNameStable(const FName Name)
```

AST · строки 1516–1522

```
1518 Объявляет — const FString NameString = Name.ToString().ToLower();
1519 Возвращает (int32)CityHash32( (const char*)NameString.GetCharArray().GetData(), sizeof(NameString[0]) * NameString.GetCharArray().Num())
```

<a id="sym-254689"></a>

## UE::Learning::Observation::Private::HashInt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1524 · function

```
int32 UE::Learning::Observation::Private::HashInt(const int32 Int)
```

AST · строки 1524–1527

```
1526 Возвращает (int32)CityHash32((const char*)&Int, sizeof(int32))
```

<a id="sym-254690"></a>

## UE::Learning::Observation::Private::HashCombine

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1529 · function

```
int32 UE::Learning::Observation::Private::HashCombine(const TArrayView<const int32> Hashes)
```

AST · строки 1529–1532

```
1531 Возвращает (int32)CityHash32((const char*)Hashes.GetData(), Hashes.Num() * Hashes.GetTypeSize())
```

<a id="sym-254691"></a>

## UE::Learning::Observation::Private::HashElements

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1534 · function

```
int32 UE::Learning::Observation::Private::HashElements(const FSchema & Schema,const TArrayView<const FName> SchemaElementNames,const int32 Salt)
```

AST · строки 1534–1550

```
1543 Объявляет — int32 Hash = 0x5592716a;
1544 Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaElementNames.Num(); SchemaElementIdx++)
1546   Обновляет Hash операцией ^= с HashFNameStable(SchemaElementNames[SchemaElementIdx])
1549 Возвращает Hash
```

<a id="sym-254692"></a>

## UE::Learning::Observation::Private::HashElements

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1552 · function

```
int32 UE::Learning::Observation::Private::HashElements(const FSchema & Schema,const TArrayView<const FName> SchemaElementNames,const TArrayView<const FSchemaElement> SchemaElements,const int32 Salt)
```

AST · строки 1552–1570

```
1563 Объявляет — int32 Hash = 0x5b3bbe4d;
1564 Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaElements.Num(); SchemaElementIdx++)
1566   Обновляет Hash операцией ^= с HashCombine({ HashFNameStable(SchemaElementNames[SchemaElementIdx]), GetSchemaObjectsCompatibilityHash(Schema, SchemaElements[SchemaElementIdx], Salt) })
1569 Возвращает Hash
```

<a id="sym-254693"></a>

## UE::Learning::Observation::GetSchemaObjectsCompatibilityHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1573 · function

```
int32 UE::Learning::Observation::GetSchemaObjectsCompatibilityHash(const FSchema & Schema,const FSchemaElement SchemaElement,const int32 Salt)
```

AST · строки 1573–1686

```
1578 Вызывает check(Schema.IsValid(SchemaElement))
1579 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
1581 Объявляет — const int32 Hash = Private::HashCombine({ Salt, Private::HashInt((int32)SchemaElementType) });
1583 Выбор ветви — switch (SchemaElementType)
1585   Ветка EType::Null
1585     Возвращает Hash
1587   Ветка EType::Continuous
1587     Возвращает Private::HashCombine({ Hash, Private::HashInt(Schema.GetContinuous(SchemaElement).Num) })
1589   Ветка EType::DiscreteExclusive
1589     Возвращает Private::HashCombine({ Hash, Private::HashInt(Schema.GetDiscreteExclusive(SchemaElement).Num) })
1590   Ветка EType::DiscreteInclusive
1590     Возвращает Private::HashCombine({ Hash, Private::HashInt(Schema.GetDiscreteInclusive(SchemaElement).Num) })
1592   Ветка EType::NamedDiscreteExclusive
1594     Объявляет — const FSchemaNamedDiscreteExclusiveParameters Parameters = Schema.GetNamedDiscreteExclusive(SchemaElement);
1595     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Salt) })
1598   Ветка EType::NamedDiscreteInclusive
1600     Объявляет — const FSchemaNamedDiscreteInclusiveParameters Parameters = Schema.GetNamedDiscreteInclusive(SchemaElement);
1601     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Salt) })
1604   Ветка EType::And
1606     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
1607     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Parameters.Elements, Salt) })
1610   Ветка EType::OrExclusive
1612     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
1613     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Parameters.Elements, Salt) })
1616   Ветка EType::OrInclusive
1618     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
1619     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Parameters.Elements, Salt) })
1622   Ветка EType::Array
1624     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
1625     Возвращает Private::HashCombine({ Hash, Private::HashInt(Parameters.Num), GetSchemaObjectsCompatibilityHash(Schema, Parameters.Element, Salt) })
1628   Ветка EType::Set
1630     Объявляет — const FSchemaSetParameters Parameters = Schema.GetSet(SchemaElement);
1631     Возвращает Private::HashCombine({ Hash, Private::HashInt(Parameters.MaxNum), GetSchemaObjectsCompatibilityHash(Schema, Parameters.Element, Salt) })
1634   Ветка EType::Encoding
1636     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
1637     Возвращает GetSchemaObjectsCompatibilityHash(Schema, Parameters.Element, Salt)
1640   Ветка EType::Conv1d
1642     Объявляет — const FSchemaConv1dParameters Parameters = Schema.GetConv1d(SchemaElement);
1643     Возвращает Private::HashCombine({ Hash, Private::HashInt(Parameters.InputLength), Private::HashInt(Parameters.InChannels), Private::HashInt(Parameters.OutChannels), Private::HashInt(Parameters.KernelSize), Private::HashInt(Parameters.Padding), GetSchemaObjectsCompatibilityHash(Schema, Parameters.Element, Salt) })
1653   Ветка EType::Conv2d
1655     Объявляет — const FSchemaConv2dParameters Parameters = Schema.GetConv2d(SchemaElement);
1656     Возвращает Private::HashCombine({ Hash, Private::HashInt(Parameters.InputHeight), Private::HashInt(Parameters.InputWidth), Private::HashInt(Parameters.InChannels), Private::HashInt(Parameters.OutChannels), Private::HashInt(Parameters.KernelSize), Private::HashInt(Parameters.Stride), Private::HashInt(Parameters.Padding), GetSchemaObjectsCompatibilityHash(Schema, Parameters.Element, Salt) })
1668   Ветка EType::Sparse
1670     Возвращает Private::HashCombine({ Hash, Private::HashInt(Schema.GetSparse(SchemaElement).Num) })
1673   Ветка EType::NamedSparse
1675     Объявляет — const FSchemaNamedSparseParameters Parameters = Schema.GetNamedSparse(SchemaElement);
1676     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Salt) })
1679   Ветка default
1681     Вызывает checkNoEntry()
1682     Возвращает 0
```

<a id="sym-254694"></a>

## UE::Learning::Observation::AreSchemaObjectsCompatible

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1688 · function

```
bool UE::Learning::Observation::AreSchemaObjectsCompatible(const FSchema & SchemaA,const FSchemaElement SchemaElementA,const FSchema & SchemaB,const FSchemaElement SchemaElementB)
```

AST · строки 1688–1878

```
1694 Вызывает check(SchemaA.IsValid(SchemaElementA))
1695 Вызывает check(SchemaB.IsValid(SchemaElementB))
1697 Объявляет — const EType SchemaElementTypeA = SchemaA.GetType(SchemaElementA);
1698 Объявляет — const EType SchemaElementTypeB = SchemaB.GetType(SchemaElementB);
1701 Если (SchemaElementTypeA == EType::Encoding)
1701   Возвращает AreSchemaObjectsCompatible(SchemaA, SchemaA.GetEncoding(SchemaElementA).Element, SchemaB, SchemaElementB)
1702 Если (SchemaElementTypeB == EType::Encoding)
1702   Возвращает AreSchemaObjectsCompatible(SchemaA, SchemaElementA, SchemaB, SchemaB.GetEncoding(SchemaElementB).Element)
1705 Если (SchemaElementTypeA != SchemaElementTypeB)
1705   Возвращает false
1708 Если (SchemaA.GetObservationVectorSize(SchemaElementA) != SchemaB.GetObservationVectorSize(SchemaElementB))
1708   Возвращает false
1710 Выбор ветви — switch (SchemaElementTypeA)
1712   Ветка EType::Null
1712     Возвращает true
1714   Ветка EType::Continuous
1714     Возвращает SchemaA.GetContinuous(SchemaElementA).Num == SchemaB.GetContinuous(SchemaElementB).Num
1716   Ветка EType::DiscreteExclusive
1716     Возвращает SchemaA.GetDiscreteExclusive(SchemaElementA).Num == SchemaB.GetDiscreteExclusive(SchemaElementB).Num
1717   Ветка EType::DiscreteInclusive
1717     Возвращает SchemaA.GetDiscreteInclusive(SchemaElementA).Num == SchemaB.GetDiscreteInclusive(SchemaElementB).Num
1719   Ветка EType::NamedDiscreteExclusive
1721     Объявляет — const FSchemaNamedDiscreteExclusiveParameters ParametersA = SchemaA.GetNamedDiscreteExclusive(SchemaElementA);
1722     Объявляет — const FSchemaNamedDiscreteExclusiveParameters ParametersB = SchemaB.GetNamedDiscreteExclusive(SchemaElementB);
1724     Если (ParametersA.ElementNames.Num() != ParametersB.ElementNames.Num())
1724       Возвращает false
1726     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.ElementNames.Num(); SchemaElementAIdx++)
1728       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1729       Если (SchemaElementBIdx == INDEX_NONE)
1729         Возвращает false
1732     Возвращает true
1735   Ветка EType::NamedDiscreteInclusive
1737     Объявляет — const FSchemaNamedDiscreteInclusiveParameters ParametersA = SchemaA.GetNamedDiscreteInclusive(SchemaElementA);
1738     Объявляет — const FSchemaNamedDiscreteInclusiveParameters ParametersB = SchemaB.GetNamedDiscreteInclusive(SchemaElementB);
1740     Если (ParametersA.ElementNames.Num() != ParametersB.ElementNames.Num())
1740       Возвращает false
1742     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.ElementNames.Num(); SchemaElementAIdx++)
1744       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1745       Если (SchemaElementBIdx == INDEX_NONE)
1745         Возвращает false
1748     Возвращает true
1751   Ветка EType::And
1753     Объявляет — const FSchemaAndParameters ParametersA = SchemaA.GetAnd(SchemaElementA);
1754     Объявляет — const FSchemaAndParameters ParametersB = SchemaB.GetAnd(SchemaElementB);
1756     Если (ParametersA.Elements.Num() != ParametersB.Elements.Num())
1756       Возвращает false
1758     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.Elements.Num(); SchemaElementAIdx++)
1760       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1761       Если (SchemaElementBIdx == INDEX_NONE)
1761         Возвращает false
1762       Если (!AreSchemaObjectsCompatible(SchemaA, ParametersA.Elements[SchemaElementAIdx], SchemaB, ParametersB.Elements[SchemaElementBIdx]))
1762         Возвращает false
1765     Возвращает true
1768   Ветка EType::OrExclusive
1770     Объявляет — const FSchemaOrExclusiveParameters ParametersA = SchemaA.GetOrExclusive(SchemaElementA);
1771     Объявляет — const FSchemaOrExclusiveParameters ParametersB = SchemaB.GetOrExclusive(SchemaElementB);
1773     Если (ParametersA.Elements.Num() != ParametersB.Elements.Num())
1773       Возвращает false
1775     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.Elements.Num(); SchemaElementAIdx++)
1777       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1778       Если (SchemaElementBIdx == INDEX_NONE)
1778         Возвращает false
1779       Если (!AreSchemaObjectsCompatible(SchemaA, ParametersA.Elements[SchemaElementAIdx], SchemaB, ParametersB.Elements[SchemaElementBIdx]))
1779         Возвращает false
1782     Возвращает true
1785   Ветка EType::OrInclusive
1787     Объявляет — const FSchemaOrInclusiveParameters ParametersA = SchemaA.GetOrInclusive(SchemaElementA);
1788     Объявляет — const FSchemaOrInclusiveParameters ParametersB = SchemaB.GetOrInclusive(SchemaElementB);
1790     Если (ParametersA.Elements.Num() != ParametersB.Elements.Num())
1790       Возвращает false
1792     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.Elements.Num(); SchemaElementAIdx++)
1794       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1795       Если (SchemaElementBIdx == INDEX_NONE)
1795         Возвращает false
1796       Если (!AreSchemaObjectsCompatible(SchemaA, ParametersA.Elements[SchemaElementAIdx], SchemaB, ParametersB.Elements[SchemaElementBIdx]))
1796         Возвращает false
1799     Возвращает true
1802   Ветка EType::Array
1804     Объявляет — const FSchemaArrayParameters ParametersA = SchemaA.GetArray(SchemaElementA);
1805     Объявляет — const FSchemaArrayParameters ParametersB = SchemaB.GetArray(SchemaElementB);
1807     Возвращает (ParametersA.Num == ParametersB.Num) && AreSchemaObjectsCompatible(SchemaA, ParametersA.Element, SchemaB, ParametersB.Element)
1810   Ветка EType::Set
1812     Объявляет — const FSchemaSetParameters ParametersA = SchemaA.GetSet(SchemaElementA);
1813     Объявляет — const FSchemaSetParameters ParametersB = SchemaB.GetSet(SchemaElementB);
1815     Возвращает (ParametersA.MaxNum == ParametersB.MaxNum) && AreSchemaObjectsCompatible(SchemaA, ParametersA.Element, SchemaB, ParametersB.Element)
1818   Ветка EType::Encoding
1820     Вызывает checkf(false, TEXT("Encoding elements should always be forwarded..."))
1821     Возвращает false
1824   Ветка EType::Conv1d
1826     Объявляет — const FSchemaConv1dParameters ParametersA = SchemaA.GetConv1d(SchemaElementA);
1827     Объявляет — const FSchemaConv1dParameters ParametersB = SchemaB.GetConv1d(SchemaElementB);
1829     Возвращает (ParametersA.InputLength == ParametersB.InputLength) && (ParametersA.InChannels == ParametersB.InChannels) && (ParametersA.OutChannels == ParametersB.OutChannels) && (ParametersA.KernelSize == ParametersB.KernelSize) && (ParametersA.Padding == ParametersB.Padding) && AreSchemaObjectsCompatible(SchemaA, ParametersA.Element, SchemaB, ParametersB.Element)
1838   Ветка EType::Conv2d
1840     Объявляет — const FSchemaConv2dParameters ParametersA = SchemaA.GetConv2d(SchemaElementA);
1841     Объявляет — const FSchemaConv2dParameters ParametersB = SchemaB.GetConv2d(SchemaElementB);
1843     Возвращает (ParametersA.InputHeight == ParametersB.InputHeight) && (ParametersA.InputWidth == ParametersB.InputWidth) && (ParametersA.InChannels == ParametersB.InChannels) && (ParametersA.OutChannels == ParametersB.OutChannels) && (ParametersA.KernelSize == ParametersB.KernelSize) && (ParametersA.Stride == ParametersB.Stride) && (ParametersA.Padding == ParametersB.Padding) && AreSchemaObjectsCompatible(SchemaA, ParametersA.Element, SchemaB, ParametersB.Element)
1853   Ветка EType::Sparse
1853     Возвращает SchemaA.GetSparse(SchemaElementA).Num == SchemaB.GetSparse(SchemaElementB).Num
1855   Ветка EType::NamedSparse
1857     Объявляет — const FSchemaNamedSparseParameters ParametersA = SchemaA.GetNamedSparse(SchemaElementA);
1858     Объявляет — const FSchemaNamedSparseParameters ParametersB = SchemaB.GetNamedSparse(SchemaElementB);
1860     Если (ParametersA.ElementNames.Num() != ParametersB.ElementNames.Num())
1860       Возвращает false
1862     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.ElementNames.Num(); SchemaElementAIdx++)
1864       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1865       Если (SchemaElementBIdx == INDEX_NONE)
1865         Возвращает false
1868     Возвращает true
1871   Ветка default
1873     Вызывает checkNoEntry()
1874     Возвращает false
```

<a id="sym-254695"></a>

## UE::Learning::Observation::MakeEncoderNetworkModelBuilderElementFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 1880 · function

```
void UE::Learning::Observation::MakeEncoderNetworkModelBuilderElementFromSchema(NNE::RuntimeBasic::FModelBuilderElement & OutElement,NNE::RuntimeBasic::FModelBuilder & Builder,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings)
```

AST · строки 1880–2247

```
1887 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
1889 Выбор ветви — switch (SchemaElementType)
1891   Ветка EType::Null
1893     Записывает в OutElement значение Builder.MakeCopy(0)
1894     Выходит из ближайшего цикла или switch — break;
1897   Ветка EType::Continuous
1899     Объявляет — const int32 ValueNum = Schema.GetContinuous(SchemaElement).Num;
1901     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
1905     Выходит из ближайшего цикла или switch — break;
1908   Ветка EType::DiscreteExclusive
1910     Объявляет — const int32 ValueNum = Schema.GetDiscreteExclusive(SchemaElement).Num;
1912     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
1916     Выходит из ближайшего цикла или switch — break;
1919   Ветка EType::DiscreteInclusive
1921     Объявляет — const int32 ValueNum = Schema.GetDiscreteInclusive(SchemaElement).Num;
1923     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
1927     Выходит из ближайшего цикла или switch — break;
1930   Ветка EType::NamedDiscreteExclusive
1932     Объявляет — const int32 ValueNum = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames.Num();
1934     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
1938     Выходит из ближайшего цикла или switch — break;
1941   Ветка EType::NamedDiscreteInclusive
1943     Объявляет — const int32 ValueNum = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames.Num();
1945     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
1949     Выходит из ближайшего цикла или switch — break;
1952   Ветка EType::And
1954     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
1956     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderLayers;
1957     Вызывает BuilderLayers.Reserve(Parameters.Elements.Num())
1958     Перебор — for (const FSchemaElement SubElement : Parameters.Elements)
1960       Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
1961       Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, SubElement, NetworkSettings)
1962       Вызывает BuilderLayers.Emplace(BuilderSubElement)
1965     Записывает в OutElement значение Builder.MakeConcat(BuilderLayers)
1966     Выходит из ближайшего цикла или switch — break;
1969   Ветка EType::OrExclusive
1971     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
1973     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderSubLayers;
1974     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderEncoders;
1975     Вызывает BuilderSubLayers.Reserve(Parameters.Elements.Num())
1976     Вызывает BuilderEncoders.Reserve(Parameters.Elements.Num())
1977     Перебор — for (const FSchemaElement SubElement : Parameters.Elements)
1979       Объявляет — const int32 SubElementEncodedSize = Schema.GetEncodedVectorSize(SubElement);
1980       Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
1981       Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, SubElement, NetworkSettings)
1982       Вызывает BuilderSubLayers.Emplace(BuilderSubElement)
1984       Объявляет — NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings LinearLayerSettings;
1985       Записывает в LinearLayerSettings.Type значение NetworkSettings.bUseCompressedLinearLayers ? NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Compressed : NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Normal
1989       Выбор ветви — switch (NetworkSettings.WeightInitialization)
1991         Ветка EWeightInitialization::KaimingGaussian
1991           Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
1992           Выходит из ближайшего цикла или switch — break;
1993         Ветка EWeightInitialization::KaimingUniform
1993           Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
1994           Выходит из ближайшего цикла или switch — break;
1995         Ветка default
1995           Вызывает checkNoEntry()
1998       Вызывает BuilderEncoders.Emplace(Builder.MakeLinearLayer(SubElementEncodedSize, Parameters.EncodingSize, LinearLayerSettings))
2001     Записывает в OutElement значение Builder.MakeAggregateOrExclusive(Parameters.EncodingSize, BuilderSubLayers, BuilderEncoders)
2002     Выходит из ближайшего цикла или switch — break;
2005   Ветка EType::OrInclusive
2007     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
2009     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderSubLayers;
2010     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderQueryLayers;
2011     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderKeyLayers;
2012     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderValueLayers;
2013     Вызывает BuilderSubLayers.Reserve(Parameters.Elements.Num())
2014     Вызывает BuilderQueryLayers.Reserve(Parameters.Elements.Num())
2015     Вызывает BuilderValueLayers.Reserve(Parameters.Elements.Num())
2016     Перебор — for (const FSchemaElement SubElement : Parameters.Elements)
2018       Объявляет — const int32 SubElementEncodedSize = Schema.GetEncodedVectorSize(SubElement);
2019       Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2020       Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, SubElement, NetworkSettings)
2021       Вызывает BuilderSubLayers.Emplace(BuilderSubElement)
2023       Объявляет — NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings LinearLayerSettings;
2024       Записывает в LinearLayerSettings.Type значение NetworkSettings.bUseCompressedLinearLayers ? NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Compressed : NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Normal
2028       Выбор ветви — switch (NetworkSettings.WeightInitialization)
2030         Ветка EWeightInitialization::KaimingGaussian
2030           Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
2031           Выходит из ближайшего цикла или switch — break;
2032         Ветка EWeightInitialization::KaimingUniform
2032           Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
2033           Выходит из ближайшего цикла или switch — break;
2034         Ветка default
2034           Вызывает checkNoEntry()
2037       Вызывает BuilderQueryLayers.Emplace(Builder.MakeLinearLayer(SubElementEncodedSize, Parameters.AttentionHeadNum * Parameters.AttentionEncodingSize, LinearLayerSettings))
2038       Вызывает BuilderKeyLayers.Emplace(Builder.MakeLinearLayer(SubElementEncodedSize, Parameters.AttentionHeadNum * Parameters.AttentionEncodingSize, LinearLayerSettings))
2039       Вызывает BuilderValueLayers.Emplace(Builder.MakeLinearLayer(SubElementEncodedSize, Parameters.AttentionHeadNum * Parameters.ValueEncodingSize, LinearLayerSettings))
2042     Записывает в OutElement значение Builder.MakeAggregateOrInclusive( Parameters.ValueEncodingSize, Parameters.AttentionEncodingSize, Parameters.AttentionHeadNum, BuilderSubLayers, BuilderQueryLayers, BuilderKeyLayers, BuilderValueLayers)
2051     Выходит из ближайшего цикла или switch — break;
2054   Ветка EType::Array
2056     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
2058     Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2059     Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, Parameters.Element, NetworkSettings)
2060     Записывает в OutElement значение Builder.MakeArray(Parameters.Num, BuilderSubElement)
2061     Выходит из ближайшего цикла или switch — break;
2064   Ветка EType::Set
2066     Объявляет — const FSchemaSetParameters Parameters = Schema.GetSet(SchemaElement);
2068     Объявляет — const int32 SubElementEncodedSize = Schema.GetEncodedVectorSize(Parameters.Element);
2070     Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2071     Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, Parameters.Element, NetworkSettings)
2073     Объявляет — NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings LinearLayerSettings;
2074     Записывает в LinearLayerSettings.Type значение NetworkSettings.bUseCompressedLinearLayers ? NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Compressed : NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Normal
2078     Выбор ветви — switch (NetworkSettings.WeightInitialization)
2080       Ветка EWeightInitialization::KaimingGaussian
2080         Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
2081         Выходит из ближайшего цикла или switch — break;
2082       Ветка EWeightInitialization::KaimingUniform
2082         Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
2083         Выходит из ближайшего цикла или switch — break;
2084       Ветка default
2084         Вызывает checkNoEntry()
2087     Записывает в OutElement значение Builder.MakeAggregateSet( Parameters.MaxNum, Parameters.ValueEncodingSize, Parameters.AttentionEncodingSize, Parameters.AttentionHeadNum, BuilderSubElement, Builder.MakeLinearLayer(SubElementEncodedSize, Parameters.AttentionHeadNum * Parameters.AttentionEncodingSize, LinearLayerSettings), Builder.MakeLinearLayer(SubElementEncodedSize, Parameters.AttentionHeadNum * Parameters.AttentionEncodingSize, LinearLayerSettings), Builder.MakeLinearLayer(SubElementEncodedSize, Parameters.AttentionHeadNum * Parameters.ValueEncodingSize, LinearLayerSettings))
2097     Выходит из ближайшего цикла или switch — break;
2100   Ветка EType::Encoding
2102     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
2104     Объявляет — const int32 SubElementEncodedSize = Schema.GetEncodedVectorSize(Parameters.Element);
2106     Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2107     Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, Parameters.Element, NetworkSettings)
2109     Объявляет — NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings LinearLayerSettings;
2110     Записывает в LinearLayerSettings.Type значение NetworkSettings.bUseCompressedLinearLayers ? NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Compressed : NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Normal
2114     Выбор ветви — switch (NetworkSettings.WeightInitialization)
2116       Ветка EWeightInitialization::KaimingGaussian
2116         Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
2117         Выходит из ближайшего цикла или switch — break;
2118       Ветка EWeightInitialization::KaimingUniform
2118         Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
2119         Выходит из ближайшего цикла или switch — break;
2120       Ветка default
2120         Вызывает checkNoEntry()
2123     Записывает в OutElement значение Builder.MakeSequence({ BuilderSubElement, Builder.MakeMLP( SubElementEncodedSize, Parameters.EncodingSize, Parameters.EncodingSize, Parameters.LayerNum + 1, // Add 1 to account for input layer Private::GetNNEActivationFunction(Parameters.ActivationFunction), true, LinearLayerSettings) })
2135     Выходит из ближайшего цикла или switch — break;
2138   Ветка EType::Conv1d
2140     Объявляет — const FSchemaConv1dParameters Parameters = Schema.GetConv1d(SchemaElement);
2141     Объявляет — const int32 SubElementEncodedSize = Schema.GetEncodedVectorSize(Parameters.Element);
2142     Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2143     Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, Parameters.Element, NetworkSettings)
2145     Объявляет — NNE::RuntimeBasic::FModelBuilder::FWeightInitializationSettings WeightInitializationSettings;
2146     Выбор ветви — switch (NetworkSettings.WeightInitialization)
2148       Ветка EWeightInitialization::KaimingGaussian
2148         Записывает в WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
2149         Выходит из ближайшего цикла или switch — break;
2150       Ветка EWeightInitialization::KaimingUniform
2150         Записывает в WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
2151         Выходит из ближайшего цикла или switch — break;
2152       Ветка default
2152         Вызывает checkNoEntry()
2155     Объявляет — NNE::RuntimeBasic::FModelBuilderElement Conv1dLayer = Builder.MakeConv1d( Parameters.InputLength, Parameters.InChannels, Parameters.OutChannels, Parameters.KernelSize, Parameters.Padding, Private::GetNNEPaddingMode(Parameters.PaddingMode), Builder.MakeInitialWeights(Parameters.InChannels * Parameters.KernelSize, Parameters.OutChannels, WeightInitializationSettings), Builder.MakeInitialBiases(Parameters.OutChannels, WeightInitializationSettings), BuilderSubElement);
2166     Записывает в OutElement значение Builder.MakeSequence({ Conv1dLayer, Builder.MakeActivation(Conv1dLayer.GetOutputSize(), Private::GetNNEActivationFunction(Parameters.ActivationFunction)) })
2171     Выходит из ближайшего цикла или switch — break;
2174   Ветка EType::Conv2d
2176     Объявляет — const FSchemaConv2dParameters Parameters = Schema.GetConv2d(SchemaElement);
2177     Объявляет — const int32 SubElementEncodedSize = Schema.GetEncodedVectorSize(Parameters.Element);
2178     Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2179     Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, Parameters.Element, NetworkSettings)
2181     Объявляет — NNE::RuntimeBasic::FModelBuilder::FWeightInitializationSettings WeightInitializationSettings;
2182     Выбор ветви — switch (NetworkSettings.WeightInitialization)
2184       Ветка EWeightInitialization::KaimingGaussian
2184         Записывает в WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
2185         Выходит из ближайшего цикла или switch — break;
2186       Ветка EWeightInitialization::KaimingUniform
2186         Записывает в WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
2187         Выходит из ближайшего цикла или switch — break;
2188       Ветка default
2188         Вызывает checkNoEntry()
2191     Объявляет — NNE::RuntimeBasic::FModelBuilderElement Conv2dLayer = Builder.MakeConv2d( Parameters.InputHeight, Parameters.InputWidth, Parameters.InChannels, Parameters.OutChannels, Parameters.KernelSize, Parameters.Stride, Parameters.Padding, Private::GetNNEPaddingMode(Parameters.PaddingMode), Builder.MakeInitialWeights(Parameters.InChannels * Parameters.KernelSize * Parameters.KernelSize, Parameters.OutChannels, WeightInitializationSettings), Builder.MakeInitialBiases(Parameters.OutChannels, WeightInitializationSettings), BuilderSubElement);
2204     Записывает в OutElement значение Builder.MakeSequence({ Conv2dLayer, Builder.MakeActivation(Conv2dLayer.GetOutputSize(), Private::GetNNEActivationFunction(Parameters.ActivationFunction)) })
2209     Выходит из ближайшего цикла или switch — break;
2212   Ветка EType::Sparse
2214     Объявляет — const int32 ValueNum = Schema.GetSparse(SchemaElement).Num;
2216     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
2220     Выходит из ближайшего цикла или switch — break;
2223   Ветка EType::NamedSparse
2225     Объявляет — const int32 ValueNum = Schema.GetNamedSparse(SchemaElement).ElementNames.Num();
2227     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
2231     Выходит из ближайшего цикла или switch — break;
2234   Ветка default
2236     Вызывает checkNoEntry()
2240 Вызывает checkf(OutElement.GetInputSize() == Schema.GetObservationVectorSize(SchemaElement), TEXT("Encoder Network Input unexpected size for %s. Got %i, expected %i according to Schema."), *Schema.GetTag(SchemaElement).ToString(), OutElement.GetInputSize(), Schema.GetObservationVectorSize(SchemaElement))
2244 Вызывает checkf(OutElement.GetOutputSize() == Schema.GetEncodedVectorSize(SchemaElement), TEXT("Encoder Network Output unexpected size for %s. Got %i, expected %i according to Schema."), *Schema.GetTag(SchemaElement).ToString(), OutElement.GetOutputSize(), Schema.GetEncodedVectorSize(SchemaElement))
```

<a id="sym-254696"></a>

## UE::Learning::Observation::GenerateEncoderNetworkFileDataFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 2249 · function

```
void UE::Learning::Observation::GenerateEncoderNetworkFileDataFromSchema(TArray<uint8> & OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings,const uint32 Seed)
```

AST · строки 2249–2264

```
2258 Вызывает check(Schema.IsValid(SchemaElement))
2260 Объявляет — NNE::RuntimeBasic::FModelBuilder Builder(Seed);
2261 Объявляет — NNE::RuntimeBasic::FModelBuilderElement Element;
2262 Вызывает MakeEncoderNetworkModelBuilderElementFromSchema(Element, Builder, Schema, SchemaElement, NetworkSettings)
2263 Вызывает Builder.WriteFileDataAndReset(OutFileData, OutInputSize, OutOutputSize, Element)
```

<a id="sym-254697"></a>

## UE::Learning::Observation::SetVectorFromObject

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 2266 · function

```
void UE::Learning::Observation::SetVectorFromObject(TLearningArrayView<1,float> OutObservationVector,const FSchema & Schema,const FSchemaElement SchemaElement,const FObject & Object,const FObjectElement ObjectElement)
```

AST · строки 2266–2646

```
2273 Вызывает check(Schema.IsValid(SchemaElement))
2274 Вызывает check(Object.IsValid(ObjectElement))
2275 Вызывает check(OutObservationVector.Num() == Schema.GetObservationVectorSize(SchemaElement))
2279 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
2280 Объявляет — const EType ObjectElementType = Object.GetType(ObjectElement);
2281 Вызывает check(ObjectElementType == SchemaElementType)
2285 Вызывает Array::Zero(OutObservationVector)
2289 Выбор ветви — switch (SchemaElementType)
2292   Ветка EType::Null
2292     Завершает вызов без значения
2294   Ветка EType::Continuous
2298     Объявляет — const FSchemaContinuousParameters SchemaParameters = Schema.GetContinuous(SchemaElement);
2299     Объявляет — const FObjectContinuousParameters ObjectParameters = Object.GetContinuous(ObjectElement);
2301     Объявляет — const TArrayView<const float> ObservationValues = ObjectParameters.Values;
2302     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == ObservationValues.Num())
2303     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == OutObservationVector.Num())
2304     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == SchemaParameters.Num)
2308     Объявляет — const int32 ValueNum = SchemaParameters.Num;
2309     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2311       Объявляет — float Value = ObservationValues[ValueIdx];
2313       Если (SchemaParameters.NormalizationOption == ENormalization::Manual)
2315         Обновляет Value операцией -= с SchemaParameters.Offsets[ValueIdx]
2316         Объявляет — const float StdDev = FMath::Max(SchemaParameters.Scales[ValueIdx], UE_SMALL_NUMBER);
2317         Обновляет Value операцией /= с StdDev
2320       Записывает в OutObservationVector[ValueIdx] значение Value
2322     Завершает вызов без значения
2325   Ветка EType::DiscreteExclusive
2327     Объявляет — const int32 ObservationValue = Object.GetDiscreteExclusive(ObjectElement).DiscreteIndex;
2328     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) > ObservationValue && ObservationValue >= 0)
2329     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == OutObservationVector.Num())
2333     Записывает в OutObservationVector[ObservationValue] значение 1.0f
2334     Завершает вызов без значения
2337   Ветка EType::DiscreteInclusive
2339     Объявляет — const TArrayView<const int32> ObservationValues = Object.GetDiscreteInclusive(ObjectElement).DiscreteIndices;
2340     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) >= ObservationValues.Num())
2341     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == OutObservationVector.Num())
2345     Цикл — for (int32 ObservationValueIdx = 0; ObservationValueIdx < ObservationValues.Num(); ObservationValueIdx++)
2347       Вызывает check(Schema.GetObservationVectorSize(SchemaElement) > ObservationValues[ObservationValueIdx] && ObservationValues[ObservationValueIdx] >= 0)
2348       Записывает в OutObservationVector[ObservationValues[ObservationValueIdx]] значение 1.0f
2351     Завершает вызов без значения
2354   Ветка EType::NamedDiscreteExclusive
2356     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames;
2357     Объявляет — const FName ObservationValue = Object.GetNamedDiscreteExclusive(ObjectElement).ElementName;
2358     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == OutObservationVector.Num())
2361     Объявляет — const int32 ObservationIndex = SchemaNames.Find(ObservationValue);
2362     Вызывает check(ObservationIndex != INDEX_NONE)
2363     Записывает в OutObservationVector[ObservationIndex] значение 1.0f
2364     Завершает вызов без значения
2367   Ветка EType::NamedDiscreteInclusive
2369     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames;
2370     Объявляет — const TArrayView<const FName> ObservationValues = Object.GetNamedDiscreteInclusive(ObjectElement).ElementNames;
2371     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) >= ObservationValues.Num())
2372     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == OutObservationVector.Num())
2375     Цикл — for (int32 ObservationValueIdx = 0; ObservationValueIdx < ObservationValues.Num(); ObservationValueIdx++)
2377       Объявляет — const int32 ObservationIndex = SchemaNames.Find(ObservationValues[ObservationValueIdx]);
2378       Вызывает check(ObservationIndex != INDEX_NONE)
2379       Записывает в OutObservationVector[ObservationIndex] значение 1.0f
2381     Завершает вызов без значения
2384   Ветка EType::And
2388     Объявляет — const FSchemaAndParameters SchemaParameters = Schema.GetAnd(SchemaElement);
2389     Объявляет — const FObjectAndParameters ObjectParameters = Object.GetAnd(ObjectElement);
2390     Вызывает check(SchemaParameters.Elements.Num() == ObjectParameters.Elements.Num())
2394     Объявляет — int32 SubElementOffset = 0;
2396     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaParameters.Elements.Num(); SchemaElementIdx++)
2398       Объявляет — const int32 ObjectElementIndex = ObjectParameters.ElementNames.Find(SchemaParameters.ElementNames[SchemaElementIdx]);
2399       Вызывает check(ObjectElementIndex != INDEX_NONE)
2401       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(SchemaParameters.Elements[SchemaElementIdx]);
2403       Вызывает SetVectorFromObject( OutObservationVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIdx], Object, ObjectParameters.Elements[ObjectElementIndex])
2410       Обновляет SubElementOffset операцией += с SubElementSize
2413     Вызывает check(SubElementOffset == OutObservationVector.Num())
2414     Завершает вызов без значения
2417   Ветка EType::OrExclusive
2421     Объявляет — const FSchemaOrExclusiveParameters SchemaParameters = Schema.GetOrExclusive(SchemaElement);
2422     Объявляет — const FObjectOrExclusiveParameters ObjectParameters = Object.GetOrExclusive(ObjectElement);
2424     Объявляет — const int32 SchemaElementIndex = SchemaParameters.ElementNames.Find(ObjectParameters.ElementName);
2425     Вызывает check(SchemaElementIndex != INDEX_NONE)
2429     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(SchemaParameters.Elements[SchemaElementIndex]);
2431     Вызывает SetVectorFromObject( OutObservationVector.Slice(0, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIndex], Object, ObjectParameters.Element)
2440     Объявляет — const int32 MaxSubElementSize = Private::GetMaxObservationVectorSize(Schema, SchemaParameters.Elements);
2442     Записывает в OutObservationVector[MaxSubElementSize + SchemaElementIndex] значение 1.0f
2444     Вызывает check(OutObservationVector.Num() == MaxSubElementSize + SchemaParameters.Elements.Num())
2445     Завершает вызов без значения
2448   Ветка EType::OrInclusive
2452     Объявляет — const FSchemaOrInclusiveParameters SchemaParameters = Schema.GetOrInclusive(SchemaElement);
2453     Объявляет — const FObjectOrInclusiveParameters ObjectParameters = Object.GetOrInclusive(ObjectElement);
2454     Вызывает check(ObjectParameters.Elements.Num() <= SchemaParameters.Elements.Num())
2458     Объявляет — int32 SubElementOffset = 0;
2460     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaParameters.Elements.Num(); SchemaElementIdx++)
2462       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(SchemaParameters.Elements[SchemaElementIdx]);
2463       Объявляет — const int32 ObjectElementIdx = ObjectParameters.ElementNames.Find(SchemaParameters.ElementNames[SchemaElementIdx]);
2465       Если (ObjectElementIdx != INDEX_NONE)
2467         Вызывает SetVectorFromObject( OutObservationVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIdx], Object, ObjectParameters.Elements[ObjectElementIdx])
2475       Обновляет SubElementOffset операцией += с SubElementSize
2480     Вызывает check(SubElementOffset + SchemaParameters.Elements.Num() == OutObservationVector.Num())
2482     Цикл — for (int32 ObjectElementIdx = 0; ObjectElementIdx < ObjectParameters.Elements.Num(); ObjectElementIdx++)
2484       Объявляет — const int32 SchemaElementIdx = SchemaParameters.ElementNames.Find(ObjectParameters.ElementNames[ObjectElementIdx]);
2485       Вызывает check(SchemaElementIdx != INDEX_NONE)
2487       Записывает в OutObservationVector[SubElementOffset + SchemaElementIdx] значение 1.0f
2490     Завершает вызов без значения
2493   Ветка EType::Array
2497     Объявляет — const FSchemaArrayParameters SchemaParameters = Schema.GetArray(SchemaElement);
2498     Объявляет — const FObjectArrayParameters ObjectParameters = Object.GetArray(ObjectElement);
2499     Вызывает check(SchemaParameters.Num == ObjectParameters.Elements.Num())
2503     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(SchemaParameters.Element);
2505     Цикл — for (int32 ElementIdx = 0; ElementIdx < SchemaParameters.Num; ElementIdx++)
2507       Вызывает SetVectorFromObject( OutObservationVector.Slice(ElementIdx * SubElementSize, SubElementSize), Schema, SchemaParameters.Element, Object, ObjectParameters.Elements[ElementIdx])
2515     Завершает вызов без значения
2518   Ветка EType::Set
2522     Объявляет — const FSchemaSetParameters SchemaParameters = Schema.GetSet(SchemaElement);
2523     Объявляет — const FObjectSetParameters ObjectParameters = Object.GetSet(ObjectElement);
2524     Вызывает check(SchemaParameters.MaxNum >= ObjectParameters.Elements.Num())
2528     Объявляет — int32 SubElementOffset = 0;
2530     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(SchemaParameters.Element);
2532     Цикл — for (int32 ElementIdx = 0; ElementIdx < ObjectParameters.Elements.Num(); ElementIdx++)
2534       Вызывает SetVectorFromObject( OutObservationVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Element, Object, ObjectParameters.Elements[ElementIdx])
2541       Обновляет SubElementOffset операцией += с SubElementSize
2544     Записывает в SubElementOffset значение SubElementSize * SchemaParameters.MaxNum
2548     Вызывает Array::Set(OutObservationVector.Slice(SubElementOffset, ObjectParameters.Elements.Num()), 1.0f)
2550     Вызывает check(SubElementOffset + SchemaParameters.MaxNum == OutObservationVector.Num())
2551     Завершает вызов без значения
2554   Ветка EType::Encoding
2556     Объявляет — const FSchemaEncodingParameters SchemaParameters = Schema.GetEncoding(SchemaElement);
2557     Объявляет — const FObjectEncodingParameters ObjectParameters = Object.GetEncoding(ObjectElement);
2559     Вызывает SetVectorFromObject( OutObservationVector, Schema, SchemaParameters.Element, Object, ObjectParameters.Element)
2566     Завершает вызов без значения
2569   Ветка EType::Conv1d
2571     Объявляет — const FSchemaConv1dParameters SchemaParameters = Schema.GetConv1d(SchemaElement);
2572     Объявляет — const FObjectConv1dParameters ObjectParameters = Object.GetConv1d(ObjectElement);
2574     Вызывает SetVectorFromObject( OutObservationVector, Schema, SchemaParameters.Element, Object, ObjectParameters.Element)
2581     Завершает вызов без значения
2584   Ветка EType::Conv2d
2586     Объявляет — const FSchemaConv2dParameters SchemaParameters = Schema.GetConv2d(SchemaElement);
2587     Объявляет — const FObjectConv2dParameters ObjectParameters = Object.GetConv2d(ObjectElement);
2589     Вызывает SetVectorFromObject( OutObservationVector, Schema, SchemaParameters.Element, Object, ObjectParameters.Element)
2596     Завершает вызов без значения
2600   Ветка EType::Sparse
2602     Объявляет — const TArrayView<const int32> ObservationValues = Object.GetSparse(ObjectElement).DiscreteIndices;
2603     Объявляет — const TArrayView<const float> ObservationWeights = Object.GetSparse(ObjectElement).Values;
2604     Вызывает check(ObservationValues.Num() == ObservationWeights.Num())
2605     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) >= ObservationValues.Num())
2606     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) >= ObservationWeights.Num())
2607     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == OutObservationVector.Num())
2611     Цикл — for (int32 ObservationValueIdx = 0; ObservationValueIdx < ObservationValues.Num(); ObservationValueIdx++)
2613       Вызывает check(Schema.GetObservationVectorSize(SchemaElement) > ObservationValues[ObservationValueIdx] && ObservationValues[ObservationValueIdx] >= 0)
2614       Записывает в OutObservationVector[ObservationValues[ObservationValueIdx]] значение ObservationWeights[ObservationValueIdx]
2617     Завершает вызов без значения
2620   Ветка EType::NamedSparse
2622     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedSparse(SchemaElement).ElementNames;
2623     Объявляет — const TArrayView<const FName> ObservationValues = Object.GetNamedSparse(ObjectElement).ElementNames;
2624     Объявляет — const TArrayView<const float> ObservationWeights = Object.GetNamedSparse(ObjectElement).Values;
2625     Вызывает check(ObservationValues.Num() == ObservationWeights.Num())
2626     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) >= ObservationValues.Num())
2627     Вызывает check(Schema.GetObservationVectorSize(SchemaElement) == OutObservationVector.Num())
2630     Цикл — for (int32 ObservationValueIdx = 0; ObservationValueIdx < ObservationValues.Num(); ObservationValueIdx++)
2632       Объявляет — const int32 ObservationIndex = SchemaNames.Find(ObservationValues[ObservationValueIdx]);
2633       Вызывает check(ObservationIndex != INDEX_NONE)
2634       Записывает в OutObservationVector[ObservationIndex] значение ObservationWeights[ObservationValueIdx]
2636     Завершает вызов без значения
2639   Ветка default
2641     Вызывает checkNoEntry()
2642     Завершает вызов без значения
```

<a id="sym-254698"></a>

## UE::Learning::Observation::GetObjectFromVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 2648 · function

```
void UE::Learning::Observation::GetObjectFromVector(FObject & OutObject,FObjectElement & OutObjectElement,const FSchema & Schema,const FSchemaElement SchemaElement,const TLearningArrayView<1,const float> ObservationVector)
```

AST · строки 2648–3065

```
2655 Вызывает check(Schema.IsValid(SchemaElement))
2659 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
2660 Объявляет — const FName SchemaElementTag = Schema.GetTag(SchemaElement);
2664 Объявляет — const int32 ObservationVectorSize = ObservationVector.Num();
2665 Вызывает check(ObservationVectorSize == Schema.GetObservationVectorSize(SchemaElement))
2669 Выбор ветви — switch (SchemaElementType)
2672   Ветка EType::Null
2674     Записывает в OutObjectElement значение OutObject.CreateNull(SchemaElementTag)
2675     Завершает вызов без значения
2678   Ветка EType::Continuous
2680     Объявляет — const FSchemaContinuousParameters SchemaParameters = Schema.GetContinuous(SchemaElement);
2681     Вызывает check(ObservationVectorSize == SchemaParameters.Num)
2683     Объявляет — const int32 ValueNum = SchemaParameters.Num;
2685     Объявляет — TLearningArray<1, float, TInlineAllocator<32>> ObservationValues;
2686     Вызывает ObservationValues.SetNumUninitialized({ ValueNum })
2688     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2690       Объявляет — float Value = ObservationVector[ValueIdx];
2692       Если (SchemaParameters.NormalizationOption == ENormalization::Manual)
2694         Объявляет — const float StdDev = FMath::Max(SchemaParameters.Scales[ValueIdx], UE_SMALL_NUMBER);
2695         Обновляет Value операцией *= с StdDev
2696         Обновляет Value операцией += с SchemaParameters.Offsets[ValueIdx]
2698       Записывает в ObservationValues[ValueIdx] значение Value
2701     Записывает в OutObjectElement значение OutObject.CreateContinuous({ MakeArrayView(ObservationValues.GetData(), ObservationValues.Num()) }, SchemaElementTag)
2702     Завершает вызов без значения
2705   Ветка EType::DiscreteExclusive
2707     Вызывает check(ObservationVectorSize == Schema.GetDiscreteExclusive(SchemaElement).Num)
2710     Объявляет — int32 ExclusiveIndex = INDEX_NONE;
2711     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
2713       Вызывает check(ObservationVector[Idx] == 0.0f || ObservationVector[Idx] == 1.0f)
2714       Если (ObservationVector[Idx])
2716         Записывает в ExclusiveIndex значение Idx
2717         Выходит из ближайшего цикла или switch — break;
2720     Вызывает check(ExclusiveIndex != INDEX_NONE)
2722     Записывает в OutObjectElement значение OutObject.CreateDiscreteExclusive({ ExclusiveIndex }, SchemaElementTag)
2723     Завершает вызов без значения
2726   Ветка EType::DiscreteInclusive
2728     Вызывает check(ObservationVectorSize == Schema.GetDiscreteInclusive(SchemaElement).Num)
2731     Объявляет — TArray<int32, TInlineAllocator<8>> InclusiveIndices;
2732     Вызывает InclusiveIndices.Reserve(ObservationVectorSize)
2733     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
2735       Вызывает check(ObservationVector[Idx] == 0.0f || ObservationVector[Idx] == 1.0f)
2736       Если (ObservationVector[Idx])
2738         Вызывает InclusiveIndices.Add(Idx)
2742     Записывает в OutObjectElement значение OutObject.CreateDiscreteInclusive({ InclusiveIndices }, SchemaElementTag)
2743     Завершает вызов без значения
2747   Ветка EType::NamedDiscreteExclusive
2749     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames;
2750     Вызывает check(ObservationVectorSize == Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames.Num())
2753     Объявляет — FName ExclusiveName = NAME_None;
2754     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
2756       Вызывает check(ObservationVector[Idx] == 0.0f || ObservationVector[Idx] == 1.0f)
2757       Если (ObservationVector[Idx])
2759         Записывает в ExclusiveName значение SchemaNames[Idx]
2760         Выходит из ближайшего цикла или switch — break;
2763     Вызывает check(ExclusiveName != NAME_None)
2765     Записывает в OutObjectElement значение OutObject.CreateNamedDiscreteExclusive({ ExclusiveName }, SchemaElementTag)
2766     Завершает вызов без значения
2769   Ветка EType::NamedDiscreteInclusive
2771     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames;
2772     Вызывает check(ObservationVectorSize == Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames.Num())
2775     Объявляет — TArray<FName, TInlineAllocator<8>> InclusiveNames;
2776     Вызывает InclusiveNames.Reserve(ObservationVectorSize)
2777     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
2779       Вызывает check(ObservationVector[Idx] == 0.0f || ObservationVector[Idx] == 1.0f)
2780       Если (ObservationVector[Idx])
2782         Вызывает InclusiveNames.Add(SchemaNames[Idx])
2786     Записывает в OutObjectElement значение OutObject.CreateNamedDiscreteInclusive({ InclusiveNames }, SchemaElementTag)
2787     Завершает вызов без значения
2790   Ветка EType::And
2792     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
2796     Объявляет — TArray<FObjectElement, TInlineAllocator<8>> SubElements;
2797     Вызывает SubElements.SetNumUninitialized(Parameters.Elements.Num())
2799     Объявляет — int32 SubElementOffset = 0;
2800     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
2802       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
2804       Вызывает GetObjectFromVector( OutObject, SubElements[SchemaElementIdx], Schema, Parameters.Elements[SchemaElementIdx], ObservationVector.Slice(SubElementOffset, SubElementSize))
2811       Обновляет SubElementOffset операцией += с SubElementSize
2813     Вызывает check(SubElementOffset == ObservationVectorSize)
2815     Записывает в OutObjectElement значение OutObject.CreateAnd({ Parameters.ElementNames, SubElements }, SchemaElementTag)
2816     Завершает вызов без значения
2819   Ветка EType::OrExclusive
2821     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
2825     Объявляет — const int32 MaxSubElementSize = Private::GetMaxObservationVectorSize(Schema, Parameters.Elements);
2827     Объявляет — int32 SchemaElementIndex = INDEX_NONE;
2828     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
2830       Вызывает check(ObservationVector[MaxSubElementSize + SubElementIdx] == 0.0f || ObservationVector[MaxSubElementSize + SubElementIdx] == 1.0f)
2831       Если (ObservationVector[MaxSubElementSize + SubElementIdx])
2833         Записывает в SchemaElementIndex значение SubElementIdx
2834         Выходит из ближайшего цикла или switch — break;
2837     Вызывает check(SchemaElementIndex != INDEX_NONE)
2841     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIndex]);
2843     Объявляет — FObjectElement SubElement;
2844     Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Elements[SchemaElementIndex], ObservationVector.Slice(0, SubElementSize))
2851     Записывает в OutObjectElement значение OutObject.CreateOrExclusive({ Parameters.ElementNames[SchemaElementIndex], SubElement }, SchemaElementTag)
2852     Завершает вызов без значения
2855   Ветка EType::OrInclusive
2857     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
2861     Объявляет — const int32 TotalSubElementSize = Private::GetTotalObservationVectorSize(Schema, Parameters.Elements);
2865     Объявляет — TArray<FName, TInlineAllocator<8>> SubElementNames;
2866     Объявляет — TArray<FObjectElement, TInlineAllocator<8>> SubElements;
2867     Вызывает SubElementNames.Reserve(Parameters.Elements.Num())
2868     Вызывает SubElements.Reserve(Parameters.Elements.Num())
2870     Объявляет — int32 SubElementOffset = 0;
2871     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
2873       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SubElementIdx]);
2875       Вызывает check( ObservationVector[TotalSubElementSize + SubElementIdx] == 0.0f || ObservationVector[TotalSubElementSize + SubElementIdx] == 1.0f)
2879       Если (ObservationVector[TotalSubElementSize + SubElementIdx] == 1.0f)
2881         Объявляет — FObjectElement SubElement;
2882         Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Elements[SubElementIdx], ObservationVector.Slice(SubElementOffset, SubElementSize))
2889         Вызывает SubElementNames.Add(Parameters.ElementNames[SubElementIdx])
2890         Вызывает SubElements.Add(SubElement)
2893       Обновляет SubElementOffset операцией += с SubElementSize
2895     Вызывает check(SubElementOffset + Parameters.Elements.Num() == ObservationVectorSize)
2897     Записывает в OutObjectElement значение OutObject.CreateOrInclusive({ SubElementNames, SubElements }, SchemaElementTag)
2898     Завершает вызов без значения
2901   Ветка EType::Array
2903     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
2905     Объявляет — TArray<FObjectElement, TInlineAllocator<8>> SubElements;
2906     Вызывает SubElements.SetNumUninitialized(Parameters.Num)
2910     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
2912     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Num; ElementIdx++)
2914       Вызывает GetObjectFromVector( OutObject, SubElements[ElementIdx], Schema, Parameters.Element, ObservationVector.Slice(ElementIdx * SubElementSize, SubElementSize))
2922     Записывает в OutObjectElement значение OutObject.CreateArray({ SubElements }, SchemaElementTag)
2923     Завершает вызов без значения
2926   Ветка EType::Set
2928     Объявляет — const FSchemaSetParameters Parameters = Schema.GetSet(SchemaElement);
2930     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
2934     Объявляет — TArray<FObjectElement, TInlineAllocator<8>> SubElements;
2935     Вызывает SubElements.Reserve(Parameters.MaxNum)
2937     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.MaxNum; SubElementIdx++)
2939       Вызывает check( ObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f || ObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 1.0f)
2943       Если (ObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f)
2945         Выходит из ближайшего цикла или switch — break;
2948       Объявляет — FObjectElement SubElement;
2950       Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Element, ObservationVector.Slice(SubElementIdx * SubElementSize, SubElementSize))
2957       Вызывает SubElements.Add(SubElement)
2960     Записывает в OutObjectElement значение OutObject.CreateSet({ SubElements }, SchemaElementTag)
2961     Завершает вызов без значения
2964   Ветка EType::Encoding
2966     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
2968     Объявляет — FObjectElement SubElement;
2969     Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Element, ObservationVector)
2976     Записывает в OutObjectElement значение OutObject.CreateEncoding({ SubElement }, SchemaElementTag)
2977     Завершает вызов без значения
2980   Ветка EType::Conv1d
2982     Объявляет — const FSchemaConv1dParameters Parameters = Schema.GetConv1d(SchemaElement);
2984     Объявляет — FObjectElement SubElement;
2985     Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Element, ObservationVector)
2992     Записывает в OutObjectElement значение OutObject.CreateConv1d({ SubElement }, SchemaElementTag)
2993     Завершает вызов без значения
2996   Ветка EType::Conv2d
2998     Объявляет — const FSchemaConv2dParameters Parameters = Schema.GetConv2d(SchemaElement);
3000     Объявляет — FObjectElement SubElement;
3001     Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Element, ObservationVector)
3008     Записывает в OutObjectElement значение OutObject.CreateConv2d({ SubElement }, SchemaElementTag)
3009     Завершает вызов без значения
3013   Ветка EType::Sparse
3015     Вызывает check(ObservationVectorSize == Schema.GetSparse(SchemaElement).Num)
3018     Объявляет — TArray<int32, TInlineAllocator<8>> InclusiveIndices;
3019     Объявляет — TArray<float, TInlineAllocator<8>> InclusiveValues;
3020     Вызывает InclusiveIndices.Reserve(ObservationVectorSize)
3021     Вызывает InclusiveValues.Reserve(ObservationVectorSize)
3022     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3024       Если (ObservationVector[Idx] != 0.0f)
3026         Вызывает InclusiveIndices.Add(Idx)
3027         Вызывает InclusiveValues.Add(ObservationVector[Idx])
3031     Записывает в OutObjectElement значение OutObject.CreateSparse({ InclusiveIndices, InclusiveValues }, SchemaElementTag)
3032     Завершает вызов без значения
3035   Ветка EType::NamedSparse
3037     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedSparse(SchemaElement).ElementNames;
3038     Вызывает check(ObservationVectorSize == Schema.GetNamedSparse(SchemaElement).ElementNames.Num())
3041     Объявляет — TArray<FName, TInlineAllocator<8>> InclusiveNames;
3042     Объявляет — TArray<float, TInlineAllocator<8>> InclusiveValues;
3043     Вызывает InclusiveNames.Reserve(ObservationVectorSize)
3044     Вызывает InclusiveValues.Reserve(ObservationVectorSize)
3045     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3047       Если (ObservationVector[Idx] != 0.0f)
3049         Вызывает InclusiveNames.Add(SchemaNames[Idx])
3050         Вызывает InclusiveValues.Add(ObservationVector[Idx])
3054     Записывает в OutObjectElement значение OutObject.CreateNamedSparse({ InclusiveNames, InclusiveValues }, SchemaElementTag)
3055     Завершает вызов без значения
3058   Ветка default
3060     Вызывает checkNoEntry()
3061     Записывает в OutObjectElement значение FObjectElement()
3062     Завершает вызов без значения
```

<a id="sym-254699"></a>

## UE::Learning::Observation::GetContinuousObservationVectorMask

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3067 · function

```
void UE::Learning::Observation::GetContinuousObservationVectorMask(TLearningArrayView<1,bool> OutObservationVectorMask,const TLearningArrayView<1,const float> InObservationVector,const FSchema & Schema,const FSchemaElement SchemaElement)
```

AST · строки 3067–3293

```
3073 Вызывает check(Schema.IsValid(SchemaElement))
3075 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
3077 Объявляет — const int32 ObservationVectorSize = OutObservationVectorMask.Num();
3078 Вызывает check(ObservationVectorSize == Schema.GetObservationVectorSize(SchemaElement))
3080 Вызывает Array::Zero(OutObservationVectorMask)
3082 Выбор ветви — switch (SchemaElementType)
3085   Ветка EType::Null
3087     Завершает вызов без значения
3090   Ветка EType::Continuous
3092     Вызывает check(ObservationVectorSize == Schema.GetContinuous(SchemaElement).Num)
3093     Вызывает Array::Set(OutObservationVectorMask, true)
3094     Завершает вызов без значения
3097   Ветка EType::DiscreteExclusive
3099     Завершает вызов без значения
3102   Ветка EType::DiscreteInclusive
3104     Завершает вызов без значения
3107   Ветка EType::NamedDiscreteExclusive
3109     Завершает вызов без значения
3112   Ветка EType::NamedDiscreteInclusive
3114     Завершает вызов без значения
3117   Ветка EType::And
3119     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
3121     Объявляет — int32 SubElementOffset = 0;
3122     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3124       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
3126       Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask.Slice(SubElementOffset, SubElementSize), InObservationVector.Slice(SubElementOffset, SubElementSize), Schema, Parameters.Elements[SchemaElementIdx])
3132       Обновляет SubElementOffset операцией += с SubElementSize
3134     Вызывает check(SubElementOffset == ObservationVectorSize)
3136     Завершает вызов без значения
3139   Ветка EType::OrExclusive
3141     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
3142     Объявляет — const int32 MaxSubElementSize = Private::GetMaxObservationVectorSize(Schema, Parameters.Elements);
3144     Объявляет — int32 SchemaElementIndex = INDEX_NONE;
3145     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
3147       Вызывает check(InObservationVector[MaxSubElementSize + SubElementIdx] == 0.0f || InObservationVector[MaxSubElementSize + SubElementIdx] == 1.0f)
3148       Если (InObservationVector[MaxSubElementSize + SubElementIdx])
3150         Записывает в SchemaElementIndex значение SubElementIdx
3151         Выходит из ближайшего цикла или switch — break;
3154     Вызывает check(SchemaElementIndex != INDEX_NONE)
3156     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIndex]);
3158     Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask.Slice(0, SubElementSize), InObservationVector.Slice(0, SubElementSize), Schema, Parameters.Elements[SchemaElementIndex])
3164     Завершает вызов без значения
3167   Ветка EType::OrInclusive
3169     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
3170     Объявляет — const int32 TotalSubElementSize = Private::GetTotalObservationVectorSize(Schema, Parameters.Elements);
3172     Объявляет — int32 SubElementOffset = 0;
3173     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
3175       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SubElementIdx]);
3177       Вызывает check( InObservationVector[TotalSubElementSize + SubElementIdx] == 0.0f || InObservationVector[TotalSubElementSize + SubElementIdx] == 1.0f)
3181       Если (InObservationVector[TotalSubElementSize + SubElementIdx] == 1.0f)
3183         Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask.Slice(SubElementOffset, SubElementSize), InObservationVector.Slice(SubElementOffset, SubElementSize), Schema, Parameters.Elements[SubElementIdx])
3190       Обновляет SubElementOffset операцией += с SubElementSize
3192     Вызывает check(SubElementOffset + Parameters.Elements.Num() == ObservationVectorSize)
3194     Завершает вызов без значения
3197   Ветка EType::Array
3199     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
3200     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
3202     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Num; ElementIdx++)
3204       Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask.Slice(ElementIdx * SubElementSize, SubElementSize), InObservationVector.Slice(ElementIdx * SubElementSize, SubElementSize), Schema, Parameters.Element)
3211     Завершает вызов без значения
3214   Ветка EType::Set
3216     Объявляет — const FSchemaSetParameters Parameters = Schema.GetSet(SchemaElement);
3217     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
3219     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.MaxNum; SubElementIdx++)
3221       Вызывает check( InObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f || InObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 1.0f)
3225       Если (InObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f)
3227         Выходит из ближайшего цикла или switch — break;
3230       Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask.Slice(SubElementIdx* SubElementSize, SubElementSize), InObservationVector.Slice(SubElementIdx* SubElementSize, SubElementSize), Schema, Parameters.Element)
3237     Завершает вызов без значения
3240   Ветка EType::Encoding
3242     Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask, InObservationVector, Schema, Schema.GetEncoding(SchemaElement).Element)
3248     Завершает вызов без значения
3251   Ветка EType::Conv1d
3253     Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask, InObservationVector, Schema, Schema.GetConv1d(SchemaElement).Element)
3259     Завершает вызов без значения
3262   Ветка EType::Conv2d
3264     Вызывает GetContinuousObservationVectorMask( OutObservationVectorMask, InObservationVector, Schema, Schema.GetConv2d(SchemaElement).Element)
3270     Завершает вызов без значения
3273   Ветка EType::Sparse
3275     Вызывает check(ObservationVectorSize == Schema.GetSparse(SchemaElement).Num)
3276     Вызывает Array::Set(OutObservationVectorMask, true)
3277     Завершает вызов без значения
3280   Ветка EType::NamedSparse
3282     Вызывает check(ObservationVectorSize == Schema.GetNamedSparse(SchemaElement).ElementNames.Num())
3283     Вызывает Array::Set(OutObservationVectorMask, true)
3284     Завершает вызов без значения
3287   Ветка default
3289     Вызывает checkNoEntry()
3290     Завершает вызов без значения
```

<a id="sym-254700"></a>

## UE::Learning::Observation::InitObservationDistributionMinMax

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3295 · function

```
void UE::Learning::Observation::InitObservationDistributionMinMax(TLearningArrayView<1,float> OutObservationDistributionMin,TLearningArrayView<1,float> OutObservationDistributionMax)
```

AST · строки 3295–3301

```
3299 Вызывает Array::Set(OutObservationDistributionMin, +UE_MAX_FLT)
3300 Вызывает Array::Set(OutObservationDistributionMax, -UE_MAX_FLT)
```

<a id="sym-254701"></a>

## UE::Learning::Observation::FitObservationDistributionMinMax

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3303 · function

```
void UE::Learning::Observation::FitObservationDistributionMinMax(TLearningArrayView<1,float> InOutObservationDistributionMin,TLearningArrayView<1,float> InOutObservationDistributionMax,const TLearningArrayView<1,const float> InObservationVector,const FSchema & Schema,const FSchemaElement SchemaElement)
```

AST · строки 3303–3548

```
3310 Вызывает check(Schema.IsValid(SchemaElement))
3312 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
3314 Объявляет — const int32 ObservationVectorSize = InObservationVector.Num();
3315 Объявляет — const int32 ObservationDistributionVectorSize = InOutObservationDistributionMin.Num();
3316 Вызывает check(ObservationVectorSize == Schema.GetObservationVectorSize(SchemaElement))
3317 Вызывает check(ObservationDistributionVectorSize == Schema.GetObservationDistributionVectorSize(SchemaElement))
3319 Выбор ветви — switch (SchemaElementType)
3322   Ветка EType::Null
3323   Ветка EType::DiscreteExclusive
3324   Ветка EType::DiscreteInclusive
3325   Ветка EType::NamedDiscreteExclusive
3326   Ветка EType::NamedDiscreteInclusive
3328     Завершает вызов без значения
3331   Ветка EType::Continuous
3333     Вызывает check(ObservationVectorSize == Schema.GetContinuous(SchemaElement).Num)
3334     Вызывает check(ObservationVectorSize == ObservationDistributionVectorSize)
3335     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3337       Записывает в InOutObservationDistributionMin[Idx] значение FMath::Min(InOutObservationDistributionMin[Idx], InObservationVector[Idx])
3338       Записывает в InOutObservationDistributionMax[Idx] значение FMath::Max(InOutObservationDistributionMax[Idx], InObservationVector[Idx])
3340     Завершает вызов без значения
3343   Ветка EType::And
3345     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
3347     Объявляет — int32 SubElementOffset = 0;
3348     Объявляет — int32 SubElementDistributionOffset = 0;
3349     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3351       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
3352       Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Elements[SchemaElementIdx]);
3354       Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin.Slice(SubElementDistributionOffset, SubElementDistributionSize), InOutObservationDistributionMax.Slice(SubElementDistributionOffset, SubElementDistributionSize), InObservationVector.Slice(SubElementOffset, SubElementSize), Schema, Parameters.Elements[SchemaElementIdx])
3361       Обновляет SubElementOffset операцией += с SubElementSize
3362       Обновляет SubElementDistributionOffset операцией += с SubElementDistributionSize
3364     Вызывает check(SubElementOffset == ObservationVectorSize)
3365     Вызывает check(SubElementDistributionOffset == ObservationDistributionVectorSize)
3367     Завершает вызов без значения
3370   Ветка EType::OrExclusive
3372     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
3373     Объявляет — const int32 MaxSubElementSize = Private::GetMaxObservationVectorSize(Schema, Parameters.Elements);
3375     Объявляет — int32 SubElementDistributionOffset = 0;
3376     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3378       Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Elements[SchemaElementIdx]);
3380       Вызывает check(InObservationVector[MaxSubElementSize + SchemaElementIdx] == 0.0f || InObservationVector[MaxSubElementSize + SchemaElementIdx] == 1.0f)
3381       Если (InObservationVector[MaxSubElementSize + SchemaElementIdx])
3383         Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
3385         Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin.Slice(SubElementDistributionOffset, SubElementDistributionSize), InOutObservationDistributionMax.Slice(SubElementDistributionOffset, SubElementDistributionSize), InObservationVector.Slice(0, SubElementSize), Schema, Parameters.Elements[SchemaElementIdx])
3392         Выходит из ближайшего цикла или switch — break;
3395       Обновляет SubElementDistributionOffset операцией += с SubElementDistributionSize
3398     Завершает вызов без значения
3401   Ветка EType::OrInclusive
3403     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
3404     Объявляет — const int32 TotalSubElementSize = Private::GetTotalObservationVectorSize(Schema, Parameters.Elements);
3406     Объявляет — int32 SubElementOffset = 0;
3407     Объявляет — int32 SubElementDistributionOffset = 0;
3408     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3410       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
3411       Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Elements[SchemaElementIdx]);
3413       Вызывает check( InObservationVector[TotalSubElementSize + SchemaElementIdx] == 0.0f || InObservationVector[TotalSubElementSize + SchemaElementIdx] == 1.0f)
3417       Если (InObservationVector[TotalSubElementSize + SchemaElementIdx] == 1.0f)
3419         Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin.Slice(SubElementDistributionOffset, SubElementDistributionSize), InOutObservationDistributionMax.Slice(SubElementDistributionOffset, SubElementDistributionSize), InObservationVector.Slice(SubElementOffset, SubElementSize), Schema, Parameters.Elements[SchemaElementIdx])
3427       Обновляет SubElementOffset операцией += с SubElementSize
3428       Обновляет SubElementDistributionOffset операцией += с SubElementDistributionSize
3430     Вызывает check(SubElementOffset + Parameters.Elements.Num() == ObservationVectorSize)
3431     Вызывает check(SubElementDistributionOffset + Parameters.Elements.Num() == ObservationDistributionVectorSize)
3433     Завершает вызов без значения
3436   Ветка EType::Array
3438     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
3439     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
3440     Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Element);
3442     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Num; ElementIdx++)
3444       Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin.Slice(ElementIdx * SubElementDistributionSize, SubElementDistributionSize), InOutObservationDistributionMax.Slice(ElementIdx * SubElementDistributionSize, SubElementDistributionSize), InObservationVector.Slice(ElementIdx * SubElementSize, SubElementSize), Schema, Parameters.Element)
3452     Завершает вызов без значения
3455   Ветка EType::Set
3457     Объявляет — const FSchemaSetParameters Parameters = Schema.GetSet(SchemaElement);
3458     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
3460     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.MaxNum; SubElementIdx++)
3462       Вызывает check( InObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f || InObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 1.0f)
3466       Если (InObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f)
3468         Выходит из ближайшего цикла или switch — break;
3471       Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin, InOutObservationDistributionMax, InObservationVector.Slice(SubElementIdx * SubElementSize, SubElementSize), Schema, Parameters.Element)
3479     Завершает вызов без значения
3482   Ветка EType::Encoding
3484     Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin, InOutObservationDistributionMax, InObservationVector, Schema, Schema.GetEncoding(SchemaElement).Element)
3491     Завершает вызов без значения
3494   Ветка EType::Conv1d
3496     Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin, InOutObservationDistributionMax, InObservationVector, Schema, Schema.GetConv1d(SchemaElement).Element)
3503     Завершает вызов без значения
3506   Ветка EType::Conv2d
3508     Вызывает FitObservationDistributionMinMax( InOutObservationDistributionMin, InOutObservationDistributionMax, InObservationVector, Schema, Schema.GetConv2d(SchemaElement).Element)
3515     Завершает вызов без значения
3518   Ветка EType::Sparse
3520     Вызывает check(ObservationVectorSize == Schema.GetSparse(SchemaElement).Num)
3521     Вызывает check(ObservationVectorSize == ObservationDistributionVectorSize)
3522     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3524       Записывает в InOutObservationDistributionMin[Idx] значение FMath::Min(InOutObservationDistributionMin[Idx], InObservationVector[Idx])
3525       Записывает в InOutObservationDistributionMax[Idx] значение FMath::Max(InOutObservationDistributionMax[Idx], InObservationVector[Idx])
3527     Завершает вызов без значения
3530   Ветка EType::NamedSparse
3532     Вызывает check(ObservationVectorSize == Schema.GetNamedSparse(SchemaElement).ElementNames.Num())
3533     Вызывает check(ObservationVectorSize == ObservationDistributionVectorSize)
3534     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3536       Записывает в InOutObservationDistributionMin[Idx] значение FMath::Min(InOutObservationDistributionMin[Idx], InObservationVector[Idx])
3537       Записывает в InOutObservationDistributionMax[Idx] значение FMath::Max(InOutObservationDistributionMax[Idx], InObservationVector[Idx])
3539     Завершает вызов без значения
3542   Ветка default
3544     Вызывает checkNoEntry()
3545     Завершает вызов без значения
```

<a id="sym-254702"></a>

## UE::Learning::Observation::ClampToObservationDistributionMinMax

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3550 · function

```
void UE::Learning::Observation::ClampToObservationDistributionMinMax(TLearningArrayView<1,float> InOutObservationVector,const TLearningArrayView<1,const float> ObservationDistributionMin,const TLearningArrayView<1,const float> ObservationDistributionMax,const FSchema & Schema,const FSchemaElement SchemaElement)
```

AST · строки 3550–3801

```
3557 Вызывает check(Schema.IsValid(SchemaElement))
3559 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
3561 Объявляет — const int32 ObservationVectorSize = InOutObservationVector.Num();
3562 Объявляет — const int32 ObservationDistributionVectorSize = ObservationDistributionMin.Num();
3563 Вызывает check(ObservationVectorSize == Schema.GetObservationVectorSize(SchemaElement))
3564 Вызывает check(ObservationDistributionVectorSize == Schema.GetObservationDistributionVectorSize(SchemaElement))
3566 Выбор ветви — switch (SchemaElementType)
3569   Ветка EType::Null
3570   Ветка EType::DiscreteExclusive
3571   Ветка EType::DiscreteInclusive
3572   Ветка EType::NamedDiscreteExclusive
3573   Ветка EType::NamedDiscreteInclusive
3575     Завершает вызов без значения
3578   Ветка EType::Continuous
3580     Вызывает check(ObservationVectorSize == Schema.GetContinuous(SchemaElement).Num)
3581     Вызывает check(ObservationVectorSize == ObservationDistributionVectorSize)
3582     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3584       Записывает в InOutObservationVector[Idx] значение FMath::Clamp( InOutObservationVector[Idx], ObservationDistributionMin[Idx], ObservationDistributionMax[Idx])
3589     Завершает вызов без значения
3592   Ветка EType::And
3594     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
3596     Объявляет — int32 SubElementOffset = 0;
3597     Объявляет — int32 SubElementDistributionOffset = 0;
3598     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3600       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
3601       Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Elements[SchemaElementIdx]);
3603       Вызывает ClampToObservationDistributionMinMax( InOutObservationVector.Slice(SubElementOffset, SubElementSize), ObservationDistributionMin.Slice(SubElementDistributionOffset, SubElementDistributionSize), ObservationDistributionMax.Slice(SubElementDistributionOffset, SubElementDistributionSize), Schema, Parameters.Elements[SchemaElementIdx])
3610       Обновляет SubElementOffset операцией += с SubElementSize
3611       Обновляет SubElementDistributionOffset операцией += с SubElementDistributionSize
3613     Вызывает check(SubElementOffset == ObservationVectorSize)
3614     Вызывает check(SubElementDistributionOffset == ObservationDistributionVectorSize)
3616     Завершает вызов без значения
3619   Ветка EType::OrExclusive
3621     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
3622     Объявляет — const int32 MaxSubElementSize = Private::GetMaxObservationVectorSize(Schema, Parameters.Elements);
3624     Объявляет — int32 SubElementDistributionOffset = 0;
3625     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3627       Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Elements[SchemaElementIdx]);
3629       Вызывает check(InOutObservationVector[MaxSubElementSize + SchemaElementIdx] == 0.0f || InOutObservationVector[MaxSubElementSize + SchemaElementIdx] == 1.0f)
3630       Если (InOutObservationVector[MaxSubElementSize + SchemaElementIdx])
3632         Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
3634         Вызывает ClampToObservationDistributionMinMax( InOutObservationVector.Slice(0, SubElementSize), ObservationDistributionMin.Slice(SubElementDistributionOffset, SubElementDistributionSize), ObservationDistributionMax.Slice(SubElementDistributionOffset, SubElementDistributionSize), Schema, Parameters.Elements[SchemaElementIdx])
3641         Выходит из ближайшего цикла или switch — break;
3644       Обновляет SubElementDistributionOffset операцией += с SubElementDistributionSize
3647     Завершает вызов без значения
3650   Ветка EType::OrInclusive
3652     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
3653     Объявляет — const int32 TotalSubElementSize = Private::GetTotalObservationVectorSize(Schema, Parameters.Elements);
3655     Объявляет — int32 SubElementOffset = 0;
3656     Объявляет — int32 SubElementDistributionOffset = 0;
3657     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3659       Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Elements[SchemaElementIdx]);
3660       Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Elements[SchemaElementIdx]);
3662       Вызывает check( InOutObservationVector[TotalSubElementSize + SchemaElementIdx] == 0.0f || InOutObservationVector[TotalSubElementSize + SchemaElementIdx] == 1.0f)
3666       Если (InOutObservationVector[TotalSubElementSize + SchemaElementIdx] == 1.0f)
3668         Вызывает ClampToObservationDistributionMinMax( InOutObservationVector.Slice(SubElementOffset, SubElementSize), ObservationDistributionMin.Slice(SubElementDistributionOffset, SubElementDistributionSize), ObservationDistributionMax.Slice(SubElementDistributionOffset, SubElementDistributionSize), Schema, Parameters.Elements[SchemaElementIdx])
3676       Обновляет SubElementOffset операцией += с SubElementSize
3677       Обновляет SubElementDistributionOffset операцией += с SubElementDistributionSize
3679     Вызывает check(SubElementOffset + Parameters.Elements.Num() == ObservationVectorSize)
3680     Вызывает check(SubElementDistributionOffset + Parameters.Elements.Num() == ObservationDistributionVectorSize)
3682     Завершает вызов без значения
3685   Ветка EType::Array
3687     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
3688     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
3689     Объявляет — const int32 SubElementDistributionSize = Schema.GetObservationDistributionVectorSize(Parameters.Element);
3691     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Num; ElementIdx++)
3693       Вызывает ClampToObservationDistributionMinMax( InOutObservationVector.Slice(ElementIdx * SubElementSize, SubElementSize), ObservationDistributionMin.Slice(ElementIdx * SubElementDistributionSize, SubElementDistributionSize), ObservationDistributionMax.Slice(ElementIdx * SubElementDistributionSize, SubElementDistributionSize), Schema, Parameters.Element)
3701     Завершает вызов без значения
3704   Ветка EType::Set
3706     Объявляет — const FSchemaSetParameters Parameters = Schema.GetSet(SchemaElement);
3707     Объявляет — const int32 SubElementSize = Schema.GetObservationVectorSize(Parameters.Element);
3709     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.MaxNum; SubElementIdx++)
3711       Вызывает check( InOutObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f || InOutObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 1.0f)
3715       Если (InOutObservationVector[SubElementSize * Parameters.MaxNum + SubElementIdx] == 0.0f)
3717         Выходит из ближайшего цикла или switch — break;
3720       Вызывает ClampToObservationDistributionMinMax( InOutObservationVector.Slice(SubElementIdx * SubElementSize, SubElementSize), ObservationDistributionMin, ObservationDistributionMax, Schema, Parameters.Element)
3728     Завершает вызов без значения
3731   Ветка EType::Encoding
3733     Вызывает ClampToObservationDistributionMinMax( InOutObservationVector, ObservationDistributionMin, ObservationDistributionMax, Schema, Schema.GetEncoding(SchemaElement).Element)
3740     Завершает вызов без значения
3743   Ветка EType::Conv1d
3745     Вызывает ClampToObservationDistributionMinMax( InOutObservationVector, ObservationDistributionMin, ObservationDistributionMax, Schema, Schema.GetConv1d(SchemaElement).Element)
3752     Завершает вызов без значения
3755   Ветка EType::Conv2d
3757     Вызывает ClampToObservationDistributionMinMax( InOutObservationVector, ObservationDistributionMin, ObservationDistributionMax, Schema, Schema.GetConv2d(SchemaElement).Element)
3764     Завершает вызов без значения
3767   Ветка EType::Sparse
3769     Вызывает check(ObservationVectorSize == Schema.GetSparse(SchemaElement).Num)
3770     Вызывает check(ObservationVectorSize == ObservationDistributionVectorSize)
3771     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3773       Записывает в InOutObservationVector[Idx] значение FMath::Clamp( InOutObservationVector[Idx], ObservationDistributionMin[Idx], ObservationDistributionMax[Idx])
3778     Завершает вызов без значения
3781   Ветка EType::NamedSparse
3783     Вызывает check(ObservationVectorSize == Schema.GetNamedSparse(SchemaElement).ElementNames.Num())
3784     Вызывает check(ObservationVectorSize == ObservationDistributionVectorSize)
3785     Цикл — for (int32 Idx = 0; Idx < ObservationVectorSize; Idx++)
3787       Записывает в InOutObservationVector[Idx] значение FMath::Clamp( InOutObservationVector[Idx], ObservationDistributionMin[Idx], ObservationDistributionMax[Idx])
3792     Завершает вызов без значения
3795   Ветка default
3797     Вызывает checkNoEntry()
3798     Завершает вызов без значения
```

<a id="sym-254703"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3805 · function

```
FArchive & operator <<(FArchive & Ar,UE::Learning::Observation::FSchemaElement & SchemaElement)
```

Границы Ctags · строки 3805–3810

```
3807 Операция — Ar << SchemaElement.Generation
3808 Операция — Ar << SchemaElement.Index
3809 Возвращает Ar
```

<a id="sym-254704"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3812 · function

```
FArchive & operator <<(FArchive & Ar,UE::Learning::Observation::FObjectElement & ObjectElement)
```

Границы Ctags · строки 3812–3817

```
3814 Операция — Ar << ObjectElement.Generation
3815 Операция — Ar << ObjectElement.Index
3816 Возвращает Ar
```

<a id="sym-254705"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3818 · function

```
bool operator ==(const UE::Learning::Observation::FSchemaElement & Lhs,const UE::Learning::Observation::FSchemaElement & Rhs)
```

AST · строки 3818–3821

```
3820 Возвращает Lhs.Generation == Rhs.Generation && Lhs.Index == Rhs.Index
```

<a id="sym-254706"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3823 · function

```
bool operator ==(const UE::Learning::Observation::FObjectElement & Lhs,const UE::Learning::Observation::FObjectElement & Rhs)
```

AST · строки 3823–3826

```
3825 Возвращает Lhs.Generation == Rhs.Generation && Lhs.Index == Rhs.Index
```

<a id="sym-254707"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3828 · function

```
uint32 GetTypeHash(const UE::Learning::Observation::FSchemaElement & SchemaElement)
```

Возвращает результат GetTypeHash с аргументами TPair<int32, int32>{ SchemaElement.Generation, SchemaElement.Index }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3828–3831

```
3830 Возвращает GetTypeHash(TPair<int32, int32>{ SchemaElement.Generation, SchemaElement.Index })
```

<a id="sym-254708"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningObservation.cpp, строка 3833 · function

```
uint32 GetTypeHash(const UE::Learning::Observation::FObjectElement & ObjectElement)
```

Возвращает результат GetTypeHash с аргументами TPair<int32, int32>{ ObjectElement.Generation, ObjectElement.Index }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3833–3836

```
3835 Возвращает GetTypeHash(TPair<int32, int32>{ ObjectElement.Generation, ObjectElement.Index })
```

<a id="sym-254709"></a>

## UE::Learning::FOptimizationPlannerBuffer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningOptimizationPlanner.cpp, строка 14 · function

```
void UE::Learning::FOptimizationPlannerBuffer::Resize(const int32 SampleNum,const int32 StepNum,const int32 ActionVectorDimensionNum)
```

AST · строки 14–21

```
19 Вызывает Samples.SetNumUninitialized({ SampleNum, StepNum, ActionVectorDimensionNum })
20 Вызывает Losses.SetNumUninitialized({ SampleNum })
```

<a id="sym-254710"></a>

## UE::Learning::OptimizationPlanner::RunPlan

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningOptimizationPlanner.cpp, строка 25 · function

```
void UE::Learning::OptimizationPlanner::RunPlan(TLearningArrayView<2,float> ActionVectorBuffer,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TLearningArrayView<3,const float> ActionVectors,const FIndexSet Instances)
```

AST · строки 25–56

```
33 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::OptimizationPlanner::RunPlan)
35 Объявляет — const int32 StepNum = ActionVectors.Num<0>();
39 Вызывает ResetFunction(Instances)
43 Цикл — for (int32 StepIdx = 0; StepIdx < StepNum; StepIdx++)
47   Вызывает Array::Copy(ActionVectorBuffer, ActionVectors[StepIdx], Instances)
48   Вызывает Array::Check(ActionVectorBuffer, Instances)
50   Вызывает ActionFunction(Instances)
54   Вызывает UpdateFunction(Instances)
```

<a id="sym-254711"></a>

## UE::Learning::OptimizationPlanner::UpdateOptimizerBest

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningOptimizationPlanner.cpp, строка 58 · function

```
void UE::Learning::OptimizationPlanner::UpdateOptimizerBest(TLearningArrayView<1,float> InOutActionVector,float & InOutBestLoss,const TLearningArrayView<2,const float> ActionVectors,const TLearningArrayView<1,const float> Losses,FRWLock * InOutActionVectorLock,TAtomic<bool> * bActionVectorsUpdatedFlag)
```

AST · строки 58–90

```
66 Объявляет — const int32 LossesNum = Losses.Num();
68 Объявляет — int32 BestIndex = INDEX_NONE;
70 Цикл — for (int32 LossIdx = 0; LossIdx < LossesNum; LossIdx++)
72   Если (Losses[LossIdx] < InOutBestLoss)
74     Записывает в InOutBestLoss значение Losses[LossIdx]
75     Записывает в BestIndex значение LossIdx
79 Если (BestIndex != INDEX_NONE)
81   Объявляет — FScopeNullableWriteLock ScopeLock(InOutActionVectorLock);
83   Вызывает Array::Copy(InOutActionVector, ActionVectors[BestIndex])
85   Если (bActionVectorsUpdatedFlag)
87     Записывает в *bActionVectorsUpdatedFlag значение true
```

<a id="sym-254712"></a>

## UE::Learning::OptimizationPlanner::ComputePlanLosses

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningOptimizationPlanner.cpp, строка 92 · function

```
void UE::Learning::OptimizationPlanner::ComputePlanLosses(FOptimizationPlannerBuffer & OptimizationPlannerBuffer,TLearningArrayView<2,float> ActionVectorBuffer,TLearningArrayView<1,float> RewardBuffer,const int32 StepNum,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TFunctionRef<void (const FIndexSet Instances)> RewardFunction,const FIndexSet SampleInstances)
```

AST · строки 92–146

```
102 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::OptimizationPlanner::ComputePlanLosses)
106 Вызывает Array::Zero(OptimizationPlannerBuffer.Losses)
110 Цикл — for (int32 StepIdx = 0; StepIdx < StepNum; StepIdx++)
114   Объявляет — int32 SampleIdx = 0;
115   Перебор — for (const int32 InstanceIdx : SampleInstances)
117     Вызывает Array::Copy( ActionVectorBuffer[InstanceIdx], OptimizationPlannerBuffer.Samples[SampleIdx][StepIdx])
121     Операция — SampleIdx++
126   Вызывает Array::Check(ActionVectorBuffer, SampleInstances)
127   Вызывает ActionFunction(SampleInstances)
131   Вызывает UpdateFunction(SampleInstances)
135   Вызывает RewardFunction(SampleInstances)
139   Записывает в SampleIdx значение 0
140   Перебор — for (const int32 InstanceIdx : SampleInstances)
142     Обновляет OptimizationPlannerBuffer.Losses[SampleIdx] операцией -= с RewardBuffer[InstanceIdx] / StepNum
143     Операция — SampleIdx++
```

<a id="sym-254713"></a>

## UE::Learning::OptimizationPlanner::Plan

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningOptimizationPlanner.cpp, строка 148 · function

```
void UE::Learning::OptimizationPlanner::Plan(TLearningArrayView<2,float> InOutActionVectors,FOptimizationPlannerBuffer & OptimizationPlannerBuffer,IOptimizer & Optimizer,TLearningArrayView<2,float> ActionVectorBuffer,TLearningArrayView<1,float> RewardBuffer,const int32 IterationNum,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TFunctionRef<void (const FIndexSet Instances)> RewardFunction,const FIndexSet SampleInstances,const ELogSetting LogSettings,FProgress * Progress,FRWLock * ActionVectorsLock,TAtomic<bool> * bActionVectorsUpdatedFlag)
```

AST · строки 148–224

```
165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::OptimizationPlanner::Plan)
167 Вызывает checkf(OptimizationPlannerBuffer.Samples.Num<0>() == SampleInstances.Num(), TEXT("Number of samples in OptimizationPlannerBuffer (%lli) must match the number of SampleInstances (%i)."), OptimizationPlannerBuffer.Samples.Num<0>(), SampleInstances.Num())
171 Вызывает checkf(OptimizationPlannerBuffer.Samples.Num<1>() == InOutActionVectors.Num<0>(), TEXT("Number of steps in OptimizationPlannerBuffer (%lli) must match the number of steps in InOutActionVectors (%lli)."), OptimizationPlannerBuffer.Samples.Num<1>(), InOutActionVectors.Num<0>())
175 Объявляет — const int32 StepNum = OptimizationPlannerBuffer.Samples.Num<1>();
177 Если (Progress)
179   Вызывает Progress->SetMessage(LOCTEXT("LearningOptimizationPlannerProgressMessage", "Learning: Running Optimization Planner..."))
180   Вызывает Progress->SetProgress(IterationNum)
183 Объявляет — float BestLoss = MAX_flt;
185 Вызывает Optimizer.Reset( OptimizationPlannerBuffer.Samples.Flatten<1>(), InOutActionVectors.Flatten())
189 Цикл — for (int32 IterationIdx = 0; IterationIdx < IterationNum; IterationIdx++)
193   Вызывает ResetFunction(SampleInstances)
197   Вызывает ComputePlanLosses( OptimizationPlannerBuffer, ActionVectorBuffer, RewardBuffer, StepNum, ActionFunction, UpdateFunction, RewardFunction, SampleInstances)
209   Вызывает UpdateOptimizerBest( InOutActionVectors.Flatten(), BestLoss, OptimizationPlannerBuffer.Samples.Flatten<1>(), OptimizationPlannerBuffer.Losses, ActionVectorsLock, bActionVectorsUpdatedFlag)
217   Вызывает Optimizer.Update( OptimizationPlannerBuffer.Samples.Flatten<1>(), OptimizationPlannerBuffer.Losses, LogSettings)
222   Если (Progress)
222     Вызывает Progress->Decrement()
```

<a id="sym-254714"></a>

## UE::Learning::OptimizationPlanner::PlanWindowed

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningOptimizationPlanner.cpp, строка 226 · function

```
void UE::Learning::OptimizationPlanner::PlanWindowed(TLearningArrayView<2,float> InOutActionVectors,FOptimizationPlannerBuffer & OptimizationPlannerBuffer,IOptimizer & Optimizer,TLearningArrayView<2,float> ActionVectorBuffer,TLearningArrayView<1,float> RewardBuffer,const int32 InitialIterationsNum,const int32 FinalIterationsNum,const int32 WindowIterationsNum,const int32 WindowStepNum,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances,const int32 Instance)> ResetFromInstanceFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TFunctionRef<void (const FIndexSet Instances)> RewardFunction,const int32 PlanInstance,const FIndexSet SampleInstances,const ELogSetting LogSettings,FProgress * Progress,FRWLock * ActionVectorsLock,TAtomic<bool> * bActionVectorsUpdatedFlag)
```

AST · строки 226–359

```
248 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::OptimizationPlanner::PlanWindowed)
250 Вызывает checkf(WindowStepNum <= InOutActionVectors.Num<0>(), TEXT("WindowStepNum (%i) must be less than or equal to the number of steps in the action vectors (%lli)"), WindowStepNum, InOutActionVectors.Num<0>())
254 Вызывает checkf(OptimizationPlannerBuffer.Losses.Num() == SampleInstances.Num(), TEXT("Number of samples in OptimizationPlannerBuffer (%lli) must match the number of SampleInstances (%i)."), OptimizationPlannerBuffer.Losses.Num(), SampleInstances.Num())
258 Вызывает checkf(OptimizationPlannerBuffer.Samples.Num<1>() == WindowStepNum, TEXT("Number of steps in OptimizationPlannerBuffer (%lli) must match WindowStepNum (%i)."), OptimizationPlannerBuffer.Samples.Num<1>(), WindowStepNum)
262 Вызывает check(!SampleInstances.Contains(PlanInstance))
264 Объявляет — const int32 TotalStepNum = InOutActionVectors.Num<0>();
266 Если (Progress)
268   Объявляет — const int32 TotalIterationNum = WindowStepNum == TotalStepNum ? InitialIterationsNum : WindowStepNum == TotalStepNum - 1 ? InitialIterationsNum + FinalIterationsNum : InitialIterationsNum + FinalIterationsNum + (TotalStepNum - WindowStepNum - 1) * WindowIterationsNum;
273   Вызывает Progress->SetMessage(LOCTEXT("LearningOptimizationPlannerProgressMessage", "Learning: Running Optimization Planner..."))
274   Вызывает Progress->SetProgress(TotalIterationNum)
279 Вызывает ResetFunction(PlanInstance)
283 Объявляет — int32 StepIdx = 0;
285 Цикл с условием — while (StepIdx + WindowStepNum <= TotalStepNum)
287   Объявляет — float BestLoss = MAX_flt;
289   Вызывает Optimizer.Reset( OptimizationPlannerBuffer.Samples.Flatten<1>(), InOutActionVectors.Slice(StepIdx, WindowStepNum).Flatten())
293   Объявляет — const bool bInitialIteration = StepIdx == 0;
294   Объявляет — const bool bFinalIteration = StepIdx + WindowStepNum == TotalStepNum;
296   Объявляет — const int32 IterationNum = bInitialIteration ? InitialIterationsNum : bFinalIteration ? FinalIterationsNum : WindowIterationsNum;
301   Цикл — for (int32 IterationIdx = 0; IterationIdx < IterationNum; IterationIdx++)
305     Вызывает ResetFromInstanceFunction(SampleInstances, PlanInstance)
309     Вызывает ComputePlanLosses( OptimizationPlannerBuffer, ActionVectorBuffer, RewardBuffer, WindowStepNum, ActionFunction, UpdateFunction, RewardFunction, SampleInstances)
321     Вызывает UpdateOptimizerBest( InOutActionVectors.Slice(StepIdx, WindowStepNum).Flatten(), BestLoss, OptimizationPlannerBuffer.Samples.Flatten<1>(), OptimizationPlannerBuffer.Losses, ActionVectorsLock, bActionVectorsUpdatedFlag)
329     Вызывает Optimizer.Update( OptimizationPlannerBuffer.Samples.Flatten<1>(), OptimizationPlannerBuffer.Losses, LogSettings)
334     Если (Progress)
334       Вызывает Progress->Decrement()
337   Объявляет — const int32 PlanStepNum = bFinalIteration ? WindowStepNum : 1;
339   Цикл — for (int32 PlanStepIdx = 0; PlanStepIdx < PlanStepNum; PlanStepIdx++)
343     Вызывает Array::Copy(ActionVectorBuffer[PlanInstance], InOutActionVectors[StepIdx])
347     Вызывает Array::Check(ActionVectorBuffer, PlanInstance)
348     Вызывает ActionFunction(PlanInstance)
352     Вызывает UpdateFunction(PlanInstance)
357   Обновляет StepIdx операцией += с PlanStepNum
```

<a id="sym-254715"></a>

## UE::Learning::FPCAEncoder::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 14 · function

```
void UE::Learning::FPCAEncoder::Empty()
```

Передаёт управление Matrix.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Matrix.Empty()
```

<a id="sym-254716"></a>

## UE::Learning::FPCAEncoder::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 19 · function

```
bool UE::Learning::FPCAEncoder::IsEmpty() const
```

Возвращает результат Matrix.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Matrix.IsEmpty()
```

<a id="sym-254717"></a>

## UE::Learning::FPCAEncoder::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 24 · function

```
bool UE::Learning::FPCAEncoder::Serialize(FArchive & Ar)
```

AST · строки 24–29

```
26 Вызывает Array::Serialize(Ar, Matrix)
28 Возвращает true
```

<a id="sym-254718"></a>

## UE::Learning::FPCAEncoder::DimensionNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 31 · function

```
int32 UE::Learning::FPCAEncoder::DimensionNum() const
```

AST · строки 31–34

```
33 Возвращает Matrix.Num<0>()
```

<a id="sym-254719"></a>

## UE::Learning::FPCAEncoder::FeatureNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 36 · function

```
int32 UE::Learning::FPCAEncoder::FeatureNum() const
```

AST · строки 36–39

```
38 Возвращает Matrix.Num<1>()
```

<a id="sym-254720"></a>

## UE::Learning::FPCAEncoder::Fit

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 41 · function

```
FPCAResult UE::Learning::FPCAEncoder::Fit(const TLearningArrayView<2,const float> Data,const FPCASettings & Settings,const ELogSetting LogSettings,FProgress * Progress)
```

AST · строки 41–164

```
47 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPCAEncoder::Fit)
49 Вызывает Array::Check(Data)
51 Объявляет — const int32 FramesNum = Data.Num<0>();
52 Объявляет — const int32 DimensionNum = Data.Num<1>();
53 Объявляет — const int32 SubsampleRate = Settings.Subsample;
54 Объявляет — const int32 SubsampleNum = FramesNum / SubsampleRate;
56 Если (Progress)
58   Вызывает Progress->SetMessage(LOCTEXT("FitProgressMessage", "Learning: Fitting PCA..."))
62   Вызывает Progress->SetProgress(1)
67 Объявляет — Eigen::ComputationInfo Info;
68 Объявляет — Eigen::VectorXf VarianceRatio;
69 Объявляет — Eigen::MatrixXf MatrixV;
71 Если (LogSettings != ELogSetting::Silent)
73   Вызывает UE_LOGF(LogLearning, Display, "Computing PCA...")
76 Если (Settings.bStableComputation)
78   Объявляет — Eigen::JacobiSVD<Eigen::MatrixXf> SVDSolver( InEigenMatrix(Data)(Eigen::seqN(0, SubsampleNum, SubsampleRate), Eigen::all), Eigen::ComputeThinV);
82   Записывает в Info значение SVDSolver.info()
83   Записывает в VarianceRatio значение SVDSolver.singularValues() / SVDSolver.singularValues().sum()
84   Записывает в MatrixV значение SVDSolver.matrixV()
86 Иначе
88   Объявляет — Eigen::BDCSVD<Eigen::MatrixXf> SVDSolver( InEigenMatrix(Data)(Eigen::seqN(0, SubsampleNum, SubsampleRate), Eigen::all), Eigen::ComputeThinV);
92   Записывает в Info значение SVDSolver.info()
93   Записывает в VarianceRatio значение SVDSolver.singularValues() / SVDSolver.singularValues().sum()
94   Записывает в MatrixV значение SVDSolver.matrixV()
99 Объявляет — int32 ComponentsToKeepNum = 0;
100 Объявляет — float KeptVarianceRatio = 0.0f;
102 Если (ensure(Info == Eigen::ComputationInfo::Success))
106   Если (LogSettings != ELogSetting::Silent)
108     Вызывает UE_LOGF(LogLearning, Display, "--- PCA Cumulative Variance ---")
111   Цикл — for (int32 ValueIndex = 0; ValueIndex < FMath::Min((int32)VarianceRatio.size(), Settings.MaximumDimensions); ValueIndex++)
113     Записывает в ComponentsToKeepNum значение ValueIndex + 1
114     Обновляет KeptVarianceRatio операцией += с FMath::Abs(VarianceRatio(ValueIndex))
116     Если (LogSettings != ELogSetting::Silent)
118       Вызывает UE_LOGF(LogLearning, Display, "%4i: %6.4f", ValueIndex, KeptVarianceRatio)
121     Если (KeptVarianceRatio > Settings.MaximumVarianceRatio)
123       Выходит из ближайшего цикла или switch — break;
127   Если (LogSettings != ELogSetting::Silent)
129     Вызывает UE_LOGF(LogLearning, Display, "--------------------")
132   Вызывает check(ComponentsToKeepNum > 0)
134   Если (LogSettings != ELogSetting::Silent)
136     Вызывает UE_LOGF(LogLearning, Display, "Kept %i of %i Components", ComponentsToKeepNum, DimensionNum)
141   Вызывает Matrix.SetNumUninitialized({ DimensionNum, ComponentsToKeepNum })
142   Записывает в OutEigenMatrix(Matrix).noalias() значение MatrixV.leftCols(ComponentsToKeepNum)
143   Вызывает Array::Check(Matrix)
145 Иначе
147   Вызывает UE_LOGF(LogLearning, Warning, "PCA Computation Failed: %ls", Eigen::ComputationInfoString(Info))
148   Вызывает Empty()
151 Если (Progress)
153   Вызывает Progress->Done()
158 Объявляет — FPCAResult Result;
159 Записывает в Result.bSuccess значение Info == Eigen::ComputationInfo::Success
160 Записывает в Result.DimensionNum значение ComponentsToKeepNum
161 Записывает в Result.VarianceRatioPreserved значение KeptVarianceRatio
163 Возвращает Result
```

<a id="sym-254721"></a>

## UE::Learning::FPCAEncoder::Transform

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 166 · function

```
void UE::Learning::FPCAEncoder::Transform(TLearningArrayView<2,float> OutData,const TLearningArrayView<2,const float> Data,FProgress * Progress) const
```

AST · строки 166–195

```
171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPCAEncoder::Transform)
173 Если (Progress)
175   Вызывает Progress->SetMessage(LOCTEXT("TransformProgressMessage", "Learning: PCA Transform..."))
176   Вызывает Progress->SetProgress(Data.Num<0>())
179 Вызывает Array::Check(Data)
181 Вызывает SlicedParallelFor(Data.Num<0>(), 128, [&](const int32 RowStart, const int32 RowSliceNum) { TRACE_CPUPROFILER_EVENT_SCOPE(Learning::PCA::Transform::Batch); OutEigenMatrix(OutData.Slice(RowStart, RowSliceNum)).noalias() = (InEigenMatrix(Matrix).transpose() * InEigenMatrix(Data.Slice(RowStart, RowSliceNum)).transpose()).transpose(); if (Progress) { Progress->Decrement(RowSliceNum); } })
194 Вызывает Array::Check(OutData)
```

<a id="sym-254722"></a>

## UE::Learning::FPCAEncoder::Transform::__anon2deb2a190102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 182 · function

```
UE::Learning::FPCAEncoder::Transform::__anon2deb2a190102(const int32 RowStart, const int32 RowSliceNum)
```

Лямбда AST · строки 182–192

```
181 Захват лямбды — [&]
183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::PCA::Transform::Batch)
185 Записывает в OutEigenMatrix(OutData.Slice(RowStart, RowSliceNum)).noalias() значение (InEigenMatrix(Matrix).transpose() * InEigenMatrix(Data.Slice(RowStart, RowSliceNum)).transpose()).transpose()
188 Если (Progress)
190   Вызывает Progress->Decrement(RowSliceNum)
```

<a id="sym-254723"></a>

## UE::Learning::FPCAEncoder::Transform

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 197 · function

```
void UE::Learning::FPCAEncoder::Transform(TLearningArrayView<1,float> OutData,const TLearningArrayView<1,const float> Data) const
```

AST · строки 197–210

```
201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPCAEncoder::Transform)
202 Вызывает check(Data.Num() == DimensionNum())
203 Вызывает check(OutData.Num() == FeatureNum())
205 Вызывает Array::Check(Data)
207 Записывает в OutEigenVector(OutData).noalias() значение InEigenMatrix(Matrix).transpose() * InEigenVector(Data)
209 Вызывает Array::Check(OutData)
```

<a id="sym-254724"></a>

## UE::Learning::FPCAEncoder::InverseTransform

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPCA.cpp, строка 212 · function

```
void UE::Learning::FPCAEncoder::InverseTransform(TLearningArrayView<1,float> OutData,const TLearningArrayView<1,const float> Data) const
```

AST · строки 212–225

```
216 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPCAEncoder::InverseTransform)
217 Вызывает check(Data.Num() == FeatureNum())
218 Вызывает check(OutData.Num() == DimensionNum())
220 Вызывает Array::Check(Data)
222 Записывает в OutEigenVector(OutData).noalias() значение InEigenMatrix(Matrix) * InEigenVector(Data)
224 Вызывает Array::Check(OutData)
```

<a id="sym-254725"></a>

## UE::Learning::FPSOOptimizer::FPSOOptimizer

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPSOOptimizer.cpp, строка 13 · function

```
UE::Learning::FPSOOptimizer::FPSOOptimizer(const uint32 InSeed,const FPSOOptimizerSettings & InSettings)
```

AST · строки 13–13

```
13 Инициализирует — : Seed(InSeed), Settings(InSettings)
13 Пустое тело функции.
```

<a id="sym-254726"></a>

## UE::Learning::FPSOOptimizer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPSOOptimizer.cpp, строка 15 · function

```
void UE::Learning::FPSOOptimizer::Resize(const int32 SampleNum,const int32 DimensionsNum)
```

AST · строки 15–25

```
17 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPSOOptimizer::Resize)
19 Вызывает LocalBestPositions.SetNumUninitialized({ SampleNum, DimensionsNum })
20 Вызывает LocalBestLoss.SetNumUninitialized({ SampleNum })
21 Вызывает GlobalBestPosition.SetNumUninitialized({ DimensionsNum })
22 Вызывает Velocities.SetNumUninitialized({ SampleNum, DimensionsNum })
23 Вызывает LocalUniformSamples.SetNumUninitialized({ SampleNum, DimensionsNum })
24 Вызывает GlobalUniformSamples.SetNumUninitialized({ SampleNum, DimensionsNum })
```

<a id="sym-254727"></a>

## UE::Learning::FPSOOptimizer::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPSOOptimizer.cpp, строка 27 · function

```
void UE::Learning::FPSOOptimizer::Reset(TLearningArrayView<2,float> OutSamples,const TLearningArrayView<1,const float> InitialGuess)
```

AST · строки 27–57

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPSOOptimizer::Reset)
33 Объявляет — const int32 SampleNum = OutSamples.Num<0>();
34 Объявляет — const int32 DimensionNum = OutSamples.Num<1>();
36 Записывает в Iterations значение 0
38 Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
40   Вызывает Array::Copy(LocalBestPositions[SampleIdx], InitialGuess)
42 Вызывает Array::Set(LocalBestLoss, MAX_flt)
44 Вызывает Array::Copy(GlobalBestPosition, InitialGuess)
45 Записывает в GlobalBestLoss значение MAX_flt
47 Вызывает Random::SampleUniformArray(Velocities.Flatten(), Seed, -1.0f, 1.0f)
48 Вызывает Random::SampleUniformArray(OutSamples.Flatten(), Seed, -1.0f, 1.0f)
50 Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
52   Цикл — for (int32 DimensionIdx = 0; DimensionIdx < DimensionNum; DimensionIdx++)
54     Обновляет OutSamples[SampleIdx][DimensionIdx] операцией += с InitialGuess[DimensionIdx]
```

<a id="sym-254728"></a>

## UE::Learning::FPSOOptimizer::Update

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPSOOptimizer.cpp, строка 59 · function

```
void UE::Learning::FPSOOptimizer::Update(TLearningArrayView<2,float> InOutSamples,const TLearningArrayView<1,const float> Losses,const ELogSetting LogSettings)
```

AST · строки 59–165

```
64 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPSOOptimizer::Update)
66 Объявляет — const int32 SampleNum = InOutSamples.Num<0>();
67 Объявляет — const int32 DimNum = InOutSamples.Num<1>();
69 Вызывает Array::Check(InOutSamples)
70 Вызывает Array::Check(Losses)
72 Вызывает Random::SampleFloatArray( LocalUniformSamples.Flatten(), Seed)
76 Вызывает Random::SampleFloatArray( GlobalUniformSamples.Flatten(), Seed)
82 Операция — Iterations++
92 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPSOOptimizer::Update::UpdateBest)
94 Ветка препроцессора — #if UE_LEARNING_ISPC
95   Вызывает ispc::LearningUpdatePSOBest( GlobalBestLoss, GlobalBestPosition.GetData(), LocalBestLoss.GetData(), LocalBestPositions.GetData(), Losses.GetData(), InOutSamples.GetData(), SampleNum, DimNum)
104   Ветка препроцессора — #else
105     Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
107       Если (Losses[SampleIdx] < LocalBestLoss[SampleIdx])
109         Записывает в LocalBestLoss[SampleIdx] значение Losses[SampleIdx]
110         Вызывает Array::Copy(LocalBestPositions[SampleIdx], InOutSamples[SampleIdx])
112         Если (Losses[SampleIdx] < GlobalBestLoss)
114           Записывает в GlobalBestLoss значение Losses[SampleIdx]
115           Вызывает Array::Copy(GlobalBestPosition, InOutSamples[SampleIdx])
123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FPSOOptimizer::Update::UpdateVelocitiesSamples)
125 Ветка препроцессора — #if UE_LEARNING_ISPC
126   Вызывает ispc::LearningUpdatePSOVelocitiesSamples( Velocities.GetData(), InOutSamples.GetData(), LocalUniformSamples.GetData(), GlobalUniformSamples.GetData(), LocalBestPositions.GetData(), GlobalBestPosition.GetData(), SampleNum, DimNum, Settings.Momentum, Settings.LocalGain, Settings.GlobalGain)
138   Ветка препроцессора — #else
139     Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
141       Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
143         Записывает в Velocities[SampleIdx][DimIdx] значение ( Settings.Momentum * Velocities[SampleIdx][DimIdx] + Settings.LocalGain * LocalUniformSamples[SampleIdx][DimIdx] * (LocalBestPositions[SampleIdx][DimIdx] - InOutSamples[SampleIdx][DimIdx]) + Settings.GlobalGain * GlobalUniformSamples[SampleIdx][DimIdx] * (GlobalBestPosition[DimIdx] - InOutSamples[SampleIdx][DimIdx]))
148         Обновляет InOutSamples[SampleIdx][DimIdx] операцией += с Velocities[SampleIdx][DimIdx]
154 Если (LogSettings != ELogSetting::Silent)
156   Объявляет — float AvgLoss = 0.0f;
157   Цикл — for (int32 LossIdx = 0; LossIdx < SampleNum; LossIdx++)
159     Обновляет AvgLoss операцией += с Losses[LossIdx] / SampleNum
162   Вызывает UE_LOGF(LogLearning, Display, "PSO Iteration %6i | Mean Loss: %5.3f | Best Loss: %5.3f", Iterations, AvgLoss, GlobalBestLoss)
```

<a id="sym-254729"></a>

## UE::Learning::FNeuralNetworkPolicy::FNeuralNetworkPolicy

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPolicy.cpp, строка 7 · function

```
UE::Learning::FNeuralNetworkPolicy::FNeuralNetworkPolicy(const int32 InMaxInstanceNum,const int32 InObservationEncodedNum,const int32 InActionEncodedNum,const int32 InMemoryStateNum,const TSharedPtr<FNeuralNetwork> & InNeuralNetwork,const FNeuralNetworkInferenceSettings & InInferenceSettings)
```

AST · строки 7–28

```
14 Инициализирует — : ObservationEncodedNum(InObservationEncodedNum) , ActionEncodedNum(InActionEncodedNum) , MemoryStateNum(InMemoryStateNum)
18 Вызывает check(InNeuralNetwork->GetInputSize() == ObservationEncodedNum + MemoryStateNum)
19 Вызывает check(InNeuralNetwork->GetOutputSize() == ActionEncodedNum + MemoryStateNum)
21 Вызывает Input.SetNumUninitialized({ InMaxInstanceNum, ObservationEncodedNum + MemoryStateNum })
22 Вызывает Output.SetNumUninitialized({ InMaxInstanceNum, ActionEncodedNum + MemoryStateNum })
24 Вызывает Array::Zero(Input)
25 Вызывает Array::Zero(Output)
27 Записывает в NeuralNetworkFunction значение MakeShared<FNeuralNetworkFunction>(InMaxInstanceNum, InNeuralNetwork, InInferenceSettings)
```

<a id="sym-254730"></a>

## UE::Learning::FNeuralNetworkPolicy::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPolicy.cpp, строка 30 · function

```
void UE::Learning::FNeuralNetworkPolicy::Evaluate(TLearningArrayView<2,float> OutputActionVectorsEncoded,TLearningArrayView<2,float> OutputMemoryState,const TLearningArrayView<2,const float> InputObservationVectorsEncoded,const TLearningArrayView<2,const float> InputMemoryState,const FIndexSet Instances)
```

AST · строки 30–64

```
37 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FNeuralNetworkPolicy::Evaluate)
39 Объявляет — const int32 InstanceNum = Instances.Num();
41 Вызывает Array::Check(InputObservationVectorsEncoded, Instances)
42 Вызывает Array::Check(InputMemoryState, Instances)
46 Перебор — for (const int32 InstanceIdx : Instances)
48   Вызывает Array::Copy(Input[InstanceIdx].Slice(0, ObservationEncodedNum), InputObservationVectorsEncoded[InstanceIdx])
49   Вызывает Array::Copy(Input[InstanceIdx].Slice(ObservationEncodedNum, MemoryStateNum), InputMemoryState[InstanceIdx])
52 Вызывает NeuralNetworkFunction->Evaluate(Output, Input, Instances)
56 Перебор — for (const int32 InstanceIdx : Instances)
58   Вызывает Array::Copy(OutputActionVectorsEncoded[InstanceIdx], Output[InstanceIdx].Slice(0, ActionEncodedNum))
59   Вызывает Array::Copy(OutputMemoryState[InstanceIdx], Output[InstanceIdx].Slice(ActionEncodedNum, MemoryStateNum))
62 Вызывает Array::Check(OutputActionVectorsEncoded, Instances)
63 Вызывает Array::Check(OutputMemoryState, Instances)
```

<a id="sym-254731"></a>

## UE::Learning::FNeuralNetworkPolicy::UpdateNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPolicy.cpp, строка 66 · function

```
void UE::Learning::FNeuralNetworkPolicy::UpdateNeuralNetwork(const TSharedPtr<FNeuralNetwork> & NewNeuralNetwork)
```

Передаёт управление NeuralNetworkFunction->UpdateNeuralNetwork с аргументами NewNeuralNetwork. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает NeuralNetworkFunction->UpdateNeuralNetwork(NewNeuralNetwork)
```

<a id="sym-254732"></a>

## UE::Learning::FNeuralNetworkPolicy::GetNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningPolicy.cpp, строка 71 · function

```
const TSharedPtr<FNeuralNetwork> & UE::Learning::FNeuralNetworkPolicy::GetNeuralNetwork() const
```

Возвращает результат NeuralNetworkFunction->GetNeuralNetwork без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–74

```
73 Возвращает NeuralNetworkFunction->GetNeuralNetwork()
```

<a id="sym-254733"></a>

## UE::Learning::FProgress::GetProgress

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 7 · function

```
int32 UE::Learning::FProgress::GetProgress() const
```

AST · строки 7–10

```
9 Возвращает Progress
```

<a id="sym-254734"></a>

## UE::Learning::FProgress::GetMessage

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 12 · function

```
void UE::Learning::FProgress::GetMessage(FText & OutMessage)
```

AST · строки 12–17

```
14 Вызывает Lock.ReadLock()
15 Записывает в OutMessage значение Message
16 Вызывает Lock.ReadUnlock()
```

<a id="sym-254735"></a>

## UE::Learning::FProgress::SetProgress

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 19 · function

```
void UE::Learning::FProgress::SetProgress(const int32 InProgress)
```

Выполняет присваивание Progress из InProgress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в Progress значение InProgress
```

<a id="sym-254736"></a>

## UE::Learning::FProgress::SetMessage

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 24 · function

```
void UE::Learning::FProgress::SetMessage(const FText & InMessage)
```

AST · строки 24–29

```
26 Вызывает Lock.WriteLock()
27 Записывает в Message значение InMessage
28 Вызывает Lock.WriteUnlock()
```

<a id="sym-254737"></a>

## UE::Learning::FProgress::Decrement

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 31 · function

```
void UE::Learning::FProgress::Decrement()
```

AST · строки 31–34

```
33 Операция — Progress--
```

<a id="sym-254738"></a>

## UE::Learning::FProgress::Decrement

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 36 · function

```
void UE::Learning::FProgress::Decrement(const int32 Num)
```

AST · строки 36–39

```
38 Обновляет Progress операцией -= с Num
```

<a id="sym-254739"></a>

## UE::Learning::FProgress::Done

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 41 · function

```
void UE::Learning::FProgress::Done()
```

Выполняет присваивание Progress из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в Progress значение 0
```

<a id="sym-254740"></a>

## UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 46 · function

```
UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock(FRWLock * InLock)
```

AST · строки 46–52

```
46 Инициализирует — : Lock(InLock)
48 Если (Lock)
50   Вызывает Lock->ReadLock()
```

<a id="sym-254741"></a>

## UE::Learning::FScopeNullableReadLock::~FScopeNullableReadLock

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 54 · function

```
UE::Learning::FScopeNullableReadLock::~FScopeNullableReadLock()
```

AST · строки 54–61

```
56 Если (Lock)
58   Вызывает Lock->ReadUnlock()
59   Записывает в Lock значение nullptr
```

<a id="sym-254742"></a>

## UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 63 · function

```
UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock(FRWLock * InLock)
```

AST · строки 63–69

```
63 Инициализирует — : Lock(InLock)
65 Если (Lock)
67   Вызывает Lock->WriteLock()
```

<a id="sym-254743"></a>

## UE::Learning::FScopeNullableWriteLock::~FScopeNullableWriteLock

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningProgress.cpp, строка 71 · function

```
UE::Learning::FScopeNullableWriteLock::~FScopeNullableWriteLock()
```

AST · строки 71–78

```
73 Если (Lock)
75   Вызывает Lock->WriteUnlock()
76   Записывает в Lock значение nullptr
```

<a id="sym-254744"></a>

## UE::Learning::Random::UniformToGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 14 · function

```
float UE::Learning::Random::UniformToGaussian(const float R1,const float R2)
```

AST · строки 14–17

```
16 Возвращает FMath::Sqrt(-2.0f * FMath::Loge(FMath::Max(R1, UE_SMALL_NUMBER))) * FMath::Cos(R2 * UE_TWO_PI)
```

<a id="sym-254745"></a>

## UE::Learning::Random::Sigmoid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 19 · function

```
float UE::Learning::Random::Sigmoid(const float X)
```

AST · строки 19–22

```
21 Возвращает 1.0f / (1.0f + FMath::Exp(-X))
```

<a id="sym-254746"></a>

## UE::Learning::Random::Int

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 24 · function

```
uint32 UE::Learning::Random::Int(const uint32 State)
```

AST · строки 24–33

```
29 Объявляет — uint32 X = State ^ 0xb74eaecf;
30 Записывает в X значение ((X >> 16) ^ X) * 0x45d9f3b
31 Записывает в X значение ((X >> 16) ^ X) * 0x45d9f3b
32 Возвращает (X >> 16) ^ X
```

<a id="sym-254747"></a>

## UE::Learning::Random::Float

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 35 · function

```
float UE::Learning::Random::Float(const uint32 State)
```

AST · строки 35–41

```
38 Объявляет — float Output;
39 Записывает в *((uint32*)(&Output)) значение 0x3F800000U | (Int(State ^ 0x1c89a74a) >> 9)
40 Возвращает Output - 1.0f
```

<a id="sym-254748"></a>

## UE::Learning::Random::IntInRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 43 · function

```
int32 UE::Learning::Random::IntInRange(const uint32 State,const int32 Min,const int32 Max)
```

AST · строки 43–47

```
45 Объявляет — const int32 Range = (Max - Min) + 1;
46 Возвращает Min + ((Range > 0) ? FMath::TruncToInt(Float(State ^ 0x7d3b208a) * (float)(Range)) : 0)
```

<a id="sym-254749"></a>

## UE::Learning::Random::Uniform

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 49 · function

```
float UE::Learning::Random::Uniform(const uint32 State,const float Min,const float Max)
```

AST · строки 49–55

```
54 Возвращает (Max - Min) * Float(State ^ 0x72404541) + Min
```

<a id="sym-254750"></a>

## UE::Learning::Random::Gaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 57 · function

```
float UE::Learning::Random::Gaussian(const uint32 State,const float Mean,const float Std)
```

AST · строки 57–65

```
62 Возвращает Std * UniformToGaussian( Float(State ^ 0x4855e88f), Float(State ^ 0x0eedb850)) + Mean
```

<a id="sym-254751"></a>

## UE::Learning::Random::VectorGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 67 · function

```
FVector UE::Learning::Random::VectorGaussian(const uint32 State,const FVector Mean,const FVector Std)
```

AST · строки 67–76

```
72 Возвращает FVector( Gaussian(State ^ 0x0c7eaaf3, Mean.X, Std.X), Gaussian(State ^ 0x109be32d, Mean.Y, Std.Y), Gaussian(State ^ 0xed839d93, Mean.Z, Std.Z))
```

<a id="sym-254752"></a>

## UE::Learning::Random::ClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 78 · function

```
float UE::Learning::Random::ClippedGaussian(const uint32 State,const float Mean,const float Std,const float Clip)
```

AST · строки 78–85

```
84 Возвращает FMath::Clamp(Gaussian(State ^ 0xf3ce904a, Mean, Std), Mean - Std * Clip, Mean + Std * Clip)
```

<a id="sym-254753"></a>

## UE::Learning::Random::PlanarUniform

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 87 · function

```
FVector UE::Learning::Random::PlanarUniform(const uint32 State,const float Min,const float Max,const FVector Axis0,const FVector Axis1)
```

AST · строки 87–97

```
94 Возвращает Uniform(Int(State ^ 0x0fd71b1d), Min, Max) * Axis0 + Uniform(Int(State ^ 0x0a25cffa), Min, Max) * Axis1
```

<a id="sym-254754"></a>

## UE::Learning::Random::PlanarGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 99 · function

```
FVector UE::Learning::Random::PlanarGaussian(const uint32 State,const float Mean,const float Std,const FVector Axis0,const FVector Axis1)
```

AST · строки 99–109

```
106 Возвращает Gaussian(Int(State ^ 0x371f49fd), Mean, Std) * Axis0 + Gaussian(Int(State ^ 0xcf35268a), Mean, Std) * Axis1
```

<a id="sym-254755"></a>

## UE::Learning::Random::PlanarClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 111 · function

```
FVector UE::Learning::Random::PlanarClippedGaussian(const uint32 State,const float Mean,const float Std,const float Clip,const FVector Axis0,const FVector Axis1)
```

AST · строки 111–122

```
119 Возвращает ClippedGaussian(Int(State ^ 0xa29f129d), Mean, Std, Clip) * Axis0 + ClippedGaussian(Int(State ^ 0x8facd15b), Mean, Std, Clip) * Axis1
```

<a id="sym-254756"></a>

## UE::Learning::Random::PlanarDirection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 124 · function

```
FVector UE::Learning::Random::PlanarDirection(const uint32 State,const FVector Axis0,const FVector Axis1)
```

AST · строки 124–130

```
129 Возвращает PlanarGaussian(State ^ 0x46b8aa96, 0.0f, 1.0f, Axis0, Axis1).GetSafeNormal(UE_SMALL_NUMBER, Axis0)
```

<a id="sym-254757"></a>

## UE::Learning::Random::Rotation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 132 · function

```
FQuat UE::Learning::Random::Rotation(const uint32 State)
```

AST · строки 132–142

```
134 Объявляет — FQuat Rotation = FQuat( Gaussian(Int(State ^ 0x21ed962e)), Gaussian(Int(State ^ 0xeac13a67)), Gaussian(Int(State ^ 0xb6f2db89)), Gaussian(Int(State ^ 0xc10cd5e4))).GetNormalized();
140 Вызывает Rotation.EnforceShortestArcWith(FQuat::Identity)
141 Возвращает Rotation
```

<a id="sym-254758"></a>

## UE::Learning::Random::IntArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 144 · function

```
void UE::Learning::Random::IntArray(TLearningArrayView<1,uint32> Output,const uint32 State)
```

AST · строки 144–163

```
148 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::IntArray)
150 Объявляет — const int32 ElementNum = Output.Num();
152 Ветка препроцессора — #if UE_LEARNING_ISPC
153   Вызывает ispc::LearningRandomIntArray( Output.GetData(), ElementNum, State)
157   Ветка препроцессора — #else
158     Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
160       Записывает в Output[ElementIdx] значение Int(State ^ 0xbed25b30 ^ Int(ElementIdx ^ 0xb521a8d9))
```

<a id="sym-254759"></a>

## UE::Learning::Random::IntArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 165 · function

```
void UE::Learning::Random::IntArray(TLearningArrayView<1,uint32> Output,const uint32 State,const FIndexSet Indices)
```

AST · строки 165–185

```
170 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::IntArray)
172 Если (Indices.IsSlice() && Indices.Num() > 4)
174   Вызывает IntArray( Output.Slice(Indices.GetSliceStart(), Indices.GetSliceNum()), State)
178 Иначе
180   Перебор — for (const int32 ElementIdx : Indices)
182     Записывает в Output[ElementIdx] значение Int(State ^ 0xbed25b30 ^ Int(ElementIdx ^ 0xb521a8d9))
```

<a id="sym-254760"></a>

## UE::Learning::Random::FloatArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 187 · function

```
void UE::Learning::Random::FloatArray(TLearningArrayView<1,float> Output,const uint32 State)
```

AST · строки 187–206

```
191 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::FloatArray)
193 Объявляет — const int32 ElementNum = Output.Num();
195 Ветка препроцессора — #if UE_LEARNING_ISPC
196   Вызывает ispc::LearningRandomFloatArray( Output.GetData(), ElementNum, State)
200   Ветка препроцессора — #else
201     Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
203       Записывает в Output[ElementIdx] значение Float(State ^ 0xf955fac7 ^ Int(ElementIdx ^ 0xcd989d6f))
```

<a id="sym-254761"></a>

## UE::Learning::Random::UniformArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 208 · function

```
void UE::Learning::Random::UniformArray(TLearningArrayView<1,float> Output,const uint32 State,const float Min,const float Max)
```

AST · строки 208–231

```
214 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::UniformArray)
216 Объявляет — const int32 ElementNum = Output.Num();
218 Ветка препроцессора — #if UE_LEARNING_ISPC
219   Вызывает ispc::LearningRandomUniformArray( Output.GetData(), ElementNum, State, Min, Max)
225   Ветка препроцессора — #else
226     Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
228       Записывает в Output[ElementIdx] значение Uniform(State ^ 0x5f15554c ^ Int(ElementIdx ^ 0x242735e0), Min, Max)
```

<a id="sym-254762"></a>

## UE::Learning::Random::GaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 233 · function

```
void UE::Learning::Random::GaussianArray(TLearningArrayView<1,float> Output,const uint32 State,const float Mean,const float Std)
```

AST · строки 233–256

```
239 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::GaussianArray)
241 Объявляет — const int32 ElementNum = Output.Num();
243 Ветка препроцессора — #if UE_LEARNING_ISPC
244   Вызывает ispc::LearningRandomGaussianArray( Output.GetData(), ElementNum, State, Mean, Std)
250   Ветка препроцессора — #else
251     Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
253       Записывает в Output[ElementIdx] значение Gaussian(State ^ 0x7b5d5f62 ^ Int(ElementIdx ^ 0x546ab965), Mean, Std)
```

<a id="sym-254763"></a>

## UE::Learning::Random::ClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 258 · function

```
void UE::Learning::Random::ClippedGaussianArray(TLearningArrayView<1,float> Output,const uint32 State,const float Mean,const float Std,const float Clip)
```

AST · строки 258–283

```
265 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::ClippedGaussianArray)
267 Объявляет — const int32 ElementNum = Output.Num();
269 Ветка препроцессора — #if UE_LEARNING_ISPC
270   Вызывает ispc::LearningRandomClippedGaussianArray( Output.GetData(), ElementNum, State, Mean, Std, Clip)
277   Ветка препроцессора — #else
278     Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
280       Записывает в Output[ElementIdx] значение ClippedGaussian(State ^ 0x11a760f7 ^ Int(ElementIdx ^ 0x1dfc9b77), Mean, Std, Clip)
```

<a id="sym-254764"></a>

## UE::Learning::Random::PlanarClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 285 · function

```
void UE::Learning::Random::PlanarClippedGaussianArray(TLearningArrayView<1,FVector> Output,const uint32 State,const float Mean,const float Std,const float Clip,const FVector Axis0,const FVector Axis1)
```

AST · строки 285–302

```
294 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::PlanarClippedGaussianArray)
296 Объявляет — const int32 ElementNum = Output.Num();
298 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
300   Записывает в Output[ElementIdx] значение PlanarClippedGaussian(State ^ 0x5eeac916 ^ Int(ElementIdx ^ 0x8527618d), Mean, Std, Clip, Axis0, Axis1)
```

<a id="sym-254765"></a>

## UE::Learning::Random::PlanarDirectionArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 304 · function

```
void UE::Learning::Random::PlanarDirectionArray(TLearningArrayView<1,FVector> Output,const uint32 State,const FVector Axis0,const FVector Axis1)
```

AST · строки 304–318

```
310 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::PlanarDirectionArray)
312 Объявляет — const int32 ElementNum = Output.Num();
314 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
316   Записывает в Output[ElementIdx] значение PlanarDirection(State ^ 0xd80bd375 ^ Int(ElementIdx ^ 0x50d8c207), Axis0, Axis1)
```

<a id="sym-254766"></a>

## UE::Learning::Random::DistributionIndependantNormal

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 320 · function

```
void UE::Learning::Random::DistributionIndependantNormal(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const float Scale)
```

AST · строки 320–355

```
327 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::DistributionIndependantNormal)
329 Объявляет — const int32 ElementNum = Output.Num();
331 Ветка препроцессора — #if UE_LEARNING_ISPC
332   Вызывает ispc::LearningRandomDistributionIndependantNormal( Output.GetData(), Mean.GetData(), LogStd.GetData(), ElementNum, State, Scale)
339   Ветка препроцессора — #else
340     Если (Scale < UE_SMALL_NUMBER)
342       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
344         Записывает в Output[ElementIdx] значение Mean[ElementIdx]
347     Иначе
349       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
351         Записывает в Output[ElementIdx] значение Gaussian(State ^ 0x7db0e4e9 ^ Int(ElementIdx ^ 0xf4976a00), Mean[ElementIdx], Scale * FMath::Exp(FMath::Min(LogStd[ElementIdx], 10.0f)))
```

<a id="sym-254767"></a>

## UE::Learning::Random::DistributionIndependantNormalMasked

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 357 · function

```
void UE::Learning::Random::DistributionIndependantNormalMasked(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const TLearningArrayView<1,const bool> Masked,const TLearningArrayView<1,const float> MaskedValues,const float Scale)
```

AST · строки 357–396

```
366 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::DistributionIndependantNormalMasked)
368 Объявляет — const int32 ElementNum = Output.Num();
370 Ветка препроцессора — #if UE_LEARNING_ISPC
371   Вызывает ispc::LearningRandomDistributionIndependantNormalMasked( Output.GetData(), Mean.GetData(), LogStd.GetData(), Masked.GetData(), MaskedValues.GetData(), ElementNum, State, Scale)
380   Ветка препроцессора — #else
381     Если (Scale < UE_SMALL_NUMBER)
383       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
385         Записывает в Output[ElementIdx] значение Masked[ElementIdx] ? MaskedValues[ElementIdx] : Mean[ElementIdx]
388     Иначе
390       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
392         Записывает в Output[ElementIdx] значение Masked[ElementIdx] ? MaskedValues[ElementIdx] : Gaussian(State ^ 0x0a006c6b ^ Int(ElementIdx ^ 0x6fe1d121), Mean[ElementIdx], Scale * FMath::Exp(FMath::Min(LogStd[ElementIdx], 10.0f)))
```

<a id="sym-254768"></a>

## UE::Learning::Random::DistributionMultinoulli

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 398 · function

```
void UE::Learning::Random::DistributionMultinoulli(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

AST · строки 398–446

```
404 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::DistributionMultinoulli)
406 Вызывает check(Output.Num() == Logits.Num())
408 Объявляет — const int32 ElementNum = Output.Num();
409 Если (ElementNum == 0)
411   Завершает вызов без значения
414 Объявляет — float MaxValue = -UE_MAX_FLT;
415 Объявляет — uint32 MaxIdx = INDEX_NONE;
417 Если (Scale < UE_SMALL_NUMBER)
419   Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
421     Если (Logits[ElementIdx] > MaxValue)
423       Записывает в MaxValue значение Logits[ElementIdx]
424       Записывает в MaxIdx значение ElementIdx
428 Иначе
430   Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
432     Объявляет — const float ElementValue = Logits[ElementIdx] / Scale - FMath::Loge(-FMath::Loge(Uniform(State ^ 0x7a156b37 ^ Int(ElementIdx ^ 0x0c71bebb))));
434     Если (ElementValue > MaxValue)
436       Записывает в MaxValue значение ElementValue
437       Записывает в MaxIdx значение ElementIdx
442 Вызывает check(MaxIdx != INDEX_NONE)
444 Вызывает Array::Zero(Output)
445 Записывает в Output[MaxIdx] значение 1.0f
```

<a id="sym-254769"></a>

## UE::Learning::Random::DistributionMultinoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 448 · function

```
void UE::Learning::Random::DistributionMultinoulliMasked(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

AST · строки 448–501

```
455 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::DistributionMultinoulliMasked)
457 Вызывает check(Output.Num() == Logits.Num())
458 Вызывает check(Logits.Num() == Masked.Num())
460 Объявляет — const int32 ElementNum = Output.Num();
461 Если (ElementNum == 0)
463   Завершает вызов без значения
466 Объявляет — float MaxValue = -UE_MAX_FLT;
467 Объявляет — uint32 MaxIdx = INDEX_NONE;
469 Если (Scale < UE_SMALL_NUMBER)
471   Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
473     Если (!Masked[ElementIdx] && Logits[ElementIdx] > MaxValue)
475       Записывает в MaxValue значение Logits[ElementIdx]
476       Записывает в MaxIdx значение ElementIdx
480 Иначе
482   Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
484     Если (!Masked[ElementIdx])
486       Объявляет — const float ElementValue = Logits[ElementIdx] / Scale - FMath::Loge(-FMath::Loge(Uniform(State ^ 0x93575b09 ^ Int(ElementIdx ^ 0xa0c6ac79))));
488       Если (ElementValue > MaxValue)
490         Записывает в MaxValue значение ElementValue
491         Записывает в MaxIdx значение ElementIdx
497 Вызывает check(MaxIdx != INDEX_NONE)
499 Вызывает Array::Zero(Output)
500 Записывает в Output[MaxIdx] значение 1.0f
```

<a id="sym-254770"></a>

## UE::Learning::Random::DistributionBernoulli

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 503 · function

```
void UE::Learning::Random::DistributionBernoulli(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

AST · строки 503–538

```
509 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::DistributionBernoulli)
511 Вызывает check(Output.Num() == Logits.Num())
513 Объявляет — const int32 ElementNum = Output.Num();
515 Ветка препроцессора — #if UE_LEARNING_ISPC
516   Вызывает ispc::LearningRandomDistributionBernoulli( Output.GetData(), Logits.GetData(), ElementNum, State, Scale)
522   Ветка препроцессора — #else
523     Если (Scale < UE_SMALL_NUMBER)
525       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
527         Записывает в Output[ElementIdx] значение Logits[ElementIdx] > 0.0f ? 1.0f : 0.0f
530     Иначе
532       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
534         Записывает в Output[ElementIdx] значение Sigmoid(Logits[ElementIdx] / Scale) > Uniform(State ^ 0xf4021a46 ^ Int(ElementIdx ^ 0x7a8cc64e)) ? 1.0f : 0.0f
```

<a id="sym-254771"></a>

## UE::Learning::Random::DistributionBernoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 541 · function

```
void UE::Learning::Random::DistributionBernoulliMasked(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

AST · строки 541–579

```
548 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Random::DistributionBernoulliMasked)
550 Вызывает check(Output.Num() == Logits.Num())
551 Вызывает check(Logits.Num() == Masked.Num())
553 Объявляет — const int32 ElementNum = Output.Num();
555 Ветка препроцессора — #if UE_LEARNING_ISPC
556   Вызывает ispc::LearningRandomDistributionBernoulliMasked( Output.GetData(), Logits.GetData(), Masked.GetData(), ElementNum, State, Scale)
563   Ветка препроцессора — #else
564     Если (Scale < UE_SMALL_NUMBER)
566       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
568         Записывает в Output[ElementIdx] значение !Masked[ElementIdx] && Logits[ElementIdx] > 0.0f ? 1.0f : 0.0f
571     Иначе
573       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
575         Записывает в Output[ElementIdx] значение !Masked[ElementIdx] && Sigmoid(Logits[ElementIdx] / Scale) > Uniform(State ^ 0x8c992b7f ^ Int(ElementIdx ^ 0x1953d0fc)) ? 1.0f : 0.0f
```

<a id="sym-254772"></a>

## UE::Learning::Random::FrameInFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 581 · function

```
void UE::Learning::Random::FrameInFrameSet(int32 & OutEntryIdx,int32 & OutFrameIdx,const FFrameSet & FrameSet,const uint32 State)
```

AST · строки 581–591

```
587 Объявляет — const int32 TotalFrameNum = FrameSet.GetTotalFrameNum();
588 Объявляет — const int32 FrameOffset = IntInRange(0x26810f69 ^ State, 0, TotalFrameNum - 1);
589 Объявляет — const bool bFound = FrameSet.FindOffset(OutEntryIdx, OutFrameIdx, FrameOffset);
590 Вызывает check(bFound)
```

<a id="sym-254773"></a>

## UE::Learning::Random::FrameInFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 593 · function

```
void UE::Learning::Random::FrameInFrameRangeSet(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,const FFrameRangeSet & FrameRangeSet,const uint32 State)
```

AST · строки 593–604

```
600 Объявляет — const int32 TotalFrameNum = FrameRangeSet.GetTotalFrameNum();
601 Объявляет — const int32 FrameOffset = IntInRange(0x76ad14bb ^ State, 0, TotalFrameNum - 1);
602 Объявляет — const bool bFound = FrameRangeSet.FindOffset(OutEntryIdx, OutRangeIdx, OutRangeFrame, FrameOffset);
603 Вызывает check(bFound)
```

<a id="sym-254774"></a>

## UE::Learning::Random::SampleInt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 608 · function

```
uint32 UE::Learning::Random::SampleInt(uint32 & State)
```

AST · строки 608–612

```
610 Записывает в State значение Int(State ^ 0xba3030e4)
611 Возвращает Int(State ^ 0xfdb4f6bf)
```

<a id="sym-254775"></a>

## UE::Learning::Random::SampleFloat

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 614 · function

```
float UE::Learning::Random::SampleFloat(uint32 & State)
```

AST · строки 614–618

```
616 Записывает в State значение Int(State ^ 0x2b056265)
617 Возвращает Float(State ^ 0xd29c58ed)
```

<a id="sym-254776"></a>

## UE::Learning::Random::SampleIntInRange

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 620 · function

```
int32 UE::Learning::Random::SampleIntInRange(uint32 & State,const int32 Min,const int32 Max)
```

AST · строки 620–624

```
622 Записывает в State значение Int(State ^ 0xf732b4b4)
623 Возвращает IntInRange(State ^ 0x755e1fe4, Min, Max)
```

<a id="sym-254777"></a>

## UE::Learning::Random::SampleUniform

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 626 · function

```
float UE::Learning::Random::SampleUniform(uint32 & State,const float Min,const float Max)
```

AST · строки 626–633

```
631 Записывает в State значение Int(State ^ 0x462b86af)
632 Возвращает Uniform(State ^ 0x0c9be5a2, Min, Max)
```

<a id="sym-254778"></a>

## UE::Learning::Random::SampleGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 635 · function

```
float UE::Learning::Random::SampleGaussian(uint32 & State,const float Mean,const float Std)
```

AST · строки 635–642

```
640 Записывает в State значение Int(State ^ 0xca0ae9bd)
641 Возвращает Gaussian(State ^ 0x5df36815, Mean, Std)
```

<a id="sym-254779"></a>

## UE::Learning::Random::SampleVectorGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 644 · function

```
FVector UE::Learning::Random::SampleVectorGaussian(uint32 & State,const FVector Mean,const FVector Std)
```

AST · строки 644–651

```
649 Записывает в State значение Int(State ^ 0x9efa29b7)
650 Возвращает VectorGaussian(State ^ 0x57167b59, Mean, Std)
```

<a id="sym-254780"></a>

## UE::Learning::Random::SampleClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 653 · function

```
float UE::Learning::Random::SampleClippedGaussian(uint32 & State,const float Mean,const float Std,const float Clip)
```

AST · строки 653–661

```
659 Записывает в State значение Int(State ^ 0xcc10710e)
660 Возвращает ClippedGaussian(State ^ 0xcfc12df0, Mean, Std, Clip)
```

<a id="sym-254781"></a>

## UE::Learning::Random::SamplePlanarUniform

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 663 · function

```
FVector UE::Learning::Random::SamplePlanarUniform(uint32 & State,const float Min,const float Max,const FVector Axis0,const FVector Axis1)
```

AST · строки 663–672

```
670 Записывает в State значение Int(State ^ 0x4d3d153f)
671 Возвращает PlanarUniform(State ^ 0x28b92167, Min, Max, Axis0, Axis1)
```

<a id="sym-254782"></a>

## UE::Learning::Random::SamplePlanarGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 674 · function

```
FVector UE::Learning::Random::SamplePlanarGaussian(uint32 & State,const float Mean,const float Std,const FVector Axis0,const FVector Axis1)
```

AST · строки 674–683

```
681 Записывает в State значение Int(State ^ 0xafce90a5)
682 Возвращает PlanarGaussian(State ^ 0x8a6579c3, Mean, Std, Axis0, Axis1)
```

<a id="sym-254783"></a>

## UE::Learning::Random::SamplePlanarClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 685 · function

```
FVector UE::Learning::Random::SamplePlanarClippedGaussian(uint32 & State,const float Mean,const float Std,const float Clip,const FVector Axis0,const FVector Axis1)
```

AST · строки 685–695

```
693 Записывает в State значение Int(State ^ 0xf4af224c)
694 Возвращает PlanarClippedGaussian(State ^ 0x45ccf24f, Mean, Std, Clip, Axis0, Axis1)
```

<a id="sym-254784"></a>

## UE::Learning::Random::SamplePlanarDirection

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 697 · function

```
FVector UE::Learning::Random::SamplePlanarDirection(uint32 & State,const FVector Axis0,const FVector Axis1)
```

AST · строки 697–704

```
702 Записывает в State значение Int(State ^ 0xc763d831)
703 Возвращает PlanarDirection(State ^ 0x2898da60, Axis0)
```

<a id="sym-254785"></a>

## UE::Learning::Random::SampleRotation

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 706 · function

```
FQuat UE::Learning::Random::SampleRotation(uint32 & State)
```

AST · строки 706–710

```
708 Записывает в State значение Int(State ^ 0xa8a56b0c)
709 Возвращает Rotation(State ^ 0xeb4ff4d2)
```

<a id="sym-254786"></a>

## UE::Learning::Random::SampleIntArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 712 · function

```
void UE::Learning::Random::SampleIntArray(TLearningArrayView<1,uint32> Output,uint32 & State)
```

AST · строки 712–718

```
716 Записывает в State значение Int(State ^ 0xab9c9ee3)
717 Вызывает IntArray(Output, State ^ 0x6adcdb41)
```

<a id="sym-254787"></a>

## UE::Learning::Random::SampleIntArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 720 · function

```
void UE::Learning::Random::SampleIntArray(TLearningArrayView<1,uint32> Output,uint32 & State,const FIndexSet Indices)
```

AST · строки 720–727

```
725 Записывает в State значение Int(State ^ 0xab9c9ee3)
726 Вызывает IntArray(Output, State ^ 0x6adcdb41, Indices)
```

<a id="sym-254788"></a>

## UE::Learning::Random::SampleFloatArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 729 · function

```
void UE::Learning::Random::SampleFloatArray(TLearningArrayView<1,float> Output,uint32 & State)
```

AST · строки 729–735

```
733 Записывает в State значение Int(State ^ 0x543e2434)
734 Вызывает FloatArray(Output, State ^ 0x8a0b0503)
```

<a id="sym-254789"></a>

## UE::Learning::Random::SampleUniformArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 737 · function

```
void UE::Learning::Random::SampleUniformArray(TLearningArrayView<1,float> Output,uint32 & State,const float Min,const float Max)
```

AST · строки 737–745

```
743 Записывает в State значение Int(State ^ 0x8f086d42)
744 Вызывает UniformArray(Output, State ^ 0x2f3ca619, Min, Max)
```

<a id="sym-254790"></a>

## UE::Learning::Random::SampleGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 747 · function

```
void UE::Learning::Random::SampleGaussianArray(TLearningArrayView<1,float> Output,uint32 & State,const float Mean,const float Std)
```

AST · строки 747–755

```
753 Записывает в State значение Int(State ^ 0x82a69d18)
754 Вызывает GaussianArray(Output, State ^ 0xf2381309, Mean, Std)
```

<a id="sym-254791"></a>

## UE::Learning::Random::SampleClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 757 · function

```
void UE::Learning::Random::SampleClippedGaussianArray(TLearningArrayView<1,float> Output,uint32 & State,const float Mean,const float Std,const float Clip)
```

AST · строки 757–766

```
764 Записывает в State значение Int(State ^ 0xb96fa3cf)
765 Вызывает ClippedGaussianArray(Output, State ^ 0xfc1bc4a9, Mean, Std, Clip)
```

<a id="sym-254792"></a>

## UE::Learning::Random::SamplePlanarClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 768 · function

```
void UE::Learning::Random::SamplePlanarClippedGaussianArray(TLearningArrayView<1,FVector> Output,uint32 & State,const float Mean,const float Std,const float Clip,const FVector Axis0,const FVector Axis1)
```

AST · строки 768–779

```
777 Записывает в State значение Int(State ^ 0xb538a8b5)
778 Вызывает PlanarClippedGaussianArray(Output, State ^ 0x73a55e65, Mean, Std, Clip, Axis0, Axis1)
```

<a id="sym-254793"></a>

## UE::Learning::Random::SamplePlanarDirectionArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 781 · function

```
void UE::Learning::Random::SamplePlanarDirectionArray(TLearningArrayView<1,FVector> Output,uint32 & State,const FVector Axis0,const FVector Axis1)
```

AST · строки 781–789

```
787 Записывает в State значение Int(State ^ 0x3219c5db)
788 Вызывает PlanarDirectionArray(Output, State ^ 0x6bfd3e6a, Axis0, Axis1)
```

<a id="sym-254794"></a>

## UE::Learning::Random::SampleDistributionIndependantNormal

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 791 · function

```
void UE::Learning::Random::SampleDistributionIndependantNormal(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const float Scale)
```

AST · строки 791–805

```
798 Записывает в State значение Int(State ^ 0x984c4d5f)
799 Вызывает DistributionIndependantNormal( Output, State, Mean, LogStd, Scale)
```

<a id="sym-254795"></a>

## UE::Learning::Random::SampleDistributionIndependantNormalMasked

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 807 · function

```
void UE::Learning::Random::SampleDistributionIndependantNormalMasked(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const TLearningArrayView<1,const bool> Masked,const TLearningArrayView<1,const float> MaskedValues,const float Scale)
```

AST · строки 807–825

```
816 Записывает в State значение Int(State ^ 0xc58f03a8)
817 Вызывает DistributionIndependantNormalMasked( Output, State, Mean, LogStd, Masked, MaskedValues, Scale)
```

<a id="sym-254796"></a>

## UE::Learning::Random::SampleDistributionMultinoulli

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 827 · function

```
void UE::Learning::Random::SampleDistributionMultinoulli(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

AST · строки 827–839

```
833 Записывает в State значение Int(State ^ 0xc9261d09)
834 Вызывает DistributionMultinoulli( Output, State, Logits, Scale)
```

<a id="sym-254797"></a>

## UE::Learning::Random::SampleDistributionMultinoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 841 · function

```
void UE::Learning::Random::SampleDistributionMultinoulliMasked(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

AST · строки 841–855

```
848 Записывает в State значение Int(State ^ 0xb744ea38)
849 Вызывает DistributionMultinoulliMasked( Output, State, Logits, Masked, Scale)
```

<a id="sym-254798"></a>

## UE::Learning::Random::SampleDistributionBernoulli

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 857 · function

```
void UE::Learning::Random::SampleDistributionBernoulli(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

AST · строки 857–869

```
863 Записывает в State значение Int(State ^ 0xfeba3d63)
864 Вызывает DistributionBernoulli( Output, State, Logits, Scale)
```

<a id="sym-254799"></a>

## UE::Learning::Random::SampleDistributionBernoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 871 · function

```
void UE::Learning::Random::SampleDistributionBernoulliMasked(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

AST · строки 871–885

```
878 Записывает в State значение Int(State ^ 0x21610d4a)
879 Вызывает DistributionBernoulliMasked( Output, State, Logits, Masked, Scale)
```

<a id="sym-254800"></a>

## UE::Learning::Random::SampleFrameInFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 888 · function

```
void UE::Learning::Random::SampleFrameInFrameSet(int32 & OutEntryIdx,int32 & OutFrameIdx,uint32 & State,const FFrameSet & FrameSet)
```

AST · строки 888–900

```
894 Записывает в State значение Int(State ^ 0xfbfed01a)
895 Вызывает FrameInFrameSet( OutEntryIdx, OutFrameIdx, FrameSet, State ^ 0xef6c39f5)
```

<a id="sym-254801"></a>

## UE::Learning::Random::SampleFrameInFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningRandom.cpp, строка 902 · function

```
void UE::Learning::Random::SampleFrameInFrameRangeSet(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,uint32 & State,const FFrameRangeSet & FrameRangeSet)
```

AST · строки 902–916

```
909 Записывает в State значение Int(State ^ 0x54f54418)
910 Вызывает FrameInFrameRangeSet( OutEntryIdx, OutRangeIdx, OutRangeFrame, FrameRangeSet, State ^ 0xec5ae556)
```

<a id="sym-254802"></a>

## FLearningModule::StartupModule

Plugins/Experimental/LearningCore/Source/Learning/Public/Learning.h, строка 12 · prototype

```
void FLearningModule::StartupModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253805)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-254803"></a>

## FLearningModule::ShutdownModule

Plugins/Experimental/LearningCore/Source/Learning/Public/Learning.h, строка 13 · prototype

```
void FLearningModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253806)

<a id="sym-254804"></a>

## UE::Learning::Action::GetNormalizationOptionAsString

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 67 · function

```
FString UE::Learning::Action::GetNormalizationOptionAsString(const ENormalization NormalizationOption)
```

AST · строки 67–76

```
69 Выбор ветви — switch (NormalizationOption)
71   Ветка UE::Learning::Action::ENormalization::Manual
71     Возвращает TEXT("Manual")
72   Ветка UE::Learning::Action::ENormalization::AutoShared
72     Возвращает TEXT("AutoShared")
73   Ветка UE::Learning::Action::ENormalization::AutoPerDimension
73     Возвращает TEXT("AutoPerDimension")
74   Ветка default
74     Вызывает checkNoEntry()
74     Возвращает TEXT("")
```

<a id="sym-254805"></a>

## UE::Learning::Action::GetEncodingActivationAsString

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 188 · function

```
FString UE::Learning::Action::GetEncodingActivationAsString(const EEncodingActivationFunction ActivationFunction)
```

AST · строки 188–198

```
190 Выбор ветви — switch (ActivationFunction)
192   Ветка UE::Learning::Action::EEncodingActivationFunction::ELU
192     Возвращает TEXT("ELU")
193   Ветка UE::Learning::Action::EEncodingActivationFunction::ReLU
193     Возвращает TEXT("ReLU")
194   Ветка UE::Learning::Action::EEncodingActivationFunction::TanH
194     Возвращает TEXT("TanH")
195   Ветка UE::Learning::Action::EEncodingActivationFunction::GELU
195     Возвращает TEXT("GELU")
196   Ветка default
196     Вызывает checkNoEntry()
196     Возвращает TEXT("")
```

<a id="sym-254806"></a>

## UE::Learning::Action::FSchema::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 224 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateNull(const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253821)

<a id="sym-254807"></a>

## UE::Learning::Action::FSchema::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 225 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateContinuous(const FSchemaContinuousParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253822)

<a id="sym-254808"></a>

## UE::Learning::Action::FSchema::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 226 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateDiscreteExclusive(const FSchemaDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253823)

<a id="sym-254809"></a>

## UE::Learning::Action::FSchema::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 227 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateDiscreteInclusive(const FSchemaDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253824)

<a id="sym-254810"></a>

## UE::Learning::Action::FSchema::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 228 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateNamedDiscreteExclusive(const FSchemaNamedDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253825)

<a id="sym-254811"></a>

## UE::Learning::Action::FSchema::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 229 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateNamedDiscreteInclusive(const FSchemaNamedDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253826)

<a id="sym-254812"></a>

## UE::Learning::Action::FSchema::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 230 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateAnd(const FSchemaAndParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253827)

<a id="sym-254813"></a>

## UE::Learning::Action::FSchema::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 231 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateOrExclusive(const FSchemaOrExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253828)

<a id="sym-254814"></a>

## UE::Learning::Action::FSchema::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 232 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateOrInclusive(const FSchemaOrInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253829)

<a id="sym-254815"></a>

## UE::Learning::Action::FSchema::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 233 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateArray(const FSchemaArrayParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253830)

<a id="sym-254816"></a>

## UE::Learning::Action::FSchema::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 234 · prototype

```
UE_API FSchemaElement UE::Learning::Action::FSchema::CreateEncoding(const FSchemaEncodingParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253831)

<a id="sym-254817"></a>

## UE::Learning::Action::FSchema::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 236 · prototype

```
UE_API FSchemaContinuousParameters UE::Learning::Action::FSchema::GetContinuous(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253839)

<a id="sym-254818"></a>

## UE::Learning::Action::FSchema::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 237 · prototype

```
UE_API FSchemaDiscreteExclusiveParameters UE::Learning::Action::FSchema::GetDiscreteExclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253840)

<a id="sym-254819"></a>

## UE::Learning::Action::FSchema::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 238 · prototype

```
UE_API FSchemaDiscreteInclusiveParameters UE::Learning::Action::FSchema::GetDiscreteInclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253841)

<a id="sym-254820"></a>

## UE::Learning::Action::FSchema::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 239 · prototype

```
UE_API FSchemaNamedDiscreteExclusiveParameters UE::Learning::Action::FSchema::GetNamedDiscreteExclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253842)

<a id="sym-254821"></a>

## UE::Learning::Action::FSchema::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 240 · prototype

```
UE_API FSchemaNamedDiscreteInclusiveParameters UE::Learning::Action::FSchema::GetNamedDiscreteInclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253843)

<a id="sym-254822"></a>

## UE::Learning::Action::FSchema::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 241 · prototype

```
UE_API FSchemaAndParameters UE::Learning::Action::FSchema::GetAnd(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253844)

<a id="sym-254823"></a>

## UE::Learning::Action::FSchema::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 242 · prototype

```
UE_API FSchemaOrExclusiveParameters UE::Learning::Action::FSchema::GetOrExclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253845)

<a id="sym-254824"></a>

## UE::Learning::Action::FSchema::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 243 · prototype

```
UE_API FSchemaOrInclusiveParameters UE::Learning::Action::FSchema::GetOrInclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253846)

<a id="sym-254825"></a>

## UE::Learning::Action::FSchema::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 244 · prototype

```
UE_API FSchemaArrayParameters UE::Learning::Action::FSchema::GetArray(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253847)

<a id="sym-254826"></a>

## UE::Learning::Action::FSchema::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 245 · prototype

```
UE_API FSchemaEncodingParameters UE::Learning::Action::FSchema::GetEncoding(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253848)

<a id="sym-254827"></a>

## UE::Learning::Action::FSchema::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 248 · prototype

```
UE_API bool UE::Learning::Action::FSchema::IsValid(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253832)

Комментарий исходника

```
Checks if the given element is valid
```

<a id="sym-254828"></a>

## UE::Learning::Action::FSchema::GetType

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 251 · prototype

```
UE_API EType UE::Learning::Action::FSchema::GetType(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253833)

Комментарий исходника

```
Gets the type of the given element
```

<a id="sym-254829"></a>

## UE::Learning::Action::FSchema::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 254 · prototype

```
UE_API FName UE::Learning::Action::FSchema::GetTag(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253834)

Комментарий исходника

```
Gets the tag of the given element
```

<a id="sym-254830"></a>

## UE::Learning::Action::FSchema::GetEncodedVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 257 · prototype

```
UE_API int32 UE::Learning::Action::FSchema::GetEncodedVectorSize(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253835)

Комментарий исходника

```
Get the encoded vector size of the given element
```

<a id="sym-254831"></a>

## UE::Learning::Action::FSchema::GetActionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 260 · prototype

```
UE_API int32 UE::Learning::Action::FSchema::GetActionVectorSize(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253836)

Комментарий исходника

```
Get the action vector size of the given element
```

<a id="sym-254832"></a>

## UE::Learning::Action::FSchema::GetActionDistributionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 263 · prototype

```
UE_API int32 UE::Learning::Action::FSchema::GetActionDistributionVectorSize(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253837)

Комментарий исходника

```
Get the action distribution vector size of the given element
```

<a id="sym-254833"></a>

## UE::Learning::Action::FSchema::GetActionModifierVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 266 · prototype

```
UE_API int32 UE::Learning::Action::FSchema::GetActionModifierVectorSize(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253838)

Комментарий исходника

```
Get the action modifier vector size of the given element
```

<a id="sym-254834"></a>

## UE::Learning::Action::FSchema::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 269 · prototype

```
UE_API void UE::Learning::Action::FSchema::SetGeneration(const uint32 InGeneration)
```

[Разбор связанной реализации](symbols-0254.md#sym-253849)

Комментарий исходника

```
Set the current generation
```

<a id="sym-254835"></a>

## UE::Learning::Action::FSchema::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 272 · prototype

```
UE_API uint32 UE::Learning::Action::FSchema::GetGeneration() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253850)

Комментарий исходника

```
Get the current generation
```

<a id="sym-254836"></a>

## UE::Learning::Action::FSchema::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 275 · prototype

```
UE_API bool UE::Learning::Action::FSchema::IsEmpty() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253852)

Комментарий исходника

```
Checks if the given schema is empty of elements.
```

<a id="sym-254837"></a>

## UE::Learning::Action::FSchema::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 278 · prototype

```
UE_API void UE::Learning::Action::FSchema::Empty()
```

[Разбор связанной реализации](symbols-0254.md#sym-253851)

Комментарий исходника

```
Empty all internal buffers of elements. This invalidates all existing elements.
```

<a id="sym-254838"></a>

## UE::Learning::Action::FSchema::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 281 · prototype

```
UE_API void UE::Learning::Action::FSchema::Reset()
```

[Разбор связанной реализации](symbols-0254.md#sym-253853)

Комментарий исходника

```
Reset all internal buffers (without freeing memory). This invalidates all existing elements.
```

<a id="sym-254839"></a>

## UE::Learning::Action::FSchema::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 284 · prototype

```
UE_API bool UE::Learning::Action::FSchema::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0254.md#sym-253854)

Комментарий исходника

```
Serializes an action schema. Returns false if serialization fails.
```

<a id="sym-254840"></a>

## UE::Learning::Action::FObject::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 482 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateNull(const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253855)

<a id="sym-254841"></a>

## UE::Learning::Action::FObject::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 483 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateContinuous(const FObjectContinuousParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253856)

<a id="sym-254842"></a>

## UE::Learning::Action::FObject::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 484 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateDiscreteExclusive(const FObjectDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253857)

<a id="sym-254843"></a>

## UE::Learning::Action::FObject::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 485 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateDiscreteInclusive(const FObjectDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253858)

<a id="sym-254844"></a>

## UE::Learning::Action::FObject::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 486 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateNamedDiscreteExclusive(const FObjectNamedDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253859)

<a id="sym-254845"></a>

## UE::Learning::Action::FObject::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 487 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateNamedDiscreteInclusive(const FObjectNamedDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253860)

<a id="sym-254846"></a>

## UE::Learning::Action::FObject::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 488 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateAnd(const FObjectAndParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253861)

<a id="sym-254847"></a>

## UE::Learning::Action::FObject::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 489 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateOrExclusive(const FObjectOrExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253862)

<a id="sym-254848"></a>

## UE::Learning::Action::FObject::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 490 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateOrInclusive(const FObjectOrInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253863)

<a id="sym-254849"></a>

## UE::Learning::Action::FObject::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 491 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateArray(const FObjectArrayParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253864)

<a id="sym-254850"></a>

## UE::Learning::Action::FObject::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 492 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateEncoding(const FObjectEncodingParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253865)

<a id="sym-254851"></a>

## UE::Learning::Action::FObject::CreateFlowMatching

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 493 · prototype

```
UE_API FObjectElement UE::Learning::Action::FObject::CreateFlowMatching(const FObjectFlowMatchingParameters Parameters,const FName Tag=NAME_None)
```

Реализация для этой записи пока не установлена.

<a id="sym-254852"></a>

## UE::Learning::Action::FObject::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 495 · prototype

```
UE_API FObjectContinuousParameters UE::Learning::Action::FObject::GetContinuous(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253869)

<a id="sym-254853"></a>

## UE::Learning::Action::FObject::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 496 · prototype

```
UE_API FObjectDiscreteExclusiveParameters UE::Learning::Action::FObject::GetDiscreteExclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253870)

<a id="sym-254854"></a>

## UE::Learning::Action::FObject::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 497 · prototype

```
UE_API FObjectDiscreteInclusiveParameters UE::Learning::Action::FObject::GetDiscreteInclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253871)

<a id="sym-254855"></a>

## UE::Learning::Action::FObject::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 498 · prototype

```
UE_API FObjectNamedDiscreteExclusiveParameters UE::Learning::Action::FObject::GetNamedDiscreteExclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253872)

<a id="sym-254856"></a>

## UE::Learning::Action::FObject::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 499 · prototype

```
UE_API FObjectNamedDiscreteInclusiveParameters UE::Learning::Action::FObject::GetNamedDiscreteInclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253873)

<a id="sym-254857"></a>

## UE::Learning::Action::FObject::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 500 · prototype

```
UE_API FObjectAndParameters UE::Learning::Action::FObject::GetAnd(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253874)

<a id="sym-254858"></a>

## UE::Learning::Action::FObject::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 501 · prototype

```
UE_API FObjectOrExclusiveParameters UE::Learning::Action::FObject::GetOrExclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253875)

<a id="sym-254859"></a>

## UE::Learning::Action::FObject::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 502 · prototype

```
UE_API FObjectOrInclusiveParameters UE::Learning::Action::FObject::GetOrInclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253876)

<a id="sym-254860"></a>

## UE::Learning::Action::FObject::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 503 · prototype

```
UE_API FObjectArrayParameters UE::Learning::Action::FObject::GetArray(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253877)

<a id="sym-254861"></a>

## UE::Learning::Action::FObject::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 504 · prototype

```
UE_API FObjectEncodingParameters UE::Learning::Action::FObject::GetEncoding(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253878)

<a id="sym-254862"></a>

## UE::Learning::Action::FObject::GetFlowMatching

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 505 · prototype

```
UE_API FObjectFlowMatchingParameters UE::Learning::Action::FObject::GetFlowMatching(const FObjectElement Element) const
```

Реализация для этой записи пока не установлена.

<a id="sym-254863"></a>

## UE::Learning::Action::FObject::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 508 · prototype

```
UE_API bool UE::Learning::Action::FObject::IsValid(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253866)

Комментарий исходника

```
Checks if the given element is valid
```

<a id="sym-254864"></a>

## UE::Learning::Action::FObject::GetType

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 511 · prototype

```
UE_API EType UE::Learning::Action::FObject::GetType(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253867)

Комментарий исходника

```
Gets the type of the given element
```

<a id="sym-254865"></a>

## UE::Learning::Action::FObject::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 514 · prototype

```
UE_API FName UE::Learning::Action::FObject::GetTag(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253868)

Комментарий исходника

```
Gets the tag of the given element
```

<a id="sym-254866"></a>

## UE::Learning::Action::FObject::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 517 · prototype

```
UE_API void UE::Learning::Action::FObject::SetGeneration(const uint32 InGeneration)
```

[Разбор связанной реализации](symbols-0254.md#sym-253879)

Комментарий исходника

```
Set the current generation
```

<a id="sym-254867"></a>

## UE::Learning::Action::FObject::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 520 · prototype

```
UE_API uint32 UE::Learning::Action::FObject::GetGeneration() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253880)

Комментарий исходника

```
Get the current generation
```

<a id="sym-254868"></a>

## UE::Learning::Action::FObject::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 523 · prototype

```
UE_API bool UE::Learning::Action::FObject::IsEmpty() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253882)

Комментарий исходника

```
Checks if the given object is empty of elements.
```

<a id="sym-254869"></a>

## UE::Learning::Action::FObject::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 526 · prototype

```
UE_API void UE::Learning::Action::FObject::Empty()
```

[Разбор связанной реализации](symbols-0254.md#sym-253881)

Комментарий исходника

```
Empty all internal buffers of elements. This invalidates all existing elements.
```

<a id="sym-254870"></a>

## UE::Learning::Action::FObject::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 529 · prototype

```
UE_API void UE::Learning::Action::FObject::Reset()
```

[Разбор связанной реализации](symbols-0254.md#sym-253883)

Комментарий исходника

```
Reset all internal buffers (without freeing memory). This invalidates all existing elements.
```

<a id="sym-254871"></a>

## UE::Learning::Action::FObject::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 532 · prototype

```
UE_API bool UE::Learning::Action::FObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0254.md#sym-253884)

Комментарий исходника

```
Serializes an action object. Returns false if serialization fails.
```

<a id="sym-254872"></a>

## UE::Learning::Action::FModifier::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 650 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateNull(const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253885)

<a id="sym-254873"></a>

## UE::Learning::Action::FModifier::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 651 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateContinuous(const FModifierContinuousParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253886)

<a id="sym-254874"></a>

## UE::Learning::Action::FModifier::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 652 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateDiscreteExclusive(const FModifierDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253887)

<a id="sym-254875"></a>

## UE::Learning::Action::FModifier::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 653 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateDiscreteInclusive(const FModifierDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253888)

<a id="sym-254876"></a>

## UE::Learning::Action::FModifier::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 654 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateNamedDiscreteExclusive(const FModifierNamedDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253889)

<a id="sym-254877"></a>

## UE::Learning::Action::FModifier::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 655 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateNamedDiscreteInclusive(const FModifierNamedDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253890)

<a id="sym-254878"></a>

## UE::Learning::Action::FModifier::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 656 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateAnd(const FModifierAndParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253891)

<a id="sym-254879"></a>

## UE::Learning::Action::FModifier::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 657 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateOrExclusive(const FModifierOrExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253892)

<a id="sym-254880"></a>

## UE::Learning::Action::FModifier::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 658 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateOrInclusive(const FModifierOrInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253893)

<a id="sym-254881"></a>

## UE::Learning::Action::FModifier::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 659 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateArray(const FModifierArrayParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253894)

<a id="sym-254882"></a>

## UE::Learning::Action::FModifier::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 660 · prototype

```
UE_API FModifierElement UE::Learning::Action::FModifier::CreateEncoding(const FModifierEncodingParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0254.md#sym-253895)

<a id="sym-254883"></a>

## UE::Learning::Action::FModifier::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 662 · prototype

```
UE_API FModifierContinuousParameters UE::Learning::Action::FModifier::GetContinuous(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253899)

<a id="sym-254884"></a>

## UE::Learning::Action::FModifier::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 663 · prototype

```
UE_API FModifierDiscreteExclusiveParameters UE::Learning::Action::FModifier::GetDiscreteExclusive(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253900)

<a id="sym-254885"></a>

## UE::Learning::Action::FModifier::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 664 · prototype

```
UE_API FModifierDiscreteInclusiveParameters UE::Learning::Action::FModifier::GetDiscreteInclusive(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253901)

<a id="sym-254886"></a>

## UE::Learning::Action::FModifier::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 665 · prototype

```
UE_API FModifierNamedDiscreteExclusiveParameters UE::Learning::Action::FModifier::GetNamedDiscreteExclusive(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253902)

<a id="sym-254887"></a>

## UE::Learning::Action::FModifier::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 666 · prototype

```
UE_API FModifierNamedDiscreteInclusiveParameters UE::Learning::Action::FModifier::GetNamedDiscreteInclusive(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253903)

<a id="sym-254888"></a>

## UE::Learning::Action::FModifier::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 667 · prototype

```
UE_API FModifierAndParameters UE::Learning::Action::FModifier::GetAnd(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253904)

<a id="sym-254889"></a>

## UE::Learning::Action::FModifier::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 668 · prototype

```
UE_API FModifierOrExclusiveParameters UE::Learning::Action::FModifier::GetOrExclusive(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253905)

<a id="sym-254890"></a>

## UE::Learning::Action::FModifier::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 669 · prototype

```
UE_API FModifierOrInclusiveParameters UE::Learning::Action::FModifier::GetOrInclusive(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253906)

<a id="sym-254891"></a>

## UE::Learning::Action::FModifier::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 670 · prototype

```
UE_API FModifierArrayParameters UE::Learning::Action::FModifier::GetArray(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253907)

<a id="sym-254892"></a>

## UE::Learning::Action::FModifier::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 671 · prototype

```
UE_API FModifierEncodingParameters UE::Learning::Action::FModifier::GetEncoding(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253908)

<a id="sym-254893"></a>

## UE::Learning::Action::FModifier::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 674 · prototype

```
UE_API bool UE::Learning::Action::FModifier::IsValid(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253896)

Комментарий исходника

```
Checks if the given element is valid
```

<a id="sym-254894"></a>

## UE::Learning::Action::FModifier::GetType

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 677 · prototype

```
UE_API EType UE::Learning::Action::FModifier::GetType(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253897)

Комментарий исходника

```
Gets the type of the given element
```

<a id="sym-254895"></a>

## UE::Learning::Action::FModifier::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 680 · prototype

```
UE_API FName UE::Learning::Action::FModifier::GetTag(const FModifierElement Element) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253898)

Комментарий исходника

```
Gets the tag of the given element
```

<a id="sym-254896"></a>

## UE::Learning::Action::FModifier::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 683 · prototype

```
UE_API void UE::Learning::Action::FModifier::SetGeneration(const uint32 InGeneration)
```

[Разбор связанной реализации](symbols-0254.md#sym-253909)

Комментарий исходника

```
Set the current generation
```

<a id="sym-254897"></a>

## UE::Learning::Action::FModifier::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 686 · prototype

```
UE_API uint32 UE::Learning::Action::FModifier::GetGeneration() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253910)

Комментарий исходника

```
Get the current generation
```

<a id="sym-254898"></a>

## UE::Learning::Action::FModifier::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 689 · prototype

```
UE_API bool UE::Learning::Action::FModifier::IsEmpty() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253912)

Комментарий исходника

```
Checks if the given object is empty of elements.
```

<a id="sym-254899"></a>

## UE::Learning::Action::FModifier::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 692 · prototype

```
UE_API void UE::Learning::Action::FModifier::Empty()
```

[Разбор связанной реализации](symbols-0254.md#sym-253911)

Комментарий исходника

```
Empty all internal buffers of elements. This invalidates all existing elements.
```

<a id="sym-254900"></a>

## UE::Learning::Action::FModifier::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 695 · prototype

```
UE_API void UE::Learning::Action::FModifier::Reset()
```

[Разбор связанной реализации](symbols-0254.md#sym-253913)

Комментарий исходника

```
Reset all internal buffers (without freeing memory). This invalidates all existing elements.
```

<a id="sym-254901"></a>

## UE::Learning::Action::FModifier::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 698 · prototype

```
UE_API bool UE::Learning::Action::FModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0254.md#sym-253914)

Комментарий исходника

```
Serializes an action modifier object. Returns false if serialization fails.
```

<a id="sym-254902"></a>

## UE::Learning::Action::GetSchemaObjectsCompatibilityHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 732 · prototype

```
UE_API int32 UE::Learning::Action::GetSchemaObjectsCompatibilityHash(const FSchema & Schema,const FSchemaElement SchemaElement,const int32 Salt=0x49710e77)
```

[Разбор связанной реализации](symbols-0254.md#sym-253921)

Комментарий исходника

```
Gets a hash value representing object compatibility between schemas i.e. if objects from one schema can be used by objects expecting another 
schema. This is not a cryptographic hash, and so `AreSchemaObjectsCompatible` should still be used as the ultimate source of truth.
This function returns an int32 so that it can be used in blueprints.

@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param Salt						Hash salt
```

<a id="sym-254903"></a>

## UE::Learning::Action::AreSchemaObjectsCompatible

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 746 · prototype

```
UE_API bool UE::Learning::Action::AreSchemaObjectsCompatible(const FSchema & SchemaA,const FSchemaElement SchemaElementA,const FSchema & SchemaB,const FSchemaElement SchemaElementB)
```

[Разбор связанной реализации](symbols-0254.md#sym-253922)

Комментарий исходника

```
Test if two schemas are compatible i.e. if objects from one schema can be used by objects expecting another schema. 

@param SchemaA					First Schema
@param SchemaElementA			First Schema Element
@param SchemaB					Second Schema
@param SchemaElementB			Second Schema Element
@returns							true when the schemas are compatible
```

<a id="sym-254904"></a>

## UE::Learning::Action::MakeDecoderNetworkModelBuilderElementFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 781 · prototype

```
UE_API void UE::Learning::Action::MakeDecoderNetworkModelBuilderElementFromSchema(NNE::RuntimeBasic::FModelBuilderElement & OutElement,NNE::RuntimeBasic::FModelBuilder & Builder,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings=FNetworkSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253923)

Комментарий исходника

```
Make a NNE::RuntimeBasic::FModelBuilderElement for the given Schema. This can be used if you want to plug the Decoder generated by this 
schema as a part of a larger model you are making with a NNE::RuntimeBasic::FModelBuilder.

@param OutElement				Output Builder Element
@param Builder					Model Builder
@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param NetworkSettings			Network Generation Settings
```

<a id="sym-254905"></a>

## UE::Learning::Action::GenerateDecoderNetworkFileDataFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 800 · prototype

```
UE_API void UE::Learning::Action::GenerateDecoderNetworkFileDataFromSchema(TArray<uint8> & OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings=FNetworkSettings (),const uint32 Seed=0x05dbd1f5)
```

[Разбор связанной реализации](symbols-0254.md#sym-253924)

Комментарий исходника

```
Generate FileData for a Neural Network that can act as a Decoder for the given schema. This network will take as input a vector of size
EncodedActionSize and produce a vector of size ActionDistributionVectorSize.

@param OutFileData				Output File Data to write to
@param OutInputSize				Size of the vector this network takes as input
@param OutOutputSize				Size of the vector this network takes as output
@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param NetworkSettings			Network Generation Settings
@param Seed						The random seed used in initializing the network weights
```

<a id="sym-254906"></a>

## UE::Learning::Action::SampleVectorFromDistributionVector

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 820 · prototype

```
UE_API void UE::Learning::Action::SampleVectorFromDistributionVector(uint32 & InOutRandomState,TLearningArrayView<1,float> OutActionVector,const TLearningArrayView<1,const float> ActionDistributionVector,const TLearningArrayView<1,const float> ActionModifierVector,const FSchema & Schema,const FSchemaElement SchemaElement,const float ActionNoiseScale=1.0f)
```

[Разбор связанной реализации](symbols-0254.md#sym-253925)

Комментарий исходника

```
Sample an action vector from a vector representing the action distribution.

@param InOutRandomState			Random State/Seed to use when sampling the action vector
@param OutActionVector			Output action vector
@param ActionDistributionVector	Input Action Distribution vector
@param ActionModifierVector		Input Action Modifier vector
@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param ActionNoiseScale			Scale factor for the noise. Set this to zero to always choose the mean (expected) action.
```

<a id="sym-254907"></a>

## UE::Learning::Action::SetVectorFromObject

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 838 · prototype

```
UE_API void UE::Learning::Action::SetVectorFromObject(TLearningArrayView<1,float> OutActionVector,const FSchema & Schema,const FSchemaElement SchemaElement,const FObject & Object,const FObjectElement ObjectElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253926)

Комментарий исходника

```
Convert an action object into an action vector.

@param OutActionVector			Output action vector
@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param Object					Action Object
@param ObjectElement				Action Object Element
```

<a id="sym-254908"></a>

## UE::Learning::Action::GetObjectFromVector

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 854 · prototype

```
UE_API void UE::Learning::Action::GetObjectFromVector(FObject & OutObject,FObjectElement & OutObjectElement,const FSchema & Schema,const FSchemaElement SchemaElement,const TLearningArrayView<1,const float> ActionVector)
```

[Разбор связанной реализации](symbols-0254.md#sym-253927)

Комментарий исходника

```
Convert an action vector into an action object

@param OutObject					Output Action Object
@param OutObjectElement			Output Action Object Element
@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param ActionVector				Input Action vector
```

<a id="sym-254909"></a>

## UE::Learning::Action::SetVectorFromModifier

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 870 · prototype

```
UE_API void UE::Learning::Action::SetVectorFromModifier(TLearningArrayView<1,float> OutActionModifierVector,const FSchema & Schema,const FSchemaElement SchemaElement,const FModifier & Modifier,const FModifierElement ModifierElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253928)

Комментарий исходника

```
Convert an action modifier into an action modifier vector.

@param OutActionModifierVector	Output action modifier vector
@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param Modifier					Action Modifier
@param ModifierElement			Action Modifier Element
```

<a id="sym-254910"></a>

## UE::Learning::Action::GetModifierFromVector

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 886 · prototype

```
UE_API void UE::Learning::Action::GetModifierFromVector(FModifier & OutModifier,FModifierElement & OutModifierElement,const FSchema & Schema,const FSchemaElement SchemaElement,const TLearningArrayView<1,const float> ActionModifierVector)
```

[Разбор связанной реализации](symbols-0254.md#sym-253929)

Комментарий исходника

```
Convert an action modifier vector into an action modifier

@param OutModifier				Output Action Modifier
@param OutModifierElement		Output Action Modifier Element
@param Schema					Action Schema
@param SchemaElement				Action Schema Element
@param ActionModifierVector		Input Action Modifier vector
```

<a id="sym-254911"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 894 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,UE::Learning::Action::FSchemaElement & SchemaElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253930)

<a id="sym-254912"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 895 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,UE::Learning::Action::FObjectElement & ObjectElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253931)

<a id="sym-254913"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 896 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,UE::Learning::Action::FModifierElement & ModifierElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253932)

<a id="sym-254914"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 897 · prototype

```
UE_API bool operator ==(const UE::Learning::Action::FSchemaElement & Lhs,const UE::Learning::Action::FSchemaElement & Rhs)
```

[Разбор связанной реализации](symbols-0254.md#sym-253933)

<a id="sym-254915"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 898 · prototype

```
UE_API bool operator ==(const UE::Learning::Action::FObjectElement & Lhs,const UE::Learning::Action::FObjectElement & Rhs)
```

[Разбор связанной реализации](symbols-0254.md#sym-253934)

<a id="sym-254916"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 899 · prototype

```
UE_API bool operator ==(const UE::Learning::Action::FModifierElement & Lhs,const UE::Learning::Action::FModifierElement & Rhs)
```

[Разбор связанной реализации](symbols-0254.md#sym-253935)

<a id="sym-254917"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 900 · prototype

```
UE_API uint32 GetTypeHash(const UE::Learning::Action::FSchemaElement & SchemaElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253936)

<a id="sym-254918"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 901 · prototype

```
UE_API uint32 GetTypeHash(const UE::Learning::Action::FObjectElement & ObjectElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253937)

<a id="sym-254919"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAction.h, строка 902 · prototype

```
UE_API uint32 GetTypeHash(const UE::Learning::Action::FModifierElement & ModifierElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253938)

<a id="sym-254920"></a>

## UE::Learning::FAdamOptimizer::FAdamOptimizer

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAdamOptimizer.h, строка 36 · prototype

```
UE_API UE::Learning::FAdamOptimizer::FAdamOptimizer(const uint32 Seed,const FAdamOptimizerSettings & InSettings=FAdamOptimizerSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253939)

<a id="sym-254921"></a>

## UE::Learning::FAdamOptimizer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAdamOptimizer.h, строка 38 · prototype

```
UE_API void UE::Learning::FAdamOptimizer::Resize(const int32 SampleNum,const int32 DimensionsNum)
```

[Разбор связанной реализации](symbols-0254.md#sym-253940)

<a id="sym-254922"></a>

## UE::Learning::FAdamOptimizer::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAdamOptimizer.h, строка 40 · prototype

```
UE_API void UE::Learning::FAdamOptimizer::Reset(TLearningArrayView<2,float> OutSamples,const TLearningArrayView<1,const float> InitialGuess)
```

[Разбор связанной реализации](symbols-0254.md#sym-253942)

<a id="sym-254923"></a>

## UE::Learning::FAdamOptimizer::Update

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAdamOptimizer.h, строка 44 · prototype

```
UE_API void UE::Learning::FAdamOptimizer::Update(TLearningArrayView<2,float> InOutSamples,const TLearningArrayView<1,const float> Losses,const ELogSetting LogSettings=ELogSetting::Normal)
```

[Разбор связанной реализации](symbols-0254.md#sym-253943)

<a id="sym-254924"></a>

## UE::Learning::FAdamOptimizer::Sample

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningAdamOptimizer.h, строка 51 · prototype

```
UE_API void UE::Learning::FAdamOptimizer::Sample(TLearningArrayView<2,float> OutSamples)
```

[Разбор связанной реализации](symbols-0254.md#sym-253941)

<a id="sym-254925"></a>

## UE::Learning::FIndexSetIterator::FIndexSetIterator

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 43 · function

```
UE::Learning::FIndexSetIterator::FIndexSetIterator(const int32 * InPtr)
```

AST · строки 43–43

```
43 Инициализирует — : bUseIndex(false), Index(0), Ptr(InPtr)
43 Пустое тело функции.
```

<a id="sym-254926"></a>

## UE::Learning::FIndexSetIterator::FIndexSetIterator

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 44 · function

```
UE::Learning::FIndexSetIterator::FIndexSetIterator(int32 InIndex)
```

AST · строки 44–44

```
44 Инициализирует — : bUseIndex(true), Index(InIndex), Ptr(nullptr)
44 Пустое тело функции.
```

<a id="sym-254927"></a>

## UE::Learning::FIndexSetIterator::operator !=

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 46 · function

```
bool UE::Learning::FIndexSetIterator::operator !=(const FIndexSetIterator & Rhs) const
```

AST · строки 46–46

```
46 Возвращает bUseIndex ? Index != Rhs.Index : Ptr != Rhs.Ptr
```

<a id="sym-254928"></a>

## UE::Learning::FIndexSetIterator::operator ++

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 47 · function

```
FIndexSetIterator & UE::Learning::FIndexSetIterator::operator ++()
```

Границы Ctags · строки 47–47

```
47 Если (bUseIndex)
47   Операция — Index++
47 Иначе
47   Операция — Ptr++
47 Операция — ;
47 Возвращает *this
```

<a id="sym-254929"></a>

## UE::Learning::FIndexSetIterator::operator *

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 48 · function

```
int32 UE::Learning::FIndexSetIterator::operator *() const
```

AST · строки 48–48

```
48 Возвращает bUseIndex ? Index : *Ptr
```

<a id="sym-254930"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 74 · prototype

```
UE::Learning::FIndexSet::FIndexSet()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-254931"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 75 · function

```
UE::Learning::FIndexSet::FIndexSet(const int32 InSingleIndex)
```

AST · строки 75–75

```
75 Инициализирует — : SliceStart(InSingleIndex), SliceNum(1)
75 Пустое тело функции.
```

<a id="sym-254932"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 76 · function

```
UE::Learning::FIndexSet::FIndexSet(const int32 InSliceStart,const int32 InSliceNum)
```

AST · строки 76–76

```
76 Инициализирует — : SliceStart(InSliceStart), SliceNum(InSliceNum)
76 Пустое тело функции.
```

<a id="sym-254933"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 77 · function

```
UE::Learning::FIndexSet::FIndexSet(const TArrayView<const int32> InIndices)
```

AST · строки 77–77

```
77 Инициализирует — : Indices(InIndices)
77 Пустое тело функции.
```

<a id="sym-254934"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 78 · function

```
UE::Learning::FIndexSet::FIndexSet(const TLearningArrayView<1,const int32> InIndices)
```

AST · строки 78–78

```
78 Инициализирует — : Indices(InIndices)
78 Пустое тело функции.
```

<a id="sym-254935"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 79 · function

```
UE::Learning::FIndexSet::FIndexSet(const TArrayView<int32> InIndices)
```

AST · строки 79–79

```
79 Инициализирует — : Indices(InIndices)
79 Пустое тело функции.
```

<a id="sym-254936"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 80 · function

```
UE::Learning::FIndexSet::FIndexSet(const TLearningArrayView<1,int32> InIndices)
```

AST · строки 80–80

```
80 Инициализирует — : Indices(InIndices)
80 Пустое тело функции.
```

<a id="sym-254937"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 81 · function

```
UE::Learning::FIndexSet::FIndexSet(std::initializer_list<int32> InIndices)
```

AST · строки 81–81

```
81 Инициализирует — : Indices(InIndices)
81 Пустое тело функции.
```

<a id="sym-254938"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 84 · function

```
UE::Learning::FIndexSet::FIndexSet(const TArray<int32,InAllocatorType> & InIndices)
```

AST · строки 84–84

```
84 Инициализирует — : Indices(InIndices)
84 Пустое тело функции.
```

<a id="sym-254939"></a>

## UE::Learning::FIndexSet::FIndexSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 87 · function

```
UE::Learning::FIndexSet::FIndexSet(const TLearningArray<1,int32,InAllocatorType> & InIndices)
```

AST · строки 87–87

```
87 Инициализирует — : Indices(InIndices)
87 Пустое тело функции.
```

<a id="sym-254940"></a>

## UE::Learning::FIndexSet::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 89 · function

```
FIndexSet & UE::Learning::FIndexSet::operator =(const int32 InSingleIndex)
```

Границы Ctags · строки 89–89

```
89 Записывает в SliceStart значение InSingleIndex
89 Записывает в SliceNum значение 1
89 Записывает в Indices значение TLearningArrayView<1, const int32>()
89 Возвращает *this
```

<a id="sym-254941"></a>

## UE::Learning::FIndexSet::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 90 · function

```
FIndexSet & UE::Learning::FIndexSet::operator =(const TArrayView<const int32> InIndices)
```

Границы Ctags · строки 90–90

```
90 Записывает в SliceStart значение 0
90 Записывает в SliceNum значение 0
90 Записывает в Indices значение InIndices
90 Возвращает *this
```

<a id="sym-254942"></a>

## UE::Learning::FIndexSet::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 91 · function

```
FIndexSet & UE::Learning::FIndexSet::operator =(TLearningArrayView<1,const int32> InIndices)
```

Границы Ctags · строки 91–91

```
91 Записывает в SliceStart значение 0
91 Записывает в SliceNum значение 0
91 Записывает в Indices значение InIndices
91 Возвращает *this
```

<a id="sym-254943"></a>

## UE::Learning::FIndexSet::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 94 · function

```
FIndexSet & UE::Learning::FIndexSet::operator =(const TArray<int32,InAllocatorType> & InIndices)
```

Границы Ctags · строки 94–94

```
94 Записывает в SliceStart значение 0
94 Записывает в SliceNum значение 0
94 Записывает в Indices значение InIndices
94 Возвращает *this
```

<a id="sym-254944"></a>

## UE::Learning::FIndexSet::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 97 · function

```
FIndexSet & UE::Learning::FIndexSet::operator =(const TLearningArray<1,int32,InAllocatorType> & InIndices)
```

Границы Ctags · строки 97–97

```
97 Записывает в SliceStart значение 0
97 Записывает в SliceNum значение 0
97 Записывает в Indices значение InIndices
97 Возвращает *this
```

<a id="sym-254945"></a>

## UE::Learning::FIndexSet::ToArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 99 · function

```
TArray<int32> UE::Learning::FIndexSet::ToArray() const
```

AST · строки 99–109

```
101 Объявляет — const int32 IdxNum = Num();
102 Объявляет — TArray<int32> Out;
103 Вызывает Out.SetNumUninitialized(IdxNum)
104 Цикл — for (int32 Idx = 0; Idx < IdxNum; Idx++)
106   Записывает в Out[Idx] значение (*this)[Idx]
108 Возвращает Out
```

<a id="sym-254946"></a>

## UE::Learning::FIndexSet::TryMakeSlice

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 121 · prototype

```
UE_API bool UE::Learning::FIndexSet::TryMakeSlice()
```

[Разбор связанной реализации](symbols-0254.md#sym-253944)

Комментарий исходника

```
Attempts to convert this IndexSet from a view of indices into a slice for more efficient
processing. This works by finding the minimum and maximum elements in the array and comparing 
the range of this min and max to the number of elements. When indices are consecutive `Max - Min + 1 == Num`.

Warning: this algorithm works on the assumption that there are no duplicate indices in the view. If there
are duplicate indices in your set this will not give the correct result.

@returns true if conversion to a slice is successful
```

<a id="sym-254947"></a>

## UE::Learning::FIndexSet::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 123 · function

```
int32 UE::Learning::FIndexSet::operator [](const int32 Index) const
```

AST · строки 123–126

```
125 Возвращает IsSlice() ? SliceStart + Index : Indices[Index]
```

<a id="sym-254948"></a>

## UE::Learning::FIndexSet::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 128 · function

```
int32 UE::Learning::FIndexSet::Num() const
```

AST · строки 128–131

```
130 Возвращает IsSlice() ? SliceNum : Indices.Num()
```

<a id="sym-254949"></a>

## UE::Learning::FIndexSet::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 133 · function

```
FIndexSet UE::Learning::FIndexSet::Slice(const int32 InStart,const int32 InNum) const
```

AST · строки 133–143

```
135 Если (IsSlice())
137   Вызывает check(InStart >= 0)
138   Вызывает check(InNum >= 0)
139   Вызывает check(InStart + InNum <= SliceNum)
142 Возвращает IsSlice() ? FIndexSet(SliceStart + InStart, InNum) : Indices.Slice(InStart, InNum)
```

<a id="sym-254950"></a>

## UE::Learning::FIndexSet::Contains

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 145 · function

```
bool UE::Learning::FIndexSet::Contains(const int32 Index) const
```

AST · строки 145–148

```
147 Возвращает IsSlice() ? (Index >= SliceStart && Index < SliceStart + SliceNum) : Indices.Contains(Index)
```

<a id="sym-254951"></a>

## UE::Learning::FIndexSet::Find

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 150 · function

```
int32 UE::Learning::FIndexSet::Find(const int32 Index) const
```

AST · строки 150–172

```
152 Если (IsSlice())
154   Если (Index >= SliceStart && Index < SliceStart + SliceNum)
156     Возвращает Index - SliceStart
158   Иначе
160     Возвращает INDEX_NONE
163 Иначе
165   Объявляет — const int32 IndexNum = Indices.Num();
166   Цикл — for (int32 Idx = 0; Idx < IndexNum; Idx++)
168     Если (Indices[Idx] == Index)
168       Возвращает Idx
170   Возвращает INDEX_NONE
```

<a id="sym-254952"></a>

## UE::Learning::FIndexSet::begin

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 174 · function

```
FIndexSetIterator UE::Learning::FIndexSet::begin() const
```

AST · строки 174–179

```
176 Возвращает IsSlice() ? FIndexSetIterator(SliceStart) : FIndexSetIterator(Indices.GetData())
```

<a id="sym-254953"></a>

## UE::Learning::FIndexSet::end

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 181 · function

```
FIndexSetIterator UE::Learning::FIndexSet::end() const
```

AST · строки 181–186

```
183 Возвращает IsSlice() ? FIndexSetIterator(SliceStart + SliceNum) : FIndexSetIterator(Indices.GetData() + Indices.Num())
```

<a id="sym-254954"></a>

## UE::Learning::FIndexSet::IsSlice

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 188 · function

```
bool UE::Learning::FIndexSet::IsSlice() const
```

AST · строки 188–188

```
188 Возвращает Indices.GetData() == nullptr
```

<a id="sym-254955"></a>

## UE::Learning::FIndexSet::GetSliceStart

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 189 · function

```
int32 UE::Learning::FIndexSet::GetSliceStart() const
```

AST · строки 189–189

```
189 Вызывает check(IsSlice())
189 Возвращает SliceStart
```

<a id="sym-254956"></a>

## UE::Learning::FIndexSet::GetSliceNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 190 · function

```
int32 UE::Learning::FIndexSet::GetSliceNum() const
```

AST · строки 190–190

```
190 Вызывает check(IsSlice())
190 Возвращает SliceNum
```

<a id="sym-254957"></a>

## UE::Learning::FIndexSet::GetIndices

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 191 · function

```
TLearningArrayView<1,const int32> UE::Learning::FIndexSet::GetIndices() const
```

AST · строки 191–191

```
191 Вызывает check(!IsSlice())
191 Возвращает Indices
```

<a id="sym-254958"></a>

## UE::Learning::SlicedParallelFor

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 210 · prototype

```
UE_API void UE::Learning::SlicedParallelFor(const int32 Num,const int32 MinSliceElementNum,const TFunctionRef<void (const int32 Start,const int32 Length)> Body)
```

Комментарий исходника

```
Similar to `ParallelFor` but instead of providing a single index to the callback it provides a slice for the
callback to loop over. The advantage here is that it gives the compiler a chance of optimizing the loop code
in the callback such as unrolling and auto-vectorizing. This is important when the number of items to loop
over is large (e.g. ~1000) since otherwise this would produce an individual function call for every element
in the loop.

@param Num					Number of elements to iterate over
@param MinSliceElementNum		Minimum number of elements to include in each call to Body
@param Body					Callback taking start and stop index slice of Num
```

<a id="sym-254959"></a>

## UE::Learning::SerializeToBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 215 · function

```
void UE::Learning::SerializeToBytes(int64 & InOutOffset,TLearningArrayView<1,uint8> Bytes,const uint8 InValue)
```

AST · строки 215–220

```
217 Вызывает check(InOutOffset + (int64)sizeof(uint8) <= Bytes.Num())
218 Вызывает FMemory::Memcpy(&Bytes[InOutOffset], (uint8*)&InValue, sizeof(uint8))
219 Обновляет InOutOffset операцией += с sizeof(uint8)
```

<a id="sym-254960"></a>

## UE::Learning::SerializeToBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 225 · function

```
void UE::Learning::SerializeToBytes(int64 & InOutOffset,TLearningArrayView<1,uint8> Bytes,const int32 InValue)
```

AST · строки 225–230

```
227 Вызывает check(InOutOffset + (int64)sizeof(int32) <= Bytes.Num())
228 Вызывает FMemory::Memcpy(&Bytes[InOutOffset], (uint8*)&InValue, sizeof(int32))
229 Обновляет InOutOffset операцией += с sizeof(int32)
```

<a id="sym-254961"></a>

## UE::Learning::SerializeToBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 235 · function

```
void UE::Learning::SerializeToBytes(int64 & InOutOffset,TLearningArrayView<1,uint8> Bytes,const int64 InValue)
```

AST · строки 235–240

```
237 Вызывает check(InOutOffset + (int64)sizeof(int64) <= Bytes.Num())
238 Вызывает FMemory::Memcpy(&Bytes[InOutOffset], (uint8*)&InValue, sizeof(int64))
239 Обновляет InOutOffset операцией += с sizeof(int64)
```

<a id="sym-254962"></a>

## UE::Learning::DeserializeFromBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 245 · function

```
void UE::Learning::DeserializeFromBytes(int64 & InOutOffset,TLearningArrayView<1,const uint8> Bytes,uint8 & OutValue)
```

AST · строки 245–250

```
247 Вызывает check(InOutOffset + (int64)sizeof(uint8) <= Bytes.Num())
248 Вызывает FMemory::Memcpy((uint8*)&OutValue, &Bytes[InOutOffset], sizeof(uint8))
249 Обновляет InOutOffset операцией += с sizeof(uint8)
```

<a id="sym-254963"></a>

## UE::Learning::DeserializeFromBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 255 · function

```
void UE::Learning::DeserializeFromBytes(int64 & InOutOffset,TLearningArrayView<1,const uint8> Bytes,int32 & OutValue)
```

AST · строки 255–260

```
257 Вызывает check(InOutOffset + (int64)sizeof(int32) <= Bytes.Num())
258 Вызывает FMemory::Memcpy((uint8*)&OutValue, &Bytes[InOutOffset], sizeof(int32))
259 Обновляет InOutOffset операцией += с sizeof(int32)
```

<a id="sym-254964"></a>

## UE::Learning::DeserializeFromBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 265 · function

```
void UE::Learning::DeserializeFromBytes(int64 & InOutOffset,TLearningArrayView<1,const uint8> Bytes,int64 & OutValue)
```

AST · строки 265–270

```
267 Вызывает check(InOutOffset + (int64)sizeof(int64) <= Bytes.Num())
268 Вызывает FMemory::Memcpy((uint8*)&OutValue, &Bytes[InOutOffset], sizeof(int64))
269 Обновляет InOutOffset операцией += с sizeof(int64)
```

<a id="sym-254965"></a>

## UE::Learning::DeserializeFromBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 275 · function

```
void UE::Learning::DeserializeFromBytes(int64 & InOutOffset,TLearningArrayView<1,const uint8> Bytes,uint64 & OutValue)
```

AST · строки 275–280

```
277 Вызывает check(InOutOffset + (int64)sizeof(uint64) <= Bytes.Num())
278 Вызывает FMemory::Memcpy((uint8*)&OutValue, &Bytes[InOutOffset], sizeof(uint64))
279 Обновляет InOutOffset операцией += с sizeof(uint64)
```

<a id="sym-254966"></a>

## UE::Learning::Array::CheckShapesEqual

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 294 · function

```
void UE::Learning::Array::CheckShapesEqual(const TLearningArrayShape<InDimNum> & Lhs,const TLearningArrayShape<InDimNum> & Rhs)
```

AST · строки 294–301

```
296 Цикл — for (uint8 Idx = 0; Idx < InDimNum; Idx++)
298   Вызывает checkf(Lhs[Idx] == Rhs[Idx], TEXT("Array Shapes don't match on dimension %i of %i (lhs: %lld, rhs: %lld)"), Idx + 1, InDimNum, Lhs[Idx], Rhs[Idx])
```

<a id="sym-254967"></a>

## UE::Learning::Array::Check

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 307 · function

```
void UE::Learning::Array::Check(const TLearningArrayView<InDimNum,InElementType> View)
```

AST · строки 307–315

```
309 Цикл — for (int64 Idx = 0; Idx < View.Num(); Idx++)
311   Вызывает checkf( FMath::IsFinite(View.GetData()[Idx]), TEXT("Invalid value %f found at flat array index %lld"), View.GetData()[Idx], Idx)
```

<a id="sym-254968"></a>

## UE::Learning::Array::Check

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 321 · function

```
void UE::Learning::Array::Check(const TLearningArray<InDimNum,InElementType,Allocator> & View)
```

AST · строки 321–329

```
323 Цикл — for (int64 Idx = 0; Idx < View.Num(); Idx++)
325   Вызывает checkf( FMath::IsFinite(View.GetData()[Idx]), TEXT("Invalid value %f found at flat array index %lld"), View.GetData()[Idx], Idx)
```

<a id="sym-254969"></a>

## UE::Learning::Array::Check

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 335 · function

```
void UE::Learning::Array::Check(const TLearningArrayView<InDimNum,InElementType> View,const FIndexSet Indices)
```

AST · строки 335–353

```
337 Если (InDimNum > 1)
339   Перебор — for (const int32 Idx : Indices)
341     Вызывает Check(View[Idx])
344 Иначе
346   Перебор — for (const int32 Idx : Indices)
348     Вызывает checkf( FMath::IsFinite(View.GetData()[Idx]) && View.GetData()[Idx], TEXT("Invalid value %f found at flat array index %d"), View.GetData()[Idx], Idx)
```

<a id="sym-254970"></a>

## UE::Learning::Array::Check

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 359 · function

```
void UE::Learning::Array::Check(const TLearningArray<InDimNum,InElementType> & View,const FIndexSet Indices)
```

AST · строки 359–377

```
361 Если (InDimNum > 1)
363   Перебор — for (const int32 Idx : Indices)
365     Вызывает Check(View[Idx])
368 Иначе
370   Перебор — for (const int32 Idx : Indices)
372     Вызывает checkf( FMath::IsFinite(View.GetData()[Idx]), TEXT("Invalid value %f found at flat array index %lld"), View.GetData()[Idx], Idx)
```

<a id="sym-254971"></a>

## UE::Learning::Array::FloatArrayZero32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 381 · prototype

```
UE_API void UE::Learning::Array::FloatArrayZero32(float * Data,const int32 Num)
```

[Разбор связанной реализации](symbols-0254.md#sym-253947)

<a id="sym-254972"></a>

## UE::Learning::Array::FloatArraySet32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 382 · prototype

```
UE_API void UE::Learning::Array::FloatArraySet32(float * Data,const int32 Num,const float Value)
```

[Разбор связанной реализации](symbols-0254.md#sym-253948)

<a id="sym-254973"></a>

## UE::Learning::Array::FloatArrayCopy32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 383 · prototype

```
UE_API void UE::Learning::Array::FloatArrayCopy32(float * Dst,float * Src,const int32 Num)
```

[Разбор связанной реализации](symbols-0254.md#sym-253949)

<a id="sym-254974"></a>

## UE::Learning::Array::Zero

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 389 · function

```
void UE::Learning::Array::Zero(TLearningArrayView<InDimNum,InElementType> View)
```

AST · строки 389–392

```
391 Вызывает FMemory::Memzero((void*)View.GetData(), View.Num() * sizeof(InElementType))
```

<a id="sym-254975"></a>

## UE::Learning::Array::Zero

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 398 · function

```
void UE::Learning::Array::Zero(TLearningArray<InDimNum,InElementType,Allocator> & Array)
```

AST · строки 398–401

```
400 Вызывает FMemory::Memzero((void*)Array.GetData(), Array.Num() * sizeof(InElementType))
```

<a id="sym-254976"></a>

## UE::Learning::Array::Zero

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 407 · function

```
void UE::Learning::Array::Zero(TLearningArrayView<InDimNum,InElementType> View,const FIndexSet Indices)
```

AST · строки 407–423

```
409 Если (InDimNum > 1)
411   Перебор — for (const int32 Idx : Indices)
413     Вызывает Zero(View[Idx])
416 Иначе
418   Перебор — for (const int32 Idx : Indices)
420     Вызывает FMemory::Memzero((void*)&View[Idx], sizeof(InElementType))
```

<a id="sym-254977"></a>

## UE::Learning::Array::Zero

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 429 · function

```
void UE::Learning::Array::Zero(TLearningArray<InDimNum,InElementType,Allocator> & View,const FIndexSet Indices)
```

AST · строки 429–445

```
431 Если (InDimNum > 1)
433   Перебор — for (const int32 Idx : Indices)
435     Вызывает Zero(View[Idx])
438 Иначе
440   Перебор — for (const int32 Idx : Indices)
442     Вызывает FMemory::Memzero((void*)&View[Idx], sizeof(InElementType))
```

<a id="sym-254978"></a>

## UE::Learning::Array::Zero

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 451 · function

```
void UE::Learning::Array::Zero(TLearningArrayView<1,float> View)
```

AST · строки 451–461

```
453 Если (View.NumBytes() < MAX_int32)
455   Вызывает FloatArrayZero32(View.GetData(), View.Num())
457 Иначе
459   Вызывает FMemory::Memzero((void*)View.GetData(), View.Num() * sizeof(float))
```

<a id="sym-254979"></a>

## UE::Learning::Array::Zero

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 467 · function

```
void UE::Learning::Array::Zero(TLearningArrayView<2,float> View)
```

AST · строки 467–477

```
469 Если (View.NumBytes() < MAX_int32)
471   Вызывает FloatArrayZero32(View.GetData(), View.Num())
473 Иначе
475   Вызывает FMemory::Memzero((void*)View.GetData(), View.Num() * sizeof(float))
```

<a id="sym-254980"></a>

## UE::Learning::Array::Set

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 483 · function

```
void UE::Learning::Array::Set(TLearningArrayView<InDimNum,InElementType> View,const InElementType & Element)
```

AST · строки 483–489

```
485 Цикл — for (int64 Idx = 0; Idx < View.Num(); Idx++)
487   Записывает в View.GetData()[Idx] значение Element
```

<a id="sym-254981"></a>

## UE::Learning::Array::Set

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 495 · function

```
void UE::Learning::Array::Set(TLearningArray<InDimNum,InElementType,Allocator> & View,const InElementType & Element)
```

AST · строки 495–501

```
497 Цикл — for (int64 Idx = 0; Idx < View.Num(); Idx++)
499   Записывает в View.GetData()[Idx] значение Element
```

<a id="sym-254982"></a>

## UE::Learning::Array::Set

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 507 · function

```
void UE::Learning::Array::Set(TLearningArrayView<InDimNum,InElementType> View,const InElementType & Element,const FIndexSet Indices)
```

AST · строки 507–523

```
509 Если (InDimNum > 1)
511   Перебор — for (const int32 Idx : Indices)
513     Вызывает Set(View[Idx], Element)
516 Иначе
518   Перебор — for (const int32 Idx : Indices)
520     Записывает в View[Idx] значение Element
```

<a id="sym-254983"></a>

## UE::Learning::Array::Set

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 529 · function

```
void UE::Learning::Array::Set(TLearningArray<InDimNum,InElementType,Allocator> & View,const InElementType & Element,const FIndexSet Indices)
```

AST · строки 529–545

```
531 Если (InDimNum > 1)
533   Перебор — for (const int32 Idx : Indices)
535     Вызывает Set(View[Idx], Element)
538 Иначе
540   Перебор — for (const int32 Idx : Indices)
542     Записывает в View[Idx] значение Element
```

<a id="sym-254984"></a>

## UE::Learning::Array::Set

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 551 · function

```
void UE::Learning::Array::Set(TLearningArrayView<1,float> View,const float & Element)
```

AST · строки 551–564

```
553 Если (View.NumBytes() < MAX_int32)
555   Вызывает FloatArraySet32(View.GetData(), View.Num(), Element)
557 Иначе
559   Цикл — for (int64 Idx = 0; Idx < View.Num(); Idx++)
561     Записывает в View.GetData()[Idx] значение Element
```

<a id="sym-254985"></a>

## UE::Learning::Array::Set

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 570 · function

```
void UE::Learning::Array::Set(TLearningArrayView<2,float> View,const float & Element)
```

AST · строки 570–583

```
572 Если (View.NumBytes() < MAX_int32)
574   Вызывает FloatArraySet32(View.GetData(), View.Num(), Element)
576 Иначе
578   Цикл — for (int64 Idx = 0; Idx < View.Num(); Idx++)
580     Записывает в View.GetData()[Idx] значение Element
```

<a id="sym-254986"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 589 · function

```
void UE::Learning::Array::Copy(TLearningArrayView<InDimNum,InElementType> Dst,TLearningArrayView<InDimNum,InElementType> Src)
```

AST · строки 589–599

```
593 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
595 Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
597   Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254987"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 605 · function

```
void UE::Learning::Array::Copy(TLearningArrayView<InDimNum,InElementType> Dst,const TLearningArrayView<InDimNum,const InElementType> Src)
```

AST · строки 605–615

```
609 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
611 Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
613   Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254988"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 621 · function

```
void UE::Learning::Array::Copy(TLearningArray<InDimNum,InElementType,Allocator> & Dst,const TLearningArrayView<InDimNum,const InElementType> Src)
```

AST · строки 621–631

```
625 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
627 Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
629   Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254989"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 637 · function

```
void UE::Learning::Array::Copy(TLearningArray<InDimNum,InElementType,Allocator> & Dst,const TLearningArrayView<InDimNum,InElementType> Src)
```

AST · строки 637–647

```
641 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
643 Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
645   Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254990"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 653 · function

```
void UE::Learning::Array::Copy(TLearningArrayView<InDimNum,InElementType> Dst,const TLearningArray<InDimNum,InElementType,Allocator> & Src)
```

AST · строки 653–663

```
657 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
659 Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
661   Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254991"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 669 · function

```
void UE::Learning::Array::Copy(TLearningArray<InDimNum,InElementType,AllocatorLhs> & Dst,const TLearningArray<InDimNum,InElementType,AllocatorRhs> & Src)
```

AST · строки 669–679

```
673 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
675 Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
677   Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254992"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 685 · function

```
void UE::Learning::Array::Copy(TLearningArrayView<InDimNum,InElementType> Dst,const TLearningArrayView<InDimNum,const InElementType> Src,const FIndexSet Indices)
```

AST · строки 685–706

```
690 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
692 Если (InDimNum > 1)
694   Перебор — for (const int32 Idx : Indices)
696     Вызывает Copy(Dst[Idx], Src[Idx])
699 Иначе
701   Перебор — for (const int32 Idx : Indices)
703     Записывает в Dst[Idx] значение Src[Idx]
```

<a id="sym-254993"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 712 · function

```
void UE::Learning::Array::Copy(TLearningArrayView<InDimNum,InElementType> Dst,const TLearningArray<InDimNum,InElementType,Allocator> & Src,const FIndexSet Indices)
```

AST · строки 712–733

```
717 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
719 Если (InDimNum > 1)
721   Перебор — for (const int32 Idx : Indices)
723     Вызывает Copy(Dst[Idx], Src[Idx])
726 Иначе
728   Перебор — for (const int32 Idx : Indices)
730     Записывает в Dst[Idx] значение Src[Idx]
```

<a id="sym-254994"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 739 · function

```
void UE::Learning::Array::Copy(TLearningArray<InDimNum,InElementType,AllocatorLhs> & Dst,const TLearningArray<InDimNum,InElementType,AllocatorRhs> & Src,const FIndexSet Indices)
```

AST · строки 739–760

```
744 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
746 Если (InDimNum > 1)
748   Перебор — for (const int32 Idx : Indices)
750     Вызывает Copy(Dst[Idx], Src[Idx])
753 Иначе
755   Перебор — for (const int32 Idx : Indices)
757     Записывает в Dst[Idx] значение Src[Idx]
```

<a id="sym-254995"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 766 · function

```
void UE::Learning::Array::Copy(TLearningArray<InDimNum,InElementType,Allocator> & Dst,const TLearningArrayView<InDimNum,const InElementType> Src,const FIndexSet Indices)
```

AST · строки 766–787

```
771 Вызывает CheckShapesEqual<InDimNum>(Dst.Shape(), Src.Shape())
773 Если (InDimNum > 1)
775   Перебор — for (const int32 Idx : Indices)
777     Вызывает Copy(Dst[Idx], Src[Idx])
780 Иначе
782   Перебор — for (const int32 Idx : Indices)
784     Записывает в Dst[Idx] значение Src[Idx]
```

<a id="sym-254996"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 793 · function

```
void UE::Learning::Array::Copy(TLearningArrayView<1,float> Dst,TLearningArrayView<1,float> Src)
```

AST · строки 793–810

```
797 Вызывает CheckShapesEqual<1>(Dst.Shape(), Src.Shape())
799 Если (Src.NumBytes() < MAX_int32)
801   Вызывает FloatArrayCopy32(Dst.GetData(), Src.GetData(), Dst.Num())
803 Иначе
805   Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
807     Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254997"></a>

## UE::Learning::Array::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 816 · function

```
void UE::Learning::Array::Copy(TLearningArrayView<2,float> Dst,TLearningArrayView<2,float> Src)
```

AST · строки 816–833

```
820 Вызывает CheckShapesEqual<2>(Dst.Shape(), Src.Shape())
822 Если (Src.NumBytes() < MAX_int32)
824   Вызывает FloatArrayCopy32(Dst.GetData(), Src.GetData(), Dst.Num())
826 Иначе
828   Цикл — for (int64 Idx = 0; Idx < Dst.Num(); Idx++)
830     Записывает в Dst.GetData()[Idx] значение Src.GetData()[Idx]
```

<a id="sym-254998"></a>

## UE::Learning::Array::ShapeEqual

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 839 · function

```
bool UE::Learning::Array::ShapeEqual(const TLearningArrayShape<InDimNum> & Lhs,const TLearningArrayShape<InDimNum> & Rhs)
```

AST · строки 839–849

```
843 Цикл — for (uint32 Idx = 0; Idx < InDimNum; Idx++)
845   Если (Lhs[Idx] != Rhs[Idx])
845     Возвращает false
848 Возвращает true
```

<a id="sym-254999"></a>

## UE::Learning::Array::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 855 · function

```
bool UE::Learning::Array::Equal(const TLearningArray<InDimNum,InElementType,AllocatorLhs> & Lhs,const TLearningArray<InDimNum,InElementType,AllocatorRhs> & Rhs)
```

AST · строки 855–870

```
859 Вызывает CheckShapesEqual<InDimNum>(Lhs.Shape(), Rhs.Shape())
861 Цикл — for (int64 Idx = 0; Idx < Lhs.Num(); Idx++)
863   Если (Lhs.GetData()[Idx] != Rhs.GetData()[Idx])
865     Возвращает false
869 Возвращает true
```

<a id="sym-255000"></a>

## UE::Learning::Array::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 876 · function

```
bool UE::Learning::Array::Equal(const TLearningArrayView<InDimNum,const InElementType> Lhs,const TLearningArray<InDimNum,InElementType,AllocatorRhs> & Rhs)
```

AST · строки 876–891

```
880 Вызывает CheckShapesEqual<InDimNum>(Lhs.Shape(), Rhs.Shape())
882 Цикл — for (int64 Idx = 0; Idx < Lhs.Num(); Idx++)
884   Если (Lhs.GetData()[Idx] != Rhs.GetData()[Idx])
886     Возвращает false
890 Возвращает true
```

